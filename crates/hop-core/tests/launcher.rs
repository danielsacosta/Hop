//! Launcher (6.1, 7.2, 8.6) con procesos falsos: códigos, timeout, duración, métricas, log de
//! Wine, bottle efímero y captura.
#![allow(clippy::unwrap_used, clippy::expect_used)] // pruebas: un fallo es un pánico con mensaje

use std::path::PathBuf;
use std::time::Duration;

use hop_core::launcher::{self, Destino, ErrorRun, Lanzamiento};
use hop_core::ports::VentanaSistema;
use hop_core::{bottles, capture};
use hop_model::Codigo;
use hop_model::bottle::TipoBottle;
use hop_model::run::FinRun;
use hop_testing::{FakeCapture, FakeHttp, FakeProc, HopFalso, ProcesoFalso, stack_falso};

const STACK: &str = "wine-1.0+dxvk-2.0";

fn exe(f: &HopFalso) -> PathBuf {
    let p = f.hop.home.root().join("juego/juego.exe");
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, b"MZ").unwrap();
    p
}

/// Bottle creado (2 procesos: wineboot y wineserver -w) y luego el guion de la prueba.
fn preparar(juego: ProcesoFalso) -> (HopFalso, PathBuf) {
    let f = HopFalso::con(
        |p: FakeProc| {
            p.luego(ProcesoFalso::sale(0, Duration::ZERO))
                .luego(ProcesoFalso::sale(0, Duration::ZERO))
                .luego(juego)
        },
        FakeHttp::default(),
    )
    .unwrap();
    stack_falso(&f.hop.home, STACK).unwrap();
    bottles::crear(&f.hop, STACK, TipoBottle::Game, Some("game-1")).unwrap();
    let e = exe(&f);
    (f, e)
}

fn lanzamiento(exe: PathBuf, duracion: Option<u64>, timeout: u64) -> Lanzamiento {
    Lanzamiento {
        exe,
        args: vec!["-x".into()],
        destino: Destino::Bottle("game-1".into()),
        duracion: duracion.map(Duration::from_secs),
        timeout: Duration::from_secs(timeout),
        env: [("DXVK_HUD".to_string(), "fps".to_string())].into(),
    }
}

#[test]
fn una_salida_con_0_es_ok_y_deja_muestras_y_run_json() {
    let (f, e) = preparar(ProcesoFalso::sale(0, Duration::from_secs(3)).usa(2048, 55.0));
    let r = launcher::correr(&f.hop, &lanzamiento(e.clone(), None, 120)).unwrap();
    assert_eq!(
        (r.estado, r.exit_code, launcher::codigo(&r)),
        (FinRun::Salio, Some(0), Codigo::Ok)
    );
    assert_eq!(r.muestras.len(), 3);
    assert_eq!((r.muestras[0].rss_kb, r.muestras[0].cpu), (2048, 55.0));
    assert_eq!(launcher::leer(&f.hop, &r.run_id).unwrap(), r);
    let c = f.proc.lanzados()[2].clone();
    assert_eq!(
        c.args,
        vec![
            std::fs::canonicalize(&e).unwrap().display().to_string(),
            "-x".into()
        ]
    );
    assert_eq!(c.env["WINEDEBUG"], "-all,err+all");
    assert_eq!(c.env["DXVK_HUD"], "fps");
    assert_eq!(
        c.cwd,
        std::fs::canonicalize(&e)
            .unwrap()
            .parent()
            .map(PathBuf::from)
    );
    assert!(r.run_id.starts_with("run-1796040000-"));
}

#[test]
fn un_codigo_distinto_de_0_es_el_20() {
    let (f, e) = preparar(ProcesoFalso::sale(5, Duration::from_secs(1)));
    let r = launcher::correr(&f.hop, &lanzamiento(e, None, 120)).unwrap();
    assert_eq!(
        (r.exit_code, launcher::codigo(&r)),
        (Some(5), Codigo::Juego)
    );
}

