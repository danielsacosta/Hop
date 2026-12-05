//! L4 (10.4, F17): replay de trazas, comparación con la referencia y rendimiento.
#![allow(clippy::unwrap_used, clippy::expect_used)] // pruebas: un fallo es un pánico con mensaje

use std::time::Duration;

use hop_core::trazas;
use hop_model::prueba::EstadoPrueba;
use hop_testing::{FakeHttp, HopFalso, ProcesoFalso, stack_falso};

const STACK: &str = "wine-11.21-hop2+dxvk-1.10.3";

fn png(color: [u8; 4]) -> Vec<u8> {
    let mut v = Vec::new();
    {
        let mut e = png::Encoder::new(&mut v, 16, 16);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        let mut w = e.write_header().unwrap();
        let datos: Vec<u8> = (0..16 * 16)
            .flat_map(|i| if i % 3 == 0 { color } else { [0, 0, 0, 255] })
            .collect();
        w.write_image_data(&datos).unwrap();
    }
    v
}

/// Un Hop con la traza de la sonda, apitrace «instalado» y un d3dretrace falso que deja la
/// captura 300 y dice sus FPS.
fn preparar(captura: Vec<u8>, fps: &str) -> HopFalso {
    let f = HopFalso::con(
        move |p| {
            p.siempre(
                ProcesoFalso::sale(0, Duration::ZERO)
                    .escribe_en_arg("--snapshot-prefix=", "0000000300.png", captura.clone())
                    .con_stdout(&format!(
                        "Rendered 900 frames in 4 secs, average of {fps} fps\n"
                    )),
            )
        },
        FakeHttp::default(),
    )
    .unwrap();
    stack_falso(&f.hop.home, STACK).unwrap();
    let t = trazas::carpeta_trazas(&f.hop);
    std::fs::create_dir_all(&t).unwrap();
    std::fs::write(t.join("hop-probe-d3d11.trace"), b"traza").unwrap();
    let bin = f
        .hop
        .home
        .root()
        .join("herramientas/apitrace-14.0-x86_64/apitrace-14.0-win64/bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(bin.join("d3dretrace.exe"), b"MZ").unwrap();
    f
}

#[test]
fn lee_los_fps_de_d3dretrace_benchmark() {
    assert_eq!(
        trazas::fps_de_benchmark("Rendered 900 frames in 4.4 secs, average of 202.043 fps\n"),
        Some(202.043)
    );
    assert_eq!(trazas::fps_de_benchmark("error\n"), None);
}

#[test]
fn la_traza_de_la_sonda_esta_en_el_catalogo_con_sus_covers() {
    let p = trazas::pruebas();
    let (_, arch, covers) = p
        .iter()
        .find(|(id, _, _)| id == "traza:hop-probe-d3d11")
        .unwrap();
    assert_eq!(arch, "x86_64");
    assert!(
        covers.contains(&"gfx.d3d11".to_string()) && covers.contains(&"arch.x86_64".to_string())
    );
}

#[test]
fn sin_traza_o_sin_referencia_no_corre_y_lo_dice() {
    let f = HopFalso::new().unwrap();
    let r = trazas::correr(&f.hop, "hop-probe-d3d11", STACK, false).unwrap();
    assert_eq!(r.estado, EstadoPrueba::SinPruebaLocal);
    assert!(
        r.detalle.contains("trazas/hop-probe-d3d11.trace"),
        "{}",
        r.detalle
    );
    let f = preparar(png([255, 0, 0, 255]), "100");
    let r = trazas::correr(&f.hop, "hop-probe-d3d11", STACK, false).unwrap();
    assert_eq!(r.estado, EstadoPrueba::SinPruebaLocal);
    assert!(r.detalle.contains("referencia"), "{}", r.detalle);
    assert!(trazas::correr(&f.hop, "no-existe", STACK, false).is_err());
}

#[test]
fn guarda_la_referencia_y_despues_compara_imagen_y_rendimiento() {
    let f = preparar(png([255, 0, 0, 255]), "100");
    let r = trazas::correr(&f.hop, "hop-probe-d3d11", STACK, true).unwrap();
    assert_eq!(r.estado, EstadoPrueba::Verde);
    assert!(
        trazas::referencia(&f.hop, "hop-probe-d3d11")
            .join("0000000300.png")
            .is_file()
    );
    assert!(
        hop_core::launcher::carpeta(&f.hop, &r.run_id)
            .join("frames/0000000300.png")
            .is_file()
    );

    let r = trazas::correr(&f.hop, "hop-probe-d3d11", STACK, false).unwrap();
    assert_eq!(r.estado, EstadoPrueba::Verde, "{}", r.detalle);
    assert_eq!(r.metricas["ssim"], 1.0);
    assert_eq!(r.metricas["fps"], 100.0);
    let leidos = hop_core::conformance::resultados(&f.hop);
    assert!(
        leidos
            .iter()
            .any(|x| x.run_id == r.run_id && x.nivel == "L4")
    );
}

#[test]
fn una_imagen_distinta_a_la_referencia_es_rojo() {
    let f = preparar(png([255, 0, 0, 255]), "100");
    trazas::correr(&f.hop, "hop-probe-d3d11", STACK, true).unwrap();
    std::fs::write(
        trazas::referencia(&f.hop, "hop-probe-d3d11").join("0000000300.png"),
        png([0, 0, 255, 255]),
    )
    .unwrap();
    let r = trazas::correr(&f.hop, "hop-probe-d3d11", STACK, false).unwrap();
    assert_eq!(r.estado, EstadoPrueba::Rojo);
    assert!(r.detalle.contains("SSIM"), "{}", r.detalle);
}
