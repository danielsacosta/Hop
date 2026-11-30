## 11. Agente de pruebas

Fuente: hoja C del canvas, adaptada por pedido del usuario: **no hay CI, pipelines, cron, runners ni servidores de pruebas**. El agente de pruebas es el mismo agente que desarrolla Hop (la sesión de Claude Code que sigue la skill `implement-skill`). Prueba en el momento en que desarrolla: decide qué correr, lo corre, lee los fallos, busca el commit culpable y arregla o reporta con evidencia. **No decide si una prueba pasó**: eso lo deciden los oráculos de 10.6.

### 11.1 Cuándo prueba

Solo mientras trabaja, nunca por calendario ni por eventos externos:

| Momento | Qué corre | Referencia |
| --- | --- | --- |
| Cada tarea | Las pruebas de lo que tocó y la puerta rápida | Skill 4.3 y 6, 13.5 |
| Cada feature | La puerta completa | 13.5 |
| Cada fase | Su punto de control de punta a punta | 13.6 |
| Cuando el usuario lo pide | Lo que pida: una versión nueva de Wine, DXVK, DXMT o macOS, un juego, la matriz de un stack | Prompt del usuario |

L4 a L6 y los juegos reales (L5) solo corren si el usuario lo pide en el prompt, porque usan trazas grabadas, su cuenta de Steam o datos de usuarios.

### 11.2 Ciclo

| Paso | Qué hace | Con qué |
| --- | --- | --- |
| 1 Leer el cambio | Mira el diff y anota qué módulos y features toca | `git diff` |
| 2 Elegir pruebas | Cruza las features tocadas con el mapa y elige solo las pruebas que las cubren (skill 4.3) | `hop coverage`, `probes/catalogo.toml` (`covers`) |
| 3 Ejecutar | Corre las pruebas elegidas. No interpreta nada mientras corren | `tools/puerta.sh`, `hop run`, `tools/control-fase<n>.sh` |
| 4 Clasificar | Lee el veredicto de cada oráculo y los artefactos, y clasifica cada fallo (11.4) | `tools/fallas.sh`, `hop session log`, `hop capture` |
| 5 Aislar | Si es regresión, `git bisect run` con la prueba como criterio hasta el primer commit malo | `git bisect` |
| 6 Arreglar o reportar | Arregla en el mismo cambio (skill 4.4) o, si no puede, lo reporta al usuario con la plantilla de 11.5 | Código, perfiles, respuesta |

Después del paso 6 vuelve al 3. Solo da un arreglo por verificado si los oráculos dan verde.

Todo pasa por el CLI `hop` (7, RF-60) y los scripts de `tools/`; el agente nunca enlaza `hop-core` ni hace clics sobre la app.

### 11.3 Límites

- No toca oráculos, umbrales ni pruebas existentes para que algo pase (skill 4.4). Esos cambios solo los pide el usuario.
- Nunca usa la cuenta de Steam del usuario, su `~/Library/Hop` ni juegos reales sin que el usuario lo pida; trabaja en un `HOP_HOME` temporal. Nunca ve contraseñas ni tokens.
- Gasta lo justo: prueba solo lo que el cambio toca y deja el resto a la puerta (skill 7). Si el mismo fallo sigue tras 3 intentos distintos, para y lo cuenta (skill 4.4).
- Cada conclusión lleva su evidencia: `run_id`, capturas, diff de frames o líneas del log.
- Si no encuentra la causa, lo dice. No inventa un arreglo.

### 11.4 Clasificación de fallos

| Clase | Señal | Acción |
| --- | --- | --- |
| Regresión | Verde en el commit anterior y rojo con el cambio, de forma reproducible | Bisect y arreglo antes de seguir |
| Inestable | Pasa en un reintento o cambia entre corridas iguales | Se marca y se reporta (10.7) |
| Entorno | Sin stack instalado, sin mingw-w64, disco lleno o Steam sin sesión | Avisar al usuario y no culpar al código |
| Juego | Falla también en el stack anterior y en Windows anda bien | Nueva feature o traza, más un perfil propuesto |
| Límite del stack | Una sonda corre, deja su resultado y un oráculo la marca (10.3.5) | Dato de compatibilidad, no bloquea |

### 11.5 Reporte

Cuando no puede arreglarlo en el cambio, lo cuenta al usuario en la respuesta, corto:

```
Regresión: gfx.d3d9 en wine-11.21+dxvk-1.10.3
Primer commit malo: a1b2c3d (bisect, 6 pasos)
Pruebas en rojo: L3 gfx.d3d9.fixed_and_sm3
Evidencia: run-1796037467-1 · SSIM 0,71 · frame_diff.png
Juegos afectados (mapa): 214 con gfx.d3d9
Propuesta: fijar dxvk a la versión anterior en el perfil base
```

### 11.6 De exploración a prueba fija

Solo cuando el usuario lo pide para un juego (F20):

1. El agente lanza el juego con `hop run` y usa `hop capture` para pasar intros y menús hasta llegar al juego.
2. Graba cada input y un punto de control por pantalla: un hash perceptual de la captura.
3. Lo guarda como `scripts/<appid>.toml`, que el usuario revisa en el commit.
4. Desde entonces L5 repite ese script de forma determinista. Si un punto de control no coincide, la prueba falla y el agente investiga.

```toml
# scripts/12210.toml (GTA IV)
appid = 12210
recorded_by = "agent"
stack = "wine-11.21+dxvk-1.10.3"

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
