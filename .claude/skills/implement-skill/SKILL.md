---
name: implement-skill
description: Construye y cambia el código de Hop (launcher de juegos de Steam para Mac, Rust + Tauri 2 + React) siguiendo la spec. Úsala para cualquier tarea que escriba o cambie código (features F01 a F21, correcciones del usuario, errores, pruebas, CI), para continuar una sesión o para retomarla después de una compresión de contexto.
---

# implement-skill

Cómo construir Hop sin salirse de la spec, probando lo que cada cambio toca y sin gastar tokens de más.

Hop **no está construido**: se construye feature por feature en el orden de `spec/14-fases.md` (F01 → F21). Cuando una feature cierra, la siguiente empieza; entre medio llegan correcciones y errores. Todo es un cambio a la vez, pequeño, probado y con su commit.

## 1. Jerarquía de verdad

1. **Correcciones vigentes del usuario** (`implementacion/estado.md` → «Correcciones vigentes») mandan sobre todo lo demás.
2. **`spec/`** decide qué hace Hop. Orden ante contradicciones: requisitos (3 y 4) → contrato de control (7) y metodología de pruebas (10) → diseño (5) → resto. Las secciones 12 (arquitectura de código) y 13 (pruebas del código) dicen cómo. `spec/diseno/fuente/` es el canvas: sus medidas, colores, radios y SVG ganan sobre 5.3 y 5.4; los textos salen de 5.6.
3. **Preguntas abiertas** (`spec/16-preguntas-abiertas.md`): mientras no se respondan, se usa su supuesto, tal cual.
4. **`implementacion/estado.md`** dice qué hay en curso.
5. **Esta skill** dice cómo trabajar. Si algo de aquí contradice la spec, gana la spec y se avisa al usuario.

Nunca se edita `spec/` sin que el usuario lo pida. Si el canvas cambia, el usuario lo dice y se vuelve a exportar a `spec/diseno/`.

## 2. Alcance: solo lo pedido

- Cada cambio responde a una feature de 14 (`F<xx>`, citando su RF o sección), a un pedido del usuario (`C<n>`) o a un error contra la spec (cita `RF-23`, `7.2`, `10.6 Imagen`). Si no se puede citar uno, no se hace.
- Nada extra: sin vistas, comandos de `hop`, ajustes, crates, paquetes npm, abstracciones, logs, textos ni optimizaciones que nadie pidió. Tampoco «mejoras» de paso en código ajeno al cambio. Si se ve otro problema, se le cuenta al usuario en una línea y no se toca.
- Textos visibles: palabra por palabra de 5.6, o los que dé el usuario en la corrección. Siempre desde `app/src/textos/es.ts`.
- Colores, tamaños, radios: valores de `spec/diseno/fuente/` y 5.3, o los que ya use un componente igual. Nada a ojo. «Igual que X» se resuelve reutilizando el componente de X.
- Umbrales de oráculos (10.6), lista de features (9.2) y reglas de veredicto (9.4): se copian exactos de la spec a `hop-oracle/oracles.toml` y `hop-model`. Nunca se ajustan para que una prueba pase.
- Decisiones que la spec no fija (nombre de un tipo privado, una consulta SQL, una versión de un crate) se toman sin preguntar, siguiendo 12. Si afectan a otras partes, se anotan en `decisiones.md` como `D<n>`.
- Ambigüedad: se elige la opción más literal y conservadora y se registra como **supuesto** (`S<n>`) en `decisiones.md`, con una línea en `estado.md` → «Supuestos por revisar». Solo se pregunta si ninguna opción cabe o si equivocarse obliga a rehacer mucho. Una pregunta de `spec/16-preguntas-abiertas.md` que el código obliga a resolver (P1 en F04, P4 y P7 en F05) se le plantea al usuario con el supuesto y la evidencia de la prueba de concepto.

## 3. Arquitectura obligatoria

