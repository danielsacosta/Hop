## 1. Resumen y contexto

Hop es una app de escritorio para macOS en Apple Silicon que deja jugar la biblioteca de Steam para Windows sin configurar nada. Debajo usa Wine (en modo WoW64) y un traductor gráfico que se elige por juego (DXVK + MoltenVK, DXMT o D3DMetal). El usuario ve sus juegos, un nivel de compatibilidad por juego y un botón «Jugar».

Lema de marca: «El control que lleva tus juegos de Windows a tu Mac». Frase del primer arranque: «Tus juegos de Steam, en tu Mac.»

### 1.1 Cómo funciona, en una línea por pieza

- **Interfaz** (Tauri 2 + React): solo muestra estado y llama comandos del núcleo por IPC.
- **hop-core** (Rust + tokio): la única pieza que toca Wine, Steam y el sistema de archivos. Lee la biblioteca de Steam, crea los prefijos de Wine (bottles), resuelve el perfil de cada juego, lanza el proceso y mide.
- **hop-scan**: analiza el `.exe` sin ejecutarlo y saca el vector de features del juego (API gráfica, arquitectura, audio, input, motor, DRM…).
- **Perfiles** (`hop-profiles`, repo aparte): un TOML por juego y por traductor, firmados y publicados como un JSON que la app descarga al abrir.
- **Pruebas de compatibilidad** (L0 a L6): se prueban las *features* que usan los juegos, no los juegos uno por uno. Con eso se predice si un juego funciona sin haberlo corrido.
- **Agente de pruebas**: el mismo agente que desarrolla Hop prueba en el momento en que desarrolla (elige qué correr, clasifica fallos, hace bisect, arregla o reporta y propone perfiles). No hay CI ni pipelines. Nunca decide si una prueba pasó.

### 1.2 Usuario

Una persona con Mac de Apple Silicon y biblioteca de Steam de Windows, que no quiere aprender qué es Wine. Todo viene configurado; los ajustes por juego existen «solo si algo falla».

### 1.3 Contexto técnico

- macOS ya no ejecuta código x86 de 32 bits: los juegos de 32 bits necesitan Wine en WoW64. Rosetta 2 traduce la CPU x86 a ARM.
- No hay Direct3D en macOS: se traduce a Metal, directo (DXMT, D3DMetal) o vía Vulkan (DXVK + MoltenVK).
- Los juegos con anticheat a nivel kernel no pueden correr y se marcan «No compatible» por detección.
