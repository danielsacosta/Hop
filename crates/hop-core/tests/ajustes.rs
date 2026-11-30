//! Ajustes de la app (RF-40 a RF-42).
#![allow(clippy::unwrap_used, clippy::expect_used)] // pruebas: un fallo es un pánico con mensaje

use hop_core::ajustes;
use hop_testing::HopFalso;

#[test]
fn abrir_al_iniciar_crea_y_borra_el_launch_agent_dentro_del_hop_home() {
    let f = HopFalso::new().unwrap();
    let p = ajustes::launch_agent(&f.hop);
    assert!(
        p.starts_with(f.hop.home.root()),
        "nunca fuera del HOP_HOME: {}",
        p.display()
    );

    let a = ajustes::fijar(&f.hop, "abrir_al_iniciar", "true").unwrap();
    assert!(a.abrir_al_iniciar);
    let plist = std::fs::read_to_string(&p).unwrap();
    assert!(plist.contains("<string>com.hop.app</string>"));
    assert!(plist.contains("<key>RunAtLoad</key>\n\t<true/>"));
    assert!(plist.contains("<string>/usr/bin/open</string>"));

    let a = ajustes::fijar(&f.hop, "abrir_al_iniciar", "false").unwrap();
    assert!(!a.abrir_al_iniciar);
    assert!(!p.exists());
    // Apagarlo dos veces no es error.
    ajustes::fijar(&f.hop, "abrir_al_iniciar", "false").unwrap();
}

#[test]
fn el_identificador_es_el_de_tauri_conf() {
    let conf = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../app/src-tauri/tauri.conf.json"
    ))
    .unwrap();
    assert!(conf.contains(&format!("\"identifier\": \"{}\"", ajustes::ID_APP)));
}

fn copiar(src: &std::path::Path, dst: &std::path::Path) {
    std::fs::create_dir_all(dst).unwrap();
    for e in std::fs::read_dir(src).unwrap() {
        let e = e.unwrap();
        let d = dst.join(e.file_name());
        if e.path().is_dir() {
            copiar(&e.path(), &d)
        } else {
            std::fs::copy(e.path(), d).unwrap();
        }
    }
}

#[test]
fn cambiar_carpeta_la_suma_como_biblioteca_de_steam_una_sola_vez() {
    let f = HopFalso::new().unwrap();
    copiar(
        &hop_testing::fixtures().join("steam"),
        &hop_core::steam::carpeta(&f.hop),
    );
    let nueva = f.hop.home.root().join("Juegos");
    std::fs::create_dir_all(&nueva).unwrap();

    ajustes::fijar(&f.hop, "carpeta_juegos", nueva.to_str().unwrap()).unwrap();
    ajustes::fijar(&f.hop, "carpeta_juegos", nueva.to_str().unwrap()).unwrap();

    let lf = std::fs::read_to_string(
        hop_core::steam::carpeta(&f.hop).join("steamapps/libraryfolders.vdf"),
    )
    .unwrap();
    let esperado = format!("\"Z:{}\"", nueva.display()).replace('/', "\\\\");
    assert_eq!(lf.matches(&esperado).count(), 1, "{lf}");
    assert!(lf.contains("\t\"1\"\n\t{"), "índice siguiente: {lf}");
    assert!(nueva.join("libraryfolder.vdf").is_file());
    assert!(nueva.join("steamapps").is_dir());
    // Los juegos de la biblioteca original siguen ahí.
    assert!(lf.contains("\"1145360\""));
    let a = ajustes::almacenamiento(&f.hop).unwrap();
    assert!(
        a.carpeta_juegos.ends_with("/Juegos"),
        "{}",
        a.carpeta_juegos
    );
}

#[test]
fn cambiar_carpeta_sin_steam_o_a_algo_que_no_es_carpeta_falla_y_no_guarda() {
    let f = HopFalso::new().unwrap();
    assert!(ajustes::fijar(&f.hop, "carpeta_juegos", "/tmp").is_err());
    copiar(
        &hop_testing::fixtures().join("steam"),
        &hop_core::steam::carpeta(&f.hop),
    );
    assert!(ajustes::fijar(&f.hop, "carpeta_juegos", "relativa").is_err());
    assert!(ajustes::fijar(&f.hop, "carpeta_juegos", "/no/existe/hop").is_err());
    assert!(
        !ajustes::almacenamiento(&f.hop)
            .unwrap()
            .carpeta_juegos
            .contains("existe")
    );
}
