//! `cargo xtask schemas`: genera `schemas/` y `app/src/ipc/tipos.ts` desde `hop-model` (spec 12.2).
//! `cargo xtask tablero`: genera el tablero estático desde `hop-results` (spec 6.2, F16).
//! `cargo xtask impacto [base]`: las pruebas que corresponden a lo que cambió (F19).

mod impacto;
mod tablero;

use std::path::Path;

fn main() -> anyhow::Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("schemas") => schemas(),
        Some("tablero") => tablero::generar(),
        Some("impacto") => impacto::correr(std::env::args().nth(2).as_deref()),
        _ => anyhow::bail!("uso: cargo xtask schemas | tablero | impacto [base]"),
    }
}

fn schemas() -> anyhow::Result<()> {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let dir = raiz.join("schemas");
    std::fs::create_dir_all(&dir)?;
    for e in std::fs::read_dir(&dir)? {
        let p = e?.path();
        if p.extension().is_some_and(|x| x == "json") {
            std::fs::remove_file(p)?;
        }
    }
    for (n, s) in hop_model::esquemas() {
        std::fs::write(dir.join(format!("{n}.schema.json")), s)?;
    }
    std::fs::write(raiz.join("app/src/ipc/tipos.ts"), hop_model::tipos_ts())?;
    Ok(())
}
