# Spec · Hop, launcher de juegos de Steam para Mac

Nov 29, 2026 · @Santiago Acosta

| Campo | Valor |
| --- | --- |
| Producto | Hop: app de escritorio que corre juegos de Steam para Windows en Macs con Apple Silicon, con la configuración de compatibilidad resuelta por juego |
| Tipo de documento | Especificación de producto, diseño y técnica para construcción |
| Versión | 0.1 (bosquejo completo sacado del canvas; preguntas abiertas en 16) |
| Estado | Lista para construir la Fase 0 y la Fase 1 (14) |
| Plataforma | macOS 14 o superior, Apple Silicon (M1 en adelante). Rust + Tauri 2, interfaz en TypeScript + React |
| Diseño | [Hop · Launcher de juegos para Mac](https://claude.ai/artifact/HAovZ3oKZfRLZ9H7KZ3ApK) (fuente de verdad visual y técnica); exportación en [diseno/](diseno/README.md) |

**Índice**

1. [Resumen y contexto](01-resumen-y-contexto.md)
2. [Objetivos y no-objetivos](02-objetivos-y-no-objetivos.md)
3. [Requisitos funcionales](03-requisitos-funcionales.md)
4. [Requisitos no funcionales, permisos y privacidad](04-requisitos-no-funcionales-y-privacidad.md)
5. [Diseño de interfaz](05-diseno-de-interfaz.md)
6. [Arquitectura técnica](06-arquitectura-tecnica.md)
7. [Contrato de control: CLI `hop` e IPC](07-contrato-cli-e-ipc.md)
8. [Modelo de datos: stacks, bottles, perfiles y estado local](08-modelo-de-datos.md)
9. [hop-scan, mapa de features y compatibilidad](09-hop-scan-y-compatibilidad.md)
10. [Metodología de pruebas de compatibilidad (L0 a L6)](10-metodologia-de-pruebas.md)
11. [Agente de pruebas y CI](11-agente-de-pruebas-y-ci.md)
12. [Arquitectura de código](12-arquitectura-de-codigo.md)
13. [Estrategia de pruebas del código](13-estrategia-de-pruebas-del-codigo.md)
14. [Fases y features](14-fases.md)
15. [Limitaciones y riesgos](15-limitaciones-y-riesgos.md)
16. [Preguntas abiertas](16-preguntas-abiertas.md)
17. [Glosario](17-glosario.md)

Cómo leerla: producto en 1 a 4, interfaz en 5, sistema en 6 a 9, calidad en 10, 11 y 13, código en 12, plan en 14 y pendientes en 15 y 16.

**Orden ante contradicciones:** requisitos (3 y 4) → contrato de control (7) y metodología de pruebas (10) → diseño (5) → resto. Las secciones 12 y 13 dicen *cómo* construir lo demás; si contradicen otra sección, manda la otra y se corrigen.

**Procedencia.** Todo lo de 6, 7, 9, 10 y 11 sale de las hojas A, B y C del canvas (página «Ingeniería»), y lo de 5 sale de sus vistas. Lo que el canvas no decía y la spec decide se marca con **(decisión de la spec)**; lo que falta confirmar está en 16 con el supuesto que se usa mientras tanto.
