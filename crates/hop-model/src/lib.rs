//! Tipos compartidos de Hop: ids, stacks, bottles, perfiles, features, veredictos, corridas y
//! salidas del CLI (spec 12.2). Todo lo que cruza el CLI o el IPC se define aquí, con su JSON
//! Schema (`schemas/`) y su tipo de TypeScript (`app/src/ipc/tipos.ts`), generados por
//! `cargo xtask schemas`.

pub mod ajustes;
pub mod bottle;
pub mod features;
pub mod ipc;
pub mod perfil;
pub mod prueba;
pub mod run;
pub mod salida;
pub mod scan;
pub mod stack;
pub mod steam;
pub mod telemetria;

pub use features::{FEATURES, Feature, es_bloqueante, feature};
pub use salida::{Codigo, ErrorSalida, SCHEMA_VERSION, Salida, Version};

/// Tipos exportados a `schemas/` y a TypeScript. `xtask` recorre esta lista.
#[macro_export]
macro_rules! para_cada_tipo_exportado {
    ($m:ident) => {
        $m!($crate::salida::ErrorSalida, "error");
        $m!($crate::salida::Version, "version");
        $m!($crate::features::Feature, "feature");
        $m!($crate::stack::Traductor, "traductor");
        $m!($crate::stack::Componente, "componente");
        $m!($crate::stack::Stack, "stack");
        $m!($crate::stack::StackList, "stack-list");
        $m!($crate::stack::StackInstall, "stack-install");
        $m!($crate::bottle::TipoBottle, "tipo-bottle");
        $m!($crate::bottle::Bottle, "bottle");
        $m!($crate::bottle::BottleBorrado, "bottle-borrado");
        $m!($crate::run::FinRun, "fin-run");
        $m!($crate::run::Muestra, "muestra");
        $m!($crate::run::Run, "run");
        $m!($crate::run::Diagnostico, "diagnostico");
        $m!($crate::prueba::ResultadoPrueba, "resultado-prueba");
        $m!($crate::prueba::Conformance, "conformance");
        $m!($crate::prueba::FilaResultado, "fila-resultado");
        $m!($crate::prueba::Historial, "historial");
        $m!($crate::telemetria::Reporte, "reporte");
        $m!($crate::telemetria::ReporteOut, "reporte-out");
        $m!($crate::telemetria::FilaMapa, "fila-mapa");
        $m!($crate::telemetria::MapaTelemetria, "mapa-telemetria");
        $m!($crate::run::FinDiagnostico, "fin-diagnostico");
        $m!($crate::run::Ventana, "ventana");
        $m!($crate::run::CaptureOut, "capture");
        $m!($crate::scan::Scan, "scan");
        $m!($crate::perfil::Opciones, "opciones");
        $m!($crate::perfil::Partidas, "partidas");
        $m!($crate::perfil::CanalWine, "canal-wine");
        $m!($crate::perfil::Perfil, "profile");
        $m!($crate::perfil::Perfiles, "profiles");
        $m!($crate::perfil::Capa, "capa");
        $m!($crate::perfil::PerfilResuelto, "profile-resolve");
        $m!($crate::perfil::PerfilesActualizados, "profiles-update");
        $m!($crate::prueba::Veredicto, "veredicto");
        $m!($crate::prueba::EstadoPrueba, "estado-prueba");
        $m!($crate::prueba::ResultadoSonda, "resultado-sonda");
        $m!($crate::prueba::CoberturaFeature, "cobertura-feature");
        $m!($crate::prueba::Cobertura, "coverage");
        $m!($crate::steam::Cuenta, "cuenta");
        $m!($crate::steam::Descarga, "descarga");
        $m!($crate::steam::SteamStatus, "steam-status");
        $m!($crate::steam::VeredictoJuego, "veredicto-juego");
        $m!($crate::steam::Juego, "juego");
        $m!($crate::steam::Biblioteca, "library");
        $m!($crate::steam::AccionSteam, "accion-steam");
        $m!($crate::ajustes::Ajustes, "settings");
        $m!($crate::ajustes::Almacenamiento, "storage");
    };
}

/// `(nombre, JSON Schema)` de cada tipo exportado, como se guarda en `schemas/<nombre>.schema.json`.
pub fn esquemas() -> Vec<(&'static str, String)> {
    let mut v = Vec::new();
    macro_rules! uno {
        ($t:ty, $n:literal) => {
            let s = schemars::schema_for!($t);
            v.push((
                $n,
                serde_json::to_string_pretty(&s).unwrap_or_default() + "\n",
            ));
        };
    }
    para_cada_tipo_exportado!(uno);
    v
}

/// Contenido de `app/src/ipc/tipos.ts`: una declaración de TypeScript por tipo exportado.
pub fn tipos_ts() -> String {
    use ts_rs::TS;
    let mut s = String::from(
        "// Generado por `cargo xtask schemas` desde hop-model. No se edita a mano (spec 12.5).\n",
    );
    macro_rules! uno {
        ($t:ty, $n:literal) => {
            s.push_str("\nexport ");
            s.push_str(&<$t>::decl());
            s.push('\n');
        };
    }
    para_cada_tipo_exportado!(uno);
    // serde_json escribe u64 como número JSON y el IPC lo entrega como `number` (los valores de Hop
    // —bytes, segundos— caben en 2^53); ts-rs los declara `bigint`.
    s.replace("bigint", "number")
}

#[cfg(test)]
mod generados {
    use std::path::Path;

    fn raiz() -> &'static Path {
        Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
    }

    // 13.2: lo versionado coincide con lo que generan los tipos.
    #[test]
    fn los_esquemas_versionados_estan_al_dia() {
        for (n, s) in super::esquemas() {
            let p = raiz().join(format!("schemas/{n}.schema.json"));
            let en_disco = std::fs::read_to_string(&p).unwrap_or_default();
            assert!(
                en_disco == s,
                "{} desactualizado: corre `cargo xtask schemas`",
                p.display()
            );
        }
    }

    #[test]
    fn los_tipos_de_typescript_estan_al_dia() {
        let p = raiz().join("app/src/ipc/tipos.ts");
        let en_disco = std::fs::read_to_string(&p).unwrap_or_default();
        assert!(
            en_disco == super::tipos_ts(),
            "tipos.ts desactualizado: corre `cargo xtask schemas`"
        );
    }
}
