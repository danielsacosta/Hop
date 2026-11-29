## 4. Requisitos no funcionales, permisos y privacidad

### 4.1 Requisitos no funcionales

| ID | Requisito |
| --- | --- |
| RNF-01 | macOS 14 o superior, Apple Silicon. Juegos de 32 y 64 bits, Direct3D 9 a 12 |
| RNF-02 | La interfaz nunca toca el sistema de archivos ni procesos: todo pasa por comandos de hop-core (6, 12.3) |
| RNF-03 | Pasa o falla lo decide código determinista (10.1). Mismo input, mismo veredicto |
| RNF-04 | Salidas de `hop` en JSON con `schema_version`; códigos de salida estables (7.2) |
| RNF-05 | Privacidad: ningún dato sale de la Mac salvo (a) descargas de Steam, componentes y perfiles, y (b) la telemetría que el usuario acepta. La telemetría nunca lleva el nombre de usuario de Steam ni rutas personales |
| RNF-06 | Sin red, Hop abre, muestra la biblioteca y lanza juegos ya instalados con los perfiles en caché |
| RNF-07 | Los perfiles descargados se aceptan solo con firma válida |
| RNF-08 | Un stack es inmutable (Regla 4, 10.1): cambiar una versión crea un stack nuevo con otro id |
| RNF-09 | Restablecer el entorno de un juego nunca borra sus partidas guardadas |
| RNF-10 | Accesibilidad como en el diseño: controles reales (`button`, `a`, `input`, `select` con `label`), `aria-label` en botones de solo ícono, objetivos táctiles de 44 px o más, contraste 4,5:1 |
| RNF-11 | Binario firmado y notarizado; bundle que cumple las licencias de Wine (LGPL), DXVK, MoltenVK, DXMT (15) |
| RNF-12 | Las actualizaciones automáticas de componentes nunca ocurren con un juego en ejecución |

### 4.2 Permisos de macOS

| Permiso | Para qué | Cuándo se pide |
| --- | --- | --- |
| Grabación de pantalla (ScreenCaptureKit) | `hop capture` y oráculo de pantalla válida | Solo para pruebas y la telemetría opt-in; la app funciona sin él |
| Notificaciones | RF-16 | La primera vez que el usuario toca «Avisarme…» |
| Inicio de sesión (Login Items) | RF-42 | Al encender el interruptor |
| Acceso a la carpeta elegida | RF-41 «Cambiar» | Al elegir carpeta (panel del sistema) |

### 4.3 Credenciales

- Hop no maneja credenciales de Steam (RF-02). La sesión vive dentro del bottle de Steam.
- En el runner de CI la sesión de Steam ya está iniciada en la máquina; el agente nunca ve contraseñas ni tokens (11.4).
- Los tokens de GitHub del agente tienen permisos limitados a lo de 11.3.
