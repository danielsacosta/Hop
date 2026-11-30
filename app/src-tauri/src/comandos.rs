//! Comandos Tauri (spec 7.3): uno por fila de `hop_model::ipc::COMANDOS`, cada uno un adaptador
//! fino sobre `hop-core` con el mismo tipo de salida que su subcomando de `hop`.

use hop_core::{Hop, ajustes, bottles, juegos, launcher, library, profiles, stacks, state, steam};
use hop_model::ErrorSalida;
use hop_model::ajustes::{Ajustes, Almacenamiento};
use hop_model::bottle::Bottle;
use hop_model::perfil::PerfilResuelto;
use hop_model::run::Run;
use hop_model::stack::{StackInstall, StackList};
use hop_model::steam::{AccionSteam, Biblioteca, SteamStatus};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Runtime, State};

type R<T> = Result<T, ErrorSalida>;

fn err(code: &str) -> impl Fn(String) -> ErrorSalida + '_ {
    move |message| ErrorSalida {
        code: code.into(),
        message,
    }
}

/// Progreso de una descarga larga (V1: «Instalando Steam {n}%»).
#[derive(Clone, Serialize)]
pub struct Progreso {
    pub tarea: String,
    pub bytes: u64,
    pub total: Option<u64>,
}

async fn bloqueante<T: Send + 'static>(f: impl FnOnce() -> R<T> + Send + 'static) -> R<T> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| ErrorSalida {
            code: "ipc".into(),
            message: e.to_string(),
        })?
}

#[tauri::command]
pub fn stack_list(hop: State<'_, Hop>) -> R<StackList> {
    stacks::listar(&hop)
        .map(|stacks| StackList { stacks })
        .map_err(|e| err("stack")(e.to_string()))
}

/// Sin `stack_id` instala el stack por defecto del catálogo (`stacks::por_defecto`).
#[tauri::command]
pub async fn stack_install<Rt: Runtime>(
    app: AppHandle<Rt>,
    hop: State<'_, Hop>,
    stack_id: Option<String>,
) -> R<StackInstall> {
    let hop = hop.inner().clone();
    bloqueante(move || {
        let stack_id = stack_id
            .or_else(stacks::por_defecto)
            .ok_or_else(|| err("stack")("catálogo vacío".into()))?;
        let mut p = |c: &str, bytes, total| {
            let _ = app.emit(
                "progreso",
                Progreso {
                    tarea: c.into(),
                    bytes,
                    total,
                },
            );
        };
        stacks::instalar(&hop, &stack_id, &mut p)
            .map(|(stack, ya_estaba)| StackInstall { stack, ya_estaba })
            .map_err(|e| err("stack")(e.to_string()))
    })
    .await
}

#[tauri::command]
pub fn steam_status(hop: State<'_, Hop>) -> R<SteamStatus> {
    steam::estado(&hop).map_err(|e| err("steam")(e.to_string()))
}

#[tauri::command]
pub async fn steam_install<Rt: Runtime>(
    app: AppHandle<Rt>,
    hop: State<'_, Hop>,
    stack_id: Option<String>,
) -> R<AccionSteam> {
    let hop = hop.inner().clone();
    bloqueante(move || {
        let stack = stack_id.or_else(stacks::por_defecto).unwrap_or_default();
        let mut p = |bytes, total| {
            let _ = app.emit(
                "progreso",
                Progreso {
                    tarea: "steam".into(),
                    bytes,
                    total,
                },
            );
        };
        steam::instalar(&hop, &stack, &mut p).map_err(|e| err("steam")(e.to_string()))
    })
    .await
}

#[tauri::command]
pub fn steam_login(hop: State<'_, Hop>) -> R<AccionSteam> {
    steam::login(&hop).map_err(|e| err("steam")(e.to_string()))
}

#[tauri::command]
pub async fn steam_logout(hop: State<'_, Hop>) -> R<AccionSteam> {
    let hop = hop.inner().clone();
    bloqueante(move || steam::logout(&hop).map_err(|e| err("steam")(e.to_string()))).await
}

#[tauri::command]
pub async fn library_list(hop: State<'_, Hop>) -> R<Biblioteca> {
    let hop = hop.inner().clone();
    bloqueante(move || library::listar(&hop).map_err(|e| err("library")(e.to_string()))).await
}

