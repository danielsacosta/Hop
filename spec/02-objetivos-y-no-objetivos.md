## 2. Objetivos y no-objetivos

### 2.1 Objetivos

| # | Objetivo | Cómo se mide |
| --- | --- | --- |
| O1 | Jugar un juego de Steam de Windows con un clic, sin configurar nada | El juego abre con el perfil recomendado desde «Jugar» (V2, V3) |
| O2 | Decir la verdad sobre la compatibilidad antes de jugar | Cada juego muestra uno de los cuatro veredictos de 9.4, calculado por código determinista |
| O3 | Predecir la compatibilidad de juegos nunca corridos | Confianza por features (9.3) para toda la biblioteca |
| O4 | Detectar regresiones de Hop o de sus dependencias antes del usuario | Pruebas que el agente corre al desarrollar (11) con los oráculos de 10.6 |
| O5 | Recuperarse de un fallo sin saber de Wine | La vista Error (V6) ofrece pasos ordenados que se pueden aplicar desde la app |
| O6 | Privacidad | Telemetría solo opt-in y sin datos personales (RNF-05) |

### 2.2 No-objetivos (v1)

- Juegos fuera de Steam (Epic, GOG, instaladores sueltos). La feature `platform` de 9.2 los detecta pero no se lanzan.
- Macs con Intel.
- Juegos con anticheat de kernel (BattlEye, EasyAntiCheat en modo kernel, Vanguard): no se intenta correrlos.
- Modificar Wine, DXVK, MoltenVK, DXMT o D3DMetal: son dependencias que se configuran, no se modifican (6.1).
- Que el agente o una persona decidan si una prueba pasó: lo decide código (Regla 1, 10.1).
- Mods, trainers, multijugador entre Mac y Windows o streaming.
- Interfaz en tema claro: el diseño solo tiene tema oscuro.
