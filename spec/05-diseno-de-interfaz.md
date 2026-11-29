## 5. Diseño de interfaz

La interfaz se construye **exactamente** como en el canvas. Los valores de medidas, colores, radios, SVG y estados salen de `spec/diseno/fuente/` (ver [diseno/README.md](diseno/README.md)); si un valor de esta sección difiere del archivo fuente, gana el archivo. Los **textos visibles** salen de 5.6, palabra por palabra.

### 5.1 Mapa de vistas

| Id | Vista | Fuente | Llega desde | Sale a |
| --- | --- | --- | --- | --- |
| V0 | Logo y mascota (marca, no es vista de la app) | `0-marca.html` | — | — |
| V1 | Primer arranque | `1-primer-arranque.html` | Primera apertura | V2 («Comenzar») |
| V2 | Biblioteca | `2-biblioteca.html` | V1, barra inferior, atrás | V3, V6, V8, V7 |
| V3 | Detalle del juego | `3-detalle.html` | V2 | V5 («Jugar»), V4, V2 |
| V4 | Ajustes del juego | `4-ajustes-del-juego.html` | V3 | V3 |
| V5 | Juego en ejecución | `5-ejecucion.html` | «Jugar» | V6 si falla; V3 al cerrar |
| V6 | Error al abrir (y variante «No compatible») | `6-error.html` | V5 o «Jugar» | V5 («Reintentar»), V2 |
| V7 | Ajustes de la app | `7-ajustes-de-la-app.html` | Barra inferior | V2 |
| V8 | No instalados | `8-no-instalados.html` | V2 («Ver no instalados») | V2 |

### 5.2 Navegación

- Ventana única de 1280 × 800 como tamaño de diseño; la Biblioteca hace scroll (1180 de alto en el canvas).
- **Barra inferior** flotante (cápsula de cristal centrada, 68 px de alto, abajo a 28 px) con tres botones: Biblioteca (activo: fondo `#F2F2F2`), «Jugar último juego» (botón central de 60 px), «Ajustes de la app». Aparece en V2; en las demás vistas se vuelve con el botón redondo «Volver».
- Si el juego tiene feature bloqueante, «Jugar» lleva a la variante «No compatible» de V6 en vez de lanzar (RF-21).
- Con un juego en ejecución, abrir la app lleva a V5.

### 5.3 Sistema visual

Tema único oscuro. Tokens (de los archivos fuente):

| Token | Valor |
| --- | --- |
| Fondo | `#0A0A0B` |
| Texto principal | `#F2F2F2` |
| Texto secundario | `#A1A1A6` |
| Texto atenuado | `#D4D4D8`, `#B4B4B9`, `#8A8A8F` (nota al pie) |
| Cristal (`.glass`) | fondo `rgba(255,255,255,0.06)`, borde `1px solid rgba(255,255,255,0.12)`, `backdrop-filter: blur(24px) saturate(140%)` |
| Separador de filas | `1px solid rgba(255,255,255,0.08)` |
| Manchas de fondo | círculos `#2A2A2D` a `#66666B` con `filter: blur(110–150px)`, decorativas (`aria-hidden`) |
| Botón primario | fondo `#F2F2F2`, texto `#0A0A0B`, cápsula (radio = alto / 2), 54–60 px de alto |
| Botón secundario | `.glass`, cápsula, 44–46 px de alto |
| Radios | tarjetas 20–28 px, chips 20 px, panel de bienvenida 36 px |
| Tipografía | Inter 400/500/600 (texto) y Space Grotesk 500/600 (títulos y cifras). Empaquetadas en la app, nunca descargadas en tiempo de ejecución |
| Tamaños | títulos 28–72 px con `letter-spacing` −0,02 a −0,04 em; cuerpo 13–15 px; etiquetas 11–12 px |

Puntos de veredicto (6–8 px, borde `#D4D4D8` en las tarjetas):