#[tauri::command]
pub fn library_install(hop: State<'_, Hop>, appid: u32) -> R<AccionSteam> {
    steam::uri(&hop, &format!("steam://install/{appid}")).map_err(|e| err("steam")(e.to_string()))
}

#[tauri::command]
pub fn library_verify(hop: State<'_, Hop>, appid: u32) -> R<AccionSteam> {
    steam::uri(&hop, &format!("steam://validate/{appid}")).map_err(|e| err("steam")(e.to_string()))
}

/// RF-05: abre las descargas de Steam para pausarlas.
#[tauri::command]
pub fn library_downloads(hop: State<'_, Hop>) -> R<AccionSteam> {
    steam::uri(&hop, steam::URI_DESCARGAS).map_err(|e| err("steam")(e.to_string()))
}

#[derive(Serialize)]
pub struct Marcas {
    pub appid: u32,
    pub favorito: bool,
    pub oculto: bool,
    pub avisar: bool,
}

/// `marca`: `favorite`, `hidden` o `notify` (como `hop library set --favorite`).
#[tauri::command]
pub fn library_set(hop: State<'_, Hop>, appid: u32, marca: String, valor: bool) -> R<Marcas> {
    let e = |x: state::ErrorEstado| err("estado")(x.to_string());
    let c = state::abrir(&hop).map_err(e)?;
    state::marcar(&c, appid, &marca, valor).map_err(e)?;
    let m = state::marcas(&c, appid).map_err(e)?;
    Ok(Marcas {
        appid,
        favorito: m.favorito,
        oculto: m.oculto,
        avisar: m.avisar,
    })
}

#[tauri::command]
pub fn library_open(hop: State<'_, Hop>, appid: u32) -> R<AccionSteam> {
    library::abrir(&hop, appid)
        .map(|d| AccionSteam {
            accion: "open".into(),
            detalle: d.display().to_string(),
        })
        .map_err(|e| err("library")(e.to_string()))
}

fn resolver(hop: &Hop, appid: u32) -> R<PerfilResuelto> {
    let p =
        profiles::cargar(hop, profiles::CLAVE_PUBLICA).map_err(|e| err("perfil")(e.to_string()))?;
    profiles::resolver(hop, &p, appid).map_err(|e| err("perfil")(e.to_string()))
}

#[tauri::command]
pub fn profile_resolve(hop: State<'_, Hop>, appid: u32) -> R<PerfilResuelto> {
    resolver(&hop, appid)
}

#[tauri::command]
pub fn profile_set(
    hop: State<'_, Hop>,
    appid: u32,
    clave: String,
    valor: String,
) -> R<PerfilResuelto> {
    profiles::fijar(&hop, appid, &clave, &valor).map_err(|e| err("perfil_clave")(e.to_string()))?;
    resolver(&hop, appid)
}

#[tauri::command]
pub fn profile_reset(hop: State<'_, Hop>, appid: u32) -> R<PerfilResuelto> {
    profiles::restablecer(&hop, appid).map_err(|e| err("perfil")(e.to_string()))?;
    resolver(&hop, appid)
}

#[tauri::command]
pub fn session_status(hop: State<'_, Hop>, run_id: String) -> R<Run> {
    launcher::leer(&hop, &run_id).map_err(|e| err("run")(e.to_string()))
}

#[tauri::command]
pub fn session_kill(hop: State<'_, Hop>, run_id: String) -> R<Run> {
    launcher::forzar_cierre(&hop, &run_id).map_err(|e| err("run")(e.to_string()))
}

#[tauri::command]
pub async fn bottle_reset(hop: State<'_, Hop>, bottle_id: String) -> R<Bottle> {
    let hop = hop.inner().clone();
    bloqueante(move || {
        bottles::restablecer(&hop, &bottle_id).map_err(|e| err("bottle")(e.to_string()))
    })
    .await
}

#[tauri::command]
pub fn settings_get(hop: State<'_, Hop>) -> R<Ajustes> {
    ajustes::leer(&hop).map_err(|e| err("ajuste")(e.to_string()))
}

#[tauri::command]
pub fn settings_set(hop: State<'_, Hop>, clave: String, valor: String) -> R<Ajustes> {
    ajustes::fijar(&hop, &clave, &valor).map_err(|e| err("ajuste")(e.to_string()))
}

