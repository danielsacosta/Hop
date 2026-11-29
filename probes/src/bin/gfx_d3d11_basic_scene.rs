//! Sonda `gfx.d3d11.basic_scene` (10.3): escena fija con textura, MSAA 4× y swapchain flip.
//! Cubre gfx.d3d11, gfx.sm5 y gfx.dxgi.
#![windows_subsystem = "windows"]

use comun::*;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::core::{Interface, s, w};

const COVERS: &[&str] = &["gfx.d3d11", "gfx.sm5", "gfx.dxgi"];

const HLSL: &str = r#"
Texture2D tex : register(t0);
SamplerState smp : register(s0);
struct V { float2 pos : POSITION; float4 col : COLOR; float2 uv : TEXCOORD0; float tx : TEXCOORD1; };
struct P { float4 pos : SV_Position; float4 col : COLOR; float2 uv : TEXCOORD0; float tx : TEXCOORD1; };
P vs(V v) { P p; p.pos = float4(v.pos, 0, 1); p.col = v.col; p.uv = v.uv; p.tx = v.tx; return p; }
float4 ps(P p) : SV_Target { return p.tx > 0.5 ? tex.Sample(smp, p.uv) : p.col; }
"#;

#[repr(C)]
#[derive(Clone, Copy)]
struct Vertice {
    pos: [f32; 2],
    col: [f32; 4],
    uv: [f32; 2],
    tx: f32,
}

/// Dos triángulos para el rectángulo `[x0, y0, x1, y1]` en píxeles.
fn quad(r: [u32; 4], col: [f32; 4], tx: f32) -> [Vertice; 6] {
    let nx = |x: u32| x as f32 / W as f32 * 2.0 - 1.0;
    let ny = |y: u32| 1.0 - y as f32 / H as f32 * 2.0;
    let v = |x, y, u, t| Vertice { pos: [nx(x), ny(y)], col, uv: [u, t], tx };
    let [x0, y0, x1, y1] = r;
    [v(x0, y0, 0.0, 0.0), v(x1, y0, 1.0, 0.0), v(x0, y1, 0.0, 1.0), v(x1, y0, 1.0, 0.0), v(x1, y1, 1.0, 1.0), v(x0, y1, 0.0, 1.0)]
}