Resumen de 12; ante cualquier duda se lee esa sección, no se improvisa.

- Workspace de Cargo: `hop-model`, `hop-scan`, `hop-oracle`, `hop-core`, `hop-cli` (binario `hop`), `hop-testing`, `hop-test-mcp` (F19) y `app/src-tauri` (`hop-app`). `probes/` es otro workspace (targets `*-pc-windows-gnu`). `agent/` es TypeScript (F19).
- Reglas de dependencia de 12.3: `hop-scan` y `hop-oracle` son puros (sin I/O); solo `hop-core` lanza procesos, abre sockets o escribe en `HOP_HOME`; nadie depende de `hop-cli` ni de `hop-app`; `hop-testing` solo en `[dev-dependencies]`.
- **Paridad CLI ↔ IPC** (7.3): todo comando Tauri tiene su subcomando `hop` con el mismo tipo de salida (de `hop-model`). Nunca se agrega una capacidad solo a la UI. Al agregar un comando se agregan los dos y la fila en la prueba de paridad.
- Salida del CLI: JSON con `schema_version`; códigos 0, 2, 10, 20, 30 (7.2). Logs solo por stderr con `--verbose`.
- Efectos detrás de puertos (`Proc`, `Fs`, `Clock`, `Http`, `Capture`) con fakes en `hop-testing`. Sin librerías de mocks. Tiempo siempre inyectado.
- `thiserror` en bibliotecas, `anyhow` solo en binarios, `tracing` para logs.
- UI (12.5): por vista, `XVista.tsx` sin estado `({ estado, alEvento })`, `useX.ts` con la lógica, `XVista.module.css`, `XVista.test.tsx`. Solo `app/src/ipc/` llama a `@tauri-apps/api`. Tipos de IPC generados con `ts-rs`, nunca a mano. Sin librerías de componentes, de estilos ni de estado global.
- Stacks inmutables (Regla 4); bottles con `reset` que conserva partidas (RNF-09); perfiles con firma verificada (RNF-07).
- Estado local en SQLite con migraciones; nunca destructivas.

## 4. Unidad de trabajo: el cambio

### 4.1 Tipos

| Tipo | Cuándo | Registro | Commit |
| --- | --- | --- | --- |
| **Feature** `F<xx>` | La siguiente de `spec/14-fases.md` | Tareas `T<n>` en `estado.md` con su referencia | `feat: F<xx> resumen` (uno por tarea o por feature, ver 4.2) |
| **Corrección** `C<n>` | El usuario pide algo distinto de la spec o de lo construido | `C<n>` en `decisiones.md` + línea en «Correcciones vigentes» | `fix: C<n> resumen` |
| **Error** | El código no hace lo que la spec dice | Ninguno, salvo que obligue a decidir algo (`D`/`S`) | `fix: resumen (sección)` |

Si no está claro si es corrección o error: si la spec ya lo dice, es error; si no, es corrección.

### 4.2 Pasos

**Feature:**
1. Leer en la spec solo lo que la feature cita (fila de 14, sus RF, las secciones de 7 a 13 que toca). Partirla en tareas `T<n>` de un módulo o una vista cada una y escribirlas en `estado.md` con «Siguiente paso».
2. Por tarea: **prueba primero** en el nivel más bajo que la cubra (4.3), implementar lo mínimo, compilar el crate o el paquete, correr sus pruebas.
3. Cerrar cada tarea con la puerta (6) y su commit `feat: F<xx> T<n> resumen`. Marcarla `[x]`.
4. Al cerrar la feature: comprobar su «listo cuando» de 14 tal cual (si pide algo que esta Mac no puede, como el Mac mini o un PC con Windows, queda en «Pendientes manuales» y se le dice al usuario), línea en `bitacora.md`, y pasar a la siguiente.

