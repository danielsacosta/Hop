//! Bottles (8.2) con procesos falsos: crear, timeout, clonar, restablecer conservando partidas y borrar.
#![allow(clippy::unwrap_used, clippy::expect_used)] // pruebas: un fallo es un pánico con mensaje

use std::path::PathBuf;
use std::time::Duration;

use hop_core::bottles::{self, ErrorBottle};
use hop_model::bottle::TipoBottle;
use hop_testing::{FakeHttp, HopFalso, ProcesoFalso, stack_falso};

const STACK: &str = "wine-1.0+dxvk-2.0";

fn con_stack(guion: impl FnOnce(hop_testing::FakeProc) -> hop_testing::FakeProc) -> HopFalso {
    let f = HopFalso::con(guion, FakeHttp::default()).unwrap();
    stack_falso(&f.hop.home, STACK).unwrap();
    f
}

#[test]
fn crear_lanza_wineboot_en_su_prefijo_y_guarda_el_manifiesto() {
    let f = con_stack(|p| p);
    let b = bottles::crear(&f.hop, STACK, TipoBottle::Probe, None).unwrap();
    assert_eq!((b.bottle_id.as_str(), b.version), ("probe-1", 1));
    let wb = &f.proc.lanzados()[0];
    assert!(
        wb.program
            .ends_with("stacks/wine-1.0+dxvk-2.0/wine/bin/wine")
    );
    assert_eq!(wb.args, vec!["wineboot", "-i"]);
    assert_eq!(wb.env["WINEPREFIX"], b.prefijo);
    assert_eq!(wb.env["WINEDEBUG"], "-all");
    assert_eq!(wb.env["ROSETTA_ADVERTISE_AVX"], "1");
    // pedido del usuario: wineboot instala Mono y Gecko (los trae el Wine del stack); sin ellos no
    // corren los instaladores .NET de los launchers, como el de la EA app.
    assert!(!wb.env.contains_key("WINEDLLOVERRIDES"), "{:?}", wb.env);
    assert_eq!(bottles::leer(&f.hop, "probe-1").unwrap(), b);
    let otro = bottles::crear(&f.hop, STACK, TipoBottle::Probe, None).unwrap();
    assert_eq!(otro.bottle_id, "probe-2");
}

#[test]
fn el_bottle_de_steam_vive_en_la_carpeta_steam() {
    let f = con_stack(|p| p);
    let b = bottles::crear(&f.hop, STACK, TipoBottle::Steam, None).unwrap();
    assert_eq!(b.bottle_id, "steam");
    assert_eq!(PathBuf::from(&b.prefijo), f.hop.home.steam().join("prefix"));
}

#[test]
fn sin_stack_instalado_no_crea_nada() {
    let f = HopFalso::new().unwrap();
    let e = bottles::crear(&f.hop, STACK, TipoBottle::Probe, None).unwrap_err();
    assert!(matches!(e, ErrorBottle::StackNoInstalado(_)));
}

#[test]
fn si_wineboot_falla_no_queda_carpeta() {
    let f = con_stack(|p| p.luego(ProcesoFalso::sale(1, Duration::from_secs(2))));
    let e = bottles::crear(&f.hop, STACK, TipoBottle::Probe, None).unwrap_err();
    assert!(matches!(e, ErrorBottle::Wineboot(1)));
    assert!(!bottles::carpeta(&f.hop, "probe-1").exists());
}

#[test]
fn wineboot_colgado_se_mata_a_los_180_s() {
    let f = con_stack(|p| p.luego(ProcesoFalso::colgado()));
    let e = bottles::crear(&f.hop, STACK, TipoBottle::Probe, None).unwrap_err();
    assert!(matches!(e, ErrorBottle::Timeout));
    assert_eq!(f.proc.matados().len(), 1);
    assert!(f.reloj.elapsed_secs() >= 180);
}

#[test]
fn restablecer_conserva_las_partidas_y_sube_la_version() {
    let f = con_stack(|p| p);
    let mut b = bottles::crear(&f.hop, STACK, TipoBottle::Game, None).unwrap();
    b.partidas = vec!["%APPDATA%/Supergiant Games/Hades".into()];
    std::fs::write(
        bottles::carpeta(&f.hop, &b.bottle_id).join("bottle.toml"),
        toml::to_string(&b).unwrap(),
    )
    .unwrap();
    let drive_c = PathBuf::from(&b.drive_c);
    let escribir = |rel: &str| {
        let p = drive_c.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, rel).unwrap();
    };
    escribir("users/yo/Saved Games/Juego/1.sav");
    escribir("users/yo/Documents/My Games/Otro/2.sav");
    escribir("users/yo/AppData/Roaming/Supergiant Games/Hades/Profile1.sav");
    escribir("windows/system32/basura.dll");

    let r = bottles::restablecer(&f.hop, &b.bottle_id).unwrap();
    assert_eq!(r.version, 2);
    for rel in [
        "users/yo/Saved Games/Juego/1.sav",
        "users/yo/Documents/My Games/Otro/2.sav",
        "users/yo/AppData/Roaming/Supergiant Games/Hades/Profile1.sav",
    ] {
        assert_eq!(
            std::fs::read_to_string(drive_c.join(rel)).unwrap(),
            rel,
            "RNF-09: {rel}"
        );
    }
    assert!(!drive_c.join("windows/system32/basura.dll").exists());
    assert!(
        !bottles::carpeta(&f.hop, &b.bottle_id)
            .join("partidas-respaldo")
            .exists()
    );
}

