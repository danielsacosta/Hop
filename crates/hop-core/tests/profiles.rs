//! Perfiles (8.3, RNF-06, RNF-07): firma, caché sin red, resolución de capas y capa de usuario.
#![allow(clippy::unwrap_used, clippy::expect_used)] // pruebas: un fallo es un pánico con mensaje

use hop_core::profiles::{self, ErrorPerfil};
use hop_model::perfil::{Capa, Perfil, Perfiles};
use hop_model::stack::Traductor;
use hop_testing::{FakeHttp, HopFalso, firmar_perfiles};
use proptest::prelude::*;

const URL: &str = "https://ej/profiles.json";

fn fixture() -> Vec<u8> {
    std::fs::read(hop_testing::fixtures().join("profiles/profiles.json")).unwrap()
}

fn con_red() -> (HopFalso, String) {
    let json = fixture();
    let (firma, clave) = firmar_perfiles(&json);
    let http = FakeHttp::default()
        .con(URL, json)
        .con(&format!("{URL}.sig"), firma.into_bytes());
    (HopFalso::con(|p| p, http).unwrap(), clave)
}

#[test]
fn la_firma_correcta_se_acepta_y_una_alterada_no() {
    let json = fixture();
    let (firma, clave) = firmar_perfiles(&json);
    assert_eq!(
        profiles::verificar(&json, &firma, &clave)
            .unwrap()
            .juegos
            .len(),
        1
    );
    let mut alterado = json.clone();
    alterado[10] ^= 1;
    assert!(matches!(
        profiles::verificar(&alterado, &firma, &clave),
        Err(ErrorPerfil::Firma)
    ));
    assert!(matches!(
        profiles::verificar(&json, &firma, ""),
        Err(ErrorPerfil::SinClave)
    ));
}

#[test]
fn actualizar_guarda_la_cache_y_sin_red_la_usa() {
    let (f, clave) = con_red();
    let (p, bajado) = profiles::actualizar(&f.hop, URL, &clave).unwrap();
    assert!(bajado);
    // Sin red (otra URL): la caché verificada.
    let (p2, bajado2) = profiles::actualizar(&f.hop, "https://ej/sin-red.json", &clave).unwrap();
    assert!(!bajado2);
    assert_eq!(p, p2);
}

#[test]
fn una_firma_mala_no_toca_la_cache() {
    let json = fixture();
    let http = FakeHttp::default()
        .con(URL, json)
        .con(&format!("{URL}.sig"), b"00".to_vec());
    let f = HopFalso::con(|p| p, http).unwrap();
    let (_, clave) = firmar_perfiles(b"x");
    assert!(matches!(
        profiles::actualizar(&f.hop, URL, &clave),
        Err(ErrorPerfil::Firma)
    ));
    assert!(!f.hop.home.profiles().join("profiles.json").exists());
}

#[test]
fn resuelve_base_juego_y_usuario_con_su_origen() {
    let (f, clave) = con_red();
    let (p, _) = profiles::actualizar(&f.hop, URL, &clave).unwrap();
    profiles::fijar(&f.hop, 1145360, "show_fps", "true").unwrap();
    let r = profiles::resolver(&f.hop, &p, 1145360).unwrap();
    assert_eq!(r.stack, "wine-11.21-hop2+dxvk-1.10.3");
    assert_eq!(r.translator, Traductor::Dxvk);
    assert_eq!(r.translator_fallback, Some(Traductor::Dxmt));
    assert_eq!(r.env["DXVK_ASYNC"], "1");
    assert_eq!(r.env["WINEESYNC"], "1");
    assert!(
        !r.env.contains_key("DXMT_LOG_LEVEL"),
        "solo la base del traductor del juego"
    );
    assert!(r.show_fps && r.vsync && !r.performance_mode);
    assert_eq!(r.saves, vec!["%APPDATA%/Supergiant Games/Hades"]);
    assert!(r.personalizado);
    assert_eq!(r.origen["stack"], Capa::Juego);
    assert_eq!(r.origen["env.DXVK_ASYNC"], Capa::Base);
    assert_eq!(r.origen["show_fps"], Capa::Usuario);
    assert_eq!(r.origen["vsync"], Capa::Juego);
    assert_eq!(r.origen["performance_mode"], Capa::Juego);
}

