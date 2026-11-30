//! `hop-telemetry` (F21): recibe reportes válidos, rechaza datos personales y agrega el mapa.
#![allow(clippy::unwrap_used, clippy::expect_used)] // pruebas: un fallo es un pánico con mensaje

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

fn arrancar() -> (String, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("t.db");
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let dir_url = format!("{}", l.local_addr().unwrap());
    std::thread::spawn(move || hop_telemetry::servir(l, &db));
    (dir_url, dir)
}

fn pedir(dir: &str, metodo: &str, ruta: &str, cuerpo: &str) -> (u16, String) {
    let mut s = TcpStream::connect(dir).unwrap();
    write!(
        s,
        "{metodo} {ruta} HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{cuerpo}",
        cuerpo.len()
    )
    .unwrap();
    let mut r = String::new();
    s.read_to_string(&mut r).unwrap();
    let codigo = r[9..12].parse().unwrap();
    let cuerpo = r.split("\r\n\r\n").nth(1).unwrap_or_default().to_string();
    (codigo, cuerpo)
}

fn reporte(veredicto: &str, fps: f64) -> String {
    format!(
        r#"{{"appid":620,"stack_id":"wine-11.21+dxvk-1.10.3","traductor":"dxvk","perfil_personalizado":false,"hop_version":"0.1.0","veredicto":"{veredicto}","fps_p50":{fps},"duracion_s":600}}"#
    )
}

#[test]
fn guarda_reportes_y_publica_el_mapa_agregado() {
    let (d, _dir) = arrancar();
    assert_eq!(pedir(&d, "GET", "/salud", "").0, 200);
    for (v, f) in [("verde", 60.0), ("verde", 70.0), ("rojo", 5.0)] {
        assert_eq!(pedir(&d, "POST", "/reportes", &reporte(v, f)).0, 201);
    }
    let (c, cuerpo) = pedir(&d, "GET", "/mapa", "");
    assert_eq!(c, 200);
    let m: hop_model::telemetria::MapaTelemetria = serde_json::from_str(&cuerpo).unwrap();
    let f = &m.filas[0];
    assert_eq!((f.appid, f.reportes, f.verdes, f.rojos), (620, 3, 2, 1));
    assert_eq!(f.fps_p50, Some(60.0));
}

#[test]
fn rechaza_datos_personales_y_lo_que_no_es_un_reporte() {
    let (d, _dir) = arrancar();
    let con_usuario =
        reporte("verde", 60.0).replace("\"appid\"", "\"usuario\":\"daniel\",\"appid\"");
    assert_eq!(
        pedir(&d, "POST", "/reportes", &con_usuario).0,
        400,
        "campos de más"
    );
    let con_ruta = reporte("verde", 60.0).replace("wine-11.21+dxvk-1.10.3", "/Users/daniel/stack");
    assert_eq!(pedir(&d, "POST", "/reportes", &con_ruta).0, 400, "rutas");
    assert_eq!(pedir(&d, "POST", "/reportes", "no es json").0, 400);
    assert_eq!(pedir(&d, "GET", "/nada", "").0, 404);
    let (_, cuerpo) = pedir(&d, "GET", "/mapa", "");
    assert_eq!(cuerpo, r#"{"filas":[]}"#);
}
