//! Steam y biblioteca (RF-01 a RF-16) con los archivos de ejemplo de `fixtures/steam/`, red y
//! procesos falsos. Estado local (8.5) y sus migraciones.
#![allow(clippy::unwrap_used, clippy::expect_used)] // pruebas: un fallo es un pánico con mensaje

use std::path::Path;

use hop_core::{library, state, steam};
use hop_testing::{FakeHttp, HopFalso, stack_falso};

fn copiar(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap();
    for e in std::fs::read_dir(src).unwrap() {
        let e = e.unwrap();
        let d = dst.join(e.file_name());
        if e.path().is_dir() {
            copiar(&e.path(), &d)
        } else {
            std::fs::copy(e.path(), d).unwrap();
        }
    }
}

/// Steam «instalado» en el bottle `steam` con los archivos de ejemplo.
fn con_steam(http: FakeHttp, procesos: &[(u32, &str)]) -> HopFalso {
    let p: Vec<(u32, String)> = procesos.iter().map(|(i, c)| (*i, c.to_string())).collect();
    let f = HopFalso::con(
        move |fp| fp.con_procesos(&p.iter().map(|(i, c)| (*i, c.as_str())).collect::<Vec<_>>()),
        http,
    )
    .unwrap();
    stack_falso(&f.hop.home, "wine-1.0+dxvk-2.0").unwrap();
    hop_core::bottles::crear(
        &f.hop,
        "wine-1.0+dxvk-2.0",
        hop_model::bottle::TipoBottle::Steam,
        None,
    )
    .unwrap();
    copiar(
        &hop_testing::fixtures().join("steam"),
        &steam::carpeta(&f.hop),
    );
    std::fs::write(steam::carpeta(&f.hop).join("Steam.exe"), b"MZ").unwrap();
    f
}

const PORTAL2: &str = r#"{"620":{"success":true,"data":{"name":"Portal 2","developers":["Valve"],"genres":[{"description":"Acción"},{"description":"Aventura"}]}}}"#;

fn tienda() -> FakeHttp {
    FakeHttp::default().con(
        "https://store.steampowered.com/api/appdetails?appids=620&l=spanish",
        PORTAL2.as_bytes().to_vec(),
    )
}

#[test]
fn las_migraciones_crean_el_esquema_una_sola_vez() {
    let f = HopFalso::new().unwrap();
    let c = state::abrir(&f.hop).unwrap();
    assert_eq!(state::version(&c).unwrap(), 1);
    state::migrar(&c).unwrap();
    assert_eq!(state::version(&c).unwrap(), 1);
    state::marcar(&c, 10, "favorite", true).unwrap();
    assert!(state::marcas(&c, 10).unwrap().favorito);
    assert!(!state::marcas(&c, 11).unwrap().favorito);
    assert!(state::marcar(&c, 10, "nada", true).is_err());
}

#[test]
fn las_sesiones_suman_minutos_y_ultima_vez() {
    let f = HopFalso::new().unwrap();
    let c = state::abrir(&f.hop).unwrap();
    let s = state::abrir_sesion(&c, 5, 1000, "run-1").unwrap();
    state::cerrar_sesion(&c, s, 1000 + 600, "salio").unwrap();
    let s = state::abrir_sesion(&c, 5, 5000, "run-2").unwrap();
    state::cerrar_sesion(&c, s, 5000 + 1200, "salio").unwrap();
    assert_eq!(state::uso(&c, 5).unwrap(), (30, Some(6200)));
}

#[test]
fn la_biblioteca_lee_manifiestos_tiempo_jugado_y_descargas() {
    let f = con_steam(tienda(), &[]);
    let b = library::listar(&f.hop).unwrap();
    let hades = b.juegos.iter().find(|j| j.appid == 1145360).unwrap();
    assert!(hades.instalado);
    assert_eq!(
        (
            hades.nombre.as_str(),
            hades.minutos_jugados,
            hades.ultima_vez
        ),
        ("Hades", 2520, Some(1796000000))
    );
    assert_eq!(hades.tamano_bytes, 15032385536);
    assert!(
        hades
            .carpeta
            .as_ref()
            .unwrap()
            .ends_with("steamapps/common/Hades")
    );

    let hk = b.juegos.iter().find(|j| j.appid == 367520).unwrap();
    assert!(!hk.instalado);
    assert_eq!(hk.descarga.as_ref().map(|d| d.porcentaje), Some(35));

    let portal = b.juegos.iter().find(|j| j.appid == 620).unwrap();
    assert!(!portal.instalado);
    assert_eq!(
        (
            portal.nombre.as_str(),
            portal.desarrollador.as_deref(),
            portal.genero.as_deref()
        ),
        ("Portal 2", Some("Valve"), Some("Acción"))
    );
    assert_eq!(b.juegos.len(), 3);

    // La segunda vez los metadatos salen de hop.db, sin red.
    let pedidas = f.http.pedidas().len();
    library::listar(&f.hop).unwrap();
    assert_eq!(
        f.http.pedidas().len(),
        pedidas + 2,
        "solo Hades y Hollow Knight, que no están en la tienda falsa"
    );
}

