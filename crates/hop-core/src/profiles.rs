//! Perfiles (spec 8.3): descarga y verificación de `profiles.json` firmado (RF-50, RNF-07), caché
//! para usar sin red (RNF-06), resolución de capas y capa de usuario (RF-31, RF-32).

use std::collections::BTreeMap;
use std::path::PathBuf;

use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use hop_model::perfil::{CanalWine, Capa, Perfil, PerfilResuelto, Perfiles};
use hop_model::stack::Traductor;

use crate::Hop;
use crate::stacks;

/// Dónde publica `hop-profiles` (8.3). Pendiente de que exista el repo.
pub const URL_PERFILES: &str = "https://danielsacosta.github.io/hop-profiles/profiles.json";

/// Clave pública de firma de `hop-profiles`, en hex. Vacía hasta que el repo tenga su clave: sin
/// ella `hop profiles update` no acepta nada (RNF-07) y se usa solo la capa por defecto.
pub const CLAVE_PUBLICA: &str = "";

#[derive(Debug, thiserror::Error)]
pub enum ErrorPerfil {
    #[error("firma de profiles.json inválida (RNF-07)")]
    Firma,
    #[error("no hay clave pública de firma configurada (pendiente: repo hop-profiles)")]
    SinClave,
    #[error("perfil inválido: {0}")]
    Formato(String),
    #[error("clave desconocida: {0}")]
    Clave(String),
    #[error("valor inválido para {0}: {1}")]
    Valor(String, String),
    #[error(transparent)]
    Stack(#[from] stacks::ErrorStack),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

fn cache(hop: &Hop) -> (PathBuf, PathBuf) {
    let d = hop.home.profiles();
    (d.join("profiles.json"), d.join("profiles.json.sig"))
}

fn usuario(hop: &Hop, appid: u32) -> PathBuf {
    hop.home
        .profiles()
        .join("user")
        .join(format!("{appid}.toml"))
}

/// Verifica `json` contra `firma` (64 bytes en hex) con `clave` (32 bytes en hex).
pub fn verificar(json: &[u8], firma_hex: &str, clave_hex: &str) -> Result<Perfiles, ErrorPerfil> {
    if clave_hex.is_empty() {
        return Err(ErrorPerfil::SinClave);
    }
    let clave: [u8; 32] = hex(clave_hex)
        .and_then(|v| v.try_into().ok())
        .ok_or(ErrorPerfil::Firma)?;
    let firma: [u8; 64] = hex(firma_hex.trim())
        .and_then(|v| v.try_into().ok())
        .ok_or(ErrorPerfil::Firma)?;
    let vk = VerifyingKey::from_bytes(&clave).map_err(|_| ErrorPerfil::Firma)?;
    vk.verify(json, &Signature::from_bytes(&firma))
        .map_err(|_| ErrorPerfil::Firma)?;
    serde_json::from_slice(json).map_err(|e| ErrorPerfil::Formato(e.to_string()))
}

fn hex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok())
        .collect()
}

/// `hop profiles update`: baja `profiles.json` y su firma, verifica y guarda en caché. Sin red
/// devuelve lo que haya en caché con `descargado = false`.
pub fn actualizar(hop: &Hop, url: &str, clave: &str) -> Result<(Perfiles, bool), ErrorPerfil> {
    let bajada = hop
        .http
        .get(url)
        .and_then(|j| Ok((j, hop.http.get(&format!("{url}.sig"))?)));
    match bajada {
        Ok((json, firma)) => {
            let firma = String::from_utf8_lossy(&firma).to_string();
            let p = verificar(&json, &firma, clave)?;
            let (cj, cs) = cache(hop);
            std::fs::create_dir_all(hop.home.profiles())?;
            std::fs::write(cj, json)?;
            std::fs::write(cs, firma)?;
            Ok((p, true))
        }
        Err(_) => Ok((cargar(hop, clave)?, false)),
    }
}

/// Los perfiles en caché, verificados otra vez. Sin caché (o sin clave), ninguno.
pub fn cargar(hop: &Hop, clave: &str) -> Result<Perfiles, ErrorPerfil> {
    let (cj, cs) = cache(hop);
    if !cj.exists() || clave.is_empty() {
        return Ok(Perfiles::default());
    }
    verificar(&std::fs::read(cj)?, &std::fs::read_to_string(cs)?, clave)
}

fn leer_usuario(hop: &Hop, appid: u32) -> Result<Option<Perfil>, ErrorPerfil> {
    let p = usuario(hop, appid);
    if !p.exists() {
        return Ok(None);
    }
    toml::from_str(&std::fs::read_to_string(p)?)
        .map(Some)
        .map_err(|e| ErrorPerfil::Formato(e.to_string()))
}

/// Traductor de un id de stack (`wine-11.21+dxmt-0.80` → dxmt).
pub fn traductor_de(stack: &str) -> Option<Traductor> {
    let t = stack.split('+').nth(1)?.split('-').next()?;
    match t {
        "dxvk" => Some(Traductor::Dxvk),
        "dxmt" => Some(Traductor::Dxmt),
        "d3dmetal" => Some(Traductor::D3dmetal),
        _ => None,
    }
}

fn nombre(t: Traductor) -> &'static str {
    match t {
        Traductor::Dxvk => "dxvk",
        Traductor::Dxmt => "dxmt",
        Traductor::D3dmetal => "d3dmetal",
    }
}

