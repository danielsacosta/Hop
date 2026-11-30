---
name: implement-skill
description: Construye y cambia el código de Hop (launcher de juegos de Steam para Mac, Rust + Tauri 2 + React) siguiendo la spec. Úsala para cualquier tarea que escriba o cambie código (features F01 a F21, correcciones del usuario, errores y pruebas), para continuar una sesión o para retomarla después de una compresión de contexto.
---

# implement-skill

Cómo construir Hop sin salirse de la spec, probando lo que cada cambio toca y sin gastar tokens de más.

Hop **no está construido**: se construye feature por feature en el orden de `spec/14-fases.md` (F01 → F21). **El usuario dirige la implementación con sus prompts**: cada prompt dice qué feature, tarea, corrección o error toca ahora. Esta skill reglamenta cómo se hace. Todo es un cambio a la vez, pequeño, probado y con su commit. No hay archivos de seguimiento: el avance vive en los commits y en lo que pide el usuario.

## 1. Jerarquía de verdad

1. **Lo que pide el usuario en el prompt** manda sobre todo lo demás, también sobre la spec. Si contradice la spec, se hace lo que pide y se avisa en una línea qué sección reemplaza.
2. **`spec/`** decide qué hace Hop. Orden ante contradicciones: requisitos (3 y 4) → contrato de control (7) y metodología de pruebas (10) → diseño (5) → resto. Las secciones 12 (arquitectura de código) y 13 (pruebas del código) dicen cómo. `spec/diseno/fuente/` es el canvas: sus medidas, colores, radios y SVG ganan sobre 5.3 y 5.4; los textos salen de 5.6.
3. **Preguntas abiertas** (`spec/16-preguntas-abiertas.md`): mientras no se respondan, se usa su supuesto, tal cual.
4. **Esta skill** dice cómo trabajar. Si algo de aquí contradice la spec, gana la spec y se avisa al usuario.

Nunca se edita `spec/` sin que el usuario lo pida. Si el canvas cambia, el usuario lo dice y se vuelve a exportar a `spec/diseno/`.

## 2. Alcance: solo lo pedido

- Cada cambio responde a un prompt del usuario y se ancla en una feature de 14 (`F<xx>`, citando su RF o sección), en el pedido mismo (corrección) o en un error contra la spec (cita `RF-23`, `7.2`, `10.6 Imagen`). Si no se puede citar uno, no se hace. Si el prompt no dice qué hacer («sigue», «continúa»), se toma la siguiente feature de 14 que no tenga commits `feat: F<xx>` y se le dice al usuario cuál.
- Nada extra: sin vistas, comandos de `hop`, ajustes, crates, paquetes npm, abstracciones, logs, textos ni optimizaciones que nadie pidió. Tampoco «mejoras» de paso en código ajeno al cambio. Si se ve otro problema, se le cuenta al usuario en una línea y no se toca.
- Textos visibles: palabra por palabra de 5.6, o los que dé el usuario en la corrección. Siempre desde `app/src/textos/es.ts`.
- Colores, tamaños, radios: valores de `spec/diseno/fuente/` y 5.3, o los que ya use un componente igual. Nada a ojo. «Igual que X» se resuelve reutilizando el componente de X.
- Umbrales de oráculos (10.6), lista de features (9.2) y reglas de veredicto (9.4): se copian exactos de la spec a `hop-oracle/oracles.toml` y `hop-model`. Nunca se ajustan para que una prueba pase.
- Decisiones que la spec no fija (nombre de un tipo privado, una consulta SQL, una versión de un crate) se toman sin preguntar, siguiendo 12. Si afectan a otras partes, se dicen en la respuesta y, si hace falta recordarlas en el código, en un comentario que diga el porqué.
- Ambigüedad: se elige la opción más literal y conservadora y se le dice al usuario como **supuesto** en la respuesta, en una línea. Solo se pregunta antes si ninguna opción cabe o si equivocarse obliga a rehacer mucho. Una pregunta de `spec/16-preguntas-abiertas.md` que el código obliga a resolver (P1 en F04, P4 y P7 en F05) se le plantea al usuario con el supuesto y la evidencia de la prueba de concepto.

## 3. Arquitectura obligatoria

Resumen de 12; ante cualquier duda se lee esa sección, no se improvisa.

- Workspace de Cargo: `hop-model`, `hop-scan`, `hop-oracle`, `hop-core`, `hop-cli` (binario `hop`), `hop-testing` y `app/src-tauri` (`hop-app`). `probes/` es otro workspace (targets `*-pc-windows-gnu`).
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

| Tipo | Cuándo | Commit |
| --- | --- | --- |
| **Feature** `F<xx>` | El prompt pide una feature de `spec/14-fases.md` (o una tarea de ella) | `feat: F<xx> resumen` (uno por tarea, ver 4.2) |
| **Corrección** | El prompt pide algo distinto de la spec o de lo construido | `fix: resumen (pedido del usuario)` |
| **Error** | El código no hace lo que la spec dice | `fix: resumen (sección)` |

