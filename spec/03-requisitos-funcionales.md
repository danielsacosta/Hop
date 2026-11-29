## 3. Requisitos funcionales

Prioridad: **A** (sin esto no hay v1), **M** (v1), **B** (puede salir después). La columna «Vista» remite a 5.

### 3.1 Primer arranque y Steam

| ID | Requisito | Prioridad | Vista |
| --- | --- | --- | --- |
| RF-01 | En el primer arranque Hop prepara el entorno de compatibilidad (instala el stack recomendado), instala Steam para Windows descargado directamente desde Valve y pide iniciar sesión en Steam. Muestra los tres pasos con su estado y el progreso de la instalación de Steam | A | V1 |
| RF-02 | El inicio de sesión ocurre en la ventana de Steam (dentro de Wine). Hop nunca pide, ve ni guarda la contraseña ni el código de Steam Guard | A | V1 |
| RF-03 | Hop lee la biblioteca de Steam (`libraryfolders.vdf`, `appmanifest_*.acf`) y muestra los juegos instalados y los de la cuenta que no están instalados | A | V2, V8 |
| RF-04 | «Instalar» en un juego no instalado le pide a Steam que lo descargue; al terminar el juego aparece solo en la biblioteca con el perfil recomendado | A | V8 |
| RF-05 | La biblioteca muestra las descargas en curso con su progreso y permite pausarlas | M | V2 |
| RF-06 | La cuenta de Steam conectada se ve en Ajustes de la app con su estado y se puede cerrar la sesión | M | V7 |

### 3.2 Biblioteca

| ID | Requisito | Prioridad | Vista |
| --- | --- | --- | --- |
| RF-10 | Cada juego muestra su veredicto de compatibilidad (9.4) con su punto de color | A | V2, V3, V8 |
| RF-11 | Filtros: Todos, Funcionan, Recientes, Favoritos, No compatibles (biblioteca); Todos, Compatibles, No compatibles (no instalados) | A | V2, V8 |
| RF-12 | Búsqueda por nombre en la biblioteca | M | V2 |
| RF-13 | Tarjeta «Continuar jugando» con el último juego jugado, horas jugadas y última vez, y botón «Jugar» | M | V2 |
| RF-14 | Marcar y desmarcar favoritos | M | V3 |
| RF-15 | Ocultar de la biblioteca un juego no compatible | B | V6 |
| RF-16 | «Avisarme si llega a ser compatible»: notificación del sistema cuando un juego no compatible cambia de veredicto al actualizar perfiles | B | V6 |

### 3.3 Jugar

| ID | Requisito | Prioridad | Vista |
| --- | --- | --- | --- |
| RF-20 | «Jugar» resuelve el perfil (base + juego + usuario, 8.4), prepara el bottle del juego y lanza el juego con su entorno | A | V2, V3 |
| RF-21 | Un juego con feature bloqueante no se lanza: se muestra la variante «No compatible» de V6 | A | V6 |
| RF-22 | Mientras el juego corre: tiempo de sesión, FPS, CPU y memoria en vivo; «Volver al juego» y «Forzar cierre» | A | V5 |
| RF-23 | Si el juego se cierra al iniciar o falla, se muestra V6 con los pasos en orden: cambiar motor gráfico (al alternativo del perfil), verificar archivos (Steam), restablecer el entorno del juego (sin borrar partidas guardadas); más «Reintentar» y «Copiar registro técnico» | A | V6 |
| RF-24 | Hop registra cada sesión (inicio, fin, duración) para «Tiempo jugado» y «Última vez» | M | V2, V3 |

### 3.4 Ajustes del juego

| ID | Requisito | Prioridad | Vista |
| --- | --- | --- | --- |
| RF-30 | Muestra el veredicto y si se usa el perfil recomendado | A | V4 |
| RF-31 | Overrides por juego, guardados como capa de usuario del perfil: motor gráfico, versión de Wine (Automática, Estable, Experimental), Mostrar FPS, Modo rendimiento, Sincronización vertical | A | V4 |
| RF-32 | «Abrir carpeta del juego» (Finder) y «Restablecer ajustes» (borra la capa de usuario) | M | V4 |

### 3.5 Ajustes de la app

| ID | Requisito | Prioridad | Vista |
| --- | --- | --- | --- |
| RF-40 | Componentes de Hop (Wine y traductores): «Buscar actualizaciones» y «Actualizar automáticamente» (solo cuando no se está jugando) | M | V7 |
| RF-41 | Almacenamiento: GB usados por juegos y por componentes de Hop, carpeta de juegos y «Cambiar» | M | V7 |
| RF-42 | Idioma (Español, English) y «Abrir Hop al iniciar la Mac» | B | V7 |

### 3.6 Perfiles, compatibilidad y telemetría

| ID | Requisito | Prioridad | Vista |
| --- | --- | --- | --- |
| RF-50 | Al abrir, Hop descarga el JSON firmado de perfiles, verifica la firma y lo guarda en caché; sin red usa la caché | A | — |
| RF-51 | hop-scan analiza cada juego instalado y guarda su vector de features (9) | A | — |
| RF-52 | El veredicto de cada juego se calcula con las reglas de 9.4 a partir de resultados de pruebas y confianza | A | V2 |
| RF-53 | Reportar (opt-in): al terminar una sesión, el usuario puede enviar juego, perfil, versión del stack, veredicto del oráculo y FPS a `hop-telemetry` | B | — |

### 3.7 Control sin interfaz

| ID | Requisito | Prioridad | Vista |
| --- | --- | --- | --- |
| RF-60 | Todo lo que la interfaz puede hacer se puede hacer con el binario `hop` (7). Las pruebas y el agente solo usan esa interfaz | A | — |
