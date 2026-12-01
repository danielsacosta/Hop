//! Fakes de los puertos de `hop-core` y datos de prueba compartidos (spec 13.1). Sin librerías de
//! mocks: cada fake es código simple y determinista.

use std::collections::{BTreeMap, VecDeque};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime};

use hop_core::ports::{Capture, Clock, CommandSpec, Home, Http, Proc, ProcHandle, VentanaSistema};

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Reloj que solo avanza con `avanzar` o `sleep`. Empieza el 2026-11-29 12:00 UTC.
#[derive(Clone)]
pub struct FakeClock {
    t: Arc<Mutex<Duration>>,
}

impl Default for FakeClock {
    fn default() -> Self {
        Self {
            t: Arc::new(Mutex::new(Duration::ZERO)),
        }
    }
}

impl FakeClock {
    pub const INICIO_UNIX: u64 = 1_796_040_000;
    pub fn elapsed_secs(&self) -> u64 {
        lock(&self.t).as_secs()
    }
    pub fn avanzar(&self, d: Duration) {
        *lock(&self.t) += d;
    }
}

impl Clock for FakeClock {
    fn now(&self) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(Self::INICIO_UNIX) + *lock(&self.t)
    }
    fn elapsed(&self) -> Duration {
        *lock(&self.t)
    }
    fn sleep(&self, d: Duration) {
        self.avanzar(d);
    }
}

/// Cómo se comporta un proceso falso: termina con `codigo` cuando el reloj llega a `dura` desde que
/// arrancó (`None` = no termina solo). `escribe` deja archivos al arrancar (logs, resultados).
#[derive(Clone, Debug, Default)]
pub struct ProcesoFalso {
    pub codigo: i32,
    pub dura: Option<Duration>,
    pub escribe: Vec<(PathBuf, Vec<u8>)>,
    /// (RSS en KB, % CPU) que reporta mientras vive.
    pub uso: (u64, f32),
    /// Texto que escribe en el `stderr` del `CommandSpec` al arrancar.
    pub stderr: Option<String>,
    /// Texto que escribe en el `stdout` del `CommandSpec` al arrancar.
    pub stdout: Option<String>,
    /// (prefijo de argumento, archivo, datos): escribe `archivo` dentro de la carpeta que le pasan
    /// en el argumento que empieza con el prefijo (`--snapshot-prefix=Z:/…/`), como d3dretrace.
    pub escribe_en_arg: Vec<(String, String, Vec<u8>)>,
}

impl ProcesoFalso {
    pub fn sale(codigo: i32, dura: Duration) -> Self {
        Self {
            codigo,
            dura: Some(dura),
            escribe: Vec::new(),
            uso: (1024, 10.0),
            stderr: None,
            stdout: None,
            escribe_en_arg: Vec::new(),
        }
    }
    pub fn colgado() -> Self {
        Self {
            codigo: 0,
            dura: None,
            escribe: Vec::new(),
            uso: (1024, 10.0),
            stderr: None,
            stdout: None,
            escribe_en_arg: Vec::new(),
        }
    }
    pub fn escribe_en_arg(
        mut self,
        prefijo: &str,
        archivo: &str,
        datos: impl Into<Vec<u8>>,
    ) -> Self {
        self.escribe_en_arg
            .push((prefijo.into(), archivo.into(), datos.into()));
        self
    }
    pub fn con_stdout(mut self, texto: &str) -> Self {
        self.stdout = Some(texto.to_string());
        self
    }
    pub fn con_stderr(mut self, texto: &str) -> Self {
        self.stderr = Some(texto.to_string());
        self
    }
    pub fn usa(mut self, rss_kb: u64, cpu: f32) -> Self {
        self.uso = (rss_kb, cpu);
        self
    }
    pub fn escribe(mut self, ruta: impl Into<PathBuf>, datos: impl Into<Vec<u8>>) -> Self {
        self.escribe.push((ruta.into(), datos.into()));
        self
    }
}

/// (pid, línea de comando, desde, hasta) de un proceso que se ve solo un rato.
type ConHorario = (u32, String, Duration, Duration);

/// Procesos falsos guiados por un guion: cada `spawn` toma el siguiente `ProcesoFalso` de la cola
/// (o el de reserva) y anota el `CommandSpec` recibido.
#[derive(Clone)]
pub struct FakeProc {
    reloj: FakeClock,
    cola: Arc<Mutex<VecDeque<ProcesoFalso>>>,
    reserva: ProcesoFalso,
    lanzados: Arc<Mutex<Vec<CommandSpec>>>,
    matados: Arc<Mutex<Vec<u32>>>,
    procesos: Arc<Mutex<Vec<(u32, String)>>>,
    /// Procesos que `listar` muestra solo entre dos instantes del reloj falso (un juego que abre
    /// Steam al rato y que luego termina).
    con_horario: Arc<Mutex<Vec<ConHorario>>>,
}

