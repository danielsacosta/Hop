//! L4 (spec 10.4, F17): replay de trazas de apitrace dentro de un bottle con el stack que se
//! prueba. Las llamadas de control se comparan con su referencia de Windows (oráculo Imagen) y los
//! FPS del replay con la última corrida en verde (oráculo Rendimiento).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use hop_model::prueba::{EstadoPrueba, ResultadoPrueba};
use hop_model::stack::Componente;
use serde::Deserialize;

use crate::Hop;
use crate::launcher::{self, Destino, ErrorRun, Lanzamiento};
use crate::sondas::{con_arch, ruta_wine};
use crate::stacks::{self, ErrorStack};

const CATALOGO: &str = include_str!("../../../traces/catalogo.toml");
const HERRAMIENTAS: &str = include_str!("../catalogo/herramientas.toml");
const TIMEOUT: Duration = Duration::from_secs(900);

#[derive(Debug, thiserror::Error)]
pub enum ErrorTraza {
    #[error("la traza {0} no está en traces/catalogo.toml")]
    Desconocida(String),
    #[error(transparent)]
    Stack(#[from] ErrorStack),
    #[error(transparent)]
    Run(#[from] ErrorRun),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Traza {
    pub nombre: String,
    pub juego: String,
    pub motor: String,
    pub api: String,
    pub arch: String,
    pub archivo: String,
    /// Conjunto de llamadas de apitrace (`300,600`) cuyas capturas se comparan.
    pub llamadas_control: String,
    pub covers: Vec<String>,
}

#[derive(Deserialize)]
struct Catalogo {
    #[serde(default)]
    traza: Vec<Traza>,
}

#[derive(Deserialize)]
struct Herramienta {
    nombre: String,
    version: String,
    arch: String,
    url: String,
    sha256: String,
    bin: String,
}

#[derive(Deserialize)]
struct Herramientas {
    herramienta: Vec<Herramienta>,
}

pub fn catalogo() -> Vec<Traza> {
    toml::from_str::<Catalogo>(CATALOGO)
        .map(|c| c.traza)
        .unwrap_or_default()
}

/// Ids de las pruebas de L4 para `hop coverage`: `traza:<nombre>`.
pub fn pruebas() -> Vec<(String, String, Vec<String>)> {
    catalogo()
        .into_iter()
        .map(|t| {
            (
                format!("traza:{}", t.nombre),
                t.arch.clone(),
                con_arch(&t.covers, &t.arch),
            )
        })
        .collect()
}

pub fn carpeta_trazas(hop: &Hop) -> PathBuf {
    hop.home.root().join("trazas")
}

/// Carpeta de las capturas de referencia de una traza.
pub fn referencia(hop: &Hop, nombre: &str) -> PathBuf {
    carpeta_trazas(hop).join(nombre).join("referencia")
}

/// Instala apitrace para una arquitectura (como un componente de stack: descarga con sha256 y
/// extracción) y devuelve la carpeta de sus binarios.
pub fn apitrace(
    hop: &Hop,
    arch: &str,
    progreso: &mut dyn FnMut(&str, u64, Option<u64>),
) -> Result<PathBuf, ErrorTraza> {
    let hs = toml::from_str::<Herramientas>(HERRAMIENTAS)
        .map_err(|e| ErrorStack::Manifiesto(e.to_string()))?;
    let h = hs
        .herramienta
        .into_iter()
        .find(|h| h.nombre == "apitrace" && h.arch == arch)
        .ok_or_else(|| ErrorTraza::Desconocida(format!("apitrace {arch}")))?;
    let raiz = hop
        .home
        .root()
        .join("herramientas")
        .join(format!("apitrace-{}-{arch}", h.version));
    let bin = raiz.join(&h.bin);
    if !bin.join("d3dretrace.exe").is_file() {
        let c = Componente {
            nombre: h.nombre,
            version: h.version,
            url: h.url,
            sha256: h.sha256,
            destino: String::new(),
            fusionar: Vec::new(),
        };
        let archivo = stacks::descargar(hop, &c, progreso)?;
        stacks::extraer(hop, &archivo, &raiz)?;
    }
    Ok(bin)
}

/// `Rendered N frames in X secs, average of Y fps` de `d3dretrace --benchmark`.
pub fn fps_de_benchmark(salida: &str) -> Option<f64> {
    let i = salida.rfind("average of ")? + "average of ".len();
    salida[i..].split_whitespace().next()?.parse().ok()
}

fn sin_correr(t: &Traza, stack: &str, detalle: String) -> ResultadoPrueba {
    ResultadoPrueba {
        nivel: "L4".into(),
        id: format!("traza:{}", t.nombre),
        arch: t.arch.clone(),
        stack_id: stack.into(),
        run_id: String::new(),
        covers: con_arch(&t.covers, &t.arch),
        estado: EstadoPrueba::SinPruebaLocal,
        metricas: BTreeMap::new(),
        detalle,
    }
}

/// PNG → (ancho, alto, RGBA).
fn imagen(p: &Path) -> Option<(usize, usize, Vec<u8>)> {
    let bytes = std::fs::read(p).ok()?;
    let mut dec = png::Decoder::new(std::io::Cursor::new(&bytes));
    dec.set_transformations(
        png::Transformations::normalize_to_color8() | png::Transformations::ALPHA,
    );
    let info = dec.read_header_info().ok()?;
    let (w, h) = (info.width as usize, info.height as usize);
    let rgba = crate::capture::rgba(&bytes).ok()?;
    Some((w, h, rgba))
}

/// FPS de la última corrida en verde de esta traza en este stack (la base del oráculo de
/// rendimiento, 10.6).
fn fps_base(hop: &Hop, id: &str, stack: &str) -> Vec<f64> {
    let mut v: Vec<(String, f64)> = crate::conformance::resultados(hop)
        .into_iter()
        .filter(|r| r.id == id && r.stack_id == stack && r.estado == EstadoPrueba::Verde)
        .filter_map(|r| r.metricas.get("fps").map(|f| (r.run_id.clone(), *f)))
        .collect();
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v.into_iter().rev().take(3).map(|(_, f)| f).collect()
}

/// `hop trace run <nombre>`: repite la traza con el stack, compara sus llamadas de control con la
/// referencia y deja su `resultado.json`. Con `guardar_referencia` las capturas pasan a ser la
/// referencia (para una traza propia; las de juegos vienen de Windows).
pub fn correr(
    hop: &Hop,
    nombre: &str,
    stack: &str,
    guardar_referencia: bool,
) -> Result<ResultadoPrueba, ErrorTraza> {
    let t = catalogo()
        .into_iter()
        .find(|t| t.nombre == nombre)
        .ok_or_else(|| ErrorTraza::Desconocida(nombre.into()))?;
    let id = format!("traza:{}", t.nombre);
    let archivo = carpeta_trazas(hop).join(&t.archivo);
    if !archivo.is_file() {
        return Ok(sin_correr(
            &t,
            stack,
            format!("falta HOP_HOME/trazas/{}", t.archivo),
        ));
    }
    let refs = referencia(hop, &t.nombre);
    if !guardar_referencia && !refs.is_dir() {
        return Ok(sin_correr(
            &t,
            stack,
            format!(
                "falta la referencia de Windows en HOP_HOME/trazas/{}/referencia",
                t.nombre
            ),
        ));
    }
    let bin = apitrace(hop, &t.arch, &mut |_, _, _| {})?;
    let retrace = bin.join("d3dretrace.exe");
    let lanzar = |args: Vec<String>| {
        launcher::correr(
            hop,
            &Lanzamiento {
                exe: retrace.clone(),
                args,
                destino: Destino::StackEfimero(stack.into()),
                duracion: None,
                timeout: TIMEOUT,
                env: BTreeMap::new(),
            },
        )
    };
    // 1 · capturas de las llamadas de control (a una carpeta de paso; después, a la corrida).
    let paso = hop.home.runs().join(format!(".trazas-{}", t.nombre));
    if paso.exists() {
        std::fs::remove_dir_all(&paso)?;
    }
    std::fs::create_dir_all(&paso)?;
    let run = lanzar(vec![
        format!("--snapshot-prefix={}/", ruta_wine(&paso)),
        format!("--snapshot={}", t.llamadas_control),
        ruta_wine(&archivo),
    ])?;
    let frames_run = launcher::carpeta(hop, &run.run_id).join("frames");
    std::fs::create_dir_all(&frames_run)?;
    for e in std::fs::read_dir(&paso)? {
        let e = e?;
        std::fs::rename(e.path(), frames_run.join(e.file_name()))?;
    }
    std::fs::remove_dir_all(&paso)?;
    // 2 · FPS del replay.
    let bench = lanzar(vec!["--benchmark".into(), ruta_wine(&archivo)])?;
    let fps = fps_de_benchmark(&std::fs::read_to_string(&bench.log).unwrap_or_default());

    let mut capturas: Vec<PathBuf> = std::fs::read_dir(&frames_run)?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "png"))
        .collect();
    capturas.sort();
    let mut metricas = BTreeMap::new();
    if let Some(f) = fps {
        metricas.insert("fps".into(), f);
    }
    metricas.insert("capturas".into(), capturas.len() as f64);
    let (estado, detalle) = if capturas.is_empty() {
        (
            EstadoPrueba::Rojo,
            format!("d3dretrace no dejó capturas (código {:?})", run.exit_code),
        )
    } else if guardar_referencia {
        std::fs::create_dir_all(&refs)?;
        for c in &capturas {
            if let Some(n) = c.file_name() {
                std::fs::copy(c, refs.join(n))?;
            }
        }
        (
            EstadoPrueba::Verde,
            format!("{} capturas guardadas como referencia", capturas.len()),
        )
    } else {
        let u = hop_oracle::umbrales();
        let mut peor: Option<f64> = None;
        let mut fallas = Vec::new();
        for c in &capturas {
            let Some(n) = c.file_name() else { continue };
            let (Some((w, h, a)), Some((wr, hr, b))) = (imagen(c), imagen(&refs.join(n))) else {
                fallas.push(format!("{} sin referencia", n.to_string_lossy()));
                continue;
            };
            if (w, h) != (wr, hr) {
                fallas.push(format!(
                    "{} de {w}×{h} y la referencia de {wr}×{hr}",
                    n.to_string_lossy()
                ));
                continue;
            }
            let s = hop_oracle::ssim(&a, &b, w, h);
            peor = Some(peor.map_or(s, |p: f64| p.min(s)));
            if !hop_oracle::imagen(&u, &a, &b, w, h).verde {
                fallas.push(format!("{} SSIM {s:.4}", n.to_string_lossy()));
            }
        }
        if let Some(s) = peor {
            metricas.insert("ssim".into(), s);
        }
        let base = fps_base(hop, &id, stack);
        let rend = fps.map(|f| hop_oracle::rendimiento(&u, f, f, &base, &base));
        if let Some(r) = rend.as_ref().filter(|r| !r.verde) {
            fallas.push(r.detalle.clone());
        }
        if fallas.is_empty() {
            (
                EstadoPrueba::Verde,
                format!(
                    "SSIM mínimo {:.4}{}",
                    peor.unwrap_or(1.0),
                    fps.map_or(String::new(), |f| format!(" · {f:.0} fps"))
                ),
            )
        } else {
            (EstadoPrueba::Rojo, fallas.join(" · "))
        }
    };
    let r = ResultadoPrueba {
        nivel: "L4".into(),
        id,
        arch: t.arch.clone(),
        stack_id: stack.into(),
        run_id: run.run_id.clone(),
        covers: con_arch(&t.covers, &t.arch),
        estado,
        metricas,
        detalle,
    };
    crate::conformance::guardar(hop, &r)?;
    Ok(r)
}
