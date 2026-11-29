//! Oráculos deterministas (spec 10.6). Puro: recibe métricas e imágenes ya leídas, nunca hace I/O
//! (12.3).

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

#[cfg(test)]
mod tests {
    use super::*;

    fn imagen(f: impl Fn(usize) -> [u8; 3], n: usize) -> Vec<u8> {
        (0..n)
            .flat_map(|i| {
                let [r, g, b] = f(i);
                [r, g, b, 255]
            })
            .collect()
    }

    #[test]
    fn una_pantalla_negra_tiene_entropia_cero() {
        assert_eq!(entropia_rgba(&imagen(|_| [0, 0, 0], 1000)), 0.0);
        assert_eq!(entropia_rgba(&imagen(|_| [40, 90, 200], 1000)), 0.0);
        assert_eq!(entropia_rgba(&[]), 0.0);
    }

    #[test]
    fn dos_colores_mitad_y_mitad_dan_un_bit() {
        let e = entropia_rgba(&imagen(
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
        let e = entropia_rgba(&imagen(
            |i| {
                let g = (i % 256) as u8;
                [g, g, g]
            },
            256 * 4,
        ));
        assert!((e - 8.0).abs() < 1e-9);
    }
}