#[test]
fn clonar_usa_una_copia_apfs_con_id_nuevo() {
    let f = con_stack(|p| p);
    let b = bottles::crear(&f.hop, STACK, TipoBottle::Game, None).unwrap();
    std::fs::create_dir_all(bottles::carpeta(&f.hop, "game-2")).unwrap();
    let r = bottles::clonar(&f.hop, &b.bottle_id, Some("game-2"));
    assert!(matches!(r, Err(ErrorBottle::YaExiste(_))));
    std::fs::remove_dir_all(bottles::carpeta(&f.hop, "game-2")).unwrap();
    let c = bottles::clonar(&f.hop, &b.bottle_id, None).unwrap();
    assert_eq!(c.bottle_id, "game-2");
    let cp = f
        .proc
        .lanzados()
        .into_iter()
        .find(|c| c.program == std::path::Path::new("/bin/cp"))
        .unwrap();
    assert_eq!(&cp.args[..2], ["-c", "-R"]);
    assert!(c.prefijo.ends_with("bottles/game-2/prefix"));
    assert_eq!(c.stack_id, b.stack_id);
}

#[test]
fn borrar_cierra_wineserver_y_quita_la_carpeta() {
    let f = con_stack(|p| p);
    let b = bottles::crear(&f.hop, STACK, TipoBottle::Probe, None).unwrap();
    bottles::borrar(&f.hop, &b.bottle_id).unwrap();
    assert!(!bottles::carpeta(&f.hop, &b.bottle_id).exists());
    assert!(
        f.proc
            .lanzados()
            .iter()
            .any(|c| c.program.ends_with("wineserver") && c.args == ["-k"])
    );
    assert!(matches!(
        bottles::leer(&f.hop, &b.bottle_id),
        Err(ErrorBottle::NoExiste(_))
    ));
}

// Pedido del usuario: un bottle cuyo stack salió del catálogo pasa al que lo reemplaza (mismo Wine
// de base y mismo traductor, otro parche) y su prefijo se actualiza con `wineboot -u`.
#[test]
fn un_bottle_con_stack_retirado_pasa_al_que_lo_reemplaza() {
    let f = HopFalso::new().unwrap();
    stack_falso(&f.hop.home, "wine-11.21+dxvk-1.10.3").unwrap();
    stack_falso(&f.hop.home, "wine-11.21-hop2+dxvk-1.10.3").unwrap();
    bottles::crear(&f.hop, "wine-11.21+dxvk-1.10.3", TipoBottle::Steam, None).unwrap();
    let b = bottles::al_stack_vigente(&f.hop, "steam").unwrap();
    assert_eq!(b.stack_id, "wine-11.21-hop2+dxvk-1.10.3");
    assert_eq!(bottles::leer(&f.hop, "steam").unwrap(), b);
    let wb = f
        .proc
        .lanzados()
        .into_iter()
        .rev()
        .find(|c| c.args.first().is_some_and(|a| a == "wineboot"))
        .unwrap();
    assert_eq!(wb.args, vec!["wineboot", "-u"]);
    assert!(
        wb.program
            .ends_with("stacks/wine-11.21-hop2+dxvk-1.10.3/wine/bin/wine")
    );
    // Ya en un stack del catálogo, no vuelve a tocarlo.
    let n = f.proc.lanzados().len();
    assert_eq!(bottles::al_stack_vigente(&f.hop, "steam").unwrap(), b);
    assert_eq!(f.proc.lanzados().len(), n);
}

#[test]
fn un_stack_retirado_sin_reemplazo_deja_el_bottle_igual() {
    let f = con_stack(|p| p);
    let b = bottles::crear(&f.hop, STACK, TipoBottle::Probe, None).unwrap();
    let n = f.proc.lanzados().len();
    assert_eq!(bottles::al_stack_vigente(&f.hop, &b.bottle_id).unwrap(), b);
    assert_eq!(f.proc.lanzados().len(), n);
}
