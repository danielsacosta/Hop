//! Núcleo de Hop (spec 6.1, 12.4). Es la única pieza que lanza procesos, abre sockets o escribe en
//! `HOP_HOME` (12.3). El CLI `hop` y la app Tauri son adaptadores finos sobre este crate.

pub mod ajustes;
pub mod appinfo;
pub mod bottles;
pub mod capture;
pub mod conformance;
pub mod coverage;
pub mod juegos;
pub mod l5;
pub mod launcher;
pub mod library;
pub mod ports;
pub mod profiles;
pub mod resultados;
pub mod scan;
pub mod sondas;
pub mod stacks;
pub mod state;
pub mod steam;
pub mod telemetria;
pub mod trazas;
pub mod vdf;
pub mod veredictos;
pub mod wine;

use std::sync::Arc;

use ports::{Capture, Clock, Home, Http, Proc};

/// Todo lo que hop-core necesita del mundo. El CLI y la app arman uno real; las pruebas, uno con
/// los fakes de `hop-testing`.
#[derive(Clone)]
pub struct Hop {
    pub home: Home,
    pub clock: Arc<dyn Clock>,
    pub proc: Arc<dyn Proc>,
    pub http: Arc<dyn Http>,
    pub capture: Arc<dyn Capture>,
}
