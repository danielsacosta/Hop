//! Jugar (RF-20 a RF-24, P1 resuelta por el usuario: un solo bottle de Steam). Pedido del usuario
//! (que funcione sea cual sea el launcher del juego): Hop le pide a Steam que abra el juego
//! (`steam://rungameid`), como en Windows, con el entorno del perfil resuelto; Steam instala lo que
//! falte y abre su launcher. Hop sigue el juego por los procesos de su carpeta y registra la sesión.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use hop_model::perfil::PerfilResuelto;
use hop_model::run::{Diagnostico, FinDiagnostico, FinRun, Run};
use hop_model::stack::Traductor;

use crate::Hop;
use crate::launcher::{self, ErrorRun};
use crate::{library, profiles, scan, state, steam};

/// Cuánto se espera a que Steam abra el juego: la primera vez instala lo que necesita (la EA app,
/// por ejemplo, tarda varios minutos).
pub const ESPERA_JUEGO: Duration = Duration::from_secs(15 * 60);
/// Sin procesos del juego durante este tiempo, terminó (su launcher puede cerrar el exe y abrirlo
/// de nuevo).
pub const GRACIA_JUEGO: Duration = Duration::from_secs(30);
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
    #[error("{0}")]
    Steam(#[from] steam::ErrorSteam),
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
    let steam_corriendo = steam::corriendo(hop)?;
    let dir = exe.parent().unwrap_or(Path::new(".")).to_path_buf();
    let carpeta = library::carpeta_de(hop, appid)
        .map_err(otro)?
        .unwrap_or_else(|| dir.clone());
    let c = state::abrir(hop).map_err(otro)?;
    let mut env = entorno(&perfil);
    // Pedido del usuario: cada partida deja un log de Wine útil para corregir (qué DLL cargó,
    // excepciones, módulos que faltan), con hora; los juegos pueden pisarlo desde su perfil.
    env.entry("WINEDEBUG".into())
        .or_insert_with(|| WINEDEBUG_JUEGO.into());
    let mut diag = Diagnostico {
        run_id: String::new(),
        appid,
        hop_version: env!("CARGO_PKG_VERSION").into(),
        hop_commit: Some(env!("HOP_COMMIT").to_string()).filter(|c| !c.is_empty()),
        macos: version_macos(),
        stack_id: perfil.stack.clone(),
        perfil: perfil.clone(),
        entorno: env.clone(),
        exe: exe.display().to_string(),
        scan: scan::escanear(&exe).ok(),
        steam_corriendo,
        por_steam: true,
        logs: Vec::new(),
        fin: None,
    };
    let bottle = crate::bottles::leer(hop, "steam").map_err(otro)?;
    // Lo que el juego escriba en el log de Steam desde ahora; si Steam se reinicia, su log empieza
    // de nuevo.
    let antes = std::fs::metadata(steam::log(hop)).map_or(0, |m| m.len());
    let log_desde = if steam::abrir_juego(hop, appid, &env)? {
        0
    } else {
        antes
    };
    let s = launcher::Seguimiento {
        bottle_id: bottle.bottle_id.clone(),
        stack_id: bottle.stack_id.clone(),
        exe,
        carpeta_windows: library::ruta_windows(hop, &carpeta),
        carpeta,
        log_fuente: steam::log(hop),
        log_desde,
        espera: ESPERA_JUEGO,
        gracia: GRACIA_JUEGO,
        duracion,
    };
    let mut sesion = None;
    let seguido = launcher::seguir_avisando(hop, &s, &mut |r| {
        sesion = state::abrir_sesion(&c, appid, r.inicio, &r.run_id).ok();
        diag.run_id = r.run_id.clone();
        diag.logs = logs_de(hop, r);
        let _ = guardar_diagnostico(hop, &diag);
        aviso(r);
    })?;
    let r = seguido.run;
    let mut fin = fin_de(hop, &r);
    fin.launchers = seguido.launchers;
    if !seguido.aparecio {
        fin.motivo = Some(format!(
            "Steam no abrió el juego en {} min{}",
            ESPERA_JUEGO.as_secs() / 60,
            if fin.launchers.is_empty() {
                String::new()
            } else {
                format!("; corrió su launcher: {}", fin.launchers.join(", "))
            }
        ));
    }
    diag.fin = Some(fin);
    let _ = guardar_diagnostico(hop, &diag);
    if let Some(id) = sesion {
        let salida = match r.estado {
            FinRun::Salio => format!("salio:{}", r.exit_code.unwrap_or(0)),
            e => format!("{e:?}").to_lowercase(),
        };
        state::cerrar_sesion(&c, id, r.fin.unwrap_or_else(|| ahora(hop)), &salida).map_err(otro)?;
    }
    Ok(r)
}

