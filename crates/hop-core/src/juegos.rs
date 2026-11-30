//! Jugar (RF-20 a RF-24, P1 resuelta por el usuario: un solo bottle de Steam). Hop lanza el exe del
//! juego dentro del bottle `steam`, con el cliente de Steam corriendo en el mismo prefijo para que
//! funcione el DRM, con el entorno del perfil resuelto, y registra la sesión.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use hop_model::perfil::PerfilResuelto;
use hop_model::run::{FinRun, Run};
use hop_model::stack::Traductor;

use crate::Hop;
use crate::launcher::{self, Destino, ErrorRun, Lanzamiento};
use crate::{library, profiles, scan, state, steam};

/// Cuánto se espera a que arranque el cliente de Steam antes de lanzar el juego.
const ESPERA_STEAM: Duration = Duration::from_secs(90);
/// Un juego que termina con error antes de este tiempo «se cerró al iniciar» (V6).
pub const CIERRE_AL_INICIAR: u64 = 60;

#[derive(Debug, thiserror::Error)]
pub enum ErrorJuego {
    #[error("el juego {0} no está instalado")]
    NoInstalado(u32),
    #[error("no se encontró el ejecutable del juego en {0}")]
    SinExe(String),
    /// RF-21: tiene una feature bloqueante (anticheat de kernel).
    #[error("no compatible: {0:?}")]
    NoCompatible(Vec<String>),
    #[error("Steam no arrancó a tiempo")]
    SteamNoArranca,
    #[error(transparent)]
    Run(#[from] ErrorRun),
    #[error("{0}")]
    Otro(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

fn otro(e: impl std::fmt::Display) -> ErrorJuego {
    ErrorJuego::Otro(e.to_string())
}

/// Variables de entorno de las opciones de V4 (RF-31), además del `env` del perfil.
/// Supuestos: «Mostrar FPS» usa el HUD de DXVK y el de Metal; «Modo rendimiento» activa msync;
/// «Sincronización vertical» desactivada fija `dxgi.syncInterval = 0` en DXVK.
pub fn entorno(p: &PerfilResuelto) -> BTreeMap<String, String> {
    let mut e = p.env.clone();
    // P4: MoltenVK reporta los FPS al log de Wine (V5 los lee de ahí).
    if p.translator == Traductor::Dxvk {
        e.insert("MVK_CONFIG_PERFORMANCE_TRACKING".into(), "1".into());
        e.insert(
            "MVK_CONFIG_PERFORMANCE_LOGGING_FRAME_COUNT".into(),
            "120".into(),
        );
        e.insert("MVK_CONFIG_LOG_LEVEL".into(), "3".into());
    }
    if p.show_fps {
        e.insert("DXVK_HUD".into(), "fps".into());
        e.insert("MTL_HUD_ENABLED".into(), "1".into());
    }
    if p.performance_mode {
        e.insert("WINEMSYNC".into(), "1".into());
    }
    if !p.vsync {
        e.insert("DXVK_CONFIG".into(), "dxgi.syncInterval = 0".into());
    }
    if !p.dll_overrides.is_empty() {
        let o: Vec<String> = p
            .dll_overrides
            .iter()
            .map(|(k, v)| format!("{k}={}", if v == "native" { "n,b" } else { "b,n" }))
            .collect();
        e.insert(
            "WINEDLLOVERRIDES".into(),
            format!("mscoree,mshtml=;{}", o.join(";")),
        );
    }
    e
}

/// El exe del juego y sus features bloqueantes.
pub fn exe(hop: &Hop, appid: u32) -> Result<(PathBuf, Vec<String>), ErrorJuego> {
    let dir = library::carpeta_de(hop, appid)
        .map_err(otro)?
        .ok_or(ErrorJuego::NoInstalado(appid))?;
    let exe =
        scan::exe_principal(&dir)?.ok_or_else(|| ErrorJuego::SinExe(dir.display().to_string()))?;
    let bloqueantes = scan::escanear(&exe)
        .map(|s| s.bloqueantes)
        .unwrap_or_default();
    Ok((exe, bloqueantes))
}

/// Arranca Steam en su bottle si no corre, y espera a que aparezca.
fn asegurar_steam(hop: &Hop) -> Result<(), ErrorJuego> {
    if steam::corriendo(hop)? {
        return Ok(());
    }
    steam::uri(hop, "-silent").map_err(otro)?;
    let inicio = hop.clock.elapsed();
    while hop.clock.elapsed() - inicio < ESPERA_STEAM {
        if steam::corriendo(hop)? {
            return Ok(());
        }
        hop.clock.sleep(Duration::from_secs(1));
    }
    Err(ErrorJuego::SteamNoArranca)
}

fn ahora(hop: &Hop) -> u64 {
    hop.clock
        .now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// `hop run <appid>`: lanza el juego y espera a que termine (o a `duracion`). `aviso` recibe la
/// corrida en cuanto existe.
pub fn jugar(
    hop: &Hop,
    appid: u32,
    duracion: Option<Duration>,
    aviso: &mut dyn FnMut(&Run),
) -> Result<Run, ErrorJuego> {
    let (exe, bloqueantes) = exe(hop, appid)?;
    if !bloqueantes.is_empty() {
        return Err(ErrorJuego::NoCompatible(bloqueantes));
    }
    let perfiles = profiles::cargar(hop, profiles::CLAVE_PUBLICA).map_err(otro)?;
    let perfil = profiles::resolver(hop, &perfiles, appid).map_err(otro)?;
    asegurar_steam(hop)?;
    // steam_api encuentra el juego sin pedirle a Steam que lo relance.
    let carpeta = exe.parent().unwrap_or(Path::new("."));
    if !carpeta.join("steam_appid.txt").exists() {
        std::fs::write(carpeta.join("steam_appid.txt"), appid.to_string())?;
    }
    let c = state::abrir(hop).map_err(otro)?;
    let l = Lanzamiento {
        exe,
        args: Vec::new(),
        destino: Destino::Compartido("steam".into()),
        duracion,
        timeout: Duration::from_secs(u64::from(u32::MAX)),
        env: entorno(&perfil),
    };
    let mut sesion = None;
    let r = launcher::correr_avisando(hop, &l, &mut |r| {
        sesion = state::abrir_sesion(&c, appid, r.inicio, &r.run_id).ok();
        aviso(r);
    })?;
    if let Some(id) = sesion {
        let salida = match r.estado {
            FinRun::Salio => format!("salio:{}", r.exit_code.unwrap_or(0)),
            e => format!("{e:?}").to_lowercase(),
        };
        state::cerrar_sesion(&c, id, r.fin.unwrap_or_else(|| ahora(hop)), &salida).map_err(otro)?;
    }
    Ok(r)
}

/// Si la corrida terminó con error al poco de arrancar (V6 «El juego se cerró al iniciar»).
pub fn cerro_al_iniciar(r: &Run) -> bool {
    r.estado == FinRun::Salio
        && r.exit_code.is_some_and(|c| c != 0)
        && r.fin.unwrap_or(r.inicio).saturating_sub(r.inicio) < CIERRE_AL_INICIAR
}

/// «Restablecer entorno del juego» (V6 paso 3) con un solo bottle de Steam: borra la capa de
/// usuario del perfil y las cachés de shaders junto al exe. Nunca toca partidas (RNF-09) ni el resto
/// del bottle.
pub fn restablecer_entorno(hop: &Hop, appid: u32) -> Result<Vec<String>, ErrorJuego> {
    profiles::restablecer(hop, appid).map_err(otro)?;
    let (exe, _) = exe(hop, appid)?;
    let mut borrados = Vec::new();
    if let Some(dir) = exe.parent() {
        for e in std::fs::read_dir(dir)? {
            let p = e?.path();
            let n = p
                .file_name()
                .map(|n| n.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if n.ends_with(".dxvk-cache") || n == "dxvk.conf" {
                std::fs::remove_file(&p)?;
                borrados.push(p.display().to_string());
            }
        }
    }
    Ok(borrados)
}

/// La última corrida de un juego en `runs/`.
pub fn ultima_corrida(hop: &Hop, appid: u32) -> Result<Option<Run>, ErrorJuego> {
    let c = state::abrir(hop).map_err(otro)?;
    let id: Option<String> = c
        .query_row(
            "SELECT run_id FROM session WHERE appid = ?1 ORDER BY inicio DESC LIMIT 1",
            [appid],
            |r| r.get(0),
        )
        .ok();
    Ok(id.and_then(|id| launcher::leer(hop, &id).ok()))
}

/// «Copiar registro técnico» (V6): las últimas líneas del log de Wine de una corrida.
pub fn registro(r: &Run) -> String {
    let t = std::fs::read_to_string(&r.wine_log).unwrap_or_default();
    let lineas: Vec<&str> = t.lines().collect();
    let desde = lineas.len().saturating_sub(200);
    format!(
        "Hop · {} · {} · stack {} · estado {:?} · código {:?}\n{}",
        r.run_id,
        r.exe,
        r.stack_id,
        r.estado,
        r.exit_code,
        lineas[desde..].join("\n")
    )
}
