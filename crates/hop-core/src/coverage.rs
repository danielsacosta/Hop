//! `hop coverage` (spec 7.1, 9.3, 10.3.2): estado de cada feature de 9.2 según las sondas que la
//! cubren y sus corridas en `runs/`, y con `--dir` cuántos juegos usan cada feature.

use std::collections::BTreeMap;
use std::path::Path;

use hop_model::features::FEATURES;
use hop_model::prueba::{Cobertura, CoberturaFeature, EstadoPrueba, ResultadoSonda};

use crate::Hop;
use crate::launcher;
use crate::sondas;

/// Features sin sonda inicial que se cubren con L2, L4 y L5 (10.3.4).
const SIN_PRUEBA_LOCAL: &[&str] = &[
    "platform.steam_api",
    "platform.ea_app",
    "platform.ubisoft_connect",
    "platform.rockstar_launcher",
    "engine.unity",
    "engine.ue4",
    "engine.ue5",
    "engine.source",
    "engine.rage",
    "engine.idtech",
    "engine.gamemaker",
    "engine.godot",
    "drm.denuvo",
    "runtime.dotnet",
    "runtime.physx",
    "video.bink",
    "video.dshow",
    "audio.fmod",
    "audio.wwise",
    "audio.dsound",
    "input.dinput8",
    "input.rawinput",
];

/// (sonda, arquitectura, stack) → (inicio de la corrida, resultado).
type Resultados = BTreeMap<(String, String, String), (u64, ResultadoSonda)>;

/// Resultados de sonda en `runs/`, el último por (sonda, arquitectura, stack).
fn resultados(hop: &Hop) -> std::io::Result<Resultados> {
    let mut m = Resultados::new();
    let dir = hop.home.runs();
    if !dir.exists() {
        return Ok(m);
    }
    for e in std::fs::read_dir(dir)? {
        let id = e?.file_name().to_string_lossy().to_string();
        let Ok(r) = launcher::leer(hop, &id) else {
            continue;
        };
        let Some(s) = r.sonda else { continue };
        let k = (s.probe.clone(), s.arch.clone(), s.stack_id.clone());
        if m.get(&k).is_none_or(|(t, _)| r.inicio >= *t) {
            m.insert(k, (r.inicio, s));
        }
    }
    Ok(m)
}

/// Estado de una feature a partir de los estados de sus pruebas (9.3: verde solo si todas lo
/// están; una prueba que nunca corrió cuenta como no verde). Las que no aplican al stack
/// (`sin_stack`, D3D12 sin D3DMetal) no cuentan, salvo que no haya otras.
fn combinar(estados: &[EstadoPrueba]) -> EstadoPrueba {
    let aplican: Vec<EstadoPrueba> = estados
        .iter()
        .copied()
        .filter(|e| *e != EstadoPrueba::SinStack)
        .collect();
    if aplican.is_empty() {
        return if estados.is_empty() {
            EstadoPrueba::SinPrueba
        } else {
            EstadoPrueba::SinStack
        };
    }
    if aplican.contains(&EstadoPrueba::Rojo) {
        return EstadoPrueba::Rojo;
    }
    aplican.into_iter().max().unwrap_or(EstadoPrueba::SinPrueba)
}

/// Pruebas que no son sondas (L2, L4, L5): `(id, arquitectura, covers)`.
fn pruebas_genericas() -> Vec<(String, String, Vec<String>)> {
    let mut v = crate::conformance::pruebas();
    v.extend(crate::trazas::pruebas());
    v
}

