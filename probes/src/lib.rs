//! Parte común de las sondas (spec 10.3): argumentos, escena fija, medición de frames, PNG, hash y
//! `probe-result.json`. Todo determinista: escena fija y sin depender del reloj salvo para medir.

use std::path::PathBuf;

use sha2::{Digest, Sha256};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::ID3DBlob;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCSTR, PCWSTR, w};

/// Códigos de salida de una sonda (10.3).
pub const OK: i32 = 0;
pub const SIN_DISPOSITIVO: i32 = 10;
pub const IMAGEN_INVALIDA: i32 = 20;
pub const TIMEOUT: i32 = 30;

pub const CALENTAMIENTO: usize = 300;
pub const MEDIDOS: usize = 600;

/// Tamaño de la escena fija.
pub const W: u32 = 256;
pub const H: u32 = 256;

/// Escena fija (la misma que dibuja `hop_oracle::escena_referencia`): fondo, tres rectángulos y un
/// damero de 8 × 8 celdas de 12 px.
pub const FONDO: [u8; 3] = [26, 26, 31];
pub const RECTS: [([u32; 4], [u8; 3]); 3] = [
    ([16, 16, 112, 112], [204, 51, 51]),
    ([144, 16, 240, 112], [51, 204, 51]),
    ([16, 144, 112, 240], [51, 51, 204]),
];
pub const DAMERO: [u32; 4] = [144, 144, 240, 240];
pub const CELDA: u32 = 12;

/// Color de la escena en el píxel (x, y).
pub fn escena(x: u32, y: u32) -> [u8; 3] {
    for ([x0, y0, x1, y1], c) in RECTS {
        if x >= x0 && x < x1 && y >= y0 && y < y1 {
            return c;
        }
    }
    let [x0, y0, x1, y1] = DAMERO;
    if x >= x0 && x < x1 && y >= y0 && y < y1 {
        let (cx, cy) = ((x - x0) / CELDA, (y - y0) / CELDA);
        return if (cx + cy) % 2 == 0 { [255, 255, 255] } else { [0, 0, 0] };
    }
    FONDO
}

/// Fracción de píxeles de `rgba` que coinciden con la escena con tolerancia `tol` por canal.
pub fn coincidencia(rgba: &[u8], tol: u8) -> f64 {
    let mut iguales = 0usize;
    for y in 0..H {
        for x in 0..W {
            let i = ((y * W + x) * 4) as usize;
            let e = escena(x, y);
            if (0..3).all(|c| rgba[i + c].abs_diff(e[c]) <= tol) {
                iguales += 1;
            }
        }
    }
    iguales as f64 / (W * H) as f64
}

/// `--salida <carpeta>`: dónde escribir `probe-result.json` y el PNG.
pub fn salida() -> PathBuf {
    let a: Vec<String> = std::env::args().collect();
    a.iter()
        .position(|x| x == "--salida")
        .and_then(|i| a.get(i + 1))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn arquitectura() -> &'static str {
    if cfg!(target_arch = "x86") { "i386" } else { "x86_64" }
}

