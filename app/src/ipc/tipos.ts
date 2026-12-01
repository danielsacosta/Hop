// Generado por `cargo xtask schemas` desde hop-model. No se edita a mano (spec 12.5).

export type ErrorSalida = { code: string, message: string, };

export type Version = { version: string, };

export type Feature = { id: string, espacio: string, bloqueante: boolean, };

export type Traductor = "dxvk" | "dxmt" | "d3dmetal";

export type Componente = { nombre: string, version: string, url: string, sha256: string, 
/**
 * Carpeta dentro del stack donde se extrae.
 */
destino: string, 
/**
 * Copias `[origen, destino]` (relativas al stack) que se hacen después de extraer, para que
 * un traductor reemplace las DLL de Wine dentro del stack.
 */
fusionar?: Array<[string, string]>, };

export type Stack = { id: string, wine: string, traductor: Traductor, version_traductor: string, 
/**
 * Ruta del binario `wine`, relativa a la carpeta del stack.
 */
wine_bin: string, componentes: Array<Componente>, };

export type StackList = { stacks: Array<Stack>, };

export type StackInstall = { stack: Stack, 
/**
 * `true` si ya estaba instalado: un stack nunca se reinstala ni se edita (Regla 4).
 */
ya_estaba: boolean, };

export type TipoBottle = "steam" | "game" | "probe";

export type Bottle = { bottle_id: string, stack_id: string, 
/**
 * Sube al restablecer o cambiar de stack (8.2).
 */
version: number, kind: TipoBottle, 
/**
 * Ruta absoluta del prefijo (`WINEPREFIX`).
 */
prefijo: string, 
/**
 * Ruta absoluta de `drive_c`.
 */
drive_c: string, 
/**
 * Partidas guardadas conocidas además de las carpetas estándar, en rutas de Windows (8.3 `[saves]`).
 */
partidas: Array<string>, };

export type BottleBorrado = { bottle_id: string, };

export type FinRun = "corriendo" | "salio" | "vivo_al_final" | "timeout" | "forzado";

export type Muestra = { t_s: number, rss_kb: number, cpu: number, 
/**
 * FPS del último reporte de MoltenVK (P4, solo con DXVK); las corridas viejas no lo traen.
 */
fps: number | null, };

export type Run = { run_id: string, 
/**
 * Ruta del ejecutable de Windows.
 */
exe: string, args: Array<string>, stack_id: string, bottle_id: string, 
/**
 * Segundos Unix.
 */
inicio: number, fin: number | null, estado: FinRun, pid: number | null, exit_code: number | null, 
/**
 * Salida estándar del proceso.
 */
log: string, 
/**
 * Salida de error de Wine (canal `err:`).
 */
wine_log: string, muestras: Array<Muestra>, 
/**
 * Líneas `err:` de Wine (las primeras 50).
 */
errores: Array<string>, 
/**
 * PNG de cada `hop capture`.
 */
capturas: Array<string>, 
/**
 * Si el exe es una sonda (`hop-probe-*`), su resultado con los oráculos aplicados (10.3).
 */
sonda: ResultadoSonda | null, 
/**
 * Commit de Hop que hizo la corrida (F16: historial por commit); las viejas no lo traen.
 */
hop_commit: string | null, };

export type Diagnostico = { run_id: string, appid: number, hop_version: string, 
/**
 * Commit con el que se compiló Hop, si se conoce.
 */
hop_commit: string | null, 
/**
 * Versión de macOS (`SystemVersion.plist`).
 */
macos: string | null, stack_id: string, perfil: PerfilResuelto, 
/**
 * Variables de entorno que Hop agregó al lanzar (perfil, opciones de V4, P4).
 */
entorno: { [key in string]?: string }, exe: string, scan: Scan | null, 
/**
 * Si el cliente de Steam ya corría al pulsar «Jugar».
 */
steam_corriendo: boolean, 
/**
 * Pedido del usuario: el juego se abre por Steam (`steam://rungameid`), que instala lo que
 * falte y abre su launcher (EA app, Ubisoft Connect, Rockstar…). Falso en diagnósticos viejos.
 */
por_steam: boolean, 
/**
 * Logs para leer: el de Wine de esta corrida y los del cliente de Steam.
 */
logs: Array<string>, 
/**
 * Lo que pasó al terminar (vacío mientras corre).
 */
fin: FinDiagnostico | null, };

