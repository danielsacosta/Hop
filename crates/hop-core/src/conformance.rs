//! L2 (spec 10.2, F15): las pruebas de conformance de Wine para d3d8, d3d9, d3d10core, d3d11 y
//! dxgi contra el traductor de cada stack. Cada prueba deja su `resultado.json` en su corrida.
//!
//! Las suites de Wine tienen fallas conocidas en cualquier traductor, así que una prueba da verde
//! si no se cae y no tiene más fallas que su línea base (`catalogo/l2-linea-base.toml`, una por
//! stack); sin línea base, solo con cero fallas (supuesto: la spec no fija el criterio de L2).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use hop_model::prueba::{EstadoPrueba, ResultadoPrueba};
use serde::Deserialize;

use crate::Hop;
use crate::launcher::{self, Destino, ErrorRun, Lanzamiento};
use crate::sondas::con_arch;

const CATALOGO: &str = include_str!("../catalogo/l2.toml");
const LINEA_BASE: &str = include_str!("../catalogo/l2-linea-base.toml");
/// winetest le da 120 s a cada prueba; bajo Rosetta, 300. Una que se cuelga (un deadlock del
/// loader de Wine) cuenta como caída.
const TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Debug, Clone, Deserialize)]
pub struct Suite {
    pub suite: String,
    pub nombres: Vec<String>,
    pub arquitecturas: Vec<String>,
    pub covers: Vec<String>,
}

#[derive(Deserialize)]
struct Catalogo {
    prueba: Vec<Suite>,
}

/// Las suites de L2.
pub fn catalogo() -> Vec<Suite> {
    toml::from_str::<Catalogo>(CATALOGO)
        .map(|c| c.prueba)
        .unwrap_or_default()
}

/// Ids de las pruebas de L2 con sus `covers` (con la feature de arquitectura): `suite:nombre@arch`.
pub fn pruebas() -> Vec<(String, String, Vec<String>)> {
    let mut v = Vec::new();
    for s in catalogo() {
        for n in &s.nombres {
            for a in &s.arquitecturas {
                v.push((
                    format!("{}:{n}", s.suite),
                    a.clone(),
                    con_arch(&s.covers, a),
                ));
            }
        }
    }
    v
}

/// Lo aceptado de una prueba en un stack: sus fallas conocidas y si ya se caía (o colgaba). Una
/// prueba que se cae igual que antes no empeora; una que antes terminaba y ahora se cae, sí.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, serde::Serialize)]
pub struct Linea {
    pub fallas: u32,
    #[serde(default)]
    pub se_cae: bool,
}

/// Línea base: stack → `suite:nombre@arch` → lo aceptado.
pub type LineaBase = BTreeMap<String, BTreeMap<String, Linea>>;

pub fn linea_base() -> LineaBase {
    toml::from_str(LINEA_BASE).unwrap_or_default()
}

/// Versión de Wine de un stack sin sufijo de parche (`wine-11.21-hop1+dxmt-0.80` → `11.21`).
fn version_wine(stack: &str) -> String {
    stack
        .trim_start_matches("wine-")
        .split('+')
        .next()
        .unwrap_or_default()
        .split('-')
        .next()
        .unwrap_or_default()
        .to_string()
}

/// Exe de una suite compilado por tools/wine-tests.sh.
pub fn exe(hop: &Hop, stack: &str, suite: &str, arch: &str) -> PathBuf {
    hop.home
        .root()
        .join("conformance")
        .join(format!("wine-{}", version_wine(stack)))
        .join(format!("{arch}-windows"))
        .join(format!("{suite}_test.exe"))
}

/// Lo que cuenta la salida de una prueba de Wine.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Conteo {
    pub ejecutadas: Option<u32>,
    pub fallas: u32,
    pub todo: u32,
    pub omitidas: u32,
    /// Sin la línea de resumen: el proceso se cayó antes de terminar.
    pub se_cayo: bool,
}

/// Lee la salida de `<suite>_test.exe <nombre>`. El resumen de Wine es
/// `<pid>:<nombre>: N tests executed (T marked as todo, F as flaky, X failures), S skipped.`
pub fn contar(salida: &str) -> Conteo {
    let mut c = Conteo {
        se_cayo: true,
        ..Conteo::default()
    };
    let mut fallas_lineas = 0;
    for l in salida.lines() {
        if l.contains(": Test failed:") || l.contains(": Test succeeded inside todo block") {
            fallas_lineas += 1;
        }
        let Some(i) = l.find(" tests executed (") else {
            continue;
        };
        let n = |t: &str| -> u32 {
            t.chars()
                .rev()
                .take_while(char::is_ascii_digit)
                .collect::<String>()
                .chars()
                .rev()
                .collect::<String>()
                .parse()
                .unwrap_or(0)
        };
        let resto = &l[i + " tests executed (".len()..];
        let numero = |marca: &str| -> u32 {
            resto
                .find(marca)
                .map(|j| n(resto[..j].trim_end()))
                .unwrap_or(0)
        };
        c.ejecutadas = Some(c.ejecutadas.unwrap_or(0) + n(l[..i].trim_end()));
        c.todo += numero(" marked as todo");
        c.fallas += numero(" failure");
        c.omitidas += numero(" skipped");
        c.se_cayo = false;
    }
    if c.se_cayo {
        c.fallas = fallas_lineas;
    }
    c
}

/// Estado de una prueba contra su línea base: verde si no empeora (sin línea base, solo si termina
/// sin fallas).
pub fn estado(c: &Conteo, base: Option<Linea>) -> EstadoPrueba {
    let b = base.unwrap_or(Linea {
        fallas: 0,
        se_cae: false,
    });
    let empeora = (c.se_cayo && !b.se_cae) || c.fallas > b.fallas;
    if empeora {
        EstadoPrueba::Rojo
    } else {
        EstadoPrueba::Verde
    }
}

