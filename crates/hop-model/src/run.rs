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
    /// Commit de Hop que hizo la corrida (F16: historial por commit); las viejas no lo traen.
    #[serde(default)]
    pub hop_commit: Option<String>,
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
    /// Hash perceptual de la captura en hexadecimal (`phash:<hex>` en un script de L5, 11.6).
    pub phash: String,
    pub ventanas: Vec<Ventana>,
    pub vivo: bool,
}

/// `runs/<run_id>/diagnostico.json`: todo lo que hace falta para entender una partida que falla
/// (pedido del usuario: cada intento de jugar deja su registro para ir corrigiendo).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
pub struct Diagnostico {
    pub run_id: String,
    pub appid: u32,
    pub hop_version: String,
    /// Commit con el que se compiló Hop, si se conoce.
    pub hop_commit: Option<String>,
    /// Versión de macOS (`SystemVersion.plist`).
    pub macos: Option<String>,
    pub stack_id: String,
    pub perfil: crate::perfil::PerfilResuelto,
    /// Variables de entorno que Hop agregó al lanzar (perfil, opciones de V4, P4).
    pub entorno: std::collections::BTreeMap<String, String>,
    pub exe: String,
    pub scan: Option<crate::scan::Scan>,
    /// Si el cliente de Steam ya corría al pulsar «Jugar».
    pub steam_corriendo: bool,
    /// Pedido del usuario: el juego se abre por Steam (`steam://rungameid`), que instala lo que
    /// falte y abre su launcher (EA app, Ubisoft Connect, Rockstar…). Falso en diagnósticos viejos.
    #[serde(default)]
    pub por_steam: bool,
    /// Logs para leer: el de Wine de esta corrida y los del cliente de Steam.
    pub logs: Vec<String>,
    /// Lo que pasó al terminar (vacío mientras corre).
    pub fin: Option<FinDiagnostico>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
pub struct FinDiagnostico {
    pub estado: FinRun,
    pub exit_code: Option<i32>,
    pub duracion_s: u64,
    /// V6 «El juego se cerró al iniciar».
    pub cerro_al_iniciar: bool,
    pub fps_ultimo: Option<f32>,
    /// Líneas `err:` de Wine (las primeras 50).
    pub errores: Vec<String>,
    /// DLL que Wine no encontró (`err:module:import_dll` y parecidos), la causa más común.
    pub dll_faltantes: Vec<String>,
    /// Reportes de fallo de macOS de Wine creados durante la corrida.
    pub reportes_de_fallo: Vec<String>,
    /// Launchers de terceros que corrieron durante la partida (`EADesktop.exe`, `upc.exe`…).
    #[serde(default)]
    pub launchers: Vec<String>,
    /// Por qué no arrancó, si el juego nunca apareció.
    #[serde(default)]
    pub motivo: Option<String>,
}
