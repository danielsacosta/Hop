//! Tablero (spec 6.2, F16): página estática con el resultado de cada prueba por commit y por
//! stack, generada desde `hop-results` en `target/tablero/index.html`. Sin servidor ni despliegue.
//! Lee el `HOP_HOME` del entorno, o `hop-home-dev/` del repo.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use hop_core::Hop;
use hop_core::ports::{Home, RealCapture, RealHttp, SystemClock, SystemProc};
use hop_model::prueba::{EstadoPrueba, FilaResultado};

pub fn generar() -> anyhow::Result<()> {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let home = std::env::var_os("HOP_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| raiz.join("hop-home-dev"));
    let hop = Hop {
        home: Home::new(&home),
        clock: Arc::new(SystemClock::default()),
        proc: Arc::new(SystemProc),
        http: Arc::new(RealHttp),
        capture: Arc::new(RealCapture),
    };
    let filas = hop_core::resultados::listar(&hop, None, 100_000)?;
    let dir = raiz.join("target/tablero");
    std::fs::create_dir_all(&dir)?;
    let archivo = dir.join("index.html");
    std::fs::write(&archivo, html(&filas))?;
    println!("{} ({} resultados)", archivo.display(), filas.len());
    Ok(())
}

fn escapar(t: &str) -> String {
    t.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn clase(e: EstadoPrueba) -> &'static str {
    match e {
        EstadoPrueba::Verde => "verde",
        EstadoPrueba::Rojo => "rojo",
        EstadoPrueba::Inestable => "inestable",
        _ => "gris",
    }
}

/// Lo que se muestra dentro de una celda: FPS de una sonda, fallas de L2, SSIM de L4.
fn valor(f: &FilaResultado) -> String {
    let m = &f.metricas;
    if let Some(v) = m.get("fps_p50") {
        format!("{v:.0} fps")
    } else if let Some(v) = m.get("ssim") {
        format!("SSIM {v:.3}")
    } else if let Some(v) = m.get("fallas") {
        format!("{v:.0} fallas")
    } else {
        format!("{:?}", f.estado).to_lowercase()
    }
}

/// Celdas de un commit: (prueba, arquitectura) → su última corrida.
type Celdas<'a> = BTreeMap<(&'a str, &'a str), &'a FilaResultado>;

/// Una tabla por stack: filas = commits (lo más nuevo arriba), columnas = pruebas; en cada celda,
/// la última corrida de esa prueba en ese commit.
pub fn html(filas: &[FilaResultado]) -> String {
    let mut por_stack: BTreeMap<&str, Vec<&FilaResultado>> = BTreeMap::new();
    for f in filas {
        por_stack.entry(&f.stack_id).or_default().push(f);
    }
    let mut cuerpo = String::new();
    if filas.is_empty() {
        cuerpo.push_str("<p class=\"vacio\">Todavía no hay resultados en hop-results.</p>");
    }
    for (stack, fs) in &por_stack {
        let pruebas: BTreeSet<(String, &str, &str)> = fs
            .iter()
            .map(|f| (f.nivel.clone(), f.prueba.as_str(), f.arch.as_str()))
            .collect();
        // commit → (fecha más nueva, celdas)
        let mut commits: BTreeMap<&str, (u64, Celdas)> = BTreeMap::new();
        for f in fs {
            let c = commits
                .entry(f.commit.as_str())
                .or_insert((0, BTreeMap::new()));
            c.0 = c.0.max(f.fecha);
            let k = (f.prueba.as_str(), f.arch.as_str());
            if c.1
                .get(&k)
                .is_none_or(|x| (x.fecha, &x.run_id) < (f.fecha, &f.run_id))
            {
                c.1.insert(k, f);
            }
        }
        let mut orden: Vec<_> = commits.iter().collect();
        orden.sort_by(|a, b| b.1.0.cmp(&a.1.0));
        cuerpo.push_str(&format!(
            "<section><h2>{}</h2><div class=\"tabla\"><table><thead><tr><th>Commit</th>",
            escapar(stack)
        ));
        for (nivel, p, a) in &pruebas {
            cuerpo.push_str(&format!(
                "<th><span class=\"nivel\">{}</span>{}<span class=\"arch\">{}</span></th>",
                escapar(nivel),
                escapar(p),
                escapar(a)
            ));
        }
        cuerpo.push_str("</tr></thead><tbody>");
        for (commit, (_, celdas)) in orden {
            let nombre = if commit.is_empty() {
                "sin commit"
            } else {
                commit
            };
            cuerpo.push_str(&format!("<tr><th><code>{}</code></th>", escapar(nombre)));
            for (_, p, a) in &pruebas {
                match celdas.get(&(*p, *a)) {
                    Some(f) => cuerpo.push_str(&format!(
                        "<td class=\"{}\" title=\"{}\">{}</td>",
                        clase(f.estado),
                        escapar(&f.run_id),
                        escapar(&valor(f))
                    )),
                    None => cuerpo.push_str("<td class=\"nada\">·</td>"),
                }
            }
            cuerpo.push_str("</tr>");
        }
        cuerpo.push_str("</tbody></table></div></section>");
    }
    format!(
        r#"<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Tablero de Hop</title>
<style>
:root {{ --fondo: #0a0a0b; --texto: #f2f2f2; --texto-2: #a1a1a6; --linea: rgba(255,255,255,0.08);
  --verde: #2f7d4f; --rojo: #9b3434; --inestable: #8a6d1f; --gris: #2a2a2d; }}
body {{ margin: 0; background: var(--fondo); color: var(--texto); font: 14px/1.4 Inter, system-ui, sans-serif; padding: 32px 16px; }}
h1 {{ margin: 0 0 4px; font-size: 26px; }}
p.sub {{ margin: 0 0 24px; color: var(--texto-2); }}
h2 {{ font-size: 16px; margin: 28px 0 10px; }}
.tabla {{ overflow-x: auto; border: 1px solid var(--linea); border-radius: 12px; }}
table {{ border-collapse: collapse; font-size: 12px; }}
th, td {{ padding: 6px 10px; border-bottom: 1px solid var(--linea); white-space: nowrap; text-align: left; }}
thead th {{ color: var(--texto-2); font-weight: 500; vertical-align: bottom; }}
.nivel {{ display: block; font-size: 10px; color: var(--texto-2); }}
.arch {{ display: block; font-size: 10px; color: var(--texto-2); }}
td.verde {{ background: var(--verde); }} td.rojo {{ background: var(--rojo); }}
td.inestable {{ background: var(--inestable); }} td.gris {{ background: var(--gris); }}
td.nada {{ color: var(--texto-2); text-align: center; }}
.vacio {{ color: var(--texto-2); }}
</style>
</head>
<body>
<h1>Tablero de Hop</h1>
<p class="sub">Resultados de hop-results por commit y por stack. Cada celda es la última corrida de esa prueba en ese commit.</p>
{cuerpo}
</body>
</html>
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fila(
        commit: &str,
        fecha: u64,
        prueba: &str,
        estado: EstadoPrueba,
        fps: f64,
    ) -> FilaResultado {
        FilaResultado {
            commit: commit.into(),
            fecha,
            nivel: "L3".into(),
            prueba: prueba.into(),
            arch: "x86_64".into(),
            stack_id: "wine-1+dxvk-2".into(),
            estado,
            metricas: [("fps_p50".to_string(), fps)].into(),
            run_id: format!("run-{fecha}"),
        }
    }

    #[test]
    fn una_tabla_por_stack_con_el_commit_mas_nuevo_arriba() {
        let h = html(&[
            fila(
                "aaa1111",
                1,
                "gfx.d3d11.basic_scene",
                EstadoPrueba::Rojo,
                10.0,
            ),
            fila(
                "bbb2222",
                2,
                "gfx.d3d11.basic_scene",
                EstadoPrueba::Verde,
                900.0,
            ),
        ]);
        assert!(h.contains("<h2>wine-1+dxvk-2</h2>"));
        let (a, b) = (h.find("aaa1111").unwrap(), h.find("bbb2222").unwrap());
        assert!(b < a, "el commit más nuevo va primero");
        assert!(h.contains("<td class=\"verde\" title=\"run-2\">900 fps</td>"));
        assert!(h.contains("<td class=\"rojo\""));
    }

    #[test]
    fn sin_resultados_lo_dice() {
        assert!(html(&[]).contains("Todavía no hay resultados"));
    }
}
