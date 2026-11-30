//! Telemetría opt-in (RF-53, RNF-05, F21) desde el cliente.
#![allow(clippy::unwrap_used, clippy::expect_used)] // pruebas: un fallo es un pánico con mensaje

use std::path::Path;
use std::time::Duration;

use hop_core::{ajustes, juegos, library, steam, telemetria};
use hop_model::prueba::EstadoPrueba;
use hop_model::steam::VeredictoJuego;
use hop_testing::{FakeHttp, FakeProc, HopFalso, ProcesoFalso, stack_falso};

const BASE: &str = "https://telemetria.ejemplo/";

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

/// Hades instalado; el juego vive `dura`.
fn con_juego(dura: Duration, http: FakeHttp) -> HopFalso {
    let f = HopFalso::con(
        move |p: FakeProc| {
            p.con_procesos(&[(9, r"C:\Program Files (x86)\Steam\steam.exe")])
                .luego(ProcesoFalso::sale(0, Duration::ZERO))
                .luego(ProcesoFalso::sale(0, Duration::ZERO))
                .luego(ProcesoFalso::sale(0, dura))
        },
        http,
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
fn el_reporte_de_una_partida_no_lleva_rutas_ni_usuario() {
    let f = con_juego(Duration::from_secs(600), FakeHttp::default());
    let r = juegos::jugar(&f.hop, 1145360, Some(Duration::from_secs(120)), &mut |_| {}).unwrap();
    let rep = telemetria::armar(&f.hop, &r.run_id).unwrap();
    assert_eq!(rep.appid, 1145360);
    assert_eq!(
        rep.veredicto,
        EstadoPrueba::Verde,
        "siguió viva más de 90 s"
    );
    let json = serde_json::to_string(&rep).unwrap();
    assert!(!json.contains('/') && !json.contains("daniel"), "{json}");
}

#[test]
fn una_partida_corta_sin_error_no_tiene_veredicto() {
    let f = con_juego(Duration::from_secs(3), FakeHttp::default());
    let r = juegos::jugar(&f.hop, 1145360, None, &mut |_| {}).unwrap();
    let rep = telemetria::armar(&f.hop, &r.run_id).unwrap();
    assert_eq!(
        rep.veredicto,
        EstadoPrueba::SinPrueba,
        "salió con 0 antes de 90 s"
    );
}

#[test]
fn una_partida_que_se_cierra_con_error_al_iniciar_reporta_rojo() {
    let f = HopFalso::con(
        |p: FakeProc| {
            p.con_procesos(&[(9, r"C:\Program Files (x86)\Steam\steam.exe")])
                .luego(ProcesoFalso::sale(0, Duration::ZERO))
                .luego(ProcesoFalso::sale(0, Duration::ZERO))
                .luego(ProcesoFalso::sale(53, Duration::from_secs(3)))
        },
        FakeHttp::default(),
    )
    .unwrap();
    let base = con_juego(Duration::ZERO, FakeHttp::default());
    // Mismo Steam de ejemplo que `con_juego`, en este Hop.
    stack_falso(&f.hop.home, "wine-1.0+dxvk-2.0").unwrap();
    hop_core::bottles::crear(
        &f.hop,
        "wine-1.0+dxvk-2.0",
        hop_model::bottle::TipoBottle::Steam,
        None,
    )
    .unwrap();
    copiar(&steam::carpeta(&base.hop), &steam::carpeta(&f.hop));
    let r = juegos::jugar(&f.hop, 1145360, None, &mut |_| {}).unwrap();
    let rep = telemetria::armar(&f.hop, &r.run_id).unwrap();
    assert_eq!(rep.veredicto, EstadoPrueba::Rojo);
}

#[test]
fn solo_se_envia_con_la_telemetria_aceptada() {
    let http = FakeHttp::default().con(&format!("{BASE}reportes"), b"\"guardado\"".to_vec());
    let f = con_juego(Duration::from_secs(600), http.clone());
    let r = juegos::jugar(&f.hop, 1145360, Some(Duration::from_secs(120)), &mut |_| {}).unwrap();
    let rep = telemetria::armar(&f.hop, &r.run_id).unwrap();
    assert!(matches!(
        telemetria::enviar_a(&f.hop, BASE, &rep),
        Err(telemetria::ErrorTelemetria::NoAceptada)
    ));
    assert!(
        http.enviados().is_empty(),
        "nada sale de la Mac sin aceptar"
    );
    ajustes::fijar(&f.hop, "telemetria", "true").unwrap();
    telemetria::enviar_a(&f.hop, BASE, &rep).unwrap();
    let (url, cuerpo) = &http.enviados()[0];
    assert_eq!(url, &format!("{BASE}reportes"));
    assert_eq!(
        serde_json::from_slice::<hop_model::telemetria::Reporte>(cuerpo).unwrap(),
        rep
    );
}

#[test]
fn una_corrida_que_no_es_partida_no_tiene_reporte() {
    let f = HopFalso::new().unwrap();
    assert!(telemetria::armar(&f.hop, "run-0-1").is_err());
}

#[test]
fn el_mapa_de_telemetria_alimenta_el_veredicto_como_l6() {
    let stack = hop_core::stacks::por_defecto().unwrap();
    let mapa = format!(
        r#"{{"filas":[{{"appid":1145360,"stack_id":"{stack}","reportes":4,"verdes":4,"rojos":0,"fps_p50":45.0}},{{"appid":367520,"stack_id":"{stack}","reportes":2,"verdes":2,"rojos":0,"fps_p50":90.0}}]}}"#
    );
    let http = FakeHttp::default().con(&format!("{BASE}mapa"), mapa.into_bytes());
    let f = con_juego(Duration::ZERO, http);
    let m = telemetria::traer_de(&f.hop, BASE).unwrap();
    assert_eq!(m.filas.len(), 2);
    let l6 = telemetria::l6(&f.hop);
    assert_eq!(l6.len(), 1, "con menos de 3 reportes no cuenta");
    let b = library::listar(&f.hop).unwrap();
    let hades = b.juegos.iter().find(|j| j.appid == 1145360).unwrap();
    assert_eq!(
        hades.veredicto,
        Some(VeredictoJuego::Jugable),
        "45 FPS de los usuarios"
    );
}
