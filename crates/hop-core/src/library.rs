//! Biblioteca de Steam (RF-03, RF-05, RF-10 a RF-16): lee `libraryfolders.vdf`, los
//! `appmanifest_*.acf` y el `localconfig.vdf` del usuario, y los mezcla con las marcas y los
//! metadatos guardados en `hop.db`.
//!
//! Nombre, tipo y portada de cada app salen también de `appcache/appinfo.vdf` ([`appinfo`]): lo
//! que no es un juego (herramientas, configuración, DLC) no se lista.
//!
//! Juegos no instalados (supuesto): los de la cuenta sin manifiesto, es decir los jugados
//! (`localconfig.vdf`) y los de los paquetes que Steam cargó para la cuenta
//! (`appcache/packageinfo.vdf`, [`appinfo::apps_de_la_cuenta`]). La lista exacta de compras
//! (`licensecache`) va cifrada y la API web de Steam pide una clave; no se usan.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use hop_model::steam::{Biblioteca, Descarga, Juego};

use crate::Hop;
use crate::appinfo;
use crate::state;
use crate::steam;
use crate::vdf::{self, Valor};

/// Apps de Steam que no son juegos (cliente, redistribuibles, herramientas).
const NO_JUEGOS: &[u32] = &[7, 228980, 1070560, 1391110, 1628350, 1826330, 2180100];

/// Bit de `StateFlags` de un juego completamente instalado.
const INSTALADO: u64 = 4;

