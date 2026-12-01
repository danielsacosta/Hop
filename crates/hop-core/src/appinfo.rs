//! `appcache/appinfo.vdf` de Steam (pedido del usuario: nombre e imagen precisos de cada juego).
//!
//! Steam guarda ahí, en binario, lo que sabe de cada app de la cuenta: su nombre, su tipo (`Game`,
//! `Demo`, `Tool`, `Config`, `DLC`…) y las rutas de sus imágenes, que en los juegos recientes
//! llevan un hash (`<hash>/library_capsule.jpg`) y no se pueden adivinar desde el appid.
//!
//! Formato (versiones 28 y 29): cabecera `magic u32, universo u32` (+ `i64` con el desplazamiento
//! de la tabla de cadenas en la 29); por app `appid u32` (0 termina), `tamaño u32` y, dentro de
//! ese tamaño, `estado u32, actualizado u32, token u64, sha1[20], cambio u32, sha1[20]` y un
//! KeyValues binario. En la 29 las claves son índices en la tabla de cadenas; en la 28, cadenas.

use std::collections::BTreeMap;
use std::path::Path;

const V28: u32 = 0x0756_4428;
const V29: u32 = 0x0756_4429;
/// Bytes entre el tamaño de una app y su KeyValues.
const CABECERA_APP: usize = 4 + 4 + 8 + 20 + 4 + 20;
/// Imágenes de la tienda (el CDN acepta las rutas con y sin hash de `appinfo.vdf`).
pub const CDN: &str = "https://shared.steamstatic.com/store_item_assets/steam/apps";

/// Lo que Hop usa de una app.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct App {
    pub nombre: Option<String>,
    /// En minúsculas (`game`, `demo`, `tool`, `config`, `dlc`…).
    pub tipo: Option<String>,
    /// URL de la portada vertical (`library_capsule`) o, si no tiene, de la cabecera.
    pub portada: Option<String>,
}

impl App {
    /// Si es algo que se juega: juego, demo o mod. Sin tipo conocido, se asume que sí.
    pub fn es_juego(&self) -> bool {
        self.tipo
            .as_deref()
            .is_none_or(|t| matches!(t, "game" | "demo" | "mod"))
    }
}

/// Un valor del KeyValues binario (solo lo que Hop lee).
#[derive(Debug)]
enum Kv {
    Texto(String),
    Seccion(BTreeMap<String, Kv>),
    Entero(i32),
    Otro,
}

impl Kv {
    fn get(&self, k: &str) -> Option<&Kv> {
        match self {
            Kv::Seccion(m) => m.get(k),
            _ => None,
        }
    }
    fn texto(&self) -> Option<&str> {
        match self {
            Kv::Texto(s) => Some(s),
            _ => None,
        }
    }
    /// Imagen en inglés o, si no hay, en el primer idioma que tenga.
    fn imagen(&self) -> Option<&str> {
        match self {
            Kv::Texto(s) => Some(s),
            Kv::Seccion(m) => m
                .get("english")
                .and_then(Kv::texto)
                .or_else(|| m.values().find_map(Kv::texto)),
            Kv::Entero(_) | Kv::Otro => None,
        }
    }
}

struct Lector<'a> {
    d: &'a [u8],
    p: usize,
    cadenas: Option<Vec<String>>,
}