impl FakeProc {
    /// `listar` muestra este proceso entre `desde` y `hasta` del reloj falso.
    pub fn con_proceso_entre(self, pid: u32, cmd: &str, desde: Duration, hasta: Duration) -> Self {
        lock(&self.con_horario).push((pid, cmd.to_string(), desde, hasta));
        self
    }
    /// Procesos que devuelve `listar`.
    pub fn con_procesos(self, p: &[(u32, &str)]) -> Self {
        *lock(&self.procesos) = p.iter().map(|(i, c)| (*i, c.to_string())).collect();
        self
    }
    pub fn new(reloj: FakeClock) -> Self {
        Self {
            reloj,
            cola: Arc::default(),
            reserva: ProcesoFalso::sale(0, Duration::ZERO),
            lanzados: Arc::default(),
            matados: Arc::default(),
            procesos: Arc::default(),
            con_horario: Arc::default(),
        }
    }
    /// El proceso que se usa cuando la cola está vacía.
    pub fn siempre(mut self, p: ProcesoFalso) -> Self {
        self.reserva = p;
        self
    }
    pub fn luego(self, p: ProcesoFalso) -> Self {
        lock(&self.cola).push_back(p);
        self
    }
    pub fn lanzados(&self) -> Vec<CommandSpec> {
        lock(&self.lanzados).clone()
    }
    pub fn matados(&self) -> Vec<u32> {
        lock(&self.matados).clone()
    }
}

struct HandleFalso {
    pid: u32,
    reloj: FakeClock,
    inicio: Duration,
    p: ProcesoFalso,
    matado: bool,
    matados: Arc<Mutex<Vec<u32>>>,
}

impl ProcHandle for HandleFalso {
    fn pid(&self) -> u32 {
        self.pid
    }
    fn try_wait(&mut self) -> io::Result<Option<i32>> {
        if self.matado {
            return Ok(Some(-9));
        }
        Ok(match self.p.dura {
            Some(d) if self.reloj.elapsed() >= self.inicio + d => Some(self.p.codigo),
            _ => None,
        })
    }
    fn kill(&mut self) -> io::Result<()> {
        self.matado = true;
        lock(&self.matados).push(self.pid);
        Ok(())
    }
    fn uso(&mut self) -> Option<(u64, f32)> {
        match self.try_wait() {
            Ok(None) => Some(self.p.uso),
            _ => None,
        }
    }
}

impl Proc for FakeProc {
    fn listar(&self) -> io::Result<Vec<(u32, String)>> {
        let t = self.reloj.elapsed();
        let matados = lock(&self.matados).clone();
        let mut v = lock(&self.procesos).clone();
        v.extend(
            lock(&self.con_horario)
                .iter()
                .filter(|(pid, _, desde, hasta)| {
                    t >= *desde && t < *hasta && !matados.contains(pid)
                })
                .map(|(pid, c, _, _)| (*pid, c.clone())),
        );
        Ok(v)
    }

    fn uso_de(&self, pid: u32) -> Option<(u64, f32)> {
        self.listar()
            .ok()?
            .iter()
            .any(|(p, _)| *p == pid)
            .then_some((512_000, 40.0))
    }

    fn matar(&self, pid: u32) -> io::Result<()> {
        lock(&self.matados).push(pid);
        Ok(())
    }

    fn spawn(&self, cmd: &CommandSpec) -> io::Result<Box<dyn ProcHandle>> {
        let p = lock(&self.cola)
            .pop_front()
            .unwrap_or_else(|| self.reserva.clone());
        for (ruta, datos) in &p.escribe {
            if let Some(d) = ruta.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(ruta, datos)?;
        }
        for (prefijo, archivo, datos) in &p.escribe_en_arg {
            if let Some(a) = cmd
                .args
                .iter()
                .find_map(|a| a.strip_prefix(prefijo.as_str()))
            {
                let dir = PathBuf::from(a.trim_start_matches("Z:"));
                std::fs::create_dir_all(&dir)?;
                std::fs::write(dir.join(archivo), datos)?;
            }
        }
        for (texto, ruta) in [(&p.stderr, &cmd.stderr), (&p.stdout, &cmd.stdout)] {
            if let (Some(t), Some(ruta)) = (texto, ruta) {
                if let Some(d) = ruta.parent() {
                    std::fs::create_dir_all(d)?;
                }
                std::fs::write(ruta, t)?;
            }
        }
        let mut lanzados = lock(&self.lanzados);
        lanzados.push(cmd.clone());
        Ok(Box::new(HandleFalso {
            pid: 1000 + lanzados.len() as u32,
            reloj: self.reloj.clone(),
            inicio: self.reloj.elapsed(),
            p,
            matado: false,
            matados: self.matados.clone(),
        }))
    }
}

