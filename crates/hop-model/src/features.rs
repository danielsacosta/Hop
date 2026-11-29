//! Mapa de features (spec 9.2). Es dato: la misma lista usan hop-scan, `covers` de las pruebas,
//! `hop coverage` y el veredicto.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Una feature del mapa con su id completo (`gfx.d3d11`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
pub struct Feature {
    pub id: String,
    pub espacio: String,
    pub bloqueante: bool,
}

/// (espacio, normales, bloqueantes) tal cual 9.2.
const MAPA: &[(&str, &[&str], &[&str])] = &[
    (
        "gfx",
        &[
            "d3d8", "d3d9", "d3d10", "d3d11", "d3d12", "dxgi", "sm2", "sm3", "sm4", "sm5",
        ],
        &[],
    ),
    ("arch", &["i386", "x86_64", "avx", "avx2"], &[]),
    (
        "audio",
        &["xaudio2_7", "xaudio2_9", "dsound", "fmod", "wwise"],
        &[],
    ),
    (
        "input",
        &["xinput1_3", "xinput1_4", "dinput8", "rawinput"],
        &[],
    ),
    ("video", &["mf", "bink", "dshow"], &[]),
    ("runtime", &["vcrun", "dotnet", "physx"], &[]),
    (
        "platform",
        &[
            "steam_api",
            "ea_app",
            "ubisoft_connect",
            "rockstar_launcher",
        ],
        &[],
    ),
    (
        "engine",
        &[
            "unity",
            "ue4",
            "ue5",
            "source",
            "rage",
            "idtech",
            "gamemaker",
            "godot",
        ],
        &[],
    ),
    ("drm", &["denuvo"], &["battleye", "eac_kernel", "vanguard"]),
];

/// Todas las features, en el orden de 9.2.
pub static FEATURES: std::sync::LazyLock<Vec<Feature>> = std::sync::LazyLock::new(|| {
    MAPA.iter()
        .flat_map(|(esp, normales, bloq)| {
            let n = normales.iter().map(move |k| (esp, k, false));
            let b = bloq.iter().map(move |k| (esp, k, true));
            n.chain(b)
        })
        .map(|(esp, k, bloqueante)| Feature {
            id: format!("{esp}.{k}"),
            espacio: (*esp).to_string(),
            bloqueante,
        })
        .collect()
});

pub fn feature(id: &str) -> Option<&'static Feature> {
    FEATURES.iter().find(|f| f.id == id)
}

pub fn es_bloqueante(id: &str) -> bool {
    feature(id).is_some_and(|f| f.bloqueante)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_mapa_tiene_las_45_features_de_9_2() {
        assert_eq!(FEATURES.len(), 45);
        let bloq: Vec<&str> = FEATURES
            .iter()
            .filter(|f| f.bloqueante)
            .map(|f| f.id.as_str())
            .collect();
        assert_eq!(bloq, vec!["drm.battleye", "drm.eac_kernel", "drm.vanguard"]);
    }

    #[test]
    fn los_ids_son_unicos_y_con_punto() {
        let mut ids: Vec<&str> = FEATURES.iter().map(|f| f.id.as_str()).collect();
        assert!(ids.iter().all(|i| i.split('.').count() == 2));
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 45);
    }

    #[test]
    fn denuvo_no_bloquea_y_vanguard_si() {
        assert!(!es_bloqueante("drm.denuvo"));
        assert!(es_bloqueante("drm.vanguard"));
        assert!(feature("gfx.dxgi").is_some());
        assert!(feature("gfx.d3d13").is_none());
    }
}
