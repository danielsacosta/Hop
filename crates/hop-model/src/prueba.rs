//! Resultados de pruebas: veredicto de cada oráculo (10.6), resultado de una sonda (10.3) y
//! cobertura del mapa de features (7.1 `hop coverage`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Lo que dice un oráculo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
pub struct Veredicto {
    pub oraculo: String,
    pub verde: bool,
    pub detalle: String,
}

/// Estado de una prueba o de una feature (7.1).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema, TS,
)]
#[serde(rename_all = "snake_case")]
pub enum EstadoPrueba {
    Verde,
    Inestable,
    PendienteRunner,
    /// La sonda necesita un traductor que el stack no tiene (D3D12 sin D3DMetal).
    SinStack,
    Rojo,
    /// La feature no tiene sonda en una Mac de desarrollo (10.3.4).
    SinPruebaLocal,
    /// La feature no tiene ninguna prueba, o la prueba nunca corrió.
    SinPrueba,
}

/// Resultado de una sonda dentro de una corrida (`run.json` → `sonda`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
pub struct ResultadoSonda {
    pub probe: String,
    pub arch: String,
    pub stack_id: String,
    /// `covers` de la sonda más la feature de su arquitectura (10.3.1).
    pub covers: Vec<String>,
    pub estado: EstadoPrueba,
    pub oraculos: Vec<Veredicto>,
    pub fps_p50: Option<f64>,
    pub fps_p1: Option<f64>,
    pub detalle: String,
}

/// Una feature en `hop coverage`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
pub struct CoberturaFeature {
    pub id: String,
    pub bloqueante: bool,
    /// Pruebas que la cubren, como `sonda@arquitectura`.
    pub pruebas: Vec<String>,
    pub estado: EstadoPrueba,
    /// Juegos de la biblioteca o carpeta que la usan (con `--library` o `--dir`).
    pub juegos: Option<u32>,
}

/// `hop coverage`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
pub struct Cobertura {
    /// Stack evaluado; `None` toma el mejor resultado de cualquier stack.
    pub stack_id: Option<String>,
    pub features: Vec<CoberturaFeature>,
    pub verdes: u32,
    pub total: u32,
    /// Juegos escaneados y cuántos tienen todas sus features en verde (con `--library` o `--dir`).
    pub juegos: Option<u32>,
    pub juegos_en_verde: Option<u32>,
}
