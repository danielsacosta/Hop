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

/// `appinfo.vdf` v28 mínimo: por app (appid, [(clave, valor)]) dentro de `appinfo/common`; un
/// valor que empieza con `{` es la sección `{"english": ruta}`.
fn appinfo_v28(apps: &[(u32, &[(&str, &str)])]) -> Vec<u8> {
    fn texto(o: &mut Vec<u8>, k: &str, v: &str) {
        o.push(1);
        o.extend(k.as_bytes());
        o.push(0);
        o.extend(v.as_bytes());
        o.push(0);
    }
    fn seccion(o: &mut Vec<u8>, k: &str) {
        o.push(0);
        o.extend(k.as_bytes());
        o.push(0);
    }
    let mut d = Vec::new();
    d.extend(0x0756_4428u32.to_le_bytes());
    d.extend(1u32.to_le_bytes());
    for (id, campos) in apps {
        let mut kv = Vec::new();
        seccion(&mut kv, "appinfo");
        seccion(&mut kv, "common");
        for (k, v) in *campos {
            if let Some(ruta) = v.strip_prefix('{') {
                seccion(&mut kv, k);
                texto(&mut kv, "english", ruta);
                kv.push(8);
            } else {
                texto(&mut kv, k, v);
            }
        }
        kv.extend([8, 8, 8]);
        d.extend(id.to_le_bytes());
        d.extend(((60 + kv.len()) as u32).to_le_bytes());
        d.extend([0u8; 60]);
        d.extend(kv);
    }
    d.extend(0u32.to_le_bytes());
    d
}

#[test]
fn nombre_tipo_y_portada_salen_de_appinfo_de_steam() {
    // Pedido del usuario: nombre e imagen precisos; lo que no es un juego no se lista.
    let f = con_steam(FakeHttp::default(), &[]);
    let s = steam::carpeta(&f.hop);
    // Hollow Knight (367520) pasa a ser una herramienta y Portal 2 (620), sin tienda, toma el
    // nombre y la portada con hash de appinfo; Hades conserva el nombre de su manifiesto.
    let d = appinfo_v28(&[
        (367520, &[("name", "Herramienta"), ("type", "Tool")]),
        (
            620,
            &[
                ("name", "Portal 2"),
                ("type", "Game"),
                ("header_image", "{abc123/header.jpg"),
            ],
        ),
        (1145360, &[("name", "Hades (appinfo)"), ("type", "game")]),
    ]);
    std::fs::create_dir_all(s.join("appcache")).unwrap();
    std::fs::write(s.join("appcache/appinfo.vdf"), d).unwrap();
    let b = library::listar(&f.hop).unwrap();
    assert!(
        b.juegos.iter().all(|j| j.appid != 367520),
        "una herramienta no se lista"
    );
    let portal = b.juegos.iter().find(|j| j.appid == 620).unwrap();
    assert_eq!(portal.nombre, "Portal 2");
    assert_eq!(
        portal.portada.as_deref(),
        Some("https://shared.steamstatic.com/store_item_assets/steam/apps/620/abc123/header.jpg")
    );
    let hades = b.juegos.iter().find(|j| j.appid == 1145360).unwrap();
    assert_eq!(hades.nombre, "Hades");
}

/// `packageinfo.vdf` v28 mínimo con (paquete, appids).
fn packageinfo_v28(lista: &[(u32, &[u32])]) -> Vec<u8> {
    let mut d = Vec::new();
    d.extend(0x0656_5528u32.to_le_bytes());
    d.extend(1u32.to_le_bytes());
    for (id, apps) in lista {
        d.extend(id.to_le_bytes());
        d.extend([0u8; 32]);
        d.push(0);
        d.extend(id.to_string().as_bytes());
        d.push(0);
        d.push(0);
        d.extend(b"appids\0");
        for (i, a) in apps.iter().enumerate() {
            d.push(2);
            d.extend(i.to_string().as_bytes());
            d.push(0);
            d.extend(a.to_le_bytes());
        }
        d.extend([8, 8, 8]);
    }
    d.extend(u32::MAX.to_le_bytes());
    d
}