#[test]
fn sin_red_los_juegos_sin_nombre_quedan_con_su_appid() {
    let f = con_steam(FakeHttp::default(), &[]);
    let b = library::listar(&f.hop).unwrap();
    assert_eq!(
        b.juegos.iter().find(|j| j.appid == 620).unwrap().nombre,
        "App 620"
    );
}

#[test]
fn las_marcas_se_ven_en_la_biblioteca() {
    let f = con_steam(tienda(), &[]);
    let c = state::abrir(&f.hop).unwrap();
    state::marcar(&c, 1145360, "favorite", true).unwrap();
    state::marcar(&c, 620, "hidden", true).unwrap();
    let b = library::listar(&f.hop).unwrap();
    assert!(
        b.juegos
            .iter()
            .find(|j| j.appid == 1145360)
            .unwrap()
            .favorito
    );
    assert!(b.juegos.iter().find(|j| j.appid == 620).unwrap().oculto);
}

#[test]
fn el_estado_de_steam_trae_la_cuenta_y_si_corre() {
    let f = con_steam(
        FakeHttp::default(),
        &[(77, r"C:\Program Files (x86)\Steam\steam.exe -silent")],
    );
    let s = steam::estado(&f.hop).unwrap();
    assert!(s.instalado && s.corriendo);
    let c = s.sesion.unwrap();
    assert_eq!(
        (c.usuario.as_str(), c.nombre_visible.as_str()),
        ("cuenta_de_prueba", "Persona de prueba")
    );
    assert_eq!(s.descargas.len(), 1);
}

#[test]
fn sin_steam_el_estado_dice_no_instalado_y_la_biblioteca_es_error() {
    let f = HopFalso::new().unwrap();
    let s = steam::estado(&f.hop).unwrap();
    assert!(!s.instalado && s.sesion.is_none());
    assert!(matches!(
        library::listar(&f.hop),
        Err(library::ErrorBiblioteca::SinSteam)
    ));
}

#[test]
fn instalar_baja_el_instalador_de_valve_y_lo_corre_en_silencio() {
    let http = FakeHttp::default().con(steam::URL_INSTALADOR, b"MZ instalador".to_vec());
    let f = HopFalso::con(|p| p, http).unwrap();
    stack_falso(&f.hop.home, "wine-1.0+dxvk-2.0").unwrap();
    // FakeProc no instala nada: el instalador «sale bien» pero Steam.exe no aparece.
    let e = steam::instalar(&f.hop, "wine-1.0+dxvk-2.0", &mut |_, _| {}).unwrap_err();
    assert!(e.to_string().contains("código 0"));
    let inst = f
        .proc
        .lanzados()
        .into_iter()
        .find(|c| c.args.iter().any(|a| a.ends_with("SteamSetup.exe")))
        .unwrap();
    assert_eq!(inst.args.last().unwrap(), "/S");
    assert!(
        f.hop.home.steam().join("bottle.toml").exists(),
        "bottle steam creado"
    );
    assert_eq!(f.http.pedidas(), vec![steam::URL_INSTALADOR]);
}

#[test]
fn login_abre_steam_y_las_uris_van_a_steam() {
    let f = con_steam(FakeHttp::default(), &[]);
    steam::login(&f.hop).unwrap();
    steam::uri(&f.hop, "steam://install/620").unwrap();
    let l = f.proc.lanzados();
    let ultimos: Vec<&Vec<String>> = l.iter().rev().take(2).map(|c| &c.args).collect();
    // Pedido del usuario: Steam siempre con su interfaz por software (sin pantalla negra).
    assert!(ultimos[1][0].ends_with("Steam.exe"));
    assert_eq!(&ultimos[1][1..], steam::ARGS_STEAM);
    assert_eq!(
        ultimos[0].last().map(String::as_str),
        Some("steam://install/620")
    );
    assert_eq!(
        &ultimos[0][1..4],
        steam::ARGS_STEAM,
        "también al pedirle una URI"
    );
    let c = l.last().unwrap();
    assert_eq!(c.env["WINEMSYNC"], "1");
    assert_eq!(c.env["MVK_CONFIG_LOG_LEVEL"], "1");
}

#[test]
fn logout_borra_la_sesion_recordada() {
    let f = con_steam(FakeHttp::default(), &[]);
    steam::logout(&f.hop).unwrap();
    assert!(
        !steam::carpeta(&f.hop)
            .join("config/loginusers.vdf")
            .exists()
    );
    assert!(steam::cuenta(&f.hop).unwrap().is_none());
    assert!(
        f.proc
            .lanzados()
            .iter()
            .any(|c| c.args.starts_with(&["reg".into(), "delete".into()]))
    );
}
