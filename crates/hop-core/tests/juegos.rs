//! Jugar (RF-20 a RF-24, P1: un solo bottle de Steam) con Steam de ejemplo y procesos falsos.
#![allow(clippy::unwrap_used, clippy::expect_used)] // pruebas: un fallo es un pánico con mensaje

use std::path::Path;
use std::time::Duration;

use hop_core::{juegos, state, steam};
use hop_model::run::FinRun;
use hop_testing::{FakeHttp, FakeProc, HopFalso, ProcesoFalso, stack_falso};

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

/// Steam de ejemplo con Hades instalado (su carpeta con el exe del corpus que se le pida).
fn con_juego(corpus: &str, guion: impl FnOnce(FakeProc) -> FakeProc) -> HopFalso {
    let f = HopFalso::con(
        |p| guion(p.con_procesos(&[(9, r"C:\Program Files (x86)\Steam\steam.exe")])),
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
        &hop_testing::fixtures().join("exe/corpus").join(corpus),
        &dir,
    );
    std::fs::rename(dir.join("juego.exe"), dir.join("Hades.exe")).unwrap();
    std::fs::write(dir.join("UnityCrashHandler64.exe"), b"MZ").unwrap();
    f
}

/// Los dos primeros procesos son el wineboot y el wineserver del bottle `steam`.
fn juego(p: ProcesoFalso) -> impl FnOnce(FakeProc) -> FakeProc {
    move |f| {
        f.luego(ProcesoFalso::sale(0, Duration::ZERO))
            .luego(ProcesoFalso::sale(0, Duration::ZERO))
            .luego(p)
    }
}

#[test]
fn jugar_lanza_el_exe_en_el_bottle_de_steam_y_registra_la_sesion() {
    let f = con_juego(
        "unity-d3d11",
        juego(ProcesoFalso::sale(0, Duration::from_secs(600))),
    );
    let mut avisado = None;
    let r = juegos::jugar(&f.hop, 1145360, None, &mut |r| {
        avisado = Some(r.run_id.clone())
    })
    .unwrap();
    assert_eq!(avisado.as_deref(), Some(r.run_id.as_str()));
    assert_eq!(
        (r.estado, r.exit_code, r.bottle_id.as_str()),
        (FinRun::Salio, Some(0), "steam")
    );
    assert!(
        r.exe.ends_with("Hades/Hades.exe"),
        "el exe principal, no el crash handler"
    );
    let c = f.proc.lanzados()[2].clone();
    assert!(
        !c.env.contains_key("DXVK_HUD"),
        "show_fps está apagado por defecto"
    );
    assert_eq!(c.env["ROSETTA_ADVERTISE_AVX"], "1");
    assert!(
        !f.proc.lanzados().iter().any(|c| c.args == ["-k"]),
        "no cierra el wineserver de Steam"
    );
    let db = state::abrir(&f.hop).unwrap();
    assert_eq!(state::uso(&db, 1145360).unwrap().0, 10);
    assert_eq!(
        juegos::ultima_corrida(&f.hop, 1145360)
            .unwrap()
            .map(|r| r.run_id),
        Some(r.run_id)
    );
    assert!(
        steam::carpeta(&f.hop)
            .join("steamapps/common/Hades/steam_appid.txt")
            .exists()
    );
}

#[test]
fn un_juego_con_anticheat_de_kernel_no_se_lanza() {
    let f = con_juego("battleye-d3d11", |p| p);
    let e = juegos::jugar(&f.hop, 1145360, None, &mut |_| {}).unwrap_err();
    assert!(
        matches!(e, juegos::ErrorJuego::NoCompatible(ref b) if b == &["drm.battleye".to_string()])
    );
    assert_eq!(
        f.proc.lanzados().len(),
        2,
        "solo el bottle de Steam, ningún juego"
    );
}

#[test]
fn un_juego_no_instalado_es_error() {
    let f = con_juego("unity-d3d11", |p| p);
    assert!(matches!(
        juegos::jugar(&f.hop, 620, None, &mut |_| {}),
        Err(juegos::ErrorJuego::NoInstalado(620))
    ));
}

#[test]
fn se_cerro_al_iniciar_si_falla_antes_de_60_s() {
    let f = con_juego(
        "unity-d3d11",
        juego(ProcesoFalso::sale(3, Duration::from_secs(5))),
    );
    let r = juegos::jugar(&f.hop, 1145360, None, &mut |_| {}).unwrap();
    assert!(juegos::cerro_al_iniciar(&r));
    let f = con_juego(
        "unity-d3d11",
        juego(ProcesoFalso::sale(3, Duration::from_secs(120))),
    );
    assert!(!juegos::cerro_al_iniciar(
        &juegos::jugar(&f.hop, 1145360, None, &mut |_| {}).unwrap()
    ));
}

