//! `cargo xtask schemas`: genera `schemas/` y `app/src/ipc/tipos.ts` desde `hop-model` (spec 12.2).

use std::path::Path;

fn main() -> anyhow::Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("schemas") => schemas(),
        _ => anyhow::bail!("uso: cargo xtask schemas"),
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
