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
    /// Memoria residente en KB y % de CPU del proceso ahora; `None` si ya no existe.
    fn uso(&mut self) -> Option<(u64, f32)>;
}

/// Lanzar y vigilar procesos.
pub trait Proc: Send + Sync {
    fn spawn(&self, cmd: &CommandSpec) -> io::Result<Box<dyn ProcHandle>>;
    /// Procesos del sistema: (pid, línea de comando).
    fn listar(&self) -> io::Result<Vec<(u32, String)>>;
    /// Memoria residente en KB y % de CPU de un proceso que Hop no lanzó (un juego que abrió
    /// Steam); `None` si ya no existe.
    fn uso_de(&self, pid: u32) -> Option<(u64, f32)>;
    /// Termina un proceso que Hop no lanzó.
    fn matar(&self, pid: u32) -> io::Result<()>;
}

/// Red. Solo `hop-core` abre sockets (12.3).
pub trait Http: Send + Sync {
    fn get(&self, url: &str) -> io::Result<Vec<u8>>;
    /// POST de un cuerpo JSON (telemetría, F21).
    fn post_json(&self, url: &str, cuerpo: &[u8]) -> io::Result<Vec<u8>>;
    /// Descarga a `dest`, llamando a `progreso(bytes_recibidos, total)` mientras llega.
    fn download(
        &self,
        url: &str,
        dest: &Path,
        progreso: &mut dyn FnMut(u64, Option<u64>),
    ) -> io::Result<()>;
}

/// Una ventana visible en pantalla.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VentanaSistema {
    pub id: u32,
    pub pid: u32,
    pub titulo: String,
    pub propietario: String,
}

/// Ventanas y capturas (P7: `screencapture` y la lista de ventanas de Quartz por `osascript`).
pub trait Capture: Send + Sync {
    /// Ventanas en pantalla de todos los procesos.
    fn ventanas(&self) -> io::Result<Vec<VentanaSistema>>;
    /// PNG de una ventana, sin enfocarla.
    fn capturar(&self, ventana: u32) -> io::Result<Vec<u8>>;
}

/// Raíz de datos de Hop (8.4). Todo lo que hop-core escribe va debajo de `root`.
/// En pruebas la raíz es siempre un directorio temporal (13.1); por eso no hace falta un sistema
/// de archivos en memoria: el fake es `TempHome` de `hop-testing`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Home {
    root: PathBuf,
    launch_agents: PathBuf,
    reportes_de_fallo: PathBuf,
}

impl Home {
    /// Con una raíz dada (pruebas, `HOP_HOME`), el LaunchAgent de RF-42 queda dentro de ella y
    /// nunca toca `~/Library/LaunchAgents`.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        Self {
            launch_agents: root.join("LaunchAgents"),
            reportes_de_fallo: root.join("DiagnosticReports"),
            root,
        }
    }

    /// `HOP_HOME` si está definida; si no, `~/Library/Hop` (8.4).
    pub fn from_env() -> io::Result<Self> {
        if let Some(p) = std::env::var_os("HOP_HOME") {
            return Ok(Self::new(p));
        }
        let home = std::env::var_os("HOME")
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "HOME no está definida"))?;
        let home = PathBuf::from(home);
        Ok(Self {
            root: home.join("Library/Hop"),
            launch_agents: home.join("Library/LaunchAgents"),
            reportes_de_fallo: home.join("Library/Logs/DiagnosticReports"),
        })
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
    /// Reportes de fallo de macOS (`.ips`) del usuario, para el diagnóstico de una partida.
    pub fn reportes_de_fallo(&self) -> &Path {
        &self.reportes_de_fallo
    }
    /// Carpeta de LaunchAgents del usuario (RF-42).
    pub fn launch_agents(&self) -> &Path {
        &self.launch_agents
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
    fn uso(&mut self) -> Option<(u64, f32)> {
        uso_ps(self.0.id())
    }
}

/// Memoria y CPU de un pid según `ps`.
fn uso_ps(pid: u32) -> Option<(u64, f32)> {
    let o = std::process::Command::new("/bin/ps")
        .args(["-o", "rss=,%cpu=", "-p", &pid.to_string()])
        .output()
        .ok()?;
    let t = String::from_utf8_lossy(&o.stdout);
    let mut it = t.split_whitespace();
    Some((
        it.next()?.parse().ok()?,
        it.next()?.replace(',', ".").parse().ok()?,
    ))
}

impl Proc for SystemProc {
    fn uso_de(&self, pid: u32) -> Option<(u64, f32)> {
        uso_ps(pid)
    }

    fn matar(&self, pid: u32) -> io::Result<()> {
        // SIGTERM primero; si el proceso de Wine no responde, el launcher vuelve a pedirlo.
        std::process::Command::new("/bin/kill")
            .args(["-TERM", &pid.to_string()])
            .status()?;
        Ok(())
    }