#[test]
fn los_juegos_de_la_cuenta_salen_de_sus_paquetes_aunque_nunca_se_jugaran() {
    // Pedido del usuario: Need for Speed estaba en su Steam y no en No instalados.
    let f = con_steam(FakeHttp::default(), &[]);
    let s = steam::carpeta(&f.hop);
    std::fs::create_dir_all(s.join("appcache")).unwrap();
    std::fs::write(
        s.join("appcache/appinfo.vdf"),
        appinfo_v28(&[
            (
                1262560,
                &[("name", "Need for Speed™ Most Wanted"), ("type", "Game")],
            ),
            (1271370, &[("name", "Paquete de autos"), ("type", "DLC")]),
            (440, &[("name", "Team Fortress 2"), ("type", "Game")]),
        ]),
    )
    .unwrap();
    // El paquete 0 (gratuito de Steam) no cuenta; 999 no está en appinfo: tipo desconocido.
    std::fs::write(
        s.join("appcache/packageinfo.vdf"),
        packageinfo_v28(&[(0, &[440]), (438992, &[1262560, 1271370, 999])]),
    )
    .unwrap();
    let b = library::listar(&f.hop).unwrap();
    let nfs = b.juegos.iter().find(|j| j.appid == 1262560).unwrap();
    assert!(!nfs.instalado);
    assert_eq!(nfs.nombre, "Need for Speed™ Most Wanted");
    for (id, por) in [
        (1271370, "un DLC"),
        (999, "de tipo desconocido"),
        (440, "del paquete gratuito"),
    ] {
        assert!(b.juegos.iter().all(|j| j.appid != id), "no lista uno {por}");
    }
    assert_eq!(b.juegos.len(), 4, "los 3 del ejemplo y Need for Speed");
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
        &ultimos[0][1..=steam::ARGS_STEAM.len()],
        steam::ARGS_STEAM,
        "también al pedirle una URI"
    );
    let c = l.last().unwrap();
    assert_eq!(c.env["WINEMSYNC"], "1");
    assert_eq!(c.env["MVK_CONFIG_LOG_LEVEL"], "1");
    assert!(
        steam::ARGS_STEAM.contains(&"-noverifyfiles"),
        "sin verificar, Steam reemplazaría el envoltorio de steamwebhelper"
    );
}

/// Un exe PE mínimo con su máquina (0x8664 x86-64, 0x14c i386) en la cabecera.
fn pe(maquina: u16) -> Vec<u8> {
    // Del tamaño de uno de Valve (varios MB), no de un envoltorio.
    let mut v = vec![0u8; 2 << 20];
    v[0] = b'M';
    v[1] = b'Z';
    v[0x3c] = 0x80;
    v[0x80..0x84].copy_from_slice(b"PE\0\0");
    v[0x84..0x86].copy_from_slice(&maquina.to_le_bytes());
    v
}

#[test]
fn el_envoltorio_de_steamwebhelper_reemplaza_al_de_valve_segun_su_arquitectura() {
    // Pedido del usuario: la interfaz de Steam se veía negra; el envoltorio la arregla.
    let f = con_steam(FakeHttp::default(), &[]);
    let cef = steam::carpeta(&f.hop).join("bin/cef");
    for (d, m) in [("cef.win64", 0x8664), ("cef.win7", 0x14c)] {
        std::fs::create_dir_all(cef.join(d)).unwrap();
        std::fs::write(cef.join(d).join("steamwebhelper.exe"), pe(m)).unwrap();
    }
    assert_eq!(steam::asegurar_webhelper(&f.hop).unwrap(), 2);
    for (d, m, nuestro) in [
        ("cef.win64", 0x8664, steam::WEBHELPER_64),
        ("cef.win7", 0x14c, steam::WEBHELPER_32),
    ] {
        let dir = cef.join(d);
        assert_eq!(
            std::fs::read(dir.join("steamwebhelper.exe")).unwrap(),
            nuestro
        );
        assert_eq!(
            std::fs::read(dir.join(steam::WEBHELPER_REAL)).unwrap(),
            pe(m)
        );
    }
    // Ya puesto: no se toca de nuevo (no se pierde el de Valve).
    assert_eq!(steam::asegurar_webhelper(&f.hop).unwrap(), 0);
    assert_eq!(
        std::fs::read(cef.join("cef.win64").join(steam::WEBHELPER_REAL)).unwrap(),
        pe(0x8664)
    );
    // Una actualización de Steam trae otro steamwebhelper.exe: pasa a ser el real.
    let nuevo = [pe(0x8664), b"v2".to_vec()].concat();
    std::fs::write(cef.join("cef.win64/steamwebhelper.exe"), &nuevo).unwrap();
    assert_eq!(steam::asegurar_webhelper(&f.hop).unwrap(), 1);
    assert_eq!(
        std::fs::read(cef.join("cef.win64").join(steam::WEBHELPER_REAL)).unwrap(),
        nuevo
    );
}

