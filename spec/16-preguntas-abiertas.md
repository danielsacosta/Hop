## 16. Preguntas abiertas

Cada pregunta trae el supuesto que se usa mientras no se responda. Al responderse, se actualiza la sección que afecta y se marca aquí como resuelta.

| # | Pregunta | Supuesto mientras tanto | Afecta |
| --- | --- | --- | --- |
| P1 | ¿Un solo prefijo con Steam y todos los juegos, o un bottle por juego (como dice `bottles` en el canvas) que comparte el cliente de Steam? | Bottle `steam` con cliente y biblioteca; bottle de juego = clon APFS del de Steam con el stack del juego. Se valida con una prueba de concepto al empezar F04 | 8.2, F04, F09 |
| P2 | Licencia de D3DMetal (R1) | No se redistribuye; se detecta si el usuario lo instaló | 8.1, F03 |
| P3 | El canvas no ubica la interfaz ni Steam en su orden de construcción. ¿Van después del harness base, como propone la spec? | Fase 2 entre canvas F1 y F2 (14) | 14 |
| P4 | ¿De dónde salen los frametimes de un juego real con cada traductor (HUD de DXVK, HUD de Metal, log)? | Las sondas los miden ellas mismas; para juegos, se define en F05 y se registra como decisión | 6.1 `metrics`, V5 |
| P5 | Un juego sin bloqueantes, nunca corrido y con confianza < 0,9 no cae en ningún veredicto de 9.4. ¿Qué ve el usuario? | No muestra punto ni texto de veredicto; filtros «Funcionan» y «Compatibles» no lo incluyen | 9.4, V2, V8 |
| P6 | V7 ofrece «English». ¿Se traduce en v1? | Solo español; el selector existe y «English» se habilita cuando haya `en.ts` | 5.6, 12.1 |
| P7 | ScreenCaptureKit desde Rust: ¿crate o puente Swift? | Se decide en F05 | 12.4 |
| P8 | Identificador del bundle y nombre del desarrollador para firmar y notarizar | `com.hop.app`, sin firma hasta tenerlo | 12.1, RNF-11 |
| P9 | ¿Las sondas se compilan en la Mac (mingw-w64 con Homebrew) o solo en CI? | En la Mac si el usuario instala mingw-w64; si no, solo en CI | 12.6, F08 |
| P10 | ¿De dónde se descargan los stacks («Componentes de Hop»)? El canvas no nombra un servicio | GitHub Releases del repo `hop`, con manifiesto y sha256 | 8.1, F03, RF-40 |
| P11 | V4 solo ofrece «D3DMetal» y «DXVK + MoltenVK»; el canvas también usa DXMT. ¿DXMT aparece en el selector? | El selector muestra los traductores del perfil del juego que estén instalados; el texto de DXMT es «DXMT» | 5.6 V4 |
| P12 | V3 «Configuración» dice «Automática». ¿Qué dice con overrides de usuario? | «Personalizada» | 5.6 V3 |
| P13 | La arquitectura menciona temperatura y logs en vivo en Ejecución; el diseño muestra FPS, CPU y memoria | Gana el diseño (R5) | V5 |
