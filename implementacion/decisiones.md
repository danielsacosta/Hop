# Decisiones de implementación

Decisiones que la spec no fija y que otras features necesitan conocer. Una entrada por decisión, al final del archivo.

Formato: `## AAAA-MM-DD · D<n>|S<n>|C<n>: título` y debajo qué se decidió, por qué y qué sección de la spec toca.

## 2026-11-29 · D1: spec 0.1 desde el canvas

La spec se armó desde el canvas «Hop · Launcher de juegos para Mac» (vistas V0 a V8 y hojas de ingeniería A, B y C). Lo que el canvas no decía y la spec decidió va marcado «(decisión de la spec)», sobre todo en 7.1 (comandos extra para cubrir los RF), 8.4–8.5 (carpetas y SQLite), 12 (estructura del repo) y 14 (Fases 0 y 2). Lo que falta confirmar está en `spec/16-preguntas-abiertas.md` con su supuesto. Spec: todas.

## 2026-11-29 · D2: utilidades en `tools/`, no en `scripts/`

El canvas deja que el agente abra PR en `scripts/` (11.4) para los scripts de juego de L5. Para que el agente nunca pueda tocar la puerta de calidad, `puerta.sh` y `fallas.sh` viven en `tools/`. Spec: 11.4, 12.2.
