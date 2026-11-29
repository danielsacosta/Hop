//! Sonda `runtime.vcrun` (10.3): carga el runtime de Visual C++ 2015–2022 (`vcruntime140.dll` y
//! `msvcp140.dll`) y llama funciones de hilos, tiempo y memoria con resultado fijo. Cubre
//! runtime.vcrun. Las excepciones de C++ necesitan código compilado con MSVC: no se prueban aquí.

use comun::*;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::core::{s, w};

const COVERS: &[&str] = &["runtime.vcrun"];

fn main() {
    let mut res = Resultado::new("runtime.vcrun", COVERS);
    let r = unsafe { correr(&mut res) };
    match r {
        Ok(()) => {
            res.ok = true;
            res.terminar()
        }
        Err((c, e)) => res.fallar(c, e),
    }
}

unsafe fn correr(res: &mut Resultado) -> Result<(), (i32, String)> {
    unsafe {
        let vc = LoadLibraryW(w!("vcruntime140.dll")).map_err(|e| (SIN_DISPOSITIVO, format!("vcruntime140.dll: {e}")))?;
        let cpp = LoadLibraryW(w!("msvcp140.dll")).map_err(|e| (SIN_DISPOSITIVO, format!("msvcp140.dll: {e}")))?;

        // vcruntime140: memset y memcmp exportadas.
        let memset: extern "C" fn(*mut u8, i32, usize) -> *mut u8 =
            std::mem::transmute(GetProcAddress(vc, s!("memset")).ok_or((IMAGEN_INVALIDA, "sin memset".into()))?);
        let memcmp: extern "C" fn(*const u8, *const u8, usize) -> i32 =
            std::mem::transmute(GetProcAddress(vc, s!("memcmp")).ok_or((IMAGEN_INVALIDA, "sin memcmp".into()))?);
        let mut a = [0u8; 64];
        memset(a.as_mut_ptr(), 0x5a, 64);
        let b = [0x5au8; 64];
        if memcmp(a.as_ptr(), b.as_ptr(), 64) != 0 {
            return Err((IMAGEN_INVALIDA, "memset/memcmp de vcruntime140 dieron otro resultado".into()));
        }

        // msvcp140: hilos y reloj de <thread> y <chrono>.
        let hilos: extern "C" fn() -> u32 = std::mem::transmute(
            GetProcAddress(cpp, s!("_Thrd_hardware_concurrency")).ok_or((IMAGEN_INVALIDA, "sin _Thrd_hardware_concurrency".into()))?,
        );
        let frecuencia: extern "C" fn() -> i64 =
            std::mem::transmute(GetProcAddress(cpp, s!("_Query_perf_frequency")).ok_or((IMAGEN_INVALIDA, "sin _Query_perf_frequency".into()))?);
        let n = hilos();
        let f = frecuencia();
        res.extra.insert("hilos".into(), n.into());
        if n == 0 || f <= 0 {
            return Err((IMAGEN_INVALIDA, format!("hilos {n}, frecuencia {f}")));
        }
        Ok(())
    }
}
