//! Steam dentro de Hop (RF-01 a RF-06): instala el cliente de Valve en el bottle `steam`, informa
//! la sesión y las descargas, abre la ventana de login y cierra la sesión. Hop nunca maneja
//! credenciales: el login ocurre en la ventana de Steam (RF-02).

use std::path::{Path, PathBuf};
use std::time::Duration;

use hop_model::bottle::TipoBottle;
use hop_model::steam::{AccionSteam, Cuenta, SteamStatus};

use crate::Hop;
use crate::bottles::{self, ErrorBottle};
use crate::library;
use crate::vdf;
use crate::wine::{self, Fin};

/// Instalador oficial de Valve (RF-01: «Steam se descarga directamente desde Valve»).
pub const URL_INSTALADOR: &str =
    "https://cdn.cloudflare.steamstatic.com/client/installer/SteamSetup.exe";
const TIMEOUT_INSTALADOR: Duration = Duration::from_secs(300);

#[derive(Debug, thiserror::Error)]
pub enum ErrorSteam {
    #[error("Steam no está instalado")]
    NoInstalado,
    #[error("el instalador de Steam terminó con {0}")]
    Instalador(String),
    #[error(transparent)]
    Bottle(#[from] ErrorBottle),
    #[error("{0}")]
    Vdf(#[from] vdf::ErrorVdf),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// Carpeta de Steam dentro del bottle `steam`.
pub fn carpeta(hop: &Hop) -> PathBuf {
    bottles::carpeta(hop, "steam").join("prefix/drive_c/Program Files (x86)/Steam")
}

fn exe(hop: &Hop) -> PathBuf {
    carpeta(hop).join("Steam.exe")
}

pub fn instalado(hop: &Hop) -> bool {
    exe(hop).is_file()
}

/// `hop steam install`: crea el bottle `steam` con `stack` si falta, baja el instalador de Valve y
/// lo corre en silencio. `progreso(bytes, total)` informa la descarga (V1).
pub fn instalar(
    hop: &Hop,
    stack: &str,
    progreso: &mut dyn FnMut(u64, Option<u64>),
) -> Result<AccionSteam, ErrorSteam> {
    if instalado(hop) {
        return Ok(AccionSteam {
            accion: "install".into(),
            detalle: "Steam ya estaba instalado".into(),
        });
    }
    let b = match bottles::leer(hop, "steam") {
        Ok(b) => b,
        Err(ErrorBottle::NoExiste(_)) => bottles::crear(hop, stack, TipoBottle::Steam, None)?,
        Err(e) => return Err(e.into()),
    };
    let instalador = hop.home.root().join("descargas/SteamSetup.exe");
    if !instalador.is_file() {
        hop.http.download(URL_INSTALADOR, &instalador, progreso)?;
    }
    let st = bottles::stack_de(hop, &b)?;
    let c = wine::comando(
        wine::wine(hop, &st),
        Path::new(&b.prefijo),
        &[&instalador.display().to_string(), "/S"],
    );
    match wine::correr(hop, &c, TIMEOUT_INSTALADOR)? {
        Fin::Salio(0) if instalado(hop) => {}
        Fin::Salio(n) => return Err(ErrorSteam::Instalador(format!("código {n}"))),
        Fin::Timeout => return Err(ErrorSteam::Instalador("timeout".into())),
    }
    Ok(AccionSteam {
        accion: "install".into(),
        detalle: format!("Steam instalado en {}", carpeta(hop).display()),
    })
}

/// La cuenta con `MostRecent` en `loginusers.vdf`.
pub fn cuenta(hop: &Hop) -> Result<Option<Cuenta>, ErrorSteam> {
    let p = carpeta(hop).join("config/loginusers.vdf");
    if !p.is_file() {
        return Ok(None);
    }
    let v = vdf::parsear(&std::fs::read_to_string(p)?)?;
    let usuarios = v.get("users").map(|u| u.hijos()).unwrap_or_default();
    let elegido = usuarios
        .iter()
        .find(|(_, u)| u.texto("MostRecent") == Some("1"))
        .or(usuarios.first());
    Ok(elegido.and_then(|(_, u)| {
        Some(Cuenta {
            usuario: u.texto("AccountName")?.to_string(),
            nombre_visible: u.texto("PersonaName").unwrap_or_default().to_string(),
        })
    }))
}

/// Si el cliente de Steam de Hop está corriendo (un `steam.exe` con la ruta de este bottle).
pub fn corriendo(hop: &Hop) -> std::io::Result<bool> {
    let raiz = bottles::carpeta(hop, "steam").display().to_string();
    Ok(hop.proc.listar()?.iter().any(|(_, c)| {
        let c = c.to_lowercase();
        c.contains("steam.exe")
            && (c.contains(&raiz.to_lowercase()) || c.contains("program files (x86)\\steam"))
    }))
}

/// `hop steam status`.
pub fn estado(hop: &Hop) -> Result<SteamStatus, ErrorSteam> {
    if !instalado(hop) {
        return Ok(SteamStatus {
            instalado: false,
            sesion: None,
            corriendo: false,
            descargas: Vec::new(),
        });
    }
    Ok(SteamStatus {
        instalado: true,
        sesion: cuenta(hop)?,
        corriendo: corriendo(hop)?,
        descargas: library::descargas(hop).unwrap_or_default(),
    })
}

/// Parámetros del cliente de Steam (pedido del usuario: su interfaz se veía negra y lenta). La
/// interfaz es un Chromium (`steamwebhelper`) que dibujaba con D3D11, es decir con el DXVK del
/// bottle sobre MoltenVK y Rosetta; por software se ve y anda bien. El sandbox de Chromium no
/// funciona bajo Wine. Los juegos siguen con su traductor.
pub const ARGS_STEAM: &[&str] = &[
    "-cef-disable-gpu",
    "-cef-disable-gpu-compositing",
    "-cef-disable-sandbox",
];

/// Entorno del cliente de Steam: msync (menos peso en la sincronización de hilos) y MoltenVK solo
/// con errores en su log.
pub const ENTORNO_STEAM: &[(&str, &str)] = &[("WINEMSYNC", "1"), ("MVK_CONFIG_LOG_LEVEL", "1")];

/// Lanza `Steam.exe` con `args` sin esperar (la ventana de Steam sigue abierta).
fn lanzar_steam(hop: &Hop, args: &[&str]) -> Result<(), ErrorSteam> {
    if !instalado(hop) {
        return Err(ErrorSteam::NoInstalado);
    }
    let b = bottles::leer(hop, "steam")?;
    let st = bottles::stack_de(hop, &b)?;
    let mut a = vec![exe(hop).display().to_string()];
    a.extend(ARGS_STEAM.iter().map(|s| s.to_string()));
    a.extend(args.iter().map(|s| s.to_string()));
    let a: Vec<&str> = a.iter().map(String::as_str).collect();
    let mut c = wine::comando(wine::wine(hop, &st), Path::new(&b.prefijo), &a);
    for (k, v) in ENTORNO_STEAM {
        c.env.insert((*k).into(), (*v).into());
    }
    c.stdout = Some(hop.home.root().join("steam.log"));
    c.stderr = Some(hop.home.root().join("steam.log"));
    hop.proc.spawn(&c)?;
    Ok(())
}

/// `hop steam login`: abre la ventana de Steam; el usuario inicia sesión ahí (RF-02).
pub fn login(hop: &Hop) -> Result<AccionSteam, ErrorSteam> {
    lanzar_steam(hop, &[])?;
    Ok(AccionSteam {
        accion: "login".into(),
        detalle: "ventana de Steam abierta".into(),
    })
}

/// Pide a Steam una URI (`steam://install/<appid>`, `steam://validate/<appid>`).
/// RF-05 (decisión del usuario): Steam no ofrece pausar una descarga desde fuera, así que el
/// botón de pausa abre su página de descargas, donde se pausa con un clic.
pub const URI_DESCARGAS: &str = "steam://open/downloads";

pub fn uri(hop: &Hop, uri: &str) -> Result<AccionSteam, ErrorSteam> {
    lanzar_steam(hop, &[uri])?;
    Ok(AccionSteam {
        accion: uri.into(),
        detalle: "pedido enviado a Steam".into(),
    })
}

/// Cierra el cliente de Steam si corre (`Steam.exe -shutdown`) y espera a que salga.
pub fn cerrar(hop: &Hop) -> Result<(), ErrorSteam> {
    if !corriendo(hop)? {
        return Ok(());
    }
    let b = bottles::leer(hop, "steam")?;
    let st = bottles::stack_de(hop, &b)?;
    let c = wine::comando(
        wine::wine(hop, &st),
        Path::new(&b.prefijo),
        &[&exe(hop).display().to_string(), "-shutdown"],
    );
    wine::correr(hop, &c, Duration::from_secs(60))?;
    Ok(())
}

/// `hop steam logout` (RF-06): cierra Steam y borra la sesión recordada.
pub fn logout(hop: &Hop) -> Result<AccionSteam, ErrorSteam> {
    if !instalado(hop) {
        return Err(ErrorSteam::NoInstalado);
    }
    cerrar(hop)?;
    let b = bottles::leer(hop, "steam")?;
    let st = bottles::stack_de(hop, &b)?;
    let w = wine::wine(hop, &st);
    let prefijo = Path::new(&b.prefijo);
    let c = wine::comando(
        w,
        prefijo,
        &[
            "reg",
            "delete",
            "HKCU\\Software\\Valve\\Steam",
            "/v",
            "AutoLoginUser",
            "/f",
        ],
    );
    wine::correr(hop, &c, Duration::from_secs(60))?;
    let lu = carpeta(hop).join("config/loginusers.vdf");
    if lu.exists() {
        std::fs::remove_file(lu)?;
    }
    Ok(AccionSteam {
        accion: "logout".into(),
        detalle: "sesión cerrada".into(),
    })
}
