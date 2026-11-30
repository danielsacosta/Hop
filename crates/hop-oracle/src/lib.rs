//! Oráculos deterministas (spec 10.6). Puro: recibe métricas e imágenes ya leídas, nunca hace I/O
//! (12.3). Los umbrales salen solo de `oracles.toml`.

use hop_model::prueba::Veredicto;
use serde::Deserialize;

const UMBRALES: &str = include_str!("../oracles.toml");

#[derive(Debug, Deserialize)]
pub struct Umbrales {
    pub imagen: Imagen,
    pub rendimiento: Rendimiento,
    pub proceso_vivo: ProcesoVivo,
    pub frames: Frames,
    pub pantalla_valida: PantallaValida,
    pub memoria: Memoria,
    pub arranque: Arranque,
    pub sin_errores: SinErrores,
}

#[derive(Debug, Deserialize)]
pub struct Imagen {
    pub ssim_min: f64,
}
#[derive(Debug, Deserialize)]
pub struct Rendimiento {
    pub caida_max: f64,
    pub corridas: u32,
}
#[derive(Debug, Deserialize)]
pub struct ProcesoVivo {
    pub segundos: u64,
}
#[derive(Debug, Deserialize)]
pub struct Frames {
    pub min: u64,
}
#[derive(Debug, Deserialize)]
pub struct PantallaValida {
    pub entropia_min: f64,
}
#[derive(Debug, Deserialize)]
pub struct Memoria {
    pub crecimiento_max: f64,
    pub desde_s: f64,
    pub hasta_s: f64,
}
#[derive(Debug, Deserialize)]
pub struct Arranque {
    pub primer_frame_max_s: f64,
}
#[derive(Debug, Deserialize)]
pub struct SinErrores {
    pub patrones_fatales: Vec<String>,
    pub ventanas_de_error: Vec<String>,
}

/// Umbrales de `oracles.toml`. Un archivo inválido es un error de compilación del repo: lo
/// detecta la prueba `los_umbrales_son_los_de_10_6`.
pub fn umbrales() -> Umbrales {
    toml::from_str(UMBRALES).unwrap_or_else(|e| panic!("oracles.toml inválido: {e}"))
}

fn v(oraculo: &str, verde: bool, detalle: String) -> Veredicto {
    Veredicto {
        oraculo: oraculo.into(),
        verde,
        detalle,
    }
}

/// Imagen: SSIM ≥ 0,98 contra la referencia (L3, L4).
pub fn imagen(u: &Umbrales, rgba: &[u8], referencia: &[u8], w: usize, h: usize) -> Veredicto {
    let s = ssim(rgba, referencia, w, h);
    v(
        "imagen",
        s >= u.imagen.ssim_min,
        format!("SSIM {s:.4} (mínimo {})", u.imagen.ssim_min),
    )
}

/// Rendimiento: p50 y 1 % low no bajan más del 10 % frente a la mediana de main (L3 a L5).
pub fn rendimiento(
    u: &Umbrales,
    p50: f64,
    p1: f64,
    base_p50: &[f64],
    base_p1: &[f64],
) -> Veredicto {
    let (Some(b50), Some(b1)) = (mediana(base_p50), mediana(base_p1)) else {
        return v(
            "rendimiento",
            true,
            "sin corridas de main para comparar".into(),
        );
    };
    let caida = |x: f64, b: f64| if b > 0.0 { (b - x) / b } else { 0.0 };
    let (c50, c1) = (caida(p50, b50), caida(p1, b1));
    let verde = c50 <= u.rendimiento.caida_max && c1 <= u.rendimiento.caida_max;
    v(
        "rendimiento",
        verde,
        format!(
            "p50 {p50:.1} vs {b50:.1} ({:+.1} %), 1 % low {p1:.1} vs {b1:.1} ({:+.1} %)",
            -c50 * 100.0,
            -c1 * 100.0
        ),
    )
}

/// Proceso vivo: sigue corriendo a los 90 s (L5, L6).
pub fn proceso_vivo(u: &Umbrales, vivo_hasta_s: f64) -> Veredicto {
    v(
        "proceso_vivo",
        vivo_hasta_s >= u.proceso_vivo.segundos as f64,
        format!("vivo {vivo_hasta_s:.0} s de {}", u.proceso_vivo.segundos),
    )
}

/// Frames: 300 presentados o más (L5, L6).
pub fn frames(u: &Umbrales, n: u64) -> Veredicto {
    v(
        "frames",
        n >= u.frames.min,
        format!("{n} frames (mínimo {})", u.frames.min),
    )
}

