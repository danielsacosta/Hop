//! Envoltorio de toda salida del CLI y códigos de salida (spec 7.2).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Versión del esquema de toda salida. Un cambio incompatible la sube (7.2).
pub const SCHEMA_VERSION: u32 = 1;

/// Códigos de salida estables (7.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Codigo {
    Ok = 0,
    Uso = 2,
    Runtime = 10,
    Juego = 20,
    Timeout = 30,
}

impl Codigo {
    pub fn como_i32(self) -> i32 {
        self as i32
    }
}

/// Error en stdout: `{"schema_version":1,"error":{"code":"…","message":"…"}}` (7.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
pub struct ErrorSalida {
    pub code: String,
    pub message: String,
}

/// `hop --version`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
pub struct Version {
    pub version: String,
}

/// Lo que imprime una ejecución de `hop`: el JSON de stdout y el código de salida.
#[derive(Debug, Clone, PartialEq)]
pub struct Salida {
    pub codigo: Codigo,
    pub json: serde_json::Value,
}

impl Salida {
    /// Salida correcta: agrega `schema_version` a los campos de `datos`.
    pub fn ok<T: Serialize>(datos: &T) -> Self {
        Self::con(Codigo::Ok, datos)
    }

    /// Salida con un código que no es error de uso ni de runtime (por ejemplo 20 o 30 con datos).
    pub fn con<T: Serialize>(codigo: Codigo, datos: &T) -> Self {
        let mut json = serde_json::to_value(datos).unwrap_or_else(|e| {
            serde_json::json!({ "error": { "code": "serializacion", "message": e.to_string() } })
        });
        if let Some(o) = json.as_object_mut() {
            o.insert("schema_version".into(), SCHEMA_VERSION.into());
        }
        Self { codigo, json }
    }

    pub fn error(codigo: Codigo, code: &str, message: impl Into<String>) -> Self {
        let e = ErrorSalida {
            code: code.into(),
            message: message.into(),
        };
        Self {
            codigo,
            json: serde_json::json!({ "schema_version": SCHEMA_VERSION, "error": e }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_codigos_son_los_de_7_2() {
        let c: Vec<i32> = [
            Codigo::Ok,
            Codigo::Uso,
            Codigo::Runtime,
            Codigo::Juego,
            Codigo::Timeout,
        ]
        .iter()
        .map(|c| c.como_i32())
        .collect();
        assert_eq!(c, vec![0, 2, 10, 20, 30]);
    }

    #[test]
    fn toda_salida_lleva_schema_version() {
        let s = Salida::ok(&Version {
            version: "0.1.0".into(),
        });
        assert_eq!(s.json["schema_version"], 1);
        assert_eq!(s.json["version"], "0.1.0");
        let e = Salida::error(Codigo::Uso, "uso", "falta el comando");
        assert_eq!(
            e.json,
            serde_json::json!({"schema_version":1,"error":{"code":"uso","message":"falta el comando"}})
        );
    }

    #[test]
    fn el_error_va_y_vuelve_por_serde() {
        let e = ErrorSalida {
            code: "x".into(),
            message: "y".into(),
        };
        let v: ErrorSalida = serde_json::from_str(&serde_json::to_string(&e).unwrap()).unwrap();
        assert_eq!(v, e);
    }
}