fn texto_base(b: Option<Linea>) -> String {
    match b {
        None => "—".into(),
        Some(Linea {
            fallas,
            se_cae: true,
        }) => format!("se cae tras {fallas}"),
        Some(Linea { fallas, .. }) => fallas.to_string(),
    }
}

/// `hop conformance`: corre las pruebas de L2 de un stack (solo las de `filtro`, una suite, si se
/// da), cada una en un bottle efímero, y deja su `resultado.json`.
pub fn correr(
    hop: &Hop,
    stack: &str,
    filtro: Option<&str>,
    aviso: &mut dyn FnMut(&ResultadoPrueba),
) -> Result<Vec<ResultadoPrueba>, ErrorRun> {
    let base = linea_base();
    let base = base.get(stack);
    let mut v = Vec::new();
    for (id, arch, covers) in pruebas() {
        let (suite, nombre) = id.split_once(':').unwrap_or((&id, &id));
        if filtro.is_some_and(|f| f != suite) {
            continue;
        }
        let exe = exe(hop, stack, suite, &arch);
        let clave = format!("{id}@{arch}");
        let r = if !exe.is_file() {
            ResultadoPrueba {
                nivel: "L2".into(),
                id: id.clone(),
                arch: arch.clone(),
                stack_id: stack.into(),
                run_id: String::new(),
                covers,
                estado: EstadoPrueba::SinPruebaLocal,
                metricas: BTreeMap::new(),
                detalle: format!(
                    "falta HOP_HOME/{}: compilar con tools/wine-tests.sh",
                    exe.strip_prefix(hop.home.root()).unwrap_or(&exe).display()
                ),
            }
        } else {
            let run = launcher::correr(
                hop,
                &Lanzamiento {
                    exe: exe.clone(),
                    args: vec![nombre.to_string()],
                    destino: Destino::StackEfimero(stack.into()),
                    duracion: None,
                    timeout: TIMEOUT,
                    env: BTreeMap::new(),
                },
            )?;
            let c = contar(&std::fs::read_to_string(&run.log).unwrap_or_default());
            let b = base.and_then(|m| m.get(&clave)).copied();
            let mut metricas = BTreeMap::new();
            metricas.insert("fallas".into(), f64::from(c.fallas));
            metricas.insert("todo".into(), f64::from(c.todo));
            metricas.insert("omitidas".into(), f64::from(c.omitidas));
            if let Some(e) = c.ejecutadas {
                metricas.insert("ejecutadas".into(), f64::from(e));
            }
            if let Some(b) = b {
                metricas.insert("linea_base".into(), f64::from(b.fallas));
            }
            let detalle = if run.estado == hop_model::run::FinRun::Timeout {
                format!(
                    "se colgó: no terminó en {} s, tras {} fallas (línea base {})",
                    TIMEOUT.as_secs(),
                    c.fallas,
                    texto_base(b)
                )
            } else if c.se_cayo {
                format!(
                    "se cayó antes de terminar (código {:?}) tras {} fallas (línea base {})",
                    run.exit_code,
                    c.fallas,
                    texto_base(b)
                )
            } else {
                format!("{} fallas (línea base {})", c.fallas, texto_base(b))
            };
            let r = ResultadoPrueba {
                nivel: "L2".into(),
                id: id.clone(),
                arch: arch.clone(),
                stack_id: stack.into(),
                run_id: run.run_id.clone(),
                covers,
                estado: estado(&c, b),
                metricas,
                detalle,
            };
            guardar(hop, &r)?;
            r
        };
        aviso(&r);
        v.push(r);
    }
    Ok(v)
}

/// `runs/<run_id>/resultado.json`.
pub fn guardar(hop: &Hop, r: &ResultadoPrueba) -> std::io::Result<()> {
    let json = serde_json::to_string_pretty(r).map_err(std::io::Error::other)?;
    std::fs::write(
        launcher::carpeta(hop, &r.run_id).join("resultado.json"),
        json,
    )
}

/// Todos los `resultado.json` de `runs/` (L2, L4 y L5).
pub fn resultados(hop: &Hop) -> Vec<ResultadoPrueba> {
    let Ok(rd) = std::fs::read_dir(hop.home.runs()) else {
        return Vec::new();
    };
    rd.filter_map(Result::ok)
        .filter_map(|e| std::fs::read_to_string(e.path().join("resultado.json")).ok())
        .filter_map(|t| serde_json::from_str(&t).ok())
        .collect()
}

/// Escribe en `archivo` la línea base de `stack` con las fallas de estos resultados y si se
/// cayeron o colgaron (las que no corrieron no entran), conservando la de los demás stacks.
pub fn escribir_linea_base(
    archivo: &Path,
    stack: &str,
    resultados: &[ResultadoPrueba],
) -> std::io::Result<()> {
    let mut lb: LineaBase = std::fs::read_to_string(archivo)
        .ok()
        .and_then(|t| toml::from_str(&t).ok())
        .unwrap_or_default();
    let m = lb.entry(stack.into()).or_default();
    for r in resultados {
        if r.run_id.is_empty() {
            continue;
        }
        if let Some(f) = r.metricas.get("fallas") {
            let se_cae = r.detalle.starts_with("se cayó") || r.detalle.starts_with("se colgó");
            m.insert(
                format!("{}@{}", r.id, r.arch),
                Linea {
                    fallas: *f as u32,
                    se_cae,
                },
            );
        }
    }
    let t = toml::to_string(&lb).map_err(std::io::Error::other)?;
    std::fs::write(
        archivo,
        format!("# L2: fallas aceptadas por stack (hop conformance --linea-base).\n{t}"),
    )
}
