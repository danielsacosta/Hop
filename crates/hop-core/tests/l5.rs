//! L5 (10.5, 10.6, 11.6, F20): scripts de juego, teclas y oráculos de juego real.
#![allow(clippy::unwrap_used, clippy::expect_used)] // pruebas: un fallo es un pánico con mensaje

use std::path::Path;
use std::time::Duration;

use hop_core::{l5, steam};
use hop_model::prueba::EstadoPrueba;
use hop_testing::{FakeHttp, FakeProc, HopFalso, ProcesoFalso, stack_falso};

#[test]
fn lee_el_script_de_ejemplo_de_11_6() {
    let s = l5::leer_script(
        r#"
appid = 12210
recorded_by = "agent"
stack = "wine-11.21+dxvk-1.10.3"

[[step]]
wait_for = "phash:9c3e000000000000"
input = "key:Escape"

[[step]]
wait_for = "phash:e7d2000000000000"
hold_s = 60
"#,
    )
    .unwrap();
    assert_eq!((s.appid, s.pasos.len()), (12210, 2));
    assert_eq!(s.pasos[0].input.as_deref(), Some("key:Escape"));
    assert_eq!(s.pasos[1].hold_s, Some(60));
    assert!(l5::leer_script("appid = \"x\"").is_err());
}

#[test]
fn las_teclas_van_al_proceso_del_juego() {
    let s = l5::script_tecla(1234, "key:Escape").unwrap();
    assert!(s.contains("unix id is 1234") && s.contains("key code 53"));
    assert!(
        l5::script_tecla(1, "key:a")
            .unwrap()
            .contains("keystroke \"a\"")
    );
    assert!(
        l5::script_tecla(1, "key:Return")
            .unwrap()
            .contains("key code 36")
    );
    assert!(l5::script_tecla(1, "key:ctrl-alt-supr").is_none());
    assert!(l5::script_tecla(1, "click:10,10").is_none());
}

#[test]
fn lee_frames_y_audio_del_log() {
    let log = "[mvk-info] Performance statistics reporting every: 120 frames, avg FPS: 60.00\n\
               [mvk-info] Performance statistics reporting every: 120 frames, avg FPS: 61.00\n\
               0034:trace:loaddll:build_module Loaded L\"C:\\\\windows\\\\system32\\\\winecoreaudio.drv\" at 7A000000: builtin\n";
    assert_eq!(l5::frames_de_log(log), Some(240));
    assert!(l5::abrio_audio(log));
    assert_eq!(l5::frames_de_log("nada\n"), None);
    assert!(!l5::abrio_audio("nada\n"));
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

/// Hades instalado con Steam corriendo; el juego vive `dura` y escribe `log` en el de Wine.
fn con_juego(dura: Duration, log: &str) -> HopFalso {
    let log = log.to_string();
    let f = HopFalso::con(
        move |p: FakeProc| {
            p.con_procesos(&[(9, r"C:\Program Files (x86)\Steam\steam.exe")])
                .luego(ProcesoFalso::sale(0, Duration::ZERO))
                .luego(ProcesoFalso::sale(0, Duration::ZERO))
                .luego(
                    ProcesoFalso::sale(0, dura)
                        .usa(2_000_000, 40.0)
                        .con_stderr(&log),
                )
        },
        FakeHttp::default(),
    )
    .unwrap();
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
        &hop_testing::fixtures().join("exe/corpus/unity-d3d11"),
        &dir,
    );
    std::fs::rename(dir.join("juego.exe"), dir.join("Hades.exe")).unwrap();
    f
}

#[test]
fn un_juego_que_se_cierra_a_los_5_s_da_rojo_por_proceso_vivo() {
    let f = con_juego(Duration::from_secs(5), "");
    let r = l5::correr(&f.hop, 1145360, None, Duration::from_secs(90)).unwrap();
    assert_eq!(r.estado, EstadoPrueba::Rojo);
    assert!(r.detalle.contains("proceso_vivo"), "{}", r.detalle);
    assert_eq!(r.id, "juego:1145360");
    assert!(r.covers.contains(&"gfx.d3d11".to_string()));
    let carpeta = hop_core::launcher::carpeta(&f.hop, &r.run_id);
    assert!(carpeta.join("oraculos.json").is_file());
    assert!(carpeta.join("resultado.json").is_file());
    assert!(
        carpeta.join("diagnostico.json").is_file(),
        "también deja el diagnóstico de la partida"
    );
}

#[test]
fn un_juego_que_sigue_vivo_con_frames_y_audio_pasa_los_oraculos_con_dato() {
    let log = "[mvk-info] Performance statistics reporting every: 120 frames, avg FPS: 60.00\n\
               [mvk-info] Performance statistics reporting every: 120 frames, avg FPS: 60.00\n\
               [mvk-info] Performance statistics reporting every: 120 frames, avg FPS: 60.00\n\
               0034:trace:loaddll:build_module Loaded L\"winecoreaudio.drv\" at 7A000000: builtin\n";
    let f = con_juego(Duration::from_secs(600), log);
    let r = l5::correr(&f.hop, 1145360, None, Duration::from_secs(95)).unwrap();
    assert_eq!(r.metricas["frames"], 360.0);
    assert!(r.metricas["vivo_s"] >= 90.0, "{:?}", r.metricas);
    assert!(!r.detalle.contains("proceso_vivo"), "{}", r.detalle);
    assert!(!r.detalle.contains("audio:"), "{}", r.detalle);
    // Sin permiso de grabación en la prueba: la pantalla válida queda sin dato, no en rojo.
    assert!(r.detalle.contains("sin dato"), "{}", r.detalle);
}