#[test]
fn abrir_steam_pone_el_envoltorio_antes_de_lanzarlo() {
    let f = con_steam(FakeHttp::default(), &[]);
    let d = steam::carpeta(&f.hop).join("bin/cef/cef.win64");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("steamwebhelper.exe"), pe(0x8664)).unwrap();
    steam::login(&f.hop).unwrap();
    assert_eq!(
        std::fs::read(d.join("steamwebhelper.exe")).unwrap(),
        steam::WEBHELPER_64
    );
}

#[test]
fn sin_cef_todavia_no_hay_nada_que_envolver() {
    let f = con_steam(FakeHttp::default(), &[]);
    assert_eq!(steam::asegurar_webhelper(&f.hop).unwrap(), 0);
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

#[test]
fn la_primera_actualizacion_corre_steam_sin_parametros_y_no_espera_para_siempre() {
    // Pedido del usuario: sin pantalla negra desde el primer inicio.
    let f = con_steam(
        FakeHttp::default(),
        &[(7, "C:\\Program Files (x86)\\Steam\\Steam.exe")],
    );
    let antes = f.proc.lanzados().len();
    // FakeProc no actualiza nada y Steam «sigue corriendo»: se rinde a los 15 min del reloj falso.
    assert!(!steam::primera_actualizacion(&f.hop).unwrap());
    let l = f.proc.lanzados();
    assert_eq!(l.len() - antes, 1, "un solo intento: no se cayó");
    let c = l.last().unwrap();
    assert!(c.args[0].ends_with("Steam.exe"));
    assert_eq!(c.args.len(), 1, "con parámetros se cae la actualización");
}

#[test]
fn si_steam_se_cae_en_la_primera_actualizacion_se_reintenta() {
    let f = con_steam(FakeHttp::default(), &[(9, "winedbg --auto 388 340")]);
    let antes = f.proc.lanzados().len();
    assert!(!steam::primera_actualizacion(&f.hop).unwrap());
    let nuevos: Vec<_> = f.proc.lanzados().into_iter().skip(antes).collect();
    let steams = nuevos
        .iter()
        .filter(|c| c.args.first().is_some_and(|a| a.ends_with("Steam.exe")))
        .count();
    let kills = nuevos
        .iter()
        .filter(|c| c.program.ends_with("wineserver") && c.args == ["-k"])
        .count();
    assert_eq!(steams as u32, steam::INTENTOS_ACTUALIZACION);
    assert_eq!(kills as u32, steam::INTENTOS_ACTUALIZACION);
}

#[test]
fn ya_actualizado_solo_pone_el_envoltorio() {
    let f = con_steam(FakeHttp::default(), &[]);
    let s = steam::carpeta(&f.hop);
    std::fs::create_dir_all(s.join("bin/cef/cef.win64")).unwrap();
    std::fs::write(s.join("bin/cef/cef.win64/steamwebhelper.exe"), pe(0x8664)).unwrap();
    std::fs::create_dir_all(s.join("logs")).unwrap();
    std::fs::write(s.join("logs/webhelper.txt"), "").unwrap();
    let antes = f.proc.lanzados().len();
    assert!(steam::primera_actualizacion(&f.hop).unwrap());
    assert_eq!(f.proc.lanzados().len(), antes, "no lanza Steam");
    assert_eq!(
        std::fs::read(s.join("bin/cef/cef.win64/steamwebhelper.exe")).unwrap(),
        steam::WEBHELPER_64
    );
}

#[test]
fn un_steam_abierto_sin_envoltorio_se_reinicia_al_ponerlo() {
    let f = con_steam(
        FakeHttp::default(),
        &[(7, "C:\\Program Files (x86)\\Steam\\steam.exe")],
    );
    let d = steam::carpeta(&f.hop).join("bin/cef/cef.win64");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("steamwebhelper.exe"), pe(0x8664)).unwrap();
    let antes = f.proc.lanzados().len();
    steam::login(&f.hop).unwrap();
    let nuevos: Vec<Vec<String>> = f
        .proc
        .lanzados()
        .into_iter()
        .skip(antes)
        .map(|c| c.args)
        .collect();
    assert_eq!(nuevos.len(), 2);
    assert_eq!(nuevos[0].last().map(String::as_str), Some("-shutdown"));
    assert!(nuevos[1][0].ends_with("Steam.exe"));
    // Con el envoltorio ya puesto no se vuelve a cerrar.
    steam::login(&f.hop).unwrap();
    assert_eq!(f.proc.lanzados().len(), antes + 3);
}

