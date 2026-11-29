//! Stacks (spec 8.1): Wine + traductor + versiones exactas, inmutables.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Traductor gráfico de un stack (8.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "lowercase")]
pub enum Traductor {
    Dxvk,
    Dxmt,
    D3dmetal,
}

/// Un archivo descargado del stack, con su origen y su sha256 verificado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
pub struct Componente {
    pub nombre: String,
    pub version: String,
    pub url: String,
    pub sha256: String,
    /// Carpeta dentro del stack donde se extrae.
    pub destino: String,
    /// Copias `[origen, destino]` (relativas al stack) que se hacen después de extraer, para que
    /// un traductor reemplace las DLL de Wine dentro del stack.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fusionar: Vec<(String, String)>,
}

/// Manifiesto `stack.toml` de un stack instalado, y la fila de `hop stack list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
pub struct Stack {
    pub id: String,
    pub wine: String,
    pub traductor: Traductor,
    pub version_traductor: String,
    /// Ruta del binario `wine`, relativa a la carpeta del stack.
    pub wine_bin: String,
    pub componentes: Vec<Componente>,
}

/// `hop stack list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
pub struct StackList {
    pub stacks: Vec<Stack>,
}

/// `hop stack install`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
pub struct StackInstall {
    pub stack: Stack,
    /// `true` si ya estaba instalado: un stack nunca se reinstala ni se edita (Regla 4).
    pub ya_estaba: bool,
}
