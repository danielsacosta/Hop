//! Corpus de `fixtures/exe/corpus/` (13.2): el vector de features de cada juego de prueba en
//! snapshot. Para agregar un caso: una línea en `juegos.txt` y `tools/fixtures.sh`.
#![allow(clippy::unwrap_used, clippy::expect_used)] // pruebas: un fallo es un pánico con mensaje

use std::path::Path;

fn archivos(dir: &Path, base: &Path, v: &mut Vec<String>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        v.push(
            p.strip_prefix(base).unwrap().display().to_string() + if p.is_dir() { "/" } else { "" },
        );
        if p.is_dir() {
            archivos(&p, base, v);
        }
    }
}

fn escanear(juego: &str) -> hop_model::scan::Scan {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/exe/corpus")
        .join(juego);
    let mut v = Vec::new();
    archivos(&dir, &dir, &mut v);
    v.sort();
    hop_scan::analizar(
        "juego.exe",
        &std::fs::read(dir.join("juego.exe")).unwrap(),
        &v,
    )
    .unwrap()
}

macro_rules! caso {
    ($nombre:ident, $juego:literal) => {
        #[test]
        fn $nombre() {
            insta::assert_json_snapshot!(escanear($juego));
        }
    };
}

caso!(rage_d3d9_de_32_bits, "rage-d3d9-32");
caso!(unity_d3d11, "unity-d3d11");
caso!(unreal_4_d3d11, "ue4-d3d11");
caso!(motor_propio_d3d12_con_rawinput_y_mf, "d3d12-propio");
caso!(gamemaker_d3d11, "gamemaker-d3d11");
caso!(battleye_es_bloqueante, "battleye-d3d11");
caso!(easyanticheat_es_bloqueante, "eac-d3d12");

#[test]
fn cada_juego_del_corpus_tiene_su_prueba() {
    let n =
        std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/exe/corpus"))
            .unwrap()
            .filter(|e| e.as_ref().unwrap().path().is_dir())
            .count();
    assert_eq!(n, 7);
}