/// `hop coverage`. Con `stack` evalúa ese stack; sin él, el mejor resultado de cada prueba en
/// cualquier stack. Con `dir`, escanea los juegos de esa carpeta (solo lectura).
pub fn cobertura(hop: &Hop, stack: Option<&str>, dir: Option<&Path>) -> std::io::Result<Cobertura> {
    let res = resultados(hop)?;
    let catalogo = sondas::catalogo();
    let genericas = pruebas_genericas();
    let res_genericos = crate::conformance::resultados(hop);
    let juegos = match dir {
        Some(d) => Some(escanear_juegos(d)?),
        None => None,
    };
    let mut features = Vec::new();
    for f in FEATURES.iter() {
        let mut pruebas = Vec::new();
        let mut estados = Vec::new();
        for s in &catalogo {
            for arch in &s.arquitecturas {
                if !sondas::con_arch(&s.covers, arch).contains(&f.id) {
                    continue;
                }
                pruebas.push(format!("{}@{arch}", s.id));
                let de_la_prueba = res
                    .iter()
                    .filter(|((p, a, st), _)| {
                        p == &s.id && a == arch && stack.is_none_or(|x| x == st)
                    })
                    .map(|(_, (_, r))| r.estado)
                    .min();
                estados.push(de_la_prueba.unwrap_or(EstadoPrueba::SinPrueba));
            }
        }
        for (id, arch, covers) in &genericas {
            if !covers.contains(&f.id) {
                continue;
            }
            pruebas.push(format!("{id}@{arch}"));
            // El último resultado de esa prueba en cada stack; el mejor de los stacks si no se pide uno.
            let mut ultimos: BTreeMap<&str, (&str, EstadoPrueba)> = BTreeMap::new();
            for r in res_genericos
                .iter()
                .filter(|r| &r.id == id && &r.arch == arch && stack.is_none_or(|x| x == r.stack_id))
            {
                let e = ultimos
                    .entry(r.stack_id.as_str())
                    .or_insert((r.run_id.as_str(), r.estado));
                if r.run_id.as_str() >= e.0 {
                    *e = (r.run_id.as_str(), r.estado);
                }
            }
            estados.push(
                ultimos
                    .values()
                    .map(|(_, e)| *e)
                    .min()
                    .unwrap_or(EstadoPrueba::SinPrueba),
            );
        }
        let estado = if pruebas.is_empty() {
            if SIN_PRUEBA_LOCAL.contains(&f.id.as_str()) {
                EstadoPrueba::SinPruebaLocal
            } else {
                EstadoPrueba::SinPrueba
            }
        } else {
            combinar(&estados)
        };
        let usan = juegos
            .as_ref()
            .map(|j| j.iter().filter(|fs| fs.contains(&f.id)).count() as u32);
        features.push(CoberturaFeature {
            id: f.id.clone(),
            bloqueante: f.bloqueante,
            pruebas,
            estado,
            juegos: usan,
        });
    }
    let verdes: Vec<&str> = features
        .iter()
        .filter(|f| f.estado == EstadoPrueba::Verde)
        .map(|f| f.id.as_str())
        .collect();
    let juegos_en_verde = juegos.as_ref().map(|j| {
        j.iter()
            .filter(|fs| {
                !fs.iter().any(|x| hop_model::es_bloqueante(x))
                    && fs.iter().all(|x| verdes.contains(&x.as_str()))
            })
            .count() as u32
    });
    Ok(Cobertura {
        stack_id: stack.map(str::to_string),
        verdes: verdes.len() as u32,
        total: features.len() as u32,
        juegos: juegos.as_ref().map(|j| j.len() as u32),
        juegos_en_verde,
        features,
    })
}

/// Un juego por subcarpeta: su `.exe` más grande (sin desinstaladores ni lanzadores de errores).
fn escanear_juegos(dir: &Path) -> std::io::Result<Vec<Vec<String>>> {
    let mut v = Vec::new();
    for e in std::fs::read_dir(dir)? {
        let d = e?.path();
        if !d.is_dir() {
            continue;
        }
        if let Some(exe) = crate::scan::exe_principal(&d)?
            && let Ok(s) = crate::scan::escanear(&exe)
        {
            v.push(s.features);
        }
    }
    Ok(v)
}
