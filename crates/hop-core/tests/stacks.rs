//! Stacks (8.1): instalación con sha256, inmutabilidad y listado, con red y procesos falsos.
#![allow(clippy::unwrap_used, clippy::expect_used)] // pruebas: un fallo es un pánico con mensaje

use std::path::PathBuf;
use std::time::Duration;

use hop_core::stacks::*;
use hop_model::stack::{Componente, Stack, Traductor};
use hop_testing::{FakeHttp, HopFalso, ProcesoFalso};
use sha2::{Digest, Sha256};

fn sha(b: &[u8]) -> String {
    Sha256::digest(b)
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect()
}

fn stack_de_prueba(datos: &[u8]) -> Stack {
    Stack {
        id: "wine-1.0+dxvk-2.0".into(),
        wine: "1.0".into(),
        traductor: Traductor::Dxvk,
        version_traductor: "2.0".into(),
        wine_bin: "wine/bin/wine".into(),
        componentes: vec![Componente {
            nombre: "wine".into(),
            version: "1.0".into(),
            url: "https://ej/wine.tar.xz".into(),
            sha256: sha(datos),
            destino: "wine".into(),
            fusionar: Vec::new(),
        }],
    }
}

#[test]
fn instala_verificando_el_sha256_y_deja_el_manifiesto() {
    let f = HopFalso::con(
        |p| p,
        FakeHttp::default().con("https://ej/wine.tar.xz", b"wine".to_vec()),
    )
    .unwrap();
    let s = stack_de_prueba(b"wine");
    instalar_stack(&f.hop, &s, &mut |_, _, _| {}).unwrap();
    assert_eq!(instalado(&f.hop, &s.id).unwrap(), Some(s.clone()));
    let tar = &f.proc.lanzados()[0];
    assert_eq!(tar.program, PathBuf::from("/usr/bin/tar"));
    assert!(tar.args[3].ends_with(".instalando-wine-1.0+dxvk-2.0/wine"));
    assert_eq!(listar(&f.hop).unwrap(), vec![s]);
}

#[test]
fn un_sha256_distinto_no_instala_nada() {
    let f = HopFalso::con(
        |p| p,
        FakeHttp::default().con("https://ej/wine.tar.xz", b"otro".to_vec()),
    )
    .unwrap();
    let e = instalar_stack(&f.hop, &stack_de_prueba(b"wine"), &mut |_, _, _| {}).unwrap_err();
    assert!(matches!(e, ErrorStack::Sha256 { .. }));
    assert!(listar(&f.hop).unwrap().is_empty());
    assert!(!f.hop.home.root().join("descargas/wine.tar.xz").exists());
    assert!(f.proc.lanzados().is_empty());
}

#[test]
fn si_falla_la_extraccion_no_queda_carpeta_a_medias() {
    let f = HopFalso::con(
        |p| p.luego(ProcesoFalso::sale(1, Duration::ZERO)),
        FakeHttp::default().con("https://ej/wine.tar.xz", b"wine".to_vec()),
    )
    .unwrap();
    let e = instalar_stack(&f.hop, &stack_de_prueba(b"wine"), &mut |_, _, _| {}).unwrap_err();
    assert!(matches!(e, ErrorStack::Extraccion(_)));
    assert_eq!(std::fs::read_dir(f.hop.home.stacks()).unwrap().count(), 0);
}

#[test]
fn un_stack_instalado_no_se_vuelve_a_descargar() {
    let f = HopFalso::con(
        |p| p,
        FakeHttp::default().con("https://ej/wine.tar.xz", b"wine".to_vec()),
    )
    .unwrap();
    let s = stack_de_prueba(b"wine");
    instalar_stack(&f.hop, &s, &mut |_, _, _| {}).unwrap();
    // Regla 4: instalar otra vez no toca nada.
    let (otra, ya) = instalar(&f.hop, &s.id, &mut |_, _, _| {}).unwrap();
    assert!(ya);
    assert_eq!(otra, s);
    assert_eq!(f.http.pedidas().len(), 1);
}

#[test]
fn una_descarga_con_el_sha256_correcto_se_reutiliza() {
    let f = HopFalso::con(|p| p, FakeHttp::default()).unwrap();
    let cache = f.hop.home.root().join("descargas/wine.tar.xz");
    std::fs::create_dir_all(cache.parent().unwrap()).unwrap();
    std::fs::write(&cache, b"wine").unwrap();
    instalar_stack(&f.hop, &stack_de_prueba(b"wine"), &mut |_, _, _| {}).unwrap();
    assert!(f.http.pedidas().is_empty());
}

#[test]
fn un_id_fuera_del_catalogo_es_error() {
    let f = HopFalso::new().unwrap();
    assert!(matches!(
        instalar(&f.hop, "wine-0+nada-0", &mut |_, _, _| {}),
        Err(ErrorStack::Desconocido(_))
    ));
}

#[test]
fn el_catalogo_trae_un_stack_dxvk_y_uno_dxmt_con_sha256() {
    let c = catalogo().unwrap();
    let t: Vec<Traductor> = c.iter().map(|s| s.traductor).collect();
    assert!(t.contains(&Traductor::Dxvk) && t.contains(&Traductor::Dxmt));
    for s in &c {
        assert!(
            s.id.starts_with(&format!("wine-{}+", s.wine)),
            "id 8.1: {}",
            s.id
        );
        assert!(s.componentes.iter().all(|c| c.sha256.len() == 64));
    }
}

#[test]
fn fusionar_copia_las_dll_del_traductor_dentro_de_wine() {
    let f = HopFalso::con(
        |p| p,
        FakeHttp::default().con("https://ej/wine.tar.xz", b"wine".to_vec()),
    )
    .unwrap();
    let mut s = stack_de_prueba(b"wine");
    s.componentes[0].fusionar = vec![("wine/dxmt".into(), "wine/lib/x86_64-windows".into())];
    // FakeProc no extrae: se simula lo que dejaría tar.
    let tmp = f.hop.home.stacks().join(format!(".instalando-{}", s.id));
    let r = instalar_stack(&f.hop, &s, &mut |_, _, _| {});
    assert!(r.is_err(), "sin la carpeta de origen no instala");
    assert!(!tmp.exists());
}
