## 7. Contrato de control: CLI `hop` e IPC

Todo lo que la UI puede hacer también se puede hacer sin UI con el binario `hop` (RF-60). Las pruebas y el agente usan **solo** esta interfaz, nunca clics sobre la app.

### 7.1 Comandos

Del canvas (hoja A):

| Comando | Qué hace | Salida |
| --- | --- | --- |
| `hop scan <exe>` | Analiza el ejecutable y devuelve sus features | `features[]`, motor, arquitectura, `bloqueantes[]` |
| `hop bottle create --stack <stack_id>` | Crea un prefijo limpio con un stack fijo (Wine + traductor + versiones) | `bottle_id`, rutas |
| `hop run <appid\|exe> --profile <perfil> --duration 90s` | Lanza el juego o una sonda y graba métricas | `run_id`, `exit_code`, frametimes, log |
| `hop capture <run_id>` | Captura de pantalla y estado del proceso | png, entropía, ventanas abiertas |
| `hop profile resolve <appid>` | Perfil final después de aplicar todas las capas | perfil resuelto |
| `hop stack list` | Versiones instaladas de Wine y traductores | `stacks[]` |

Agregados por la spec para cubrir RF-01 a RF-42 con la misma regla **(decisión de la spec)**:

| Comando | Qué hace | RF |
| --- | --- | --- |
| `hop stack install <stack_id>` | Descarga e instala un stack inmutable | RF-01, RF-40 |
| `hop bottle clone <bottle_id>` · `hop bottle reset <bottle_id>` · `hop bottle delete <bottle_id>` | Clona, restablece (sin tocar partidas guardadas) o borra un bottle | RF-23, RNF-09 |
| `hop steam install` · `hop steam status` · `hop steam login` · `hop steam logout` | Instala el cliente de Steam de Valve, informa sesión y descargas, abre la ventana de login, cierra sesión | RF-01 a RF-06 |
| `hop library list [--installed\|--not-installed]` | Juegos con veredicto, horas, última vez, favoritos | RF-03, RF-10 |
| `hop library install <appid>` · `hop library verify <appid>` | Pide a Steam instalar o verificar archivos | RF-04, RF-23 |
| `hop library set <appid> --favorite\|--hidden\|--notify <bool>` | Marcas locales | RF-14 a RF-16 |
| `hop profile set <appid> <clave>=<valor>` · `hop profile reset <appid>` | Escribe o borra la capa de usuario | RF-31, RF-32 |
| `hop session status` · `hop session kill` | Sesión en curso con métricas · forzar cierre | RF-22 |
| `hop profiles update` | Descarga y verifica el JSON firmado de perfiles | RF-50 |
| `hop settings get\|set <clave> [valor]` | Ajustes de la app | RF-40 a RF-42 |
| `hop report <run_id> [--send]` | Arma el reporte de telemetría; solo lo envía con `--send` | RF-53 |
| `hop coverage [--stack <stack_id>] [--library \| --dir <carpeta>]` | Cobertura del mapa de features (10.3.2): por feature, si es bloqueante, qué pruebas la cubren y su estado (`verde`, `rojo`, `inestable`, `pendiente_runner`, `sin_prueba_local`, `sin_prueba`) según las corridas en `runs/`. Con `--library` (biblioteca de Steam, desde F09) o `--dir` (cualquier carpeta con juegos de Windows, solo lectura), agrega cuántos juegos usan cada feature y el porcentaje de juegos con todas sus features en verde | 9.3, 10.3.3 |

### 7.2 Salida y códigos

- Toda salida es JSON con `schema_version` (entero, empieza en 1). Errores también: `{"schema_version":1,"error":{"code":"…","message":"…"}}` en stdout.
- Códigos de salida estables: **0** ok · **2** error de uso · **10** fallo del runtime · **20** el juego terminó con error · **30** timeout.
- Los tipos de cada salida viven en `hop-model` (12.2) y tienen JSON Schema en `schemas/` generado desde los tipos. Cambiar un campo de forma incompatible sube `schema_version`.
- Logs humanos solo por stderr y solo con `--verbose`.

### 7.3 IPC de la interfaz

- Cada comando Tauri tiene un comando `hop` equivalente con el mismo tipo de salida (paridad). Ninguna capacidad existe solo en la UI.
- Eventos en vivo (progreso de instalación, descargas, métricas de V5) se emiten como eventos Tauri y, en el CLI, como líneas JSON con `--follow`.
- Hay una prueba de paridad que recorre la lista de comandos IPC y verifica que cada uno tenga su subcomando (13.2).
