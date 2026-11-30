//! Telemetría opt-in (RF-53, RNF-05, F21): el reporte anónimo de una sesión y el mapa agregado que
//! publica `hop-telemetry`. Nunca lleva el usuario de Steam ni rutas.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::prueba::EstadoPrueba;
use crate::stack::Traductor;

/// `hop report <run_id>`: lo único que sale de la Mac si el usuario lo acepta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(deny_unknown_fields)]
pub struct Reporte {
    pub appid: u32,
    pub stack_id: String,
    pub traductor: Option<Traductor>,
    /// Si el usuario cambió algo del perfil recomendado.
    pub perfil_personalizado: bool,
    pub hop_version: String,
    /// Veredicto del oráculo genérico de la sesión (10.6).
    pub veredicto: EstadoPrueba,
    pub fps_p50: Option<f64>,
    pub duracion_s: u64,
}

/// Salida de `hop report`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
pub struct ReporteOut {
    pub reporte: Reporte,
    pub enviado: bool,
}

/// Una fila del mapa de `hop-telemetry`: lo que reportaron los usuarios de un juego en un stack.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
pub struct FilaMapa {
    pub appid: u32,
    pub stack_id: String,
    pub reportes: u32,
    pub verdes: u32,
    pub rojos: u32,
    pub fps_p50: Option<f64>,
}

/// `GET /mapa` de `hop-telemetry` y salida de `hop telemetry pull`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
pub struct MapaTelemetria {
    pub filas: Vec<FilaMapa>,
}
