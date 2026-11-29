//! Sonda `video.mf` (10.3): decodifica con Media Foundation el MP4 H.264 de prueba
//! (`fixtures/video/prueba.mp4`, un color fijo 204, 51, 51) y compara el centro del primer frame.
//! Cubre video.mf.

use comun::*;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::core::{HSTRING, PCWSTR};

const COVERS: &[&str] = &["video.mf"];
const ESPERADO: [u8; 3] = [204, 51, 51];
/// La conversión YUV → RGB de cada decodificador redondea distinto.
const TOLERANCIA: u8 = 12;

/// `fixtures/video/prueba.mp4` del repo, desde `probes/target/<triple>/release/`, o `--video`.
fn video() -> String {
    let a: Vec<String> = std::env::args().collect();
    if let Some(v) = a.iter().position(|x| x == "--video").and_then(|i| a.get(i + 1)) {
        return v.clone();
    }
    let mut buf = [0u16; 1024];
    let n = unsafe { GetModuleFileNameW(None, &mut buf) } as usize;
    let exe = std::path::PathBuf::from(String::from_utf16_lossy(&buf[..n]));
    let raiz = exe.ancestors().nth(5).map(std::path::Path::to_path_buf).unwrap_or_default();
    raiz.join("fixtures").join("video").join("prueba.mp4").display().to_string()
}

fn main() {
    let mut res = Resultado::new("video.mf", COVERS);
    match unsafe { correr() } {
        Ok(c) => {
            res.extra.insert("color".into(), c.to_vec().into());
            res.ok = (0..3).all(|i| c[i].abs_diff(ESPERADO[i]) <= TOLERANCIA);
            if !res.ok {
                res.fallar(IMAGEN_INVALIDA, format!("el centro del frame es {c:?}, se esperaba {ESPERADO:?}"));
            }
            res.terminar()
        }
        Err((c, e)) => res.fallar(c, e),
    }
}

unsafe fn correr() -> Result<[u8; 3], (i32, String)> {
    unsafe {
        let d = |e: windows::core::Error| (SIN_DISPOSITIVO, e.to_string());
        CoInitializeEx(None, COINIT_MULTITHREADED).ok().map_err(d)?;
        MFStartup(MF_VERSION, MFSTARTUP_FULL).map_err(d)?;
        let mut attrs: Option<IMFAttributes> = None;
        MFCreateAttributes(&mut attrs, 1).map_err(d)?;
        let attrs = attrs.ok_or((SIN_DISPOSITIVO, "sin atributos".into()))?;
        attrs.SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1).map_err(d)?;
        let ruta = HSTRING::from(video());
        let lector = MFCreateSourceReaderFromURL(PCWSTR(ruta.as_ptr()), &attrs).map_err(|e| (SIN_DISPOSITIVO, format!("{ruta}: {e}")))?;
        let tipo = MFCreateMediaType().map_err(d)?;
        tipo.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).map_err(d)?;
        tipo.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32).map_err(d)?;
        let flujo = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
        lector.SetCurrentMediaType(flujo, None, &tipo).map_err(d)?;
        let actual = lector.GetCurrentMediaType(flujo).map_err(d)?;
        let tam = actual.GetUINT64(&MF_MT_FRAME_SIZE).map_err(d)?;
        let (w, h) = ((tam >> 32) as usize, (tam & 0xffff_ffff) as usize);
        for _ in 0..30 {
            let mut banderas = 0u32;
            let mut muestra: Option<IMFSample> = None;
            lector.ReadSample(flujo, 0, None, Some(&mut banderas), None, Some(&mut muestra)).map_err(d)?;
            let Some(muestra) = muestra else { continue };
            let buf = muestra.ConvertToContiguousBuffer().map_err(d)?;
            let mut p = std::ptr::null_mut();
            let mut largo = 0u32;
            buf.Lock(&mut p, None, Some(&mut largo)).map_err(d)?;
            let datos = std::slice::from_raw_parts(p, largo as usize);
            let i = ((h / 2) * w + w / 2) * 4;
            let c = datos.get(i..i + 3).map(|b| [b[2], b[1], b[0]]); // BGRX → RGB
            buf.Unlock().map_err(d)?;
            return c.ok_or((IMAGEN_INVALIDA, format!("frame de {largo} bytes para {w}×{h}")));
        }
        Err((IMAGEN_INVALIDA, "Media Foundation no entregó ningún frame".into()))
    }
}
