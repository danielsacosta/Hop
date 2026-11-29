## 17. Glosario

| Término | Significado |
| --- | --- |
| Bottle | Prefijo de Wine (un `C:` de Windows simulado) creado con un stack fijo (8.2) |
| Stack | Combinación inmutable de Wine, traductor gráfico y versiones exactas, con id (8.1) |
| Traductor | Pieza que traduce Direct3D a Metal: DXVK + MoltenVK, DXMT o D3DMetal |
| WoW64 | Modo de Wine que corre programas de 32 bits sin código de 32 bits del sistema |
| Perfil | Configuración TOML por juego y por traductor; se resuelve en capas base → juego → usuario (8.3) |
| Feature | Capacidad técnica que usa un juego (`gfx.d3d11`, `audio.xaudio2_9`…), detectada por hop-scan (9.2) |
| Bloqueante | Feature que hace al juego «No compatible» de una vez (anticheat de kernel) |
| Confianza | Fracción de las features del juego cubiertas por pruebas en verde para un stack (9.3) |
| Veredicto | Funciona perfecto, Jugable, Debería funcionar o No compatible (9.4) |
| Sonda | Exe de Windows propio y determinista que prueba pocas features (10.3) |
| Traza | Grabación con apitrace de una escena de un juego real, repetible (10.4) |
| Oráculo | Regla determinista que decide verde o rojo (10.6) |
| Inestable | Prueba que pasa en un reintento (10.7) |
| Corrida (`run`) | Una ejecución de `hop run` con su `run_id`, métricas y evidencia (8.6) |
| Agente | Orquestador de IA del producto que hace triage de pruebas (11). No confundir con las sesiones de desarrollo |
| Puerta de calidad | `tools/puerta.sh` (13.5); la rápida, `tools/puerta.sh rapida` |
| Punto de control | Prueba de punta a punta contra el código real que cierra una fase; al pasar deja la etiqueta `fase-<n>-ok` (13.6) |
| Cobertura | Estado de cada feature de 9.2 según sus pruebas, que da `hop coverage` (7.1) |
| `HOP_HOME` | Raíz de datos de Hop; `~/Library/Hop` por defecto |
