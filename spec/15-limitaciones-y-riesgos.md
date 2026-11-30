## 15. Limitaciones y riesgos

### 15.1 Riesgos por resolver antes de la versión 1 (canvas)

| # | Riesgo | Mientras tanto |
| --- | --- | --- |
| R1 | Confirmar si la licencia de D3DMetal (Game Porting Toolkit) permite redistribuirlo dentro de Hop | El usuario lo instala aparte y Hop solo lo detecta (8.1) |
| R2 | Licencias de Wine (LGPL), DXVK y MoltenVK (zlib y Apache 2.0) y DXMT, y cómo cumplirlas en un bundle firmado | Los componentes se descargan como stacks, fuera del bundle, con sus avisos de licencia |
| R3 | Juegos con anticheat de kernel (BattlEye, EasyAntiCheat en modo kernel, Vanguard) | Se marcan «No compatible» por detección, sin intentar correrlos |

### 15.2 Limitaciones técnicas

| # | Limitación | Efecto |
| --- | --- | --- |
| R4 | `tauri-driver` no funciona en macOS | La UI se prueba con Playwright + `mockIPC`, no con la app empaquetada |
| R5 | La temperatura en macOS necesita `powermetrics` con privilegios | V5 no muestra temperatura (el diseño muestra FPS, CPU y memoria); `metrics` no la mide |
| R6 | FPS de un juego real depende de la HUD o el log de cada traductor | Fuente de frametimes por traductor por definir (P4) |
| R7 | ScreenCaptureKit pide permiso de grabación de pantalla | Solo pruebas y telemetría lo usan |
| R8 | Steam para Windows cambia sin aviso | Con cada versión nueva del cliente, el usuario pide al agente probarla (11.1) |
| R9 | Rosetta 2 y Metal cambian con macOS | Con cada versión nueva de macOS, el usuario pide al agente probarla (11.1) |
| R10 | L2 a L5 necesitan GPU real y Steam con sesión | Corren en esta Mac (Apple Silicon); L4, L5 y los juegos reales solo cuando el usuario lo pide (11.1) |
