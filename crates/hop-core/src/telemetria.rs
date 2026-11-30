//! Telemetría opt-in (RF-53, RNF-05, F21). `hop report` arma el reporte anónimo de una sesión y
//! solo lo envía con `--send` y el ajuste `telemetria` aceptado. `hop telemetry pull` trae el mapa
//! agregado de `hop-telemetry`, que entra al veredicto como L6 (10.2) cuando un juego no tiene L5.
//!
//! El servidor se configura con `HOP_TELEMETRY_URL` (por ejemplo `https://telemetria.ejemplo/`):
//! la spec no fija dónde vive `hop-telemetry` (lo aloja el usuario).

use hop_model::prueba::{EstadoPrueba, ResultadoPrueba};
use hop_model::run::FinRun;
use hop_model::telemetria::{MapaTelemetria, Reporte};

use crate::Hop;
use crate::launcher;

/// Reportes mínimos de un juego para que la telemetría cuente en su veredicto (supuesto).
pub const MIN_REPORTES: u32 = 3;

#[derive(Debug, thiserror::Error)]
pub enum ErrorTelemetria {
    #[error("la telemetría no está aceptada (hop settings set telemetria true)")]
    NoAceptada,
    #[error("falta HOP_TELEMETRY_URL con la dirección de hop-telemetry")]
    SinServidor,
    #[error("la corrida {0} no es una partida")]
    NoEsPartida(String),
    #[error(transparent)]
    Run(#[from] launcher::ErrorRun),
    #[error(transparent)]
    Ajuste(#[from] crate::ajustes::ErrorAjuste),
    #[error("respuesta inválida de hop-telemetry: {0}")]
    Respuesta(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// Dirección base de `hop-telemetry`, terminada en `/`.
pub fn servidor() -> Option<String> {
    let u = std::env::var("HOP_TELEMETRY_URL").ok()?;
    let u = u.trim();
    if u.is_empty() {
        return None;
    }
    Some(if u.ends_with('/') {
        u.to_string()
    } else {
        format!("{u}/")
    })
}

/// Veredicto del oráculo genérico de una sesión: el de su prueba L5 si la hubo; si no, rojo si se
/// cerró con error al iniciar y verde si siguió viva al menos 90 s (oráculo «Proceso vivo»).
fn veredicto(hop: &Hop, r: &hop_model::run::Run) -> EstadoPrueba {
    if let Some(p) = crate::conformance::resultados(hop)
        .into_iter()
        .find(|p| p.run_id == r.run_id && p.nivel == "L5")
    {
        return p.estado;
    }
    let u = hop_oracle::umbrales();
    let vivo = r.fin.unwrap_or(r.inicio).saturating_sub(r.inicio);
    if crate::juegos::cerro_al_iniciar(r) {
        EstadoPrueba::Rojo
    } else if vivo >= u.proceso_vivo.segundos && r.estado != FinRun::Corriendo {
        EstadoPrueba::Verde
    } else {
        EstadoPrueba::SinPrueba
    }
}

/// `hop report <run_id>`: el reporte de una partida. Solo lleva appid, stack, traductor, si el
/// perfil fue cambiado, versión de Hop, veredicto, FPS y duración (RNF-05).
pub fn armar(hop: &Hop, run_id: &str) -> Result<Reporte, ErrorTelemetria> {
    let r = launcher::leer(hop, run_id)?;
    let d = crate::juegos::diagnostico(hop, run_id)
        .ok_or_else(|| ErrorTelemetria::NoEsPartida(run_id.into()))?;
    let mut fps: Vec<f64> = r
        .muestras
        .iter()
        .filter_map(|m| m.fps)
        .map(f64::from)
        .collect();
    fps.sort_by(f64::total_cmp);
    Ok(Reporte {
        appid: d.appid,
        stack_id: r.stack_id.clone(),
        traductor: crate::profiles::traductor_de(&r.stack_id),
        perfil_personalizado: d.perfil.personalizado,
        hop_version: env!("CARGO_PKG_VERSION").into(),
        veredicto: veredicto(hop, &r),
        fps_p50: fps.get(fps.len() / 2).copied(),
        duracion_s: r.fin.unwrap_or(r.inicio).saturating_sub(r.inicio),
    })
}

/// Envía el reporte a `hop-telemetry` (`POST /reportes`), solo con la telemetría aceptada.
pub fn enviar(hop: &Hop, reporte: &Reporte) -> Result<(), ErrorTelemetria> {
    if !crate::ajustes::leer(hop)?.telemetria {
        return Err(ErrorTelemetria::NoAceptada);
    }
    enviar_a(
        hop,
        &servidor().ok_or(ErrorTelemetria::SinServidor)?,
        reporte,
    )
}

/// Como [`enviar`], a una dirección dada (`base` termina en `/`).
pub fn enviar_a(hop: &Hop, base: &str, reporte: &Reporte) -> Result<(), ErrorTelemetria> {
    if !crate::ajustes::leer(hop)?.telemetria {
        return Err(ErrorTelemetria::NoAceptada);
    }
    let cuerpo = serde_json::to_vec(reporte).map_err(std::io::Error::other)?;
    hop.http.post_json(&format!("{base}reportes"), &cuerpo)?;
    Ok(())
}

fn archivo_mapa(hop: &Hop) -> std::path::PathBuf {
    hop.home.root().join("telemetria/mapa.json")
}

/// `hop telemetry pull`: trae `GET /mapa` y lo guarda en `HOP_HOME/telemetria/mapa.json`.
pub fn traer(hop: &Hop) -> Result<MapaTelemetria, ErrorTelemetria> {
    traer_de(hop, &servidor().ok_or(ErrorTelemetria::SinServidor)?)
}

/// Como [`traer`], de una dirección dada (`base` termina en `/`).
pub fn traer_de(hop: &Hop, base: &str) -> Result<MapaTelemetria, ErrorTelemetria> {
    let datos = hop.http.get(&format!("{base}mapa"))?;
    let mapa: MapaTelemetria =
        serde_json::from_slice(&datos).map_err(|e| ErrorTelemetria::Respuesta(e.to_string()))?;
    let a = archivo_mapa(hop);
    if let Some(d) = a.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(
        a,
        serde_json::to_vec_pretty(&mapa).map_err(std::io::Error::other)?,
    )?;
    Ok(mapa)
}

/// El mapa guardado como pruebas L6: verde si la mayoría de al menos `MIN_REPORTES` reportes lo
/// fueron, rojo si la mayoría fue roja (10.2: el mismo oráculo genérico que L5).
pub fn l6(hop: &Hop) -> Vec<ResultadoPrueba> {
    let Some(mapa) = std::fs::read(archivo_mapa(hop))
        .ok()
        .and_then(|d| serde_json::from_slice::<MapaTelemetria>(&d).ok())
    else {
        return Vec::new();
    };
    mapa.filas
        .into_iter()
        .filter(|f| f.reportes >= MIN_REPORTES)
        .filter_map(|f| {
            let estado = if f.verdes * 2 > f.reportes {
                EstadoPrueba::Verde
            } else if f.rojos * 2 > f.reportes {
                EstadoPrueba::Rojo
            } else {
                return None;
            };
            let mut metricas = std::collections::BTreeMap::new();
            metricas.insert("reportes".into(), f64::from(f.reportes));
            if let Some(p) = f.fps_p50 {
                metricas.insert("fps_p50".into(), p);
            }
            Some(ResultadoPrueba {
                nivel: "L6".into(),
                id: crate::veredictos::id_l5(f.appid),
                arch: String::new(),
                stack_id: f.stack_id,
                run_id: String::new(),
                covers: Vec::new(),
                estado,
                metricas,
                detalle: format!("{} reportes de usuarios", f.reportes),
            })
        })
        .collect()
}
