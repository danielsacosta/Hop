//! Salida de `hop scan` (spec 9.1).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
pub struct Scan {
    pub exe: String,
    /// `i386` o `x86_64`.
    pub arquitectura: String,
    /// Feature `engine.*` detectada, si hay.
    pub motor: Option<String>,
    /// Ids de 9.2, ordenados.
    pub features: Vec<String>,
    /// Las de `features` que son bloqueantes.
    pub bloqueantes: Vec<String>,
}
