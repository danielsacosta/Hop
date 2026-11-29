//! Sonda `cpu.avx2` (10.3): ejecuta AVX y AVX2 (suma y multiplicación de enteros y flotantes en
//! 256 bits) y compara con el resultado escalar. Bajo Rosetta 2 verifica que se traducen bien.
//! Cubre arch.avx y arch.avx2.

use comun::*;

const COVERS: &[&str] = &["arch.avx", "arch.avx2"];

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;
#[cfg(target_arch = "x86")]
use std::arch::x86::*;

#[target_feature(enable = "avx2")]
unsafe fn con_avx2(a: &[i32; 8], b: &[i32; 8], fa: &[f32; 8], fb: &[f32; 8]) -> ([i32; 8], [f32; 8]) {
    unsafe {
        let ai = _mm256_loadu_si256(a.as_ptr() as *const __m256i);
        let bi = _mm256_loadu_si256(b.as_ptr() as *const __m256i);
        let ri = _mm256_add_epi32(_mm256_mullo_epi32(ai, bi), ai); // AVX2
        let rf = _mm256_add_ps(_mm256_mul_ps(_mm256_loadu_ps(fa.as_ptr()), _mm256_loadu_ps(fb.as_ptr())), _mm256_set1_ps(0.5)); // AVX
        let mut oi = [0i32; 8];
        let mut of = [0f32; 8];
        _mm256_storeu_si256(oi.as_mut_ptr() as *mut __m256i, ri);
        _mm256_storeu_ps(of.as_mut_ptr(), rf);
        (oi, of)
    }
}

fn main() {
    let mut res = Resultado::new("cpu.avx2", COVERS);
    if !(is_x86_feature_detected!("avx") && is_x86_feature_detected!("avx2")) {
        res.fallar(SIN_DISPOSITIVO, "la CPU no informa AVX o AVX2");
    }
    let a = [1, -2, 3, -4, 5, -6, 7, 1 << 20];
    let b = [7, 6, -5, 4, -3, 2, 1, 3];
    let fa = [0.5f32, 1.5, -2.25, 3.0, 4.0, -5.5, 6.25, 1e6];
    let fb = [2.0f32, -1.0, 4.0, 0.25, 8.0, 2.0, -0.5, 3.0];
    let (oi, of) = unsafe { con_avx2(&a, &b, &fa, &fb) };
    let ei: Vec<i32> = (0..8).map(|i| a[i].wrapping_mul(b[i]).wrapping_add(a[i])).collect();
    let ef: Vec<f32> = (0..8).map(|i| fa[i] * fb[i] + 0.5).collect();
    res.ok = oi.to_vec() == ei && of.to_vec() == ef;
    if !res.ok {
        res.fallar(IMAGEN_INVALIDA, format!("AVX2 dio {oi:?} {of:?}; escalar {ei:?} {ef:?}"));
    }
    res.terminar()
}
