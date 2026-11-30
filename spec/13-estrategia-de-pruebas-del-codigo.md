## 13. Estrategia de pruebas del código

Esta sección dice cómo se automatizan, en el código, los niveles L0 y L1 de 10.2 y las pruebas de interfaz, que son las que corren en una sesión de desarrollo. L2 a L6 se definen en 10 y los corre el agente según 11.1. No hay CI.

Stack:

| Herramienta | Para qué |
| --- | --- |
| cargo-nextest | Runner de todas las pruebas de Rust; perfil `puerta` escribe JUnit en `target/nextest/puerta/junit.xml` |
| insta | Snapshots de salidas JSON del CLI, perfiles resueltos y salida de hop-scan |
| proptest | Parsers (VDF, ACF, TOML), resolución de capas y cálculo de confianza |
| Vitest + Testing Library + jsdom | Vistas y hooks de la UI con `mockIPC` |
| Playwright | Recorridos de la UI completa sobre `vite` con `mockIPC`, y capturas comparadas contra referencia |

### 13.1 Reglas

- Ninguna prueba toca el `~/Library/Hop` real: `HOP_HOME` apunta siempre a un directorio temporal (`tempfile`).
- Ninguna prueba L0 usa red, Wine ni Steam: todo efecto pasa por los fakes de `hop-testing`.
- El tiempo siempre lo da `FakeClock`; nada de `sleep` en pruebas.
- Cada prueba de compatibilidad (L1 en adelante) declara `covers` (Regla 2).
- Nombres de prueba en español, en `snake_case` en Rust (`resuelve_capa_de_usuario_sobre_la_del_juego`) y como frase en TS (`it('muestra «Jugar» en la tarjeta de continuar')`).

### 13.2 L0 en Rust

| Crate | Qué se prueba |
| --- | --- |
| `hop-model` | Ida y vuelta serde de cada tipo; `schemas/` generado coincide con el versionado (si no, falla y se regenera con `cargo xtask schemas`) |
| `hop-scan` | Corpus de `fixtures/exe/` con su vector esperado en snapshot; un exe por motor, arquitectura y DRM bloqueante |
| `hop-oracle` | Cada oráculo de 10.6 en su borde exacto (0,98 vs 0,979; 3,0 bits; 10 %; 15 %; 90 s; 300 frames; 45 s) |
| `hop-core` | `library` con VDF/ACF de `fixtures/steam/`; `profiles` (capas, firma inválida, sin red usa caché); `launcher` (entorno armado, códigos 0/10/20/30 con `FakeProc`); `bottles` (reset conserva partidas); `verdict` (tabla 9.4 completa); `state` (migraciones) |
| `hop-cli` | Snapshot JSON de cada subcomando con `hop-core` sobre fakes; códigos de salida; prueba de paridad IPC ↔ CLI (7.3) |

### 13.3 Interfaz

| Nivel | Qué | Dónde |
| --- | --- | --- |
| Vista | Textos exactos de 5.6, `aria-*`, eventos → llamadas a `ipc/` | `app/src/vistas/*/*.test.tsx` |
| Recorrido | V1 → V2 → V3 → V5 → V6 → V2 y V2 → V8 → instalar, con `mockIPC` | `app/e2e/*.spec.ts` |
| Captura | Una captura por estado visible de cada vista a 1280 × 800 con los datos de ejemplo de 5.5, comparada con `toHaveScreenshot` | `app/e2e/capturas.spec.ts` |

Las capturas comparan contra la referencia guardada, no contra el canvas. Un cambio visual intencional se regraba (`npm run e2e -- --update-snapshots`) y se revisa a ojo contra el PNG o la fuente del canvas.

### 13.4 L1 local

Corre solo si hay un stack instalado en la máquina (`HOP_L1_STACK=<stack_id>`); si no, las pruebas L1 se saltan con un mensaje, no fallan. Perfil `l1` de nextest (`cargo nextest run --profile l1`). Cubre los casos de L1 de 10.2 con un exe de consola de `fixtures/exe/console/`.

### 13.5 Puerta de calidad

`tools/puerta.sh`, en local, en este orden, y falla en el primero que falle:

1. `cargo fmt --all --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo nextest run --workspace --profile puerta`
4. `npm --prefix app run typecheck`
5. `npm --prefix app run lint`
6. `npm --prefix app test -- --run`
7. `npm --prefix app run e2e`

Sale con 0 solo si todo pasa. No incluye L1 ni nada de 10.2 desde L2.

**Puerta rápida** (`tools/puerta.sh rapida <crate>` o `tools/puerta.sh rapida app`): fmt, clippy y pruebas de un solo crate, o typecheck, lint y Vitest de la interfaz. Es la que cierra cada tarea; la completa cierra cada feature (skill, 4.2).

### 13.6 Puntos de control por fase

Cada fase cierra con un script de `tools/` que prueba de punta a punta contra el código real, no contra fakes. Corre después de la puerta completa y sale con 0 solo si todo pasa. Al pasar, se crea la etiqueta de git `fase-<n>-ok` sobre ese commit.

| Fase | Script | Qué prueba |
| --- | --- | --- |
| 0 | `tools/control-fase0.sh` | La puerta completa en verde; `cargo tauri build --debug` termina; el binario abre con un `HOP_HOME` temporal y sigue vivo a los 5 s |
| 1 | `tools/control-fase1.sh <stack_id>` | Con un stack real en un `HOP_HOME` temporal: `hop stack list` lo muestra; `hop bottle create` + `hop run` del exe de consola sale 0; `reset` conserva un archivo de partida; `hop scan` sobre `fixtures/exe/` da los vectores esperados; las 9 sondas corren en sus arquitecturas y ninguna da rojo (10.3.5); `hop coverage` sale 0 y su JSON se guarda como evidencia; L1 completo (`--profile l1`) |
| 2 | `tools/control-fase2.sh <stack_id>` | El recorrido completo de Playwright (13.3); la prueba de humo `app/src-tauri/tests/humo.rs`, que llama a los comandos Tauri reales (sin webview) sobre `hop-core` real en un `HOP_HOME` temporal: instalar el stack, `steam install` y `steam status` (sin iniciar sesión), `library list` vacía sin error, y lanzar la sonda `gfx.d3d11.basic_scene` desde el comando de «Jugar» con métricas en vivo hasta el cierre |

Las fases 3 a 7 escriben su `tools/control-fase<n>.sh` en su primera feature y prueban su «listo cuando» (14) en esta Mac; lo que necesite algo de afuera (referencias de Windows, cuenta de Steam de pruebas) lo pide el agente al usuario al llegar.

Cada punto de control imprime al final un resumen corto: pasos en verde, pasos en rojo y, desde la Fase 1, el porcentaje de features de 9.2 en verde según `hop coverage`.
