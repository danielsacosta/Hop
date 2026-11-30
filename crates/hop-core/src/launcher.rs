//! Launcher (spec 6.1, 12.4): arma el entorno de Wine, lanza un exe en un bottle, lo vigila con
//! muestras de memoria y CPU, aplica `--duration` y `--timeout`, y deja la corrida en
//! `runs/<run_id>/run.json` (8.6). Los códigos de salida los decide el CLI con [`codigo`].

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use hop_model::Codigo;
use hop_model::bottle::{Bottle, TipoBottle};
use hop_model::run::{FinRun, Muestra, Run};

use crate::Hop;
use crate::bottles::{self, ErrorBottle};
use crate::wine;

/// P4 (decisión del usuario): con DXVK, MoltenVK reporta los FPS en el log de Wine cada
/// `MVK_CONFIG_PERFORMANCE_LOGGING_FRAME_COUNT` cuadros. Devuelve el último reporte, leyendo solo
/// la cola del log.
pub fn fps_del_log(log: &Path) -> Option<f32> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::File::open(log).ok()?;
    let largo = f.metadata().ok()?.len();
    f.seek(SeekFrom::Start(largo.saturating_sub(16 * 1024)))
        .ok()?;
    let mut cola = Vec::new();
    f.read_to_end(&mut cola).ok()?;
    fps_de_texto(&String::from_utf8_lossy(&cola))
}

/// El último `avg FPS: <n>` de un reporte de rendimiento de MoltenVK.
pub fn fps_de_texto(t: &str) -> Option<f32> {
    const MARCA: &str = "avg FPS: ";
    let i = t.rfind(MARCA)? + MARCA.len();
    let n: String = t[i..]
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    n.parse().ok()
}

/// Cuánto se espera entre muestras.
const MUESTREO: Duration = Duration::from_secs(1);
/// Líneas `err:` que se guardan en `run.json`.
const MAX_ERRORES: usize = 50;

