//! Jugar (RF-20 a RF-24, P1: un solo bottle de Steam) con Steam de ejemplo y procesos falsos.
#![allow(clippy::unwrap_used, clippy::expect_used)] // pruebas: un fallo es un pánico con mensaje

use std::path::Path;
use std::time::Duration;

use hop_core::{juegos, state, steam};
use hop_model::run::FinRun;
use hop_testing::{FakeHttp, FakeProc, HopFalso, stack_falso};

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

/// Hades instalado; Steam lo abre `desde` segundos después y vive `dura` (deja `log`).
fn por_steam(desde: u64, dura: u64, log: &str) -> HopFalso {
    let f = con_juego("unity-d3d11", |p| p);
    f.juego_por_steam(hop_testing::EXE_HADES, desde, dura, log);
    f
}

#[test]
fn jugar_pide_el_juego_a_steam_y_lo_sigue_por_su_carpeta() {
    let f = por_steam(70, 600, "");
    let mut avisado = None;
    let r = juegos::jugar(&f.hop, 1145360, None, &mut |r| {
        avisado = Some(r.run_id.clone())
    })
    .unwrap();
    assert_eq!(avisado.as_deref(), Some(r.run_id.as_str()));
    assert_eq!(
        (r.estado, r.exit_code, r.pid, r.bottle_id.as_str()),
        (FinRun::Salio, None, Some(4242), "steam"),
        "sin código de salida: Steam no lo pasa"
    );
    assert!(
        r.exe.ends_with("Hades/Hades.exe"),
        "el exe principal, no el crash handler"
    );
    assert!(
        !r.muestras.is_empty(),
        "muestrea el proceso que abrió Steam"
    );
    let l = f.proc.lanzados();
    let pedido = l
        .iter()
        .find(|c| {
            c.args
                .last()
                .is_some_and(|a| a == "steam://rungameid/1145360")
        })
        .expect("pide el juego a Steam");
    assert!(pedido.args[0].ends_with("Steam.exe"));
    assert_eq!(
        pedido.env["WINEDEBUG"],
        juegos::WINEDEBUG_JUEGO,
        "el entorno de la partida"
    );
    assert_eq!(pedido.env["ROSETTA_ADVERTISE_AVX"], "1");
    // pedido del usuario: los launchers (EA app y otros) necesitan Mono y Gecko.
    assert!(!pedido.env.contains_key("WINEDLLOVERRIDES"));
    assert!(
        !pedido.env.contains_key("DXVK_HUD"),
        "show_fps está apagado por defecto"
    );
    assert!(
        l.iter()
            .any(|c| c.args.last().is_some_and(|a| a == "-shutdown")),
        "Steam corría sin el entorno de la partida: se reinicia"
    );
    assert!(
        !l.iter().any(|c| c.args == ["-k"]),
        "no cierra el wineserver de Steam"
    );
    let db = state::abrir(&f.hop).unwrap();
    assert!(
        state::uso(&db, 1145360).unwrap().0 >= 9,
        "la sesión dura lo que vivió el juego"
    );
    assert_eq!(
        juegos::ultima_corrida(&f.hop, 1145360)
            .unwrap()
            .map(|r| r.run_id),
        Some(r.run_id)
    );
}

#[test]
fn con_el_mismo_entorno_no_reinicia_steam() {
    let f = por_steam(70, 120, "");
    juegos::jugar(&f.hop, 1145360, None, &mut |_| {}).unwrap();
    let t = f.hop.clock.elapsed();
    let _ = f.proc.clone().con_proceso_entre(
        4243,
        hop_testing::EXE_HADES,
        t + Duration::from_secs(5),
        t + Duration::from_secs(125),
    );
    juegos::jugar(&f.hop, 1145360, None, &mut |_| {}).unwrap();
    let cierres = f
        .proc
        .lanzados()
        .iter()
        .filter(|c| c.args.last().is_some_and(|a| a == "-shutdown"))
        .count();
    assert_eq!(cierres, 1, "la segunda vez Steam ya tiene el entorno");
}

#[test]
fn si_steam_no_abre_el_juego_el_diagnostico_dice_por_que() {
    let f = por_steam(70, 0, "");
    let _ = f.proc.clone().con_proceso_entre(
        700,
        r"C:\Program Files\Electronic Arts\EA Desktop\EA Desktop\EADesktop.exe",
        Duration::ZERO,
        Duration::from_secs(100_000),
    );
    let r = juegos::jugar(&f.hop, 1145360, None, &mut |_| {}).unwrap();
    assert_eq!(r.estado, FinRun::Timeout);
    let fin = juegos::diagnostico(&f.hop, &r.run_id).unwrap().fin.unwrap();
    assert_eq!(fin.launchers, ["eadesktop.exe"]);
    assert!(
        fin.motivo
            .as_deref()
            .is_some_and(|m| m.contains("Steam no abrió el juego") && m.contains("eadesktop.exe")),
        "{:?}",
        fin.motivo
    );
    assert!(juegos::registro(&f.hop, &r).contains("Launchers: eadesktop.exe"));
}

#[test]
fn forzar_cierre_termina_los_procesos_del_juego() {
    let f = por_steam(0, 100_000, "");
    let r = juegos::jugar(&f.hop, 1145360, None, &mut |r| {
        hop_core::launcher::forzar_cierre(&f.hop, &r.run_id).unwrap();
    })
    .unwrap();
    assert_eq!(r.estado, FinRun::Forzado);
    assert_eq!(
        f.proc.matados(),
        [4242],
        "termina el proceso que abrió Steam"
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
fn se_cerro_al_iniciar_si_termina_antes_de_60_s() {
    // Steam no pasa el código de salida: lo que cuenta es cuánto vivió.
    let f = por_steam(70, 5, "");
    let r = juegos::jugar(&f.hop, 1145360, None, &mut |_| {}).unwrap();
    assert!(juegos::cerro_al_iniciar(&r), "{r:?}");
    let f = por_steam(70, 120, "");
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
    // pedido del usuario: sin apagar Mono ni Gecko, que necesitan los launchers.
    assert_eq!(e["WINEDLLOVERRIDES"], "d3d11=n,b");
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
    let f = por_steam(70, 3, log);
    let r = juegos::jugar(&f.hop, 1145360, None, &mut |_| {}).unwrap();
    let d = juegos::diagnostico(&f.hop, &r.run_id).expect("diagnostico.json");
    assert_eq!((d.appid, d.run_id.as_str()), (1145360, r.run_id.as_str()));
    assert_eq!(d.entorno["WINEDEBUG"], juegos::WINEDEBUG_JUEGO);
    assert!(d.steam_corriendo);
    assert!(d.por_steam);
    assert_eq!(
        d.scan.as_ref().map(|s| s.arquitectura.as_str()),
        Some("x86_64")
    );
    assert_eq!(d.logs[0], r.wine_log);
    let fin = d.fin.expect("fin");
    assert!(fin.cerro_al_iniciar);
    assert_eq!(fin.exit_code, None);
    assert_eq!(
        fin.dll_faltantes,
        ["MSVCP140.dll"],
        "lo que el juego escribió en el log de Steam llega al de la partida"
    );
    assert!(fin.motivo.is_none(), "el juego sí apareció");
    let texto = juegos::registro(&f.hop, &r);
    assert!(texto.contains("DLL que faltaron: MSVCP140.dll"), "{texto}");
    assert!(texto.contains("cerró al iniciar: true"), "{texto}");
    assert!(texto.contains("abierto por Steam: true"), "{texto}");
    assert_eq!(juegos::ultima_partida(&f.hop), Some(r.run_id.clone()));
}
