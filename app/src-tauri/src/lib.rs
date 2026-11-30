//! App Tauri de Hop (spec 6.1, 7.3). Cada comando Tauri es un adaptador fino sobre `hop-core` con
//! su subcomando `hop` equivalente (lista en `hop_model::ipc::COMANDOS`).

pub mod comandos;

use std::sync::Arc;

use hop_core::Hop;
use hop_core::ports::{Home, RealCapture, RealHttp, SystemClock, SystemProc};

/// El `Hop` real, con `HOP_HOME` o `~/Library/Hop`.
pub fn hop_real() -> std::io::Result<Hop> {
    Ok(Hop {
        home: Home::from_env()?,
        clock: Arc::new(SystemClock::default()),
        proc: Arc::new(SystemProc),
        http: Arc::new(RealHttp),
        capture: Arc::new(RealCapture),
    })
}

/// Arranca la app.
pub fn run() -> tauri::Result<()> {
    let hop = hop_real()?;
    tauri::Builder::default()
        .manage(hop)
        // RF-41: selector de carpetas de macOS para «Cambiar».
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(manejadores!())
        .run(tauri::generate_context!())
}

#[cfg(test)]
mod tests {
    // 7.3: la app registra exactamente los comandos de la lista de paridad.
    #[test]
    fn los_comandos_registrados_son_los_de_la_lista_de_paridad() {
        let ipc: Vec<&str> = hop_model::ipc::COMANDOS.iter().map(|(n, _)| *n).collect();
        assert_eq!(super::comandos::REGISTRADOS, ipc.as_slice());
    }
}
