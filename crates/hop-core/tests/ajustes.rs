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
