//! Sonda `gfx.d3d9.fixed_and_sm3` (10.3): la escena fija con pipeline fijo (rojo y verde), un
//! pixel shader 2.0 (azul) y vertex + pixel shader 3.0 con textura (damero), como GTA IV. Se corre en
//! 32 bits; cubre gfx.d3d9, gfx.sm2 y gfx.sm3.
#![windows_subsystem = "windows"]

use comun::*;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct3D9::*;
use windows::core::w;

const COVERS: &[&str] = &["gfx.d3d9", "gfx.sm2", "gfx.sm3"];

const PS20: &str = "float4 ps() : COLOR { return float4(0.2, 0.2, 0.8, 1.0); }";
const SM3: &str = r#"
sampler2D damero : register(s0);
struct O { float4 p : POSITION; float2 uv : TEXCOORD0; };
O vs(float4 p : POSITION, float2 uv : TEXCOORD0) { O o; o.p = p; o.uv = uv; return o; }
float4 ps(float2 uv : TEXCOORD0) : COLOR { return tex2D(damero, uv); }
"#;

#[repr(C)]
#[derive(Clone, Copy)]
struct Rhw {
    x: f32,
    y: f32,
    z: f32,
    rhw: f32,
    color: u32,
}

/// Rectángulo en píxeles con vértices pretransformados: en D3D9 los centros de píxel están en
/// enteros, así que los bordes van en x − 0,5.
fn quad_rhw([x0, y0, x1, y1]: [u32; 4], c: [u8; 3]) -> [Rhw; 6] {
    let color = 0xff00_0000 | (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32;
    let v = |x: u32, y: u32| Rhw { x: x as f32 - 0.5, y: y as f32 - 0.5, z: 0.0, rhw: 1.0, color };
    [v(x0, y0), v(x1, y0), v(x0, y1), v(x1, y0), v(x1, y1), v(x0, y1)]
}

/// Rectángulo en espacio de clip con coordenadas de textura, para el vertex shader 3.0.
/// El borde va medio píxel antes para que los centros de píxel caigan dentro de cada texel y no
/// en su borde (si no, el muestreo point decide por redondeo).
fn quad_clip([x0, y0, x1, y1]: [u32; 4]) -> [[f32; 6]; 6] {
    let nx = |x: u32| (x as f32 - 0.5) / W as f32 * 2.0 - 1.0;
    let ny = |y: u32| 1.0 - (y as f32 - 0.5) / H as f32 * 2.0;
    let v = |x, y, u, t| [nx(x), ny(y), 0.0, 1.0, u, t];
    [v(x0, y0, 0.0, 0.0), v(x1, y0, 1.0, 0.0), v(x0, y1, 0.0, 1.0), v(x1, y0, 1.0, 0.0), v(x1, y1, 1.0, 1.0), v(x0, y1, 0.0, 1.0)]
}

type Fallo = (i32, String);

fn d(e: windows::core::Error) -> Fallo {
    (SIN_DISPOSITIVO, e.to_string())
}

fn main() {
    let res = Resultado::new("gfx.d3d9.fixed_and_sm3", COVERS);
    match unsafe { correr() } {
        Ok((rgba, ft)) => {
            let mut res = res;
            let c = coincidencia(&rgba, 2);
            res.extra.insert("coincidencia".into(), c.into());
            res.ok = c >= 0.999;
            res.codigo = if res.ok { OK } else { IMAGEN_INVALIDA };
            res.frame = Some(rgba);
            res.frametimes_ms = ft;
            res.terminar()
        }
        Err((codigo, e)) => res.fallar(codigo, e),
    }
}

unsafe fn shader_ps(dev: &IDirect3DDevice9, fuente: &str, perfil: &str) -> Result<IDirect3DPixelShader9, Fallo> {
    unsafe {
        let b = compilar(fuente, "ps", perfil).map_err(|e| (SIN_DISPOSITIVO, e))?;
        dev.CreatePixelShader(b.GetBufferPointer() as *const u32).map_err(d)
    }
}

unsafe fn correr() -> Result<(Vec<u8>, Vec<f64>), Fallo> {
    unsafe {
        let hwnd: HWND = ventana(w!("hop-probe gfx.d3d9.fixed_and_sm3")).map_err(d)?;
        let d3d = Direct3DCreate9(D3D_SDK_VERSION).ok_or((SIN_DISPOSITIVO, "Direct3DCreate9 falló".into()))?;
        let mut pp = D3DPRESENT_PARAMETERS {
            BackBufferWidth: W,
            BackBufferHeight: H,
            BackBufferFormat: D3DFMT_X8R8G8B8,
            BackBufferCount: 1,
            SwapEffect: D3DSWAPEFFECT_DISCARD,
            hDeviceWindow: hwnd,
            Windowed: true.into(),
            PresentationInterval: D3DPRESENT_INTERVAL_IMMEDIATE as u32,
            ..Default::default()
        };
        let mut dev = None;
        d3d.CreateDevice(D3DADAPTER_DEFAULT, D3DDEVTYPE_HAL, hwnd, D3DCREATE_HARDWARE_VERTEXPROCESSING as u32, &mut pp, &mut dev).map_err(d)?;
        let dev = dev.ok_or((SIN_DISPOSITIVO, "sin dispositivo".into()))?;

        let ps20 = shader_ps(&dev, PS20, "ps_2_0")?;
        let ps30 = shader_ps(&dev, SM3, "ps_3_0")?;
        let vsb = compilar(SM3, "vs", "vs_3_0").map_err(|e| (SIN_DISPOSITIVO, e))?;
        let vs30 = dev.CreateVertexShader(vsb.GetBufferPointer() as *const u32).map_err(d)?;

        // Damero de 8 × 8 texeles (A8R8G8B8), muestreo point.
        let mut tex = None;
        dev.CreateTexture(8, 8, 1, 0, D3DFMT_A8R8G8B8, D3DPOOL_MANAGED, &mut tex, std::ptr::null_mut()).map_err(d)?;
        let tex = tex.ok_or((SIN_DISPOSITIVO, "sin textura".into()))?;
        let mut lr = D3DLOCKED_RECT::default();
        tex.LockRect(0, &mut lr, std::ptr::null(), 0).map_err(d)?;
        let damero_px = damero_rgba();
        for y in 0..8usize {
            let fila = std::slice::from_raw_parts_mut((lr.pBits as *mut u8).add(y * lr.Pitch as usize), 32);
            for x in 0..8usize {
                let p = &damero_px[(y * 8 + x) * 4..][..4];
                fila[x * 4..x * 4 + 4].copy_from_slice(&[p[2], p[1], p[0], p[3]]); // RGBA → BGRA
            }
        }
        tex.UnlockRect(0).map_err(d)?;

        let mut fijo = Vec::new();
        fijo.extend(quad_rhw(RECTS[0].0, RECTS[0].1));
        fijo.extend(quad_rhw(RECTS[1].0, RECTS[1].1));
        let azul = quad_rhw(RECTS[2].0, RECTS[2].1);
        let damero = quad_clip(DAMERO);
        let fondo = 0xff00_0000 | (FONDO[0] as u32) << 16 | (FONDO[1] as u32) << 8 | FONDO[2] as u32;
        let rhw = std::mem::size_of::<Rhw>() as u32;

        let dibujar = || -> windows::core::Result<()> {
            dev.Clear(0, std::ptr::null(), D3DCLEAR_TARGET as u32, fondo, 1.0, 0)?;
            dev.BeginScene()?;
            dev.SetRenderState(D3DRS_LIGHTING, 0)?;
            dev.SetRenderState(D3DRS_CULLMODE, D3DCULL_NONE.0 as u32)?;
            // Pipeline fijo.
            dev.SetVertexShader(None)?;
            dev.SetPixelShader(None)?;
            dev.SetFVF(D3DFVF_XYZRHW | D3DFVF_DIFFUSE)?;
            dev.DrawPrimitiveUP(D3DPT_TRIANGLELIST, 4, fijo.as_ptr() as _, rhw)?;
            // Shader model 2.
            dev.SetPixelShader(&ps20)?;
            dev.DrawPrimitiveUP(D3DPT_TRIANGLELIST, 2, azul.as_ptr() as _, rhw)?;
            // Shader model 3.
            dev.SetFVF(D3DFVF_XYZW | D3DFVF_TEX1)?;
            dev.SetVertexShader(&vs30)?;
            dev.SetPixelShader(&ps30)?;
            dev.SetTexture(0, &tex)?;
            dev.SetSamplerState(0, D3DSAMP_MINFILTER, D3DTEXF_POINT.0 as u32)?;
            dev.SetSamplerState(0, D3DSAMP_MAGFILTER, D3DTEXF_POINT.0 as u32)?;
            dev.SetSamplerState(0, D3DSAMP_ADDRESSU, D3DTADDRESS_CLAMP.0 as u32)?;
            dev.SetSamplerState(0, D3DSAMP_ADDRESSV, D3DTADDRESS_CLAMP.0 as u32)?;
            dev.DrawPrimitiveUP(D3DPT_TRIANGLELIST, 2, damero.as_ptr() as _, 24)?;
            dev.EndScene()
        };
        let frame = || -> windows::core::Result<()> {
            dibujar()?;
            dev.Present(std::ptr::null(), std::ptr::null(), HWND::default(), std::ptr::null())
        };
        let ft = medir(frame).map_err(d)?;
        // Con SWAPEFFECT_DISCARD el backbuffer queda indefinido tras Present: el último frame se
        // dibuja otra vez sin presentarlo para leerlo.
        dibujar().map_err(d)?;

        // Frame 600 de vuelta a la CPU.
        let back = dev.GetBackBuffer(0, 0, D3DBACKBUFFER_TYPE_MONO).map_err(d)?;
        let mut sys = None;
        dev.CreateOffscreenPlainSurface(W, H, D3DFMT_X8R8G8B8, D3DPOOL_SYSTEMMEM, &mut sys, std::ptr::null_mut()).map_err(d)?;
        let sys = sys.ok_or((SIN_DISPOSITIVO, "sin superficie".into()))?;
        dev.GetRenderTargetData(&back, &sys).map_err(d)?;
        let mut lr = D3DLOCKED_RECT::default();
        sys.LockRect(&mut lr, std::ptr::null(), D3DLOCK_READONLY as u32).map_err(d)?;
        let mut rgba = Vec::with_capacity((W * H * 4) as usize);
        for y in 0..H as usize {
            let fila = std::slice::from_raw_parts((lr.pBits as *const u8).add(y * lr.Pitch as usize), (W * 4) as usize);
            for px in fila.chunks_exact(4) {
                rgba.extend_from_slice(&[px[2], px[1], px[0], 255]); // BGRX → RGBA
            }
        }
        sys.UnlockRect().map_err(d)?;
        Ok((rgba, ft))
    }
}