#[test]
fn colgado_se_mata_al_timeout_y_es_el_30() {
    let (f, e) = preparar(ProcesoFalso::colgado());
    let r = launcher::correr(&f.hop, &lanzamiento(e, None, 30)).unwrap();
    assert_eq!(
        (r.estado, launcher::codigo(&r)),
        (FinRun::Timeout, Codigo::Timeout)
    );
    assert_eq!(f.proc.matados(), vec![1003]);
    assert!(f.reloj.elapsed_secs() >= 30);
}

#[test]
fn vivo_al_cumplir_la_duracion_es_lo_esperado_en_un_juego() {
    let (f, e) = preparar(ProcesoFalso::colgado());
    let r = launcher::correr(&f.hop, &lanzamiento(e, Some(90), 30)).unwrap();
    assert_eq!(
        (r.estado, launcher::codigo(&r)),
        (FinRun::VivoAlFinal, Codigo::Ok)
    );
    assert_eq!(r.muestras.len(), 90);
}

#[test]
fn guarda_las_lineas_err_de_wine() {
    let (f, e) = preparar(ProcesoFalso::sale(0, Duration::ZERO).con_stderr(
        "0024:err:module:import_dll Library d3dx9_43.dll not found\nnada\n0024:err:d3d:x\n",
    ));
    let r = launcher::correr(&f.hop, &lanzamiento(e, None, 120)).unwrap();
    assert_eq!(r.errores.len(), 2);
    assert!(r.errores[0].contains("d3dx9_43.dll"));
}

#[test]
fn al_terminar_cierra_wineserver_del_bottle() {
    let (f, e) = preparar(ProcesoFalso::sale(0, Duration::ZERO));
    launcher::correr(&f.hop, &lanzamiento(e, None, 120)).unwrap();
    let ultimo = f.proc.lanzados().last().cloned().unwrap();
    assert!(ultimo.program.ends_with("wineserver") && ultimo.args == ["-k"]);
}

#[test]
fn con_stack_efimero_crea_un_bottle_de_sonda_y_lo_borra() {
    let f = HopFalso::new().unwrap();
    stack_falso(&f.hop.home, STACK).unwrap();
    let e = exe(&f);
    let l = Lanzamiento {
        destino: Destino::StackEfimero(STACK.into()),
        ..lanzamiento(e, None, 120)
    };
    let r = launcher::correr(&f.hop, &l).unwrap();
    assert_eq!(r.bottle_id, "probe-1");
    assert!(!bottles::carpeta(&f.hop, "probe-1").exists());
}

#[test]
fn un_exe_que_no_existe_es_error() {
    let f = HopFalso::new().unwrap();
    let l = lanzamiento(PathBuf::from("/no/existe.exe"), None, 1);
    assert!(matches!(
        launcher::correr(&f.hop, &l),
        Err(ErrorRun::NoExiste(_))
    ));
}

#[test]
fn forzar_cierre_marca_la_corrida() {
    let (f, e) = preparar(ProcesoFalso::sale(0, Duration::ZERO));
    let mut r = launcher::correr(&f.hop, &lanzamiento(e, None, 120)).unwrap();
    r.estado = FinRun::Corriendo;
    launcher::guardar(&f.hop, &r).unwrap();
    assert_eq!(
        launcher::forzar_cierre(&f.hop, &r.run_id).unwrap().estado,
        FinRun::Forzado
    );
}

#[test]
fn las_duraciones_del_cli() {
    assert_eq!(
        launcher::parsear_duracion("90s"),
        Some(Duration::from_secs(90))
    );
    assert_eq!(
        launcher::parsear_duracion("2m"),
        Some(Duration::from_secs(120))
    );
    assert_eq!(
        launcher::parsear_duracion("45"),
        Some(Duration::from_secs(45))
    );
    assert_eq!(launcher::parsear_duracion("x"), None);
}

fn png_rgba(w: u32, h: u32, f: impl Fn(u32, u32) -> [u8; 4]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut wr = enc.write_header().unwrap();
    let mut datos = Vec::new();
    for y in 0..h {
        for x in 0..w {
            datos.extend_from_slice(&f(x, y));
        }
    }
    wr.write_image_data(&datos).unwrap();
    drop(wr);
    out
}

