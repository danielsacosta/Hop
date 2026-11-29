# Estado de implementación

Fuente de verdad del avance. Se lee primero al empezar o tras una compresión de contexto (skill `implement-skill`, sección 5). Mantener por debajo de 150 líneas.

Spec 0.1 creada el 2026-11-29 desde el canvas (D1). La app se construye feature por feature en el orden de `spec/14-fases.md`.

## Ahora

- **En curso:** nada.
- **Siguiente paso:** F01. Antes de empezar: `git init` en `main` (si el usuario lo aprueba) y confirmar con el usuario la instalación de `cargo-nextest`, `cargo-insta` y los navegadores de Playwright (skill 4.4).

## Correcciones vigentes

Mandan sobre la spec (skill, 4.2). Detalle en `decisiones.md`.

_(ninguna)_

## Features

Fase 0
- [ ] F01 Workspace, app Tauri vacía, puerta y CI de push

Fase 1 · base del harness
- [ ] F02 `hop-model`, salida JSON y códigos
- [ ] F03 Stacks
- [ ] F04 Bottles (resolver P1)
- [ ] F05 Launcher, métricas y captura (resolver P4, P7)
- [ ] F06 hop-scan
- [ ] F07 Perfiles
- [ ] F08 Sondas D3D9 y D3D11 + `hop-oracle` (P9)

Fase 2 · app usable
- [ ] F09 Steam dentro de Hop
- [ ] F10 Sistema visual, componentes y V1
- [ ] F11 V2 Biblioteca y V8 No instalados
- [ ] F12 V3 Detalle y V4 Ajustes del juego
- [ ] F13 V5 Ejecución y V6 Error
- [ ] F14 V7 Ajustes de la app

Fase 3 a 7
- [ ] F15 L2 conformance
- [ ] F16 `hop-results` y tablero
- [ ] F17 L4 trazas
- [ ] F18 Mapa de features, confianza y veredictos
- [ ] F19 `hop-test` MCP, agente y CI completo
- [ ] F20 Exploración y scripts de L5
- [ ] F21 Telemetría opt-in

## Tareas de la feature en curso

_(T1, T2… con su referencia a la spec; se vacía al cerrar la feature)_

## Bloqueos

_(qué falla, qué se intentó, hipótesis; skill 4.4)_

## Supuestos por revisar

_(supuestos tomados ante ambigüedades; detalle en `decisiones.md`. Los de la spec están en `spec/16-preguntas-abiertas.md`)_

## Pendientes manuales

_(lo que esta Mac no puede hacer y necesita al usuario)_

- Mac mini M4 como runner self-hosted de GitHub Actions (F15 en adelante)
- PC con Windows y GPU para grabar trazas y referencias (F17)
- Postgres (Supabase o Neon) y Cloudflare R2 para `hop-results` (F16)
- Cuenta de Steam de pruebas con la biblioteca de 10.5 (F15 en adelante)
- Repo `hop-profiles` y su clave de firma (F07)
