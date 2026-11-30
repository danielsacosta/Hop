//! Mapa, confianza y veredictos (spec 9.3, 9.4, RF-51, RF-52, F18). hop-scan analiza el exe de
//! cada juego instalado y guarda su vector en `HOP_HOME/scan/<appid>.json`; el veredicto sale de
//! sus features bloqueantes, de su prueba L5 si la hay y si no de la confianza del mapa.

use hop_model::prueba::{EstadoPrueba, ResultadoPrueba};
use hop_model::scan::Scan;
use hop_model::steam::VeredictoJuego;
use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::Hop;

/// Confianza mínima para «Debería funcionar» (9.4).
pub const CONFIANZA_MIN: f64 = 0.9;
/// FPS (p50) de L5 para «Funciona perfecto» y «Jugable» (9.4).
pub const FPS_PERFECTO: f64 = 60.0;
pub const FPS_JUGABLE: f64 = 30.0;

/// Vector guardado con lo que identifica al exe: si cambia el exe, se vuelve a escanear.
#[derive(Serialize, Deserialize)]
struct Guardado {
    exe: String,
    tamano: u64,
    modificado: u64,
    scan: Scan,
}

fn huella(exe: &Path) -> Option<(u64, u64)> {
    let m = std::fs::metadata(exe).ok()?;
    let t = m
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    Some((m.len(), t))
}

/// RF-51: el vector de features del exe principal de un juego instalado, desde la caché o
/// escaneándolo.
pub fn vector(hop: &Hop, appid: u32, carpeta: &Path) -> Option<Scan> {
    let exe = crate::scan::exe_principal(carpeta).ok()??;
    let (tamano, modificado) = huella(&exe)?;
    let archivo = hop.home.scan().join(format!("{appid}.json"));
    if let Some(g) = std::fs::read_to_string(&archivo)
        .ok()
        .and_then(|t| serde_json::from_str::<Guardado>(&t).ok())
        && g.exe == exe.display().to_string()
        && (g.tamano, g.modificado) == (tamano, modificado)
    {
        return Some(g.scan);
    }
    let scan = crate::scan::escanear(&exe).ok()?;
    let g = Guardado {
        exe: exe.display().to_string(),
        tamano,
        modificado,
        scan: scan.clone(),
    };
    if std::fs::create_dir_all(hop.home.scan()).is_ok()
        && let Ok(t) = serde_json::to_string(&g)
    {
        let _ = std::fs::write(archivo, t);
    }
    Some(scan)
}

/// 9.3: |F_juego ∩ F_verdes| / |F_juego|. Un juego sin features tiene confianza 0.
pub fn confianza(features: &[String], verdes: &[String]) -> f64 {
    if features.is_empty() {
        return 0.0;
    }
    let n = features.iter().filter(|f| verdes.contains(f)).count();
    n as f64 / features.len() as f64
}

/// 9.4. `l5`: estado y p50 de la última prueba L5 del juego, si corrió.
pub fn veredicto(
    bloqueantes: &[String],
    l5: Option<(EstadoPrueba, Option<f64>)>,
    confianza: f64,
) -> Option<VeredictoJuego> {
    if !bloqueantes.is_empty() {
        return Some(VeredictoJuego::NoCompatible);
    }
    match l5 {
        Some((EstadoPrueba::Rojo, _)) => Some(VeredictoJuego::NoCompatible),
        Some((EstadoPrueba::Verde, Some(fps))) if fps >= FPS_PERFECTO => {
            Some(VeredictoJuego::FuncionaPerfecto)
        }
        Some((EstadoPrueba::Verde, Some(fps))) if fps >= FPS_JUGABLE => {
            Some(VeredictoJuego::Jugable)
        }
        // L5 en verde por debajo de 30 FPS, o sin un estado concluyente: la tabla no da veredicto.
        Some(_) => None,
        None if confianza >= CONFIANZA_MIN => Some(VeredictoJuego::DeberiaFuncionar),
        // P5: nunca corrido y con confianza menor a 0,9, sin veredicto.
        None => None,
    }
}

/// Id de la prueba L5 de un juego (F20).
pub fn id_l5(appid: u32) -> String {
    format!("juego:{appid}")
}

/// La última prueba L5 de un juego en un stack; sin L5, la de telemetría (L6, F21), que usa el
/// mismo oráculo genérico.
pub fn ultima_l5<'a>(
    resultados: &'a [ResultadoPrueba],
    appid: u32,
    stack: &str,
) -> Option<&'a ResultadoPrueba> {
    let id = id_l5(appid);
    let de = |nivel: &str| {
        resultados
            .iter()
            .filter(|r| r.nivel == nivel && r.id == id && r.stack_id == stack)
            .max_by(|a, b| a.run_id.cmp(&b.run_id))
    };
    de("L5").or_else(|| de("L6"))
}

/// Lo que la biblioteca necesita de un juego instalado.
pub struct Evaluacion {
    pub veredicto: Option<VeredictoJuego>,
    /// «Anti-cheat: no compatible» (5.6): no compatible por una feature `drm` bloqueante.
    pub por_anticheat: bool,
    pub confianza: f64,
}

pub fn evaluar(scan: &Scan, l5: Option<&ResultadoPrueba>, verdes: &[String]) -> Evaluacion {
    let c = confianza(&scan.features, verdes);
    let l5 = l5.map(|r| (r.estado, r.metricas.get("fps_p50").copied()));
    Evaluacion {
        veredicto: veredicto(&scan.bloqueantes, l5, c),
        por_anticheat: scan.bloqueantes.iter().any(|b| b.starts_with("drm.")),
        confianza: c,
    }
}