| Veredicto | Color |
| --- | --- |
| Funciona perfecto | `#F2F2F2` |
| Jugable | `#4A4A4E` |
| Debería funcionar | `#26262A` |
| No compatible | `transparent` |

### 5.4 Componentes

| Componente | Dónde | Notas |
| --- | --- | --- |
| `Cristal` | Todas | Contenedor `.glass` |
| `BotonPrimario`, `BotonSecundario`, `BotonIcono` (46 px, redondo, con `aria-label`) | Todas | `BotonIcono` para Volver y Favoritos |
| `Chip` de filtro | V2, V8 | `aria-pressed`; activo `#F2F2F2` sobre `#0A0A0B`; grupo con `role="group" aria-label="Filtrar"` |
| `TarjetaJuego` | V2, V8 | Proporción 3:4, radio 20, carátula de fondo, placa de cristal con nombre y punto + veredicto; en V8 lleva «Instalar» |
| `PuntoVeredicto` | V2, V3, V4, V8 | Colores de 5.3 |
| `Interruptor` | V4, V7 | `button` con `aria-pressed`, 54 × 32, perilla 24 |
| `Selector` | V4, V7 | `select` con `label` oculta (`.sr`), cápsula 44 px |
| `FilaAjuste` | V4, V7 | Título 15/500 + ayuda 13 `#A1A1A6` + control a la derecha |
| `Progreso` | V1, V2 | `role="progressbar"` con `aria-valuenow`, 4 px |
| `BarraInferior` | V2 | 5.2 |
| `Metrica` | V3, V5 | Etiqueta 12 `#A1A1A6` + cifra Space Grotesk 28 |
| `Logo` | V1, V2 | SVG del control de `0-marca.html`; mascota con expresiones Normal, Feliz y Cargando |

### 5.5 Datos de ejemplo

Cada archivo fuente trae al final un `<script>` con datos de ejemplo (juegos, descargas, interruptores). Se reutilizan como datos de prueba de las capturas (13.4) para comparar 1:1 con el canvas. Textos entre corchetes (`[XX] GB`) son marcadores, no textos de la app.

### 5.6 Pantallas y textos

Entre llaves, valores dinámicos.

**V1 · Primer arranque**
- Título: «Tus juegos de Steam,» / «en tu Mac.» (dos líneas)
- «Estamos dejando todo listo. Solo toma un momento.»
- Pasos: «Entorno de compatibilidad listo» · «Instalando Steam» con «{n}%» y barra · «Inicia sesión en Steam». Estados: hecho (círculo blanco con check), en curso (anillo girando + barra), pendiente (anillo tenue).
- Botón: «Comenzar». Nota: «Steam se descarga directamente desde Valve.»
- `aria-label` del logo: «Logo de Hop»; de la barra: «Progreso de instalación de Steam».

**V2 · Biblioteca**
- Encabezado: logo + «Hop»; buscador con etiqueta oculta «Buscar juego» y placeholder «Buscar en tu biblioteca»; botón de perfil con iniciales y `aria-label` «Perfil de Steam: {usuario}».
- Tarjeta: «Continuar jugando», {juego}, «{h} h jugadas · Última vez {cuándo}», botón «Jugar».
- Chips: «Todos», «Funcionan», «Recientes», «Favoritos», «No compatibles».
- «Tus juegos» · «{n} instalados · Ver no instalados».
- Veredicto en tarjeta: «Funciona perfecto», «Jugable», «Debería funcionar» o, si es por anticheat, «Anti-cheat: no compatible».
- «Descargando» con barra (`aria-label` «Progreso de {juego}») y botón «Pausar {juego}».
- Barra inferior: «Biblioteca», «Jugar último juego», «Ajustes de la app» (`aria-label`); `nav` con `aria-label` «Principal».