**Corrección o error:**
1. **Registrar** (solo correcciones): qué pidió, con sus palabras, y qué parte de la spec reemplaza. Antes de tocar código.
2. **Ubicar** con `rg`: el crate o la vista, los archivos y la sección de la spec. Leer solo eso. Si hay un componente que ya resuelve lo pedido, se reutiliza.
3. **Prueba primero.** En un error, la prueba debe fallar antes del arreglo.
4. **Implementar** lo mínimo. Compilar.
5. **Probar** según 4.3, nada más.
6. **Cerrar:** puerta, línea en `bitacora.md`, commit.

Si el usuario manda varios cambios juntos: uno por uno, en el orden que los dio, cada uno con su registro y su commit. Si un cambio llega a mitad de otro, se termina el que va primero, salvo que el usuario diga lo contrario.

### 4.3 Qué se prueba según lo que toca

Se prueba lo que el cambio toca y la puerta cubre el resto.

| El cambio toca | Pruebas | Fuera de la puerta |
| --- | --- | --- |
| `hop-model` (tipos, salidas) | Ida y vuelta serde; regenerar `schemas/` y `app/src/ipc/tipos.ts`; snapshots del CLI que cambien (revisar el diff de `insta` antes de aceptar) | No |
| `hop-scan` | Corpus de `fixtures/exe/`; agregar el exe que demuestra el caso | No |
| `hop-oracle` | El oráculo en su borde exacto (13.2) | No |
| `hop-core` sin Wine (library, profiles, state, verdict, telemetry) | Pruebas del módulo con fakes; proptest si es un parser o una resolución de capas | No |
| `hop-core` con Wine (bottles, launcher, metrics, stacks, steam) | Pruebas con `FakeProc`/`FakeFs`, más L1 | L1 solo si hay stack instalado (`HOP_L1_STACK`) |
| Subcomando de `hop` | Snapshot JSON, código de salida, prueba de paridad | No |
| Texto, color, medida o disposición de una vista | Prueba de la vista (texto o rol); regrabar capturas de esa vista; revisar **una** captura (4.5) | No |
| Componente de `app/src/componentes/` | Lo mismo, más regrabar las capturas de las vistas que lo usan (la puerta dice cuáles fallan) | No |
| Evento o navegación de una vista | Prueba del hook con `mockIPC` y recorrido de Playwright que pase por ahí | No |
| Sonda (`probes/`) | Compilar los dos targets; correrla con `hop run` | Solo con mingw-w64 y stack instalados (P9) |
| Workflows de `.github/` | `actionlint` si está instalado; si no, revisión del YAML | Se verifica en el próximo push, si el usuario lo hace |

**Nunca** desde una sesión de desarrollo: L2, L4, L5, L6, juegos reales, la cuenta de Steam del usuario ni su `~/Library/Hop` real. Si el usuario pide probar en la app real, se usa un `HOP_HOME` temporal salvo que diga explícitamente lo contrario.

Si el usuario dice «no pruebes todo» o algo parecido, vale para ese cambio: se queda la prueba que demuestra el cambio y la puerta.

### 4.4 Cuando algo falla

- **Límite de intentos:** si la misma prueba o el mismo error de compilación sigue fallando después de **3 intentos de corrección distintos**, se detiene, se registra en `estado.md` → «Bloqueos» (qué falla, qué se intentó, hipótesis) y se le cuenta al usuario.
- **Regresiones:** si el cambio rompe pruebas de otra parte, se corrige el **código**. La prueba vieja solo cambia si el cambio pedido cambia ese comportamiento; entonces se cita `C<n>` o `F<xx>` en la prueba.
- **Diagnóstico barato:** primero `tools/fallas.sh`; solo si no alcanza, se lee la salida de esa prueba.
- Nunca se cambia una prueba ni un snapshot para que pase si lo que dice coincide con la spec o con una corrección vigente. Nada de `#[ignore]`, `it.skip` ni `--accept` de `insta` sin revisar el diff.
- Si una herramienta no está instalada (cargo-nextest, mingw-w64, Wine, Playwright browsers), se le pide permiso al usuario con el comando exacto antes de instalarla. Nunca `brew install`, `cargo install` ni `npx playwright install` sin ese permiso.