/// Un POST recibido: (url, cuerpo).
pub type Envio = (String, Vec<u8>);

/// Red falsa: responde con lo registrado por URL; cualquier otra URL da error de conexión.
#[derive(Clone, Default)]
pub struct FakeHttp {
    respuestas: Arc<Mutex<BTreeMap<String, Vec<u8>>>>,
    pedidas: Arc<Mutex<Vec<String>>>,
    enviados: Arc<Mutex<Vec<Envio>>>,
}

impl FakeHttp {
    pub fn con(self, url: &str, datos: impl Into<Vec<u8>>) -> Self {
        lock(&self.respuestas).insert(url.to_string(), datos.into());
        self
    }
    /// Los POST recibidos: (url, cuerpo).
    pub fn enviados(&self) -> Vec<Envio> {
        lock(&self.enviados).clone()
    }
    pub fn pedidas(&self) -> Vec<String> {
        lock(&self.pedidas).clone()
    }
    fn respuesta(&self, url: &str) -> io::Result<Vec<u8>> {
        lock(&self.pedidas).push(url.to_string());
        lock(&self.respuestas).get(url).cloned().ok_or_else(|| {
            io::Error::new(io::ErrorKind::ConnectionRefused, format!("sin red: {url}"))
        })
    }
}

impl Http for FakeHttp {
    fn get(&self, url: &str) -> io::Result<Vec<u8>> {
        self.respuesta(url)
    }
    fn post_json(&self, url: &str, cuerpo: &[u8]) -> io::Result<Vec<u8>> {
        lock(&self.enviados).push((url.to_string(), cuerpo.to_vec()));
        self.respuesta(url)
    }
    fn download(
        &self,
        url: &str,
        dest: &Path,
        progreso: &mut dyn FnMut(u64, Option<u64>),
    ) -> io::Result<()> {
        let datos = self.respuesta(url)?;
        if let Some(d) = dest.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(dest, &datos)?;
        let n = datos.len() as u64;
        progreso(n, Some(n));
        Ok(())
    }
}

/// Captura falsa: las ventanas y el PNG que diga la prueba.
#[derive(Clone, Default)]
pub struct FakeCapture {
    pub ventanas: Vec<VentanaSistema>,
    pub png: Vec<u8>,
}

impl Capture for FakeCapture {
    fn ventanas(&self) -> io::Result<Vec<VentanaSistema>> {
        Ok(self.ventanas.clone())
    }
    fn capturar(&self, _: u32) -> io::Result<Vec<u8>> {
        Ok(self.png.clone())
    }
}

/// `HOP_HOME` temporal que se borra al salir de la prueba (13.1).
pub struct TempHome {
    _dir: tempfile::TempDir,
    pub home: Home,
}

impl TempHome {
    pub fn new() -> io::Result<Self> {
        let dir = tempfile::Builder::new().prefix("hop-home-").tempdir()?;
        let home = Home::new(dir.path());
        Ok(Self { _dir: dir, home })
    }
}

/// Carpeta `fixtures/` del repo.
pub fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

/// Un [`hop_core::Hop`] con todos los fakes sobre un `HOP_HOME` temporal.
pub struct HopFalso {
    pub temp: TempHome,
    pub captura: FakeCapture,
    pub reloj: FakeClock,
    pub proc: FakeProc,
    pub http: FakeHttp,
    pub hop: hop_core::Hop,
}

impl HopFalso {
    pub fn new() -> io::Result<Self> {
        Self::con(|p| p, FakeHttp::default())
    }

    /// Con el guion de procesos y la red que diga la prueba.
    pub fn con(guion: impl FnOnce(FakeProc) -> FakeProc, http: FakeHttp) -> io::Result<Self> {
        Self::con_captura(guion, http, FakeCapture::default())
    }

    pub fn con_captura(
        guion: impl FnOnce(FakeProc) -> FakeProc,
        http: FakeHttp,
        captura: FakeCapture,
    ) -> io::Result<Self> {
        let temp = TempHome::new()?;
        let reloj = FakeClock::default();
        let proc = guion(FakeProc::new(reloj.clone()));
        let hop = hop_core::Hop {
            home: temp.home.clone(),
            clock: Arc::new(reloj.clone()),
            proc: Arc::new(proc.clone()),
            http: Arc::new(http.clone()),
            capture: Arc::new(captura.clone()),
        };
        Ok(Self {
            temp,
            captura,
            reloj,
            proc,
            http,
            hop,
        })
    }
}

