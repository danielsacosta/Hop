//! Ajustes de la app (RF-40 a RF-42) guardados en `hop.db`, y uso del disco (RF-41).

use hop_model::ajustes::{Ajustes, Almacenamiento};

use crate::Hop;
use crate::state::{self, ErrorEstado};

#[derive(Debug, thiserror::Error)]
pub enum ErrorAjuste {
    #[error("ajuste desconocido: {0}")]
    Clave(String),
    #[error("valor inválido para {0}: {1}")]
    Valor(String, String),
    #[error(transparent)]
    Estado(#[from] ErrorEstado),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Biblioteca(#[from] crate::library::ErrorBiblioteca),
}

/// Valores por defecto: los del canvas (V7).
pub fn leer(hop: &Hop) -> Result<Ajustes, ErrorAjuste> {
    let c = state::abrir(hop)?;
    let b = |k: &str, d: bool| -> Result<bool, ErrorAjuste> {
        Ok(state::ajuste(&c, k)?.map_or(d, |v| v == "true"))
    };
    Ok(Ajustes {
        actualizar_auto: b("actualizar_auto", true)?,
        abrir_al_iniciar: b("abrir_al_iniciar", false)?,
        idioma: state::ajuste(&c, "idioma")?.unwrap_or_else(|| "es".into()),
        telemetria: b("telemetria", false)?,
    })
}

/// `hop settings set <clave> <valor>`.
pub fn fijar(hop: &Hop, clave: &str, valor: &str) -> Result<Ajustes, ErrorAjuste> {
    let invalido = || ErrorAjuste::Valor(clave.into(), valor.into());
    match clave {
        "actualizar_auto" | "abrir_al_iniciar" | "telemetria" => {
            valor.parse::<bool>().map_err(|_| invalido())?;
        }
        // P6: «English» no se habilita hasta tener sus textos.
        "idioma" if valor == "es" => {}
        "idioma" => return Err(invalido()),
        // RF-41: se guarda la carpeta solo si Steam la aceptó como biblioteca.
        "carpeta_juegos" => crate::library::agregar_carpeta(hop, std::path::Path::new(valor))?,
        _ => return Err(ErrorAjuste::Clave(clave.into())),
    }
    if clave == "abrir_al_iniciar" {
        abrir_al_iniciar(hop, valor == "true")?;
    }
    state::fijar_ajuste(&state::abrir(hop)?, clave, valor)?;
    leer(hop)
}

/// Identificador de la app (`tauri.conf.json`), que launchd usa para abrirla.
pub const ID_APP: &str = "com.hop.app";

/// Ruta del LaunchAgent de «Abrir Hop al iniciar la Mac».
pub fn launch_agent(hop: &Hop) -> std::path::PathBuf {
    hop.home.launch_agents().join(format!("{ID_APP}.plist"))
}

/// RF-42: un LaunchAgent con `RunAtLoad` abre Hop al iniciar sesión en la Mac; abre la app por su
/// identificador, así sirve donde sea que esté instalada. Apagarlo borra el archivo.
fn abrir_al_iniciar(hop: &Hop, activo: bool) -> std::io::Result<()> {
    let p = launch_agent(hop);
    if !activo {
        return match std::fs::remove_file(&p) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            r => r,
        };
    }
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(
        &p,
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>Label</key>
	<string>{ID_APP}</string>
	<key>ProgramArguments</key>
	<array>
		<string>/usr/bin/open</string>
		<string>-b</string>
		<string>{ID_APP}</string>
	</array>
	<key>RunAtLoad</key>
	<true/>
</dict>
</plist>
"#
        ),
    )
}

fn tamano(p: &std::path::Path) -> u64 {
    let Ok(m) = std::fs::symlink_metadata(p) else {
        return 0;
    };
    if m.is_dir() {
        std::fs::read_dir(p)
            .map(|rd| rd.filter_map(|e| e.ok()).map(|e| tamano(&e.path())).sum())
            .unwrap_or(0)
    } else {
        m.len()
    }
}

/// `hop settings storage`: juegos instalados (tamaño en disco de Steam) y componentes de Hop
/// (stacks y descargas).
pub fn almacenamiento(hop: &Hop) -> Result<Almacenamiento, ErrorAjuste> {
    let juegos = crate::library::listar(hop)
        .map(|b| {
            b.juegos
                .iter()
                .filter(|j| j.instalado)
                .map(|j| j.tamano_bytes)
                .sum()
        })
        .unwrap_or(0);
    let componentes = tamano(&hop.home.stacks()) + tamano(&hop.home.root().join("descargas"));
    let (libres, total) = disco(hop.home.root());
    let carpeta = state::ajuste(&state::abrir(hop)?, "carpeta_juegos")?
        .map_or_else(|| hop.home.steam(), std::path::PathBuf::from);
    let home = std::env::var("HOME").unwrap_or_default();
    let mostrar = carpeta.display().to_string();
    Ok(Almacenamiento {
        juegos_bytes: juegos,
        componentes_bytes: componentes,
        libres_bytes: libres,
        total_bytes: total,
        carpeta_juegos: if !home.is_empty() && mostrar.starts_with(&home) {
            format!("~{}", &mostrar[home.len()..])
        } else {
            mostrar
        },
    })
}

/// (libres, total) del disco de `p`, con `df -k`.
fn disco(p: &std::path::Path) -> (u64, u64) {
    let Ok(o) = std::process::Command::new("/bin/df")
        .args(["-k", &p.display().to_string()])
        .output()
    else {
        return (0, 0);
    };
    let t = String::from_utf8_lossy(&o.stdout);
    let Some(l) = t.lines().nth(1) else {
        return (0, 0);
    };
    let c: Vec<&str> = l.split_whitespace().collect();
    let kb = |i: usize| c.get(i).and_then(|x| x.parse::<u64>().ok()).unwrap_or(0) * 1024;
    (kb(3), kb(1))
}
