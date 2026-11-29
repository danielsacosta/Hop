//! Sonda `input.xinput` (10.3): carga `xinput1_3.dll` y `xinput1_4.dll` y lee el estado del mando
//! 0. El mando virtual que inyecta una secuencia fija necesita el runner: sin él, la sonda verifica
//! que las dos DLL responden con un código válido y queda `pendiente_runner`. Cubre
//! input.xinput1_3 e input.xinput1_4.

use comun::*;
use windows::Win32::Foundation::{ERROR_DEVICE_NOT_CONNECTED, ERROR_SUCCESS};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::core::{HSTRING, PCWSTR, s};

const COVERS: &[&str] = &["input.xinput1_3", "input.xinput1_4"];

/// XINPUT_STATE: paquete (u32) + 6 campos del mando.
#[repr(C)]
#[derive(Default)]
struct Estado {
    paquete: u32,
    botones: u16,
    gatillos: [u8; 2],
    palancas: [i16; 4],
}

fn main() {
    let mut res = Resultado::new("input.xinput", COVERS);
    for dll in ["xinput1_3.dll", "xinput1_4.dll"] {
        let r = unsafe {
            let n = HSTRING::from(dll);
            let h = match LoadLibraryW(PCWSTR(n.as_ptr())) {
                Ok(h) => h,
                Err(e) => res.fallar(SIN_DISPOSITIVO, format!("{dll}: {e}")),
            };
            let Some(f) = GetProcAddress(h, s!("XInputGetState")) else { res.fallar(SIN_DISPOSITIVO, format!("{dll} sin XInputGetState")) };
            let get: extern "system" fn(u32, *mut Estado) -> u32 = std::mem::transmute(f);
            let mut e = Estado::default();
            get(0, &mut e)
        };
        res.extra.insert(dll.into(), r.into());
        if r != ERROR_SUCCESS.0 && r != ERROR_DEVICE_NOT_CONNECTED.0 {
            res.fallar(IMAGEN_INVALIDA, format!("{dll} devolvió {r}"));
        }
    }
    res.ok = true;
    res.pendiente_runner = true;
    res.detalle = "sin mando virtual: falta inyectar la secuencia fija en el runner".into();
    res.terminar()
}
