//! Sondas (spec 10.3): catálogo (10.3.2) y evaluación de `probe-result.json` con los oráculos de
//! 10.6. `hop run` reconoce una sonda por el nombre del exe (`hop-probe-*`).

use std::path::Path;

use hop_model::prueba::{EstadoPrueba, ResultadoSonda, Veredicto};
use hop_model::run::{FinRun, Run};
use hop_model::stack::Traductor;
use serde::Deserialize;

use crate::profiles::traductor_de;

const CATALOGO: &str = include_str!("../../../probes/catalogo.toml");

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Sonda {
    pub id: String,
    pub binario: String,
    pub nivel: String,
    pub arquitecturas: Vec<String>,
    pub covers: Vec<String>,
    /// Si la sonda solo corre con ciertos traductores (D3D12 con D3DMetal).
    #[serde(default)]
    pub traductores: Vec<Traductor>,
}

#[derive(Deserialize)]
struct Catalogo {
    sonda: Vec<Sonda>,
}

/// Las sondas del catálogo, en el orden de construcción de 10.3.3.
pub fn catalogo() -> Vec<Sonda> {
    toml::from_str::<Catalogo>(CATALOGO)
        .map(|c| c.sonda)
        .unwrap_or_default()
}

/// La sonda de un exe por su nombre (`hop-probe-gfx-d3d11-basic_scene.exe`).
pub fn de_exe(exe: &Path) -> Option<Sonda> {
    let stem = exe.file_stem()?.to_string_lossy().to_string();
    catalogo().into_iter().find(|s| s.binario == stem)
}

/// Carpeta donde la sonda escribe su resultado, dentro de la corrida.
pub fn carpeta_salida(run_dir: &Path) -> std::path::PathBuf {
    run_dir.join("sonda")
}

/// La ruta Unix vista desde Wine (unidad Z:).
pub fn ruta_wine(p: &Path) -> String {
    format!("Z:{}", p.display())
}

#[derive(Deserialize)]
struct ProbeResult {
    probe: String,
    arch: String,
    covers: Vec<String>,
    ok: bool,
    #[serde(default)]
    detalle: String,
    #[serde(default)]
    pendiente_runner: bool,
    frame_png: Option<String>,
    fps_p50: Option<f64>,
    fps_p1: Option<f64>,
    #[serde(default)]
    frametime_ms: Vec<f64>,
}

/// Evalúa la corrida de una sonda con los oráculos que le aplican (L3: proceso, sin errores,
/// imagen; rendimiento solo con corridas de main, que no hay en una Mac de desarrollo).
pub fn evaluar(s: &Sonda, r: &Run, run_dir: &Path) -> ResultadoSonda {
    let u = hop_oracle::umbrales();
    let traductor = traductor_de(&r.stack_id);
    let base = |estado, detalle: String, oraculos, arch: &str| ResultadoSonda {
        probe: s.id.clone(),
        arch: arch.to_string(),
        stack_id: r.stack_id.clone(),
        covers: con_arch(&s.covers, arch),
        estado,
        oraculos,
        fps_p50: None,
        fps_p1: None,
        detalle,
    };
    let arch_exe = if r.exe.contains("i686") {
        "i386"
    } else {
        "x86_64"
    };
    if !s.traductores.is_empty() && !traductor.is_some_and(|t| s.traductores.contains(&t)) {
        return base(
            EstadoPrueba::SinStack,
            format!("necesita {:?}; el stack es {}", s.traductores, r.stack_id),
            Vec::new(),
            arch_exe,
        );
    }
    let dir = carpeta_salida(run_dir);
    let pr: Option<ProbeResult> = std::fs::read(dir.join("probe-result.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok());
    let Some(pr) = pr else {
        let detalle = format!(
            "la sonda no escribió probe-result.json (estado {:?}, código {:?})",
            r.estado, r.exit_code
        );
        return base(EstadoPrueba::Rojo, detalle, Vec::new(), arch_exe);
    };

    let mut oraculos = Vec::new();
    let salio_bien = r.estado == FinRun::Salio && r.exit_code == Some(0);
    oraculos.push(Veredicto {
        oraculo: "proceso".into(),
        verde: salio_bien && pr.ok,
        detalle: format!(
            "estado {:?}, código {:?}, ok {}{}",
            r.estado,
            r.exit_code,
            pr.ok,
            if pr.detalle.is_empty() {
                String::new()
            } else {
                format!(": {}", pr.detalle)
            }
        ),
    });
    // 10.3.2: el covers que escribe la sonda es el del catálogo.
    let mismo_covers = pr.probe == s.id && pr.covers == s.covers;
    oraculos.push(Veredicto {
        oraculo: "catalogo".into(),
        verde: mismo_covers,
        detalle: if mismo_covers {
            "covers igual al catálogo".into()
        } else {
            format!("la sonda dice {} {:?}", pr.probe, pr.covers)
        },
    });
    oraculos.push(hop_oracle::sin_errores(&u, &r.errores, &[]));
    if let Some(png) = &pr.frame_png {
        let rgba = std::fs::read(dir.join(png))
            .ok()
            .and_then(|b| crate::capture::rgba(&b).ok())
            .unwrap_or_default();
        oraculos.push(hop_oracle::imagen(
            &u,
            &rgba,
            &hop_oracle::escena_referencia(),
            256,
            256,
        ));
    }
    if !pr.frametime_ms.is_empty() {
        oraculos.push(hop_oracle::frames(&u, pr.frametime_ms.len() as u64));
    }
    let verde = oraculos.iter().all(|o| o.verde);
    let estado = match (verde, pr.pendiente_runner) {
        (false, _) => EstadoPrueba::Rojo,
        (true, true) => EstadoPrueba::PendienteRunner,
        (true, false) => EstadoPrueba::Verde,
    };
    ResultadoSonda {
        fps_p50: pr.fps_p50,
        fps_p1: pr.fps_p1,
        ..base(estado, pr.detalle.clone(), oraculos, &pr.arch)
    }
}

/// `covers` más la feature de la arquitectura de la corrida (10.3.1).
pub fn con_arch(covers: &[String], arch: &str) -> Vec<String> {
    let mut v = covers.to_vec();
    let a = format!("arch.{arch}");
    if !v.contains(&a) {
        v.push(a);
    }
    v
}
