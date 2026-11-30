//! `hop-results` (spec 6.2, F16): SQLite local (`results.db` junto a `runs/`) con cada prueba de
//! cada corrida: commit de Hop, stack, prueba, veredicto, métricas y su corrida como evidencia.
//! Es un índice de `runs/`: `sincronizar` agrega lo que falte, así que nunca se pierde nada.

use std::collections::BTreeMap;

use hop_model::prueba::{EstadoPrueba, FilaResultado};
use rusqlite::{Connection, params};

use crate::Hop;
use crate::launcher;

#[derive(Debug, thiserror::Error)]
pub enum ErrorResultados {
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// Migraciones de `results.db`; nunca destructivas.
const MIGRACIONES: &[&str] = &["CREATE TABLE resultado (
        run_id TEXT NOT NULL,
        prueba TEXT NOT NULL,
        arch TEXT NOT NULL,
        nivel TEXT NOT NULL,
        stack_id TEXT NOT NULL,
        commit_hop TEXT NOT NULL,
        fecha INTEGER NOT NULL,
        estado TEXT NOT NULL,
        metricas TEXT NOT NULL,
        PRIMARY KEY (run_id, prueba, arch)
    );
    CREATE INDEX resultado_stack ON resultado (stack_id, fecha);"];

pub fn abrir(hop: &Hop) -> Result<Connection, ErrorResultados> {
    std::fs::create_dir_all(hop.home.root())?;
    let c = Connection::open(hop.home.root().join("results.db"))?;
    let v: usize = c.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    for (i, m) in MIGRACIONES.iter().enumerate().skip(v) {
        c.execute_batch(&format!(
            "BEGIN; {m} PRAGMA user_version = {}; COMMIT;",
            i + 1
        ))?;
    }
    Ok(c)
}

fn texto_estado(e: EstadoPrueba) -> String {
    serde_json::to_value(e)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

fn estado_de(t: &str) -> EstadoPrueba {
    serde_json::from_value(serde_json::Value::String(t.into())).unwrap_or(EstadoPrueba::SinPrueba)
}

/// Las pruebas de una corrida: su sonda (L3) y su `resultado.json` (L2, L4, L5).
fn filas_de(hop: &Hop, run_id: &str) -> Vec<FilaResultado> {
    let Ok(r) = launcher::leer(hop, run_id) else {
        return Vec::new();
    };
    let commit = r.hop_commit.clone().unwrap_or_default();
    let mut v = Vec::new();
    if let Some(s) = &r.sonda {
        let mut metricas = BTreeMap::new();
        if let Some(f) = s.fps_p50 {
            metricas.insert("fps_p50".into(), f);
        }
        if let Some(f) = s.fps_p1 {
            metricas.insert("fps_p1".into(), f);
        }
        v.push(FilaResultado {
            commit: commit.clone(),
            fecha: r.inicio,
            nivel: "L3".into(),
            prueba: s.probe.clone(),
            arch: s.arch.clone(),
            stack_id: s.stack_id.clone(),
            estado: s.estado,
            metricas,
            run_id: r.run_id.clone(),
        });
    }
    let archivo = launcher::carpeta(hop, run_id).join("resultado.json");
    if let Some(p) = std::fs::read_to_string(archivo)
        .ok()
        .and_then(|t| serde_json::from_str::<hop_model::prueba::ResultadoPrueba>(&t).ok())
    {
        v.push(FilaResultado {
            commit,
            fecha: r.inicio,
            nivel: p.nivel,
            prueba: p.id,
            arch: p.arch,
            stack_id: p.stack_id,
            estado: p.estado,
            metricas: p.metricas,
            run_id: r.run_id.clone(),
        });
    }
    v
}

/// Agrega a `results.db` las pruebas de `runs/` que falten. Devuelve cuántas agregó.
pub fn sincronizar(hop: &Hop) -> Result<usize, ErrorResultados> {
    let c = abrir(hop)?;
    let dir = hop.home.runs();
    if !dir.exists() {
        return Ok(0);
    }
    let mut n = 0;
    for e in std::fs::read_dir(dir)? {
        let id = e?.file_name().to_string_lossy().to_string();
        for f in filas_de(hop, &id) {
            n += c.execute(
                "INSERT OR IGNORE INTO resultado
                 (run_id, prueba, arch, nivel, stack_id, commit_hop, fecha, estado, metricas)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    f.run_id,
                    f.prueba,
                    f.arch,
                    f.nivel,
                    f.stack_id,
                    f.commit,
                    f.fecha,
                    texto_estado(f.estado),
                    serde_json::to_string(&f.metricas).unwrap_or_default(),
                ],
            )?;
        }
    }
    Ok(n)
}

/// `hop results`: el historial, lo más nuevo primero, de un stack o de todos.
pub fn listar(
    hop: &Hop,
    stack: Option<&str>,
    limite: u32,
) -> Result<Vec<FilaResultado>, ErrorResultados> {
    sincronizar(hop)?;
    let c = abrir(hop)?;
    let mut q = c.prepare(
        "SELECT commit_hop, fecha, nivel, prueba, arch, stack_id, estado, metricas, run_id
         FROM resultado WHERE (?1 IS NULL OR stack_id = ?1)
         ORDER BY fecha DESC, run_id DESC, prueba, arch LIMIT ?2",
    )?;
    let filas = q
        .query_map(params![stack, limite], |r| {
            Ok(FilaResultado {
                commit: r.get(0)?,
                fecha: r.get(1)?,
                nivel: r.get(2)?,
                prueba: r.get(3)?,
                arch: r.get(4)?,
                stack_id: r.get(5)?,
                estado: estado_de(&r.get::<_, String>(6)?),
                metricas: serde_json::from_str(&r.get::<_, String>(7)?).unwrap_or_default(),
                run_id: r.get(8)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(filas)
}