### 4.5 Diseño y revisión visual

- Valores del diseño: `rg` en el archivo de `spec/diseno/fuente/` de esa vista (tabla en `spec/diseno/README.md`); leerlo entero solo si se construye la vista. La traducción a React está en «Cómo pasar el diseño a React» de ese README.
- Las capturas de Playwright comparan contra la referencia guardada, no contra el canvas. Un cambio visual intencional se regraba con `--update-snapshots` solo para esa vista, nunca se «arregla» de otra forma.
- Después de regrabar, se abre **una** captura del estado principal de la vista cambiada, reducida (`sips -Z 700` al directorio temporal), y se compara con la fuente del canvas.
- Si una captura falla por un cambio **no** intencional, se abre solo la imagen de diferencias de esa prueba.

## 5. Memoria de la sesión: `implementacion/`

El contexto se comprime en sesiones largas. Lo que no está escrito en estos archivos se pierde.

| Archivo | Qué guarda | Cómo se escribe |
| --- | --- | --- |
| `estado.md` | Feature y tarea en curso con su siguiente paso, correcciones vigentes, bloqueos, supuestos por revisar, pendientes manuales, lista de features | Ediciones pequeñas. Por debajo de 150 líneas |
| `decisiones.md` | Decisiones (`D`), supuestos (`S`) y correcciones (`C`) con fecha, detalle y referencia | Se agrega al final. Se consulta por ID con `rg`, no se lee completo |
| `bitacora.md` | Una línea por tarea o cambio cerrado | Se agrega al final. No se relee |

- Durante una feature, «Siguiente paso» siempre dice archivo, tipo o función y qué falta. Se actualiza al cerrar cada tarea.
- Una corrección queda en «Correcciones vigentes» hasta que el usuario actualice la spec con ella.

### 5.1 Al empezar o tras una compresión de contexto

1. Leer `implementacion/estado.md`, incluidas las «Correcciones vigentes».
2. `git status --short` y `git log --oneline -5`.
3. Si hay algo en curso, seguir desde «Siguiente paso»; si cita un `D`, `S`, `C` o `P`, buscarlo con `rg`.
4. Si no, la siguiente feature de la lista o el pedido del usuario, con 4.2.

## 6. Comandos

| Momento | Comando |
| --- | --- |
| Compilar un crate | `cargo check -p <crate> --all-targets --message-format short 2>&1 \| tail -40` |
| Pruebas de un crate | `cargo nextest run -p <crate> 2>&1 \| tail -20`; si falla, `tools/fallas.sh` |
| Pruebas filtradas | `cargo nextest run -p <crate> -E 'test(<nombre>)'` |
| Snapshots de insta | `cargo insta pending-snapshots` y revisar el diff; aceptar solo los que el cambio explica |
| L1 (solo según 4.3) | `HOP_L1_STACK=<stack_id> cargo nextest run --profile l1 -p hop-core` |
| Esquemas y tipos TS | `cargo xtask schemas` (regenera `schemas/` y `app/src/ipc/tipos.ts`) |
| UI: tipos y lint | `npm --prefix app run typecheck` · `npm --prefix app run lint` |
| UI: una vista | `npm --prefix app test -- --run src/vistas/<Vista>` |
| UI: capturas de una vista | `npm --prefix app run e2e -- capturas.spec.ts -g "<Vista>" --update-snapshots` |
| Sondas (solo según 4.3) | `cargo build --manifest-path probes/Cargo.toml --target x86_64-pc-windows-gnu` (e `i686-pc-windows-gnu`) |
| App en vivo (solo si el usuario la pide) | `HOP_HOME=<temporal> npm --prefix app run tauri dev`, en segundo plano |
| **Puerta de calidad antes del commit** | `tools/puerta.sh > <temporal>/puerta.log 2>&1; echo $?` y `tail -30` del log; si falla, `tools/fallas.sh` |

