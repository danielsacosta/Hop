## 14. Fases y features

Las Fases 1 y 3 a 7 son el «orden de construcción» del canvas (F1 a F6 de la hoja C, renumeradas). La Fase 0 y la Fase 2 las agrega la spec para tener repo y una app usable (P3, 16). Cada feature tiene su id `Fxx` y un «listo cuando» que se verifica con pruebas.

### Fase 0 · Base del repo

| Id | Feature | Listo cuando |
| --- | --- | --- |
| F01 | Workspace, app Tauri vacía y puerta | `tools/puerta.sh` sale 0 en local; la app abre una ventana negra de 1280 × 800 |

### Fase 1 · Base del harness (canvas F1)

| Id | Feature | Listo cuando |
| --- | --- | --- |
| F02 | `hop-model`, salida JSON y códigos (7.2) | Tipos con schema generado; `hop --version` y error de uso salen en JSON con código 2 |
| F03 | Stacks: `stack list`, `stack install` | Un stack DXVK y uno DXMT se instalan desde su manifiesto con sha256 verificado |
| F04 | Bottles: `create`, `clone`, `reset`, `delete` (resolver P1) | L1: bottle creado, exe de consola corre, `reset` conserva partidas |
| F05 | Launcher y métricas: `hop run`, `hop capture` | L1 completo: logs, exit code, timeout 30, limpieza; captura con entropía |
| F06 | hop-scan: `hop scan` | Corpus de `fixtures/exe/` en verde; bloqueantes detectados |
| F07 | Perfiles: capas, firma, caché, `profile resolve` | L0 de 13.2 para `profiles`; `profiles.json` de prueba firmado |
| F08 | `hop-oracle`, las 9 sondas de 10.3 en el orden de 10.3.3, `probes/catalogo.toml` y `hop coverage` | Las sondas D3D9 (32 bits) y D3D11 (64 bits) dan verde con `hop run` en un stack real (criterio del canvas F1); las 9 compilan para sus arquitecturas; cada una da verde, `pendiente_runner` (10.3.5) o «sin stack» (D3D12 sin D3DMetal), nunca rojo; `hop coverage` reporta el estado de las 45 features de 9.2 |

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
| F15 | L2: suites de Wine contra DXVK y DXMT | Corren en esta Mac con resultados por prueba |
| F16 | `hop-results` local y tablero | `cargo xtask tablero` genera la página estática con resultados por commit |

### Fase 4 · Trazas (canvas F3)

| Id | Feature | Listo cuando |
| --- | --- | --- |
| F17 | L4 con apitrace | 5 trazas de motores distintos con referencia de Windows; L4 corre en esta Mac cuando el usuario lo pide |

### Fase 5 · hop-scan y mapa (canvas F4)

| Id | Feature | Listo cuando |
| --- | --- | --- |
| F18 | Mapa de features, confianza y veredictos | Cada juego de la biblioteca tiene vector de features y la UI muestra el veredicto calculado (9.4) |

### Fase 6 · Agente: triage (canvas F5)

| Id | Feature | Listo cuando |
| --- | --- | --- |
| F19 | Triage del agente: `tools/impacto.sh` (pruebas que cubren lo tocado) y `tools/bisect.sh` | Ante un rojo, el agente lo clasifica (11.4) y cada regresión trae su primer commit malo |

### Fase 7 · Exploración y telemetría (canvas F6)

| Id | Feature | Listo cuando |
| --- | --- | --- |
| F20 | Scripts de L5 (11.6) | 15 juegos tienen script grabado por el agente, con permiso del usuario |
| F21 | Telemetría opt-in (RF-53) y `hop-telemetry` | La telemetría alimenta el mapa |

Cada fase cierra con su **punto de control** (13.6): una prueba de punta a punta contra el código real. Una fase no está cerrada hasta que su punto de control da verde, y la siguiente no empieza antes.

Requisitos fuera de esta Mac (PC con Windows para las referencias de trazas, cuenta de Steam de pruebas, servidor de `hop-telemetry`) los consigue el usuario; al llegar a una feature que los necesita, la sesión le dice qué falta.
