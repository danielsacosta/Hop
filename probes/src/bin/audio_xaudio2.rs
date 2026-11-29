//! Sonda `audio.xaudio2` (10.3): abre XAudio2 2.9, crea la voz maestra y una voz con un tono de
//! 440 Hz de 0,5 s, lo reproduce y verifica que avanzan las muestras; luego crea XAudio2 2.7 por
//! COM. Medir el tono en el loopback necesita el runner: sin él queda `pendiente_runner`. Cubre
//! audio.xaudio2_7 y audio.xaudio2_9.

use comun::*;
use windows::Win32::Media::Audio::XAudio2::*;
use windows::Win32::Media::Audio::{AudioCategory_GameEffects, WAVE_FORMAT_PCM, WAVEFORMATEX};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
use windows::core::{GUID, IUnknown, PCWSTR};

const COVERS: &[&str] = &["audio.xaudio2_7", "audio.xaudio2_9"];
const TASA: u32 = 48_000;

/// CLSID_XAudio2 de la versión 2.7 (DirectX SDK de junio de 2010).
const CLSID_XAUDIO2_7: GUID = GUID::from_u128(0x5a508685_a254_4fba_9b82_9a24b00306af);

fn main() {
    let mut res = Resultado::new("audio.xaudio2", COVERS);
    if let Err((c, e)) = unsafe { correr(&mut res) } {
        res.fallar(c, e);
    }
    res.ok = true;
    res.pendiente_runner = true;
    res.detalle = "el tono se reprodujo; medirlo en el loopback necesita el runner".into();
    res.terminar()
}

unsafe fn correr(res: &mut Resultado) -> Result<(), (i32, String)> {
    unsafe {
        let d = |e: windows::core::Error| (SIN_DISPOSITIVO, e.to_string());
        CoInitializeEx(None, COINIT_MULTITHREADED).ok().map_err(d)?;
        let mut xa: Option<IXAudio2> = None;
        XAudio2CreateWithVersionInfo(&mut xa, 0, XAUDIO2_DEFAULT_PROCESSOR, 0).map_err(d)?;
        let xa = xa.ok_or((SIN_DISPOSITIVO, "XAudio2Create sin interfaz".into()))?;
        let mut maestra: Option<IXAudio2MasteringVoice> = None;
        xa.CreateMasteringVoice(&mut maestra, 1, TASA, 0, PCWSTR::null(), None, AudioCategory_GameEffects).map_err(d)?;

        let fmt = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: 1,
            nSamplesPerSec: TASA,
            nAvgBytesPerSec: TASA * 2,
            nBlockAlign: 2,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        let mut voz: Option<IXAudio2SourceVoice> = None;
        xa.CreateSourceVoice(&mut voz, &fmt, 0, 2.0, None, None, None).map_err(d)?;
        let voz = voz.ok_or((SIN_DISPOSITIVO, "sin voz".into()))?;
        let n = (TASA / 2) as usize;
        let tono: Vec<i16> = (0..n).map(|i| ((i as f64 * 440.0 * std::f64::consts::TAU / TASA as f64).sin() * 8000.0) as i16).collect();
        let buf = XAUDIO2_BUFFER {
            Flags: XAUDIO2_END_OF_STREAM,
            AudioBytes: (n * 2) as u32,
            pAudioData: tono.as_ptr() as *const u8,
            ..Default::default()
        };
        voz.SubmitSourceBuffer(&buf, None).map_err(d)?;
        voz.Start(0, 0).map_err(d)?;
        let mut st = XAUDIO2_VOICE_STATE::default();
        for _ in 0..300 {
            voz.GetState(&mut st, 0);
            if st.SamplesPlayed >= n as u64 / 2 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        res.extra.insert("muestras".into(), st.SamplesPlayed.into());
        if st.SamplesPlayed == 0 {
            return Err((IMAGEN_INVALIDA, "XAudio2 2.9 no avanzó ninguna muestra".into()));
        }
        voz.DestroyVoice();

        // XAudio2 2.7: COM registrado por Wine.
        let x27: windows::core::Result<IUnknown> = CoCreateInstance(&CLSID_XAUDIO2_7, None, CLSCTX_INPROC_SERVER);
        if let Err(e) = x27 {
            return Err((SIN_DISPOSITIVO, format!("XAudio2 2.7: {e}")));
        }
        Ok(())
    }
}
