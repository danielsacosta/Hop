//! `hop-results` (6.2, F16): índice SQLite de las pruebas de `runs/`.
#![allow(clippy::unwrap_used, clippy::expect_used)] // pruebas: un fallo es un pánico con mensaje

use hop_core::{conformance, launcher, resultados};
use hop_model::prueba::{EstadoPrueba, ResultadoPrueba, ResultadoSonda};
use hop_model::run::{FinRun, Run};
use hop_testing::HopFalso;

fn corrida(f: &HopFalso, n: u64, commit: &str, sonda: Option<ResultadoSonda>) -> Run {
    let r = Run {
        run_id: format!("run-{n}"),
        exe: String::new(),
        args: vec![],
        stack_id: "s".into(),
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
        sonda,
        hop_commit: Some(commit.into()),
    };
    launcher::guardar(&f.hop, &r).unwrap();
    r
}

#[test]
fn indexa_sondas_y_resultados_una_sola_vez_con_su_commit() {
    let f = HopFalso::new().unwrap();
    corrida(
        &f,
        1,
        "abc1234",
        Some(ResultadoSonda {
            probe: "gfx.d3d11.basic_scene".into(),
            arch: "x86_64".into(),
            stack_id: "s".into(),
            covers: vec![],
            estado: EstadoPrueba::Verde,
            oraculos: vec![],
            fps_p50: Some(900.0),
            fps_p1: Some(700.0),
            detalle: String::new(),
        }),
    );
    corrida(&f, 2, "def5678", None);
    conformance::guardar(
        &f.hop,
        &ResultadoPrueba {
            nivel: "L2".into(),
            id: "dxgi:dxgi".into(),
            arch: "i386".into(),
            stack_id: "s".into(),
            run_id: "run-2".into(),
            covers: vec![],
            estado: EstadoPrueba::Rojo,
            metricas: [("fallas".to_string(), 3.0)].into(),
            detalle: String::new(),
        },
    )
    .unwrap();

    assert_eq!(resultados::sincronizar(&f.hop).unwrap(), 2);
    assert_eq!(resultados::sincronizar(&f.hop).unwrap(), 0, "no duplica");
    let filas = resultados::listar(&f.hop, Some("s"), 10).unwrap();
    assert_eq!(filas.len(), 2);
    assert_eq!(
        (
            filas[0].nivel.as_str(),
            filas[0].commit.as_str(),
            filas[0].estado
        ),
        ("L2", "def5678", EstadoPrueba::Rojo),
        "lo más nuevo primero"
    );
    assert_eq!(filas[1].metricas["fps_p50"], 900.0);
    assert!(
        resultados::listar(&f.hop, Some("otro"), 10)
            .unwrap()
            .is_empty()
    );
}
