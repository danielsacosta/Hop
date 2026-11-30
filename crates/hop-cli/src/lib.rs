//! Lógica del binario `hop` (spec 7): parsea, llama a `hop-core` y arma la [`Salida`] JSON. Separada
//! de `main` para probarla con snapshots sin lanzar procesos.

use clap::{Parser, Subcommand};
use hop_core::Hop;
use hop_core::bottles::{self, ErrorBottle};
use hop_core::capture::{self, ErrorCaptura};
use hop_core::launcher::{self, Destino, ErrorRun, Lanzamiento};
use hop_core::profiles::{self, ErrorPerfil};
use hop_core::stacks::{self, ErrorStack};
use hop_model::bottle::{BottleBorrado, TipoBottle};
use hop_model::perfil::PerfilesActualizados;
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
    /// Lanza un juego por appid o un exe en un bottle, y graba métricas (8.6).
    Run {
        /// appid de Steam o ruta de un .exe.
        objetivo: String,
        /// Bottle existente.
        #[arg(long, conflicts_with = "stack")]
        bottle: Option<String>,
        /// Stack para un bottle de sonda efímero.
        #[arg(long)]
        stack: Option<String>,
        /// Ventana de observación: seguir vivo al final es lo esperado (`90s`).
        #[arg(long)]
        duration: Option<String>,
        /// Límite para procesos que deben terminar solos (código 30).
        #[arg(long, default_value = "120s")]
        timeout: String,
        /// Argumentos para el exe.
        #[arg(last = true)]
        args: Vec<String>,
    },
    /// Analiza el ejecutable sin ejecutarlo (9.1).
    Scan { exe: std::path::PathBuf },
    /// Cobertura del mapa de features (10.3.2).
    Coverage {
        #[arg(long)]
        stack: Option<String>,
        /// Carpeta con juegos de Windows, una subcarpeta por juego (solo lectura).
        #[arg(long)]
        dir: Option<std::path::PathBuf>,
    },
    /// L2 (F15): pruebas de conformance de Wine contra un stack; una línea JSON por prueba con
    /// `--verbose`.
    Conformance {
        #[arg(long)]
        stack: Option<String>,
        /// Solo una suite (`d3d8`, `d3d9`, `d3d10core`, `d3d11`, `dxgi`).
        #[arg(long)]
        suite: Option<String>,
        /// Escribe en este archivo la línea base de fallas del stack con estos resultados.
        #[arg(long)]
        linea_base: Option<std::path::PathBuf>,
    },
    /// L5 (F20): juega un juego instalado durante `--duration` con su script y aplica los
    /// oráculos de juego (10.6). Usa scripts/<appid>.toml si existe.
    L5 {
        appid: u32,
        #[arg(long)]
        script: Option<std::path::PathBuf>,
        #[arg(long, default_value = "90s")]
        duration: String,
    },
    /// RF-53: arma el reporte de telemetría de una partida; solo lo envía con `--send` y la
    /// telemetría aceptada.
    Report {
        run_id: String,
        #[arg(long)]
        send: bool,
    },
    /// Telemetría (F21).
    #[command(subcommand)]
    Telemetry(ComandoTelemetria),
    /// L4 (F17): trazas de apitrace.
    #[command(subcommand)]
    Trace(ComandoTraza),
    /// `hop-results` (F16): historial de pruebas por commit, lo más nuevo primero.
    Results {
        #[arg(long)]
        stack: Option<String>,
        #[arg(long, default_value_t = 200)]
        limite: u32,
    },
    /// Captura de pantalla y estado del proceso de una corrida.
    Capture { run_id: String },
    /// Sesión en curso.
    #[command(subcommand)]
    Session(ComandoSession),
    /// Cliente de Steam (RF-01 a RF-06).
    #[command(subcommand)]
    Steam(ComandoSteam),
    /// Biblioteca de Steam (RF-03 a RF-16).
    #[command(subcommand)]
    Library(ComandoBiblioteca),
    /// Perfil de un juego (8.3).
    #[command(subcommand)]
    Profile(ComandoPerfil),
    /// Perfiles firmados de hop-profiles.
    #[command(subcommand)]
    Profiles(ComandoPerfiles),
    /// Ajustes de la app (RF-40 a RF-42).
    #[command(subcommand)]
    Settings(ComandoAjustes),
}

