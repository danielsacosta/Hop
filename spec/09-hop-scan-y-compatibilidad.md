## 9. hop-scan, mapa de features y compatibilidad

Fuente: hoja B del canvas. Se prueban las features que usan los juegos, no los juegos uno por uno. Un juego es una combinación de features: si cada feature está cubierta por pruebas en verde para un stack, se predice que el juego funciona sin haberlo corrido. Los juegos reales solo confirman la predicción.

### 9.1 hop-scan

Analiza la carpeta del juego y su `.exe` principal **sin ejecutar nada**:

| Módulo | Detecta |
| --- | --- |
| `pe` | Arquitectura (i386, x86_64) e imports de DLL, con goblin |
| `engine` | Motor por archivos firma (`UnityPlayer.dll`, `*-Win64-Shipping.exe`, …) |
| `drm` | steam_api, Denuvo, EasyAntiCheat, BattlEye |
| `features` | Traduce lo anterior a la taxonomía de 9.2 |

Salida (`hop scan`): `features[]`, `engine`, `arch`, `blocking[]`. Se guarda en `scan/<appid>.json` (8.4). Se valida contra un corpus de exe en L0.

### 9.2 Mapa de features

Las marcadas **bloqueante** hacen que el juego quede «No compatible» de una vez.

| Espacio | Features |
| --- | --- |
| `gfx` | `d3d8`, `d3d9`, `d3d10`, `d3d11`, `d3d12`, `dxgi`, `sm2`, `sm3`, `sm4`, `sm5` |
| `arch` | `i386`, `x86_64`, `avx`, `avx2` |
| `audio` | `xaudio2_7`, `xaudio2_9`, `dsound`, `fmod`, `wwise` |
| `input` | `xinput1_3`, `xinput1_4`, `dinput8`, `rawinput` |
| `video` | `mf`, `bink`, `dshow` |
| `runtime` | `vcrun`, `dotnet`, `physx` |
| `platform` | `steam_api`, `ea_app`, `ubisoft_connect`, `rockstar_launcher` |
| `engine` | `unity`, `ue4`, `ue5`, `source`, `rage`, `idtech`, `gamemaker`, `godot` |
| `drm` | `denuvo`; bloqueantes: `battleye`, `eac_kernel`, `vanguard` |

Ids completos con punto: `gfx.d3d11`, `drm.battleye`. La lista vive como dato en `hop-model` y es la misma que usan las pruebas con `covers` (Regla 2, 10.1).

### 9.3 Confianza

```
F_juego   = features que detecta hop-scan
F_verdes  = features con todas sus pruebas en verde para el stack S
confianza(juego, S) = |F_juego ∩ F_verdes| / |F_juego|
si F_juego ∩ F_bloqueantes ≠ ∅ → No compatible
```

Una feature sin ninguna prueba cuenta como **no verde**: el mapa muestra dónde falta cobertura.

### 9.4 Veredicto que ve el usuario

| Veredicto | Regla |
| --- | --- |
| Funciona perfecto | L5 en verde y p50 de 60 FPS o más a 1080p en calidad media |
| Jugable | L5 en verde y p50 de 30 FPS o más |
| Debería funcionar | Nunca corrido, pero con confianza de 0,9 o más |
| No compatible | Tiene una feature bloqueante, o L5 en rojo |

Un juego sin bloqueantes, nunca corrido y con confianza menor a 0,9 no tiene veredicto de esta tabla (P5, 16). El veredicto lo calcula `hop-core` con datos de `hop-results` y de `profiles.json`; nunca se escribe a mano.

En la tarjeta, «No compatible» por una feature `drm` bloqueante se muestra como «Anti-cheat: no compatible» (5.6).