export type ResultadoPrueba = { 
/**
 * `L2`, `L4` o `L5`.
 */
nivel: string, 
/**
 * Id de la prueba (`d3d11:d3d11`, una traza o un appid).
 */
id: string, arch: string, stack_id: string, run_id: string, covers: Array<string>, estado: EstadoPrueba, 
/**
 * Métricas con nombre (`fallas`, `ejecutadas`, `ssim`, `fps_p50`…).
 */
metricas: { [key in string]?: number }, detalle: string, };

export type Conformance = { stack_id: string, resultados: Array<ResultadoPrueba>, };

export type FilaResultado = { 
/**
 * Commit de Hop; vacío si la corrida no lo registró.
 */
commit: string, 
/**
 * Segundos Unix del inicio de la corrida.
 */
fecha: number, 
/**
 * `L2`, `L3`, `L4` o `L5`.
 */
nivel: string, prueba: string, arch: string, stack_id: string, estado: EstadoPrueba, metricas: { [key in string]?: number }, run_id: string, };

export type Historial = { filas: Array<FilaResultado>, };

export type Reporte = { appid: number, stack_id: string, traductor: Traductor | null, 
/**
 * Si el usuario cambió algo del perfil recomendado.
 */
perfil_personalizado: boolean, hop_version: string, 
/**
 * Veredicto del oráculo genérico de la sesión (10.6).
 */
veredicto: EstadoPrueba, fps_p50: number | null, duracion_s: number, };

export type ReporteOut = { reporte: Reporte, enviado: boolean, };

export type FilaMapa = { appid: number, stack_id: string, reportes: number, verdes: number, rojos: number, fps_p50: number | null, };

export type MapaTelemetria = { filas: Array<FilaMapa>, };

export type FinDiagnostico = { estado: FinRun, exit_code: number | null, duracion_s: number, 
/**
 * V6 «El juego se cerró al iniciar».
 */
cerro_al_iniciar: boolean, fps_ultimo: number | null, 
/**
 * Líneas `err:` de Wine (las primeras 50).
 */
errores: Array<string>, 
/**
 * DLL que Wine no encontró (`err:module:import_dll` y parecidos), la causa más común.
 */
dll_faltantes: Array<string>, 
/**
 * Reportes de fallo de macOS de Wine creados durante la corrida.
 */
reportes_de_fallo: Array<string>, 
/**
 * Launchers de terceros que corrieron durante la partida (`EADesktop.exe`, `upc.exe`…).
 */
launchers: Array<string>, 
/**
 * Por qué no arrancó, si el juego nunca apareció.
 */
motivo: string | null, };

export type Ventana = { id: number, titulo: string, };

export type CaptureOut = { run_id: string, png: string, 
/**
 * Bits de entropía de la luminancia de la captura (oráculo «Pantalla válida», 10.6).
 */
entropia: number, 
/**
 * Hash perceptual de la captura en hexadecimal (`phash:<hex>` en un script de L5, 11.6).
 */
phash: string, ventanas: Array<Ventana>, vivo: boolean, };

export type Scan = { exe: string, 
/**
 * `i386` o `x86_64`.
 */
arquitectura: string, 
/**
 * Feature `engine.*` detectada, si hay.
 */
motor: string | null, 
/**
 * Ids de 9.2, ordenados.
 */
features: Array<string>, 
/**
 * Las de `features` que son bloqueantes.
 */
bloqueantes: Array<string>, };

export type Opciones = { show_fps: boolean | null, performance_mode: boolean | null, vsync: boolean | null, };

export type Partidas = { paths: Array<string>, };

export type CanalWine = "automatica" | "estable" | "experimental";

export type Perfil = { schema_version: number, appid: number | null, stack: string | null, 
/**
 * Motor gráfico elegido por el usuario en V4; gana sobre el traductor del `stack`.
 */
translator: Traductor | null, 
/**
 * El que ofrece V6 paso 1.
 */
translator_fallback: Traductor | null, wine_canal: CanalWine | null, directx: number | null, env?: { [key in string]?: string }, dll_overrides?: { [key in string]?: string }, options: Opciones, saves: Partidas, };

export type Perfiles = { schema_version: number, 
/**
 * Capa base por traductor.
 */
base: { [key in string]?: Perfil }, 
/**
 * Capa de juego por appid.
 */
juegos: { [key in string]?: Perfil }, };

export type Capa = "defecto" | "base" | "juego" | "usuario";

