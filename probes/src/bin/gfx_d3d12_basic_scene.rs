//! Sonda `gfx.d3d12.basic_scene` (10.3): solo corre con D3DMetal (P2). Crea el dispositivo D3D12 y
//! una cola de comandos. La escena D3D12 completa se verifica en el runner con D3DMetal: aquí,
//! si el dispositivo existe, queda `pendiente_runner`. Cubre gfx.d3d12 y gfx.dxgi.

use comun::*;
use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_11_0;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory4};

const COVERS: &[&str] = &["gfx.d3d12", "gfx.dxgi"];

fn main() {
    let mut res = Resultado::new("gfx.d3d12.basic_scene", COVERS);
    let r: windows::core::Result<()> = unsafe {
        (|| {
            let _f: IDXGIFactory4 = CreateDXGIFactory1()?;
            let mut dev: Option<ID3D12Device> = None;
            D3D12CreateDevice(None, D3D_FEATURE_LEVEL_11_0, &mut dev)?;
            let dev = dev.ok_or_else(|| windows::core::Error::from_hresult(windows::core::HRESULT(-1)))?;
            let _cola: ID3D12CommandQueue = dev.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: D3D12_COMMAND_LIST_TYPE_DIRECT, ..Default::default() })?;
            Ok(())
        })()
    };
    if let Err(e) = r {
        res.fallar(SIN_DISPOSITIVO, format!("D3D12: {e}"));
    }
    res.ok = true;
    res.pendiente_runner = true;
    res.detalle = "dispositivo D3D12 creado; la escena se verifica en el runner con D3DMetal".into();
    res.terminar()
}