#[test]
fn el_motor_grafico_del_usuario_cambia_el_stack() {
    let (f, clave) = con_red();
    let (p, _) = profiles::actualizar(&f.hop, URL, &clave).unwrap();
    profiles::fijar(&f.hop, 1145360, "translator", "dxmt").unwrap();
    let r = profiles::resolver(&f.hop, &p, 1145360).unwrap();
    assert_eq!(
        (r.translator, r.stack.as_str()),
        (Traductor::Dxmt, "wine-11.21-hop2+dxmt-0.80")
    );
    assert_eq!(r.origen["stack"], Capa::Usuario);
    profiles::restablecer(&f.hop, 1145360).unwrap();
    let r = profiles::resolver(&f.hop, &p, 1145360).unwrap();
    assert_eq!(r.translator, Traductor::Dxvk);
    assert!(!r.personalizado);
}

#[test]
fn un_juego_sin_perfil_usa_la_capa_por_defecto() {
    let f = HopFalso::new().unwrap();
    let r = profiles::resolver(&f.hop, &Perfiles::default(), 42).unwrap();
    assert_eq!(r.stack, "wine-11.21-hop2+dxvk-1.10.3");
    assert_eq!(r.origen["stack"], Capa::Defecto);
    assert!(r.vsync && !r.show_fps);
}

#[test]
fn claves_y_valores_invalidos_no_se_escriben() {
    let f = HopFalso::new().unwrap();
    assert!(matches!(
        profiles::fijar(&f.hop, 1, "nada", "x"),
        Err(ErrorPerfil::Clave(_))
    ));
    assert!(matches!(
        profiles::fijar(&f.hop, 1, "vsync", "quizas"),
        Err(ErrorPerfil::Valor(..))
    ));
    assert!(matches!(
        profiles::fijar(&f.hop, 1, "translator", "opengl"),
        Err(ErrorPerfil::Valor(..))
    ));
    assert!(!f.hop.home.profiles().join("user/1.toml").exists());
}

#[test]
fn el_traductor_sale_del_id_del_stack() {
    assert_eq!(
        profiles::traductor_de("wine-11.21+dxmt-0.80"),
        Some(Traductor::Dxmt)
    );
    // Un Wine parcheado lleva sufijo y sigue siendo el mismo traductor.
    assert_eq!(
        profiles::traductor_de("wine-11.21-hop2+dxmt-0.80"),
        Some(Traductor::Dxmt)
    );
    assert_eq!(
        profiles::traductor_de("wine-10+d3dmetal-2"),
        Some(Traductor::D3dmetal)
    );
    assert_eq!(profiles::traductor_de("wine-10"), None);
}

#[test]
fn un_toml_de_perfil_del_ejemplo_de_8_3_se_lee() {
    let t = r#"schema_version = 1
appid = 1145360
stack = "wine-10.x+d3dmetal-2.x"
translator_fallback = "dxvk"
directx = 11
[env]
WINEESYNC = "1"
[dll_overrides]
d3d11 = "native"
[options]
show_fps = false
performance_mode = false
vsync = true
[saves]
paths = ["%APPDATA%/Supergiant Games/Hades"]
"#;
    let p: Perfil = toml::from_str(t).unwrap();
    assert_eq!(p.translator_fallback, Some(Traductor::Dxvk));
    assert!(
        toml::from_str::<Perfil>("clave_rara = 1").is_err(),
        "deny_unknown_fields"
    );
}

proptest! {
    // 8.3: cada opción vale lo de la última capa que la trae.
    #[test]
    fn la_ultima_capa_que_trae_una_opcion_gana(base in proptest::option::of(any::<bool>()), juego in proptest::option::of(any::<bool>()), usr in proptest::option::of(any::<bool>())) {
        let f = HopFalso::new().unwrap();
        let mut p = Perfiles::default();
        let mut b = Perfil::default();
        b.options.vsync = base;
        p.base.insert("dxvk".into(), b);
        let mut j = Perfil::default();
        j.options.vsync = juego;
        p.juegos.insert("9".into(), j);
        if let Some(u) = usr {
            profiles::fijar(&f.hop, 9, "vsync", &u.to_string()).unwrap();
        }
        let r = profiles::resolver(&f.hop, &p, 9).unwrap();
        prop_assert_eq!(r.vsync, usr.or(juego).or(base).unwrap_or(true));
    }
}