/// WINEDEBUG de una partida: errores, módulos (DLL que faltan), DLL cargadas y excepciones.
pub const WINEDEBUG_JUEGO: &str = "-all,err+all,warn+module,+loaddll,+seh,+timestamp";

fn version_macos() -> Option<String> {
    let t = std::fs::read_to_string("/System/Library/CoreServices/SystemVersion.plist").ok()?;
    let i = t.find("<key>ProductVersion</key>")?;
    let resto = &t[i..];
    let a = resto.find("<string>")? + "<string>".len();
    let b = resto[a..].find("</string>")?;
    Some(resto[a..a + b].to_string())
}

/// El log de Wine de la corrida y los logs del cliente de Steam que existan.
fn logs_de(hop: &Hop, r: &Run) -> Vec<String> {
    let mut v = vec![r.wine_log.clone()];
    let dir = steam::carpeta(hop).join("logs");
    for n in [
        "bootstrap_log.txt",
        "connection_log.txt",
        "content_log.txt",
        "stderr.txt",
    ] {
        let p = dir.join(n);
        if p.is_file() {
            v.push(p.display().to_string());
        }
    }
    v
}

/// `runs/<run_id>/diagnostico.json`.
pub fn ruta_diagnostico(hop: &Hop, run_id: &str) -> PathBuf {
    launcher::carpeta(hop, run_id).join("diagnostico.json")
}

fn guardar_diagnostico(hop: &Hop, d: &Diagnostico) -> std::io::Result<()> {
    let json = serde_json::to_string_pretty(d).map_err(std::io::Error::other)?;
    std::fs::write(ruta_diagnostico(hop, &d.run_id), json)
}

/// La última partida (la corrida más nueva con `diagnostico.json`).
pub fn ultima_partida(hop: &Hop) -> Option<String> {
    let mut v: Vec<String> = std::fs::read_dir(hop.home.runs())
        .ok()?
        .filter_map(Result::ok)
        .filter(|e| e.path().join("diagnostico.json").is_file())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    // run-<segundos>-<n>: ordena por número, no por texto.
    v.sort_by_key(|id| {
        let mut p = id
            .trim_start_matches("run-")
            .split('-')
            .map(|n| n.parse::<u64>().unwrap_or(0));
        (p.next().unwrap_or(0), p.next().unwrap_or(0))
    });
    v.pop()
}

/// Lee el diagnóstico de una corrida, si es una partida.
pub fn diagnostico(hop: &Hop, run_id: &str) -> Option<Diagnostico> {
    serde_json::from_str(&std::fs::read_to_string(ruta_diagnostico(hop, run_id)).ok()?).ok()
}

