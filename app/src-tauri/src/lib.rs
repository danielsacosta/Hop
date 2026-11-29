//! App Tauri de Hop (spec 6.1, 7.3). Cada comando Tauri es un adaptador fino sobre `hop-core` con
//! su subcomando `hop` equivalente.

/// Arranca la app.
pub fn run() -> tauri::Result<()> {
    tauri::Builder::default().run(tauri::generate_context!())
}
