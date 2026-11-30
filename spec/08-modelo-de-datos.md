## 8. Modelo de datos: stacks, bottles, perfiles y estado local

### 8.1 Stack

Un stack es **inmutable** (Regla 4): Wine, traductor y versiones exactas, con un id.

- Id: `wine-<versión>+<traductor>-<versión>`, por ejemplo `wine-10.x+dxvk-2.x` (las `x` del canvas se reemplazan por la versión exacta al construir).
- Traductores: `dxvk` (incluye MoltenVK; su versión va en el manifiesto), `dxmt`, `d3dmetal`.
- Manifiesto `stack.toml` dentro del stack: id, versiones de cada pieza, sha256 de cada archivo y origen.
- Cambiar una versión crea un stack nuevo. Un stack instalado nunca se edita.
- D3DMetal no se redistribuye mientras la licencia no esté confirmada: si el usuario lo tiene instalado (Game Porting Toolkit), Hop lo detecta y arma stacks con él (15, P2).

### 8.2 Bottle

Prefijo de Wine creado con un stack fijo.

| Campo | Qué es |
| --- | --- |
| `bottle_id` | Id estable |
| `stack_id` | Stack con que se creó |
| `version` | Sube al cambiar el stack o restablecer; las anteriores se pueden clonar |
| `kind` | `steam` (cliente de Steam y biblioteca), `game` (un juego), `probe` (sondas y pruebas, efímero) |
| Rutas | Prefijo, `drive_c`, carpetas de partidas guardadas conocidas |

Restablecer (`hop bottle reset`) recrea el prefijo y conserva las partidas guardadas (RNF-09): se copian antes y se restauran después. Las rutas de partidas vienen del perfil del juego o, sin perfil, de las carpetas estándar de Windows (`Documents/My Games`, `AppData/*`, `Saved Games`).

Cómo se relacionan el bottle de Steam y los de cada juego queda por validar en F04 (P1, 16). Supuesto mientras tanto: el bottle `steam` tiene el cliente y la biblioteca; el bottle de un juego es un clon APFS (`clonefile`) del de Steam con el stack del juego, para que `steam_api` encuentre el cliente.

### 8.3 Perfil

TOML con tres capas que se resuelven en orden, la última gana: **base** (por traductor) → **juego** (`hop-profiles`) → **usuario** (overrides de V4).

```toml
# perfil de juego (hop-profiles/games/<appid>.toml)
schema_version = 1
appid = 1145360            # Hades
stack = "wine-10.x+d3dmetal-2.x"
translator_fallback = "dxvk"   # el que ofrece V6 paso 1
directx = 11

[env]
WINEESYNC = "1"

[dll_overrides]
d3d11 = "native"

[options]
show_fps = false
performance_mode = false
vsync = true

[saves]
paths = ["%APPDATA%/Supergiant Games/Hades"]
```

- Esquema: `schemas/profile.schema.json`, generado desde los tipos de `hop-model`. `cargo xtask perfiles` lo usa para validar los perfiles antes de firmarlos.
- Distribución: `hop-profiles` publica `profiles.json` (todas las capas base y de juego) más su firma en GitHub Pages. La app lo descarga al abrir, verifica la firma con la clave pública incluida en el binario y lo guarda en caché (RF-50, RNF-07).
- Capa de usuario: `~/Library/Hop/profiles/user/<appid>.toml`. «Restablecer ajustes» la borra.
- `hop profile resolve` devuelve el resultado y, por cada clave, de qué capa vino.

### 8.4 Carpetas

Raíz `~/Library/Hop/` (V7 muestra `~/Library/Hop/Steam` como carpeta de juegos). Se puede mover con `HOP_HOME`, que las pruebas siempre usan (13.1).

```
~/Library/Hop/
├── Steam/            bottle «steam»: cliente de Steam y biblioteca (carpeta de juegos, RF-41)
├── bottles/<id>/     bottles de juego y de sonda
├── stacks/<id>/      stacks instalados (inmutables)
├── profiles/         profiles.json en caché, su firma y user/<appid>.toml
├── runs/<run_id>/    run.json, log, frametimes, capturas
├── scan/<appid>.json vector de features de cada juego
└── hop.db            estado local (8.5)
```

### 8.5 Estado local

SQLite (`hop.db`) **(decisión de la spec)**:

| Tabla | Campos |
| --- | --- |
| `game` | `appid`, nombre, desarrollador, género, tamaño, instalado, favorito, oculto, avisar |
| `session` | `id`, `appid`, inicio, fin, `run_id`, salida |
| `verdict` | `appid`, `stack_id`, veredicto, confianza, calculado_en |
| `setting` | clave, valor (actualizar automáticamente, abrir al iniciar, idioma, telemetría aceptada) |

Migraciones versionadas y nunca destructivas.

### 8.6 Corrida (`run.json`)

`run_id`, comando, `appid` o sonda, `stack_id`, `bottle_id`, perfil resuelto, inicio, fin, `exit_code`, frametimes (o ruta), memoria muestreada, eventos del log, capturas, y el veredicto de cada oráculo aplicado (10.6). Es lo que se guarda en `hop-results`.
