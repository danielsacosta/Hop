//! Mapa, confianza y veredictos (9.3, 9.4, RF-51, RF-52, F18).
#![allow(clippy::unwrap_used, clippy::expect_used)] // pruebas: un fallo es un pánico con mensaje

use std::path::Path;

use hop_core::{library, steam, veredictos};
use hop_model::prueba::EstadoPrueba;
use hop_model::steam::VeredictoJuego;
use hop_testing::{FakeHttp, HopFalso, stack_falso};

fn v(f: &[&str]) -> Vec<String> {
    f.iter().map(|s| s.to_string()).collect()
}

#[test]
fn la_confianza_es_la_fraccion_de_features_en_verde() {
    let f = v(&[
        "gfx.d3d11",
        "arch.x86_64",
        "engine.unity",
        "platform.steam_api",
    ]);
    assert_eq!(
        veredictos::confianza(&f, &v(&["gfx.d3d11", "arch.x86_64"])),
        0.5
    );
    assert_eq!(veredictos::confianza(&[], &v(&["gfx.d3d11"])), 0.0);
}

#[test]
fn la_tabla_de_9_4() {
    use VeredictoJuego::*;
    let nada: &[String] = &[];
    assert_eq!(
        veredictos::veredicto(&v(&["drm.eac_kernel"]), None, 1.0),
        Some(NoCompatible)
    );
    assert_eq!(
        veredictos::veredicto(nada, Some((EstadoPrueba::Rojo, None)), 1.0),
        Some(NoCompatible)
    );
    assert_eq!(
        veredictos::veredicto(nada, Some((EstadoPrueba::Verde, Some(60.0))), 0.0),
        Some(FuncionaPerfecto)
    );
    assert_eq!(
        veredictos::veredicto(nada, Some((EstadoPrueba::Verde, Some(59.9))), 0.0),
        Some(Jugable)
    );
    assert_eq!(
        veredictos::veredicto(nada, Some((EstadoPrueba::Verde, Some(30.0))), 0.0),
        Some(Jugable)
    );
    assert_eq!(
        veredictos::veredicto(nada, Some((EstadoPrueba::Verde, Some(29.0))), 1.0),
        None
    );
    assert_eq!(
        veredictos::veredicto(nada, None, 0.9),
        Some(DeberiaFuncionar)
    );
    assert_eq!(veredictos::veredicto(nada, None, 0.89), None, "P5");
}

fn copiar(src: &Path, dst: &Path) {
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

/// Steam de ejemplo con Hades (el exe del corpus que se pida) y Hollow Knight instalados.
fn biblioteca(corpus: &str) -> HopFalso {
    let f = HopFalso::con(|p| p, FakeHttp::default()).unwrap();
    stack_falso(&f.hop.home, "wine-1.0+dxvk-2.0").unwrap();
    hop_core::bottles::crear(
        &f.hop,
        "wine-1.0+dxvk-2.0",
        hop_model::bottle::TipoBottle::Steam,
        None,
    )
    .unwrap();
    let sc = steam::carpeta(&f.hop);
    copiar(&hop_testing::fixtures().join("steam"), &sc);
    std::fs::write(sc.join("Steam.exe"), b"MZ").unwrap();
    let dir = sc.join("steamapps/common/Hades");
    copiar(
        &hop_testing::fixtures().join("exe/corpus").join(corpus),
        &dir,
    );
    f
}

#[test]
fn el_vector_se_escanea_una_vez_y_se_guarda() {
    let f = biblioteca("unity-d3d11");
    let dir = steam::carpeta(&f.hop).join("steamapps/common/Hades");
    let s = veredictos::vector(&f.hop, 1145360, &dir).unwrap();
    assert!(s.features.contains(&"gfx.d3d11".to_string()));
    assert!(f.hop.home.scan().join("1145360.json").is_file());
    // Desde la caché da lo mismo.
    assert_eq!(veredictos::vector(&f.hop, 1145360, &dir).unwrap(), s);
}

#[test]
fn la_biblioteca_muestra_el_veredicto_calculado() {
    let f = biblioteca("eac-d3d12");
    let b = library::listar(&f.hop).unwrap();
    let hades = b.juegos.iter().find(|j| j.appid == 1145360).unwrap();
    assert_eq!(hades.veredicto, Some(VeredictoJuego::NoCompatible));
    assert!(hades.por_anticheat, "EAC es anti-cheat");

    let f = biblioteca("unity-d3d11");
    let b = library::listar(&f.hop).unwrap();
    let hades = b.juegos.iter().find(|j| j.appid == 1145360).unwrap();
    assert_eq!(
        hades.veredicto, None,
        "sin pruebas corridas la confianza es baja (P5)"
    );
    assert!(!hades.por_anticheat);
}

#[test]
fn una_prueba_l5_en_verde_da_el_veredicto_por_sus_fps() {
    let f = biblioteca("unity-d3d11");
    let stack = hop_core::stacks::por_defecto().unwrap();
    let r = hop_model::prueba::ResultadoPrueba {
        nivel: "L5".into(),
        id: veredictos::id_l5(1145360),
        arch: "x86_64".into(),
        stack_id: stack,
        run_id: "run-9".into(),
        covers: vec![],
        estado: EstadoPrueba::Verde,
        metricas: [("fps_p50".to_string(), 72.0)].into(),
        detalle: String::new(),
    };
    std::fs::create_dir_all(hop_core::launcher::carpeta(&f.hop, "run-9")).unwrap();
    hop_core::conformance::guardar(&f.hop, &r).unwrap();
    let b = library::listar(&f.hop).unwrap();
    let hades = b.juegos.iter().find(|j| j.appid == 1145360).unwrap();
    assert_eq!(hades.veredicto, Some(VeredictoJuego::FuncionaPerfecto));
}
