//! Corridas de `hop run` (spec 8.6) y capturas (`hop capture`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Cómo terminó una corrida.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "snake_case")]
pub enum FinRun {
    /// Sigue corriendo (solo mientras dura la corrida).
    Corriendo,
    /// El proceso terminó solo; `exit_code` dice con qué.
    Salio,
    /// Seguía vivo al cumplirse `--duration` y se cerró: es lo esperado en un juego.
    VivoAlFinal,
    /// No terminó antes de `--timeout` y se mató (código 30).
    Timeout,
    /// Se cerró a pedido (`hop session kill`).
    Forzado,
}

/// Una muestra de uso del proceso, una por segundo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
pub struct Muestra {
    pub t_s: f64,
    pub rss_kb: u64,
    pub cpu: f32,
    /// FPS del último reporte de MoltenVK (P4, solo con DXVK); las corridas viejas no lo traen.
    #[serde(default)]
    pub fps: Option<f32>,
}

/// `run.json` (8.6) y salida de `hop run`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
pub struct Run {
    pub run_id: String,
    /// Ruta del ejecutable de Windows.
    pub exe: String,
    pub args: Vec<String>,
    pub stack_id: String,
    pub bottle_id: String,
    /// Segundos Unix.
    pub inicio: u64,
    pub fin: Option<u64>,
    pub estado: FinRun,
    pub pid: Option<u32>,
    pub exit_code: Option<i32>,
    /// Salida estándar del proceso.
    pub log: String,
    /// Salida de error de Wine (canal `err:`).
    pub wine_log: String,
    pub muestras: Vec<Muestra>,
    /// Líneas `err:` de Wine (las primeras 50).
    pub errores: Vec<String>,
    /// PNG de cada `hop capture`.
    pub capturas: Vec<String>,
    /// Si el exe es una sonda (`hop-probe-*`), su resultado con los oráculos aplicados (10.3).
    #[serde(default)]
    pub sonda: Option<crate::prueba::ResultadoSonda>,
}

/// Una ventana del proceso.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
pub struct Ventana {
    pub id: u32,
    pub titulo: String,
}

/// `hop capture`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
pub struct CaptureOut {
    pub run_id: String,
    pub png: String,
    /// Bits de entropía de la luminancia de la captura (oráculo «Pantalla válida», 10.6).
    pub entropia: f64,
    pub ventanas: Vec<Ventana>,
    pub vivo: bool,
}
