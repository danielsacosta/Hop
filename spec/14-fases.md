## 14. Fases y features

Las Fases 1 y 3 a 7 son el «orden de construcción» del canvas (F1 a F6 de la hoja C, renumeradas). La Fase 0 y la Fase 2 las agrega la spec para tener repo y una app usable (P3, 16). Cada feature tiene su id `Fxx` y un «listo cuando» que se verifica con pruebas.

### Fase 0 · Base del repo

| Id | Feature | Listo cuando |
| --- | --- | --- |
| F01 | Workspace, app Tauri vacía, puerta y CI de push | `tools/puerta.sh` sale 0 en local; la app abre una ventana negra de 1280 × 800; workflow de push corre L0 en GitHub Actions macOS arm64 |

### Fase 1 · Base del harness (canvas F1)

| Id | Feature | Listo cuando |
| --- | --- | --- |
| F02 | `hop-model`, salida JSON y códigos (7.2) | Tipos con schema generado; `hop --version` y error de uso salen en JSON con código 2 |
| F03 | Stacks: `stack list`, `stack install` | Un stack DXVK y uno DXMT se instalan desde su manifiesto con sha256 verificado |
| F04 | Bottles: `create`, `clone`, `reset`, `delete` (resolver P1) | L1: bottle creado, exe de consola corre, `reset` conserva partidas |
| F05 | Launcher y métricas: `hop run`, `hop capture` | L1 completo: logs, exit code, timeout 30, limpieza; captura con entropía |
| F06 | hop-scan: `hop scan` | Corpus de `fixtures/exe/` en verde; bloqueantes detectados |
| F07 | Perfiles: capas, firma, caché, `profile resolve` | L0 de 13.2 para `profiles`; `profiles.json` de prueba firmado |
| F08 | hop-probe D3D9 (32 bits) y D3D11 (64 bits) + `hop-oracle` | Las dos sondas dan verde con `hop run` en un stack real (criterio del canvas F1) |

### Fase 2 · App usable (spec)

| Id | Feature | Listo cuando |
| --- | --- | --- |
| F09 | Steam dentro de Hop (RF-01 a RF-06) | `hop steam install/login/status`, `library list`, `library install` funcionan en la Mac del usuario |
| F10 | Sistema visual, componentes y V1 Primer arranque | Componentes de 5.4 con capturas; V1 con sus tres pasos ligados a F03 y F09 |
| F11 | V2 Biblioteca y V8 No instalados | Filtros, búsqueda, continuar jugando, descargas, instalar |
| F12 | V3 Detalle y V4 Ajustes del juego | Favoritos, métricas, capa de usuario del perfil, abrir carpeta, restablecer |
| F13 | V5 Ejecución y V6 Error (con «No compatible») | Métricas en vivo, forzar cierre, los tres pasos de V6, copiar registro |
| F14 | V7 Ajustes de la app | Cuenta, componentes y actualización automática, almacenamiento, abrir al iniciar |

### Fase 3 · Conformance y tablero (canvas F2)

| Id | Feature | Listo cuando |
| --- | --- | --- |
| F15 | L2: suites de Wine contra DXVK y DXMT | Corren en el Mac mini con resultados por prueba |
| F16 | `hop-results` y tablero | El tablero en GitHub Pages muestra resultados por commit |

### Fase 4 · Trazas (canvas F3)

| Id | Feature | Listo cuando |
| --- | --- | --- |
| F17 | L4 con apitrace | 5 trazas de motores distintos con referencia de Windows; L4 corre en cada merge |

### Fase 5 · hop-scan y mapa (canvas F4)

| Id | Feature | Listo cuando |
| --- | --- | --- |
| F18 | Mapa de features, confianza y veredictos | Cada juego de la biblioteca tiene vector de features y la UI muestra el veredicto calculado (9.4) |

### Fase 6 · Agente: triage (canvas F5)

| Id | Feature | Listo cuando |
| --- | --- | --- |
| F19 | `hop-test` MCP, agente y CI de PR, merge y nightly | El nightly termina con un resumen del agente y cada regresión trae su bisect |

### Fase 7 · Exploración y telemetría (canvas F6)

| Id | Feature | Listo cuando |
| --- | --- | --- |
| F20 | `explore_game` y scripts de L5 | 15 juegos tienen script grabado por el agente |
| F21 | Telemetría opt-in (RF-53) y `hop-telemetry` | La telemetría alimenta el mapa |

Requisitos fuera de esta Mac (Mac mini M4 self-hosted, PC con Windows para trazas, Supabase o Neon, R2, cuenta de Steam de pruebas) se listan como pendientes manuales en `implementacion/estado.md` cuando la feature los necesite.