#[derive(Debug, thiserror::Error)]
pub enum ErrorBiblioteca {
    #[error("Steam no está instalado")]
    SinSteam,
    #[error("{0}")]
    Vdf(#[from] vdf::ErrorVdf),
    #[error(transparent)]
    Estado(#[from] state::ErrorEstado),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// Ruta de Windows del bottle `steam` → ruta del Mac.
fn ruta_mac(hop: &Hop, p: &str) -> PathBuf {
    let p = p.replace('\\', "/");
    let prefijo = crate::bottles::carpeta(hop, "steam").join("prefix");
    match p.get(..2) {
        Some(u) if u.eq_ignore_ascii_case("c:") => {
            prefijo.join("drive_c").join(p[2..].trim_start_matches('/'))
        }
        // Wine monta la raíz del Mac en `Z:`.
        Some(u) if u.eq_ignore_ascii_case("z:") => {
            PathBuf::from("/").join(p[2..].trim_start_matches('/'))
        }
        Some(u) if u.ends_with(':') => prefijo
            .join("dosdevices")
            .join(u.to_lowercase())
            .join(p[2..].trim_start_matches('/')),
        _ => PathBuf::from(p),
    }
}

/// Ruta del Mac → ruta de Windows del bottle `steam` por la unidad `Z:` (la raíz del Mac),
/// escapada para un VDF.
fn ruta_z(p: &Path) -> String {
    format!("Z:{}", p.display()).replace('/', "\\\\")
}

/// RF-41 «Cambiar» carpeta de juegos (decisión del usuario): suma `carpeta` como biblioteca de
/// Steam, donde Steam ofrece instalar los juegos nuevos. Los juegos ya instalados no se mueven.
/// Steam reescribe `libraryfolders.vdf` al salir, así que se cierra antes de editarlo.
pub fn agregar_carpeta(hop: &Hop, carpeta: &Path) -> Result<(), ErrorBiblioteca> {
    let lf = steam::carpeta(hop).join("steamapps/libraryfolders.vdf");
    if !lf.is_file() {
        return Err(ErrorBiblioteca::SinSteam);
    }
    if !carpeta.is_absolute() || !carpeta.is_dir() {
        return Err(ErrorBiblioteca::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("{} no es una carpeta", carpeta.display()),
        )));
    }
    if steamapps(hop)?.contains(&carpeta.join("steamapps")) {
        return Ok(());
    }
    steam::cerrar(hop).map_err(|e| std::io::Error::other(e.to_string()))?;
    std::fs::create_dir_all(carpeta.join("steamapps"))?;
    let marca = carpeta.join("libraryfolder.vdf");
    if !marca.exists() {
        std::fs::write(
            marca,
            "\"libraryfolder\"\n{\n\t\"contentid\"\t\t\"0\"\n\t\"label\"\t\t\"\"\n}\n",
        )?;
    }
    let texto = std::fs::read_to_string(&lf)?;
    let d = vdf::parsear(&texto)?;
    let siguiente = d
        .get("libraryfolders")
        .map(Valor::hijos)
        .unwrap_or_default()
        .iter()
        .filter_map(|(k, _)| k.parse::<u32>().ok())
        .max()
        .map_or(0, |n| n + 1);
    let Some(cierre) = texto.rfind('}') else {
        return Err(vdf::ErrorVdf("libraryfolders.vdf sin cierre".into()).into());
    };
    let entrada = format!(
        "\t\"{siguiente}\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t\t\"label\"\t\t\"\"\n\t\t\"apps\"\n\t\t{{\n\t\t}}\n\t}}\n",
        ruta_z(carpeta)
    );
    std::fs::write(
        &lf,
        format!("{}{entrada}{}", &texto[..cierre], &texto[cierre..]),
    )?;
    Ok(())
}

/// Carpetas `steamapps` de todas las bibliotecas.
fn steamapps(hop: &Hop) -> Result<Vec<PathBuf>, ErrorBiblioteca> {
    let raiz = steam::carpeta(hop).join("steamapps");
    let mut v = vec![raiz.clone()];
    let lf = raiz.join("libraryfolders.vdf");
    if lf.is_file() {
        let d = vdf::parsear(&std::fs::read_to_string(lf)?)?;
        for (_, b) in d
            .get("libraryfolders")
            .map(Valor::hijos)
            .unwrap_or_default()
        {
            if let Some(p) = b.texto("path") {
                let s = ruta_mac(hop, p).join("steamapps");
                if !v.contains(&s) {
                    v.push(s);
                }
            }
        }
    }
    Ok(v)
}

struct Manifiesto {
    appid: u32,
    nombre: String,
    estado: u64,
    tamano: u64,
    a_bajar: u64,
    bajado: u64,
    carpeta: PathBuf,
}

fn manifiestos(hop: &Hop) -> Result<Vec<Manifiesto>, ErrorBiblioteca> {
    let mut v = Vec::new();
    for sa in steamapps(hop)? {
        let Ok(rd) = std::fs::read_dir(&sa) else {
            continue;
        };
        for e in rd {
            let p = e?.path();
            let n = p
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            if !(n.starts_with("appmanifest_") && n.ends_with(".acf")) {
                continue;
            }
            let d = vdf::parsear(&std::fs::read_to_string(&p)?)?;
            let Some(a) = d.get("AppState") else { continue };
            let Some(appid) = a.numero("appid") else {
                continue;
            };
            v.push(Manifiesto {
                appid: appid as u32,
                nombre: a.texto("name").unwrap_or_default().to_string(),
                estado: a.numero("StateFlags").unwrap_or(0),
                tamano: a.numero("SizeOnDisk").unwrap_or(0),
                a_bajar: a.numero("BytesToDownload").unwrap_or(0),
                bajado: a.numero("BytesDownloaded").unwrap_or(0),
                carpeta: sa
                    .join("common")
                    .join(a.texto("installdir").unwrap_or_default()),
            });
        }
    }
    v.sort_by_key(|m| m.appid);
    Ok(v)
}

/// (minutos jugados, última vez) por appid, del `localconfig.vdf` modificado más tarde.
fn uso_steam(hop: &Hop) -> Result<BTreeMap<u32, (u64, Option<u64>)>, ErrorBiblioteca> {
    let mut m = BTreeMap::new();
    let ud = steam::carpeta(hop).join("userdata");
    let Ok(rd) = std::fs::read_dir(&ud) else {
        return Ok(m);
    };
    let mut configs: Vec<PathBuf> = rd
        .filter_map(|e| e.ok())
        .map(|e| e.path().join("config/localconfig.vdf"))
        .filter(|p| p.is_file())
        .collect();
    configs.sort_by_key(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok());
    let Some(lc) = configs.last() else {
        return Ok(m);
    };
    let d = vdf::parsear(&std::fs::read_to_string(lc)?)?;
    let apps = d.ruta(&["UserLocalConfigStore", "Software", "Valve", "Steam", "apps"]);
    for (id, a) in apps.map(Valor::hijos).unwrap_or_default() {
        if let Ok(id) = id.parse::<u32>() {
            m.insert(
                id,
                (
                    a.numero("Playtime").unwrap_or(0),
                    a.numero("LastPlayed").filter(|t| *t > 0),
                ),
            );
        }
    }
    Ok(m)
}

fn descarga(m: &Manifiesto) -> Option<Descarga> {
    (m.a_bajar > 0 && m.bajado < m.a_bajar).then(|| Descarga {
        appid: m.appid,
        nombre: m.nombre.clone(),
        bytes: m.bajado,
        total: m.a_bajar,
        porcentaje: (m.bajado * 100 / m.a_bajar) as u32,
    })
}

/// Descargas en curso (RF-05).
pub fn descargas(hop: &Hop) -> Result<Vec<Descarga>, ErrorBiblioteca> {
    Ok(manifiestos(hop)?.iter().filter_map(descarga).collect())
}

/// Nombre, desarrollador y género de la tienda de Steam, guardados en `hop.db`. Sin red, lo que
/// haya en caché.
fn metadatos(
    hop: &Hop,
    c: &rusqlite::Connection,
    appid: u32,
) -> Result<state::Metadatos, ErrorBiblioteca> {
    if let Some(m) = state::metadatos(c, appid)? {
        return Ok(m);
    }
    let Ok(b) = hop.http.get(&url_tienda(appid)) else {
        return Ok((None, None, None));
    };
    Ok(guardar_de_tienda(c, appid, &b)?.unwrap_or((None, None, None)))
}

fn url_tienda(appid: u32) -> String {
    format!("https://store.steampowered.com/api/appdetails?appids={appid}&l=spanish")
}

/// Guarda los metadatos de una respuesta de `appdetails`; `None` si no trae el juego.
fn guardar_de_tienda(
    c: &rusqlite::Connection,
    appid: u32,
    b: &[u8],
) -> Result<Option<state::Metadatos>, ErrorBiblioteca> {
    let Ok(j) = serde_json::from_slice::<serde_json::Value>(b) else {
        return Ok(None);
    };
    let d = &j[appid.to_string()]["data"];
    let Some(nombre) = d["name"].as_str() else {
        return Ok(None);
    };
    let dev = d["developers"][0].as_str();
    let genero = d["genres"][0]["description"].as_str();
    state::guardar_metadatos(c, appid, nombre, dev, genero)?;
    Ok(Some((
        Some(nombre.into()),
        dev.map(str::to_string),
        genero.map(str::to_string),
    )))
}

/// Pide a la tienda en paralelo los metadatos que faltan en `hop.db`: con toda la biblioteca de la
/// cuenta, de a uno el primer listado tardaría minutos. Sin red no guarda nada.
fn precargar_metadatos(
    hop: &Hop,
    c: &rusqlite::Connection,
    ids: &[u32],
) -> Result<(), ErrorBiblioteca> {
    let mut faltan = Vec::new();
    for &id in ids {
        if state::metadatos(c, id)?.is_none() {
            faltan.push(id);
        }
    }
    if faltan.is_empty() {
        return Ok(());
    }
    let trozo = faltan.len().div_ceil(8);
    let datos: Vec<(u32, Vec<u8>)> = std::thread::scope(|s| {
        let hilos: Vec<_> = faltan
            .chunks(trozo)
            .map(|ids| {
                s.spawn(move || {
                    ids.iter()
                        .filter_map(|&id| hop.http.get(&url_tienda(id)).ok().map(|b| (id, b)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        hilos
            .into_iter()
            .flat_map(|h| h.join().unwrap_or_default())
            .collect()
    });
    for (id, b) in datos {
        guardar_de_tienda(c, id, &b)?;
    }
    Ok(())
}

/// `hop library list`.
pub fn listar(hop: &Hop) -> Result<Biblioteca, ErrorBiblioteca> {
    if !steam::instalado(hop) {
        return Err(ErrorBiblioteca::SinSteam);
    }
    let c = state::abrir(hop)?;
    let uso = uso_steam(hop)?;
    let ms = manifiestos(hop)?;
    let mut mapa = Mapa::new(hop);
    let info = appinfo::leer(&steam::carpeta(hop).join("appcache/appinfo.vdf"));
    let es_juego =
        |id: u32| !NO_JUEGOS.contains(&id) && info.get(&id).is_none_or(appinfo::App::es_juego);
    let mut juegos = Vec::new();
    let mut vistos = Vec::new();
    for m in &ms {
        vistos.push(m.appid);
        if !es_juego(m.appid) {
            continue;
        }
        let mut j = juego(
            hop,
            &c,
            m.appid,
            Some(m),
            uso.get(&m.appid).copied(),
            info.get(&m.appid),
        )?;
        if j.instalado {
            let e = mapa.evaluar(m.appid, &m.carpeta);
            j.veredicto = e.as_ref().and_then(|e| e.veredicto);
            j.por_anticheat = e.is_some_and(|e| e.por_anticheat);
        }
        juegos.push(j);
    }
    // RF-03: los de la cuenta que no están instalados: los jugados (`localconfig.vdf`) y los de
    // sus paquetes, de los que solo se listan los que `appinfo.vdf` dice que son juegos.
    let cuenta = appinfo::apps_de_la_cuenta(&steam::carpeta(hop).join("appcache/packageinfo.vdf"));
    let mut otros: Vec<u32> = uso.keys().copied().collect();
    otros.extend(cuenta.into_iter().filter(|id| {
        info.get(id)
            .is_some_and(|i| i.tipo.is_some() && i.es_juego())
    }));
    otros.sort_unstable();
    otros.dedup();
    otros.retain(|&id| !vistos.contains(&id) && es_juego(id));
    precargar_metadatos(hop, &c, &otros)?;
    for id in otros {
        juegos.push(juego(
            hop,
            &c,
            id,
            None,
            uso.get(&id).copied(),
            info.get(&id),
        )?);
    }
    Ok(Biblioteca { juegos })
}

/// F18: lo que hace falta para el veredicto de cada juego, calculado una vez por listado.
struct Mapa<'a> {
    hop: &'a Hop,
    perfiles: Option<hop_model::perfil::Perfiles>,
    resultados: Vec<hop_model::prueba::ResultadoPrueba>,
    /// stack → features con todas sus pruebas en verde (9.3).
    verdes: std::collections::BTreeMap<String, Vec<String>>,
}

impl<'a> Mapa<'a> {
    fn new(hop: &'a Hop) -> Self {
        Self {
            hop,
            perfiles: crate::profiles::cargar(hop, crate::profiles::CLAVE_PUBLICA).ok(),
            resultados: {
                let mut r = crate::conformance::resultados(hop);
                r.extend(crate::telemetria::l6(hop));
                r
            },
            verdes: Default::default(),
        }
    }

    fn evaluar(&mut self, appid: u32, carpeta: &Path) -> Option<crate::veredictos::Evaluacion> {
        let scan = crate::veredictos::vector(self.hop, appid, carpeta)?;
        let stack = self
            .perfiles
            .as_ref()
            .and_then(|p| crate::profiles::resolver(self.hop, p, appid).ok())
            .map(|p| p.stack)
            .or_else(crate::stacks::por_defecto)
            .unwrap_or_default();
        if !self.verdes.contains_key(&stack) {
            let v = crate::coverage::cobertura(self.hop, Some(&stack), None)
                .map(|c| {
                    c.features
                        .into_iter()
                        .filter(|f| f.estado == hop_model::prueba::EstadoPrueba::Verde)
                        .map(|f| f.id)
                        .collect()
                })
                .unwrap_or_default();
            self.verdes.insert(stack.clone(), v);
        }
        let l5 = crate::veredictos::ultima_l5(&self.resultados, appid, &stack);
        Some(crate::veredictos::evaluar(&scan, l5, &self.verdes[&stack]))
    }
}

fn juego(
    hop: &Hop,
    c: &rusqlite::Connection,
    appid: u32,
    m: Option<&Manifiesto>,
    uso: Option<(u64, Option<u64>)>,
    info: Option<&appinfo::App>,
) -> Result<Juego, ErrorBiblioteca> {
    let (nombre, dev, genero) = metadatos(hop, c, appid)?;
    let marcas = state::marcas(c, appid)?;
    let (min_hop, ultima_hop) = state::uso(c, appid)?;
    let (min_steam, ultima_steam) = uso.unwrap_or((0, None));
    let instalado = m.is_some_and(|m| m.estado & INSTALADO != 0);
    Ok(Juego {
        appid,
        nombre: m
            .map(|m| m.nombre.clone())
            .filter(|n| !n.is_empty())
            .or(nombre)
            .or_else(|| info.and_then(|i| i.nombre.clone()))
            .unwrap_or_else(|| format!("App {appid}")),
        desarrollador: dev,
        genero,
        instalado,
        tamano_bytes: m.map_or(0, |m| m.tamano),
        minutos_jugados: min_steam.max(min_hop),
        ultima_vez: ultima_steam.max(ultima_hop),
        favorito: marcas.favorito,
        oculto: marcas.oculto,
        avisar: marcas.avisar,
        veredicto: None,
        por_anticheat: false,
        descarga: m.and_then(descarga),
        carpeta: m
            .filter(|_| instalado)
            .map(|m| m.carpeta.display().to_string()),
        portada: info.and_then(|i| i.portada.clone()),
    })
}

/// Carpeta de un juego instalado.
pub fn carpeta_de(hop: &Hop, appid: u32) -> Result<Option<PathBuf>, ErrorBiblioteca> {
    Ok(manifiestos(hop)?
        .into_iter()
        .find(|m| m.appid == appid && m.estado & INSTALADO != 0)
        .map(|m| m.carpeta))
}

/// Ruta de Windows de un archivo del bottle `steam`, para pasarla a Wine.
pub fn ruta_windows(hop: &Hop, p: &Path) -> String {
    let drive_c = crate::bottles::carpeta(hop, "steam").join("prefix/drive_c");
    match p.strip_prefix(&drive_c) {
        Ok(r) => format!("C:\\{}", r.display().to_string().replace('/', "\\")),
        Err(_) => format!("Z:{}", p.display()),
    }
}

/// «Abrir carpeta del juego» (RF-32): la muestra en el Finder.
pub fn abrir(hop: &Hop, appid: u32) -> Result<PathBuf, ErrorBiblioteca> {
    let Some(d) = carpeta_de(hop, appid)? else {
        return Err(ErrorBiblioteca::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("el juego {appid} no está instalado"),
        )));
    };
    let c = crate::ports::CommandSpec {
        program: "/usr/bin/open".into(),
        args: vec![d.display().to_string()],
        ..Default::default()
    };
    hop.proc.spawn(&c)?;
    Ok(d)
}
