//! `cargo xtask impacto [base]` (F19, spec 11.2 paso 2): qué pruebas corren según lo que cambió
//! desde `base` (por defecto `HEAD`, más lo que no está commiteado). Sigue la tabla 4.3 de la
//! skill: solo lo que el cambio toca; la puerta cubre el resto.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

/// (comando, por qué).
pub type Prueba = (String, String);

/// Pruebas para una lista de archivos cambiados (rutas relativas al repo).
pub fn pruebas(archivos: &[String]) -> Vec<Prueba> {
    // Un comando una sola vez, con el primer archivo que lo pidió.
    let mut v: BTreeMap<String, String> = BTreeMap::new();
    let mut agregar = |c: &str, p: String| {
        v.entry(c.to_string()).or_insert(p);
    };
    for a in archivos {
        let a = a.as_str();
        let empieza = |p: &str| a.starts_with(p);
        if empieza("spec/") || empieza(".claude/") || a == "CLAUDE.md" || a == "README.md" {
            continue;
        }
        if empieza("crates/hop-model/") {
            agregar(
                "cargo nextest run --workspace",
                format!("{a}: tipos compartidos"),
            );
            agregar(
                "cargo xtask schemas && git diff --exit-code schemas app/src/ipc/tipos.ts",
                format!("{a}: esquemas y tipos TS"),
            );
        } else if empieza("crates/hop-scan/") {
            agregar(
                "cargo nextest run -p hop-scan",
                format!("{a}: corpus de fixtures/exe"),
            );
        } else if empieza("crates/hop-oracle/") {
            agregar(
                "cargo nextest run -p hop-oracle",
                format!("{a}: oráculos en su borde"),
            );
            agregar(
                "tools/control-fase1.sh",
                format!("{a}: las sondas con los oráculos nuevos (L3)"),
            );
        } else if empieza("crates/hop-core/catalogo/stacks.toml") {
            agregar(
                "tools/verificar-catalogo.sh",
                format!("{a}: que cada descarga siga existiendo"),
            );
            agregar(
                "tools/control-fase1.sh <stack_id>",
                format!("{a}: L1 y L3 en cada stack que cambió"),
            );
            agregar(
                "hop conformance --stack <stack_id>",
                format!("{a}: L2 en cada stack que cambió"),
            );
        } else if empieza("crates/hop-core/src/conformance.rs")
            || empieza("crates/hop-core/catalogo/l2")
        {
            agregar(
                "cargo nextest run -p hop-core -E 'binary(conformance)'",
                format!("{a}: L2"),
            );
            agregar(
                "hop conformance --suite <suite>",
                format!("{a}: L2 real en una suite"),
            );
        } else if empieza("crates/hop-core/src/trazas.rs") || empieza("traces/") {
            agregar(
                "cargo nextest run -p hop-core -E 'binary(trazas)'",
                format!("{a}: L4"),
            );
            agregar(
                "hop trace run hop-probe-d3d11",
                format!("{a}: L4 real con la traza de la sonda"),
            );
        } else if ["launcher", "wine", "bottles", "stacks", "sondas", "capture"]
            .iter()
            .any(|m| a == format!("crates/hop-core/src/{m}.rs"))
        {
            agregar(
                "cargo nextest run -p hop-core",
                format!("{a}: hop-core con fakes"),
            );
            agregar(
                "HOP_L1_STACK=<stack_id> cargo nextest run --profile l1 -p hop-core",
                format!("{a}: toca Wine (L1)"),
            );
            agregar("tools/control-fase1.sh", format!("{a}: toca Wine (L3)"));
        } else if ["juegos", "steam", "library"]
            .iter()
            .any(|m| a == format!("crates/hop-core/src/{m}.rs"))
        {
            agregar(
                "cargo nextest run -p hop-core",
                format!("{a}: hop-core con fakes"),
            );
            agregar(
                "tools/control-fase2.sh",
                format!("{a}: jugar y Steam de punta a punta"),
            );
        } else if empieza("crates/hop-core/") {
            agregar(
                "cargo nextest run -p hop-core",
                format!("{a}: hop-core con fakes"),
            );
        } else if empieza("crates/hop-cli/") {
            agregar(
                "cargo nextest run -p hop-cli",
                format!("{a}: snapshots y paridad del CLI"),
            );
        } else if empieza("crates/hop-telemetry/") {
            agregar(
                "cargo nextest run -p hop-telemetry",
                format!("{a}: servidor de telemetría"),
            );
        } else if let Some(resto) = a.strip_prefix("probes/src/bin/") {
            let sonda = resto.trim_end_matches(".rs").replace('_', "?");
            agregar(
                "cargo build --release --manifest-path probes/Cargo.toml --target x86_64-pc-windows-gnu --target i686-pc-windows-gnu",
                format!("{a}: compilar las sondas"),
            );
            agregar(
                &format!("hop run probes/target/<target>/release/hop-probe-{sonda}.exe"),
                format!("{a}: la sonda en cada arquitectura (L3)"),
            );
        } else if empieza("probes/") {
            agregar(
                "tools/control-fase1.sh",
                format!("{a}: todas las sondas (L3)"),
            );
        } else if empieza("app/src-tauri/") {
            agregar(
                "cargo nextest run -p hop-app",
                format!("{a}: comandos Tauri y paridad"),
            );
            agregar(
                "tools/control-fase2.sh",
                format!("{a}: humo de los comandos reales"),
            );
        } else if let Some(resto) = a.strip_prefix("app/src/vistas/") {
            let vista = resto.split('/').next().unwrap_or(resto);
            agregar(
                &format!("npm --prefix app test -- --run src/vistas/{vista}"),
                format!("{a}: la vista"),
            );
            agregar(
                &format!("npm --prefix app run e2e -- capturas.spec.ts -g \"{vista}\""),
                format!("{a}: sus capturas"),
            );
        } else if empieza("app/") {
            agregar(
                "npm --prefix app test -- --run",
                format!("{a}: toda la interfaz"),
            );
            agregar(
                "npm --prefix app run e2e",
                format!("{a}: recorridos y capturas"),
            );
        } else if empieza("xtask/") {
            agregar(
                "cargo nextest run -p xtask",
                format!("{a}: tareas del repo"),
            );
        } else if empieza("tools/") {
            agregar("bash -n <script>", format!("{a}: script de desarrollo"));
        }
    }
    v.into_iter().collect()
}

