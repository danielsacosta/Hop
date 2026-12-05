//! Bottles (spec 8.2): crear, clonar (APFS), restablecer conservando partidas (RNF-09) y borrar.

use std::path::{Path, PathBuf};
use std::time::Duration;

use hop_model::bottle::{Bottle, TipoBottle};
use hop_model::stack::Stack;

use crate::Hop;
use crate::ports::CommandSpec;
use crate::stacks;
use crate::wine::{self, Fin};

/// Crear un prefijo tarda unos 17 s en un M1 con Rosetta; el margen cubre la primera vez.
const TIMEOUT_WINEBOOT: Duration = Duration::from_secs(180);
const TIMEOUT_CLON: Duration = Duration::from_secs(300);

#[derive(Debug, thiserror::Error)]
pub enum ErrorBottle {
    #[error("el stack {0} no está instalado")]
    StackNoInstalado(String),
    #[error("el bottle {0} no existe")]
    NoExiste(String),
    #[error("el bottle {0} ya existe")]
    YaExiste(String),
    #[error("wineboot terminó con {0}")]
    Wineboot(i32),
    #[error("wineboot no terminó a tiempo")]
    Timeout,
    #[error("no se pudo clonar el bottle")]
    Clon,
    #[error("manifiesto inválido: {0}")]
    Manifiesto(String),
    #[error(transparent)]
    Stack(#[from] stacks::ErrorStack),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// Carpeta de un bottle: el de Steam vive en `Steam/` (8.4), los demás en `bottles/<id>/`.
pub fn carpeta(hop: &Hop, id: &str) -> PathBuf {
    if id == "steam" {
        hop.home.steam()
    } else {
        hop.home.bottles().join(id)
    }
}

fn manifiesto(hop: &Hop, id: &str) -> PathBuf {
    carpeta(hop, id).join("bottle.toml")
}

pub fn leer(hop: &Hop, id: &str) -> Result<Bottle, ErrorBottle> {
    let m = manifiesto(hop, id);
    if !m.exists() {
        return Err(ErrorBottle::NoExiste(id.into()));
    }
    toml::from_str(&std::fs::read_to_string(m)?).map_err(|e| ErrorBottle::Manifiesto(e.to_string()))
}

fn guardar(hop: &Hop, b: &Bottle) -> Result<(), ErrorBottle> {
    let s = toml::to_string(b).map_err(|e| ErrorBottle::Manifiesto(e.to_string()))?;
    std::fs::write(manifiesto(hop, &b.bottle_id), s)?;
    Ok(())
}

/// El stack instalado de un bottle.
pub fn stack_de(hop: &Hop, b: &Bottle) -> Result<Stack, ErrorBottle> {
    stacks::instalado(hop, &b.stack_id)?
        .ok_or_else(|| ErrorBottle::StackNoInstalado(b.stack_id.clone()))
}

/// Primer id libre `<kind>-<n>`.
fn id_libre(hop: &Hop, kind: TipoBottle) -> String {
    let base = match kind {
        TipoBottle::Steam => return "steam".into(),
        TipoBottle::Game => "game",
        TipoBottle::Probe => "probe",
    };
    (1..)
        .map(|n| format!("{base}-{n}"))
        .find(|id| !carpeta(hop, id).exists())
        .unwrap_or_default()
}

/// `hop bottle create`.
pub fn crear(
    hop: &Hop,
    stack_id: &str,
    kind: TipoBottle,
    id: Option<&str>,
) -> Result<Bottle, ErrorBottle> {
    let stack = stacks::instalado(hop, stack_id)?
        .ok_or_else(|| ErrorBottle::StackNoInstalado(stack_id.into()))?;
    let id = id.map_or_else(|| id_libre(hop, kind), str::to_string);
    if manifiesto(hop, &id).exists() {
        return Err(ErrorBottle::YaExiste(id));
    }
    let prefijo = carpeta(hop, &id).join("prefix");
    let b = Bottle {
        bottle_id: id,
        stack_id: stack.id.clone(),
        version: 1,
        kind,
        prefijo: prefijo.display().to_string(),
        drive_c: prefijo.join("drive_c").display().to_string(),
        partidas: Vec::new(),
    };
    std::fs::create_dir_all(&prefijo)?;
    if let Err(e) = wineboot(hop, &stack, &prefijo, "-i") {
        let _ = std::fs::remove_dir_all(carpeta(hop, &b.bottle_id));
        return Err(e);
    }
    guardar(hop, &b)?;
    Ok(b)
}

/// Pedido del usuario: un bottle cuyo stack salió del catálogo pasa al que lo reemplazó (mismo Wine
/// de base y mismo traductor, con otro parche de Hop: Regla 4), para que los arreglos del Wine nuevo
/// lleguen también a los bottles que ya existen. Instala el stack nuevo si falta, actualiza el
/// prefijo con `wineboot -u` (que además instala Mono y Gecko si faltan) y guarda el manifiesto.
/// Con el stack aún en el catálogo, o sin reemplazo, deja el bottle como está.
pub fn al_stack_vigente(hop: &Hop, id: &str) -> Result<Bottle, ErrorBottle> {
    let mut b = leer(hop, id)?;
    let Some(nuevo) = reemplazo(&b.stack_id)? else {
        return Ok(b);
    };
    let (stack, _) = stacks::instalar(hop, &nuevo, &mut |_, _, _| {})?;
    wineboot(hop, &stack, Path::new(&b.prefijo), "-u")?;
    b.stack_id = stack.id;
    guardar(hop, &b)?;
    Ok(b)
}

/// El stack del catálogo que reemplaza a `stack_id`, si `stack_id` ya no está en él.
pub fn reemplazo(stack_id: &str) -> Result<Option<String>, ErrorBottle> {
    let catalogo = stacks::catalogo()?;
    if catalogo.iter().any(|s| s.id == stack_id) {
        return Ok(None);
    }
    let base = |id: &str| {
        let (wine, traductor) = id.split_once('+')?;
        let wine = wine.trim_start_matches("wine-").split('-').next()?;
        Some((wine.to_string(), traductor.to_string()))
    };
    let viejo = base(stack_id);
    Ok(catalogo
        .into_iter()
        .find(|s| viejo.is_some() && base(&s.id) == viejo)
        .map(|s| s.id))
}

fn wineboot(hop: &Hop, stack: &Stack, prefijo: &Path, modo: &str) -> Result<(), ErrorBottle> {
    let c = wine::comando(wine::wine(hop, stack), prefijo, &["wineboot", modo]);
    match wine::correr(hop, &c, TIMEOUT_WINEBOOT)? {
        Fin::Salio(0) => {}
        Fin::Salio(n) => return Err(ErrorBottle::Wineboot(n)),
        Fin::Timeout => return Err(ErrorBottle::Timeout),
    }
    // Espera a que wineserver termine de escribir el registro antes de seguir.
    let w = wine::comando(wine::wineserver(hop, stack), prefijo, &["-w"]);
    wine::correr(hop, &w, TIMEOUT_WINEBOOT)?;
    Ok(())
}

/// `hop bottle clone`: copia APFS (`cp -c`, sin duplicar bloques) con id nuevo.
pub fn clonar(hop: &Hop, id: &str, nuevo: Option<&str>) -> Result<Bottle, ErrorBottle> {
    let origen = leer(hop, id)?;
    let nuevo = nuevo.map_or_else(|| id_libre(hop, origen.kind), str::to_string);
    if carpeta(hop, &nuevo).exists() {
        return Err(ErrorBottle::YaExiste(nuevo));
    }
    apagar(hop, &origen)?;
    if let Some(d) = carpeta(hop, &nuevo).parent() {
        std::fs::create_dir_all(d)?;
    }
    let c = CommandSpec {
        program: "/bin/cp".into(),
        args: vec![
            "-c".into(),
            "-R".into(),
            carpeta(hop, id).display().to_string(),
            carpeta(hop, &nuevo).display().to_string(),
        ],
        ..Default::default()
    };
    if wine::correr(hop, &c, TIMEOUT_CLON)? != Fin::Salio(0) {
        let _ = std::fs::remove_dir_all(carpeta(hop, &nuevo));
        return Err(ErrorBottle::Clon);
    }
    let prefijo = carpeta(hop, &nuevo).join("prefix");
    std::fs::create_dir_all(&prefijo)?;
    let b = Bottle {
        bottle_id: nuevo,
        prefijo: prefijo.display().to_string(),
        drive_c: prefijo.join("drive_c").display().to_string(),
        ..origen
    };
    guardar(hop, &b)?;
    Ok(b)
}

/// Carpetas de partidas guardadas, relativas a `drive_c`: las estándar de Windows de cada usuario
/// (8.2) más las del perfil, con `%APPDATA%`, `%LOCALAPPDATA%` y `%USERPROFILE%` resueltas para cada
/// usuario del prefijo.
pub fn carpetas_de_partidas(b: &Bottle) -> std::io::Result<Vec<PathBuf>> {
    let usuarios_dir = Path::new(&b.drive_c).join("users");
    let mut usuarios = Vec::new();
    if usuarios_dir.exists() {
        for u in std::fs::read_dir(&usuarios_dir)? {
            usuarios.push(PathBuf::from("users").join(u?.file_name()));
        }
    }
    usuarios.sort();
    let mut v = Vec::new();
    for u in &usuarios {
        for sub in [
            "Documents/My Games",
            "Saved Games",
            "AppData/Roaming",
            "AppData/Local",
            "AppData/LocalLow",
        ] {
            v.push(u.join(sub));
        }
    }
    for p in &b.partidas {
        let p = p.replace('\\', "/");
        let p = p
            .strip_prefix("C:/")
            .or_else(|| p.strip_prefix("c:/"))
            .unwrap_or(&p)
            .to_string();
        if p.contains('%') {
            for u in &usuarios {
                let u = u.display().to_string();
                v.push(PathBuf::from(
                    p.replace("%APPDATA%", &format!("{u}/AppData/Roaming"))
                        .replace("%LOCALAPPDATA%", &format!("{u}/AppData/Local"))
                        .replace("%USERPROFILE%", &u),
                ));
            }
        } else {
            v.push(PathBuf::from(p));
        }
    }
    Ok(v)
}

/// `hop bottle reset`: recrea el prefijo con su stack y conserva las partidas (RNF-09).
pub fn restablecer(hop: &Hop, id: &str) -> Result<Bottle, ErrorBottle> {
    let b = leer(hop, id)?;
    let stack = stack_de(hop, &b)?;
    apagar(hop, &b)?;
    let respaldo = carpeta(hop, id).join("partidas-respaldo");
    if respaldo.exists() {
        std::fs::remove_dir_all(&respaldo)?;
    }
    let drive_c = PathBuf::from(&b.drive_c);
    for rel in carpetas_de_partidas(&b)? {
        let src = drive_c.join(&rel);
        if src.exists() {
            copiar(&src, &respaldo.join(&rel))?;
        }
    }
    let prefijo = PathBuf::from(&b.prefijo);
    std::fs::remove_dir_all(&prefijo)?;
    std::fs::create_dir_all(&prefijo)?;
    wineboot(hop, &stack, &prefijo, "-i")?;
    if respaldo.exists() {
        copiar(&respaldo, &drive_c)?;
        std::fs::remove_dir_all(&respaldo)?;
    }
    let b = Bottle {
        version: b.version + 1,
        ..b
    };
    guardar(hop, &b)?;
    Ok(b)
}

/// `hop bottle delete`.
pub fn borrar(hop: &Hop, id: &str) -> Result<(), ErrorBottle> {
    let b = leer(hop, id)?;
    apagar(hop, &b)?;
    std::fs::remove_dir_all(carpeta(hop, id))?;
    Ok(())
}

/// Cierra el wineserver del prefijo si el stack sigue instalado.
fn apagar(hop: &Hop, b: &Bottle) -> Result<(), ErrorBottle> {
    if let Some(stack) = stacks::instalado(hop, &b.stack_id)? {
        let c = wine::comando(
            wine::wineserver(hop, &stack),
            Path::new(&b.prefijo),
            &["-k"],
        );
        wine::correr(hop, &c, Duration::from_secs(30))?;
    }
    Ok(())
}

/// Copia recursiva que mezcla sobre lo que ya hay en `dst`.
fn copiar(src: &Path, dst: &Path) -> std::io::Result<()> {
    let meta = std::fs::symlink_metadata(src)?;
    if meta.is_dir() {
        std::fs::create_dir_all(dst)?;
        for e in std::fs::read_dir(src)? {
            let e = e?;
            copiar(&e.path(), &dst.join(e.file_name()))?;
        }
    } else if meta.is_file() {
        if let Some(d) = dst.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::copy(src, dst)?;
    }
    Ok(())
}