/// Lo que escribe una sonda en `probe-result.json` (10.3).
pub struct Resultado {
    pub probe: &'static str,
    pub covers: &'static [&'static str],
    pub ok: bool,
    pub codigo: i32,
    pub detalle: String,
    pub frame: Option<Vec<u8>>,
    pub frametimes_ms: Vec<f64>,
    pub pendiente_runner: bool,
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Resultado {
    pub fn new(probe: &'static str, covers: &'static [&'static str]) -> Self {
        Self {
            probe,
            covers,
            ok: false,
            codigo: OK,
            detalle: String::new(),
            frame: None,
            frametimes_ms: Vec::new(),
            pendiente_runner: false,
            extra: serde_json::Map::new(),
        }
    }

    /// Escribe el JSON (y el PNG si hay frame) y sale con el código.
    pub fn terminar(self) -> ! {
        let dir = salida();
        let _ = std::fs::create_dir_all(&dir);
        let mut j = serde_json::json!({
            "schema_version": 1,
            "probe": self.probe,
            "arch": arquitectura(),
            "covers": self.covers,
            "ok": self.ok,
            "detalle": self.detalle,
            "pendiente_runner": self.pendiente_runner,
        });
        if let Some(rgba) = &self.frame {
            let png = png_rgba(W, H, rgba);
            let _ = std::fs::write(dir.join("frame_600.png"), &png);
            let hash: String = Sha256::digest(rgba).iter().map(|b| format!("{b:02x}")).collect();
            j["frame_hash"] = format!("sha256:{hash}").into();
            j["frame_png"] = "frame_600.png".into();
        }
        if !self.frametimes_ms.is_empty() {
            let (p50, p1) = fps(&self.frametimes_ms);
            j["fps_p50"] = p50.into();
            j["fps_p1"] = p1.into();
            j["frametime_ms"] = self.frametimes_ms.clone().into();
        }
        if let Some(o) = j.as_object_mut() {
            o.extend(self.extra);
        }
        let _ = std::fs::write(dir.join("probe-result.json"), serde_json::to_vec_pretty(&j).unwrap_or_default());
        std::process::exit(self.codigo)
    }

    pub fn fallar(mut self, codigo: i32, detalle: impl Into<String>) -> ! {
        self.ok = false;
        self.codigo = codigo;
        self.detalle = detalle.into();
        self.terminar()
    }
}

/// FPS p50 y del 1 % más lento a partir de frametimes en ms.
pub fn fps(ft: &[f64]) -> (f64, f64) {
    let mut v = ft.to_vec();
    v.sort_by(|a, b| a.total_cmp(b));
    let p = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
    let a_fps = |ms: f64| if ms > 0.0 { 1000.0 / ms } else { 0.0 };
    (a_fps(p(0.5)), a_fps(p(0.99)))
}

/// Corre `frame` 300 veces de calentamiento y 600 medidas; devuelve los 600 frametimes en ms.
pub fn medir(mut frame: impl FnMut() -> windows::core::Result<()>) -> windows::core::Result<Vec<f64>> {
    let mut f = 0i64;
    unsafe { QueryPerformanceFrequency(&mut f)? };
    for _ in 0..CALENTAMIENTO {
        bombear();
        frame()?;
    }
    let mut v = Vec::with_capacity(MEDIDOS);
    let mut t0 = 0i64;
    unsafe { QueryPerformanceCounter(&mut t0)? };
    for _ in 0..MEDIDOS {
        bombear();
        frame()?;
        let mut t1 = 0i64;
        unsafe { QueryPerformanceCounter(&mut t1)? };
        v.push((t1 - t0) as f64 * 1000.0 / f as f64);
        t0 = t1;
    }
    Ok(v)
}

/// Mensajes de la ventana pendientes.
pub fn bombear() {
    unsafe {
        let mut m = MSG::default();
        while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}

extern "system" fn proc_ventana(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(h, m, w, l) }
}

/// Ventana con área cliente de W × H.
pub fn ventana(titulo: PCWSTR) -> windows::core::Result<HWND> {
    unsafe {
        let inst = GetModuleHandleW(None)?;
        let clase = w!("hop-probe");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc_ventana),
            hInstance: inst.into(),
            lpszClassName: clase,
            ..Default::default()
        };
        RegisterClassW(&wc);
        let mut r = windows::Win32::Foundation::RECT { left: 0, top: 0, right: W as i32, bottom: H as i32 };
        AdjustWindowRect(&mut r, WS_OVERLAPPEDWINDOW, false)?;
        let h = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            clase,
            titulo,
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            r.right - r.left,
            r.bottom - r.top,
            None,
            None,
            Some(inst.into()),
            None,
        )?;
        Ok(h)
    }
}

/// Compila HLSL con `D3DCompile` (d3dcompiler_47 de Wine).
pub fn compilar(fuente: &str, entrada: &str, perfil: &str) -> Result<ID3DBlob, String> {
    let e = std::ffi::CString::new(entrada).map_err(|e| e.to_string())?;
    let p = std::ffi::CString::new(perfil).map_err(|e| e.to_string())?;
    let mut blob = None;
    let mut err = None;
    let r = unsafe {
        D3DCompile(
            fuente.as_ptr() as _,
            fuente.len(),
            PCSTR::null(),
            None,
            None,
            PCSTR(e.as_ptr() as _),
            PCSTR(p.as_ptr() as _),
            0,
            0,
            &mut blob,
            Some(&mut err),
        )
    };
    match (r, blob) {
        (Ok(()), Some(b)) => Ok(b),
        _ => Err(err.map(|e| unsafe { String::from_utf8_lossy(bytes(&e)).to_string() }).unwrap_or_else(|| "D3DCompile falló".into())),
    }
}

/// Bytes de un blob.
///
/// # Safety
/// El blob debe seguir vivo mientras se use el slice.
pub unsafe fn bytes(b: &ID3DBlob) -> &[u8] {
    unsafe { std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize()) }
}

/// PNG RGBA de 8 bits.
pub fn png_rgba(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        if let Ok(mut wr) = enc.write_header() {
            let _ = wr.write_image_data(rgba);
        }
    }
    out
}

/// Escena en RGBA, para texturas y comparaciones.
pub fn escena_rgba() -> Vec<u8> {
    let mut v = Vec::with_capacity((W * H * 4) as usize);
    for y in 0..H {
        for x in 0..W {
            let [r, g, b] = escena(x, y);
            v.extend_from_slice(&[r, g, b, 255]);
        }
    }
    v
}

/// Damero de 8 × 8 texeles en RGBA (blanco en la celda 0,0).
pub fn damero_rgba() -> Vec<u8> {
    (0..64u32).flat_map(|i| if (i % 8 + i / 8) % 2 == 0 { [255u8, 255, 255, 255] } else { [0, 0, 0, 255] }).collect()
}

/// Color en flotantes 0–1.
pub fn f(c: [u8; 3]) -> [f32; 4] {
    [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, 1.0]
}

/// El mingw-w64 de Homebrew para i686 no trae `_Unwind_Resume` (DWARF) y la `std` precompilada lo
/// referencia aunque las sondas aborten en vez de desenrollar: nunca se llama.
#[cfg(target_arch = "x86")]
#[unsafe(no_mangle)]
pub extern "C" fn _Unwind_Resume() -> ! {
    std::process::abort()
}
