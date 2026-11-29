//! Análisis del ejecutable sin ejecutarlo (spec 9.1). Puro: recibe los bytes del exe y los nombres
//! de los archivos del juego, nunca hace I/O (12.3).
//!
//! - `pe`: arquitectura e imports de DLL (goblin).
//! - `engine`: motor por archivos firma.
//! - `drm`: Steam y anticheats por archivos.
//! - `features`: todo eso traducido a los ids de 9.2.

use std::collections::BTreeSet;

use hop_model::features::es_bloqueante;
use hop_model::scan::Scan;

#[derive(Debug, PartialEq, Eq)]
pub enum ErrorScan {
    NoEsPe(String),
    ArquitecturaNoSoportada(u16),
}

impl std::fmt::Display for ErrorScan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoEsPe(e) => write!(f, "no es un ejecutable de Windows: {e}"),
            Self::ArquitecturaNoSoportada(m) => {
                write!(f, "arquitectura no soportada (máquina 0x{m:x})")
            }
        }
    }
}

impl std::error::Error for ErrorScan {}

/// DLL importada (en minúsculas, sin ruta) → feature.
const IMPORTS: &[(&str, &str)] = &[
    ("d3d8.dll", "gfx.d3d8"),
    ("d3d9.dll", "gfx.d3d9"),
    ("d3d10.dll", "gfx.d3d10"),
    ("d3d10_1.dll", "gfx.d3d10"),
    ("d3d10core.dll", "gfx.d3d10"),
    ("d3d11.dll", "gfx.d3d11"),
    ("d3d12.dll", "gfx.d3d12"),
    ("dxgi.dll", "gfx.dxgi"),
    ("xaudio2_7.dll", "audio.xaudio2_7"),
    ("xaudio2_8.dll", "audio.xaudio2_9"),
    ("xaudio2_9.dll", "audio.xaudio2_9"),
    ("dsound.dll", "audio.dsound"),
    ("fmod.dll", "audio.fmod"),
    ("fmod64.dll", "audio.fmod"),
    ("fmodstudio.dll", "audio.fmod"),
    ("xinput1_3.dll", "input.xinput1_3"),
    ("xinput1_4.dll", "input.xinput1_4"),
    ("xinput9_1_0.dll", "input.xinput1_4"),
    ("dinput8.dll", "input.dinput8"),
    ("mfplat.dll", "video.mf"),
    ("mfreadwrite.dll", "video.mf"),
    ("binkw32.dll", "video.bink"),
    ("bink2w64.dll", "video.bink"),
    ("binkw64.dll", "video.bink"),
    ("quartz.dll", "video.dshow"),
    ("mscoree.dll", "runtime.dotnet"),
    ("steam_api.dll", "platform.steam_api"),
    ("steam_api64.dll", "platform.steam_api"),
    ("uplay_r1_loader.dll", "platform.ubisoft_connect"),
    ("uplay_r1_loader64.dll", "platform.ubisoft_connect"),
    ("upc_r2_loader64.dll", "platform.ubisoft_connect"),
];

/// Funciones importadas que delatan una feature aunque su DLL sea común.
const FUNCIONES: &[(&str, &str)] = &[("RegisterRawInputDevices", "input.rawinput")];

/// Prefijos de DLL del runtime de Visual C++ (no el UCRT de `api-ms-win-crt-*`, que trae Windows).
const VCRUN: &[&str] = &["vcruntime1", "msvcp1", "msvcr1"];