#[test]
fn el_envoltorio_de_otra_version_de_hop_se_reemplaza_sin_tocar_el_de_valve() {
    let f = con_steam(FakeHttp::default(), &[]);
    let d = steam::carpeta(&f.hop).join("bin/cef/cef.win64");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join(steam::WEBHELPER_REAL), pe(0x8664)).unwrap();
    std::fs::write(d.join("steamwebhelper.exe"), b"MZ envoltorio viejo").unwrap();
    assert_eq!(steam::asegurar_webhelper(&f.hop).unwrap(), 1);
    assert_eq!(
        std::fs::read(d.join("steamwebhelper.exe")).unwrap(),
        steam::WEBHELPER_64
    );
    assert_eq!(
        std::fs::read(d.join(steam::WEBHELPER_REAL)).unwrap(),
        pe(0x8664)
    );
}

// Pedido del usuario: el bottle de Steam de antes pasa al stack que reemplaza al suyo antes de
// abrir Steam (cerrándolo si corre con el Wine viejo), para que el arreglo del Wine le llegue.
#[test]
fn abrir_steam_pasa_su_bottle_al_stack_que_reemplaza_al_retirado() {
    let f = HopFalso::con(
        |fp| fp.con_procesos(&[(7, "C:\\Program Files (x86)\\Steam\\Steam.exe")]),
        FakeHttp::default(),
    )
    .unwrap();
    let (viejo, nuevo) = ("wine-11.21+dxvk-1.10.3", "wine-11.21-hop2+dxvk-1.10.3");
    stack_falso(&f.hop.home, viejo).unwrap();
    stack_falso(&f.hop.home, nuevo).unwrap();
    hop_core::bottles::crear(&f.hop, viejo, hop_model::bottle::TipoBottle::Steam, None).unwrap();
    copiar(
        &hop_testing::fixtures().join("steam"),
        &steam::carpeta(&f.hop),
    );
    std::fs::write(steam::carpeta(&f.hop).join("Steam.exe"), b"MZ").unwrap();
    steam::login(&f.hop).unwrap();
    let l = f.proc.lanzados();
    let pos =
        |pred: &dyn Fn(&hop_core::ports::CommandSpec) -> bool| l.iter().position(pred).unwrap();
    let cierre = pos(&|c| c.args.last().is_some_and(|a| a == "-shutdown"));
    let wb = pos(&|c| c.args == ["wineboot", "-u"]);
    let abre = l.len() - 1;
    assert!(cierre < wb && wb < abre, "{l:?}");
    assert!(l[cierre].program.to_string_lossy().contains(viejo));
    assert!(l[abre].program.to_string_lossy().contains(nuevo));
    assert_eq!(
        hop_core::bottles::leer(&f.hop, "steam").unwrap().stack_id,
        nuevo
    );
}