/// Pantalla válida: entropía de la captura mayor a 3,0 bits (L5, L6).
pub fn pantalla_valida(u: &Umbrales, entropia: f64) -> Veredicto {
    v(
        "pantalla_valida",
        entropia > u.pantalla_valida.entropia_min,
        format!(
            "entropía {entropia:.2} bits (mínimo {})",
            u.pantalla_valida.entropia_min
        ),
    )
}

/// Sin errores: ninguna ventana de error de Wine ni línea `err:` fatal (L1 a L6).
pub fn sin_errores(u: &Umbrales, lineas_err: &[String], titulos: &[String]) -> Veredicto {
    let fatal = lineas_err.iter().find(|l| {
        u.sin_errores
            .patrones_fatales
            .iter()
            .any(|p| l.contains(p.as_str()))
    });
    let ventana = titulos.iter().find(|t| {
        u.sin_errores
            .ventanas_de_error
            .iter()
            .any(|e| t.contains(e.as_str()))
    });
    match (fatal, ventana) {
        (Some(l), _) => v("sin_errores", false, format!("línea fatal: {l}")),
        (_, Some(t)) => v("sin_errores", false, format!("ventana de error: {t}")),
        _ => v(
            "sin_errores",
            true,
            format!("{} líneas err: sin patrones fatales", lineas_err.len()),
        ),
    }
}

/// Memoria: la residente crece menos del 15 % entre los segundos 30 y 90 (L5). `muestras` son
/// `(segundo, KB)`.
pub fn memoria(u: &Umbrales, muestras: &[(f64, u64)]) -> Veredicto {
    let en = |t: f64| {
        muestras
            .iter()
            .filter(|(s, _)| *s >= t)
            .map(|(_, kb)| *kb)
            .next()
    };
    let (Some(a), Some(b)) = (en(u.memoria.desde_s), en(u.memoria.hasta_s)) else {
        return v(
            "memoria",
            false,
            format!(
                "no hay muestras en {} y {} s",
                u.memoria.desde_s, u.memoria.hasta_s
            ),
        );
    };
    let c = if a > 0 {
        (b as f64 - a as f64) / a as f64
    } else {
        0.0
    };
    v(
        "memoria",
        c < u.memoria.crecimiento_max,
        format!("{a} KB → {b} KB ({:+.1} %)", c * 100.0),
    )
}

/// Arranque: primer frame en 45 s o menos con la caché de shaders caliente (L5).
pub fn arranque(u: &Umbrales, primer_frame_s: f64) -> Veredicto {
    v(
        "arranque",
        primer_frame_s <= u.arranque.primer_frame_max_s,
        format!("primer frame a los {primer_frame_s:.1} s"),
    )
}

fn mediana(v: &[f64]) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    Some(if s.len() % 2 == 1 {
        s[s.len() / 2]
    } else {
        (s[s.len() / 2 - 1] + s[s.len() / 2]) / 2.0
    })
}

/// SSIM entre dos imágenes RGBA del mismo tamaño (dssim: SSIM = 1 / (1 + DSSIM)).
pub fn ssim(a: &[u8], b: &[u8], w: usize, h: usize) -> f64 {
    if a.len() != w * h * 4 || b.len() != w * h * 4 || w == 0 || h == 0 {
        return 0.0;
    }
    let d = dssim_core::Dssim::new();
    let px = |x: &[u8]| -> Vec<rgb::RGBA8> {
        x.chunks_exact(4)
            .map(|p| rgb::RGBA8::new(p[0], p[1], p[2], p[3]))
            .collect()
    };
    let (Some(ia), Some(ib)) = (
        d.create_image_rgba(&px(a), w, h),
        d.create_image_rgba(&px(b), w, h),
    ) else {
        return 0.0;
    };
    let (dis, _) = d.compare(&ia, ib);
    1.0 / (1.0 + f64::from(dis))
}