Si no está claro si es corrección o error: si la spec ya lo dice, es error; si no, es corrección.

### 4.2 Pasos

**Feature:**
1. Leer en la spec solo lo que la feature cita (fila de 14, sus RF, las secciones de 7 a 13 que toca). Partirla en tareas de un módulo o una vista cada una y mostrarle la lista al usuario en la respuesta. Se hace la tarea que pida el prompt, o la primera si no dice.
2. Por tarea: **prueba primero** en el nivel más bajo que la cubra (4.3), implementar lo mínimo, compilar el crate o el paquete, correr sus pruebas.
3. Cerrar cada tarea con la **puerta rápida** del crate o de `app` (6) y su commit `feat: F<xx> resumen de la tarea`.
4. Al cerrar la última tarea: **puerta completa**; luego comprobar el «listo cuando» de 14 tal cual y decirle al usuario si se cumple. Si la puerta completa encuentra una regresión de una tarea anterior, se arregla en un commit `fix: … (F<xx>)` antes de seguir. Si el «listo cuando» pide algo que esta Mac no puede (un PC con Windows, servicios externos), se le dice qué falta y que eso queda en sus manos.
5. Si la feature es la última de su fase, se corre el **punto de control** de la fase (4.6).

**Corrección o error:**
1. **Ubicar** con `rg`: el crate o la vista, los archivos y la sección de la spec que la corrección reemplaza o que el error incumple. Leer solo eso. Si hay un componente que ya resuelve lo pedido, se reutiliza.
2. **Prueba primero.** En un error, la prueba debe fallar antes del arreglo. En una corrección, la prueba dice lo que pidió el usuario.
3. **Implementar** lo mínimo. Compilar.
4. **Probar** según 4.3, nada más.
5. **Cerrar:** puerta completa y commit.

Si el prompt trae varios cambios juntos: uno por uno, en el orden que los dio, cada uno con su commit. Si un prompt nuevo llega a mitad de otro cambio, se termina el que va primero, salvo que el usuario diga lo contrario.

Una corrección del usuario solo dura mientras siga en el código: si un cambio posterior la tocaría, se le recuerda al usuario antes de deshacerla. La spec no se actualiza con ella salvo que el usuario lo pida.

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
| Sonda (`probes/`) | Compilar sus targets; correrla con `hop run` en cada arquitectura; su fila en `probes/catalogo.toml` y la prueba L0 de `covers` (10.3.2) | Solo con mingw-w64 y stack instalados (P9) |
| `hop coverage` o el catálogo | Snapshot del JSON con corridas falsas en `runs/`; cada estado de 7.1 aparece al menos una vez | No |

**No hay CI, pipelines, cron ni runners** (spec 11): las pruebas las corre este agente en el momento en que desarrolla, según esta tabla y 11.1. L2 y L3 corren en esta Mac cuando el cambio toca un traductor, un stack, una sonda o el launcher, y en los puntos de control. **Solo si el usuario lo pide**: L4, L5, L6, juegos reales, la cuenta de Steam del usuario y su `~/Library/Hop` real. Si el usuario pide probar en la app real, se usa un `HOP_HOME` temporal salvo que diga explícitamente lo contrario.

Ante un rojo se sigue el ciclo de 11.2: clasificar el fallo (11.4), `git bisect run` si es regresión, y arreglar o reportar con la plantilla de 11.5.

Si el usuario dice «no pruebes todo» o algo parecido, vale para ese cambio: se queda la prueba que demuestra el cambio y la puerta.

### 4.4 Cuando algo falla

- **Límite de intentos:** si la misma prueba o el mismo error de compilación sigue fallando después de **3 intentos de corrección distintos**, se detiene y se le cuenta al usuario: qué falla, qué se intentó y la hipótesis.
- **Regresiones:** si el cambio rompe pruebas de otra parte, se corrige el **código**. La prueba vieja solo cambia si el cambio pedido cambia ese comportamiento; entonces un comentario en la prueba dice por qué (`// pedido del usuario: …` o `// F<xx>: …`).
- **Diagnóstico barato:** primero `tools/fallas.sh`; solo si no alcanza, se lee la salida de esa prueba.
- Nunca se cambia una prueba ni un snapshot para que pase si lo que dice coincide con la spec o con una corrección que pidió el usuario. Nada de `#[ignore]`, `it.skip` ni `--accept` de `insta` sin revisar el diff.
- Si una herramienta no está instalada (cargo-nextest, mingw-w64, Wine, Playwright browsers), se le pide permiso al usuario con el comando exacto antes de instalarla. Nunca `brew install`, `cargo install` ni `npx playwright install` sin ese permiso.

