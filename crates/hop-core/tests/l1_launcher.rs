//! L1 del launcher (spec 10.2, 13.4) contra Wine real: exit code, log, timeout (30) y limpieza.
//! Se salta sin `HOP_L1_STACK`.
#![allow(clippy::unwrap_used, clippy::expect_used)] // pruebas: un fallo es un pánico con mensaje

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use hop_core::Hop;
use hop_core::launcher::{self, Destino, Lanzamiento};
use hop_core::ports::{Home, SinCaptura, SinRed, SystemClock, SystemProc};
use hop_model::Codigo;
use hop_model::run::FinRun;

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
        .unwrap();
    std::os::unix::fs::symlink(stacks.canonicalize().unwrap(), dir.path().join("stacks")).unwrap();
    let hop = Hop {
        home: Home::new(dir.path()),
        clock: Arc::new(SystemClock::default()),
        proc: Arc::new(SystemProc),
        http: Arc::new(SinRed),
        capture: Arc::new(SinCaptura),
    };
    Some((dir, hop, stack))
}

fn procesos_de(prefijo_raiz: &std::path::Path) -> usize {
    let o = std::process::Command::new("/bin/ps")
        .args(["-axo", "command"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&o.stdout)
        .lines()
        .filter(|l| l.contains(&prefijo_raiz.display().to_string()))
        .count()
}

#[test]
fn l1_run_da_el_codigo_del_juego_el_log_el_timeout_y_limpia() {
    let Some((dir, hop, stack)) = preparar() else {
        return;
    };
    let exe = hop_testing::fixtures().join("exe/console/consola64.exe");
    let l = |args: &[&str], timeout: u64| Lanzamiento {
        exe: exe.clone(),
        args: args.iter().map(|s| s.to_string()).collect(),
        destino: Destino::StackEfimero(stack.clone()),
        duracion: None,
        timeout: Duration::from_secs(timeout),
        env: Default::default(),
    };

    let r = launcher::correr(&hop, &l(&["7"], 120)).unwrap();
    assert_eq!(
        (r.estado, r.exit_code, launcher::codigo(&r)),
        (FinRun::Salio, Some(7), Codigo::Juego)
    );
    assert_eq!(
        std::fs::read_to_string(&r.log).unwrap().trim(),
        "hola desde hop"
    );

    let r = launcher::correr(&hop, &l(&["0"], 120)).unwrap();
    assert_eq!(launcher::codigo(&r), Codigo::Ok);

    let r = launcher::correr(&hop, &l(&["colgar"], 5)).unwrap();
    assert_eq!(
        (r.estado, launcher::codigo(&r)),
        (FinRun::Timeout, Codigo::Timeout)
    );
    assert!(!r.muestras.is_empty(), "muestras de memoria y CPU");
    assert!(r.muestras.iter().all(|m| m.rss_kb > 0));

    // Limpieza: el bottle efímero se borró y no queda ningún proceso de Wine con este HOP_HOME.
    assert!(!hop.home.bottles().join(&r.bottle_id).exists());
    std::thread::sleep(Duration::from_secs(1));
    assert_eq!(procesos_de(dir.path()), 0, "quedaron procesos de Wine");
}
