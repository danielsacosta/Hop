//! Steam dentro de Hop (RF-01 a RF-06): instala el cliente de Valve en el bottle `steam`, informa
//! la sesión y las descargas, abre la ventana de login y cierra la sesión. Hop nunca maneja
//! credenciales: el login ocurre en la ventana de Steam (RF-02).

use std::collections::BTreeMap;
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
        // Si la primera actualización quedó a medias, se termina.
        primera_actualizacion(hop)?;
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
    primera_actualizacion(hop)?;
    Ok(AccionSteam {
        accion: "install".into(),
        detalle: format!("Steam instalado en {}", carpeta(hop).display()),
    })
}

/// Lo más que se espera la primera actualización de Steam (baja unos 400 MB, Chromium incluido).
const TIMEOUT_ACTUALIZACION: Duration = Duration::from_secs(900);

/// Steam ya se actualizó por primera vez: tiene su Chromium y lo lanzó (`logs/webhelper.txt`).
fn actualizado(hop: &Hop) -> bool {
    carpeta(hop).join("bin/cef").is_dir() && carpeta(hop).join("logs/webhelper.txt").is_file()
}

/// Pedido del usuario (sin pantalla negra desde el primer inicio): el instalador de Valve deja
/// solo el arranque de Steam, que baja el cliente la primera vez que corre. Hop lo corre una vez,
/// espera a que termine, lo cierra y pone el envoltorio de `steamwebhelper.exe` antes de que el
/// usuario abra Steam. Sin parámetros: con `-silent` o los de [`ARGS_STEAM`] la segunda etapa de
/// la actualización (el cliente de 64 bits) se cae bajo Wine.
///
/// El arranque de 32 bits a veces se cae bajo Wine al empezar sus descargas en paralelo (falla de
/// página dentro de Wine, con `winedbg`). Lo bajado queda, así que se cierra el Wine del bottle y
/// se vuelve a lanzar, hasta [`INTENTOS_ACTUALIZACION`] veces. Devuelve si terminó; si no, sigue:
/// el envoltorio se pone la próxima vez que Hop abra Steam.
pub fn primera_actualizacion(hop: &Hop) -> Result<bool, ErrorSteam> {
    if !actualizado(hop) {
        let b = bottles::leer(hop, "steam")?;
        let st = bottles::stack_de(hop, &b)?;
        let prefijo = Path::new(&b.prefijo);
        let mut listo = false;
        for intento in 1..=INTENTOS_ACTUALIZACION {
            let mut c = wine::comando(
                wine::wine(hop, &st),
                prefijo,
                &[&exe(hop).display().to_string()],
            );
            c.stdout = Some(hop.home.root().join("steam.log"));
            c.stderr = Some(hop.home.root().join("steam.log"));
            hop.proc.spawn(&c)?;
            match esperar_actualizacion(hop)? {
                Espera::Lista => {
                    listo = true;
                    break;
                }
                Espera::Timeout => break,
                Espera::Caida => {
                    tracing::warn!(intento, "Steam se cayó en su primera actualización");
                    let k = wine::comando(wine::wineserver(hop, &st), prefijo, &["-k"]);
                    wine::correr(hop, &k, Duration::from_secs(30))?;
                    hop.clock.sleep(Duration::from_secs(3));
                }
            }
        }
        if !listo {
            tracing::warn!("la primera actualización de Steam no terminó");
            return Ok(false);
        }
        // Su Chromium recién arrancó: se le da un momento antes de cerrarlo.
        hop.clock.sleep(Duration::from_secs(5));
        cerrar_y_esperar(hop)?;
    }
    asegurar_webhelper(hop)?;
    Ok(true)
}

/// Veces que se lanza Steam si se cae en su primera actualización.
pub const INTENTOS_ACTUALIZACION: u32 = 3;

enum Espera {
    Lista,
    Caida,
    Timeout,
}

