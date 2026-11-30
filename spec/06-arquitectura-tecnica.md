## 6. Arquitectura técnica

Fuente: hoja A del canvas. Hop es una app de escritorio en Rust + Tauri 2. Cada capa solo habla con la de abajo. «Nuestro» es código de Hop; «Dependencia» se configura pero no se modifica.

### 6.1 Capas

| Capa | Dueño | Qué es | Módulos |
| --- | --- | --- | --- |
| Interfaz | Nuestro | Tauri 2 con frontend en TypeScript. Solo muestra estado y llama comandos del núcleo por IPC | Biblioteca (lista con nivel de compatibilidad) · Detalle y ajustes (perfil activo, traductor y overrides) · Ejecución (FPS, métricas y logs en vivo) · Reportar (envío opt-in a telemetría) |
| hop-core | Nuestro | Crate de Rust con tokio. La única pieza que toca Wine, Steam y el sistema de archivos | `library` (lee `libraryfolders.vdf` y `appmanifest_*.acf`) · `bottles` (crea, versiona y clona prefijos por juego) · `profiles` (resuelve base + juego + usuario) · `launcher` (lanza con su entorno y vigila el ciclo de vida) · `metrics` (frametimes, memoria, temperatura, eventos del log) · `telemetry` (empaqueta el reporte anónimo si el usuario acepta) |
| hop-scan | Nuestro | Analiza el `.exe` sin ejecutarlo y devuelve el vector de features | `pe` (i386 o x86_64 e imports de DLL, con goblin) · `engine` (motor por archivos firma: `UnityPlayer.dll`, `*-Win64-Shipping.exe`…) · `drm` (steam_api, Denuvo, EasyAntiCheat, BattlEye) · `features` (traduce a la taxonomía de 9.2) |
| Runtime de Windows | Dependencia | Wine en modo WoW64 (corre 32 bits en macOS). El traductor se elige por perfil | Wine · DXVK + MoltenVK (D3D9–D3D11 → Vulkan → Metal) · DXMT (D3D10 y D3D11 → Metal) · D3DMetal (D3D11 y D3D12 → Metal; licencia por confirmar, 15) |
| macOS | Dependencia | Fuera de nuestro control; solo se mide | Rosetta 2 · Metal · Game Mode |

hop-core también incluye, **(decisión de la spec)**, los módulos `steam` (instalar y controlar el cliente de Steam dentro de su bottle, RF-01 a RF-06), `stacks` (instalar y listar stacks, 8.1), `capture` (ScreenCaptureKit) y `state` (estado local, 8.5). Ver 12.

### 6.2 Servicios fuera de la app

| Servicio | Qué es |
| --- | --- |
| `hop-profiles` | Repo de GitHub con un perfil TOML por juego y por traductor. Al cambiarlo, el agente lo valida contra el JSON Schema y lo firma con `cargo xtask perfiles`; publicarlo como un solo JSON en GitHub Pages es un push del usuario. La app lo descarga al abrir. El agente propone cambios como commits que el usuario revisa |
| `hop-results` | SQLite local (`results.db` junto a `runs/`) con cada corrida de prueba: commit, stack, prueba, veredicto, métricas y ruta a la evidencia. Capturas y logs quedan en `runs/` |
| `hop-telemetry` | API pequeña que recibe reportes opt-in: juego, perfil, versión del stack, veredicto del oráculo y FPS. Nunca guarda nombre de usuario de Steam ni rutas personales |
| Tablero | Página estática que genera `cargo xtask tablero` desde `hop-results`, con compatibilidad y FPS por commit |

### 6.3 Tecnologías

| Pieza | Tecnología | Por qué |
| --- | --- | --- |
| App de escritorio | Tauri 2, Rust estable | Binario liviano y backend nativo que maneja procesos |
| Interfaz | TypeScript, React, Vite | Las vistas ya están diseñadas |
| Async y procesos | tokio | Vigilar Wine, logs y métricas en paralelo |
| Lectura del .exe | goblin | Tabla de imports PE sin ejecutar nada |
| Perfiles | TOML + serde, validados con JSON Schema | Legibles, revisables en un PR y versionados |
| Capa Windows | Wine (WoW64) | La misma base de CrossOver, de código abierto |
| Gráficos | DXVK, MoltenVK, DXMT, D3DMetal | Cada juego usa el traductor que mejor le va |
| Pruebas en Rust | cargo-nextest, insta, proptest | Rápidas, con snapshots y casos generados |
| Sondas | Rust con el crate `windows`, targets `x86_64-pc-windows-gnu` e `i686-pc-windows-gnu` | Exe de prueba propios de 32 y 64 bits |
| Trazas | apitrace (d3dretrace) | Grabar un juego una vez y repetirlo siempre |
| Conformance | Pruebas de Wine (`dlls/*/tests`) | Miles de casos D3D8–D3D11 ya escritos |
| Comparar imágenes | dssim (SSIM) | Tolera pequeñas diferencias entre traductores |
| Capturas | ScreenCaptureKit | Captura la ventana del juego sin enfocarla |
| Pruebas de UI | Playwright + `mockIPC` de Tauri | `tauri-driver` no funciona en macOS |
| Resultados | SQLite local | Historial por commit sin servicios ni servidores |
| Tablero | HTML estático generado en local | Sin servidor ni despliegue |
| Agente | El agente que desarrolla Hop, con la skill `implement-skill` | Prueba mientras desarrolla, sin CI (11) |