    fn listar(&self) -> io::Result<Vec<(u32, String)>> {
        let o = std::process::Command::new("/bin/ps")
            .args(["-axo", "pid=,command="])
            .output()?;
        Ok(String::from_utf8_lossy(&o.stdout)
            .lines()
            .filter_map(|l| {
                let l = l.trim_start();
                let (pid, cmd) = l.split_once(' ')?;
                Some((pid.parse().ok()?, cmd.trim().to_string()))
            })
            .collect())
    }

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
    fn post_json(&self, url: &str, _: &[u8]) -> io::Result<Vec<u8>> {
        self.get(url)
    }
}

/// Sin captura (pruebas de integración que no la usan).
pub struct SinCaptura;

impl Capture for SinCaptura {
    fn ventanas(&self) -> io::Result<Vec<VentanaSistema>> {
        Ok(Vec::new())
    }
    fn capturar(&self, _: u32) -> io::Result<Vec<u8>> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "captura no disponible",
        ))
    }
}

/// Captura real (P7). La lista de ventanas sale de `CGWindowListCopyWindowInfo` por JXA y la
/// imagen de `screencapture -l`, que usa ScreenCaptureKit. Sin el permiso de grabación de
/// pantalla falla con `PermissionDenied` en vez de devolver una imagen del escritorio.
#[derive(Default)]
pub struct RealCapture;

const JXA_VENTANAS: &str = r#"ObjC.import('CoreGraphics');
const l = ObjC.deepUnwrap($.CGWindowListCopyWindowInfo($.kCGWindowListOptionOnScreenOnly, 0)) || [];
JSON.stringify(l.map(w => [w.kCGWindowNumber, w.kCGWindowOwnerPID, w.kCGWindowName || '', w.kCGWindowOwnerName || '']))"#;

const JXA_PERMISO: &str = "ObjC.import('CoreGraphics'); $.CGPreflightScreenCaptureAccess()";

fn osascript(js: &str) -> io::Result<String> {
    let o = std::process::Command::new("/usr/bin/osascript")
        .args(["-l", "JavaScript", "-e", js])
        .output()?;
    if !o.status.success() {
        return Err(io::Error::other(
            String::from_utf8_lossy(&o.stderr).trim().to_string(),
        ));
    }
    Ok(String::from_utf8_lossy(&o.stdout).trim().to_string())
}

impl Capture for RealCapture {
    fn ventanas(&self) -> io::Result<Vec<VentanaSistema>> {
        let filas: Vec<(u32, u32, String, String)> =
            serde_json::from_str(&osascript(JXA_VENTANAS)?).map_err(io::Error::other)?;
        Ok(filas
            .into_iter()
            .map(|(id, pid, titulo, propietario)| VentanaSistema {
                id,
                pid,
                titulo,
                propietario,
            })
            .collect())
    }

    fn capturar(&self, ventana: u32) -> io::Result<Vec<u8>> {
        if osascript(JXA_PERMISO)? != "true" {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "falta el permiso de grabación de pantalla (4.2)",
            ));
        }
        let dir =
            std::env::temp_dir().join(format!("hop-captura-{}-{ventana}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        let png = dir.join("captura.png");
        let ok = std::process::Command::new("/usr/sbin/screencapture")
            .args([
                "-x",
                "-o",
                &format!("-l{ventana}"),
                &png.display().to_string(),
            ])
            .status()?
            .success();
        let r = if ok {
            std::fs::read(&png)
        } else {
            Err(io::Error::other("screencapture falló"))
        };
        let _ = std::fs::remove_dir_all(dir);
        r
    }
}

/// Cliente HTTP real (ureq, TLS con rustls).
#[derive(Default)]
pub struct RealHttp;

impl Http for RealHttp {
    fn post_json(&self, url: &str, cuerpo: &[u8]) -> io::Result<Vec<u8>> {
        let mut r = ureq::post(url)
            .header("content-type", "application/json")
            .send(cuerpo)
            .map_err(io::Error::other)?;
        r.body_mut()
            .with_config()
            .limit(1 << 20)
            .read_to_vec()
            .map_err(io::Error::other)
    }

    fn get(&self, url: &str) -> io::Result<Vec<u8>> {
        let mut r = ureq::get(url).call().map_err(io::Error::other)?;
        r.body_mut()
            .with_config()
            .limit(64 << 20)
            .read_to_vec()
            .map_err(io::Error::other)
    }

    fn download(
        &self,
        url: &str,
        dest: &Path,
        progreso: &mut dyn FnMut(u64, Option<u64>),
    ) -> io::Result<()> {
        use std::io::{Read, Write};
        let r = ureq::get(url).call().map_err(io::Error::other)?;
        let total = r.body().content_length();
        if let Some(d) = dest.parent() {
            std::fs::create_dir_all(d)?;
        }
        let parcial = dest.with_extension("parcial");
        let mut f = std::fs::File::create(&parcial)?;
        let mut cuerpo = r.into_body();
        let mut lector = cuerpo.as_reader();
        let mut buf = vec![0u8; 1 << 20];
        let mut n_total = 0u64;
        loop {
            let n = lector.read(&mut buf)?;
            if n == 0 {
                break;
            }
            f.write_all(&buf[..n])?;
            n_total += n as u64;
            progreso(n_total, total);
        }
        f.sync_all()?;
        std::fs::rename(parcial, dest)
    }
}