/// `hop profile resolve`: defecto → base del traductor → juego → usuario (8.3).
pub fn resolver(hop: &Hop, perfiles: &Perfiles, appid: u32) -> Result<PerfilResuelto, ErrorPerfil> {
    let catalogo = stacks::catalogo()?;
    let mut origen = BTreeMap::new();
    let juego = perfiles.juegos.get(&appid.to_string());
    let usr = leer_usuario(hop, appid)?;

    // Stack: el del juego o el primero del catálogo (DXVK), y el traductor que pida el usuario.
    let mut stack = catalogo.first().map(|s| s.id.clone()).unwrap_or_default();
    origen.insert("stack".into(), Capa::Defecto);
    if let Some(s) = juego.and_then(|j| j.stack.clone()) {
        stack = s;
        origen.insert("stack".into(), Capa::Juego);
    }
    let recomendado_stack = stack.clone();
    if let Some(t) = usr.as_ref().and_then(|u| u.translator)
        && traductor_de(&stack) != Some(t)
        && let Some(s) = catalogo.iter().find(|s| s.traductor == t)
    {
        stack = s.id.clone();
        origen.insert("stack".into(), Capa::Usuario);
    }
    let translator = traductor_de(&stack).unwrap_or(Traductor::Dxvk);
    let base = perfiles.base.get(nombre(translator));

    let capas: Vec<(Capa, &Perfil)> = [
        (Capa::Base, base),
        (Capa::Juego, juego),
        (Capa::Usuario, usr.as_ref()),
    ]
    .into_iter()
    .filter_map(|(c, p)| p.map(|p| (c, p)))
    .collect();

    let mut r = PerfilResuelto {
        appid,
        stack,
        translator,
        translator_recomendado: traductor_de(&recomendado_stack).unwrap_or(Traductor::Dxvk),
        translator_fallback: None,
        wine_canal: CanalWine::Automatica,
        directx: None,
        env: BTreeMap::new(),
        dll_overrides: BTreeMap::new(),
        show_fps: false,
        performance_mode: false,
        vsync: true,
        saves: Vec::new(),
        personalizado: usr.is_some(),
        origen: BTreeMap::new(),
    };
    for k in [
        "translator_fallback",
        "wine_canal",
        "directx",
        "show_fps",
        "performance_mode",
        "vsync",
    ] {
        origen.insert(k.into(), Capa::Defecto);
    }
    origen.insert("translator".into(), origen["stack"]);
    for (capa, p) in capas {
        macro_rules! pisar {
            ($campo:ident, $v:expr) => {
                if let Some(v) = $v {
                    r.$campo = v;
                    origen.insert(stringify!($campo).into(), capa);
                }
            };
        }
        pisar!(translator_fallback, p.translator_fallback.map(Some));
        pisar!(wine_canal, p.wine_canal);
        pisar!(directx, p.directx.map(Some));
        pisar!(show_fps, p.options.show_fps);
        pisar!(performance_mode, p.options.performance_mode);
        pisar!(vsync, p.options.vsync);
        for (k, v) in &p.env {
            r.env.insert(k.clone(), v.clone());
            origen.insert(format!("env.{k}"), capa);
        }
        for (k, v) in &p.dll_overrides {
            r.dll_overrides.insert(k.clone(), v.clone());
            origen.insert(format!("dll_overrides.{k}"), capa);
        }
        r.saves.extend(p.saves.paths.iter().cloned());
    }
    r.origen = origen;
    Ok(r)
}

/// `hop profile set <appid> <clave>=<valor>`: escribe en la capa de usuario.
pub fn fijar(hop: &Hop, appid: u32, clave: &str, valor: &str) -> Result<(), ErrorPerfil> {
    let mut p = leer_usuario(hop, appid)?.unwrap_or_default();
    let booleano = || {
        valor
            .parse::<bool>()
            .map_err(|_| ErrorPerfil::Valor(clave.into(), valor.into()))
    };
    match clave {
        "translator" => {
            p.translator = Some(match valor {
                "dxvk" => Traductor::Dxvk,
                "dxmt" => Traductor::Dxmt,
                "d3dmetal" => Traductor::D3dmetal,
                _ => return Err(ErrorPerfil::Valor(clave.into(), valor.into())),
            })
        }
        "wine_canal" => {
            p.wine_canal = Some(match valor {
                "automatica" => CanalWine::Automatica,
                "estable" => CanalWine::Estable,
                "experimental" => CanalWine::Experimental,
                _ => return Err(ErrorPerfil::Valor(clave.into(), valor.into())),
            })
        }
        "show_fps" => p.options.show_fps = Some(booleano()?),
        "performance_mode" => p.options.performance_mode = Some(booleano()?),
        "vsync" => p.options.vsync = Some(booleano()?),
        _ => return Err(ErrorPerfil::Clave(clave.into())),
    }
    p.appid = Some(appid);
    let ruta = usuario(hop, appid);
    if let Some(d) = ruta.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(
        ruta,
        toml::to_string(&p).map_err(|e| ErrorPerfil::Formato(e.to_string()))?,
    )?;
    Ok(())
}

/// `hop profile reset <appid>`: «Restablecer ajustes» borra la capa de usuario (RF-32).
pub fn restablecer(hop: &Hop, appid: u32) -> Result<(), ErrorPerfil> {
    let p = usuario(hop, appid);
    if p.exists() {
        std::fs::remove_file(p)?;
    }
    Ok(())
}