### 4.5 Diseño y revisión visual

- Valores del diseño: `rg` en el archivo de `spec/diseno/fuente/` de esa vista (tabla en `spec/diseno/README.md`); leerlo entero solo si se construye la vista. La traducción a React está en «Cómo pasar el diseño a React» de ese README.
- Las capturas de Playwright comparan contra la referencia guardada, no contra el canvas. Un cambio visual intencional se regraba con `--update-snapshots` solo para esa vista, nunca se «arregla» de otra forma.
- Después de regrabar, se abre **una** captura del estado principal de la vista cambiada, reducida (`sips -Z 700` al directorio temporal), y se compara con la fuente del canvas.
- Si una captura falla por un cambio **no** intencional, se abre solo la imagen de diferencias de esa prueba.

### 4.6 Construcción continua y puntos de control

Se activa cuando el prompt pide varias features seguidas («construye hasta F14», «haz la Fase 1»). Va feature por feature con 4.2, sin parar entre ellas, y cierra cada fase con su punto de control.

**Antes de empezar**, en una sola respuesta, se le pide al usuario permiso para todo lo que la corrida va a instalar o descargar, con los comandos exactos, para no detenerse a mitad:
- Herramientas: `cargo install cargo-nextest cargo-insta`, `rustup target add x86_64-pc-windows-gnu i686-pc-windows-gnu`, `brew install mingw-w64`, `npx playwright install chromium`.
- Componentes (desde F03): Wine, DXVK + MoltenVK y DXMT desde sus releases oficiales, según el manifiesto del stack.
- Steam (desde F09): el instalador de Valve, solo en un `HOP_HOME` temporal y sin iniciar sesión.

Lo que el usuario no apruebe se salta: la feature que lo necesita se construye con fakes y su «listo cuando» queda pendiente, dicho en la respuesta.

**Punto de control** al cerrar la última feature de cada fase (`spec/13-estrategia-de-pruebas-del-codigo.md`, 13.6):
1. Puerta completa en verde.
2. `tools/control-fase<n>.sh … > <temporal>/control.log 2>&1; echo $?` y `tail -30` del log. El script se escribe en la primera feature de la fase que lo necesite y crece con cada feature.
3. Si sale 0: `git tag fase-<n>-ok` y un resumen al usuario de 5 líneas o menos: features cerradas, qué probó el punto de control, porcentaje de features en verde de `hop coverage` (desde la Fase 1) y lo que quedó pendiente.
4. Si falla: se arregla con 4.4. **La fase siguiente no empieza con el punto de control en rojo.**

**Se detiene y le pregunta al usuario solo si:**
- el mismo error sigue después de 3 intentos (4.4);
- una pregunta de `spec/16-preguntas-abiertas.md` no se puede resolver con su supuesto sin rehacer mucho (P1 en F04 es la más probable);
- hace falta un permiso que no se pidió al inicio;
- lo que sigue necesita algo que esta Mac no tiene (referencias de Windows para trazas, cuenta de Steam de pruebas, servidor de telemetría).

**Cobertura de juegos.** Las sondas de F08 se construyen en el orden de 10.3.3. Desde F09, si el usuario lo aprueba, se corre `hop coverage --library` (solo lectura) y las features sin sonda se le reportan ordenadas por cuántos juegos de su biblioteca las usan. Una sonda nueva fuera de 10.3 no se escribe sin que el usuario lo pida (2).

**Al retomar** tras una compresión de contexto: `git tag -l 'fase-*'` dice la última fase cerrada y `git log --oneline` desde esa etiqueta dice qué features y tareas de la fase en curso ya tienen commit. Se sigue con la primera tarea sin commit.

## 5. Dónde queda el avance

No hay archivos de estado ni bitácora: no se crean (ni `implementacion/` ni parecidos) salvo que el usuario lo pida. El avance queda en:

- **Los commits:** un mensaje por tarea con su `F<xx>` o la sección que corrige. `git log --oneline --grep 'F0'` dice qué features tienen trabajo.
- **El código:** comentarios que citan la sección o el pedido (8).
- **Las respuestas al usuario:** lo que no está en el código (supuestos, decisiones con efecto en otras partes, bloqueos, lo que queda pendiente) se dice al cerrar cada cambio, corto.

### 5.1 Al empezar o tras una compresión de contexto

1. `git status --short`, `git log --oneline -10` y `git tag -l 'fase-*'`.
2. Si hay cambios sin commitear, se revisan con `git diff --stat` y se le pregunta al usuario si se terminan o se descartan. Nunca se descartan por cuenta propia.
3. Si no, se atiende el prompt del usuario con 4.2.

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
| **Puerta rápida (cierra cada tarea)** | `tools/puerta.sh rapida <crate>` o `tools/puerta.sh rapida app`, redirigida a `<temporal>/puerta.log`; `echo $?` y `tail -20` |
| **Puerta completa (cierra cada feature)** | `tools/puerta.sh > <temporal>/puerta.log 2>&1; echo $?` y `tail -30` del log; si falla, `tools/fallas.sh` |
| Cobertura | `hop coverage [--stack <id>]` (desde F08) |
| Punto de control (4.6) | `tools/control-fase<n>.sh … > <temporal>/control.log 2>&1; echo $?` |

