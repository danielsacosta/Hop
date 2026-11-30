<div align="center">

# Hop

**Tus juegos de Steam para Windows, en tu Mac con Apple Silicon. Sin configurar nada.**

Rust · Tauri 2 · TypeScript + React · Wine (WoW64) · DXVK · DXMT · D3DMetal

[Especificación](spec/README.md) · [Diseño](spec/diseno/README.md) · [Fases](spec/14-fases.md) · [Licencia](LICENSE)

</div>

---

> **Estado:** especificación 0.1 terminada; todavía no hay código. La construcción empieza por la feature F01 de [spec/14-fases.md](spec/14-fases.md). Este README describe cómo **va a funcionar** Hop según la spec, que es la fuente de verdad.

## Qué es Hop

Hop es una app de escritorio para macOS que corre juegos de Steam hechos para Windows. Por debajo usa **Wine** en modo WoW64 y un **traductor gráfico** que convierte Direct3D en Metal. El traductor se elige por juego. El usuario solo ve su biblioteca, un veredicto de compatibilidad por juego y un botón **Jugar**.

Lo que lo diferencia de otros launchers basados en Wine es **cómo decide qué funciona**. Hop no prueba los juegos uno por uno: prueba las *features* que los juegos usan (D3D11, XAudio2, XInput, AVX2, Unreal 4…). Con esas pruebas predice si un juego va a funcionar **antes de haberlo corrido**. Los juegos reales solo confirman la predicción.

| | |
| --- | --- |
| Plataforma | macOS 14 o superior, Apple Silicon (M1 en adelante) |
| Juegos | Steam para Windows, de 32 y 64 bits, Direct3D 9 a 12 |
| Fuera de alcance (v1) | Macs con Intel, tiendas que no sean Steam y juegos con anticheat de kernel (BattlEye, EasyAntiCheat en modo kernel, Vanguard) |

## Cómo funciona

### Capas

Cada capa solo habla con la que tiene debajo. Hop escribe las tres de arriba. Las dos de abajo son dependencias: se configuran, pero no se modifican.

```mermaid
flowchart TB
    UI["<b>Interfaz</b> · Tauri 2 + React<br/>solo muestra estado y llama comandos por IPC"]
    CORE["<b>hop-core</b> · Rust + tokio<br/>única pieza que toca Wine, Steam y el disco"]
    SCAN["<b>hop-scan</b><br/>analiza el .exe sin ejecutarlo"]
    RT["<b>Runtime de Windows</b><br/>Wine WoW64 · DXVK + MoltenVK · DXMT · D3DMetal"]
    OS["<b>macOS</b><br/>Rosetta 2 · Metal · Game Mode"]
    CLI["<b>hop</b> (CLI)<br/>misma API que la interfaz"]

    UI --> CORE
    CLI --> CORE
    CORE --> SCAN
    CORE --> RT
    RT --> OS
```

| Pieza | Responsabilidad |
| --- | --- |
| **Interfaz** | Biblioteca, detalle y ajustes por juego, juego en ejecución con métricas en vivo, recuperación de errores y ajustes de la app. No toca archivos ni procesos |
| **hop-core** | `library` (lee la biblioteca de Steam) · `steam` (instala y controla el cliente) · `stacks` · `bottles` · `profiles` · `launcher` · `metrics` · `capture` · `state` · `verdict` · `telemetry` |
| **hop-scan** | Saca el *vector de features* de un juego: arquitectura e imports del PE (con goblin), motor por archivos firma (`UnityPlayer.dll`, `*-Win64-Shipping.exe`…) y DRM |
| **hop** (CLI) | Expone **todo** lo que hace la interfaz, con salida JSON. Las pruebas y el agente solo usan esta vía, nunca clics |

### Conceptos clave