impl Lector<'_> {
    fn bytes(&mut self, n: usize) -> Option<&[u8]> {
        let b = self.d.get(self.p..self.p.checked_add(n)?)?;
        self.p += n;
        Some(b)
    }
    fn u8(&mut self) -> Option<u8> {
        self.bytes(1).map(|b| b[0])
    }
    fn u32(&mut self) -> Option<u32> {
        self.bytes(4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn cadena(&mut self) -> Option<String> {
        let fin = self.d.get(self.p..)?.iter().position(|&b| b == 0)?;
        let s = String::from_utf8_lossy(&self.d[self.p..self.p + fin]).into_owned();
        self.p += fin + 1;
        Some(s)
    }
    fn clave(&mut self) -> Option<String> {
        match &self.cadenas {
            Some(_) => {
                let i = self.u32()? as usize;
                self.cadenas.as_ref()?.get(i).cloned()
            }
            None => self.cadena(),
        }
    }
    /// Una sección hasta su marca de fin (8).
    fn seccion(&mut self, profundidad: u32) -> Option<BTreeMap<String, Kv>> {
        if profundidad > 64 {
            return None;
        }
        let mut m = BTreeMap::new();
        loop {
            let t = self.u8()?;
            if t == 8 {
                return Some(m);
            }
            let k = self.clave()?;
            let v = match t {
                0 => Kv::Seccion(self.seccion(profundidad + 1)?),
                1 => Kv::Texto(self.cadena()?),
                2 => Kv::Entero(
                    self.bytes(4)
                        .map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]))?,
                ),
                3 | 4 | 6 => {
                    self.bytes(4)?;
                    Kv::Otro
                }
                7 | 10 => {
                    self.bytes(8)?;
                    Kv::Otro
                }
                _ => return None,
            };
            m.insert(k, v);
        }
    }
}

/// Lee `appinfo.vdf`. Un archivo que falta o de otra versión da un mapa vacío; una app que no se
/// entiende se salta.
pub fn leer(archivo: &Path) -> BTreeMap<u32, App> {
    std::fs::read(archivo)
        .map(|d| parsear(&d))
        .unwrap_or_default()
}

pub fn parsear(d: &[u8]) -> BTreeMap<u32, App> {
    let mut apps = BTreeMap::new();
    let mut l = Lector {
        d,
        p: 0,
        cadenas: None,
    };
    let Some(magic) = l.u32() else {
        return apps;
    };
    if magic != V28 && magic != V29 {
        return apps;
    }
    l.p = 8;
    if magic == V29 {
        let Some(t) = l
            .bytes(8)
            .map(|b| u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]) as usize)
        else {
            return apps;
        };
        let mut c = Lector {
            d,
            p: t,
            cadenas: None,
        };
        let n = c.u32().unwrap_or(0);
        let cadenas: Vec<String> = (0..n).map_while(|_| c.cadena()).collect();
        l.cadenas = Some(cadenas);
    }
    loop {
        let (Some(appid), Some(tam)) = (l.u32(), l.u32()) else {
            break;
        };
        if appid == 0 {
            break;
        }
        let fin = l.p + tam as usize;
        l.p += CABECERA_APP;
        if let Some(raiz) = l.seccion(0).map(Kv::Seccion) {
            apps.insert(appid, app(appid, &raiz));
        }
        l.p = fin;
    }
    apps
}

fn app(appid: u32, raiz: &Kv) -> App {
    let Some(c) = raiz.get("appinfo").and_then(|a| a.get("common")) else {
        return App::default();
    };
    let ruta = c
        .get("library_assets_full")
        .and_then(|a| a.get("library_capsule"))
        .and_then(|a| a.get("image"))
        .and_then(Kv::imagen)
        .or_else(|| c.get("header_image").and_then(Kv::imagen));
    App {
        nombre: c.get("name").and_then(Kv::texto).map(str::to_string),
        tipo: c.get("type").and_then(Kv::texto).map(str::to_lowercase),
        portada: ruta.map(|r| format!("{CDN}/{appid}/{r}")),
    }
}

/// `appcache/packageinfo.vdf` (versiones 27 y 28): los paquetes (licencias) que Steam cargó para
/// la cuenta, cada uno con sus apps. El paquete 0 es el contenido gratuito de Steam que tiene
/// cualquier cuenta; los demás son lo que la cuenta tiene (supuesto: `licensecache`, la lista
/// exacta, va cifrado). Por paquete: `id u32` (`u32::MAX` termina), `sha1[20]`, `cambio u32`,
/// (`token u64` en la 28) y un KeyValues binario con claves en texto.
pub fn apps_de_la_cuenta(archivo: &Path) -> Vec<u32> {
    std::fs::read(archivo)
        .map(|d| apps_de_paquetes(&d))
        .unwrap_or_default()
}

