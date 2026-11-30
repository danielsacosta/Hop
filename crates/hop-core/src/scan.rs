//! `hop scan` (spec 9.1): lee el exe y la carpeta del juego y llama a `hop-scan`, que es puro.

use std::path::Path;

use hop_model::scan::Scan;

/// Archivos de la carpeta del juego que se miran como máximo, y hasta qué profundidad.
const MAX_ARCHIVOS: usize = 20_000;
const MAX_PROFUNDIDAD: usize = 6;

#[derive(Debug, thiserror::Error)]
pub enum ErrorScan {
    #[error("el ejecutable {0} no existe")]
    NoExiste(String),
    #[error("{0}")]
    Exe(#[from] hop_scan::ErrorScan),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// Escanea `exe` y la carpeta que lo contiene.
pub fn escanear(exe: &Path) -> Result<Scan, ErrorScan> {
    if !exe.is_file() {
        return Err(ErrorScan::NoExiste(exe.display().to_string()));
    }
    let bytes = std::fs::read(exe)?;
    let base = exe.parent().unwrap_or(Path::new("."));
    let mut archivos = Vec::new();
    recorrer(base, base, 0, &mut archivos)?;
    archivos.sort();
    let nombre = exe
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    Ok(hop_scan::analizar(&nombre, &bytes, &archivos)?)
}

fn recorrer(dir: &Path, base: &Path, prof: usize, v: &mut Vec<String>) -> std::io::Result<()> {
    if prof > MAX_PROFUNDIDAD || v.len() >= MAX_ARCHIVOS {
        return Ok(());
    }
    for e in std::fs::read_dir(dir)? {
        let p = e?.path();
        let rel = p.strip_prefix(base).unwrap_or(&p).display().to_string();
        let es_dir = p.is_dir() && !p.is_symlink();
        v.push(if es_dir { format!("{rel}/") } else { rel });
        if es_dir {
            recorrer(&p, base, prof + 1, v)?;
        }
        if v.len() >= MAX_ARCHIVOS {
            break;
        }
    }
    Ok(())
}

/// El `.exe` principal de la carpeta de un juego: el más grande, sin desinstaladores, instaladores
/// ni lanzadores de errores (supuesto: Steam guarda la opción de lanzamiento en `appinfo.vdf`,
/// binario, que Hop no lee).
pub fn exe_principal(dir: &Path) -> std::io::Result<Option<std::path::PathBuf>> {
    let mut v = Vec::new();
    buscar_exes(dir, 0, &mut v)?;
    Ok(v.into_iter().max_by_key(|(_, t)| *t).map(|(p, _)| p))
}

const NO_PRINCIPALES: &[&str] = &[
    "unins",
    "crash",
    "setup",
    "redist",
    "vc_redist",
    "dxsetup",
    "dotnet",
    "directx",
    "ue4prereq",
    "easyanticheat",
    "beservice",
];

fn buscar_exes(
    d: &Path,
    prof: usize,
    v: &mut Vec<(std::path::PathBuf, u64)>,
) -> std::io::Result<()> {
    if prof > 3 {
        return Ok(());
    }
    for e in std::fs::read_dir(d)? {
        let p = e?.path();
        if p.is_dir() && !p.is_symlink() {
            buscar_exes(&p, prof + 1, v)?;
        } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("exe")) {
            let n = p
                .file_name()
                .map(|n| n.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if NO_PRINCIPALES.iter().any(|x| n.contains(x)) {
                continue;
            }
            v.push((p.clone(), std::fs::metadata(&p)?.len()));
        }
    }
    Ok(())
}