- **Stack.** Una combinación inmutable de Wine, un traductor y sus versiones exactas, con un id como `wine-10.x+dxvk-2.x`. Cambiar una versión crea un stack nuevo, así que cualquier resultado de prueba se puede reproducir.
- **Bottle.** Un prefijo de Wine (un `C:\` simulado) creado con un stack fijo. Hay uno para el cliente de Steam y uno por juego. Los bottles se pueden versionar y clonar, y al restablecerlos **nunca se borran las partidas guardadas**.
- **Perfil.** Configuración en TOML que se resuelve en tres capas, y la última gana: **base** (por traductor) → **juego** (repo `hop-profiles`) → **usuario** (lo que cambias en «Ajustes del juego»).

```toml
# hop-profiles/games/1145360.toml (Hades)
schema_version = 1
appid = 1145360
stack = "wine-10.x+d3dmetal-2.x"
translator_fallback = "dxvk"     # lo que ofrece la pantalla de error, paso 1
directx = 11

[options]
vsync = true
```

### Qué pasa al pulsar «Jugar»

```mermaid
sequenceDiagram
    actor U as Usuario
    participant UI as Interfaz
    participant C as hop-core
    participant W as Wine + traductor
    U->>UI: Jugar
    UI->>C: run(appid)
    C->>C: ¿feature bloqueante? → «No compatible», no lanza
    C->>C: resuelve perfil (base → juego → usuario)
    C->>C: prepara el bottle del juego con su stack
    C->>W: lanza con WINEPREFIX, overrides de DLL y entorno del traductor
    loop mientras corre
        W-->>C: proceso, log, frametimes
        C-->>UI: FPS, CPU, memoria (eventos)
    end
    alt termina con error al iniciar
        C-->>UI: código 20 + registro técnico
        UI->>U: 1 cambiar motor gráfico · 2 verificar archivos · 3 restablecer entorno
    else sesión normal
        C->>C: guarda la sesión (tiempo jugado, última vez)
    end
```

### Primer arranque

1. **Entorno de compatibilidad**: se instala el stack recomendado. Hop lo descarga y comprueba el sha256 de cada archivo.
2. **Steam**: el cliente de Steam para Windows se descarga directamente desde Valve y se instala en su propio bottle.
3. **Inicio de sesión**: ocurre en la ventana de Steam. **Hop nunca pide, ve ni guarda tu contraseña ni el código de Steam Guard.**

Después Hop lee `libraryfolders.vdf` y los `appmanifest_*.acf`, y muestra tus juegos instalados y los de tu cuenta que todavía no están en la Mac. Si pulsas **Instalar**, Steam descarga el juego y Hop lo agrega solo, con el perfil recomendado.

### Perfiles firmados

```mermaid
flowchart LR
    CAMBIO["cambio en hop-profiles<br/>(persona o agente)"] --> VAL["cargo xtask perfiles:<br/>valida y firma"] --> PAGES["push a GitHub Pages"]
    PAGES -->|al abrir la app| APP["Hop verifica la firma<br/>y guarda en caché"]
```

Hop solo acepta perfiles con una firma válida. Sin red, usa los que tiene en caché, así que los juegos ya instalados se pueden abrir sin conexión.

## Cómo sabe Hop si un juego va a funcionar

### 1. Mapa de features

`hop-scan` le asigna a cada juego un vector de features de esta taxonomía:

| Espacio | Features |
| --- | --- |
| `gfx` | d3d8 · d3d9 · d3d10 · d3d11 · d3d12 · dxgi · sm2 · sm3 · sm4 · sm5 |
| `arch` | i386 · x86_64 · avx · avx2 |
| `audio` | xaudio2_7 · xaudio2_9 · dsound · fmod · wwise |
| `input` | xinput1_3 · xinput1_4 · dinput8 · rawinput |
| `video` | mf · bink · dshow |
| `runtime` | vcrun · dotnet · physx |
| `platform` | steam_api · ea_app · ubisoft_connect · rockstar_launcher |
| `engine` | unity · ue4 · ue5 · source · rage · idtech · gamemaker · godot |
| `drm` | denuvo · **battleye** · **eac_kernel** · **vanguard** (las tres últimas, bloqueantes) |

### 2. Confianza

```
confianza(juego, stack) = |features del juego ∩ features en verde| / |features del juego|
si el juego tiene una feature bloqueante → No compatible
```

Una feature cuenta como verde si **todas** sus pruebas están en verde para ese stack. Una feature sin pruebas cuenta como no verde. Así el mapa también muestra dónde falta cobertura.

### 3. Veredicto

| Veredicto | Regla |
| --- | --- |
| ● **Funciona perfecto** | Prueba con el juego real en verde y p50 de 60 FPS o más a 1080p en calidad media |
| ● **Jugable** | Prueba con el juego real en verde y p50 de 30 FPS o más |
| ● **Debería funcionar** | Nunca corrido, pero con confianza de 0,9 o más |
| ○ **No compatible** | Tiene una feature bloqueante o la prueba con el juego real dio rojo |

El veredicto siempre lo calcula código. Nadie lo escribe a mano.

## Pruebas de compatibilidad

Cuatro reglas: **(1)** pasa o falla lo decide código determinista, nunca una persona ni el agente; **(2)** cada prueba declara qué features cubre con `covers`; **(3)** cada bug encontrado se convierte en una prueba o en una traza; **(4)** los stacks son inmutables.

| Nivel | Qué prueba | Dónde | Cuándo |
| --- | --- | --- | --- |
| **L0** Unitarias | Lógica de Rust, parsers de Steam, perfiles, hop-scan contra un corpus de exe; interfaz con `mockIPC` | Esta Mac | Cada tarea (puerta) |
| **L1** Integración | Crear un bottle, lanzar un exe de consola, logs, exit code, limpieza | Esta Mac, con stack | Al tocar Wine, bottles o launcher |
| **L2** Conformance | Suites de Wine para d3d8, d3d9, d3d10core, d3d11 y dxgi contra cada traductor | Esta Mac | Al tocar un traductor o un stack |
| **L3** Sondas | Exe de Windows propios y deterministas (gráficos, audio, input, video, CPU y runtime de Visual C++) en 32 y 64 bits | Esta Mac | Al tocar una sonda, un stack o el launcher |
| **L4** Trazas | Replay con apitrace de escenas de juegos reales contra referencias de Windows | Esta Mac | Cuando el usuario lo pide |
| **L5** Juegos reales | Oráculo genérico sobre 15 a 20 juegos representativos | Esta Mac, con cuenta de pruebas | Cuando el usuario lo pide |
| **L6** Telemetría | Reportes opt-in de usuarios con el mismo oráculo | Equipos de usuarios | Continuo |

Las **sondas** (`hop-probe`) renderizan 300 frames de calentamiento y 600 medidos de una escena fija con semilla fija. Luego leen el frame 600, calculan su hash y escriben un `probe-result.json` con FPS p50, 1 % low y frametimes.

Los **oráculos** convierten métricas en verde o rojo, con umbrales versionados que solo cambia una persona:

| Oráculo | Verde si… |
| --- | --- |
| Imagen | SSIM ≥ 0,98 contra la referencia |
| Rendimiento | p50 y 1 % low no bajan más del 10 % frente a `main` (mediana de 3 corridas) |
| Proceso vivo · Frames | Sigue corriendo a los 90 s · 300 frames presentados o más |
| Pantalla válida | Entropía de la captura > 3,0 bits |
| Sin errores | Ninguna ventana de error de Wine ni línea `err:` fatal |
| Memoria · Arranque | Crece < 15 % entre los segundos 30 y 90 · primer frame en ≤ 45 s |

`hop coverage` dice, feature por feature, qué está en verde y cuánto de una biblioteca se puede predecir. Las sondas se construyen en el orden que cubre más juegos primero: D3D9 y D3D11, runtime de Visual C++, XAudio2, XInput, compute, AVX2, Media Foundation y D3D12.

Una prueba que pasa en un reintento queda marcada como **inestable**. Si sale inestable 3 veces en 7 días, entra en **cuarentena**.

## Agente de pruebas

No hay CI, pipelines, cron ni servidores de pruebas. Las pruebas las corre el mismo agente que desarrolla Hop, en el momento en que desarrolla: **elige** solo las pruebas que cubren lo que cambió (`hop coverage` y los `covers` de cada prueba), las **corre** con `hop` y los scripts de `tools/`, **clasifica** cada fallo (regresión, inestable, entorno, del juego o límite del stack), **aísla** el commit culpable con `git bisect` y **arregla** o reporta con evidencia (`run_id`, capturas, diferencia de frames, líneas del log).

| Momento | Qué corre |
| --- | --- |
| Cada tarea | Las pruebas de lo tocado y la puerta rápida |
| Cada feature | La puerta completa |
| Cada fase | Su punto de control de punta a punta |
| Cuando lo pides | Trazas, juegos reales, una versión nueva de Wine o de macOS |

- **Nunca decide si una prueba pasó**: lo deciden los oráculos. Nunca toca oráculos, umbrales ni pruebas existentes para que algo pase.
- Trabaja en un `HOP_HOME` temporal; tu cuenta de Steam y los juegos reales solo se usan si lo pides.
- Prueba solo lo que el cambio toca para no gastar de más. Si no encuentra la causa, lo dice.

## CLI `hop`

Toda salida es JSON con `schema_version`. Los códigos de salida son estables: `0` ok · `2` error de uso · `10` fallo del runtime · `20` el juego terminó con error · `30` timeout.

```bash
hop scan "Hades.exe"                                   # features, motor, arquitectura, bloqueantes
hop stack list                                         # Wine y traductores instalados
hop bottle create --stack wine-10.x+dxvk-2.x           # prefijo limpio con un stack fijo
hop run 1145360 --profile recommended --duration 90s   # lanza y graba métricas → run_id
hop capture <run_id>                                   # captura, entropía, ventanas abiertas
hop profile resolve 1145360                            # perfil final y de qué capa sale cada clave
```

La lista completa, con los comandos de Steam, biblioteca, sesión y ajustes, está en [spec/07-contrato-cli-e-ipc.md](spec/07-contrato-cli-e-ipc.md).

## Estructura del repositorio

```
hop/
├── crates/
│   ├── hop-model/      tipos compartidos y JSON Schema
│   ├── hop-scan/       análisis estático del .exe (sin I/O)
│   ├── hop-oracle/     oráculos deterministas + oracles.toml (sin I/O)
│   ├── hop-core/       núcleo: Steam, stacks, bottles, perfiles, launcher, métricas
│   ├── hop-cli/        binario `hop`
│   └── hop-testing/    fakes de procesos, disco, reloj, red y captura
├── app/                Tauri 2 (src-tauri) + React (src) + Playwright (e2e)
├── probes/             sondas de Windows (x86_64 e i686-pc-windows-gnu)
├── schemas/ fixtures/ traces/ scripts/ tools/ dashboard/
└── spec/               especificación completa y diseño exportado
```

`hop-core` es la única pieza que lanza procesos, abre sockets o escribe en `~/Library/Hop`. La interfaz y el CLI son adaptadores finos sobre `hop-core`, y una prueba verifica que todo comando de la interfaz tenga su equivalente en `hop`.

## Privacidad

- Hop nunca maneja tus credenciales de Steam.
- Solo salen datos de tu Mac para las descargas (Steam, componentes, perfiles) y para la telemetría, si la aceptas.
- La telemetría es **opt-in** y solo lleva juego, perfil, versión del stack, veredicto y FPS. **Nunca** tu nombre de usuario de Steam ni rutas personales.

## Hoja de ruta

| Fase | Contenido | Features |
| --- | --- | --- |
| 0 · Base | Workspace, app vacía, puerta de calidad | F01 |
| 1 · Harness | CLI, stacks, bottles, launcher, hop-scan, perfiles, las 9 sondas iniciales y `hop coverage` | F02–F08 |
| 2 · App usable | Steam integrado y las 8 vistas de la interfaz | F09–F14 |
| 3 · Conformance | Suites de Wine en L2, `hop-results` local y tablero | F15–F16 |
| 4 · Trazas | L4 con apitrace | F17 |
| 5 · Mapa | Confianza y veredictos calculados en la interfaz | F18 |
| 6 · Agente | Triage del agente: pruebas por impacto, clasificación y bisect | F19 |
| 7 · Exploración | Scripts de juego grabados por el agente y telemetría | F20–F21 |

Riesgos que hay que resolver antes de la v1: la licencia de D3DMetal (mientras tanto, Hop solo lo detecta si ya lo instalaste), el cumplimiento de las licencias LGPL, zlib y Apache 2.0 en un bundle firmado, y las preguntas abiertas de [spec/16-preguntas-abiertas.md](spec/16-preguntas-abiertas.md).

## Desarrollo

**Requisitos:** macOS 14+ en Apple Silicon, Rust estable (`rustup`), Node 24, `cargo-nextest` y `cargo-insta`. Para compilar sondas: mingw-w64 y los targets `x86_64-pc-windows-gnu` e `i686-pc-windows-gnu`.

Desde F01:

```bash
tools/puerta.sh
```

```bash
cargo nextest run -p hop-core
```

```bash
npm --prefix app run tauri dev
```

Cada tarea cierra con la puerta rápida de su crate (`tools/puerta.sh rapida <crate>`), cada feature con la completa y cada fase con un punto de control de punta a punta contra el código real, que deja la etiqueta `fase-<n>-ok`. La puerta completa corre, en orden: `cargo fmt`, `clippy` con `-D warnings`, las pruebas de Rust, typecheck, lint, Vitest y Playwright. Cada cambio entra con la puerta en verde. Las reglas de trabajo, incluidas las de las sesiones con Claude Code, están en [CLAUDE.md](CLAUDE.md) y en [la skill de implementación](.claude/skills/implement-skill/SKILL.md).

## Documentación

| Tema | Documento |
| --- | --- |
| Producto y requisitos | [spec/01](spec/01-resumen-y-contexto.md) a [spec/04](spec/04-requisitos-no-funcionales-y-privacidad.md) |
| Diseño de interfaz y textos | [spec/05-diseno-de-interfaz.md](spec/05-diseno-de-interfaz.md) · [spec/diseno/](spec/diseno/README.md) |
| Arquitectura | [spec/06-arquitectura-tecnica.md](spec/06-arquitectura-tecnica.md) · [spec/12-arquitectura-de-codigo.md](spec/12-arquitectura-de-codigo.md) |
| Datos y perfiles | [spec/08-modelo-de-datos.md](spec/08-modelo-de-datos.md) |
| Compatibilidad | [spec/09-hop-scan-y-compatibilidad.md](spec/09-hop-scan-y-compatibilidad.md) |
| Pruebas | [spec/10-metodologia-de-pruebas.md](spec/10-metodologia-de-pruebas.md) · [spec/13-estrategia-de-pruebas-del-codigo.md](spec/13-estrategia-de-pruebas-del-codigo.md) |
| Agente de pruebas | [spec/11-agente-de-pruebas.md](spec/11-agente-de-pruebas.md) |

## Licencia

Hop se distribuye bajo la [Licencia Apache 2.0](LICENSE). Wine, DXVK, MoltenVK, DXMT y D3DMetal son proyectos de terceros con sus propias licencias. Hop los descarga como componentes aparte y no los modifica.

Hop no está afiliado a Valve, Apple ni Microsoft. Steam es una marca de Valve Corporation.
