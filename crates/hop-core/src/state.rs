//! Estado local en SQLite (spec 8.5): juegos (marcas y metadatos), sesiones, veredictos y ajustes.
//! Migraciones versionadas con `PRAGMA user_version`, nunca destructivas.

use rusqlite::{Connection, OptionalExtension, params};

use crate::Hop;

/// Cada migración lleva el esquema de la versión anterior a la siguiente. Solo se agregan al final.
const MIGRACIONES: &[&str] = &["CREATE TABLE game (
        appid INTEGER PRIMARY KEY,
        nombre TEXT,
        desarrollador TEXT,
        genero TEXT,
        tamano INTEGER,
        instalado INTEGER NOT NULL DEFAULT 0,
        favorito INTEGER NOT NULL DEFAULT 0,
        oculto INTEGER NOT NULL DEFAULT 0,
        avisar INTEGER NOT NULL DEFAULT 0
    );
    CREATE TABLE session (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        appid INTEGER NOT NULL,
        inicio INTEGER NOT NULL,
        fin INTEGER,
        run_id TEXT,
        salida TEXT
    );
    CREATE TABLE verdict (
        appid INTEGER NOT NULL,
        stack_id TEXT NOT NULL,
        veredicto TEXT,
        confianza REAL,
        calculado_en INTEGER,
        PRIMARY KEY (appid, stack_id)
    );
    CREATE TABLE setting (clave TEXT PRIMARY KEY, valor TEXT NOT NULL);"];

#[derive(Debug, thiserror::Error)]
pub enum ErrorEstado {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// Abre `hop.db` y aplica las migraciones pendientes.
pub fn abrir(hop: &Hop) -> Result<Connection, ErrorEstado> {
    std::fs::create_dir_all(hop.home.root())?;
    let c = Connection::open(hop.home.db())?;
    migrar(&c)?;
    Ok(c)
}

pub fn migrar(c: &Connection) -> Result<(), ErrorEstado> {
    let v: usize = c.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    for (i, m) in MIGRACIONES.iter().enumerate().skip(v) {
        c.execute_batch(&format!(
            "BEGIN; {m} PRAGMA user_version = {}; COMMIT;",
            i + 1
        ))?;
    }
    Ok(())
}

pub fn version(c: &Connection) -> Result<usize, ErrorEstado> {
    Ok(c.query_row("PRAGMA user_version", [], |r| r.get(0))?)
}

/// Marcas de un juego: favorito, oculto, avisar (RF-14 a RF-16).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Marcas {
    pub favorito: bool,
    pub oculto: bool,
    pub avisar: bool,
}

pub fn marcas(c: &Connection, appid: u32) -> Result<Marcas, ErrorEstado> {
    Ok(c.query_row(
        "SELECT favorito, oculto, avisar FROM game WHERE appid = ?1",
        [appid],
        |r| {
            Ok(Marcas {
                favorito: r.get(0)?,
                oculto: r.get(1)?,
                avisar: r.get(2)?,
            })
        },
    )
    .optional()?
    .unwrap_or_default())
}

/// Cambia una marca (`favorite`, `hidden`, `notify`).
pub fn marcar(c: &Connection, appid: u32, marca: &str, valor: bool) -> Result<(), ErrorEstado> {
    let col = match marca {
        "favorite" => "favorito",
        "hidden" => "oculto",
        "notify" => "avisar",
        _ => {
            return Err(ErrorEstado::Sql(rusqlite::Error::InvalidColumnName(
                marca.into(),
            )));
        }
    };
    c.execute(
        "INSERT INTO game (appid) VALUES (?1) ON CONFLICT(appid) DO NOTHING",
        [appid],
    )?;
    c.execute(
        &format!("UPDATE game SET {col} = ?2 WHERE appid = ?1"),
        params![appid, valor],
    )?;
    Ok(())
}

/// (nombre, desarrollador, género) de la tienda de Steam.
pub type Metadatos = (Option<String>, Option<String>, Option<String>);

/// Metadatos de tienda en caché.
pub fn metadatos(c: &Connection, appid: u32) -> Result<Option<Metadatos>, ErrorEstado> {
    Ok(c.query_row(
        "SELECT nombre, desarrollador, genero FROM game WHERE appid = ?1 AND nombre IS NOT NULL",
        [appid],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )
    .optional()?)
}

pub fn guardar_metadatos(
    c: &Connection,
    appid: u32,
    nombre: &str,
    dev: Option<&str>,
    genero: Option<&str>,
) -> Result<(), ErrorEstado> {
    c.execute(
        "INSERT INTO game (appid, nombre, desarrollador, genero) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(appid) DO UPDATE SET nombre = ?2, desarrollador = ?3, genero = ?4",
        params![appid, nombre, dev, genero],
    )?;
    Ok(())
}

/// Ajuste guardado.
pub fn ajuste(c: &Connection, clave: &str) -> Result<Option<String>, ErrorEstado> {
    Ok(
        c.query_row("SELECT valor FROM setting WHERE clave = ?1", [clave], |r| {
            r.get(0)
        })
        .optional()?,
    )
}

pub fn fijar_ajuste(c: &Connection, clave: &str, valor: &str) -> Result<(), ErrorEstado> {
    c.execute("INSERT INTO setting (clave, valor) VALUES (?1, ?2) ON CONFLICT(clave) DO UPDATE SET valor = ?2", params![clave, valor])?;
    Ok(())
}

/// Registra el inicio de una sesión de juego (RF-24) y devuelve su id.
pub fn abrir_sesion(
    c: &Connection,
    appid: u32,
    inicio: u64,
    run_id: &str,
) -> Result<i64, ErrorEstado> {
    c.execute(
        "INSERT INTO session (appid, inicio, run_id) VALUES (?1, ?2, ?3)",
        params![appid, inicio as i64, run_id],
    )?;
    Ok(c.last_insert_rowid())
}

pub fn cerrar_sesion(c: &Connection, id: i64, fin: u64, salida: &str) -> Result<(), ErrorEstado> {
    c.execute(
        "UPDATE session SET fin = ?2, salida = ?3 WHERE id = ?1",
        params![id, fin as i64, salida],
    )?;
    Ok(())
}

/// Minutos jugados y última vez según las sesiones de Hop.
pub fn uso(c: &Connection, appid: u32) -> Result<(u64, Option<u64>), ErrorEstado> {
    Ok(c.query_row(
        "SELECT COALESCE(SUM(fin - inicio), 0) / 60, MAX(fin) FROM session WHERE appid = ?1 AND fin IS NOT NULL",
        [appid],
        |r| Ok((r.get::<_, i64>(0)? as u64, r.get::<_, Option<i64>>(1)?.map(|x| x as u64))),
    )?)
}
