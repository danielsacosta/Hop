//! L2 (10.2, F15): pruebas de conformance de Wine, su lectura y su línea base.
#![allow(clippy::unwrap_used, clippy::expect_used)] // pruebas: un fallo es un pánico con mensaje

use std::time::Duration;

use hop_core::conformance::{self, Conteo};
use hop_model::prueba::EstadoPrueba;
use hop_testing::{FakeHttp, HopFalso, ProcesoFalso, stack_falso};

const STACK: &str = "wine-11.21+dxvk-1.10.3";

#[test]
fn lee_el_resumen_de_una_prueba_de_wine() {
    let salida = "d3d11.c:100: Test failed: Got unexpected hr.\n\
                  d3d11.c:200: Test marked todo: x\n\
                  0024:d3d11: 51234 tests executed (12 marked as todo, 0 as flaky, 3 failures), 7 skipped.\n";
    assert_eq!(
        conformance::contar(salida),
        Conteo {
            ejecutadas: Some(51234),
            fallas: 3,
            todo: 12,
            omitidas: 7,
            se_cayo: false
        }
    );
    let una =
        "0024:dxgi: 10 tests executed (0 marked as todo, 0 as flaky, 1 failure), 0 skipped.\n";
    assert_eq!(conformance::contar(una).fallas, 1);
}

#[test]
fn sin_resumen_la_prueba_se_cayo_y_cuenta_las_fallas_vistas() {
    let c =
        conformance::contar("dxgi.c:1976: Test failed: Failed to create BGRA capable device.\n");
    assert!(c.se_cayo);
    assert_eq!(c.fallas, 1);
    assert_eq!(conformance::estado(&c, Some(10)), EstadoPrueba::Rojo);
}

#[test]
fn verde_si_no_empeora_su_linea_base() {
    let c = |fallas| Conteo {
        ejecutadas: Some(100),
        fallas,
        ..Conteo::default()
    };
    assert_eq!(conformance::estado(&c(0), None), EstadoPrueba::Verde);
    assert_eq!(conformance::estado(&c(1), None), EstadoPrueba::Rojo);
    assert_eq!(conformance::estado(&c(5), Some(5)), EstadoPrueba::Verde);
    assert_eq!(conformance::estado(&c(6), Some(5)), EstadoPrueba::Rojo);
}

#[test]
fn las_pruebas_cubren_sus_features_y_d3d8_es_solo_de_32_bits() {
    let p = conformance::pruebas();
    let d3d8: Vec<_> = p
        .iter()
        .filter(|(id, _, _)| id.starts_with("d3d8:"))
        .collect();
    assert!(d3d8.iter().all(|(_, a, _)| a == "i386"));
    let (_, _, covers) = p
        .iter()
        .find(|(id, a, _)| id == "d3d11:d3d11" && a == "x86_64")
        .unwrap();
    assert_eq!(covers, &["gfx.d3d11", "gfx.sm5", "arch.x86_64"]);
}

#[test]
fn corre_cada_prueba_en_un_bottle_efimero_y_deja_su_resultado() {
    let resumen =
        "0024:d3d11: 900 tests executed (1 marked as todo, 0 as flaky, 2 failures), 0 skipped.\n";
    let f = HopFalso::con(
        |p| p.siempre(ProcesoFalso::sale(0, Duration::ZERO).con_stdout(resumen)),
        FakeHttp::default(),
    )
    .unwrap();
    stack_falso(&f.hop.home, STACK).unwrap();
    // Solo el de 64 bits está compilado.
    let exe = conformance::exe(&f.hop, STACK, "d3d11", "x86_64");
    std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
    std::fs::write(&exe, b"MZ").unwrap();
    assert!(exe.ends_with("conformance/wine-11.21/x86_64-windows/d3d11_test.exe"));

    let mut vistos = 0;
    let r = conformance::correr(&f.hop, STACK, Some("d3d11"), &mut |_| vistos += 1).unwrap();
    assert_eq!((r.len(), vistos), (2, 2));
    let x64 = r.iter().find(|r| r.arch == "x86_64").unwrap();
    assert_eq!(x64.estado, EstadoPrueba::Rojo, "2 fallas sin línea base");
    assert_eq!(x64.metricas["fallas"], 2.0);
    assert_eq!(x64.metricas["ejecutadas"], 900.0);
    assert!(
        f.proc
            .lanzados()
            .iter()
            .any(|c| c.args.last().map(String::as_str) == Some("d3d11")),
        "le pasa el nombre de la prueba al exe"
    );
    let i386 = r.iter().find(|r| r.arch == "i386").unwrap();
    assert_eq!(i386.estado, EstadoPrueba::SinPruebaLocal);
    assert_eq!(conformance::resultados(&f.hop), vec![x64.clone()]);

    // La línea base con esas 2 fallas las acepta.
    let lb = f.hop.home.root().join("lb.toml");
    conformance::escribir_linea_base(&lb, STACK, &r).unwrap();
    let t = std::fs::read_to_string(&lb).unwrap();
    assert!(t.contains("\"d3d11:d3d11@x86_64\" = 2"), "{t}");
    assert!(!t.contains("i386"), "la que no corrió no entra: {t}");
}
