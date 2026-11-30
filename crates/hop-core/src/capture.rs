//! `hop capture` (spec 7.1): captura de la ventana de una corrida, su entropía y las ventanas
//! abiertas del proceso.

use std::path::Path;

use hop_model::run::{CaptureOut, FinRun, Ventana};

use crate::Hop;
use crate::launcher::{self, ErrorRun};
use crate::ports::VentanaSistema;

#[derive(Debug, thiserror::Error)]
pub enum ErrorCaptura {
    #[error(transparent)]
    Run(#[from] ErrorRun),
    #[error("la corrida {0} no tiene ninguna ventana en pantalla")]
    SinVentana(String),
    #[error("PNG inválido: {0}")]
    Png(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// Ventanas de la corrida: las del pid lanzado o, si Wine las abrió desde otro proceso, las de
/// procesos de Wine o con el nombre del exe.
fn ventanas(hop: &Hop, r: &hop_model::run::Run) -> std::io::Result<Vec<VentanaSistema>> {
    let todas = hop.capture.ventanas()?;
    let por_pid: Vec<_> = todas
        .iter()
        .filter(|v| Some(v.pid) == r.pid)
        .cloned()
        .collect();
    if !por_pid.is_empty() {
        return Ok(por_pid);
    }
    let exe = Path::new(&r.exe)
        .file_stem()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    Ok(todas
        .into_iter()
        .filter(|v| {
            let p = v.propietario.to_lowercase();
            p.contains("wine") || (!exe.is_empty() && p.contains(&exe))
        })
        .collect())
}

/// Captura la primera ventana de la corrida y la guarda en `runs/<run_id>/captura-<n>.png`.
pub fn capturar(hop: &Hop, run_id: &str) -> Result<CaptureOut, ErrorCaptura> {
    let r = launcher::leer(hop, run_id)?;
    let vs = ventanas(hop, &r)?;
    let v = vs
        .first()
        .ok_or_else(|| ErrorCaptura::SinVentana(run_id.into()))?;
    let png = hop.capture.capturar(v.id)?;
    let (w, h, px) = rgba_y_tamano(&png)?;
    let entropia = hop_oracle::entropia_rgba(&px);
    let phash = format!("{:016x}", hop_oracle::phash(&px, w, h));
    let dir = launcher::carpeta(hop, run_id);
    let n = (1..)
        .find(|n| !dir.join(format!("captura-{n}.png")).exists())
        .unwrap_or(1);
    let ruta = dir.join(format!("captura-{n}.png"));
    std::fs::write(&ruta, &png)?;
    // Se agrega a run.json; el launcher lo conserva al reescribirlo.
    let mut r2 = launcher::leer(hop, run_id)?;
    r2.capturas.push(ruta.display().to_string());
    launcher::guardar(hop, &r2)?;
    Ok(CaptureOut {
        run_id: run_id.into(),
        png: ruta.display().to_string(),
        entropia,
        phash,
        ventanas: vs
            .iter()
            .map(|v| Ventana {
                id: v.id,
                titulo: v.titulo.clone(),
            })
            .collect(),
        vivo: r2.estado == FinRun::Corriendo,
    })
}

/// PNG → (ancho, alto, RGBA de 8 bits).
pub fn rgba_y_tamano(png: &[u8]) -> Result<(usize, usize, Vec<u8>), ErrorCaptura> {
    let info = png::Decoder::new(std::io::Cursor::new(png))
        .read_info()
        .map_err(|e| ErrorCaptura::Png(e.to_string()))?
        .info()
        .clone();
    Ok((info.width as usize, info.height as usize, rgba(png)?))
}

/// PNG → RGBA de 8 bits.
pub fn rgba(png: &[u8]) -> Result<Vec<u8>, ErrorCaptura> {
    let mut dec = png::Decoder::new(std::io::Cursor::new(png));
    dec.set_transformations(
        png::Transformations::normalize_to_color8() | png::Transformations::ALPHA,
    );
    let mut lector = dec
        .read_info()
        .map_err(|e| ErrorCaptura::Png(e.to_string()))?;
    let mut buf = vec![0; lector.output_buffer_size().unwrap_or(0)];
    let info = lector
        .next_frame(&mut buf)
        .map_err(|e| ErrorCaptura::Png(e.to_string()))?;
    buf.truncate(info.buffer_size());
    Ok(match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::GrayscaleAlpha => buf
            .chunks_exact(2)
            .flat_map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        _ => return Err(ErrorCaptura::Png(format!("color {:?}", info.color_type))),
    })
}
