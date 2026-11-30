//! `hop coverage` (7.1, 9.3): estados por feature a partir de corridas de sonda y juegos por carpeta.
#![allow(clippy::unwrap_used, clippy::expect_used)] // pruebas: un fallo es un pánico con mensaje

use hop_core::coverage;
use hop_core::launcher;
use hop_model::prueba::{EstadoPrueba, ResultadoSonda};
use hop_model::run::{FinRun, Run};
use hop_testing::HopFalso;

fn guardar(f: &HopFalso, n: u64, probe: &str, arch: &str, stack: &str, estado: EstadoPrueba) {
    let r = Run {
        run_id: format!("run-{n}"),
        exe: String::new(),
        args: vec![],
        stack_id: stack.into(),
        bottle_id: String::new(),
        inicio: n,
        fin: Some(n),
        estado: FinRun::Salio,
        pid: None,
        exit_code: Some(0),
        log: String::new(),
        wine_log: String::new(),
        muestras: vec![],
        errores: vec![],
        capturas: vec![],
        sonda: Some(ResultadoSonda {
            probe: probe.into(),
            arch: arch.into(),
            stack_id: stack.into(),
            covers: vec![],
            estado,
            oraculos: vec![],
            fps_p50: None,
            fps_p1: None,
            detalle: String::new(),
        }),
        hop_commit: None,
    };
    launcher::guardar(&f.hop, &r).unwrap();
}

/// Un `resultado.json` de L2 (F15).
fn guardar_l2(f: &HopFalso, n: u64, id: &str, arch: &str, stack: &str, estado: EstadoPrueba) {
    let r = hop_model::prueba::ResultadoPrueba {
        nivel: "L2".into(),
        id: id.into(),
        arch: arch.into(),
        stack_id: stack.into(),
        run_id: format!("run-{n}"),
        covers: vec![],
        estado,
        metricas: Default::default(),
        detalle: String::new(),
    };
    std::fs::create_dir_all(launcher::carpeta(&f.hop, &r.run_id)).unwrap();
    hop_core::conformance::guardar(&f.hop, &r).unwrap();
}

fn estado(c: &hop_model::prueba::Cobertura, id: &str) -> EstadoPrueba {
    c.features.iter().find(|f| f.id == id).unwrap().estado
}

#[test]
fn sin_corridas_las_features_con_sonda_no_estan_en_verde() {
    let f = HopFalso::new().unwrap();
    let c = coverage::cobertura(&f.hop, None, None).unwrap();
    assert_eq!((c.total, c.verdes), (45, 0));
    assert_eq!(estado(&c, "gfx.d3d11"), EstadoPrueba::SinPrueba);
    assert_eq!(
        estado(&c, "engine.unity"),
        EstadoPrueba::SinPruebaLocal,
        "10.3.4"
    );
    assert_eq!(
        estado(&c, "gfx.d3d8"),
        EstadoPrueba::SinPrueba,
        "F15: lo cubre L2, que no corrió"
    );
    let d3d11 = c.features.iter().find(|f| f.id == "gfx.d3d11").unwrap();
    assert_eq!(
        d3d11.pruebas,
        [
            "gfx.d3d11.basic_scene@x86_64",
            "gfx.d3d11.basic_scene@i386",
            "gfx.d3d11.compute@x86_64",
            "gfx.d3d11.compute@i386",
            // F15: también la cubren las pruebas de conformance de Wine (L2).
            "d3d11:d3d11@i386",
            "d3d11:d3d11@x86_64",
            // F17: y la traza de L4 de la sonda.
            "traza:hop-probe-d3d11@x86_64"
        ]
    );
}

