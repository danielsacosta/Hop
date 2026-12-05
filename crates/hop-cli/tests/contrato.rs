//! Snapshots del contrato del CLI (13.2): cada salida JSON y su código.
#![allow(clippy::unwrap_used, clippy::expect_used)] // pruebas: un fallo es un pánico con mensaje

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

#[test]
fn stack_list_vacio() {
    insta::assert_json_snapshot!(hop(&["stack", "list"]));
}

#[test]
fn stack_install_de_un_id_fuera_del_catalogo_es_error_de_uso() {
    insta::assert_json_snapshot!(hop(&["stack", "install", "wine-0+nada-0"]));
}

#[test]
fn stack_install_sin_red_es_error_de_runtime() {
    let (codigo, json) = hop(&["stack", "install", "wine-11.21-hop2+dxmt-0.80"]);
    assert_eq!(codigo, 10);
    assert_eq!(json["error"]["code"], "stack");
}

#[test]
fn bottle_create_sin_stack_instalado_es_error_de_uso() {
    insta::assert_json_snapshot!(hop(&["bottle", "create", "--stack", "wine-1.0+dxvk-2.0"]));
}

#[test]
fn bottle_create_devuelve_el_bottle() {
    let f = HopFalso::new().unwrap();
    hop_testing::stack_falso(&f.hop.home, "wine-1.0+dxvk-2.0").unwrap();
    let args: Vec<String> = [
        "bottle",
        "create",
        "--stack",
        "wine-1.0+dxvk-2.0",
        "--kind",
        "game",
    ]
    .map(String::from)
    .to_vec();
    let s = hop_cli::ejecutar(&args, &f.hop);
    let raiz = f.hop.home.root().display().to_string();
    let json = serde_json::to_string(&s.json)
        .unwrap()
        .replace(&raiz, "<HOP_HOME>");
    insta::assert_snapshot!(format!("{} {json}", s.codigo.como_i32()));
}

#[test]
fn bottle_reset_de_uno_que_no_existe() {
    insta::assert_json_snapshot!(hop(&["bottle", "reset", "nada"]));
}

#[test]
fn run_sin_destino_es_error_de_uso() {
    insta::assert_json_snapshot!(hop(&["run", "/no/existe.exe"]));
}

#[test]
fn run_de_un_exe_que_no_existe() {
    insta::assert_json_snapshot!(hop(&["run", "/no/existe.exe", "--stack", "x"]));
}

#[test]
fn capture_de_una_corrida_que_no_existe() {
    insta::assert_json_snapshot!(hop(&["capture", "run-0-1"]));
}

#[test]
fn scan_de_un_juego_del_corpus() {
    let exe = hop_testing::fixtures().join("exe/corpus/ue4-d3d11/juego.exe");
    insta::assert_json_snapshot!(hop(&["scan", &exe.display().to_string()]));
}

#[test]
fn scan_de_algo_que_no_es_un_exe() {
    let p = hop_testing::fixtures().join("exe/corpus/juegos.txt");
    let (codigo, json) = hop(&["scan", &p.display().to_string()]);
    assert_eq!(
        (codigo, json["error"]["code"].as_str()),
        (2, Some("no_es_pe"))
    );
}

#[test]
fn profile_resolve_sin_perfiles_usa_el_defecto() {
    insta::assert_json_snapshot!(hop(&["profile", "resolve", "1145360"]));
}

#[test]
fn profile_set_de_una_clave_desconocida() {
    insta::assert_json_snapshot!(hop(&["profile", "set", "1", "nada=1"]));
}

#[test]
fn profiles_update_sin_clave_de_firma() {
    insta::assert_json_snapshot!(hop(&["profiles", "update"]));
}

#[test]
fn coverage_sin_corridas() {
    let (codigo, json) = hop(&["coverage"]);
    assert_eq!(
        (codigo, json["total"].as_u64(), json["verdes"].as_u64()),
        (0, Some(45), Some(0))
    );
}

#[test]
fn steam_status_sin_steam() {
    insta::assert_json_snapshot!(hop(&["steam", "status"]));
}

#[test]
fn library_list_sin_steam_es_error_de_uso() {
    insta::assert_json_snapshot!(hop(&["library", "list"]));
}

#[test]
fn library_downloads_sin_steam_no_esta_instalado() {
    insta::assert_json_snapshot!(hop(&["library", "downloads"]));
}

#[test]
fn conformance_sin_las_suites_compiladas_lo_dice_por_prueba() {
    insta::assert_json_snapshot!(hop(&[
        "conformance",
        "--stack",
        "wine-11.21-hop2+dxvk-1.10.3",
        "--suite",
        "dxgi"
    ]));
}

#[test]
fn library_set_marca_un_favorito() {
    insta::assert_json_snapshot!(hop(&["library", "set", "620", "--favorite", "true"]));
}

#[test]
fn settings_get_trae_los_valores_por_defecto_del_canvas() {
    insta::assert_json_snapshot!(hop(&["settings", "get"]));
}

#[test]
fn settings_set_de_english_no_se_permite_todavia() {
    let (codigo, json) = hop(&["settings", "set", "idioma", "en"]);
    assert_eq!(
        (codigo, json["error"]["code"].as_str()),
        (2, Some("ajuste"))
    );
}

// 7.3: cada comando IPC tiene su subcomando de `hop`.
#[test]
fn cada_comando_ipc_tiene_su_subcomando() {
    for (ipc, cli) in hop_model::ipc::COMANDOS {
        let mut a: Vec<String> = cli.iter().map(|s| s.to_string()).collect();
        a.push("--help".into());
        assert!(
            hop_cli::es_ayuda(&a).is_some(),
            "{ipc}: `hop {}` no existe",
            cli.join(" ")
        );
    }
}

#[test]
fn run_de_un_appid_sin_steam_no_esta_instalado() {
    insta::assert_json_snapshot!(hop(&["run", "1145360"]));
}
