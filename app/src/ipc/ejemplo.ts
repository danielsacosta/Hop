// 5.5: datos de ejemplo del canvas (renderVals de cada fuente). Los usan las pruebas, las capturas
// y `vite --mode e2e`; nunca la app real.
import type { Ajustes, Almacenamiento, Biblioteca, Juego, PerfilResuelto, Run, SteamStatus, VeredictoJuego } from './tipos';

const ahora = 1796040000; // 2026-11-29, el mismo origen que FakeClock
const dia = 86400;

function juego(appid: number, nombre: string, v: VeredictoJuego | null, extra: Partial<Juego> = {}): Juego {
  return {
    appid,
    nombre,
    desarrollador: null,
    genero: null,
    instalado: true,
    tamano_bytes: 8e9,
    minutos_jugados: 120,
    ultima_vez: ahora - 10 * dia,
    favorito: false,
    oculto: false,
    avisar: false,
    veredicto: v,
    por_anticheat: false,
    descarga: null,
    carpeta: `/Hop/Steam/steamapps/common/${nombre}`,
    portada: null,
    ...extra,
  };
}

const descarga = (appid: number, nombre: string, pct: number): Juego =>
  juego(appid, nombre, 'funciona_perfecto', { instalado: false, carpeta: null, ultima_vez: null, minutos_jugados: 0, descarga: { appid, nombre, bytes: pct * 1e7, total: 1e9, porcentaje: pct } });

const noInstalado = (appid: number, nombre: string, v: VeredictoJuego, anticheat = false): Juego =>
  juego(appid, nombre, v, { instalado: false, carpeta: null, ultima_vez: null, minutos_jugados: 0, tamano_bytes: 0, por_anticheat: anticheat });

export const biblioteca: Biblioteca = {
  juegos: [
    juego(1145360, 'Hades', 'funciona_perfecto', { minutos_jugados: 42 * 60, ultima_vez: ahora - dia, desarrollador: 'Supergiant Games', genero: 'Roguelike', tamano_bytes: 15e9 }),
    juego(367520, 'Hollow Knight', 'funciona_perfecto', { favorito: true }),
    juego(1245620, 'Elden Ring', 'jugable', { ultima_vez: ahora - 3 * dia }),
    juego(413150, 'Stardew Valley', 'funciona_perfecto', { favorito: true }),
    juego(1091500, 'Cyberpunk 2077', 'jugable'),
    juego(504230, 'Celeste', 'funciona_perfecto'),
    juego(105600, 'Terraria', 'funciona_perfecto'),
    juego(2000001, 'Valorant', 'no_compatible', { por_anticheat: true }),
    descarga(2379780, 'Balatro', 72),
    descarga(588650, 'Dead Cells', 35),
    descarga(646570, 'Slay the Spire', 8),
    noInstalado(268910, 'Cuphead', 'funciona_perfecto'),
    noInstalado(632470, 'Disco Elysium', 'funciona_perfecto'),
    noInstalado(753640, 'Outer Wilds', 'jugable'),
    noInstalado(304430, 'Inside', 'funciona_perfecto'),
    noInstalado(814380, 'Sekiro', 'jugable'),
    noInstalado(391540, 'Undertale', 'funciona_perfecto'),
    noInstalado(460950, 'Katana ZERO', 'funciona_perfecto'),
    noInstalado(1172470, 'Apex Legends', 'no_compatible', true),
  ],
};

export const steam: SteamStatus = {
  instalado: true,
  sesion: { usuario: 'daniel_acosta', nombre_visible: 'Daniel' },
  corriendo: true,
  descargas: biblioteca.juegos.flatMap((j) => (j.descarga ? [j.descarga] : [])),
};

export function perfil(appid: number): PerfilResuelto {
  return {
    appid,
    stack: 'wine-11.21+d3dmetal-2.0',
    translator: 'd3dmetal',
    translator_recomendado: 'd3dmetal',
    translator_fallback: 'dxvk',
    wine_canal: 'automatica',
    directx: 11,
    env: {},
    dll_overrides: {},
    show_fps: true,
    performance_mode: false,
    vsync: true,
    saves: [],
    personalizado: false,
    origen: {},
  };
}

export const ajustes: Ajustes = { actualizar_auto: true, abrir_al_iniciar: false, idioma: 'es', telemetria: false };

export const almacenamiento: Almacenamiento = {
  juegos_bytes: 234e9,
  componentes_bytes: 31e9,
  libres_bytes: 250e9,
  total_bytes: 512e9,
  carpeta_juegos: '~/Library/Hop/Steam',
};

export function corrida(runId: string): Run {
  return {
    run_id: runId,
    exe: 'Hades.exe',
    args: [],
    stack_id: 'wine-11.21+d3dmetal-2.0',
    bottle_id: 'steam',
    inicio: ahora - (42 * 60 + 13),
    fin: null,
    estado: 'corriendo',
    pid: 1234,
    exit_code: null,
    log: '',
    wine_log: '',
    muestras: [{ t_s: 2533, rss_kb: 3.1 * 1024 * 1024, cpu: 38, fps: 60 }],
    errores: [],
    capturas: [],
    sonda: null,
    hop_commit: null,
  };
}

export const AHORA = ahora;