export type PerfilResuelto = { appid: number, stack: string, translator: Traductor, 
/**
 * El traductor sin la capa de usuario: el que V4 marca «(recomendado)» (P11).
 */
translator_recomendado: Traductor, translator_fallback: Traductor | null, wine_canal: CanalWine, directx: number | null, env: { [key in string]?: string }, dll_overrides: { [key in string]?: string }, show_fps: boolean, performance_mode: boolean, vsync: boolean, saves: Array<string>, 
/**
 * `true` si hay capa de usuario: V3 «Personalizada» (P12), V4 sin «perfil recomendado».
 */
personalizado: boolean, origen: { [key in string]?: Capa }, };

export type PerfilesActualizados = { juegos: number, 
/**
 * `false` si no hubo red y se usa la caché (RNF-06).
 */
descargado: boolean, };

export type Veredicto = { oraculo: string, verde: boolean, detalle: string, };

export type EstadoPrueba = "verde" | "inestable" | "pendiente_runner" | "sin_stack" | "rojo" | "sin_prueba_local" | "sin_prueba";

export type ResultadoSonda = { probe: string, arch: string, stack_id: string, 
/**
 * `covers` de la sonda más la feature de su arquitectura (10.3.1).
 */
covers: Array<string>, estado: EstadoPrueba, oraculos: Array<Veredicto>, fps_p50: number | null, fps_p1: number | null, detalle: string, };

export type CoberturaFeature = { id: string, bloqueante: boolean, 
/**
 * Pruebas que la cubren, como `sonda@arquitectura`.
 */
pruebas: Array<string>, estado: EstadoPrueba, 
/**
 * Juegos de la biblioteca o carpeta que la usan (con `--library` o `--dir`).
 */
juegos: number | null, };

export type Cobertura = { 
/**
 * Stack evaluado; `None` toma el mejor resultado de cualquier stack.
 */
stack_id: string | null, features: Array<CoberturaFeature>, verdes: number, total: number, 
/**
 * Juegos escaneados y cuántos tienen todas sus features en verde (con `--library` o `--dir`).
 */
juegos: number | null, juegos_en_verde: number | null, };

export type Cuenta = { usuario: string, nombre_visible: string, };

export type Descarga = { appid: number, nombre: string, bytes: number, total: number, 
/**
 * 0 a 100.
 */
porcentaje: number, };

export type SteamStatus = { instalado: boolean, sesion: Cuenta | null, corriendo: boolean, descargas: Array<Descarga>, };

export type VeredictoJuego = "funciona_perfecto" | "jugable" | "deberia_funcionar" | "no_compatible";

export type Juego = { appid: number, nombre: string, desarrollador: string | null, genero: string | null, instalado: boolean, tamano_bytes: number, minutos_jugados: number, 
/**
 * Segundos Unix; `None` si nunca se jugó.
 */
ultima_vez: number | null, favorito: boolean, oculto: boolean, avisar: boolean, 
/**
 * `None` mientras no hay datos para decidir (P5).
 */
veredicto: VeredictoJuego | null, 
/**
 * `true` si el «No compatible» es por un anticheat (5.6: «Anti-cheat: no compatible»).
 */
por_anticheat: boolean, descarga: Descarga | null, 
/**
 * Carpeta del juego, si está instalado.
 */
carpeta: string | null, 
/**
 * URL de su portada, de `appinfo.vdf` de Steam (pedido del usuario: la imagen precisa; en
 * los juegos recientes la ruta lleva un hash). `None` si Steam no la conoce.
 */
portada: string | null, };

export type Biblioteca = { juegos: Array<Juego>, };

export type AccionSteam = { accion: string, detalle: string, };

export type Ajustes = { 
/**
 * «Actualizar automáticamente» (solo cuando no se está jugando).
 */
actualizar_auto: boolean, 
/**
 * «Abrir Hop al iniciar la Mac».
 */
abrir_al_iniciar: boolean, 
/**
 * `es` o `en` (P6: solo `es` tiene textos).
 */
idioma: string, 
/**
 * Reportes opt-in (RF-53).
 */
telemetria: boolean, };

export type Almacenamiento = { juegos_bytes: number, componentes_bytes: number, 
/**
 * Bytes libres en el disco de `HOP_HOME`.
 */
libres_bytes: number, 
/**
 * Bytes totales del disco de `HOP_HOME`.
 */
total_bytes: number, 
/**
 * Carpeta de juegos de Steam, como la muestra V7 (`~/Library/Hop/Steam`).
 */
carpeta_juegos: string, };
