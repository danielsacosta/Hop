//! Lógica del binario `hop` (spec 7): parsea, llama a `hop-core` y arma la [`Salida`] JSON. Separada
//! de `main` para probarla con snapshots sin lanzar procesos.

use clap::{Parser, Subcommand};
use hop_core::Hop;
use hop_core::bottles::{self, ErrorBottle};
use hop_core::stacks::{self, ErrorStack};
use hop_model::bottle::{BottleBorrado, TipoBottle};
use hop_model::stack::{StackInstall, StackList};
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
enum Comando {
    /// Stacks de Wine y traductores (8.1).
    #[command(subcommand)]
    Stack(ComandoStack),
    /// Prefijos de Wine (8.2).
    #[command(subcommand)]
    Bottle(ComandoBottle),
}

#[derive(Subcommand, Debug)]
enum ComandoBottle {
    /// Crea un prefijo limpio con un stack fijo.
    Create {
        #[arg(long)]
        stack: String,
        #[arg(long, value_enum, default_value = "probe")]
        kind: Tipo,
        #[arg(long)]
        id: Option<String>,
    },
    /// Clona un bottle (copia APFS).
    Clone {
        bottle_id: String,
        #[arg(long)]
        id: Option<String>,
    },
    /// Restablece el prefijo conservando las partidas guardadas.
    Reset { bottle_id: String },
    /// Borra un bottle.
    Delete { bottle_id: String },
}

#[derive(clap::ValueEnum, Clone, Copy, Debug)]
enum Tipo {
    Steam,
    Game,
    Probe,
}

impl From<Tipo> for TipoBottle {
    fn from(t: Tipo) -> Self {
        match t {
            Tipo::Steam => TipoBottle::Steam,
            Tipo::Game => TipoBottle::Game,
            Tipo::Probe => TipoBottle::Probe,
        }
    }
}

#[derive(Subcommand, Debug)]
enum ComandoStack {
    /// Versiones instaladas de Wine y traductores.
    List,
    /// Descarga e instala un stack inmutable.
    Install { stack_id: String },
}

/// Ejecuta `hop` con `args` (sin el nombre del programa).
pub fn ejecutar(args: &[String], hop: &Hop) -> Salida {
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
    let verbose = cli.verbose;
    match cli.comando {
        None => Salida::error(Codigo::Uso, "uso", "falta el comando; usa `hop --help`"),
        Some(Comando::Stack(ComandoStack::List)) => match stacks::listar(hop) {
            Ok(stacks) => Salida::ok(&StackList { stacks }),
            Err(e) => error_stack(&e),
        },
        Some(Comando::Stack(ComandoStack::Install { stack_id })) => {
            let mut progreso = |c: &str, b: u64, t: Option<u64>| {
                if verbose {
                    eprintln!("{c}: {b} de {}", t.map_or("?".into(), |t| t.to_string()));
                }
            };
            match stacks::instalar(hop, &stack_id, &mut progreso) {
                Ok((stack, ya_estaba)) => Salida::ok(&StackInstall { stack, ya_estaba }),
                Err(e) => error_stack(&e),
            }
        }
        Some(Comando::Bottle(c)) => match c {
            ComandoBottle::Create { stack, kind, id } => {
                bottle(bottles::crear(hop, &stack, kind.into(), id.as_deref()))
            }
            ComandoBottle::Clone { bottle_id, id } => {
                bottle(bottles::clonar(hop, &bottle_id, id.as_deref()))
            }
            ComandoBottle::Reset { bottle_id } => bottle(bottles::restablecer(hop, &bottle_id)),
            ComandoBottle::Delete { bottle_id } => match bottles::borrar(hop, &bottle_id) {
                Ok(()) => Salida::ok(&BottleBorrado { bottle_id }),
                Err(e) => error_bottle(&e),
            },
        },
    }
}

fn bottle(r: Result<hop_model::bottle::Bottle, ErrorBottle>) -> Salida {
    match r {
        Ok(b) => Salida::ok(&b),
        Err(e) => error_bottle(&e),
    }
}

fn error_bottle(e: &ErrorBottle) -> Salida {
    let code = match e {
        ErrorBottle::StackNoInstalado(_) => "stack_no_instalado",
        ErrorBottle::NoExiste(_) => "bottle_no_existe",
        ErrorBottle::YaExiste(_) => "bottle_ya_existe",
        ErrorBottle::Timeout => return Salida::error(Codigo::Timeout, "timeout", e.to_string()),
        _ => "bottle",
    };
    let codigo = if code == "bottle" {
        Codigo::Runtime
    } else {
        Codigo::Uso
    };
    Salida::error(codigo, code, e.to_string())
}

fn error_stack(e: &ErrorStack) -> Salida {
    match e {
        ErrorStack::Desconocido(_) => {
            Salida::error(Codigo::Uso, "stack_desconocido", e.to_string())
        }
        ErrorStack::Sha256 { .. } => Salida::error(Codigo::Runtime, "sha256", e.to_string()),
        _ => Salida::error(Codigo::Runtime, "stack", e.to_string()),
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
