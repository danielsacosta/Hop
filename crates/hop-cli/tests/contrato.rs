//! Snapshots del contrato del CLI (13.2): cada salida JSON y su código.

use hop_testing::HopFalso;

fn hop(args: &[&str]) -> (i32, serde_json::Value) {
    let f = HopFalso::new().expect("home temporal");
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let s = hop_cli::ejecutar(&args, &f.hop);
    (s.codigo.como_i32(), s.json)
}

#[test]
fn version_en_json_con_codigo_0() {
    insta::assert_json_snapshot!(hop(&["--version"]));
}

#[test]
fn sin_comando_es_error_de_uso_2() {
    insta::assert_json_snapshot!(hop(&[]));
}

#[test]
fn una_opcion_desconocida_es_error_de_uso_2() {
    insta::assert_json_snapshot!(hop(&["--nada"]));
}

#[test]
fn la_ayuda_no_es_json() {
    assert!(hop_cli::es_ayuda(&["--help".into()]).is_some());
    assert!(hop_cli::es_ayuda(&["--version".into()]).is_none());
}