const P27: u32 = 0x0656_5527;
const P28: u32 = 0x0656_5528;

pub fn apps_de_paquetes(d: &[u8]) -> Vec<u32> {
    let mut l = Lector {
        d,
        p: 0,
        cadenas: None,
    };
    let Some(magic) = l.u32() else {
        return Vec::new();
    };
    let token = match magic {
        P27 => 0,
        P28 => 8,
        _ => return Vec::new(),
    };
    l.p = 8;
    let mut apps = Vec::new();
    while let Some(id) = l.u32() {
        if id == u32::MAX {
            break;
        }
        if l.bytes(20 + 4 + token).is_none() {
            break;
        }
        let Some(raiz) = l.seccion(0) else { break };
        if id == 0 {
            continue;
        }
        for paquete in raiz.values() {
            if let Some(Kv::Seccion(ids)) = paquete.get("appids") {
                apps.extend(ids.values().filter_map(|v| match v {
                    Kv::Entero(n) => u32::try_from(*n).ok(),
                    _ => None,
                }));
            }
        }
    }
    apps.sort_unstable();
    apps.dedup();
    apps
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// KeyValues binario de prueba: (clave, valor) con valor texto o sección.
    enum V {
        T(&'static str),
        S(Vec<(&'static str, V)>),
    }

    struct Escritor {
        cadenas: Vec<String>,
        v29: bool,
    }

    impl Escritor {
        fn clave(&mut self, out: &mut Vec<u8>, k: &str) {
            if self.v29 {
                let i = match self.cadenas.iter().position(|c| c == k) {
                    Some(i) => i,
                    None => {
                        self.cadenas.push(k.into());
                        self.cadenas.len() - 1
                    }
                };
                out.extend((i as u32).to_le_bytes());
            } else {
                out.extend(k.as_bytes());
                out.push(0);
            }
        }
        fn seccion(&mut self, out: &mut Vec<u8>, campos: &[(&str, V)]) {
            for (k, v) in campos {
                match v {
                    V::T(s) => {
                        out.push(1);
                        self.clave(out, k);
                        out.extend(s.as_bytes());
                        out.push(0);
                    }
                    V::S(h) => {
                        out.push(0);
                        self.clave(out, k);
                        self.seccion(out, h);
                    }
                }
                // Un entero en medio, que se salta.
                out.push(2);
                self.clave(out, "n");
                out.extend(7u32.to_le_bytes());
            }
            out.push(8);
        }
    }

    fn archivo(v29: bool, apps: Vec<(u32, Vec<(&'static str, V)>)>) -> Vec<u8> {
        let mut e = Escritor {
            cadenas: Vec::new(),
            v29,
        };
        let mut cuerpo = Vec::new();
        for (id, campos) in apps {
            let mut kv = Vec::new();
            e.seccion(
                &mut kv,
                &[("appinfo", V::S(vec![("common", V::S(campos))]))],
            );
            cuerpo.extend(id.to_le_bytes());
            cuerpo.extend(((CABECERA_APP + kv.len()) as u32).to_le_bytes());
            cuerpo.extend(vec![0u8; CABECERA_APP]);
            cuerpo.extend(kv);
        }
        cuerpo.extend(0u32.to_le_bytes());
        let mut d = Vec::new();
        d.extend((if v29 { V29 } else { V28 }).to_le_bytes());
        d.extend(1u32.to_le_bytes());
        if v29 {
            let tabla = 16 + cuerpo.len();
            d.extend((tabla as u64).to_le_bytes());
        }
        d.extend(cuerpo);
        if v29 {
            d.extend((e.cadenas.len() as u32).to_le_bytes());
            for c in &e.cadenas {
                d.extend(c.as_bytes());
                d.push(0);
            }
        }
        d
    }

    fn ejemplo(v29: bool) -> BTreeMap<u32, App> {
        parsear(&archivo(
            v29,
            vec![
                (
                    1085660,
                    vec![
                        ("name", V::T("Destiny 2")),
                        ("type", V::T("Game")),
                        (
                            "library_assets_full",
                            V::S(vec![(
                                "library_capsule",
                                V::S(vec![(
                                    "image",
                                    V::S(vec![
                                        ("koreana", V::T("k/library_capsule_koreana.jpg")),
                                        ("english", V::T("1aa2/library_capsule.jpg")),
                                    ]),
                                )]),
                            )]),
                        ),
                    ],
                ),
                (
                    760,
                    vec![
                        ("name", V::T("Steam Screenshots")),
                        ("type", V::T("Config")),
                    ],
                ),
                (
                    268910,
                    vec![
                        ("name", V::T("Cuphead")),
                        ("type", V::T("game")),
                        ("header_image", V::S(vec![("english", V::T("header.jpg"))])),
                    ],
                ),
            ],
        ))
    }

    #[test]
    fn lee_nombre_tipo_y_portada_con_hash_en_las_dos_versiones() {
        for v29 in [true, false] {
            let a = ejemplo(v29);
            let d2 = &a[&1085660];
            assert_eq!(d2.nombre.as_deref(), Some("Destiny 2"));
            assert!(d2.es_juego());
            assert_eq!(
                d2.portada.as_deref(),
                Some(
                    "https://shared.steamstatic.com/store_item_assets/steam/apps/1085660/1aa2/library_capsule.jpg"
                ),
                "la portada en inglés, con su hash"
            );
            assert!(!a[&760].es_juego(), "Config no es un juego");
            assert!(
                a[&268910]
                    .portada
                    .as_deref()
                    .unwrap()
                    .ends_with("/268910/header.jpg"),
                "sin portada vertical, la cabecera"
            );
        }
    }

    #[test]
    fn un_archivo_roto_o_de_otra_version_no_falla() {
        assert!(parsear(b"").is_empty());
        assert!(parsear(&[0x27, 0x44, 0x56, 0x07, 1, 0, 0, 0]).is_empty());
        let mut d = archivo(true, vec![(10, vec![("name", V::T("x"))])]);
        d.truncate(40);
        assert!(parsear(&d).is_empty());
    }

    /// `packageinfo.vdf` v28 con (paquete, appids).
    fn paquetes(lista: &[(u32, &[u32])]) -> Vec<u8> {
        let mut d = Vec::new();
        d.extend(P28.to_le_bytes());
        d.extend(1u32.to_le_bytes());
        for (id, apps) in lista {
            d.extend(id.to_le_bytes());
            d.extend([0u8; 20 + 4 + 8]);
            d.push(0);
            d.extend(id.to_string().as_bytes());
            d.push(0);
            d.push(2);
            d.extend(b"packageid\0");
            d.extend(id.to_le_bytes());
            d.push(0);
            d.extend(b"appids\0");
            for (i, a) in apps.iter().enumerate() {
                d.push(2);
                d.extend(i.to_string().as_bytes());
                d.push(0);
                d.extend(a.to_le_bytes());
            }
            d.extend([8, 8, 8]);
        }
        d.extend(u32::MAX.to_le_bytes());
        d
    }

    #[test]
    fn las_apps_de_la_cuenta_salen_de_sus_paquetes_sin_el_gratuito() {
        let d = paquetes(&[
            (0, &[7, 440, 570]),
            (438992, &[1262560, 1271370]),
            (736589, &[268910]),
        ]);
        assert_eq!(apps_de_paquetes(&d), vec![268910, 1262560, 1271370]);
        assert!(apps_de_paquetes(b"").is_empty());
        assert!(apps_de_paquetes(&d[..30]).is_empty());
    }
}