/// Archivo o carpeta del juego (ruta relativa en minúsculas con `/`) → feature.
fn por_archivos(archivos: &[String], exe: &[u8]) -> BTreeSet<&'static str> {
    let mut f = BTreeSet::new();
    let tiene = |pred: &dyn Fn(&str) -> bool| archivos.iter().any(|a| pred(a));
    let nombre = |a: &str| a.rsplit('/').next().unwrap_or(a).to_string();

    // engine
    if tiene(&|a| nombre(a) == "unityplayer.dll" || a.contains("_data/managed/")) {
        f.insert("engine.unity");
    }
    if tiene(&|a| a.starts_with("engine/binaries/") || a.ends_with("-shipping.exe")) {
        f.insert(if contiene(exe, b"++UE5+") {
            "engine.ue5"
        } else {
            "engine.ue4"
        });
    }
    if tiene(&|a| a == "bin/engine.dll" || a.ends_with("/bin/engine.dll")) {
        f.insert("engine.source");
    }
    if tiene(&|a| a.ends_with(".rpf")) {
        f.insert("engine.rage");
    }
    if tiene(&|a| a.starts_with("base/") && a.ends_with(".resources")) {
        f.insert("engine.idtech");
    }
    if tiene(&|a| nombre(a) == "data.win") {
        f.insert("engine.gamemaker");
    }
    if tiene(&|a| a.ends_with(".pck")) || contiene(exe, b"GDPC") {
        f.insert("engine.godot");
    }
    // runtime y video que vienen como archivos sueltos
    if tiene(&|a| nombre(a).starts_with("physx")) {
        f.insert("runtime.physx");
    }
    if tiene(&|a| {
        nombre(a).starts_with("bink") && a.ends_with(".dll")
            || a.ends_with(".bk2")
            || a.ends_with(".bik")
    }) {
        f.insert("video.bink");
    }
    if tiene(&|a| nombre(a).starts_with("fmod") && a.ends_with(".dll")) {
        f.insert("audio.fmod");
    }
    if tiene(&|a| nombre(a).contains("wwise") || a.ends_with(".bnk")) {
        f.insert("audio.wwise");
    }
    // platform
    if tiene(&|a| nombre(a).starts_with("steam_api")) {
        f.insert("platform.steam_api");
    }
    if tiene(&|a| a.starts_with("__installer/") || nombre(a) == "link2ea.dll") {
        f.insert("platform.ea_app");
    }
    if tiene(&|a| nombre(a).starts_with("socialclub") || nombre(a) == "playgtav.exe") {
        f.insert("platform.rockstar_launcher");
    }
    // drm (las tres últimas son bloqueantes, 9.2)
    if tiene(&|a| {
        a.starts_with("battleye/")
            || nombre(a).starts_with("beclient")
            || nombre(a).starts_with("beservice")
    }) {
        f.insert("drm.battleye");
    }
    // Supuesto: EasyAntiCheat presente cuenta como el modo kernel; no se puede saber sin correrlo.
    if tiene(&|a| {
        a.starts_with("easyanticheat/")
            || nombre(a) == "start_protected_game.exe"
            || nombre(a).starts_with("easyanticheat")
    }) {
        f.insert("drm.eac_kernel");
    }
    if tiene(&|a| a.contains("riot vanguard") || nombre(a) == "vgk.sys") {
        f.insert("drm.vanguard");
    }
    f
}

fn contiene(datos: &[u8], aguja: &[u8]) -> bool {
    datos.windows(aguja.len()).any(|w| w == aguja)
}

/// Analiza `exe` (sus bytes) junto con `archivos`, las rutas relativas de la carpeta del juego.
pub fn analizar(nombre_exe: &str, exe: &[u8], archivos: &[String]) -> Result<Scan, ErrorScan> {
    let pe = goblin::pe::PE::parse(exe).map_err(|e| ErrorScan::NoEsPe(e.to_string()))?;
    let maquina = pe.header.coff_header.machine;
    let arquitectura = match maquina {
        goblin::pe::header::COFF_MACHINE_X86 => "i386",
        goblin::pe::header::COFF_MACHINE_X86_64 => "x86_64",
        m => return Err(ErrorScan::ArquitecturaNoSoportada(m)),
    };
    let mut features: BTreeSet<&str> = BTreeSet::new();
    features.insert(if arquitectura == "i386" {
        "arch.i386"
    } else {
        "arch.x86_64"
    });

    for dll in &pe.libraries {
        let d = dll.to_ascii_lowercase();
        if let Some((_, f)) = IMPORTS.iter().find(|(n, _)| *n == d) {
            features.insert(f);
        }
        if VCRUN.iter().any(|p| d.starts_with(p)) {
            features.insert("runtime.vcrun");
        }
    }
    for i in &pe.imports {
        if let Some((_, f)) = FUNCIONES.iter().find(|(n, _)| *n == i.name) {
            features.insert(f);
        }
    }
    let archivos: Vec<String> = archivos
        .iter()
        .map(|a| a.replace('\\', "/").to_ascii_lowercase())
        .collect();
    features.extend(por_archivos(&archivos, exe));

    let features: Vec<String> = features.into_iter().map(str::to_string).collect();
    Ok(Scan {
        exe: nombre_exe.to_string(),
        arquitectura: arquitectura.into(),
        motor: features.iter().find(|f| f.starts_with("engine.")).cloned(),
        bloqueantes: features
            .iter()
            .filter(|f| es_bloqueante(f))
            .cloned()
            .collect(),
        features,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lo_que_no_es_pe_es_error() {
        assert!(matches!(
            analizar("x.exe", b"hola", &[]),
            Err(ErrorScan::NoEsPe(_))
        ));
    }

    #[test]
    fn todas_las_features_que_produce_existen_en_9_2() {
        let todas = IMPORTS.iter().chain(FUNCIONES).map(|(_, f)| *f).chain([
            "runtime.vcrun",
            "arch.i386",
            "arch.x86_64",
        ]);
        for f in todas {
            assert!(hop_model::feature(f).is_some(), "{f} no está en 9.2");
        }
        let archivos: Vec<String> = [
            "unityplayer.dll",
            "engine/binaries/x",
            "bin/engine.dll",
            "a.rpf",
            "base/x.resources",
            "data.win",
            "x.pck",
            "physx3.dll",
            "x.bk2",
            "fmod.dll",
            "x.bnk",
            "steam_api64.dll",
            "__installer/x",
            "socialclub.dll",
            "battleye/x",
            "easyanticheat/x",
            "vgk.sys",
        ]
        .map(String::from)
        .to_vec();
        for f in por_archivos(&archivos, b"") {
            assert!(hop_model::feature(f).is_some(), "{f} no está en 9.2");
        }
    }
}
