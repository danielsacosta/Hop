//! Prueba de humo de la Fase 2 (13.6): los comandos Tauri reales, sin webview, sobre `hop-core`
//! real en un `HOP_HOME` temporal. Solo corre desde `tools/control-fase2.sh`, que da el stack y
//! las rutas por entorno; sin ellas sale sin hacer nada (la puerta no usa Wine).
//!
//! `HOP_HOME`: el temporal del script (con `stacks/` y `descargas/` enlazados).
//! `HOP_HUMO_STACK`: el stack del bottle `steam`.
//! `HOP_HUMO_SONDA`: el exe de `gfx.d3d11.basic_scene` para x86_64.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use hop_model::run::{FinRun, Run};
use hop_model::stack::StackInstall;
use hop_model::steam::{AccionSteam, Biblioteca, SteamStatus};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{
    INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
};
use tauri::webview::InvokeRequest;
use tauri::{WebviewWindow, WebviewWindowBuilder};

/// AppID que no existe en Steam, para el juego de prueba.
const APPID: u32 = 4_000_001;

fn invocar<T: DeserializeOwned>(w: &WebviewWindow<MockRuntime>, cmd: &str, args: Value) -> T {
    let r = get_ipc_response(
        w,
        InvokeRequest {
            cmd: cmd.into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            // Origen local de la app en macOS.
            url: "tauri://localhost".parse().unwrap(),
            body: InvokeBody::Json(args),
            headers: Default::default(),
            invoke_key: INVOKE_KEY.into(),
        },
    );
    match r {
        Ok(b) => b
            .deserialize()
            .unwrap_or_else(|e| panic!("{cmd}: respuesta inesperada: {e}")),
        Err(e) => panic!("{cmd} falló: {e}"),
    }
}

/// Un juego instalado en la biblioteca del bottle `steam`: el manifiesto de Steam y la sonda como
/// su exe.
fn plantar_juego(steamapps: &Path, sonda: &Path) {
    let dir = steamapps.join("common/HopHumo");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(sonda, dir.join(sonda.file_name().unwrap())).unwrap();
    std::fs::write(
        steamapps.join(format!("appmanifest_{APPID}.acf")),
        format!(
            "\"AppState\"\n{{\n\t\"appid\"\t\t\"{APPID}\"\n\t\"name\"\t\t\"Hop humo\"\n\t\"StateFlags\"\t\t\"4\"\n\t\"installdir\"\t\t\"HopHumo\"\n\t\"SizeOnDisk\"\t\t\"1\"\n}}\n"
        ),
    )
    .unwrap();
}

/// Un proceso con `Steam.exe` del bottle en su línea de comandos, para que «Jugar» encuentre el
/// cliente corriendo sin abrir el Steam real (no se inicia sesión ni se baja su actualización).
fn suplente_de_steam(steam: &Path) -> std::process::Child {
    std::process::Command::new("/bin/sh")
        .args([
            "-c",
            "sleep 600",
            &steam.join("Steam.exe").display().to_string(),
        ])
        .spawn()
        .unwrap()
}

#[test]
fn los_comandos_reales_instalan_steam_y_juegan_la_sonda_con_metricas_en_vivo() {
    let (Ok(home), Ok(stack), Ok(sonda)) = (
        std::env::var("HOP_HOME"),
        std::env::var("HOP_HUMO_STACK"),
        std::env::var("HOP_HUMO_SONDA"),
    ) else {
        eprintln!(
            "sin HOP_HOME y HOP_HUMO_*: la prueba de humo corre desde tools/control-fase2.sh"
        );
        return;
    };
    let home = PathBuf::from(home);
    let app = mock_builder()
        .manage(hop_app::hop_real().unwrap())
        .invoke_handler(hop_app::manejadores!())
        .build(mock_context(noop_assets()))
        .unwrap();
    let w = WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();

    let s: StackInstall = invocar(&w, "stack_install", json!({ "stackId": stack }));
    assert_eq!(s.stack.id, stack);
    eprintln!("✓ stack_install {stack} (ya estaba: {})", s.ya_estaba);

    let _: AccionSteam = invocar(&w, "steam_install", json!({ "stackId": stack }));
    let st: SteamStatus = invocar(&w, "steam_status", json!({}));
    assert!(st.instalado, "Steam no quedó instalado");
    assert!(st.sesion.is_none(), "no debe haber sesión");
    eprintln!("✓ steam_install y steam_status (instalado, sin sesión)");

    let b: Biblioteca = invocar(&w, "library_list", json!({}));
    assert!(
        b.juegos.is_empty(),
        "biblioteca no vacía: {:?}",
        b.juegos.len()
    );
    eprintln!("✓ library_list vacía");

    let steam = home.join("Steam/prefix/drive_c/Program Files (x86)/Steam");
    plantar_juego(&steam.join("steamapps"), Path::new(&sonda));
    let mut suplente = suplente_de_steam(&steam);

    let r: Run = invocar(&w, "game_run", json!({ "appid": APPID }));
    assert_eq!(r.estado, FinRun::Corriendo);
    let inicio = Instant::now();
    let mut con_muestras = false;
    let mut fps = None;
    let fin = loop {
        let r: Run = invocar(&w, "session_status", json!({ "runId": r.run_id }));
        if r.estado == FinRun::Corriendo {
            con_muestras |= !r.muestras.is_empty();
            fps = r.muestras.iter().rev().find_map(|m| m.fps).or(fps);
        } else {
            break r;
        }
        assert!(
            inicio.elapsed() < Duration::from_secs(180),
            "la sonda no terminó"
        );
        std::thread::sleep(Duration::from_millis(500));
    };
    let _ = suplente.kill();
    let _ = suplente.wait();
    assert!(con_muestras, "no hubo métricas mientras corría");
    // P4: con DXVK, MoltenVK reporta los FPS y llegan en las muestras.
    let fps = fps.expect("ninguna muestra trajo FPS de MoltenVK");
    assert!(fps > 0.0);
    eprintln!("✓ FPS en vivo desde MoltenVK: {fps:.0}");
    assert_eq!(fin.estado, FinRun::Salio, "terminó en {:?}", fin.estado);
    assert_eq!(fin.exit_code, Some(0));
    // Pedido del usuario: la partida deja su diagnóstico con el desenlace.
    let diag: hop_model::run::Diagnostico = serde_json::from_str(
        &std::fs::read_to_string(home.join("runs").join(&fin.run_id).join("diagnostico.json"))
            .expect("diagnostico.json"),
    )
    .unwrap();
    assert_eq!(diag.fin.map(|f| f.exit_code), Some(Some(0)));
    eprintln!("✓ diagnostico.json de la partida");
    let sonda = fin.sonda.expect("la corrida no evaluó la sonda");
    eprintln!(
        "✓ game_run de gfx.d3d11.basic_scene: {:?} {}",
        sonda.estado, sonda.detalle
    );
    assert_eq!(
        format!("{:?}", sonda.estado).to_lowercase(),
        "verde",
        "{}",
        sonda.detalle
    );
}