**V3 · Detalle del juego**
- «Volver a la biblioteca», «Añadir a favoritos» (`aria-label`).
- Etiqueta: «{desarrollador} · {género}». Título: {juego}.
- Botones: «Jugar», «Ajustes del juego».
- Métricas: «Tiempo jugado» {n h}, «Última vez» {cuándo}, «Tamaño» {n GB}.
- Panel: {veredicto}; «Gráficos» {traductor}, «DirectX» {versión}, «Configuración» «Automática» (o «Personalizada» con overrides, ver 16).

**V4 · Ajustes del juego**
- «Ajustes · {juego}». «Todo viene configurado. Cambia solo si algo falla.»
- Estado: {veredicto} · «Usando el perfil recomendado».
- «Motor gráfico» · «Traduce DirectX a Metal» · opciones «D3DMetal (recomendado)», «DXVK + MoltenVK» (la palabra «(recomendado)» va en la opción del perfil).
- «Versión de Wine» · «Capa de compatibilidad» · «Automática», «Estable», «Experimental».
- «Mostrar FPS» · «Contador en pantalla». «Modo rendimiento» · «Prioriza fps sobre batería». «Sincronización vertical» · «Evita cortes en la imagen».
- «Abrir carpeta del juego», «Restablecer ajustes». Volver con `aria-label` «Volver».

**V5 · Juego en ejecución**
- «Jugando ahora», {juego}, «Sesión de {hh:mm:ss}».
- Métricas: «FPS», «CPU» ({n}%), «Memoria» ({n,n} GB).
- «Volver al juego», «Forzar cierre».
- «Usa Forzar cierre solo si el juego dejó de responder. Puedes perder el progreso sin guardar.»

**V6 · Error al abrir**
- «El juego se cerró al iniciar». «{juego} no pudo abrirse». «Suele arreglarse con alguna de estas opciones. Prueba en orden.»
- 1 «Cambiar motor gráfico» · «Probar con {traductor alternativo}» · «Probar».
- 2 «Verificar archivos del juego» · «Steam repara lo que falte o esté dañado» · «Verificar».
- 3 «Restablecer entorno del juego» · «Tus partidas guardadas no se borran» · «Restablecer».
- «Reintentar», «Copiar registro técnico».
- Variante «No compatible»: {juego}, «No compatible», «Este juego usa un anti-cheat que solo funciona en Windows real. Hop no puede ejecutarlo, y forzarlo podría hacer que bloqueen tu cuenta.», «Ocultar de la biblioteca», «Avisarme si llega a ser compatible».

**V7 · Ajustes de la app**
- «Ajustes». Volver con `aria-label` «Volver a la biblioteca».
- «Cuenta de Steam»: iniciales, {usuario}, «Conectado», «Cerrar sesión».
- «Compatibilidad»: «Componentes de Hop» · «Wine y traductores gráficos al día» · «Buscar actualizaciones»; «Actualizar automáticamente» · «Solo cuando no estés jugando».
- «Almacenamiento»: «{n} GB» «usados por juegos», barra (`aria-label` «Uso del disco») con leyenda «Juegos» y «Componentes de Hop»; «Carpeta de juegos» {ruta} «Cambiar».
- «General»: «Idioma» («Español», «English»); «Abrir Hop al iniciar la Mac».

**V8 · No instalados**
- «No instalados». «Juegos de tu cuenta de Steam que aún no están en esta Mac».
- Chips: «Todos», «Compatibles», «No compatibles».
- Tarjeta con {veredicto} y «Instalar».
- «Al tocar Instalar, Steam descarga el juego y Hop lo agrega solo a tu biblioteca con la configuración recomendada.»

### 5.7 Accesibilidad y formato

- Idioma de los textos: español (`lang="es"`). Fechas relativas: «Ayer», «Hoy», «hace {n} días»; horas «{n} h». Decimales con coma (`3,1 GB`).
- Todo control es un elemento nativo; los decorados llevan `aria-hidden="true"`; SVG con significado llevan `role="img"` y `aria-label`.
- Se respetan `prefers-reduced-motion` (sin anillo girando ni animaciones de la mascota).