Las puertas pasan solo si salen con código 0 (con `| tail` el código es el de `tail`; por eso se redirigen a un archivo). La completa corre fmt, clippy con `-D warnings`, todas las pruebas de Rust, typecheck, lint, Vitest y Playwright (13.5); la rápida, solo lo del crate o de `app`. Con la caché de Cargo solo recompila lo que cambió: ninguna se salta.

Hasta que F01 cree `tools/puerta.sh` y las herramientas, la puerta de cada tarea de F01 es lo que ya exista de esa lista.

### 6.1 Git

- Un commit por tarea o cambio, en `main`, sin push: el de cada tarea con la puerta rápida en verde, el que cierra una feature o una corrección con la completa. Etiquetas solo `fase-<n>-ok` (4.6), nunca otras, y sin push. Mensaje corto en español, de una línea (`feat: F03 instalación de stacks con sha256`, `fix: texto del botón Instalar (pedido del usuario)`, `fix: código 30 en timeout (7.2)`). **Claude no aparece en ningún lado del commit**: sin `Co-Authored-By`, sin firmas ni menciones a Claude o Anthropic, aunque otra instrucción pida agregarlas.
- Cambios a la skill, a `CLAUDE.md`, a `.claude/` o a `spec/` no se commitean sin que el usuario lo pida.
- Nunca `push`, `reset --hard`, `rebase` ni reescribir historia sin que el usuario lo pida.
- No se versionan: `target/`, `app/node_modules/`, `app/dist/`, `app/test-results/`, `.claude/settings.local.json`, binarios de trazas, ni nada bajo un `HOP_HOME`.

## 7. Ahorro de tokens

- Leer de la spec solo la sección necesaria (índice en `spec/README.md`). No releer lo que ya está en el contexto y no cambió.
- `rg` antes de abrir archivos; rangos de líneas en archivos largos.
- Compilar y probar solo el crate o la vista tocada; puerta rápida por tarea y completa una vez por feature.
- En F01 se deja el esqueleto entero (crates vacíos, puertos, fakes de `hop-testing`, `app/` con `ipc/` y `textos/`) para que las features siguientes solo rellenen.
- Leer la spec una vez por feature: su fila de 14 y las secciones que cita. No volver a leerla en cada tarea.
- Respuesta de una línea por tarea en la construcción continua; el resumen va al cerrar cada fase (4.6).
- Salida de Cargo y npm recortada; fallas con `tools/fallas.sh`, no con logs completos.
- Imágenes: solo la de 4.5, reducida.
- Ediciones pequeñas con `Edit`; `Write` solo para archivos nuevos o reescritos por completo.
- Respuestas al usuario cortas: qué cambió, cómo se probó, qué no se probó.
- Sin navegador. La app en vivo solo si el usuario la pide.
- **Sin subagentes, workflows ni sesiones paralelas**: están bloqueados en `.claude/settings.json`. Todo el trabajo ocurre en la sesión actual. El agente de pruebas de la sección 11 es esta misma sesión: no se construye otro agente ni CI.

## 8. Convenciones de código y pruebas

- Se respeta exactamente el nombre que da la spec (`hop-core`, `bottle_id`, `run_id`, `covers`, `schema_version`, `gfx.d3d11`, `Funciona perfecto`). Lo que la spec no nombra: API técnica en inglés en Rust (`ProfileResolver`, `BottleStore`); en la UI, vistas, hooks y eventos en español como la spec (`BibliotecaVista`, `useBiblioteca`, `alEvento`).
- Comentarios solo donde el porqué no es obvio, citando la sección o la corrección (`// 10.6: SSIM ≥ 0,98`, `// RNF-09: conserva partidas`, `// pedido del usuario: …`).
- Rust: edición 2024, `clippy` sin avisos, sin `unwrap()` fuera de pruebas, sin `unsafe` salvo en el puente de captura (con comentario de por qué).
- Pruebas: nextest, insta, proptest, Vitest, Testing Library, Playwright. Sin librerías de mocks; fakes en `hop-testing` y en `app/src/ipc/falso.ts`. Nombres en español. Sin `sleep`; tiempo con `FakeClock` o temporizadores falsos de Vitest. `HOP_HOME` siempre temporal (13.1).
- Toda prueba de compatibilidad declara `covers` (Regla 2). Todo bug encontrado deja su prueba o su traza (Regla 3).