#[test]
fn una_feature_es_verde_solo_si_todas_sus_pruebas_lo_son() {
    let f = HopFalso::new().unwrap();
    let s = "wine-1+dxvk-2";
    guardar(
        &f,
        1,
        "gfx.d3d9.fixed_and_sm3",
        "x86_64",
        s,
        EstadoPrueba::Verde,
    );
    guardar(
        &f,
        2,
        "gfx.d3d9.fixed_and_sm3",
        "i386",
        s,
        EstadoPrueba::Verde,
    );
    guardar(&f, 3, "video.mf", "x86_64", s, EstadoPrueba::Verde);
    guardar(&f, 4, "video.mf", "i386", s, EstadoPrueba::Rojo);
    guardar(
        &f,
        5,
        "audio.xaudio2",
        "x86_64",
        s,
        EstadoPrueba::PendienteRunner,
    );
    guardar(&f, 6, "audio.xaudio2", "i386", s, EstadoPrueba::Verde);
    // F15: D3D9 también la cubre L2; con sus pruebas en verde la feature sigue en verde.
    let mut n = 10;
    for nombre in ["d3d9ex", "device", "stateblock", "visual"] {
        for arch in ["i386", "x86_64"] {
            n += 1;
            guardar_l2(
                &f,
                n,
                &format!("d3d9:{nombre}"),
                arch,
                s,
                EstadoPrueba::Verde,
            );
        }
    }
    let c = coverage::cobertura(&f.hop, Some(s), None).unwrap();
    assert_eq!(estado(&c, "gfx.d3d9"), EstadoPrueba::Verde);
    assert_eq!(estado(&c, "gfx.sm3"), EstadoPrueba::Verde);
    assert_eq!(estado(&c, "video.mf"), EstadoPrueba::Rojo);
    assert_eq!(estado(&c, "audio.xaudio2_9"), EstadoPrueba::PendienteRunner);
    assert_eq!(
        estado(&c, "arch.i386"),
        EstadoPrueba::Rojo,
        "video.mf@i386 en rojo"
    );
    assert_eq!(c.verdes, 3);
}

#[test]
fn vale_la_ultima_corrida_y_sin_stack_el_mejor_resultado() {
    let f = HopFalso::new().unwrap();
    guardar(&f, 1, "runtime.vcrun", "x86_64", "a", EstadoPrueba::Rojo);
    guardar(&f, 2, "runtime.vcrun", "x86_64", "a", EstadoPrueba::Verde);
    guardar(&f, 3, "runtime.vcrun", "i386", "a", EstadoPrueba::Rojo);
    guardar(&f, 4, "runtime.vcrun", "i386", "b", EstadoPrueba::Verde);
    assert_eq!(
        estado(
            &coverage::cobertura(&f.hop, Some("a"), None).unwrap(),
            "runtime.vcrun"
        ),
        EstadoPrueba::Rojo
    );
    assert_eq!(
        estado(
            &coverage::cobertura(&f.hop, None, None).unwrap(),
            "runtime.vcrun"
        ),
        EstadoPrueba::Verde
    );
}

#[test]
fn con_dir_cuenta_los_juegos_de_cada_feature() {
    let f = HopFalso::new().unwrap();
    let corpus = hop_testing::fixtures().join("exe/corpus");
    let c = coverage::cobertura(&f.hop, None, Some(&corpus)).unwrap();
    assert_eq!(c.juegos, Some(7));
    assert_eq!(c.juegos_en_verde, Some(0));
    let n = |id: &str| c.features.iter().find(|f| f.id == id).unwrap().juegos;
    assert_eq!(n("gfx.dxgi"), Some(6));
    assert_eq!(n("drm.battleye"), Some(1));
}

#[test]
fn una_prueba_que_no_aplica_al_stack_no_baja_la_feature() {
    let f = HopFalso::new().unwrap();
    let s = "wine-1+dxvk-2";
    guardar(
        &f,
        1,
        "gfx.d3d12.basic_scene",
        "x86_64",
        s,
        EstadoPrueba::SinStack,
    );
    let c = coverage::cobertura(&f.hop, Some(s), None).unwrap();
    assert_eq!(estado(&c, "gfx.d3d12"), EstadoPrueba::SinStack);
    assert_eq!(
        estado(&c, "arch.x86_64"),
        EstadoPrueba::SinPrueba,
        "las demás sondas de 64 bits no corrieron"
    );
}
