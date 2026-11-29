//! L1 (spec 10.2, 13.4) contra Wine real: crear un bottle, correr el exe de consola en 64 y 32 bits,
//! leer su salida y su código, restablecer conservando una partida y borrar. Se salta sin
//! `HOP_L1_STACK`. Toma el stack de `HOP_L1_STACKS` (por defecto `hop-home-dev/stacks`).
#![allow(clippy::unwrap_used, clippy::expect_used)] // pruebas: un fallo es un pánico con mensaje

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use hop_core::Hop;
use hop_core::bottles;
use hop_core::ports::{Home, SinCaptura, SinRed, SystemClock, SystemProc};
use hop_core::wine::{self, Fin};
use hop_model::bottle::TipoBottle;

fn preparar() -> Option<(tempfile::TempDir, Hop, String)> {
    let Ok(stack) = std::env::var("HOP_L1_STACK") else {
        eprintln!("L1 saltada: define HOP_L1_STACK con un stack instalado");
        return None;
    };
    let stacks = std::env::var("HOP_L1_STACKS")
        .map(PathBuf::from)
        .unwrap_or_else(|_| hop_testing::fixtures().join("../hop-home-dev/stacks"));
    let dir = tempfile::Builder::new()
        .prefix("hop-home-l1-")
        .tempdir()
        .expect("temporal");
    std::os::unix::fs::symlink(
        stacks.canonicalize().expect("stacks"),
        dir.path().join("stacks"),
    )
    .expect("enlace");
    let hop = Hop {
        home: Home::new(dir.path()),
        clock: Arc::new(SystemClock::default()),
        proc: Arc::new(SystemProc),
        http: Arc::new(SinRed),
        capture: Arc::new(SinCaptura),
    };
    Some((dir, hop, stack))
}

#[test]
fn l1_bottle_corre_el_exe_de_consola_y_reset_conserva_la_partida() {
    let Some((_dir, hop, stack_id)) = preparar() else {
        return;
    };
    let b = bottles::crear(&hop, &stack_id, TipoBottle::Probe, None).expect("crear");
    let stack = bottles::stack_de(&hop, &b).expect("stack");
    let log = hop.home.runs().join("l1/stdout.log");
    let partida = PathBuf::from(&b.drive_c).join("users/Public/Saved Games/hop/1.sav");
    std::fs::create_dir_all(partida.parent().expect("carpeta")).expect("carpeta de partidas");

    for (exe, codigo) in [("consola64.exe", 7), ("consola32.exe", 0)] {
        let ruta = hop_testing::fixtures().join("exe/console").join(exe);
        let mut c = wine::comando(
            wine::wine(&hop, &stack),
            PathBuf::from(&b.prefijo).as_path(),
            &[
                &ruta.display().to_string(),
                &codigo.to_string(),
                "C:\\users\\Public\\Saved Games\\hop\\1.sav",
            ],
        );
        c.stdout = Some(log.clone());
        assert_eq!(
            wine::correr(&hop, &c, Duration::from_secs(60)).expect("correr"),
            Fin::Salio(codigo),
            "{exe}"
        );
        assert_eq!(
            std::fs::read_to_string(&log).expect("log").trim(),
            "hola desde hop",
            "{exe}"
        );
    }

    assert!(partida.exists(), "el exe escribió la partida");
    let r = bottles::restablecer(&hop, &b.bottle_id).expect("reset");
    assert_eq!(r.version, 2);
    assert_eq!(
        std::fs::read_to_string(&partida).expect("partida"),
        "partida",
        "RNF-09"
    );
    bottles::borrar(&hop, &b.bottle_id).expect("borrar");
    assert!(!bottles::carpeta(&hop, &b.bottle_id).exists());
}
