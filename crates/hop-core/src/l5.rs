//! L5 (spec 10.2, 10.5, 10.6, 11.6, F20): un juego real durante `--duration` con su script de
//! `scripts/<appid>.toml` (intros y menús por capturas y teclas) y los oráculos de juego: proceso
//! vivo, frames, pantalla válida, sin errores, memoria, audio y arranque. Lo corre el usuario con
//! sus juegos; el resultado alimenta el veredicto (9.4).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use hop_model::prueba::{EstadoPrueba, ResultadoPrueba, Veredicto};
use hop_model::run::Run;
use serde::{Deserialize, Serialize};

use crate::Hop;
use crate::juegos::{self, ErrorJuego};
use crate::launcher;
use crate::ports::CommandSpec;

/// Bits de diferencia de phash con los que una pantalla cuenta como el punto de control
/// (supuesto: la spec no fija el umbral; dHash de 64 bits).
pub const PHASH_MAX_DISTANCIA: u32 = 10;
/// Cuánto se espera un punto de control antes de darlo por perdido.
const ESPERA_PASO: Duration = Duration::from_secs(120);

/// `scripts/<appid>.toml` (11.6).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Script {
    pub appid: u32,
    #[serde(default)]
    pub recorded_by: String,
    #[serde(default)]
    pub stack: Option<String>,
    #[serde(default, rename = "step")]
    pub pasos: Vec<Paso>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Paso {
    /// `phash:<hex>`: espera una pantalla parecida.
    #[serde(default)]
    pub wait_for: Option<String>,
    /// `key:Escape`, `key:Return`, `key:a`…
    #[serde(default)]
    pub input: Option<String>,
    /// Segundos que se queda en el juego (para medir FPS).
    #[serde(default)]
    pub hold_s: Option<u64>,
}

pub fn leer_script(texto: &str) -> Result<Script, String> {
    toml::from_str(texto).map_err(|e| e.to_string())
}

/// Códigos de tecla de macOS para `key:<nombre>`; una letra o número va con `keystroke`.
fn codigo_tecla(nombre: &str) -> Option<u16> {
    Some(match nombre.to_ascii_lowercase().as_str() {
        "escape" | "esc" => 53,
        "return" | "enter" => 36,
        "space" => 49,
        "tab" => 48,
        "up" => 126,
        "down" => 125,
        "left" => 123,
        "right" => 124,
        "backspace" => 51,
        "f1" => 122,
        "f2" => 120,
        "f3" => 99,
        "f4" => 118,
        _ => return None,
    })
}

/// El AppleScript que manda `input` (`key:<nombre>`) al proceso del juego.
pub fn script_tecla(pid: u32, input: &str) -> Option<String> {
    let nombre = input.strip_prefix("key:")?;
    let accion = match codigo_tecla(nombre) {
        Some(c) => format!("key code {c}"),
        None if nombre.chars().count() == 1
            && nombre.chars().all(|c| c.is_ascii_alphanumeric()) =>
        {
            format!("keystroke \"{nombre}\"")
        }
        None => return None,
    };
    Some(format!(
        "tell application \"System Events\"\n set frontmost of (first process whose unix id is {pid}) to true\n {accion}\nend tell"
    ))
}