/// Escena fija de las sondas gráficas (la misma que `probes/src/lib.rs`): fondo, tres rectángulos
/// y un damero de 8 × 8 celdas de 12 px, en 256 × 256 RGBA.
pub fn escena_referencia() -> Vec<u8> {
    const RECTS: [([u32; 4], [u8; 3]); 3] = [
        ([16, 16, 112, 112], [204, 51, 51]),
        ([144, 16, 240, 112], [51, 204, 51]),
        ([16, 144, 112, 240], [51, 51, 204]),
    ];
    let mut v = Vec::with_capacity(256 * 256 * 4);
    for y in 0..256u32 {
        for x in 0..256u32 {
            let mut c = [26, 26, 31];
            if let Some((_, rc)) = RECTS
                .iter()
                .find(|([x0, y0, x1, y1], _)| x >= *x0 && x < *x1 && y >= *y0 && y < *y1)
            {
                c = *rc;
            } else if (144..240).contains(&x) && (144..240).contains(&y) {
                c = if ((x - 144) / 12 + (y - 144) / 12) % 2 == 0 {
                    [255; 3]
                } else {
                    [0; 3]
                };
            }
            v.extend_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }
    v
}

/// Entropía de Shannon, en bits, del histograma de luminancia (0–255) de una imagen RGBA.
/// Una pantalla negra o de un solo color da 0; el oráculo «Pantalla válida» pide más de 3,0.
pub fn entropia_rgba(rgba: &[u8]) -> f64 {
    let mut hist = [0u64; 256];
    let mut n = 0u64;
    for px in rgba.chunks_exact(4) {
        // Rec. 601 en enteros: determinista en cualquier máquina.
        let y = (299 * px[0] as u32 + 587 * px[1] as u32 + 114 * px[2] as u32) / 1000;
        hist[y.min(255) as usize] += 1;
        n += 1;
    }
    if n == 0 {
        return 0.0;
    }
    hist.iter()
        .filter(|&&c| c > 0)
        .map(|&c| {
            let p = c as f64 / n as f64;
            -p * p.log2()
        })
        .sum()
}

/// Hash perceptual (dHash de 64 bits) para los puntos de control de un script de L5 (11.6): la
/// imagen se reduce a 9×8 de luminancia y cada bit dice si un punto es más claro que el de su
/// derecha. Tolera escalas y compresión; dos pantallas iguales quedan a pocos bits.
pub fn phash(rgba: &[u8], w: usize, h: usize) -> u64 {
    if w == 0 || h == 0 || rgba.len() < w * h * 4 {
        return 0;
    }
    let luz = |x: usize, y: usize| -> u32 {
        let p = &rgba[(y * w + x) * 4..];
        (299 * p[0] as u32 + 587 * p[1] as u32 + 114 * p[2] as u32) / 1000
    };
    // Promedio de cada celda de una grilla de 9×8.
    let mut celdas = [[0u32; 9]; 8];
    for (fy, fila) in celdas.iter_mut().enumerate() {
        let (y0, y1) = (fy * h / 8, ((fy + 1) * h / 8).max(fy * h / 8 + 1).min(h));
        for (fx, celda) in fila.iter_mut().enumerate() {
            let (x0, x1) = (fx * w / 9, ((fx + 1) * w / 9).max(fx * w / 9 + 1).min(w));
            let mut suma = 0u64;
            let mut n = 0u64;
            for y in y0..y1 {
                for x in x0..x1 {
                    suma += u64::from(luz(x, y));
                    n += 1;
                }
            }
            *celda = (suma / n.max(1)) as u32;
        }
    }
    let mut hash = 0u64;
    for fila in &celdas {
        for x in 0..8 {
            hash = (hash << 1) | u64::from(fila[x] > fila[x + 1]);
        }
    }
    hash
}

/// Bits distintos entre dos hashes perceptuales.
pub fn distancia_phash(a: u64, b: u64) -> u32 {
    (a ^ b).count_ones()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_phash_es_estable_y_distingue_pantallas() {
        let degradado = |w: usize, h: usize| -> Vec<u8> {
            (0..w * h)
                .flat_map(|i| {
                    // Más oscuro hacia la derecha, normalizado al ancho.
                    let g = (255 - (i % w) * 255 / w) as u8;
                    [g, g, g, 255]
                })
                .collect()
        };
        let a = phash(&degradado(90, 80), 90, 80);
        // La misma imagen a otra escala queda a pocos bits.
        assert!(distancia_phash(a, phash(&degradado(180, 160), 180, 160)) <= 10);
        let negro = vec![0u8; 90 * 80 * 4];
        assert!(distancia_phash(a, phash(&negro, 90, 80)) > 10);
        assert_eq!(phash(&[], 0, 0), 0);
    }

    fn imagen_de(f: impl Fn(usize) -> [u8; 3], n: usize) -> Vec<u8> {
        (0..n)
            .flat_map(|i| {
                let [r, g, b] = f(i);
                [r, g, b, 255]
            })
            .collect()
    }

    #[test]
    fn los_umbrales_son_los_de_10_6() {
        let u = umbrales();
        assert_eq!(u.imagen.ssim_min, 0.98);
        assert_eq!(u.rendimiento.caida_max, 0.10);
        assert_eq!(u.rendimiento.corridas, 3);
        assert_eq!(u.proceso_vivo.segundos, 90);
        assert_eq!(u.frames.min, 300);
        assert_eq!(u.pantalla_valida.entropia_min, 3.0);
        assert_eq!(
            (
                u.memoria.crecimiento_max,
                u.memoria.desde_s,
                u.memoria.hasta_s
            ),
            (0.15, 30.0, 90.0)
        );
        assert_eq!(u.arranque.primer_frame_max_s, 45.0);
    }

    #[test]
    fn imagen_en_su_borde() {
        let u = umbrales();
        let r = escena_referencia();
        assert!(imagen(&u, &r, &r, 256, 256).verde);
        assert!((ssim(&r, &r, 256, 256) - 1.0).abs() < 1e-9);
        let negro = vec![0u8; r.len()];
        assert!(!imagen(&u, &negro, &r, 256, 256).verde);
        assert_eq!(ssim(&r, &r[..8], 256, 256), 0.0, "tamaños distintos");
    }

    #[test]
    fn rendimiento_en_el_10_por_ciento() {
        let u = umbrales();
        assert!(rendimiento(&u, 90.0, 45.0, &[100.0, 100.0, 100.0], &[50.0, 50.0, 50.0]).verde);
        assert!(!rendimiento(&u, 89.9, 45.0, &[100.0, 100.0, 100.0], &[50.0, 50.0, 50.0]).verde);
        assert!(!rendimiento(&u, 100.0, 44.9, &[100.0], &[50.0]).verde);
        assert!(
            rendimiento(&u, 1.0, 1.0, &[], &[]).verde,
            "sin base no hay caída que medir"
        );
    }

    #[test]
    fn proceso_frames_entropia_y_arranque_en_su_borde() {
        let u = umbrales();
        assert!(proceso_vivo(&u, 90.0).verde && !proceso_vivo(&u, 89.9).verde);
        assert!(frames(&u, 300).verde && !frames(&u, 299).verde);
        assert!(!pantalla_valida(&u, 3.0).verde && pantalla_valida(&u, 3.01).verde);
        assert!(arranque(&u, 45.0).verde && !arranque(&u, 45.1).verde);
    }

    #[test]
    fn memoria_crece_menos_del_15_por_ciento() {
        let u = umbrales();
        assert!(memoria(&u, &[(0.0, 50), (30.0, 1000), (90.0, 1149)]).verde);
        assert!(!memoria(&u, &[(30.0, 1000), (90.0, 1150)]).verde);
        assert!(
            !memoria(&u, &[(10.0, 1000)]).verde,
            "sin muestras en 30 y 90 s"
        );
    }

    #[test]
    fn sin_errores_mira_patrones_fatales_y_ventanas() {
        let u = umbrales();
        let ok = vec!["0024:err:d3d:wined3d_debug_callback algo".to_string()];
        assert!(sin_errores(&u, &ok, &[]).verde);
        let mal = vec!["0024:err:module:import_dll Library x.dll not found".to_string()];
        assert!(!sin_errores(&u, &mal, &[]).verde);
        assert!(!sin_errores(&u, &[], &["Program Error".into()]).verde);
    }

    #[test]
    fn una_pantalla_negra_tiene_entropia_cero() {
        assert_eq!(entropia_rgba(&imagen_de(|_| [0, 0, 0], 1000)), 0.0);
        assert_eq!(entropia_rgba(&imagen_de(|_| [40, 90, 200], 1000)), 0.0);
        assert_eq!(entropia_rgba(&[]), 0.0);
    }

    #[test]
    fn dos_colores_mitad_y_mitad_dan_un_bit() {
        let e = entropia_rgba(&imagen_de(
            |i| {
                if i % 2 == 0 {
                    [0, 0, 0]
                } else {
                    [255, 255, 255]
                }
            },
            1000,
        ));
        assert!((e - 1.0).abs() < 1e-9);
    }

    #[test]
    fn un_degradado_de_256_grises_da_ocho_bits() {
        let e = entropia_rgba(&imagen_de(
            |i| {
                let g = (i % 256) as u8;
                [g, g, g]
            },
            256 * 4,
        ));
        assert!((e - 8.0).abs() < 1e-9);
    }
}