fn git(args: &[&str]) -> anyhow::Result<String> {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let o = Command::new("git").args(args).current_dir(raiz).output()?;
    anyhow::ensure!(o.status.success(), "git {args:?} falló");
    Ok(String::from_utf8_lossy(&o.stdout).to_string())
}

pub fn correr(base: Option<&str>) -> anyhow::Result<()> {
    let base = base.unwrap_or("HEAD");
    let mut archivos: BTreeSet<String> = git(&["diff", "--name-only", base])?
        .lines()
        .map(str::to_string)
        .collect();
    for l in git(&["status", "--porcelain"])?.lines() {
        if let Some(a) = l.get(3..) {
            archivos.insert(a.to_string());
        }
    }
    let archivos: Vec<String> = archivos.into_iter().collect();
    let p = pruebas(&archivos);
    let salida = serde_json::json!({
        "base": base,
        "archivos": archivos,
        "pruebas": p.iter().map(|(c, por)| serde_json::json!({ "comando": c, "por": por })).collect::<Vec<_>>(),
        "siempre": "tools/puerta.sh rapida <crate|app> por tarea y tools/puerta.sh por feature",
    });
    println!("{}", serde_json::to_string_pretty(&salida)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn comandos(a: &[&str]) -> Vec<String> {
        pruebas(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>())
            .into_iter()
            .map(|(c, _)| c)
            .collect()
    }

    #[test]
    fn la_spec_y_la_skill_no_piden_pruebas() {
        assert!(
            comandos(&[
                "spec/10-metodologia-de-pruebas.md",
                ".claude/skills/x/SKILL.md"
            ])
            .is_empty()
        );
    }

    #[test]
    fn tocar_el_launcher_pide_l1_y_l3() {
        let c = comandos(&["crates/hop-core/src/launcher.rs"]);
        assert!(c.iter().any(|c| c.contains("--profile l1")));
        assert!(c.iter().any(|c| c == "tools/control-fase1.sh"));
    }

    #[test]
    fn una_vista_pide_su_prueba_y_sus_capturas_sin_repetir() {
        let c = comandos(&[
            "app/src/vistas/Detalle/useDetalle.ts",
            "app/src/vistas/Detalle/DetalleVista.tsx",
        ]);
        assert_eq!(
            c,
            [
                "npm --prefix app run e2e -- capturas.spec.ts -g \"Detalle\"",
                "npm --prefix app test -- --run src/vistas/Detalle"
            ]
        );
    }

    #[test]
    fn una_sonda_pide_compilarla_y_correrla() {
        let c = comandos(&["probes/src/bin/gfx_d3d11_basic_scene.rs"]);
        assert!(
            c.iter()
                .any(|c| c.contains("hop-probe-gfx?d3d11?basic?scene.exe"))
        );
    }

    #[test]
    fn el_catalogo_de_stacks_pide_l2_y_l3() {
        let c = comandos(&["crates/hop-core/catalogo/stacks.toml"]);
        assert!(c.iter().any(|c| c.starts_with("hop conformance")));
        assert!(c.iter().any(|c| c == "tools/verificar-catalogo.sh"));
        assert!(c.iter().any(|c| c.starts_with("tools/control-fase1.sh")));
    }
}
