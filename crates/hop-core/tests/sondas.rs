//! Sondas (10.3): catálogo y evaluación de `probe-result.json` con los oráculos (10.6).
#![allow(clippy::unwrap_used, clippy::expect_used)] // pruebas: un fallo es un pánico con mensaje

use std::path::Path;

use hop_core::sondas::{self, Sonda};
use hop_model::prueba::EstadoPrueba;
use hop_model::run::{FinRun, Run};

fn sonda(id: &str) -> Sonda {
    sondas::catalogo().into_iter().find(|s| s.id == id).unwrap()
}

fn corrida(stack: &str, exe: &str, codigo: i32) -> Run {
    Run {
        run_id: "run-1".into(),
        exe: exe.into(),
        args: vec![],
        stack_id: stack.into(),
        bottle_id: "probe-1".into(),
        inicio: 0,
        fin: Some(1),
        estado: FinRun::Salio,
        pid: Some(1),
        exit_code: Some(codigo),
        log: String::new(),
        wine_log: String::new(),
        muestras: vec![],
        errores: vec![],
        capturas: vec![],
        sonda: None,
        hop_commit: None,
    }
}

fn escribir(dir: &Path, json: serde_json::Value, frame: Option<Vec<u8>>) {
    let s = sondas::carpeta_salida(dir);
    std::fs::create_dir_all(&s).unwrap();
    std::fs::write(
        s.join("probe-result.json"),
        serde_json::to_vec(&json).unwrap(),
    )
    .unwrap();
    if let Some(rgba) = frame {
        let mut out = Vec::new();
        let mut e = png::Encoder::new(&mut out, 256, 256);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        e.write_header().unwrap().write_image_data(&rgba).unwrap();
        std::fs::write(s.join("frame_600.png"), out).unwrap();
    }
}

fn resultado(probe: &str, covers: &[&str], extra: serde_json::Value) -> serde_json::Value {
    let mut j = serde_json::json!({"schema_version": 1, "probe": probe, "arch": "x86_64", "covers": covers, "ok": true, "frame_png": "frame_600.png", "frametime_ms": vec![1.0; 600], "fps_p50": 1000.0, "fps_p1": 900.0});
    j.as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    j
}

#[test]
fn el_catalogo_tiene_las_9_sondas_en_el_orden_de_10_3_3() {
    let ids: Vec<String> = sondas::catalogo().into_iter().map(|s| s.id).collect();
    assert_eq!(
        ids,
        [
            "gfx.d3d9.fixed_and_sm3",
            "gfx.d3d11.basic_scene",
            "runtime.vcrun",
            "audio.xaudio2",
            "input.xinput",
            "gfx.d3d11.compute",
            "cpu.avx2",
            "video.mf",
            "gfx.d3d12.basic_scene"
        ]
    );
    for s in sondas::catalogo() {
        for c in &s.covers {
            assert!(
                hop_model::feature(c).is_some(),
                "{} cubre {c}, que no está en 9.2",
                s.id
            );
        }
        assert!(s.binario.starts_with("hop-probe-"));
    }
}

#[test]
fn una_sonda_con_la_escena_exacta_es_verde() {
    let d = tempfile::tempdir().unwrap();
    escribir(
        d.path(),
        resultado(
            "gfx.d3d11.basic_scene",
            &["gfx.d3d11", "gfx.sm5", "gfx.dxgi"],
            serde_json::json!({}),
        ),
        Some(hop_oracle::escena_referencia()),
    );
    let r = sondas::evaluar(
        &sonda("gfx.d3d11.basic_scene"),
        &corrida("wine-1+dxvk-2", "x/x86_64-pc-windows-gnu/s.exe", 0),
        d.path(),
    );
    assert_eq!(r.estado, EstadoPrueba::Verde, "{:?}", r.oraculos);
    assert_eq!(
        r.covers,
        ["gfx.d3d11", "gfx.sm5", "gfx.dxgi", "arch.x86_64"]
    );
    assert_eq!(r.fps_p50, Some(1000.0));
}

#[test]
fn una_imagen_negra_es_roja() {
    let d = tempfile::tempdir().unwrap();
    escribir(
        d.path(),
        resultado(
            "gfx.d3d11.basic_scene",
            &["gfx.d3d11", "gfx.sm5", "gfx.dxgi"],
            serde_json::json!({}),
        ),
        Some(vec![0; 256 * 256 * 4]),
    );
    let r = sondas::evaluar(
        &sonda("gfx.d3d11.basic_scene"),
        &corrida("wine-1+dxvk-2", "s.exe", 0),
        d.path(),
    );
    assert_eq!(r.estado, EstadoPrueba::Rojo);
    assert!(r.oraculos.iter().any(|o| o.oraculo == "imagen" && !o.verde));
}

#[test]
fn covers_distinto_del_catalogo_es_rojo() {
    let d = tempfile::tempdir().unwrap();
    escribir(
        d.path(),
        resultado(
            "cpu.avx2",
            &["arch.avx2"],
            serde_json::json!({"frame_png": null}),
        ),
        None,
    );
    let r = sondas::evaluar(
        &sonda("cpu.avx2"),
        &corrida("wine-1+dxvk-2", "s.exe", 0),
        d.path(),
    );
    assert_eq!(r.estado, EstadoPrueba::Rojo);
    assert!(
        r.oraculos
            .iter()
            .any(|o| o.oraculo == "catalogo" && !o.verde)
    );
}

#[test]
fn sin_probe_result_es_rojo_con_el_motivo() {
    let d = tempfile::tempdir().unwrap();
    let r = sondas::evaluar(
        &sonda("gfx.d3d11.basic_scene"),
        &corrida("wine-1+dxmt-0", "s.exe", 3),
        d.path(),
    );
    assert_eq!(r.estado, EstadoPrueba::Rojo);
    assert!(r.detalle.contains("código Some(3)"));
}

#[test]
fn pendiente_runner_si_todo_lo_medible_esta_verde() {
    let d = tempfile::tempdir().unwrap();
    escribir(
        d.path(),
        resultado(
            "audio.xaudio2",
            &["audio.xaudio2_7", "audio.xaudio2_9"],
            serde_json::json!({"pendiente_runner": true, "frame_png": null}),
        ),
        None,
    );
    let r = sondas::evaluar(
        &sonda("audio.xaudio2"),
        &corrida("wine-1+dxvk-2", "s.exe", 0),
        d.path(),
    );
    assert_eq!(r.estado, EstadoPrueba::PendienteRunner);
}

#[test]
fn d3d12_sin_d3dmetal_es_sin_stack() {
    let d = tempfile::tempdir().unwrap();
    let r = sondas::evaluar(
        &sonda("gfx.d3d12.basic_scene"),
        &corrida("wine-1+dxvk-2", "s.exe", 10),
        d.path(),
    );
    assert_eq!(r.estado, EstadoPrueba::SinStack);
}

#[test]
fn el_exe_de_una_sonda_se_reconoce_por_su_nombre() {
    assert_eq!(
        sondas::de_exe(Path::new("/x/hop-probe-cpu-avx2.exe")).map(|s| s.id),
        Some("cpu.avx2".into())
    );
    assert!(sondas::de_exe(Path::new("/x/juego.exe")).is_none());
    assert_eq!(sondas::ruta_wine(Path::new("/tmp/a")), "Z:/tmp/a");
}