#[test]
fn las_opciones_de_v4_se_vuelven_entorno() {
    let f = HopFalso::new().unwrap();
    let mut p = hop_core::profiles::resolver(&f.hop, &Default::default(), 1).unwrap();
    assert!(!juegos::entorno(&p).contains_key("DXVK_HUD"));
    p.show_fps = true;
    p.performance_mode = true;
    p.vsync = false;
    p.dll_overrides.insert("d3d11".into(), "native".into());
    let e = juegos::entorno(&p);
    assert_eq!(e["DXVK_HUD"], "fps");
    assert_eq!(e["WINEMSYNC"], "1");
    assert_eq!(e["DXVK_CONFIG"], "dxgi.syncInterval = 0");
    assert_eq!(e["WINEDLLOVERRIDES"], "mscoree,mshtml=;d3d11=n,b");
}

// P4: con DXVK, MoltenVK reporta los FPS al log; con otro traductor no se pide.
#[test]
fn con_dxvk_el_entorno_pide_el_reporte_de_fps_de_moltenvk() {
    let f = HopFalso::new().unwrap();
    let mut p = hop_core::profiles::resolver(&f.hop, &Default::default(), 1).unwrap();
    p.translator = hop_model::stack::Traductor::Dxvk;
    let e = juegos::entorno(&p);
    assert_eq!(e["MVK_CONFIG_PERFORMANCE_TRACKING"], "1");
    assert_eq!(e["MVK_CONFIG_PERFORMANCE_LOGGING_FRAME_COUNT"], "120");
    p.translator = hop_model::stack::Traductor::D3dmetal;
    assert!(!juegos::entorno(&p).contains_key("MVK_CONFIG_PERFORMANCE_TRACKING"));
}

#[test]
fn restablecer_entorno_borra_cache_y_capa_de_usuario_pero_no_partidas() {
    let f = con_juego("unity-d3d11", |p| p);
    hop_core::profiles::fijar(&f.hop, 1145360, "vsync", "false").unwrap();
    let dir = steam::carpeta(&f.hop).join("steamapps/common/Hades");
    std::fs::write(dir.join("Hades.dxvk-cache"), b"x").unwrap();
    std::fs::write(dir.join("partida.sav"), b"x").unwrap();
    let borrados = juegos::restablecer_entorno(&f.hop, 1145360).unwrap();
    assert_eq!(borrados.len(), 1);
    assert!(dir.join("partida.sav").exists());
    assert!(!f.hop.home.profiles().join("user/1145360.toml").exists());
}

// Pedido del usuario: cada partida deja su diagnóstico para corregir lo que falle.
#[test]
fn cada_partida_deja_su_diagnostico_con_la_causa() {
    let log = "0024:err:module:import_dll Library MSVCP140.dll (which is needed by L\"C:\\\\Hades.exe\") not found\n";
    let f = con_juego(
        "unity-d3d11",
        juego(ProcesoFalso::sale(53, Duration::from_secs(3)).con_stderr(log)),
    );
    let r = juegos::jugar(&f.hop, 1145360, None, &mut |_| {}).unwrap();
    let d = juegos::diagnostico(&f.hop, &r.run_id).expect("diagnostico.json");
    assert_eq!((d.appid, d.run_id.as_str()), (1145360, r.run_id.as_str()));
    assert_eq!(d.entorno["WINEDEBUG"], juegos::WINEDEBUG_JUEGO);
    assert!(d.steam_corriendo);
    assert_eq!(
        d.scan.as_ref().map(|s| s.arquitectura.as_str()),
        Some("x86_64")
    );
    assert_eq!(d.logs[0], r.wine_log);
    let fin = d.fin.expect("fin");
    assert!(fin.cerro_al_iniciar);
    assert_eq!(fin.exit_code, Some(53));
    assert_eq!(fin.dll_faltantes, ["MSVCP140.dll"]);
    let c = &f.proc.lanzados()[2];
    assert_eq!(c.env["WINEDEBUG"], juegos::WINEDEBUG_JUEGO);
    let texto = juegos::registro(&f.hop, &r);
    assert!(texto.contains("DLL que faltaron: MSVCP140.dll"), "{texto}");
    assert!(texto.contains("cerró al iniciar: true"), "{texto}");
    assert_eq!(juegos::ultima_partida(&f.hop), Some(r.run_id.clone()));
}