/// Lo que pasó al terminar: errores, DLL que faltaron y reportes de fallo de macOS nuevos.
fn fin_de(hop: &Hop, r: &Run) -> FinDiagnostico {
    let log = std::fs::read_to_string(&r.wine_log).unwrap_or_default();
    let mut dll_faltantes: Vec<String> = log
        .lines()
        .filter(|l| l.contains("err:module:import_dll") || l.contains("err:module:load_dll"))
        .filter_map(|l| {
            let a = l.find("Library ")? + "Library ".len();
            l[a..].split_whitespace().next().map(str::to_string)
        })
        .collect();
    dll_faltantes.sort();
    dll_faltantes.dedup();
    let inicio = UNIX_EPOCH + Duration::from_secs(r.inicio);
    let reportes_de_fallo = std::fs::read_dir(hop.home.reportes_de_fallo())
        .map(|rd| {
            rd.filter_map(Result::ok)
                .filter(|e| {
                    let n = e.file_name().to_string_lossy().to_lowercase();
                    (n.starts_with("wine") || n.contains("preloader"))
                        && e.metadata()
                            .and_then(|m| m.modified())
                            .is_ok_and(|t| t >= inicio)
                })
                .map(|e| e.path().display().to_string())
                .collect()
        })
        .unwrap_or_default();
    FinDiagnostico {
        estado: r.estado,
        exit_code: r.exit_code,
        duracion_s: r.fin.unwrap_or(r.inicio).saturating_sub(r.inicio),
        cerro_al_iniciar: cerro_al_iniciar(r),
        fps_ultimo: r.muestras.iter().rev().find_map(|m| m.fps),
        errores: r.errores.clone(),
        dll_faltantes,
        reportes_de_fallo,
        launchers: Vec::new(),
        motivo: None,
    }
}

/// Si la corrida terminó con error al poco de arrancar (V6 «El juego se cerró al iniciar»).
/// Un juego que abrió Steam no tiene código de salida: si terminó tan pronto, también cuenta.
pub fn cerro_al_iniciar(r: &Run) -> bool {
    r.estado == FinRun::Salio
        && r.exit_code.is_none_or(|c| c != 0)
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

/// «Copiar registro técnico» (V6) y `hop session log`: el resumen del diagnóstico de la partida
/// (si lo hay), dónde están sus archivos y las últimas 300 líneas del log de Wine.
pub fn registro(hop: &Hop, r: &Run) -> String {
    let t = std::fs::read_to_string(&r.wine_log).unwrap_or_default();
    let lineas: Vec<&str> = t.lines().collect();
    let desde = lineas.len().saturating_sub(300);
    let mut s = format!(
        "Hop · {} · {} · stack {} · estado {:?} · código {:?}\nCarpeta: {}\n",
        r.run_id,
        r.exe,
        r.stack_id,
        r.estado,
        r.exit_code,
        launcher::carpeta(hop, &r.run_id).display()
    );
    if let Some(d) = diagnostico(hop, &r.run_id) {
        s.push_str(&format!(
            "Hop {} ({}) · macOS {} · appid {} · traductor {:?} · Steam ya corría: {} · abierto por Steam: {}\n",
            d.hop_version,
            d.hop_commit.as_deref().unwrap_or("?"),
            d.macos.as_deref().unwrap_or("?"),
            d.appid,
            d.perfil.translator,
            d.steam_corriendo,
            d.por_steam
        ));
        if let Some(sc) = &d.scan {
            s.push_str(&format!(
                "Exe {} · motor {} · features {}\n",
                sc.arquitectura,
                sc.motor.as_deref().unwrap_or("?"),
                sc.features.join(" ")
            ));
        }
        if let Some(f) = &d.fin {
            s.push_str(&format!(
                "Duró {} s · cerró al iniciar: {} · FPS {:?}\n",
                f.duracion_s, f.cerro_al_iniciar, f.fps_ultimo
            ));
            if !f.dll_faltantes.is_empty() {
                s.push_str(&format!(
                    "DLL que faltaron: {}\n",
                    f.dll_faltantes.join(", ")
                ));
            }
            if let Some(m) = &f.motivo {
                s.push_str(&format!("No arrancó: {m}\n"));
            }
            if !f.launchers.is_empty() {
                s.push_str(&format!("Launchers: {}\n", f.launchers.join(", ")));
            }
            for p in &f.reportes_de_fallo {
                s.push_str(&format!("Reporte de fallo de macOS: {p}\n"));
            }
        }
        s.push_str(&format!("Logs: {}\n", d.logs.join(" · ")));
    }
    s.push_str("--- log de Wine ---\n");
    s.push_str(&lineas[desde..].join("\n"));
    s
}
