//! Lector de VDF con archivos de ejemplo de Steam (13.2) y casos generados (proptest).
#![allow(clippy::unwrap_used, clippy::expect_used)] // pruebas: un fallo es un pánico con mensaje

use hop_core::vdf::{self, Valor};
use proptest::prelude::*;

#[test]
fn lee_un_appmanifest() {
    let s = std::fs::read_to_string(
        hop_testing::fixtures().join("steam/steamapps/appmanifest_1145360.acf"),
    )
    .unwrap();
    let v = vdf::parsear(&s).unwrap();
    let a = v.get("AppState").unwrap();
    assert_eq!(a.texto("name"), Some("Hades"));
    assert_eq!(a.numero("appid"), Some(1145360));
    assert_eq!(a.numero("StateFlags"), Some(4));
    assert_eq!(
        a.ruta(&["InstalledDepots", "1145361"])
            .and_then(|d| d.texto("manifest")),
        Some("123")
    );
}

#[test]
fn las_claves_no_distinguen_mayusculas_y_hay_comentarios() {
    let v = vdf::parsear("// comentario\n\"A\" { \"b\" \"1\" // otro\n }").unwrap();
    assert_eq!(v.ruta(&["a"]).and_then(|a| a.texto("B")), Some("1"));
}

#[test]
fn escapes_y_errores() {
    let v = vdf::parsear(r#""path" "C:\\Program Files (x86)\\Steam""#).unwrap();
    assert_eq!(v.texto("path"), Some(r"C:\Program Files (x86)\Steam"));
    assert!(vdf::parsear("\"a\" {").is_err());
    assert!(vdf::parsear("\"a\"").is_err());
    assert!(vdf::parsear("}").is_err());
}

fn escribir(v: &Valor, out: &mut String) {
    for (k, x) in v.hijos() {
        out.push_str(&format!(
            "\"{}\"",
            k.replace('\\', "\\\\").replace('"', "\\\"")
        ));
        match x {
            Valor::Texto(t) => out.push_str(&format!(
                " \"{}\"\n",
                t.replace('\\', "\\\\").replace('"', "\\\"")
            )),
            Valor::Mapa(_) => {
                out.push_str("\n{\n");
                escribir(x, out);
                out.push_str("}\n");
            }
        }
    }
}

fn valor() -> impl Strategy<Value = Valor> {
    let hoja = "[a-zA-Z0-9 _:\\\\\"./()-]{0,12}".prop_map(Valor::Texto);
    hoja.prop_recursive(3, 24, 4, |dentro| {
        prop::collection::vec(("[a-zA-Z0-9_]{1,8}", dentro), 0..4).prop_map(Valor::Mapa)
    })
}

proptest! {
    #[test]
    fn escribir_y_leer_da_lo_mismo(raiz in prop::collection::vec(("[a-zA-Z0-9_]{1,8}", valor()), 0..4)) {
        let v = Valor::Mapa(raiz);
        let mut s = String::new();
        escribir(&v, &mut s);
        prop_assert_eq!(vdf::parsear(&s).unwrap(), v);
    }
}
