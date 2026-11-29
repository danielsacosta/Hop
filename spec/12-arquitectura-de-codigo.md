## 12. Arquitectura de código

Esta sección dice cómo se organiza el código que implementa 6 a 11. No cambia ningún requisito: si algo de aquí contradice 3, 4, 7 o 10, mandan esas secciones y se corrige esta. Todo lo de esta sección es **(decisión de la spec)** salvo lo que cita el canvas.

Decisiones tomadas:

| Tema | Decisión |
| --- | --- |
| Repositorio | Un repo `hop` con un workspace de Cargo, la app Tauri, las sondas y el agente. `hop-profiles` es otro repo |
| Núcleo | Toda la lógica en crates de biblioteca; el CLI y la app Tauri son adaptadores finos sobre `hop-core` |
| Efectos | Puertos (traits) para procesos, sistema de archivos, reloj, red, captura y Steam; implementaciones reales en `hop-core`, fakes en `hop-testing` |
| Dobles de prueba | Fakes escritos a mano; sin librerías de mocks |
| Errores | `thiserror` en bibliotecas, `anyhow` solo en binarios |
| Logs | `tracing`; nunca `println!` fuera de la salida JSON del CLI |
| Interfaz | React + TypeScript + Vite; vistas sin estado más un hook por vista; CSS Modules con los tokens de 5.3; sin librerías de componentes ni de estilos |
| Gestor de paquetes JS | npm (viene con Node) |
| Versiones | Rust en `rust-toolchain.toml`; dependencias en `Cargo.toml` del workspace (`[workspace.dependencies]`) y `package.json` con lockfiles versionados. Las versiones exactas se fijan en F01 y quedan en los lockfiles |

### 12.1 Configuración base

| Ajuste | Valor |
| --- | --- |
| Rust | Estable, edición 2024; targets extra `x86_64-pc-windows-gnu` e `i686-pc-windows-gnu` solo para `probes/` |
| macOS mínimo | 14.0 (`bundle.macOS.minimumSystemVersion`) |
| Arquitectura | `aarch64-apple-darwin` únicamente |
| Tauri | 2.x, una sola ventana de 1280 × 800 (mínimo 1024 × 700), sin menú propio en v1 |
| Identificador | `com.hop.app` (P8) |
| Node | 24 LTS; TypeScript en modo `strict` |
| Fuentes | Inter (400, 500, 600) y Space Grotesk (500, 600) en `app/src/fuentes/`, OFL; nunca de Google Fonts en tiempo de ejecución |
| Textos | Todos en `app/src/textos/es.ts` (5.6); `en.ts` queda vacío hasta P6 |

### 12.2 Estructura

```
hop/
├── Cargo.toml                    workspace (crates/* y app/src-tauri)
├── rust-toolchain.toml
├── .config/nextest.toml          perfiles default, ci (JUnit) y l1
├── crates/
│   ├── hop-model/                tipos compartidos: ids, Stack, Bottle, Profile, Feature, Verdict, Run, salidas del CLI; JSON Schema (schemars)
│   ├── hop-scan/                 pe, engine, drm, features (9.1); puro: sin tokio, sin red, sin escribir disco
│   ├── hop-oracle/               oráculos de 10.6 (SSIM con dssim, entropía, frames, memoria, patrones err:) + oracles.toml; puro
│   ├── hop-core/                 library, steam, stacks, bottles, profiles, launcher, metrics, capture, state, telemetry
│   ├── hop-cli/                  binario `hop` (clap): parsea, llama a hop-core, imprime JSON, sale con 7.2
│   ├── hop-testing/              fakes de los puertos, constructores de datos y fixtures compartidos
│   └── hop-test-mcp/             (F19) servidor MCP hop-test sobre el CLI
├── xtask/                        `cargo xtask schemas`: genera schemas/ y app/src/ipc/tipos.ts desde hop-model
├── app/
│   ├── src-tauri/                crate hop-app: comandos Tauri = adaptador fino sobre hop-core (7.3)
│   ├── src/
│   │   ├── ipc/                  único lugar que llama a @tauri-apps/api: funciones tipadas + eventos
│   │   ├── vistas/<Vista>/       Vista.tsx, useVista.ts, Vista.module.css, Vista.test.tsx
│   │   ├── componentes/          5.4
│   │   ├── tema/tokens.css       5.3
│   │   ├── textos/               es.ts (y en.ts)
│   │   ├── fuentes/
│   │   └── main.tsx, rutas.tsx
│   ├── e2e/                      Playwright con mockIPC (13.3)
│   └── package.json
├── probes/                       workspace aparte: sondas hop-probe (crate windows), targets windows-gnu; catalogo.toml (10.3.2)
├── agent/                        (F19) orquestador con Claude Agent SDK
├── schemas/                      JSON Schema generados (perfil, run, probe-result, salidas del CLI)
├── traces/                       manifiestos de trazas (los binarios van a R2)
├── scripts/                      solo scripts de juego de L5: <appid>.toml (11.5); el agente escribe aquí
├── tools/                        puerta.sh, fallas.sh y utilidades de desarrollo; el agente no las toca
├── fixtures/                     corpus de exe, VDF/ACF de ejemplo, profiles.json de prueba
├── dashboard/                    (F16) sitio estático del tablero
└── .github/workflows/            11.8
```

