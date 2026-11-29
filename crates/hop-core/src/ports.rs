//! Puertos de hop-core (spec 12.4): todo efecto pasa por aquí. Cada puerto tiene su implementación
//! real en este módulo y su fake en `hop-testing`.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Reloj inyectado (13.1: en pruebas siempre `FakeClock`).
pub trait Clock: Send + Sync {
    /// Hora de pared, para fechas de sesiones y corridas.
    fn now(&self) -> SystemTime;
    /// Tiempo monótono desde un origen fijo, para medir duraciones y timeouts.
    fn elapsed(&self) -> Duration;
    /// Espera. El fake avanza el tiempo sin dormir.
    fn sleep(&self, d: Duration);
}

/// Qué lanzar. La salida estándar y la de error van a archivos para que el log quede en la corrida.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommandSpec {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub env: BTreeMap<String, String>,
    pub cwd: Option<PathBuf>,
    pub stdout: Option<PathBuf>,
    pub stderr: Option<PathBuf>,
}

/// Un proceso lanzado.
pub trait ProcHandle: Send {
    fn pid(&self) -> u32;
    /// `Some(código)` si ya terminó. Un proceso matado por señal da `Some(-señal)`.
    fn try_wait(&mut self) -> io::Result<Option<i32>>;
    fn kill(&mut self) -> io::Result<()>;
}

/// Lanzar y vigilar procesos.
pub trait Proc: Send + Sync {
    fn spawn(&self, cmd: &CommandSpec) -> io::Result<Box<dyn ProcHandle>>;
}

/// Red. Solo `hop-core` abre sockets (12.3).
pub trait Http: Send + Sync {
    fn get(&self, url: &str) -> io::Result<Vec<u8>>;
    /// Descarga a `dest`, llamando a `progreso(bytes_recibidos, total)` mientras llega.
    fn download(
        &self,
        url: &str,
        dest: &Path,
        progreso: &mut dyn FnMut(u64, Option<u64>),
    ) -> io::Result<()>;
}

/// Captura de una ventana (P7: se decide en F05).
pub trait Capture: Send + Sync {
    /// PNG de la ventana principal del proceso `pid`.
    fn capture(&self, pid: u32) -> io::Result<Vec<u8>>;
}

/// Raíz de datos de Hop (8.4). Todo lo que hop-core escribe va debajo de `root`.
/// En pruebas la raíz es siempre un directorio temporal (13.1); por eso no hace falta un sistema
/// de archivos en memoria: el fake es `TempHome` de `hop-testing`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Home {
    root: PathBuf,
}

impl Home {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// `HOP_HOME` si está definida; si no, `~/Library/Hop` (8.4).
    pub fn from_env() -> io::Result<Self> {
        if let Some(p) = std::env::var_os("HOP_HOME") {
            return Ok(Self::new(p));
        }
        let home = std::env::var_os("HOME")
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "HOME no está definida"))?;
        Ok(Self::new(PathBuf::from(home).join("Library/Hop")))
    }

    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn steam(&self) -> PathBuf {
        self.root.join("Steam")
    }
    pub fn bottles(&self) -> PathBuf {
        self.root.join("bottles")
    }
    pub fn stacks(&self) -> PathBuf {
        self.root.join("stacks")
    }
    pub fn profiles(&self) -> PathBuf {
        self.root.join("profiles")
    }
    pub fn runs(&self) -> PathBuf {
        self.root.join("runs")
    }
    pub fn scan(&self) -> PathBuf {
        self.root.join("scan")
    }
    pub fn db(&self) -> PathBuf {
        self.root.join("hop.db")
    }
}

/// Reloj del sistema.
pub struct SystemClock {
    origen: std::time::Instant,
}

impl Default for SystemClock {
    fn default() -> Self {
        Self {
            origen: std::time::Instant::now(),
        }
    }
}

impl Clock for SystemClock {
    fn now(&self) -> SystemTime {
        SystemTime::now()
    }
    fn elapsed(&self) -> Duration {
        self.origen.elapsed()
    }
    fn sleep(&self, d: Duration) {
        std::thread::sleep(d);
    }
}

/// Procesos del sistema.
#[derive(Default)]
pub struct SystemProc;

struct SystemHandle(std::process::Child);

impl ProcHandle for SystemHandle {
    fn pid(&self) -> u32 {
        self.0.id()
    }
    fn try_wait(&mut self) -> io::Result<Option<i32>> {
        use std::os::unix::process::ExitStatusExt;
        Ok(self
            .0
            .try_wait()?
            .map(|s| s.code().unwrap_or_else(|| -s.signal().unwrap_or(0))))
    }
    fn kill(&mut self) -> io::Result<()> {
        match self.0.kill() {
            Err(e) if e.kind() == io::ErrorKind::InvalidInput => Ok(()), // ya terminó
            r => r,
        }
    }
}

impl Proc for SystemProc {
    fn spawn(&self, cmd: &CommandSpec) -> io::Result<Box<dyn ProcHandle>> {
        let mut c = std::process::Command::new(&cmd.program);
        c.args(&cmd.args)
            .envs(&cmd.env)
            .stdin(std::process::Stdio::null());
        if let Some(d) = &cmd.cwd {
            c.current_dir(d);
        }
        c.stdout(salida(cmd.stdout.as_deref())?);
        c.stderr(salida(cmd.stderr.as_deref())?);
        Ok(Box::new(SystemHandle(c.spawn()?)))
    }
}

fn salida(p: Option<&Path>) -> io::Result<std::process::Stdio> {
    Ok(match p {
        Some(p) => {
            if let Some(d) = p.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::File::create(p)?.into()
        }
        None => std::process::Stdio::null(),
    })
}

/// Red no disponible todavía: cada feature que la necesite la reemplaza por la real.
pub struct SinRed;

impl Http for SinRed {
    fn get(&self, url: &str) -> io::Result<Vec<u8>> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!("sin cliente HTTP: {url}"),
        ))
    }
    fn download(&self, url: &str, _: &Path, _: &mut dyn FnMut(u64, Option<u64>)) -> io::Result<()> {
        self.get(url).map(|_| ())
    }
}

/// Captura no disponible todavía (P7 se decide en F05).
pub struct SinCaptura;

impl Capture for SinCaptura {
    fn capture(&self, _pid: u32) -> io::Result<Vec<u8>> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "captura no disponible",
        ))
    }
}