#[derive(Subcommand, Debug)]
enum ComandoSteam {
    /// Instala el cliente de Steam de Valve en el bottle `steam`.
    Install {
        /// Stack del bottle `steam` (por defecto el primero del catálogo).
        #[arg(long)]
        stack: Option<String>,
    },
    /// Sesión, si corre y descargas.
    Status,
    /// Abre la ventana de login de Steam.
    Login,
    /// Cierra la sesión.
    Logout,
}

#[derive(Subcommand, Debug)]
enum ComandoBiblioteca {
    /// Juegos con veredicto, horas, última vez y favoritos.
    List {
        #[arg(long, conflicts_with = "not_installed")]
        installed: bool,
        #[arg(long)]
        not_installed: bool,
    },
    /// Pide a Steam instalar un juego.
    Install { appid: u32 },
    /// Pide a Steam verificar los archivos de un juego.
    Verify { appid: u32 },
    /// Abre las descargas de Steam para pausarlas (RF-05: Steam no pausa desde fuera).
    Downloads,
    /// Muestra la carpeta del juego en el Finder (RF-32).
    Open { appid: u32 },
    /// Restablece el entorno del juego sin tocar partidas (V6 paso 3).
    Reset { appid: u32 },
    /// Marcas locales.
    Set {
        appid: u32,
        #[arg(long)]
        favorite: Option<bool>,
        #[arg(long)]
        hidden: Option<bool>,
        #[arg(long)]
        notify: Option<bool>,
    },
}

#[derive(Subcommand, Debug)]
enum ComandoPerfil {
    /// Perfil final después de aplicar todas las capas.
    Resolve { appid: u32 },
    /// Escribe una clave en la capa de usuario: `show_fps=true`.
    Set { appid: u32, asignacion: String },
    /// Borra la capa de usuario.
    Reset { appid: u32 },
}

#[derive(Subcommand, Debug)]
enum ComandoPerfiles {
    /// Descarga y verifica el JSON firmado de perfiles.
    Update,
}

#[derive(Subcommand, Debug)]
enum ComandoSession {
    /// Estado y métricas de una corrida.
    Status { run_id: String },
    /// Trae la ventana del juego al frente («Volver al juego»).
    Focus { run_id: String },
    /// Últimas líneas del log de Wine («Copiar registro técnico»).
    /// Registro técnico de una corrida; sin `run_id`, la última partida.
    Log { run_id: Option<String> },
    /// Fuerza el cierre de una corrida.
    Kill { run_id: String },
    /// Manda una tecla a la ventana del juego (`key:Escape`, `key:Return`, `key:a`…); para grabar
    /// scripts de L5 (11.6). Necesita el permiso de Accesibilidad de macOS.
    Input { run_id: String, tecla: String },
}

