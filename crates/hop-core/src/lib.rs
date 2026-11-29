//! Núcleo de Hop (spec 6.1, 12.4). Es la única pieza que lanza procesos, abre sockets o escribe en
//! `HOP_HOME` (12.3). El CLI `hop` y la app Tauri son adaptadores finos sobre este crate.

pub mod ports;
