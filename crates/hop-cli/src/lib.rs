//! Lógica del binario `hop` (spec 7): parsea, llama a `hop-core` y arma la [`Salida`] JSON. Separada
//! de `main` para probarla con snapshots sin lanzar procesos.

use clap::{Parser, Subcommand};
use hop_core::Hop;
use hop_model::{Codigo, Salida, Version};

#[derive(Parser, Debug)]
#[command(
    name = "hop",
    disable_version_flag = true,
    about = "Contrato de control de Hop (spec 7)"
)]
struct Cli {
    /// Versión de hop en JSON.
    #[arg(long, global = false)]
    version: bool,
    /// Logs humanos por stderr (7.2).
    #[arg(long, global = true)]
    verbose: bool,
    #[command(subcommand)]
    comando: Option<Comando>,
}

#[derive(Subcommand, Debug)]
enum Comando {}

/// Ejecuta `hop` con `args` (sin el nombre del programa).
pub fn ejecutar(args: &[String], _hop: &Hop) -> Salida {
    let cli =
        match Cli::try_parse_from(std::iter::once("hop".to_string()).chain(args.iter().cloned())) {
            Ok(c) => c,
            Err(e) => return error_de_uso(&e),
        };
    if cli.version {
        return Salida::ok(&Version {
            version: env!("CARGO_PKG_VERSION").into(),
        });
    }
    match cli.comando {
        None => Salida::error(Codigo::Uso, "uso", "falta el comando; usa `hop --help`"),
    }
}

fn error_de_uso(e: &clap::Error) -> Salida {
    let primera = e
        .to_string()
        .lines()
        .next()
        .unwrap_or_default()
        .trim_start_matches("error: ")
        .to_string();
    Salida::error(Codigo::Uso, "uso", primera)
}

/// `--help` es lo único que no es JSON: va por stderr y sale con 0.
pub fn es_ayuda(args: &[String]) -> Option<String> {
    match Cli::try_parse_from(std::iter::once("hop".to_string()).chain(args.iter().cloned())) {
        Err(e) if e.kind() == clap::error::ErrorKind::DisplayHelp => Some(e.to_string()),
        _ => None,
    }
}