fn main() {
    let res = Resultado::new("gfx.d3d11.basic_scene", COVERS);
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

type Fallo = (i32, String);

fn d(e: windows::core::Error) -> Fallo {
    (SIN_DISPOSITIVO, e.to_string())
}

unsafe fn correr() -> Result<(Vec<u8>, Vec<f64>), Fallo> {
    unsafe {
        let hwnd = ventana(w!("hop-probe gfx.d3d11.basic_scene")).map_err(d)?;
        let mut dev = None;
        let mut ctx = None;
        D3D11CreateDevice(None, D3D_DRIVER_TYPE_HARDWARE, HMODULE::default(), D3D11_CREATE_DEVICE_FLAG(0), Some(&[D3D_FEATURE_LEVEL_11_0]), D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx)).map_err(d)?;
        let dev: ID3D11Device = dev.ok_or((SIN_DISPOSITIVO, "sin dispositivo".into()))?;
        let ctx: ID3D11DeviceContext = ctx.ok_or((SIN_DISPOSITIVO, "sin contexto".into()))?;

        let fabrica: IDXGIFactory2 = CreateDXGIFactory1().map_err(d)?;
        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: W,
            Height: H,
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
            ..Default::default()
        };
        let sc = fabrica.CreateSwapChainForHwnd(&dev, hwnd, &desc, None, None).map_err(d)?;
        let back: ID3D11Texture2D = sc.GetBuffer(0).map_err(d)?;

        // Destino MSAA 4× que se resuelve al backbuffer.
        let msaa_desc = D3D11_TEXTURE2D_DESC {
            Width: W,
            Height: H,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 4, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
            ..Default::default()
        };
        let mut msaa = None;
        dev.CreateTexture2D(&msaa_desc, None, Some(&mut msaa)).map_err(d)?;
        let msaa = msaa.ok_or((SIN_DISPOSITIVO, "sin MSAA".into()))?;
        let mut rtv = None;
        dev.CreateRenderTargetView(&msaa, None, Some(&mut rtv)).map_err(d)?;

        let vsb = compilar(HLSL, "vs", "vs_5_0").map_err(|e| (SIN_DISPOSITIVO, e))?;
        let psb = compilar(HLSL, "ps", "ps_5_0").map_err(|e| (SIN_DISPOSITIVO, e))?;
        let mut vs = None;
        dev.CreateVertexShader(bytes(&vsb), None, Some(&mut vs)).map_err(d)?;
        let mut ps = None;
        dev.CreatePixelShader(bytes(&psb), None, Some(&mut ps)).map_err(d)?;
        let elementos = [
            D3D11_INPUT_ELEMENT_DESC { SemanticName: s!("POSITION"), Format: DXGI_FORMAT_R32G32_FLOAT, AlignedByteOffset: 0, ..Default::default() },
            D3D11_INPUT_ELEMENT_DESC { SemanticName: s!("COLOR"), Format: DXGI_FORMAT_R32G32B32A32_FLOAT, AlignedByteOffset: 8, ..Default::default() },
            D3D11_INPUT_ELEMENT_DESC { SemanticName: s!("TEXCOORD"), SemanticIndex: 0, Format: DXGI_FORMAT_R32G32_FLOAT, AlignedByteOffset: 24, ..Default::default() },
            D3D11_INPUT_ELEMENT_DESC { SemanticName: s!("TEXCOORD"), SemanticIndex: 1, Format: DXGI_FORMAT_R32_FLOAT, AlignedByteOffset: 32, ..Default::default() },
        ];
        let mut layout = None;
        dev.CreateInputLayout(&elementos, bytes(&vsb), Some(&mut layout)).map_err(d)?;

        let mut verts = Vec::new();
        for (r, c) in RECTS {
            verts.extend(quad(r, f(c), 0.0));
        }
        verts.extend(quad(DAMERO, [0.0; 4], 1.0));
        let vb_desc = D3D11_BUFFER_DESC {
            ByteWidth: (verts.len() * std::mem::size_of::<Vertice>()) as u32,
            Usage: D3D11_USAGE_IMMUTABLE,
            BindFlags: D3D11_BIND_VERTEX_BUFFER.0 as u32,
            ..Default::default()
        };
        let datos = D3D11_SUBRESOURCE_DATA { pSysMem: verts.as_ptr() as _, ..Default::default() };
        let mut vb = None;
        dev.CreateBuffer(&vb_desc, Some(&datos), Some(&mut vb)).map_err(d)?;

        let damero = damero_rgba();
        let tdesc = D3D11_TEXTURE2D_DESC {
            Width: 8,
            Height: 8,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_IMMUTABLE,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            ..Default::default()
        };
        let tdatos = D3D11_SUBRESOURCE_DATA { pSysMem: damero.as_ptr() as _, SysMemPitch: 32, ..Default::default() };
        let mut tex = None;
        dev.CreateTexture2D(&tdesc, Some(&tdatos), Some(&mut tex)).map_err(d)?;
        let mut srv = None;
        dev.CreateShaderResourceView(tex.as_ref().ok_or((SIN_DISPOSITIVO, "sin textura".into()))?, None, Some(&mut srv)).map_err(d)?;
        let sdesc = D3D11_SAMPLER_DESC {
            Filter: D3D11_FILTER_MIN_MAG_MIP_POINT,
            AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
            AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
            AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
            MaxLOD: f32::MAX,
            ..Default::default()
        };
        let mut smp = None;
        dev.CreateSamplerState(&sdesc, Some(&mut smp)).map_err(d)?;

        let vp = D3D11_VIEWPORT { Width: W as f32, Height: H as f32, MaxDepth: 1.0, ..Default::default() };
        let stride = std::mem::size_of::<Vertice>() as u32;
        let n = verts.len() as u32;
        let fondo = f(FONDO);
        let frame = || -> windows::core::Result<()> {
            ctx.ClearRenderTargetView(rtv.as_ref().expect("rtv"), &fondo);
            ctx.OMSetRenderTargets(Some(&[rtv.clone()]), None);
            ctx.RSSetViewports(Some(&[vp]));
            ctx.IASetInputLayout(layout.as_ref());
            ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            ctx.IASetVertexBuffers(0, 1, Some(&vb), Some(&stride), Some(&0));
            ctx.VSSetShader(vs.as_ref(), None);
            ctx.PSSetShader(ps.as_ref(), None);
            ctx.PSSetShaderResources(0, Some(&[srv.clone()]));
            ctx.PSSetSamplers(0, Some(&[smp.clone()]));
            ctx.Draw(n, 0);
            ctx.ResolveSubresource(&back, 0, &msaa, 0, DXGI_FORMAT_R8G8B8A8_UNORM);
            sc.Present(0, DXGI_PRESENT(0)).ok()
        };
        let ft = medir(frame).map_err(d)?;

        // El frame 600 de vuelta a la CPU.
        let st_desc = D3D11_TEXTURE2D_DESC {
            Width: W,
            Height: H,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_STAGING,
            CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
            ..Default::default()
        };
        let mut staging = None;
        dev.CreateTexture2D(&st_desc, None, Some(&mut staging)).map_err(d)?;
        let staging = staging.ok_or((SIN_DISPOSITIVO, "sin staging".into()))?;
        ctx.ResolveSubresource(&back, 0, &msaa, 0, DXGI_FORMAT_R8G8B8A8_UNORM);
        ctx.CopyResource(&staging, &back);
        let mut m = D3D11_MAPPED_SUBRESOURCE::default();
        ctx.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut m)).map_err(d)?;
        let mut rgba = Vec::with_capacity((W * H * 4) as usize);
        for y in 0..H as usize {
            let fila = std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), (W * 4) as usize);
            rgba.extend_from_slice(fila);
        }
        ctx.Unmap(&staging, 0);
        let _ = sc.cast::<IDXGISwapChain>();
        Ok((rgba, ft))
    }
}