`scripts/` es del canvas (11.4: el agente puede abrir PR ahí), por eso las utilidades viven en `tools/` y no se mezclan.

### 12.3 Reglas de dependencia

```
hop-model ← hop-scan, hop-oracle
hop-model, hop-scan, hop-oracle ← hop-core
hop-core ← hop-cli, hop-app (src-tauri), hop-test-mcp (vía CLI, no como crate)
hop-testing → solo en [dev-dependencies]
```

- Nadie depende de `hop-cli` ni de `hop-app`.
- `hop-scan` y `hop-oracle` no hacen I/O: reciben bytes o rutas ya leídas por `hop-core`.
- La UI (`app/src`) solo habla con `app/src/ipc/`; ninguna vista llama a `invoke` directo.
- `hop-core` es la única pieza que lanza procesos, abre sockets o escribe en `HOP_HOME` (6.1, RNF-02).
- El agente nunca enlaza `hop-core`: usa el CLI (11.3).

### 12.4 hop-core por dentro

| Módulo | Responsabilidad | Puertos que usa |
| --- | --- | --- |
| `library` | Parsear `libraryfolders.vdf` y `appmanifest_*.acf`; juegos instalados y de la cuenta; descargas en curso | `Fs` |
| `steam` | Instalar el cliente de Valve en el bottle `steam`, abrir login, estado de sesión, `steam://install`, `steam://validate`, `steam://rungameid` | `Proc`, `Fs`, `Http` |
| `stacks` | Instalar (descarga + sha256), listar, detectar D3DMetal del usuario | `Fs`, `Http` |
| `bottles` | Crear, clonar (APFS), versionar, restablecer guardando partidas, borrar | `Proc`, `Fs` |
| `profiles` | Descargar y verificar `profiles.json`, resolver capas, escribir la capa de usuario | `Fs`, `Http` |
| `launcher` | Armar entorno (WINEPREFIX, DLL overrides, variables del traductor), lanzar, vigilar, timeout, matar; códigos 7.2 | `Proc`, `Clock` |
| `metrics` | Frametimes, CPU, memoria, eventos del log | `Proc`, `Clock` |
| `capture` | ScreenCaptureKit vía puente Swift o crate de Rust (P7) | `Capture` |
| `state` | SQLite (`rusqlite`) de 8.5 y sus migraciones | `Fs` |
| `verdict` | Confianza (9.3) y veredicto (9.4) | — |
| `telemetry` | Armar el reporte anónimo y enviarlo solo con consentimiento | `Http` |

Puertos (`hop_core::ports`): `Proc` (lanzar y vigilar procesos), `Fs` (raíz en `HOP_HOME`), `Clock`, `Http`, `Capture`. Cada uno con implementación real (`internal`) y fake en `hop-testing`.

### 12.5 Interfaz por dentro

- Cada vista de 5.1 es una carpeta en `vistas/` con:
  - `XVista.tsx`: componente sin estado `({ estado, alEvento }) => JSX`.
  - `useX.ts`: hook que arma `estado` desde `ipc/` y maneja `alEvento`; navegación con `useNavigate` desde aquí.
  - `XVista.module.css`: solo tokens y valores de `spec/diseno/fuente/`.
  - `XVista.test.tsx`: textos y eventos (Vitest + Testing Library).
- Tipos de IPC generados desde `hop-model` con `ts-rs` a `app/src/ipc/tipos.ts`; nunca escritos a mano.
- Enrutador: `react-router` en modo declarativo; rutas en `rutas.tsx` (una por vista de 5.1).
- Sin gestor de estado global: cada hook consulta `ipc/` y se suscribe a eventos.
- Textos solo desde `textos/es.ts`; nada de cadenas visibles sueltas en los componentes.

### 12.6 Sondas y agente

- `probes/` es otro workspace de Cargo (no se compila en la puerta normal). Cada sonda es un binario `hop-probe-<id>` que implementa 10.3 con el crate `windows`. Se compila con `cargo build --target {x86_64,i686}-pc-windows-gnu` y necesita mingw-w64 (P9).
- `agent/` es un paquete TypeScript con el Claude Agent SDK. El servidor MCP `hop-test` vive en `crates/hop-test-mcp` y solo expone las herramientas de 11.3; el agente no recibe herramientas de shell ni de archivos.