#[tauri::command]
pub async fn storage(hop: State<'_, Hop>) -> R<Almacenamiento> {
    let hop = hop.inner().clone();
    bloqueante(move || ajustes::almacenamiento(&hop).map_err(|e| err("ajuste")(e.to_string())))
        .await
}

#[tauri::command]
pub async fn library_reset(hop: State<'_, Hop>, appid: u32) -> R<Vec<String>> {
    let hop = hop.inner().clone();
    bloqueante(move || juegos::restablecer_entorno(&hop, appid).map_err(|e| error_juego(&e))).await
}

fn error_juego(e: &juegos::ErrorJuego) -> ErrorSalida {
    let code = match e {
        juegos::ErrorJuego::NoInstalado(_) => "no_instalado",
        juegos::ErrorJuego::NoCompatible(_) => "no_compatible",
        _ => "juego",
    };
    ErrorSalida {
        code: code.into(),
        message: e.to_string(),
    }
}

/// «Jugar» (RF-20): lanza el juego en un hilo y devuelve la corrida en cuanto existe; V5 la sigue
/// con `session_status`.
#[tauri::command]
pub async fn game_run(hop: State<'_, Hop>, appid: u32) -> R<Run> {
    let hop = hop.inner().clone();
    let (tx, rx) = std::sync::mpsc::channel::<R<Run>>();
    std::thread::spawn(move || {
        let tx2 = tx.clone();
        let r = juegos::jugar(&hop, appid, None, &mut |run| {
            let _ = tx2.send(Ok(run.clone()));
        });
        if let Err(e) = r {
            let _ = tx.send(Err(error_juego(&e)));
        }
    });
    bloqueante(move || {
        rx.recv().unwrap_or_else(|e| {
            Err(ErrorSalida {
                code: "juego".into(),
                message: e.to_string(),
            })
        })
    })
    .await
}

#[tauri::command]
pub fn session_focus(hop: State<'_, Hop>, run_id: String) -> R<Run> {
    launcher::al_frente(&hop, &run_id).map_err(|e| err("run")(e.to_string()))
}

#[derive(Serialize)]
pub struct Registro {
    pub run_id: String,
    pub registro: String,
}

#[tauri::command]
pub fn session_log(hop: State<'_, Hop>, run_id: String) -> R<Registro> {
    let r = launcher::leer(&hop, &run_id).map_err(|e| err("run")(e.to_string()))?;
    Ok(Registro {
        registro: juegos::registro(&hop, &r),
        run_id,
    })
}

/// Nombres registrados en `generate_handler!`, en el mismo orden (prueba de paridad).
pub const REGISTRADOS: &[&str] = &[
    "stack_list",
    "stack_install",
    "steam_status",
    "steam_install",
    "steam_login",
    "steam_logout",
    "library_list",
    "library_install",
    "library_verify",
    "library_set",
    "library_open",
    "library_reset",
    "library_downloads",
    "profile_resolve",
    "profile_set",
    "profile_reset",
    "game_run",
    "session_status",
    "session_focus",
    "session_log",
    "session_kill",
    "bottle_reset",
    "settings_get",
    "settings_set",
    "storage",
];

#[macro_export]
macro_rules! manejadores {
    () => {
        tauri::generate_handler![
            $crate::comandos::stack_list,
            $crate::comandos::stack_install,
            $crate::comandos::steam_status,
            $crate::comandos::steam_install,
            $crate::comandos::steam_login,
            $crate::comandos::steam_logout,
            $crate::comandos::library_list,
            $crate::comandos::library_install,
            $crate::comandos::library_verify,
            $crate::comandos::library_set,
            $crate::comandos::library_open,
            $crate::comandos::library_reset,
            $crate::comandos::library_downloads,
            $crate::comandos::profile_resolve,
            $crate::comandos::profile_set,
            $crate::comandos::profile_reset,
            $crate::comandos::game_run,
            $crate::comandos::session_status,
            $crate::comandos::session_focus,
            $crate::comandos::session_log,
            $crate::comandos::session_kill,
            $crate::comandos::bottle_reset,
            $crate::comandos::settings_get,
            $crate::comandos::settings_set,
            $crate::comandos::storage,
        ]
    };
}