#[derive(Debug, thiserror::Error)]
pub enum ErrorRun {
    #[error("el ejecutable {0} no existe")]
    NoExiste(String),
    #[error("la corrida {0} no existe")]
    RunNoExiste(String),
    #[error(transparent)]
    Bottle(#[from] ErrorBottle),
    #[error("run.json inválido: {0}")]
    Json(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// Dónde corre.
#[derive(Debug, Clone)]
pub enum Destino {
    /// Un bottle que ya existe.
    Bottle(String),
    /// Un bottle de sonda nuevo con este stack, que se borra al terminar (8.2 `probe`).
    StackEfimero(String),
    /// Un bottle compartido con procesos que siguen después del juego (el de Steam, P1): al
    /// terminar no se cierra su wineserver.
    Compartido(String),
}

/// Qué lanzar.
#[derive(Debug, Clone)]
pub struct Lanzamiento {
    pub exe: PathBuf,
    pub args: Vec<String>,
    pub destino: Destino,
    /// Ventana de observación: si el proceso sigue vivo al cumplirse, se cierra y cuenta como
    /// `vivo_al_final` (lo esperado en un juego).
    pub duracion: Option<Duration>,
    /// Límite duro para procesos que deben terminar solos: al pasarlo, se matan (código 30).
    pub timeout: Duration,
    /// Variables extra (perfil, traductor).
    pub env: BTreeMap<String, String>,
}

/// Código de salida del CLI para una corrida (7.2).
pub fn codigo(r: &Run) -> Codigo {
    // Una sonda en rojo es el 20 aunque haya salido con 0 (un oráculo la marcó).
    if r.sonda
        .as_ref()
        .is_some_and(|s| s.estado == hop_model::prueba::EstadoPrueba::Rojo)
        && r.estado == FinRun::Salio
    {
        return Codigo::Juego;
    }
    match (r.estado, r.exit_code) {
        (FinRun::Timeout, _) => Codigo::Timeout,
        (FinRun::Salio, Some(0)) | (FinRun::VivoAlFinal, _) | (FinRun::Forzado, _) => Codigo::Ok,
        (FinRun::Salio, _) => Codigo::Juego,
        (FinRun::Corriendo, _) => Codigo::Runtime,
    }
}

fn ahora(hop: &Hop) -> u64 {
    hop.clock
        .now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Carpeta de una corrida.
pub fn carpeta(hop: &Hop, run_id: &str) -> PathBuf {
    hop.home.runs().join(run_id)
}

fn id_libre(hop: &Hop) -> String {
    let base = format!("run-{}", ahora(hop));
    (1..)
        .map(|n| format!("{base}-{n}"))
        .find(|id| !carpeta(hop, id).exists())
        .unwrap_or(base)
}

pub fn leer(hop: &Hop, run_id: &str) -> Result<Run, ErrorRun> {
    let p = carpeta(hop, run_id).join("run.json");
    if !p.exists() {
        return Err(ErrorRun::RunNoExiste(run_id.into()));
    }
    serde_json::from_slice(&std::fs::read(p)?).map_err(|e| ErrorRun::Json(e.to_string()))
}

pub fn guardar(hop: &Hop, r: &Run) -> Result<(), ErrorRun> {
    let j = serde_json::to_vec_pretty(r).map_err(|e| ErrorRun::Json(e.to_string()))?;
    let dir = carpeta(hop, &r.run_id);
    std::fs::create_dir_all(&dir)?;
    let tmp = dir.join("run.json.tmp");
    std::fs::write(&tmp, j)?;
    std::fs::rename(tmp, dir.join("run.json"))?;
    Ok(())
}

/// `hop run`: lanza, vigila hasta el final y devuelve la corrida ya guardada.
pub fn correr(hop: &Hop, l: &Lanzamiento) -> Result<Run, ErrorRun> {
    correr_avisando(hop, l, &mut |_| {})
}

/// Como [`correr`], y llama a `aviso` en cuanto la corrida existe (con su `run_id` y `pid`), antes
/// de esperar: la app lo usa para mostrar V5 mientras el juego corre.
pub fn correr_avisando(
    hop: &Hop,
    l: &Lanzamiento,
    aviso: &mut dyn FnMut(&Run),
) -> Result<Run, ErrorRun> {
    if !l.exe.exists() {
        return Err(ErrorRun::NoExiste(l.exe.display().to_string()));
    }
    // Wine corre con `cwd` en la carpeta del exe: una ruta relativa dejaría de apuntar al exe.
    let l = &Lanzamiento {
        exe: std::fs::canonicalize(&l.exe)?,
        ..l.clone()
    };
    let (bottle, efimero, compartido) = match &l.destino {
        Destino::Bottle(id) => (bottles::leer(hop, id)?, false, false),
        Destino::Compartido(id) => (bottles::leer(hop, id)?, false, true),
        Destino::StackEfimero(stack) => (
            bottles::crear(hop, stack, TipoBottle::Probe, None)?,
            true,
            false,
        ),
    };
    let r = correr_en(hop, l, &bottle, aviso);
    if !compartido {
        limpiar(hop, &bottle, efimero);
    }
    r
}

fn correr_en(
    hop: &Hop,
    l: &Lanzamiento,
    b: &Bottle,
    aviso: &mut dyn FnMut(&Run),
) -> Result<Run, ErrorRun> {
    let stack = bottles::stack_de(hop, b)?;
    let run_id = id_libre(hop);
    let dir = carpeta(hop, &run_id);
    std::fs::create_dir_all(&dir)?;
    let log = dir.join("stdout.log");
    let wine_log = dir.join("wine.log");

    let mut args = vec![l.exe.display().to_string()];
    args.extend(l.args.iter().cloned());
    // 10.3: una sonda escribe su resultado dentro de la corrida.
    let sonda = crate::sondas::de_exe(&l.exe);
    if sonda.is_some() {
        let salida = crate::sondas::carpeta_salida(&dir);
        std::fs::create_dir_all(&salida)?;
        args.extend(["--salida".to_string(), crate::sondas::ruta_wine(&salida)]);
    }
    let args_ref: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut c = wine::comando(wine::wine(hop, &stack), Path::new(&b.prefijo), &args_ref);
    // 10.6 «Sin errores»: solo el canal err: de Wine.
    c.env.insert("WINEDEBUG".into(), "-all,err+all".into());
    c.env.extend(l.env.clone());
    c.cwd = l.exe.parent().map(Path::to_path_buf);
    c.stdout = Some(log.clone());
    c.stderr = Some(wine_log.clone());

    let mut run = Run {
        run_id,
        exe: l.exe.display().to_string(),
        args: l.args.clone(),
        stack_id: stack.id.clone(),
        bottle_id: b.bottle_id.clone(),
        inicio: ahora(hop),
        fin: None,
        estado: FinRun::Corriendo,
        pid: None,
        exit_code: None,
        log: log.display().to_string(),
        wine_log: wine_log.display().to_string(),
        muestras: Vec::new(),
        errores: Vec::new(),
        capturas: Vec::new(),
        sonda: None,
        hop_commit: Some(env!("HOP_COMMIT").to_string()).filter(|c| !c.is_empty()),
    };

    let mut h = hop.proc.spawn(&c)?;
    run.pid = Some(h.pid());
    guardar(hop, &run)?;
    aviso(&run);
    let t0 = hop.clock.elapsed();
    let limite = l.duracion.unwrap_or(l.timeout);
    loop {
        if let Some(code) = h.try_wait()? {
            run.estado = FinRun::Salio;
            run.exit_code = Some(code);
            break;
        }
        let t = hop.clock.elapsed() - t0;
        if t >= limite {
            h.kill()?;
            run.estado = if l.duracion.is_some() {
                FinRun::VivoAlFinal
            } else {
                FinRun::Timeout
            };
            break;
        }
        if let Some((rss_kb, cpu)) = h.uso() {
            run.muestras.push(Muestra {
                t_s: t.as_secs_f64(),
                rss_kb,
                cpu,
                fps: fps_del_log(Path::new(&run.wine_log)),
            });
        }
        // Un `hop session kill` desde otro proceso marca la corrida como forzada.
        if leer(hop, &run.run_id).is_ok_and(|r| r.estado == FinRun::Forzado) {
            h.kill()?;
            run.estado = FinRun::Forzado;
            break;
        }
        run.capturas = leer(hop, &run.run_id)
            .map(|r| r.capturas)
            .unwrap_or_default();
        guardar(hop, &run)?;
        hop.clock.sleep(MUESTREO);
    }
    run.fin = Some(ahora(hop));
    run.capturas = leer(hop, &run.run_id)
        .map(|r| r.capturas)
        .unwrap_or(run.capturas);
    run.errores = errores_de_wine(&wine_log);
    run.sonda = sonda.map(|s| crate::sondas::evaluar(&s, &run, &dir));
    guardar(hop, &run)?;
    Ok(run)
}

/// Líneas del canal `err:` de Wine.
fn errores_de_wine(p: &Path) -> Vec<String> {
    std::fs::read_to_string(p)
        .unwrap_or_default()
        .lines()
        .filter(|l| l.contains("err:"))
        .take(MAX_ERRORES)
        .map(str::to_string)
        .collect()
}

/// Cierra el wineserver del bottle (no deja procesos de Wine vivos) y borra el bottle efímero.
fn limpiar(hop: &Hop, b: &Bottle, efimero: bool) {
    if efimero {
        let _ = bottles::borrar(hop, &b.bottle_id);
    } else if let Ok(stack) = bottles::stack_de(hop, b) {
        let c = wine::comando(
            wine::wineserver(hop, &stack),
            Path::new(&b.prefijo),
            &["-k"],
        );
        let _ = wine::correr(hop, &c, Duration::from_secs(30));
    }
}

/// `hop session kill` sobre una corrida: la marca como forzada y el launcher la cierra.
pub fn forzar_cierre(hop: &Hop, run_id: &str) -> Result<Run, ErrorRun> {
    let mut r = leer(hop, run_id)?;
    if r.estado == FinRun::Corriendo {
        r.estado = FinRun::Forzado;
        guardar(hop, &r)?;
    }
    Ok(r)
}

/// Ventanas del proceso de una corrida (el proceso de Wine o sus hijos con el mismo pid).
pub fn ventanas_de(hop: &Hop, r: &Run) -> std::io::Result<Vec<crate::ports::VentanaSistema>> {
    let Some(pid) = r.pid else {
        return Ok(Vec::new());
    };
    Ok(hop
        .capture
        .ventanas()?
        .into_iter()
        .filter(|v| v.pid == pid)
        .collect())
}

/// Si el proceso de la corrida sigue vivo (por `ps`, sin depender de `try_wait`).
pub fn vivo(r: &Run) -> bool {
    r.estado == FinRun::Corriendo
}

/// Duración en texto del CLI: `90s`, `2m`, `1h` o segundos sueltos.
pub fn parsear_duracion(s: &str) -> Option<Duration> {
    let (n, mult) = match s.chars().last()? {
        's' => (&s[..s.len() - 1], 1),
        'm' => (&s[..s.len() - 1], 60),
        'h' => (&s[..s.len() - 1], 3600),
        _ => (s, 1),
    };
    n.parse::<u64>().ok().map(|n| Duration::from_secs(n * mult))
}

/// «Volver al juego» (V5): trae la ventana del proceso al frente con System Events.
pub fn al_frente(hop: &Hop, run_id: &str) -> Result<Run, ErrorRun> {
    let r = leer(hop, run_id)?;
    if let Some(pid) = r.pid {
        let script = format!(
            "tell application \"System Events\" to set frontmost of (first process whose unix id is {pid}) to true"
        );
        let c = crate::ports::CommandSpec {
            program: "/usr/bin/osascript".into(),
            args: vec!["-e".into(), script],
            ..Default::default()
        };
        hop.proc.spawn(&c)?;
    }
    Ok(r)
}
