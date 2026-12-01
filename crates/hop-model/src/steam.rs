//! Steam y biblioteca (RF-01 a RF-06, RF-10 a RF-16).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Cuenta con sesión iniciada (de `loginusers.vdf`; Hop nunca ve la contraseña, RF-02).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
pub struct Cuenta {
    pub usuario: String,
    pub nombre_visible: String,
}

/// Una descarga en curso (RF-05).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
pub struct Descarga {
    pub appid: u32,
    pub nombre: String,
    pub bytes: u64,
    pub total: u64,
    /// 0 a 100.
    pub porcentaje: u32,
}

/// `hop steam status`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
pub struct SteamStatus {
    pub instalado: bool,
    pub sesion: Option<Cuenta>,
    pub corriendo: bool,
    pub descargas: Vec<Descarga>,
}

/// Veredicto que ve el usuario (9.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "snake_case")]
pub enum VeredictoJuego {
    FuncionaPerfecto,
    Jugable,
    DeberiaFuncionar,
    NoCompatible,
}

/// Un juego de la biblioteca (`hop library list`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
pub struct Juego {
    pub appid: u32,
    pub nombre: String,
    pub desarrollador: Option<String>,
    pub genero: Option<String>,
    pub instalado: bool,
    pub tamano_bytes: u64,
    pub minutos_jugados: u64,
    /// Segundos Unix; `None` si nunca se jugó.
    pub ultima_vez: Option<u64>,
    pub favorito: bool,
    pub oculto: bool,
    pub avisar: bool,
    /// `None` mientras no hay datos para decidir (P5).
    pub veredicto: Option<VeredictoJuego>,
    /// `true` si el «No compatible» es por un anticheat (5.6: «Anti-cheat: no compatible»).
    pub por_anticheat: bool,
    pub descarga: Option<Descarga>,
    /// Carpeta del juego, si está instalado.
    pub carpeta: Option<String>,
    /// URL de su portada, de `appinfo.vdf` de Steam (pedido del usuario: la imagen precisa; en
    /// los juegos recientes la ruta lleva un hash). `None` si Steam no la conoce.
    pub portada: Option<String>,
}

/// `hop library list`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
pub struct Biblioteca {
    pub juegos: Vec<Juego>,
}

/// Respuesta de las acciones sobre Steam (`steam install|login|logout`, `library install|verify`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
pub struct AccionSteam {
    pub accion: String,
    pub detalle: String,
}
