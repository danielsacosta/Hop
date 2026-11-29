//! Bottles (spec 8.2): prefijos de Wine creados con un stack fijo.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "lowercase")]
pub enum TipoBottle {
    /// Cliente de Steam y biblioteca.
    Steam,
    /// Un juego.
    Game,
    /// Sondas y pruebas, efímero.
    Probe,
}

/// Manifiesto `bottle.toml` y salida de `hop bottle create|clone|reset`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
pub struct Bottle {
    pub bottle_id: String,
    pub stack_id: String,
    /// Sube al restablecer o cambiar de stack (8.2).
    pub version: u32,
    pub kind: TipoBottle,
    /// Ruta absoluta del prefijo (`WINEPREFIX`).
    pub prefijo: String,
    /// Ruta absoluta de `drive_c`.
    pub drive_c: String,
    /// Partidas guardadas conocidas además de las carpetas estándar, en rutas de Windows (8.3 `[saves]`).
    pub partidas: Vec<String>,
}

/// `hop bottle delete`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
pub struct BottleBorrado {
    pub bottle_id: String,
}
