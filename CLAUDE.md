# Hop

App de escritorio para macOS (Apple Silicon, macOS 14+) que corre juegos de Steam para Windows con Wine y un traductor gráfico elegido por juego. Rust + Tauri 2, interfaz en TypeScript + React. Lo que la UI hace también lo hace el binario `hop`, que es la única interfaz de las pruebas.

## Reglas

- Responde siempre en español.
- **Para escribir o cambiar código usa la skill `implement-skill`.** Define la arquitectura, qué se prueba según lo que toca y cómo se cierra cada cambio.
- La spec en `spec/` es la fuente de verdad: no implementes nada que no pida. Ante ambigüedad o contradicción, usa el supuesto de `spec/16-preguntas-abiertas.md` o pregunta al usuario. No edites `spec/` sin que lo pida.
- La app no está construida: se hace feature por feature en el orden de `spec/14-fases.md`, un cambio a la vez, cada uno con su prueba y la puerta de calidad (skill, 4).
- El usuario dirige la implementación con sus prompts: cada prompt dice qué se hace. No hay archivos de seguimiento; el avance vive en los commits (`git log`). No crees archivos de estado, bitácora ni decisiones salvo que el usuario lo pida.
- Sin subagentes, workflows ni sesiones paralelas: están bloqueados en `.claude/settings.json`. Todo el trabajo ocurre en la sesión actual. El «agente de pruebas» de `spec/11-agente-de-pruebas.md` es esta misma sesión: no hay CI, pipelines ni cron; las pruebas se corren al desarrollar.
- Solo si el usuario lo pide: pruebas L4 a L6, juegos reales, la cuenta de Steam del usuario o su `~/Library/Hop` real (si no, `HOP_HOME` temporal). L2 y L3 sí corren al desarrollar (skill 4.3). Nunca instales herramientas (brew, cargo install, Playwright) ni descargues Wine, traductores o Steam sin permiso del usuario.
- Commits: uno por tarea o cambio, en `main` y sin push: cada tarea con la puerta rápida en verde, cada feature cierra con la completa (skill, 6.1). Cada fase cierra con su punto de control y la etiqueta `fase-<n>-ok` (skill, 4.6). Ningún otro commit sin que el usuario lo pida. En los commits no aparece Claude en ningún lado: sin `Co-Authored-By` ni menciones a Claude o Anthropic.
- Lo que pide el usuario en el prompt manda sobre la spec; si la contradice, avisa en una línea qué sección reemplaza (skill, 1).

## Dónde está cada cosa

| Qué | Dónde |
| --- | --- |
| Índice de la spec | `spec/README.md` |
| Contrato del CLI `hop` e IPC | `spec/07-contrato-cli-e-ipc.md` |
| Metodología de pruebas L0–L6 y oráculos | `spec/10-metodologia-de-pruebas.md` |
| Arquitectura de código | `spec/12-arquitectura-de-codigo.md` |
| Pruebas del código y puerta | `spec/13-estrategia-de-pruebas-del-codigo.md` |
| Fases y features (F01–F21) | `spec/14-fases.md` |
| Preguntas abiertas con su supuesto | `spec/16-preguntas-abiertas.md` |
| Diseño exacto (marcado, CSS, SVG) | `spec/diseno/README.md` y `spec/diseno/fuente/` |
| Avance | `git log --oneline` (un commit por tarea con su `F<xx>`) y `git tag -l 'fase-*'` (fases cerradas) |

## Comandos

| Para | Comando |
| --- | --- |
| Puerta completa (cierra cada feature) | `tools/puerta.sh` (desde F01) |
| Puerta rápida (cierra cada tarea) | `tools/puerta.sh rapida <crate\|app>` |
| Punto de control de una fase | `tools/control-fase<n>.sh` (13.6) |
| Cobertura de features | `hop coverage` (desde F08) |
| Resumen de pruebas fallidas | `tools/fallas.sh` |
| Pruebas de un crate | `cargo nextest run -p <crate>` |
| Pruebas de una vista | `npm --prefix app test -- --run src/vistas/<Vista>` |
| L1 (solo según la skill 4.3) | `HOP_L1_STACK=<stack_id> cargo nextest run --profile l1 -p hop-core` |
