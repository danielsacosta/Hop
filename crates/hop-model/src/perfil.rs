//! Perfiles (spec 8.3): TOML en tres capas, base (por traductor) → juego → usuario.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::stack::Traductor;

/// Opciones de V4 (RF-31).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(deny_unknown_fields)]
pub struct Opciones {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_fps: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub performance_mode: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vsync: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(deny_unknown_fields)]
pub struct Partidas {
    #[serde(default)]
    pub paths: Vec<String>,
}

/// Canal de Wine de V4: «Automática», «Estable», «Experimental».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "lowercase")]
pub enum CanalWine {
    Automatica,
    Estable,
    Experimental,
}

/// Una capa de perfil. Todo es opcional: la capa siguiente pisa solo lo que trae (8.3).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(deny_unknown_fields)]
pub struct Perfil {
    #[serde(default = "uno")]
    pub schema_version: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub appid: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stack: Option<String>,
    /// Motor gráfico elegido por el usuario en V4; gana sobre el traductor del `stack`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub translator: Option<Traductor>,
    /// El que ofrece V6 paso 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub translator_fallback: Option<Traductor>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wine_canal: Option<CanalWine>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub directx: Option<u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub env: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub dll_overrides: BTreeMap<String, String>,
    #[serde(default)]
    pub options: Opciones,
    #[serde(default)]
    pub saves: Partidas,
}

fn uno() -> u32 {
    1
}

/// `profiles.json` que publica `hop-profiles` (8.3): todas las capas base y de juego.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
pub struct Perfiles {
    pub schema_version: u32,
    /// Capa base por traductor.
    pub base: BTreeMap<String, Perfil>,
    /// Capa de juego por appid.
    pub juegos: BTreeMap<String, Perfil>,
}

/// De qué capa salió una clave.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "lowercase")]
pub enum Capa {
    Defecto,
    Base,
    Juego,
    Usuario,
}

/// `hop profile resolve`: el perfil final y el origen de cada clave.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
pub struct PerfilResuelto {
    pub appid: u32,
    pub stack: String,
    pub translator: Traductor,
    /// El traductor sin la capa de usuario: el que V4 marca «(recomendado)» (P11).
    pub translator_recomendado: Traductor,
    pub translator_fallback: Option<Traductor>,
    pub wine_canal: CanalWine,
    pub directx: Option<u32>,
    pub env: BTreeMap<String, String>,
    pub dll_overrides: BTreeMap<String, String>,
    pub show_fps: bool,
    pub performance_mode: bool,
    pub vsync: bool,
    pub saves: Vec<String>,
    /// `true` si hay capa de usuario: V3 «Personalizada» (P12), V4 sin «perfil recomendado».
    pub personalizado: bool,
    pub origen: BTreeMap<String, Capa>,
}

/// `hop profiles update`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
pub struct PerfilesActualizados {
    pub juegos: u32,
    /// `false` si no hubo red y se usa la caché (RNF-06).
    pub descargado: bool,
}