/// Espera la primera actualización: lista, caída (`winedbg` corriendo o Steam cerrado más de
/// 15 s; entre sus dos etapas se reinicia y no corre por un momento) o sin terminar a tiempo.
fn esperar_actualizacion(hop: &Hop) -> Result<Espera, ErrorSteam> {
    let inicio = hop.clock.elapsed();
    let mut sin_steam = Duration::ZERO;
    let paso = Duration::from_secs(2);
    loop {
        if actualizado(hop) {
            return Ok(Espera::Lista);
        }
        let procesos = hop.proc.listar()?;
        if procesos
            .iter()
            .any(|(_, c)| c.to_lowercase().contains("winedbg"))
        {
            return Ok(Espera::Caida);
        }
        sin_steam = if corriendo(hop)? {
            Duration::ZERO
        } else {
            sin_steam + paso
        };
        if sin_steam > Duration::from_secs(15) {
            return Ok(Espera::Caida);
        }
        if hop.clock.elapsed().saturating_sub(inicio) >= TIMEOUT_ACTUALIZACION {
            return Ok(Espera::Timeout);
        }
        hop.clock.sleep(paso);
    }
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
/// interfaz es un Chromium (`steamwebhelper`): por software anda mejor que con D3D11 sobre DXVK,
/// MoltenVK y Rosetta, y su sandbox no funciona bajo Wine. `-noverifyfiles` evita que Steam
/// reemplace el envoltorio de `steamwebhelper.exe` ([`asegurar_webhelper`]) al verificar sus
/// archivos. Los juegos siguen con su traductor.
pub const ARGS_STEAM: &[&str] = &[
    "-noverifyfiles",
    "-cef-disable-gpu",
    "-cef-disable-gpu-compositing",
    "-cef-disable-sandbox",
];

/// Entorno del cliente de Steam: msync (menos peso en la sincronización de hilos) y MoltenVK solo
/// con errores en su log.
pub const ENTORNO_STEAM: &[(&str, &str)] = &[("WINEMSYNC", "1"), ("MVK_CONFIG_LOG_LEVEL", "1")];

/// Envoltorio de `steamwebhelper.exe` (`recursos/steamwebhelper/hop-webhelper.c`, compilado con
/// `tools/steamwebhelper.sh`). Pedido del usuario: el Chromium multiproceso de Steam pinta su
/// ventana en negro bajo Wine en macOS; el envoltorio le agrega `--single-process`.
pub const WEBHELPER_64: &[u8] = include_bytes!("../recursos/steamwebhelper/hop-webhelper64.exe");
pub const WEBHELPER_32: &[u8] = include_bytes!("../recursos/steamwebhelper/hop-webhelper32.exe");
/// Nombre que toma el `steamwebhelper.exe` de Valve junto al envoltorio.
pub const WEBHELPER_REAL: &str = "steamwebhelper_real.exe";

/// El `steamwebhelper.exe` de Valve pesa varios MB; el envoltorio, unos KB.
const TAMANO_MIN_VALVE: usize = 1 << 20;

/// Si un exe PE es de 32 bits (máquina i386 en su cabecera).
fn es_32_bits(exe: &[u8]) -> bool {
    let Some(pe) = exe
        .get(0x3c..0x40)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
    else {
        return false;
    };
    exe.get(pe + 4..pe + 6) == Some(&0x14c_u16.to_le_bytes()[..])
}

/// Pone el envoltorio en cada `bin/cef/cef.win*` de Steam: el `steamwebhelper.exe` de Valve pasa a
/// [`WEBHELPER_REAL`] (también el nuevo que deja una actualización) y en su lugar va el envoltorio
/// de su misma arquitectura. Devuelve en cuántas carpetas lo puso; sin CEF (Steam aún no se
/// actualizó por primera vez) no hay nada que hacer.
pub fn asegurar_webhelper(hop: &Hop) -> std::io::Result<usize> {
    let Ok(rd) = std::fs::read_dir(carpeta(hop).join("bin/cef")) else {
        return Ok(0);
    };
    let mut n = 0;
    for e in rd.filter_map(Result::ok) {
        if !e.file_name().to_string_lossy().starts_with("cef.win") {
            continue;
        }
        let exe = e.path().join("steamwebhelper.exe");
        let Ok(actual) = std::fs::read(&exe) else {
            continue;
        };
        if actual == WEBHELPER_64 || actual == WEBHELPER_32 {
            continue;
        }
        let nuestro = if es_32_bits(&actual) {
            WEBHELPER_32
        } else {
            WEBHELPER_64
        };
        // Un exe pequeño es un envoltorio de otra versión de Hop: el de Valve ya está aparte y se
        // reemplaza sin renombrar (si no, el envoltorio se llamaría a sí mismo).
        if actual.len() >= TAMANO_MIN_VALVE {
            std::fs::rename(&exe, e.path().join(WEBHELPER_REAL))?;
        }
        std::fs::write(&exe, nuestro)?;
        n += 1;
    }
    Ok(n)
}

/// Lanza `Steam.exe` con `args` sin esperar (la ventana de Steam sigue abierta).
/// Log del cliente de Steam que Hop abrió (también lleva la salida de Wine de los juegos que Steam
/// abre, porque heredan su stderr).
pub fn log(hop: &Hop) -> PathBuf {
    hop.home.root().join("steam.log")
}

/// Con qué entorno arrancó el Steam que corre (`HOP_HOME/steam-sesion.json`).
fn archivo_sesion(hop: &Hop) -> PathBuf {
    hop.home.root().join("steam-sesion.json")
}

fn entorno_de_sesion(hop: &Hop) -> Option<BTreeMap<String, String>> {
    serde_json::from_slice(&std::fs::read(archivo_sesion(hop)).ok()?).ok()
}

/// Lanza `Steam.exe` con `args` sin esperar (la ventana de Steam sigue abierta). Si Steam no corre
/// (o `nuevo`: Hop acaba de cerrarlo para abrirlo con otro entorno),
/// arranca con [`ENTORNO_STEAM`] más `extra` y escribe en [`log`]; si ya corre, el proceso solo le
/// pasa los argumentos al que está abierto y su salida va a otro archivo (truncar el log que
/// Steam tiene abierto lo dejaría con huecos).
fn lanzar_steam(
    hop: &Hop,
    args: &[&str],
    extra: &BTreeMap<String, String>,
    nuevo: bool,
) -> Result<(), ErrorSteam> {
    if !instalado(hop) {
        return Err(ErrorSteam::NoInstalado);
    }
    // Pedido del usuario: si el stack del bottle salió del catálogo, pasa al que lo reemplaza
    // (con el Steam viejo cerrado, que corre en su Wine).
    let b = bottles::leer(hop, "steam")?;
    if bottles::reemplazo(&b.stack_id)?.is_some() && corriendo(hop)? {
        cerrar_y_esperar(hop)?;
    }
    let b = bottles::al_stack_vigente(hop, "steam")?;
    let st = bottles::stack_de(hop, &b)?;
    // Un Steam abierto con el steamwebhelper de Valve sigue en negro: se reinicia con el envoltorio.
    if asegurar_webhelper(hop)? > 0 && corriendo(hop)? {
        cerrar_y_esperar(hop)?;
    }
    let ya_corre = corriendo(hop)? && !nuevo;
    let mut a = vec![exe(hop).display().to_string()];
    a.extend(ARGS_STEAM.iter().map(|s| s.to_string()));
    a.extend(args.iter().map(|s| s.to_string()));
    let a: Vec<&str> = a.iter().map(String::as_str).collect();
    let mut c = wine::comando(wine::wine(hop, &st), Path::new(&b.prefijo), &a);
    let entorno = entorno_steam(extra);
    c.env.extend(entorno.clone());
    let salida = if ya_corre {
        hop.home.root().join("steam-uri.log")
    } else {
        std::fs::write(
            archivo_sesion(hop),
            serde_json::to_vec_pretty(&entorno).map_err(std::io::Error::other)?,
        )?;
        log(hop)
    };
    c.stdout = Some(salida.clone());
    c.stderr = Some(salida);
    hop.proc.spawn(&c)?;
    Ok(())
}

/// [`ENTORNO_STEAM`] con `extra` encima.
fn entorno_steam(extra: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut e: BTreeMap<String, String> = ENTORNO_STEAM
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect();
    e.extend(extra.clone());
    e
}

/// Pedido del usuario (cualquier juego, sea cual sea su launcher): pide a Steam que abra el juego
/// (`steam://rungameid/<appid>`), como en Windows. Steam corre antes lo que el juego instala la
/// primera vez (EA app, Ubisoft Connect, Visual C++, DirectX…), abre su launcher y le pasa sus
/// parámetros. El juego hereda el entorno de Steam: si el Steam abierto no tiene `entorno` (el
/// del perfil, el log de la partida, los FPS), se cierra y se abre con él. Devuelve si hubo que
/// reiniciarlo.
pub fn abrir_juego(
    hop: &Hop,
    appid: u32,
    entorno: &BTreeMap<String, String>,
) -> Result<bool, ErrorSteam> {
    let uri = format!("steam://rungameid/{appid}");
    let reiniciar =
        corriendo(hop)? && entorno_de_sesion(hop).as_ref() != Some(&entorno_steam(entorno));
    if reiniciar {
        cerrar_y_esperar(hop)?;
    }
    lanzar_steam(hop, &[&uri], entorno, reiniciar)?;
    Ok(reiniciar)
}

/// `hop steam login`: abre la ventana de Steam; el usuario inicia sesión ahí (RF-02).
pub fn login(hop: &Hop) -> Result<AccionSteam, ErrorSteam> {
    lanzar_steam(hop, &[], &BTreeMap::new(), false)?;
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
    lanzar_steam(hop, &[uri], &BTreeMap::new(), false)?;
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

/// [`cerrar`] y espera hasta 60 s a que Steam termine de salir.
fn cerrar_y_esperar(hop: &Hop) -> Result<(), ErrorSteam> {
    cerrar(hop)?;
    let inicio = hop.clock.elapsed();
    while corriendo(hop)? && hop.clock.elapsed().saturating_sub(inicio) < Duration::from_secs(60) {
        hop.clock.sleep(Duration::from_secs(1));
    }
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
