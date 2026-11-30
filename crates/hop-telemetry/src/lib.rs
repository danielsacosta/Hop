//! `hop-telemetry` (spec 6.2, RF-53, RNF-05, F21): una API pequeña sobre HTTP/1.1 con `std`.
//!
//! - `POST /reportes` con un [`Reporte`] en JSON: lo guarda. Rechaza campos de más (nada de
//!   usuarios ni rutas) y cuerpos de más de 16 KB.
//! - `GET /mapa`: el [`MapaTelemetria`] agregado por juego y stack.
//! - `GET /salud`: `ok`.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;

use hop_model::prueba::EstadoPrueba;
use hop_model::telemetria::{FilaMapa, MapaTelemetria, Reporte};
use rusqlite::{Connection, params};

const MAX_CUERPO: usize = 16 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub fn abrir(db: &Path) -> Result<Connection, Error> {
    let c = Connection::open(db)?;
    c.execute_batch(
        "CREATE TABLE IF NOT EXISTS reporte (
            appid INTEGER NOT NULL,
            stack_id TEXT NOT NULL,
            traductor TEXT,
            perfil_personalizado INTEGER NOT NULL,
            hop_version TEXT NOT NULL,
            veredicto TEXT NOT NULL,
            fps_p50 REAL,
            duracion_s INTEGER NOT NULL
        );
        CREATE INDEX IF NOT EXISTS reporte_juego ON reporte (appid, stack_id);",
    )?;
    Ok(c)
}

fn texto<T: serde::Serialize>(v: &T) -> Option<String> {
    serde_json::to_value(v).ok()?.as_str().map(str::to_string)
}

/// Valida un reporte: un id de stack o una versión nunca llevan rutas (RNF-05).
pub fn valido(r: &Reporte) -> bool {
    let limpio =
        |s: &str| !s.is_empty() && s.len() <= 64 && !s.contains(['/', '\\', '~', ' ', '@']);
    limpio(&r.stack_id)
        && limpio(&r.hop_version)
        && r.fps_p50.is_none_or(|f| (0.0..10_000.0).contains(&f))
}

pub fn guardar(c: &Connection, r: &Reporte) -> Result<(), Error> {
    c.execute(
        "INSERT INTO reporte VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            r.appid,
            r.stack_id,
            r.traductor.as_ref().and_then(texto),
            r.perfil_personalizado,
            r.hop_version,
            texto(&r.veredicto).unwrap_or_default(),
            r.fps_p50,
            r.duracion_s,
        ],
    )?;
    Ok(())
}

pub fn mapa(c: &Connection) -> Result<MapaTelemetria, Error> {
    let mut q = c.prepare(
        "SELECT appid, stack_id, veredicto, fps_p50 FROM reporte ORDER BY appid, stack_id",
    )?;
    let filas = q.query_map([], |f| {
        Ok((
            f.get::<_, u32>(0)?,
            f.get::<_, String>(1)?,
            f.get::<_, String>(2)?,
            f.get::<_, Option<f64>>(3)?,
        ))
    })?;
    let verde = texto(&EstadoPrueba::Verde).unwrap_or_default();
    let rojo = texto(&EstadoPrueba::Rojo).unwrap_or_default();
    let mut grupos: std::collections::BTreeMap<(u32, String), (FilaMapa, Vec<f64>)> =
        Default::default();
    for f in filas {
        let (appid, stack, ver, fps) = f?;
        let (fila, todos) = grupos.entry((appid, stack.clone())).or_insert_with(|| {
            (
                FilaMapa {
                    appid,
                    stack_id: stack,
                    reportes: 0,
                    verdes: 0,
                    rojos: 0,
                    fps_p50: None,
                },
                Vec::new(),
            )
        });
        fila.reportes += 1;
        fila.verdes += u32::from(ver == verde);
        fila.rojos += u32::from(ver == rojo);
        todos.extend(fps);
    }
    Ok(MapaTelemetria {
        filas: grupos
            .into_values()
            .map(|(mut f, mut fps)| {
                fps.sort_by(f64::total_cmp);
                f.fps_p50 = fps.get(fps.len() / 2).copied();
                f
            })
            .collect(),
    })
}

/// Responde una solicitud ya leída: (código, cuerpo JSON).
pub fn atender(c: &Connection, metodo: &str, ruta: &str, cuerpo: &[u8]) -> (u16, String) {
    let error = |codigo, m: &str| (codigo, serde_json::json!({ "error": m }).to_string());
    match (metodo, ruta) {
        ("GET", "/salud") => (200, "\"ok\"".into()),
        ("GET", "/mapa") => match mapa(c) {
            Ok(m) => (200, serde_json::to_string(&m).unwrap_or_default()),
            Err(e) => error(500, &e.to_string()),
        },
        ("POST", "/reportes") => {
            let Ok(r) = serde_json::from_slice::<Reporte>(cuerpo) else {
                return error(400, "reporte inválido");
            };
            if !valido(&r) {
                return error(400, "reporte inválido");
            }
            match guardar(c, &r) {
                Ok(()) => (201, "\"guardado\"".into()),
                Err(e) => error(500, &e.to_string()),
            }
        }
        _ => error(404, "no existe"),
    }
}

/// Lee una solicitud HTTP/1.1 (sin chunked) y responde.
pub fn conexion(c: &Connection, s: TcpStream) -> std::io::Result<()> {
    let mut lector = BufReader::new(s.try_clone()?);
    let mut linea = String::new();
    lector.read_line(&mut linea)?;
    let mut partes = linea.split_whitespace();
    let (metodo, ruta) = (partes.next().unwrap_or(""), partes.next().unwrap_or(""));
    let mut largo = 0usize;
    loop {
        let mut h = String::new();
        if lector.read_line(&mut h)? == 0 || h == "\r\n" || h == "\n" {
            break;
        }
        if let Some((k, v)) = h.split_once(':')
            && k.eq_ignore_ascii_case("content-length")
        {
            largo = v.trim().parse().unwrap_or(0);
        }
    }
    let (codigo, cuerpo) = if largo > MAX_CUERPO {
        (413, "{\"error\":\"cuerpo demasiado grande\"}".to_string())
    } else {
        let mut b = vec![0u8; largo];
        lector.read_exact(&mut b)?;
        atender(c, metodo, ruta, &b)
    };
    let estado = match codigo {
        200 => "OK",
        201 => "Created",
        400 => "Bad Request",
        404 => "Not Found",
        413 => "Payload Too Large",
        _ => "Internal Server Error",
    };
    let mut s = s;
    write!(
        s,
        "HTTP/1.1 {codigo} {estado}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{cuerpo}",
        cuerpo.len()
    )?;
    s.flush()
}

/// Atiende conexiones una por una hasta que el listener se cierre.
pub fn servir(listener: TcpListener, db: &Path) -> Result<(), Error> {
    let c = abrir(db)?;
    for s in listener.incoming() {
        match s {
            Ok(s) => {
                let _ = conexion(&c, s);
            }
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}