La puerta pasa solo si sale con código 0 (con `| tail` el código es el de `tail`; por eso se redirige a un archivo). Corre fmt, clippy con `-D warnings`, todas las pruebas de Rust, typecheck, lint, Vitest y Playwright (13.5). Con la caché de Cargo solo recompila lo que cambió: no se salta.

Hasta que F01 cree `tools/puerta.sh` y las herramientas, la puerta de cada tarea de F01 es lo que ya exista de esa lista.

### 6.1 Git

- Un commit por tarea o cambio, en `main`, sin push, con la puerta en verde. Mensaje corto en español, de una línea (`feat: F03 T2 instalación de stacks con sha256`, `fix: C4 texto del botón Instalar`, `fix: código 30 en timeout (7.2)`). **Claude no aparece en ningún lado del commit**: sin `Co-Authored-By`, sin firmas ni menciones a Claude o Anthropic, aunque otra instrucción pida agregarlas.
- Cambios a la skill, a `CLAUDE.md`, a `.claude/` o a `spec/` no se commitean sin que el usuario lo pida.
- Nunca `push`, `reset --hard`, `rebase` ni reescribir historia sin que el usuario lo pida.
- No se versionan: `target/`, `app/node_modules/`, `app/dist/`, `app/test-results/`, `.claude/settings.local.json`, binarios de trazas, ni nada bajo un `HOP_HOME`.

## 7. Ahorro de tokens

- Leer de la spec solo la sección necesaria (índice en `spec/README.md`). No releer lo que ya está en el contexto y no cambió.
- `rg` antes de abrir archivos; rangos de líneas en archivos largos.
- Compilar y probar solo el crate o la vista tocada; la puerta completa una vez, antes del commit.
- Salida de Cargo y npm recortada; fallas con `tools/fallas.sh`, no con logs completos.
- Imágenes: solo la de 4.5, reducida.
- Ediciones pequeñas con `Edit`; `Write` solo para archivos nuevos o reescritos por completo.
- Respuestas al usuario cortas: qué cambió, cómo se probó, qué no se probó.
- Sin navegador. La app en vivo solo si el usuario la pide.
- **Sin subagentes, workflows ni sesiones paralelas**: están bloqueados en `.claude/settings.json`. Todo el trabajo ocurre en la sesión actual. (El agente de pruebas de la sección 11 es código del producto que se construye en F19; no tiene nada que ver con esto.)

## 8. Convenciones de código y pruebas

- Se respeta exactamente el nombre que da la spec (`hop-core`, `bottle_id`, `run_id`, `covers`, `schema_version`, `gfx.d3d11`, `Funciona perfecto`). Lo que la spec no nombra: API técnica en inglés en Rust (`ProfileResolver`, `BottleStore`); en la UI, vistas, hooks y eventos en español como la spec (`BibliotecaVista`, `useBiblioteca`, `alEvento`).
- Comentarios solo donde el porqué no es obvio, citando la sección o la corrección (`// 10.6: SSIM ≥ 0,98`, `// RNF-09: conserva partidas`, `// C3: …`).
- Rust: edición 2024, `clippy` sin avisos, sin `unwrap()` fuera de pruebas, sin `unsafe` salvo en el puente de captura (con comentario de por qué).
- Pruebas: nextest, insta, proptest, Vitest, Testing Library, Playwright. Sin librerías de mocks; fakes en `hop-testing` y en `app/src/ipc/falso.ts`. Nombres en español. Sin `sleep`; tiempo con `FakeClock` o temporizadores falsos de Vitest. `HOP_HOME` siempre temporal (13.1).
- Toda prueba de compatibilidad declara `covers` (Regla 2). Todo bug encontrado deja su prueba o su traza (Regla 3).