/// Exe de Hades en el Steam de ejemplo, como lo muestran los procesos de Wine.
pub const EXE_HADES: &str = r"C:\Program Files (x86)\Steam\steamapps\common\Hades\Hades.exe";

impl HopFalso {
    /// Pedido del usuario (el juego lo abre Steam): encola `Steam.exe -shutdown` (Steam corre sin
    /// el entorno de la partida y se reinicia) y `Steam.exe steam://rungameid/…`, que deja `log`
    /// en el log de Steam; y muestra el proceso `exe` entre `desde` y `desde + dura` segundos de
    /// ahora. Steam tarda 60 s (del reloj falso) en dejar de verse al cerrarlo, porque el Steam de
    /// ejemplo sigue en la lista: el juego conviene que aparezca después.
    pub fn juego_por_steam(&self, exe: &str, desde: u64, dura: u64, log: &str) {
        let t = self.reloj.elapsed();
        let _ = self
            .proc
            .clone()
            .luego(ProcesoFalso::sale(0, Duration::ZERO))
            .luego(
                ProcesoFalso::sale(0, Duration::ZERO)
                    .escribe(self.hop.home.root().join("steam.log"), log.to_string()),
            )
            .con_proceso_entre(
                4242,
                exe,
                t + Duration::from_secs(desde),
                t + Duration::from_secs(desde + dura),
            );
    }
}

/// Deja en `home` un stack «instalado» solo con su manifiesto, para probar sin descargar nada.
pub fn stack_falso(home: &Home, id: &str) -> io::Result<hop_model::stack::Stack> {
    let s = hop_model::stack::Stack {
        id: id.to_string(),
        wine: "1.0".into(),
        traductor: hop_model::stack::Traductor::Dxvk,
        version_traductor: "2.0".into(),
        wine_bin: "wine/bin/wine".into(),
        componentes: Vec::new(),
    };
    let dir = home.stacks().join(id);
    std::fs::create_dir_all(&dir)?;
    let m = toml::to_string(&s).map_err(io::Error::other)?;
    std::fs::write(dir.join("stack.toml"), m)?;
    Ok(s)
}

/// Clave de firma fija de pruebas (semilla `[7; 32]`): solo para firmar `profiles.json` de prueba.
pub fn firmar_perfiles(json: &[u8]) -> (String, String) {
    use ed25519_dalek::{Signer, SigningKey};
    let k = SigningKey::from_bytes(&[7u8; 32]);
    let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
    (
        hex(&k.sign(json).to_bytes()),
        hex(k.verifying_key().as_bytes()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_proceso_falso_termina_cuando_avanza_el_reloj() -> io::Result<()> {
        let reloj = FakeClock::default();
        let proc =
            FakeProc::new(reloj.clone()).luego(ProcesoFalso::sale(20, Duration::from_secs(5)));
        let mut h = proc.spawn(&CommandSpec::default())?;
        assert_eq!(h.try_wait()?, None);
        reloj.sleep(Duration::from_secs(5));
        assert_eq!(h.try_wait()?, Some(20));
        Ok(())
    }

    #[test]
    fn un_proceso_colgado_solo_termina_al_matarlo() -> io::Result<()> {
        let reloj = FakeClock::default();
        let proc = FakeProc::new(reloj.clone()).luego(ProcesoFalso::colgado());
        let mut h = proc.spawn(&CommandSpec::default())?;
        reloj.sleep(Duration::from_secs(3600));
        assert_eq!(h.try_wait()?, None);
        h.kill()?;
        assert_eq!(h.try_wait()?, Some(-9));
        assert_eq!(proc.matados(), vec![h.pid()]);
        Ok(())
    }

    #[test]
    fn la_red_falsa_falla_con_urls_no_registradas() {
        let http = FakeHttp::default().con("https://a/x", b"hola".to_vec());
        assert_eq!(http.get("https://a/x").ok(), Some(b"hola".to_vec()));
        assert!(http.get("https://a/y").is_err());
        assert_eq!(http.pedidas().len(), 2);
    }

    #[test]
    fn el_home_temporal_no_es_el_real() -> io::Result<()> {
        let t = TempHome::new()?;
        assert!(!t.home.root().ends_with("Library/Hop"));
        assert_eq!(t.home.db(), t.home.root().join("hop.db"));
        Ok(())
    }
}
