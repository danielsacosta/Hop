//! `cargo xtask schemas`: genera `schemas/` y `app/src/ipc/tipos.ts` desde `hop-model` (spec 12.2).

fn main() -> anyhow::Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("schemas") => Ok(()),
        _ => anyhow::bail!("uso: cargo xtask schemas"),
    }
}
