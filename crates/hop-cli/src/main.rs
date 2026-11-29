//! Binario `hop` (spec 7). Imprime JSON por stdout y sale con los códigos de 7.2.

use std::sync::Arc;

use hop_core::Hop;
use hop_core::ports::{Home, SystemClock, SystemProc};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(ayuda) = hop_cli::es_ayuda(&args) {
        eprint!("{ayuda}");
        return;
    }
    let salida = match armar() {
        Ok(hop) => hop_cli::ejecutar(&args, &hop),
        Err(e) => hop_model::Salida::error(hop_model::Codigo::Runtime, "home", e.to_string()),
    };
    println!("{}", salida.json);
    std::process::exit(salida.codigo.como_i32());
}

fn armar() -> std::io::Result<Hop> {
    Ok(Hop {
        home: Home::from_env()?,
        clock: Arc::new(SystemClock::default()),
        proc: Arc::new(SystemProc),
        http: Arc::new(hop_core::ports::RealHttp),
        capture: Arc::new(hop_core::ports::RealCapture),
    })
}
