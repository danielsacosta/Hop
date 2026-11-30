# Diseño de la app

Exportación del canvas [Hop · Launcher de juegos para Mac](https://claude.ai/artifact/HAovZ3oKZfRLZ9H7KZ3ApK) (versión del 2026-11-29). La sección 5 dice que la interfaz se construye exactamente como en el canvas y que, si el canvas y la sección 5 no coinciden en medidas o colores, gana el canvas. Estos archivos **son** el canvas.

## Contenido

### Vistas (`fuente/`, página «Vistas de la app»)

| Id | Vista | Fuente |
| --- | --- | --- |
| V0 | Logo y mascota (ícono oscuro y claro; expresiones Normal, Feliz, Cargando) | [fuente/0-marca.html](fuente/0-marca.html) |
| V1 | Primer arranque | [fuente/1-primer-arranque.html](fuente/1-primer-arranque.html) |
| V2 | Biblioteca (1280 × 1180, con scroll) | [fuente/2-biblioteca.html](fuente/2-biblioteca.html) |
| V3 | Detalle del juego | [fuente/3-detalle.html](fuente/3-detalle.html) |
| V4 | Ajustes del juego | [fuente/4-ajustes-del-juego.html](fuente/4-ajustes-del-juego.html) |
| V5 | Juego en ejecución | [fuente/5-ejecucion.html](fuente/5-ejecucion.html) |
| V6 | Error al abrir (incluye la variante «No compatible») | [fuente/6-error.html](fuente/6-error.html) |
| V7 | Ajustes de la app | [fuente/7-ajustes-de-la-app.html](fuente/7-ajustes-de-la-app.html) |
| V8 | No instalados | [fuente/8-no-instalados.html](fuente/8-no-instalados.html) |

### Ingeniería (`ingenieria/`, página «Ingeniería»)

Fuente de las secciones 6, 7, 9, 10 y 11. Ya están pasadas a la spec; se leen solo para confirmar un dato.

| Hoja | Fuente | En la spec |
| --- | --- | --- |
| A · Arquitectura y tecnologías | [ingenieria/A-arquitectura.html](ingenieria/A-arquitectura.html) | 6, 7, 15 |
| B · Metodología de pruebas | [ingenieria/B-pruebas.html](ingenieria/B-pruebas.html) | 9, 10 |
| C · Agente de pruebas (sus disparadores, CI y servidor MCP no aplican: ver 11) | [ingenieria/C-agente.html](ingenieria/C-agente.html) | 11, 14 |

Los archivos son el código Design Component del canvas: marcado con estilos inline, una `<helmet>` con fuentes y la clase `.glass`, y al final un `<script data-dc-script>` con los datos de ejemplo y la lógica de estados (chips, interruptores). `{{valor}}` son huecos que llena ese script; `<sc-for>` repite filas. No se abren en el navegador: se leen como texto (4 a 21 KB cada uno).

## Qué manda

1. **Textos visibles:** 5.6, palabra por palabra. Coinciden con el canvas; si alguno no coincide, se registra como supuesto y se usa el de la spec.
2. **Medidas, colores, tipografía, radios, SVG:** `fuente/*.html`. Si un valor difiere de 5.3 o 5.4, gana el archivo.
3. **Comportamiento:** 3, 4, 5.2 y 9. El canvas solo muestra datos de ejemplo (juegos, horas, porcentajes).

## Cómo pasar el diseño a React

| En el canvas | En `app/src` |
| --- | --- |
| `style="…"` inline | Clases de `XVista.module.css` con los mismos valores; colores vía variables de `tema/tokens.css` |
| `.glass` en `<helmet>` | Componente `Cristal` (5.4) |
| `.sr` | Clase utilitaria `.sr` en `tokens.css` |
| `<sc-for list="{{x}}">` | `x.map(...)` con `key` estable |
| `{{c.pick}}` / `onClick` | `alEvento({ tipo: '…' })` del hook de la vista |
| `aria-pressed="{{…}}"` | `aria-pressed={booleano}` |
| `<a href="Detalle.dc.html">` | Navegación desde el hook (`useNavigate`) a la ruta de la vista |
| Fuentes de Google en `<helmet>` | Archivos locales en `app/src/fuentes/` (12.1) |
| Datos de `renderVals()` | Datos de las capturas de Playwright (13.3) |
| Fondos `bg` de las tarjetas (grises) | Carátula del juego de Steam; el gris es el color de reserva mientras carga |