#[test]
fn capturar_guarda_el_png_y_calcula_la_entropia() {
    let png = png_rgba(64, 64, |x, y| {
        let g = ((x * 4 + y) % 256) as u8;
        [g, g, g, 255]
    });
    let captura = FakeCapture {
        ventanas: vec![
            VentanaSistema {
                id: 7,
                pid: 999,
                titulo: "Finder".into(),
                propietario: "Finder".into(),
            },
            VentanaSistema {
                id: 42,
                pid: 1003,
                titulo: "Juego".into(),
                propietario: "wine".into(),
            },
        ],
        png,
    };
    let f = HopFalso::con_captura(
        |p| {
            p.luego(ProcesoFalso::sale(0, Duration::ZERO))
                .luego(ProcesoFalso::sale(0, Duration::ZERO))
                .luego(ProcesoFalso::sale(0, Duration::ZERO))
        },
        FakeHttp::default(),
        captura,
    )
    .unwrap();
    stack_falso(&f.hop.home, STACK).unwrap();
    bottles::crear(&f.hop, STACK, TipoBottle::Game, Some("game-1")).unwrap();
    let e = exe(&f);
    let r = launcher::correr(&f.hop, &lanzamiento(e, None, 120)).unwrap();
    let c = capture::capturar(&f.hop, &r.run_id).unwrap();
    assert!(c.entropia > 3.0, "entropía {}", c.entropia);
    assert_eq!(c.ventanas.len(), 1);
    assert_eq!(c.ventanas[0].titulo, "Juego");
    assert!(PathBuf::from(&c.png).exists());
    assert_eq!(
        launcher::leer(&f.hop, &r.run_id).unwrap().capturas,
        vec![c.png]
    );
}

#[test]
fn una_pantalla_negra_tiene_entropia_0() {
    let png = png_rgba(32, 32, |_, _| [0, 0, 0, 255]);
    assert_eq!(
        hop_oracle::entropia_rgba(&capture::rgba(&png).unwrap()),
        0.0
    );
}

#[test]
fn una_ruta_relativa_se_pasa_absoluta_a_wine() {
    let (f, e) = preparar(ProcesoFalso::sale(0, Duration::ZERO));
    let cwd = std::env::current_dir().unwrap();
    let rel = pathdiff(&e, &cwd);
    let r = launcher::correr(&f.hop, &lanzamiento(rel, None, 120)).unwrap();
    let arg = &f.proc.lanzados()[2].args[0];
    assert!(PathBuf::from(arg).is_absolute(), "{arg}");
    assert_eq!(PathBuf::from(&r.exe), std::fs::canonicalize(&e).unwrap());
}

/// Ruta de `p` relativa a `base` (con `..`).
fn pathdiff(p: &std::path::Path, base: &std::path::Path) -> PathBuf {
    let p = std::fs::canonicalize(p).unwrap();
    let base = std::fs::canonicalize(base).unwrap();
    let comunes = p
        .components()
        .zip(base.components())
        .take_while(|(a, b)| a == b)
        .count();
    let mut r = PathBuf::new();
    for _ in base.components().skip(comunes) {
        r.push("..");
    }
    for c in p.components().skip(comunes) {
        r.push(c);
    }
    r
}

// P4: los FPS de un juego salen del último reporte de MoltenVK en el log de Wine.
#[test]
fn fps_del_ultimo_reporte_de_moltenvk() {
    let log = "[mvk-info] Performance statistics reporting every: 120 frames, avg FPS: 230.42, elapsed time: 1514.688 seconds:\n\
               [mvk-info]   Frame interval   avg: 4.340 ms\n\
               [mvk-info] Performance statistics reporting every: 120 frames, avg FPS: 59.9, elapsed time: 1515.161 seconds:\n";
    assert_eq!(hop_core::launcher::fps_de_texto(log), Some(59.9));
    assert_eq!(
        hop_core::launcher::fps_de_texto("err:module:import_dll\n"),
        None
    );
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("wine.log");
    std::fs::write(&p, format!("{}{log}", "x".repeat(40_000))).unwrap();
    assert_eq!(hop_core::launcher::fps_del_log(&p), Some(59.9));
    assert_eq!(
        hop_core::launcher::fps_del_log(&dir.path().join("no")),
        None
    );
}
