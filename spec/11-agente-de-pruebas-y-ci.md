## 11. Agente de pruebas y CI

Fuente: hoja C del canvas. Un agente de IA (parte del **producto**, no de las sesiones de desarrollo) hace el trabajo manual alrededor de las pruebas: decide qué correr, lee los fallos, busca el commit culpable, reporta con evidencia y propone el arreglo. **No decide si una prueba pasó**: eso lo deciden los oráculos de 10.6.

### 11.1 Cuándo se activa

PR abierto o actualizado · Merge a main · Nightly 02:00 (hora de Bogotá) · Nueva versión de Wine, DXVK, DXMT o macOS · Fallo nuevo en telemetría · Juego nuevo en la biblioteca de pruebas.

### 11.2 Ciclo

| Paso | Qué hace | Herramientas |
| --- | --- | --- |
| 1 Leer el cambio | Lee el diff del PR o el changelog de la dependencia y anota qué módulos y features toca | `get_change` |
| 2 Elegir pruebas | Cruza las features tocadas con el mapa y elige las pruebas que las cubren, más un conjunto mínimo fijo que siempre corre | `list_features` · `select_tests` |
| 3 Ejecutar | Lanza las suites en el runner. No interpreta nada mientras corren | `run_suite` · `run_game` |
| 4 Clasificar | Lee el veredicto de cada oráculo y los artefactos, y clasifica cada fallo (11.6) | `get_run` · `capture` · `compare` |
| 5 Aislar | Si es regresión, `git bisect` sobre Hop o sobre la versión de la dependencia hasta el primer commit malo | `bisect` |
| 6 Reportar y proponer | Issue con evidencia y, si el arreglo está en un perfil, PR en `hop-profiles` | `open_issue` · `open_pr` |

Después del paso 6 vuelve al 3 con el arreglo propuesto. Solo marca «arreglo verificado» si los oráculos dan verde.

### 11.3 Herramientas: servidor MCP `hop-test`

El agente **no tiene shell**. Solo usa estas herramientas, que por dentro llaman al CLI `hop` (7) y a la API de GitHub con permisos limitados.

| Herramienta | Qué hace | Permiso |
| --- | --- | --- |
| `get_change(ref)` | Diff del PR o changelog de una dependencia | Lectura |
| `list_features()` | Mapa de features con su cobertura actual | Lectura |
| `select_tests(features)` | Pruebas que cubren esas features, más el conjunto fijo | Lectura |
| `run_suite(level, stack, tests)` | Corre L1 a L4 y devuelve `run_id` | Ejecutar |
| `run_game(appid, profile, script)` | Corre L5 para un juego, con su script si lo tiene | Ejecutar |
| `get_run(run_id)` | Veredictos de los oráculos, métricas y enlaces a evidencia | Lectura |
| `capture(run_id)` | Captura actual, ventanas abiertas y cola del log | Lectura |
| `compare(image, baseline)` | SSIM e imagen de diferencias | Lectura |
| `bisect(repo, good, bad, test)` | Bisect automático con una prueba como criterio | Ejecutar |
| `explore_game(appid)` | Navega con visión e inputs, y graba el script | Ejecutar |
| `open_issue(template, data)` | Issue con la plantilla fija | Escribir: issues |
| `open_pr(repo, files)` | PR en `hop-profiles` o `scripts/`. Nunca merge | Escribir: PR |

### 11.4 Límites del agente

- Puede abrir PR solo en `hop-profiles` y `scripts/`. Nunca hace merge.
- No puede tocar oráculos, umbrales ni pruebas existentes. Esos cambios los hace una persona.
- Corre en el runner aislado. La sesión de Steam ya está iniciada en la máquina; nunca ve contraseñas ni tokens.
- Presupuesto por corrida: 45 min y un máximo de tokens fijo. Si se acaba, reporta lo que tiene y para.
- Cada conclusión lleva su evidencia: `run_id`, capturas, diff de frames y líneas del log.
- Si no encuentra la causa, lo dice. No inventa un arreglo.

### 11.5 De exploración a prueba fija

1. Con `explore_game`, el agente usa capturas y visión para pasar intros y menús hasta llegar al juego.
2. Graba cada input y un punto de control por pantalla: un hash perceptual de la captura.
3. Lo guarda como `scripts/<appid>.toml` en un PR para que una persona lo revise.
4. Desde entonces L5 repite ese script de forma determinista, sin el agente. Si un punto de control no coincide, la prueba falla y el agente investiga.

```toml
# scripts/12210.toml (GTA IV)
appid = 12210
recorded_by = "agent"
stack = "wine-10.x+dxvk-2.x"

[[step]]
wait_for = "phash:9c3e…"   # logo de Rockstar
input = "key:Escape"

[[step]]
wait_for = "phash:51a0…"   # menú principal
input = "key:Return"

[[step]]
wait_for = "phash:e7d2…"   # en juego
hold_s = 60                # medir FPS
```

### 11.6 Clasificación de fallos

| Clase | Señal | Acción |
| --- | --- | --- |
| Regresión | Verde en main y rojo en el cambio, de forma reproducible | Bisect y reporte bloqueante |
| Inestable | Pasa en un reintento o cambia entre corridas iguales | Marcar, contar y cuarentena si se repite (10.7) |
| Infraestructura | Runner sin GPU, disco lleno o Steam sin sesión | Avisar a la persona y no culpar al código |
| Juego | Falla también en el stack anterior y en Windows anda bien | Nueva feature o traza, más un perfil propuesto |

### 11.7 Plantilla del issue

```
## Regresión: gfx.d3d9 en dxvk-2.x
Stack: wine-10.x+dxvk-2.x
Primer commit malo: a1b2c3d (bisect, 6 pasos)
Pruebas en rojo: L3 gfx.d3d9.fixed_and_sm3
Evidencia: run 8812 · SSIM 0,71 · frame_diff.png
Juegos afectados (mapa): 214 con gfx.d3d9
Propuesta: PR #57 fija dxvk a 2.x-1
Estado: arreglo verificado en L3 y L4
```

### 11.8 Pipeline de CI

| Evento | Niveles | Runner | Papel del agente |
| --- | --- | --- | --- |
| Push | L0 L1 | GitHub Actions macOS arm64 | Ninguno |
| PR | L0 – L3 | Hosted + Mac mini M4 | Elige pruebas por impacto y comenta un resumen en el PR |
| Merge a main | L0 – L4 | Mac mini M4 | Clasifica fallos y hace bisect si hay regresión |
| Nightly | L5 | Mac mini M4 | Triage completo, issues, PR de perfiles y tablero |
| Semanal | L2 – L5, matriz completa | Mac mini M4 | Explora juegos sin script y recalcula la cobertura del mapa |

Un cambio se puede mergear cuando L0 a L4 están en verde y ningún oráculo de rendimiento reporta una caída de más del 10%. Los resultados se guardan en `hop-results` y el tablero se regenera después de cada corrida.
