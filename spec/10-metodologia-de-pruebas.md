## 10. Metodología de pruebas de compatibilidad (L0 a L6)

Fuente: hoja B del canvas. Esta sección define cómo Hop prueba la compatibilidad; 13 dice cómo se organiza el código de esas pruebas.

### 10.1 Reglas

1. Pasa o falla lo decide código determinista. Nunca un humano ni el agente.
2. Cada prueba declara qué features cubre con `covers`.
3. Cada bug encontrado se convierte en una prueba de feature o en una traza.
4. Un stack es inmutable: Wine, traductor y versiones exactas, con un id.

### 10.2 Niveles

| Nivel | Nombre | Qué prueba | Dónde corre | Cuándo | Tiempo máximo |
| --- | --- | --- | --- | --- | --- |
| L0 | Unitarias | Lógica de Rust: perfiles, VDF y ACF de Steam, elección de traductor, hop-scan contra un corpus de exe. UI con `mockIPC` | GitHub Actions, macOS arm64 | Cada push | 3 min |
| L1 | Integración | Crear un bottle, lanzar un exe de consola, leer logs, exit code y limpieza | GitHub Actions, macOS arm64 | Cada push | 10 min |
| L2 | Conformance | Suites de Wine para d3d8, d3d9, d3d10core, d3d11 y dxgi, contra cada traductor del stack | Mac mini M4 | Cada PR | 30 min |
| L3 | Sondas | hop-probe: gráficos, audio, input, video y CPU, en 32 y 64 bits | Mac mini M4 | Cada PR | 20 min |
| L4 | Trazas | Replay con apitrace de juegos reales; frames contra referencia de Windows | Mac mini M4 | Cada merge a main | 45 min |
| L5 | Juegos reales | Oráculo genérico sobre 15 a 20 juegos representativos; una vez por semana, toda la biblioteca de pruebas | Mac mini M4 | Cada noche | 3 h |
| L6 | Telemetría | Reportes opt-in de usuarios con el mismo oráculo genérico | Equipos de usuarios | Continuo | — |

### 10.3 Sondas sintéticas: hop-probe

Exe de Windows propios, compilados para 32 y 64 bits. Cada una prueba pocas features, siempre de forma determinista: semilla fija y sin depender del reloj. Hop la corre como un juego, con `hop run`.

Cómo corre cada sonda:
1. Crea el dispositivo con la API que prueba (por ejemplo D3D11, nivel de features 11_0).
2. Renderiza 300 frames de calentamiento y luego 600 medidos de una escena fija.
3. Lee el frame 600 de vuelta a la CPU, calcula su hash y guarda el PNG.
4. Escribe el JSON de resultados y sale con un código estable.

Códigos: **0** ok · **10** no pudo crear el dispositivo · **20** imagen inválida · **30** timeout.

```json
{
  "schema_version": 1,
  "probe": "gfx.d3d11.basic_scene",
  "arch": "x86_64",
  "covers": ["gfx.d3d11", "gfx.sm5"],
  "frame_hash": "sha256:a91f…",
  "frame_png": "frame_600.png",
  "fps_p50": 118.4,
  "fps_p1": 74.2,
  "frametime_ms": [8.4, 8.5],
  "ok": true
}
```

Sondas iniciales:

| Sonda | Cubre | Qué verifica |
| --- | --- | --- |
| `gfx.d3d9.fixed_and_sm3` | gfx.d3d9 gfx.sm2 gfx.sm3 arch.i386 | Pipeline fijo y shaders 3.0, como GTA IV. En 32 bits |
| `gfx.d3d11.basic_scene` | gfx.d3d11 gfx.sm5 gfx.dxgi | Escena con texturas, MSAA y swapchain flip |
| `gfx.d3d11.compute` | gfx.d3d11 gfx.sm5 | Compute shaders y UAV, que usan Unreal y Unity |
| `gfx.d3d12.basic_scene` | gfx.d3d12 gfx.dxgi | Misma escena en D3D12. Solo con D3DMetal |
| `audio.xaudio2` | audio.xaudio2_7 audio.xaudio2_9 | Abre el dispositivo y reproduce un tono que luego se mide en el loopback |
| `input.xinput` | input.xinput1_3 input.xinput1_4 | Mando virtual que inyecta una secuencia fija y la sonda la lee |
| `video.mf` | video.mf | Decodifica un MP4 H.264 de prueba y compara un frame |
| `cpu.avx2` | arch.avx arch.avx2 | Ejecuta instrucciones AVX2 y verifica el resultado con Rosetta 2 |

### 10.4 Replay de trazas

| Paso | Cuándo | Qué |
| --- | --- | --- |
| 1 · Grabar en Windows | Una vez | Se juegan 60 a 120 s con apitrace en un PC con Windows y GPU real |
| 2 · Referencia | Una vez | Se repite la traza en Windows y se guardan los frames de control |
| 3 · Replay en Hop | Cada merge | `d3dretrace.exe` corre dentro de un bottle con el stack que se prueba |
| 4 · Comparar | Cada merge | Cada frame de control contra su referencia, más los frametimes |

Cada traza se guarda con un manifiesto: juego, motor, API, frames de control y features que cubre. Una traza de más de 2 GB se recorta a una escena de 60 s. Los binarios de trazas no van en git (R2); el repo guarda solo manifiestos en `traces/`.

### 10.5 Juegos representativos (L5)

Uno o dos por cada combinación de motor y API, para que cada feature del mapa tenga al menos un juego real que la use. La lista sale de la biblioteca de Steam de la cuenta de pruebas.

| Hueco | Ejemplo |
| --- | --- |
| RAGE · D3D9 · 32 bits | GTA IV |
| RAGE · D3D11 | GTA V Legacy |
| Unity · D3D11 | Hollow Knight |
| Unreal 4 · D3D11 | [elegir de la biblioteca] |
| Unreal 5 · D3D12 | [elegir de la biblioteca] |
| Source · D3D9 | [elegir de la biblioteca] |
| Motor propio · D3D12 | Elden Ring |
| MonoGame o XNA · D3D9/11 | [elegir de la biblioteca] |

### 10.6 Oráculos y umbrales

Valores iniciales. Se calibran con las primeras 4 semanas de datos y desde entonces **solo los cambia una persona en un PR**.

| Oráculo | Verde si… | Aplica a |
| --- | --- | --- |
| Imagen | SSIM de 0,98 o más contra la referencia; cada traductor puede tener su propia tolerancia | L3, L4 |
| Rendimiento | p50 y 1% low no bajan más del 10% frente a main; mediana de 3 corridas | L3, L4, L5 |
| Proceso vivo | El proceso sigue corriendo a los 90 s | L5, L6 |
| Frames | 300 frames presentados o más | L5, L6 |
| Pantalla válida | Entropía de la captura mayor a 3,0 bits: ni negra ni de un solo color | L5, L6 |
| Sin errores | Ninguna ventana de error de Wine y ninguna línea `err:` de una lista de patrones fatales | L1 a L6 |
| Memoria | La memoria residente crece menos del 15% entre los segundos 30 y 90 | L5 |
| Audio | Se abrió un dispositivo de audio | L5 |
| Arranque | Primer frame en 45 s o menos, con la caché de shaders caliente | L5 |

Los umbrales viven en un solo archivo versionado (`oracles.toml`, 12.2), nunca repartidos en el código.

### 10.7 Pruebas inestables

Si una prueba falla, se repite 2 veces. Si pasa en un reintento, queda marcada como **inestable**, no bloquea el merge y se reporta. Si sale inestable 3 veces en 7 días, entra en **cuarentena** hasta que alguien la arregle.
