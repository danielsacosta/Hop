//! Sonda `gfx.d3d11.compute` (10.3): un compute shader escribe la escena fija en una textura UAV,
//! que se lee de vuelta y se compara. Compute shaders y UAV son los que usan Unreal y Unity. Cubre
//! gfx.d3d11 y gfx.sm5.

use comun::*;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;

const COVERS: &[&str] = &["gfx.d3d11", "gfx.sm5"];

const HLSL: &str = r#"
RWTexture2D<unorm float4> salida : register(u0);
bool dentro(uint2 p, uint4 r) { return p.x >= r.x && p.y >= r.y && p.x < r.z && p.y < r.w; }
[numthreads(8, 8, 1)]
void cs(uint3 id : SV_DispatchThreadID) {
    uint2 p = id.xy;
    float3 c = float3(26, 26, 31);
    if (dentro(p, uint4(16, 16, 112, 112))) c = float3(204, 51, 51);
    else if (dentro(p, uint4(144, 16, 240, 112))) c = float3(51, 204, 51);
    else if (dentro(p, uint4(16, 144, 112, 240))) c = float3(51, 51, 204);
    else if (dentro(p, uint4(144, 144, 240, 240))) c = ((((p.x - 144) / 12) + ((p.y - 144) / 12)) % 2 == 0) ? float3(255, 255, 255) : float3(0, 0, 0);
    salida[p] = float4(c / 255.0, 1.0);
}
"#;

fn main() {
    let res = Resultado::new("gfx.d3d11.compute", COVERS);
    match unsafe { correr() } {
        Ok((rgba, ft)) => {
            let mut res = res;
            let c = coincidencia(&rgba, 1);
            res.extra.insert("coincidencia".into(), c.into());
            res.ok = c >= 0.999;
            res.codigo = if res.ok { OK } else { IMAGEN_INVALIDA };
            res.frame = Some(rgba);
            res.frametimes_ms = ft;
            res.terminar()
        }
        Err((c, e)) => res.fallar(c, e),
    }
}

unsafe fn correr() -> Result<(Vec<u8>, Vec<f64>), (i32, String)> {
    unsafe {
        let d = |e: windows::core::Error| (SIN_DISPOSITIVO, e.to_string());
        let mut dev = None;
        let mut ctx = None;
        D3D11CreateDevice(None, D3D_DRIVER_TYPE_HARDWARE, HMODULE::default(), D3D11_CREATE_DEVICE_FLAG(0), Some(&[D3D_FEATURE_LEVEL_11_0]), D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx)).map_err(d)?;
        let dev: ID3D11Device = dev.ok_or((SIN_DISPOSITIVO, "sin dispositivo".into()))?;
        let ctx: ID3D11DeviceContext = ctx.ok_or((SIN_DISPOSITIVO, "sin contexto".into()))?;
        let csb = compilar(HLSL, "cs", "cs_5_0").map_err(|e| (SIN_DISPOSITIVO, e))?;
        let mut cs = None;
        dev.CreateComputeShader(bytes(&csb), None, Some(&mut cs)).map_err(d)?;
        let desc = D3D11_TEXTURE2D_DESC {
            Width: W,
            Height: H,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_UNORDERED_ACCESS.0 as u32,
            ..Default::default()
        };
        let mut tex = None;
        dev.CreateTexture2D(&desc, None, Some(&mut tex)).map_err(d)?;
        let tex = tex.ok_or((SIN_DISPOSITIVO, "sin textura".into()))?;
        let mut uav = None;
        dev.CreateUnorderedAccessView(&tex, None, Some(&mut uav)).map_err(d)?;
        let frame = || -> windows::core::Result<()> {
            ctx.CSSetShader(cs.as_ref(), None);
            ctx.CSSetUnorderedAccessViews(0, 1, Some(&uav.clone()), None);
            ctx.Dispatch(W / 8, H / 8, 1);
            ctx.Flush();
            Ok(())
        };
        let ft = medir(frame).map_err(d)?;
        let st = D3D11_TEXTURE2D_DESC { Usage: D3D11_USAGE_STAGING, BindFlags: 0, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, ..desc };
        let mut staging = None;
        dev.CreateTexture2D(&st, None, Some(&mut staging)).map_err(d)?;
        let staging = staging.ok_or((SIN_DISPOSITIVO, "sin staging".into()))?;
        ctx.CopyResource(&staging, &tex);
        let mut m = D3D11_MAPPED_SUBRESOURCE::default();
        ctx.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut m)).map_err(d)?;
        let mut rgba = Vec::with_capacity((W * H * 4) as usize);
        for y in 0..H as usize {
            rgba.extend_from_slice(std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), (W * 4) as usize));
        }
        ctx.Unmap(&staging, 0);
        Ok((rgba, ft))
    }
}