#[derive(Debug, thiserror::Error)]
pub enum ErrorEntrada {
    #[error("tecla desconocida: {0} (usa key:Escape, key:Return, key:a…)")]
    Tecla(String),
    #[error(transparent)]
    Run(#[from] launcher::ErrorRun),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// `hop session input <run_id> <key:…>`: manda una tecla a la ventana del juego (necesita el
/// permiso de Accesibilidad de macOS para la app que corre `hop`).
pub fn tecla(hop: &Hop, run_id: &str, input: &str) -> Result<Run, ErrorEntrada> {
    let r = launcher::leer(hop, run_id)?;
    let pid = r.pid.unwrap_or(0);
    let s = script_tecla(pid, input).ok_or_else(|| ErrorEntrada::Tecla(input.into()))?;
    let mut h = hop.proc.spawn(&CommandSpec {
        program: "/usr/bin/osascript".into(),
        args: vec!["-e".into(), s],
        ..Default::default()
    })?;
    while h.try_wait()?.is_none() {
        hop.clock.sleep(Duration::from_millis(50));
    }
    Ok(r)
}

/// Lo que dejó el script mientras el juego corría.
#[derive(Debug, Default, Clone)]
struct Recorrido {
    /// Pasos completados.
    pasos: usize,
    falla: Option<String>,
    /// Entropía de la última captura (pantalla válida).
    entropia: Option<f64>,
}

fn phash_de(hop: &Hop, run_id: &str) -> Option<(u64, f64)> {
    let c = crate::capture::capturar(hop, run_id).ok()?;
    Some((u64::from_str_radix(&c.phash, 16).ok()?, c.entropia))
}

/// Ejecuta el script contra la corrida mientras el juego corre.
fn recorrer(hop: &Hop, run_id: &str, s: &Script, rec: &Mutex<Recorrido>) {
    for (i, p) in s.pasos.iter().enumerate() {
        if let Some(w) = &p.wait_for {
            let Some(objetivo) = w
                .strip_prefix("phash:")
                .and_then(|h| u64::from_str_radix(h.trim_end_matches('…'), 16).ok())
            else {
                lock(rec).falla = Some(format!("paso {}: wait_for inválido {w}", i + 1));
                return;
            };
            let inicio = hop.clock.elapsed();
            loop {
                if let Some((h, e)) = phash_de(hop, run_id) {
                    lock(rec).entropia = Some(e);
                    if hop_oracle::distancia_phash(h, objetivo) <= PHASH_MAX_DISTANCIA {
                        break;
                    }
                }
                if hop.clock.elapsed() - inicio >= ESPERA_PASO {
                    lock(rec).falla = Some(format!(
                        "paso {}: no apareció la pantalla {w} en {} s",
                        i + 1,
                        ESPERA_PASO.as_secs()
                    ));
                    return;
                }
                hop.clock.sleep(Duration::from_secs(1));
            }
        }
        if let Some(input) = &p.input
            && let Err(e) = tecla(hop, run_id, input)
        {
            lock(rec).falla = Some(format!("paso {}: {e}", i + 1));
            return;
        }
        if let Some(s) = p.hold_s {
            hop.clock.sleep(Duration::from_secs(s));
            if let Some((_, e)) = phash_de(hop, run_id) {
                lock(rec).entropia = Some(e);
            }
        }
        lock(rec).pasos = i + 1;
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Frames que reportó MoltenVK (`reporting every: N frames`, uno por reporte).
pub fn frames_de_log(log: &str) -> Option<u64> {
    let mut total = 0u64;
    let mut hubo = false;
    for l in log.lines() {
        if let Some(i) = l.find("reporting every: ") {
            let n: String = l[i + 17..]
                .chars()
                .take_while(char::is_ascii_digit)
                .collect();
            total += n.parse::<u64>().unwrap_or(0);
            hubo = true;
        }
    }
    hubo.then_some(total)
}

/// Si el juego abrió un dispositivo de audio (con `+loaddll`, Wine anota el driver de CoreAudio).
pub fn abrio_audio(log: &str) -> bool {
    log.lines()
        .any(|l| l.contains("winecoreaudio") && (l.contains("Loaded") || l.contains("loaded")))
}

fn mediana(mut v: Vec<f64>) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(f64::total_cmp);
    Some(v[v.len() / 2])
}

/// Aplica los oráculos de L5 (10.6) a una corrida terminada.
pub fn evaluar(
    r: &Run,
    entropia: Option<f64>,
) -> (Vec<Veredicto>, Vec<String>, BTreeMap<String, f64>) {
    let u = hop_oracle::umbrales();
    let log = std::fs::read_to_string(&r.wine_log).unwrap_or_default();
    let mut v = Vec::new();
    let mut sin_dato = Vec::new();
    let mut m = BTreeMap::new();
    // Cuánto vivió: hasta que salió solo, o hasta el final de la corrida si lo cerró Hop.
    let vivo = r.fin.unwrap_or(r.inicio).saturating_sub(r.inicio) as f64;
    m.insert("vivo_s".into(), vivo);
    v.push(hop_oracle::proceso_vivo(&u, vivo));
    match frames_de_log(&log) {
        Some(n) => {
            m.insert("frames".into(), n as f64);
            v.push(hop_oracle::frames(&u, n));
        }
        None => sin_dato.push("frames (solo los reporta MoltenVK, con DXVK)".into()),
    }
    match entropia {
        Some(e) => {
            m.insert("entropia".into(), e);
            v.push(hop_oracle::pantalla_valida(&u, e));
        }
        None => {
            sin_dato.push("pantalla válida (sin captura: falta el permiso de grabación)".into())
        }
    }
    v.push(hop_oracle::sin_errores(&u, &r.errores, &[]));
    let muestras: Vec<(f64, u64)> = r.muestras.iter().map(|x| (x.t_s, x.rss_kb)).collect();
    if muestras.iter().any(|(t, _)| *t >= u.memoria.hasta_s) {
        v.push(hop_oracle::memoria(&u, &muestras));
    } else {
        sin_dato.push(format!(
            "memoria (la corrida no llegó a {} s)",
            u.memoria.hasta_s
        ));
    }
    let audio = abrio_audio(&log);
    v.push(Veredicto {
        oraculo: "audio".into(),
        verde: audio,
        detalle: if audio {
            "abrió el dispositivo de audio".into()
        } else {
            "no abrió ningún dispositivo de audio".into()
        },
    });
    match r.muestras.iter().find(|x| x.fps.is_some_and(|f| f > 0.0)) {
        Some(x) => {
            m.insert("primer_frame_s".into(), x.t_s);
            v.push(hop_oracle::arranque(&u, x.t_s));
        }
        None => sin_dato.push("arranque (sin reporte de FPS)".into()),
    }
    if let Some(p50) = mediana(
        r.muestras
            .iter()
            .filter_map(|x| x.fps)
            .map(f64::from)
            .collect(),
    ) {
        m.insert("fps_p50".into(), p50);
    }
    (v, sin_dato, m)
}

/// `hop l5 <appid>`: juega `duracion` con el script (si hay) y deja el resultado de L5.
pub fn correr(
    hop: &Hop,
    appid: u32,
    script: Option<Script>,
    duracion: Duration,
) -> Result<ResultadoPrueba, ErrorJuego> {
    let rec = Arc::new(Mutex::new(Recorrido::default()));
    let mut hilo = None;
    let r = juegos::jugar(hop, appid, Some(duracion), &mut |run| {
        let (hop, id, rec, script) = (hop.clone(), run.run_id.clone(), rec.clone(), script.clone());
        hilo = Some(std::thread::spawn(move || {
            if let Some(s) = &script {
                recorrer(&hop, &id, s, &rec);
            }
            // Pantalla válida: una captura cerca del final.
            if lock(&rec).entropia.is_none()
                && let Some((_, e)) = phash_de(&hop, &id)
            {
                lock(&rec).entropia = Some(e);
            }
        }));
    })?;
    if let Some(h) = hilo {
        let _ = h.join();
    }
    let rec = lock(&rec).clone();
    let (oraculos, sin_dato, mut metricas) = evaluar(&r, rec.entropia);
    let scan = juegos::exe(hop, appid)
        .ok()
        .and_then(|(exe, _)| crate::scan::escanear(&exe).ok());
    let mut fallas: Vec<String> = oraculos
        .iter()
        .filter(|o| !o.verde)
        .map(|o| format!("{}: {}", o.oraculo, o.detalle))
        .collect();
    if let Some(f) = &rec.falla {
        fallas.push(format!("script: {f}"));
    }
    if let Some(s) = &script {
        metricas.insert("pasos".into(), rec.pasos as f64);
        metricas.insert("pasos_total".into(), s.pasos.len() as f64);
    }
    let estado = if fallas.is_empty() {
        EstadoPrueba::Verde
    } else {
        EstadoPrueba::Rojo
    };
    let mut detalle = if fallas.is_empty() {
        "todos los oráculos en verde".to_string()
    } else {
        fallas.join(" · ")
    };
    if !sin_dato.is_empty() {
        detalle.push_str(&format!(" · sin dato: {}", sin_dato.join(", ")));
    }
    let res = ResultadoPrueba {
        nivel: "L5".into(),
        id: crate::veredictos::id_l5(appid),
        arch: scan
            .as_ref()
            .map(|s| s.arquitectura.clone())
            .unwrap_or_default(),
        stack_id: r.stack_id.clone(),
        run_id: r.run_id.clone(),
        covers: scan.map(|s| s.features).unwrap_or_default(),
        estado,
        metricas,
        detalle,
    };
    crate::conformance::guardar(hop, &res)?;
    let oraculos_json = serde_json::to_string_pretty(&oraculos).map_err(std::io::Error::other)?;
    std::fs::write(
        launcher::carpeta(hop, &r.run_id).join("oraculos.json"),
        oraculos_json,
    )?;
    Ok(res)
}
