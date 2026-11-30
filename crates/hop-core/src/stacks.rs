//! Stacks (spec 8.1): instalar desde el catálogo con sha256 verificado y listar los instalados.
//! Un stack instalado nunca se edita (Regla 4): se instala en una carpeta temporal y se mueve
//! entera al final.

use std::io::Read;
use std::path::{Path, PathBuf};

use hop_model::stack::{Componente, Stack, Traductor};
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::Hop;
use crate::ports::CommandSpec;

const CATALOGO: &str = include_str!("../catalogo/stacks.toml");

#[derive(Debug, thiserror::Error)]
pub enum ErrorStack {
    #[error("el stack {0} no está en el catálogo")]
    Desconocido(String),
    #[error("sha256 de {archivo} no coincide: esperado {esperado}, llegó {llego}")]
    Sha256 {
        archivo: String,
        esperado: String,
        llego: String,
    },
    #[error("no se pudo extraer {0}")]
    Extraccion(String),
    #[error("catálogo o manifiesto inválido: {0}")]
    Manifiesto(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

#[derive(Deserialize)]
struct Catalogo {
    stack: Vec<EntradaCatalogo>,
}

#[derive(Deserialize)]
struct EntradaCatalogo {
    id: String,
    wine: String,
    traductor: Traductor,
    version_traductor: String,
    wine_bin: String,
    componente: Vec<Componente>,
}

/// Stacks que se pueden instalar.
pub fn catalogo() -> Result<Vec<Stack>, ErrorStack> {
    let c: Catalogo =
        toml::from_str(CATALOGO).map_err(|e| ErrorStack::Manifiesto(e.to_string()))?;
    Ok(c.stack
        .into_iter()
        .map(|e| Stack {
            id: e.id,
            wine: e.wine,
            traductor: e.traductor,
            version_traductor: e.version_traductor,
            wine_bin: e.wine_bin,
            componentes: e.componente,
        })
        .collect())
}

/// Carpeta de un stack instalado.
pub fn carpeta(hop: &Hop, id: &str) -> PathBuf {
    hop.home.stacks().join(id)
}

/// Stack instalado por id.
pub fn instalado(hop: &Hop, id: &str) -> Result<Option<Stack>, ErrorStack> {
    let m = carpeta(hop, id).join("stack.toml");
    if !m.exists() {
        return Ok(None);
    }
    let s = std::fs::read_to_string(m)?;
    toml::from_str(&s)
        .map(Some)
        .map_err(|e| ErrorStack::Manifiesto(e.to_string()))
}

/// `hop stack list`: los instalados, ordenados por id.
pub fn listar(hop: &Hop) -> Result<Vec<Stack>, ErrorStack> {
    let dir = hop.home.stacks();
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut v = Vec::new();
    for e in std::fs::read_dir(dir)? {
        let nombre = e?.file_name().to_string_lossy().to_string();
        if nombre.starts_with('.') {
            continue;
        }
        if let Some(s) = instalado(hop, &nombre)? {
            v.push(s);
        }
    }
    v.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(v)
}

/// El stack por defecto: el primero del catálogo. Instalarlo es «Buscar actualizaciones» de V7
/// (RF-40); supuesto P10: el catálogo viaja con Hop y un stack nuevo es un id nuevo (Regla 4).
pub fn por_defecto() -> Option<String> {
    catalogo()
        .ok()
        .and_then(|c| c.first().map(|s| s.id.clone()))
}

/// `hop stack install`: devuelve el stack y si ya estaba.
/// `progreso(componente, bytes, total)` informa la descarga.
pub fn instalar(
    hop: &Hop,
    id: &str,
    progreso: &mut dyn FnMut(&str, u64, Option<u64>),
) -> Result<(Stack, bool), ErrorStack> {
    if let Some(s) = instalado(hop, id)? {
        return Ok((s, true));
    }
    let stack = catalogo()?
        .into_iter()
        .find(|s| s.id == id)
        .ok_or_else(|| ErrorStack::Desconocido(id.to_string()))?;
    instalar_stack(hop, &stack, progreso).map(|s| (s, false))
}

/// Instala un stack ya resuelto (del catálogo o, en pruebas, armado a mano).
pub fn instalar_stack(
    hop: &Hop,
    stack: &Stack,
    progreso: &mut dyn FnMut(&str, u64, Option<u64>),
) -> Result<Stack, ErrorStack> {
    let tmp = hop.home.stacks().join(format!(".instalando-{}", stack.id));
    if tmp.exists() {
        std::fs::remove_dir_all(&tmp)?;
    }
    std::fs::create_dir_all(&tmp)?;
    let r = (|| {
        for c in &stack.componentes {
            let archivo = descargar(hop, c, progreso)?;
            extraer(hop, &archivo, &tmp.join(&c.destino))?;
        }
        for c in &stack.componentes {
            for (origen, destino) in &c.fusionar {
                fusionar(&tmp.join(origen), &tmp.join(destino))?;
            }
        }
        let manifiesto =
            toml::to_string(stack).map_err(|e| ErrorStack::Manifiesto(e.to_string()))?;
        std::fs::write(tmp.join("stack.toml"), manifiesto)?;
        std::fs::rename(&tmp, carpeta(hop, &stack.id))?;
        Ok(stack.clone())
    })();
    if r.is_err() {
        let _ = std::fs::remove_dir_all(&tmp);
    }
    r
}

/// Descarga a `<home>/descargas/` y verifica el sha256. Un archivo ya descargado con el sha256
/// correcto no se vuelve a bajar.
pub(crate) fn descargar(
    hop: &Hop,
    c: &Componente,
    progreso: &mut dyn FnMut(&str, u64, Option<u64>),
) -> Result<PathBuf, ErrorStack> {
    let nombre = c.url.rsplit('/').next().unwrap_or(&c.nombre).to_string();
    let destino = hop.home.root().join("descargas").join(&nombre);
    if destino.exists() && sha256(&destino)? == c.sha256 {
        return Ok(destino);
    }
    hop.http
        .download(&c.url, &destino, &mut |b, t| progreso(&c.nombre, b, t))?;
    let llego = sha256(&destino)?;
    if llego != c.sha256 {
        std::fs::remove_file(&destino)?;
        return Err(ErrorStack::Sha256 {
            archivo: nombre,
            esperado: c.sha256.clone(),
            llego,
        });
    }
    Ok(destino)
}

pub(crate) fn extraer(hop: &Hop, archivo: &Path, dest: &Path) -> Result<(), ErrorStack> {
    std::fs::create_dir_all(dest)?;
    let cmd = CommandSpec {
        program: "/usr/bin/tar".into(),
        args: vec![
            "-xf".into(),
            archivo.display().to_string(),
            "-C".into(),
            dest.display().to_string(),
        ],
        ..Default::default()
    };
    let mut h = hop.proc.spawn(&cmd)?;
    loop {
        match h.try_wait()? {
            Some(0) => return Ok(()),
            Some(_) => return Err(ErrorStack::Extraccion(archivo.display().to_string())),
            None => hop.clock.sleep(std::time::Duration::from_millis(50)),
        }
    }
}

/// Copia el contenido de `origen` dentro de `destino`, pisando lo que haya.
fn fusionar(origen: &Path, destino: &Path) -> Result<(), ErrorStack> {
    if !origen.is_dir() {
        return Err(ErrorStack::Manifiesto(format!(
            "no existe {}",
            origen.display()
        )));
    }
    std::fs::create_dir_all(destino)?;
    for e in std::fs::read_dir(origen)? {
        let e = e?;
        if e.path().is_file() {
            std::fs::copy(e.path(), destino.join(e.file_name()))?;
        }
    }
    Ok(())
}

pub(crate) fn sha256(p: &Path) -> std::io::Result<String> {
    let mut f = std::fs::File::open(p)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}
