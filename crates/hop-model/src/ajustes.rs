//! Ajustes de la app (RF-40 a RF-42) y almacenamiento (RF-41).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// `hop settings get`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
pub struct Ajustes {
    /// «Actualizar automáticamente» (solo cuando no se está jugando).
    pub actualizar_auto: bool,
    /// «Abrir Hop al iniciar la Mac».
    pub abrir_al_iniciar: bool,
    /// `es` o `en` (P6: solo `es` tiene textos).
    pub idioma: String,
    /// Reportes opt-in (RF-53).
    pub telemetria: bool,
}

/// `hop settings storage`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
pub struct Almacenamiento {
    pub juegos_bytes: u64,
    pub componentes_bytes: u64,
    /// Bytes libres en el disco de `HOP_HOME`.
    pub libres_bytes: u64,
    /// Bytes totales del disco de `HOP_HOME`.
    pub total_bytes: u64,
    /// Carpeta de juegos de Steam, como la muestra V7 (`~/Library/Hop/Steam`).
    pub carpeta_juegos: String,
}