#[derive(Subcommand, Debug)]
enum ComandoAjustes {
    /// Ajustes de la app.
    Get,
    /// Cambia un ajuste: `actualizar_auto`, `abrir_al_iniciar`, `idioma`, `telemetria`.
    Set { clave: String, valor: String },
    /// Uso del disco por juegos y componentes.
    Storage,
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
enum ComandoTelemetria {
    /// Trae el mapa agregado de hop-telemetry (HOP_TELEMETRY_URL); entra al veredicto como L6.
    Pull,
}

#[derive(Subcommand, Debug)]
enum ComandoTraza {
    /// Las trazas de traces/catalogo.toml.
    List,
    /// Instala apitrace para 32 y 64 bits en HOP_HOME/herramientas.
    Setup,
    /// Repite una traza con un stack y la compara con su referencia.
    Run {
        nombre: String,
        #[arg(long)]
        stack: Option<String>,
        /// Guarda las capturas como referencia (solo para una traza propia).
        #[arg(long)]
        referencia: bool,
    },
}

#[derive(Subcommand, Debug)]
enum ComandoStack {
    /// Versiones instaladas de Wine y traductores.
    List,
    /// Descarga e instala un stack inmutable; sin id, el por defecto del catálogo (RF-40).
    Install { stack_id: Option<String> },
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
            let Some(stack_id) = stack_id.or_else(stacks::por_defecto) else {
                return Salida::error(Codigo::Uso, "stack", "el catálogo no tiene stacks");
            };
            match stacks::instalar(hop, &stack_id, &mut progreso) {
                Ok((stack, ya_estaba)) => Salida::ok(&StackInstall { stack, ya_estaba }),
                Err(e) => error_stack(&e),
            }
        }
        Some(Comando::Run {
            objetivo,
            bottle,
            stack,
            duration,
            timeout,
            args,
        }) => {
            let duracion = match duration.as_deref().map(launcher::parsear_duracion) {
                Some(None) => return Salida::error(Codigo::Uso, "uso", "duration inválida"),
                Some(d) => d,
                None => None,
            };
            let exe = std::path::PathBuf::from(&objetivo);
            if let (Ok(appid), false) = (objetivo.parse::<u32>(), exe.exists()) {
                return match hop_core::juegos::jugar(hop, appid, duracion, &mut |_| {}) {
                    Ok(r) => Salida::con(launcher::codigo(&r), &r),
                    Err(e) => error_juego(&e),
                };
            }
            let destino = match (bottle, stack) {
                (Some(b), _) => Destino::Bottle(b),
                (None, Some(s)) => Destino::StackEfimero(s),
                (None, None) => {
                    return Salida::error(Codigo::Uso, "uso", "falta --bottle o --stack");
                }
            };
            let Some(timeout) = launcher::parsear_duracion(&timeout) else {
                return Salida::error(Codigo::Uso, "uso", format!("timeout inválido: {timeout}"));
            };
            let l = Lanzamiento {
                exe,
                args,
                destino,
                duracion,
                timeout,
                env: Default::default(),
            };
            match launcher::correr(hop, &l) {
                Ok(r) => Salida::con(launcher::codigo(&r), &r),
                Err(e) => error_run(&e),
            }
        }
        Some(Comando::Scan { exe }) => match hop_core::scan::escanear(&exe) {
            Ok(s) => Salida::ok(&s),
            Err(e @ hop_core::scan::ErrorScan::NoExiste(_)) => {
                Salida::error(Codigo::Uso, "exe_no_existe", e.to_string())
            }
            Err(e @ hop_core::scan::ErrorScan::Exe(_)) => {
                Salida::error(Codigo::Uso, "no_es_pe", e.to_string())
            }
            Err(e) => Salida::error(Codigo::Runtime, "scan", e.to_string()),
        },
        Some(Comando::Coverage { stack, dir }) => {
            match hop_core::coverage::cobertura(hop, stack.as_deref(), dir.as_deref()) {
                Ok(c) => Salida::ok(&c),
                Err(e) => Salida::error(Codigo::Runtime, "coverage", e.to_string()),
            }
        }
        Some(Comando::Conformance {
            stack,
            suite,
            linea_base,
        }) => {
            let Some(stack) = stack.or_else(stacks::por_defecto) else {
                return Salida::error(Codigo::Uso, "stack", "el catálogo no tiene stacks");
            };
            let mut aviso = |r: &hop_model::prueba::ResultadoPrueba| {
                if verbose {
                    eprintln!("{}@{}: {:?} · {}", r.id, r.arch, r.estado, r.detalle);
                }
            };
            match hop_core::conformance::correr(hop, &stack, suite.as_deref(), &mut aviso) {
                Ok(resultados) => {
                    if let Some(a) = linea_base
                        && let Err(e) =
                            hop_core::conformance::escribir_linea_base(&a, &stack, &resultados)
                    {
                        return Salida::error(Codigo::Runtime, "linea_base", e.to_string());
                    }
                    Salida::ok(&hop_model::prueba::Conformance {
                        stack_id: stack,
                        resultados,
                    })
                }
                Err(e) => error_run(&e),
            }
        }
        Some(Comando::L5 {
            appid,
            script,
            duration,
        }) => {
            let Some(duracion) = launcher::parsear_duracion(&duration) else {
                return Salida::error(Codigo::Uso, "uso", "duration inválida");
            };
            let ruta = script.unwrap_or_else(|| format!("scripts/{appid}.toml").into());
            let script = match std::fs::read_to_string(&ruta) {
                Ok(t) => match hop_core::l5::leer_script(&t) {
                    Ok(s) => Some(s),
                    Err(e) => return Salida::error(Codigo::Uso, "script", e),
                },
                Err(_) => None,
            };
            match hop_core::l5::correr(hop, appid, script, duracion) {
                Ok(r) => Salida::ok(&r),
                Err(e) => error_juego(&e),
            }
        }
        Some(Comando::Report { run_id, send }) => {
            use hop_core::telemetria::{self, ErrorTelemetria};
            let error = |e: ErrorTelemetria| match e {
                ErrorTelemetria::Run(e) => error_run(&e),
                e @ (ErrorTelemetria::NoAceptada
                | ErrorTelemetria::SinServidor
                | ErrorTelemetria::NoEsPartida(_)) => {
                    Salida::error(Codigo::Uso, "telemetria", e.to_string())
                }
                e => Salida::error(Codigo::Runtime, "telemetria", e.to_string()),
            };
            match telemetria::armar(hop, &run_id) {
                Ok(reporte) => {
                    if send && let Err(e) = telemetria::enviar(hop, &reporte) {
                        return error(e);
                    }
                    Salida::ok(&hop_model::telemetria::ReporteOut {
                        reporte,
                        enviado: send,
                    })
                }
                Err(e) => error(e),
            }
        }
        Some(Comando::Telemetry(ComandoTelemetria::Pull)) => {
            match hop_core::telemetria::traer(hop) {
                Ok(m) => Salida::ok(&m),
                Err(e @ hop_core::telemetria::ErrorTelemetria::SinServidor) => {
                    Salida::error(Codigo::Uso, "telemetria", e.to_string())
                }
                Err(e) => Salida::error(Codigo::Runtime, "telemetria", e.to_string()),
            }
        }
        Some(Comando::Trace(ComandoTraza::List)) => Salida::ok(&serde_json::json!({
            "trazas": hop_core::trazas::catalogo().iter().map(|t| serde_json::json!({
                "nombre": t.nombre, "juego": t.juego, "motor": t.motor, "api": t.api,
                "arch": t.arch, "archivo": t.archivo, "covers": t.covers,
            })).collect::<Vec<_>>()
        })),
        Some(Comando::Trace(ComandoTraza::Setup)) => {
            let mut rutas = Vec::new();
            for arch in ["x86_64", "i386"] {
                match hop_core::trazas::apitrace(hop, arch, &mut |_, _, _| {}) {
                    Ok(p) => rutas.push(p.display().to_string()),
                    Err(e) => return Salida::error(Codigo::Runtime, "apitrace", e.to_string()),
                }
            }
            Salida::ok(&serde_json::json!({ "apitrace": rutas }))
        }
        Some(Comando::Trace(ComandoTraza::Run {
            nombre,
            stack,
            referencia,
        })) => {
            let Some(stack) = stack.or_else(stacks::por_defecto) else {
                return Salida::error(Codigo::Uso, "stack", "el catálogo no tiene stacks");
            };
            match hop_core::trazas::correr(hop, &nombre, &stack, referencia) {
                Ok(r) => Salida::ok(&r),
                Err(e @ hop_core::trazas::ErrorTraza::Desconocida(_)) => {
                    Salida::error(Codigo::Uso, "traza", e.to_string())
                }
                Err(e) => Salida::error(Codigo::Runtime, "traza", e.to_string()),
            }
        }
        Some(Comando::Results { stack, limite }) => {
            match hop_core::resultados::listar(hop, stack.as_deref(), limite) {
                Ok(filas) => Salida::ok(&hop_model::prueba::Historial { filas }),
                Err(e) => Salida::error(Codigo::Runtime, "results", e.to_string()),
            }
        }
        Some(Comando::Capture { run_id }) => match capture::capturar(hop, &run_id) {
            Ok(c) => Salida::ok(&c),
            Err(ErrorCaptura::Run(e)) => error_run(&e),
            Err(e @ ErrorCaptura::SinVentana(_)) => {
                Salida::error(Codigo::Runtime, "sin_ventana", e.to_string())
            }
            Err(ErrorCaptura::Io(e)) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                Salida::error(Codigo::Runtime, "sin_permiso_captura", e.to_string())
            }
            Err(e) => Salida::error(Codigo::Runtime, "captura", e.to_string()),
        },
        Some(Comando::Session(ComandoSession::Status { run_id })) => {
            match launcher::leer(hop, &run_id) {
                Ok(r) => Salida::ok(&r),
                Err(e) => error_run(&e),
            }
        }
        Some(Comando::Session(ComandoSession::Focus { run_id })) => {
            match launcher::al_frente(hop, &run_id) {
                Ok(r) => Salida::ok(&r),
                Err(e) => error_run(&e),
            }
        }
        Some(Comando::Session(ComandoSession::Log { run_id })) => {
            let Some(run_id) = run_id.or_else(|| hop_core::juegos::ultima_partida(hop)) else {
                return Salida::error(Codigo::Uso, "run", "todavía no hay partidas");
            };
            match launcher::leer(hop, &run_id) {
                Ok(r) => Salida::ok(
                    &serde_json::json!({ "run_id": run_id, "registro": hop_core::juegos::registro(hop, &r) }),
                ),
                Err(e) => error_run(&e),
            }
        }
        Some(Comando::Settings(c)) => {
            use hop_core::ajustes::{self, ErrorAjuste};
            let r = match c {
                ComandoAjustes::Get => ajustes::leer(hop).map(|a| Salida::ok(&a)),
                ComandoAjustes::Set { clave, valor } => {
                    ajustes::fijar(hop, &clave, &valor).map(|a| Salida::ok(&a))
                }
                ComandoAjustes::Storage => ajustes::almacenamiento(hop).map(|a| Salida::ok(&a)),
            };
            r.unwrap_or_else(|e| match e {
                ErrorAjuste::Clave(_) | ErrorAjuste::Valor(..) => {
                    Salida::error(Codigo::Uso, "ajuste", e.to_string())
                }
                _ => Salida::error(Codigo::Runtime, "ajuste", e.to_string()),
            })
        }
        Some(Comando::Session(ComandoSession::Kill { run_id })) => {
            match launcher::forzar_cierre(hop, &run_id) {
                Ok(r) => Salida::ok(&r),
                Err(e) => error_run(&e),
            }
        }
        Some(Comando::Session(ComandoSession::Input { run_id, tecla })) => {
            match hop_core::l5::tecla(hop, &run_id, &tecla) {
                Ok(r) => Salida::ok(&r),
                Err(hop_core::l5::ErrorEntrada::Run(e)) => error_run(&e),
                Err(e @ hop_core::l5::ErrorEntrada::Tecla(_)) => {
                    Salida::error(Codigo::Uso, "tecla", e.to_string())
                }
                Err(e) => Salida::error(Codigo::Runtime, "tecla", e.to_string()),
            }
        }
        Some(Comando::Steam(c)) => comando_steam(hop, c, verbose),
        Some(Comando::Library(c)) => biblioteca(hop, c),
        Some(Comando::Profile(c)) => perfil(hop, c),
        Some(Comando::Profiles(ComandoPerfiles::Update)) => {
            match profiles::actualizar(hop, profiles::URL_PERFILES, profiles::CLAVE_PUBLICA) {
                Ok((p, descargado)) => Salida::ok(&PerfilesActualizados {
                    juegos: p.juegos.len() as u32,
                    descargado,
                }),
                Err(e) => error_perfil(&e),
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

fn comando_steam(hop: &Hop, c: ComandoSteam, verbose: bool) -> Salida {
    use hop_core::steam;
    let r = match c {
        ComandoSteam::Install { stack } => {
            let stack = stack
                .or_else(|| {
                    stacks::catalogo()
                        .ok()
                        .and_then(|c| c.first().map(|s| s.id.clone()))
                })
                .unwrap_or_default();
            steam::instalar(hop, &stack, &mut |b, t| {
                if verbose {
                    eprintln!(
                        "SteamSetup.exe: {b} de {}",
                        t.map_or("?".into(), |t| t.to_string())
                    );
                }
            })
        }
        ComandoSteam::Status => {
            return steam::estado(hop).map_or_else(|e| error_steam(&e), |s| Salida::ok(&s));
        }
        ComandoSteam::Login => steam::login(hop),
        ComandoSteam::Logout => steam::logout(hop),
    };
    r.map_or_else(|e| error_steam(&e), |a| Salida::ok(&a))
}

fn error_steam(e: &hop_core::steam::ErrorSteam) -> Salida {
    use hop_core::steam::ErrorSteam;
    match e {
        ErrorSteam::NoInstalado => Salida::error(Codigo::Uso, "steam_no_instalado", e.to_string()),
        ErrorSteam::Bottle(b) => error_bottle(b),
        _ => Salida::error(Codigo::Runtime, "steam", e.to_string()),
    }
}

fn biblioteca(hop: &Hop, c: ComandoBiblioteca) -> Salida {
    use hop_core::library::{self, ErrorBiblioteca};
    use hop_core::{state, steam};
    let error = |e: ErrorBiblioteca| match e {
        ErrorBiblioteca::SinSteam => {
            Salida::error(Codigo::Uso, "steam_no_instalado", e.to_string())
        }
        _ => Salida::error(Codigo::Runtime, "library", e.to_string()),
    };
    match c {
        ComandoBiblioteca::List {
            installed,
            not_installed,
        } => match library::listar(hop) {
            Ok(mut b) => {
                b.juegos
                    .retain(|j| (!installed || j.instalado) && (!not_installed || !j.instalado));
                Salida::ok(&b)
            }
            Err(e) => error(e),
        },
        ComandoBiblioteca::Install { appid } => {
            steam::uri(hop, &format!("steam://install/{appid}"))
                .map_or_else(|e| error_steam(&e), |a| Salida::ok(&a))
        }
        ComandoBiblioteca::Open { appid } => match library::abrir(hop, appid) {
            Ok(d) => Salida::ok(&hop_model::steam::AccionSteam {
                accion: "open".into(),
                detalle: d.display().to_string(),
            }),
            Err(e) => error(e),
        },
        ComandoBiblioteca::Reset { appid } => {
            match hop_core::juegos::restablecer_entorno(hop, appid) {
                Ok(b) => Salida::ok(&serde_json::json!({ "appid": appid, "borrados": b })),
                Err(e) => error_juego(&e),
            }
        }
        ComandoBiblioteca::Downloads => steam::uri(hop, steam::URI_DESCARGAS)
            .map_or_else(|e| error_steam(&e), |a| Salida::ok(&a)),
        ComandoBiblioteca::Verify { appid } => {
            steam::uri(hop, &format!("steam://validate/{appid}"))
                .map_or_else(|e| error_steam(&e), |a| Salida::ok(&a))
        }
        ComandoBiblioteca::Set {
            appid,
            favorite,
            hidden,
            notify,
        } => {
            let r = state::abrir(hop).and_then(|c| {
                for (m, v) in [
                    ("favorite", favorite),
                    ("hidden", hidden),
                    ("notify", notify),
                ] {
                    if let Some(v) = v {
                        state::marcar(&c, appid, m, v)?;
                    }
                }
                state::marcas(&c, appid)
            });
            match r {
                Ok(m) => Salida::ok(
                    &serde_json::json!({ "appid": appid, "favorito": m.favorito, "oculto": m.oculto, "avisar": m.avisar }),
                ),
                Err(e) => Salida::error(Codigo::Runtime, "estado", e.to_string()),
            }
        }
    }
}

fn perfil(hop: &Hop, c: ComandoPerfil) -> Salida {
    let resolver = |appid| {
        let p = profiles::cargar(hop, profiles::CLAVE_PUBLICA)?;
        profiles::resolver(hop, &p, appid)
    };
    let r = match c {
        ComandoPerfil::Resolve { appid } => resolver(appid),
        ComandoPerfil::Set { appid, asignacion } => {
            let Some((k, v)) = asignacion.split_once('=') else {
                return Salida::error(Codigo::Uso, "uso", "se espera <clave>=<valor>");
            };
            profiles::fijar(hop, appid, k.trim(), v.trim()).and_then(|()| resolver(appid))
        }
        ComandoPerfil::Reset { appid } => {
            profiles::restablecer(hop, appid).and_then(|()| resolver(appid))
        }
    };
    match r {
        Ok(p) => Salida::ok(&p),
        Err(e) => error_perfil(&e),
    }
}

fn error_perfil(e: &ErrorPerfil) -> Salida {
    match e {
        ErrorPerfil::Clave(_) | ErrorPerfil::Valor(..) => {
            Salida::error(Codigo::Uso, "perfil_clave", e.to_string())
        }
        ErrorPerfil::Firma => Salida::error(Codigo::Runtime, "firma", e.to_string()),
        ErrorPerfil::SinClave => Salida::error(Codigo::Runtime, "sin_clave", e.to_string()),
        _ => Salida::error(Codigo::Runtime, "perfil", e.to_string()),
    }
}

fn error_juego(e: &hop_core::juegos::ErrorJuego) -> Salida {
    use hop_core::juegos::ErrorJuego;
    match e {
        ErrorJuego::NoInstalado(_) => Salida::error(Codigo::Uso, "no_instalado", e.to_string()),
        ErrorJuego::NoCompatible(_) => Salida::error(Codigo::Uso, "no_compatible", e.to_string()),
        ErrorJuego::Run(r) => error_run(r),
        _ => Salida::error(Codigo::Runtime, "juego", e.to_string()),
    }
}

fn error_run(e: &ErrorRun) -> Salida {
    match e {
        ErrorRun::NoExiste(_) => Salida::error(Codigo::Uso, "exe_no_existe", e.to_string()),
        ErrorRun::RunNoExiste(_) => Salida::error(Codigo::Uso, "run_no_existe", e.to_string()),
        ErrorRun::Bottle(b) => error_bottle(b),
        _ => Salida::error(Codigo::Runtime, "run", e.to_string()),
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
