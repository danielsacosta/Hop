//! Paridad CLI ↔ IPC (spec 7.3): cada comando Tauri y su subcomando `hop`, con el mismo tipo de
//! salida. La app registra exactamente esta lista y el CLI acepta cada subcomando: lo comprueban
//! las pruebas de paridad de `hop-app` y de `hop-cli`.

/// (comando Tauri, subcomando de `hop`).
pub const COMANDOS: &[(&str, &[&str])] = &[
    ("stack_list", &["stack", "list"]),
    ("stack_install", &["stack", "install"]),
    ("steam_status", &["steam", "status"]),
    ("steam_install", &["steam", "install"]),
    ("steam_login", &["steam", "login"]),
    ("steam_logout", &["steam", "logout"]),
    ("library_list", &["library", "list"]),
    ("library_install", &["library", "install"]),
    ("library_verify", &["library", "verify"]),
    ("library_set", &["library", "set"]),
    ("library_open", &["library", "open"]),
    ("library_reset", &["library", "reset"]),
    ("library_downloads", &["library", "downloads"]),
    ("profile_resolve", &["profile", "resolve"]),
    ("profile_set", &["profile", "set"]),
    ("profile_reset", &["profile", "reset"]),
    ("game_run", &["run"]),
    ("session_status", &["session", "status"]),
    ("session_focus", &["session", "focus"]),
    ("session_log", &["session", "log"]),
    ("session_kill", &["session", "kill"]),
    ("bottle_reset", &["bottle", "reset"]),
    ("settings_get", &["settings", "get"]),
    ("settings_set", &["settings", "set"]),
    ("storage", &["settings", "storage"]),
];
