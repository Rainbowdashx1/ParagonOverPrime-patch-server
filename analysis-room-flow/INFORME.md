# Paragon: The Overprime — flujo de salas personalizadas

## Alcance y conclusión

Análisis estático dirigido del binario `ParagonClient-Win64-Shipping.exe` en el proyecto principal `OverprimeScan.gpr`, mediante Ghidra headless con `-noanalysis -readOnly`, referencias y entradas `.pdata`. No se ejecutó el juego, no se descargó contenido y no se modificó cliente, servidor ni base de datos Ghidra.

El flujo recuperado es:

1. `custom_ls_create` crea la sala y su respuesta con `ack` contiene `gameWaitRoom` completo.
2. `custom_ls_roomlist` obtiene `gameWaitRoomList`, cuyos elementos tienen un esquema resumido distinto del sala completa.
3. `custom_ls_info` vuelve a obtener `gameWaitRoom` completo.
4. `custom_ls_join` usa `GameWaitRoomID` como **string** y `password`; su éxito normal es `result:0` y devuelve `gameWaitRoom` completo.
5. Los demás ocupantes pueden recibir `custom_ls_Join_Not` sin `ack`, con `join_user_nickname` y un `gameWaitRoom` ya actualizado. El manejador acepta también `gameWaitRoomList` en un mensaje sin `ack`.
6. No apareció `custom_ls_create_Not` en el conjunto dirigido de cadenas y referencias. La vía confirmada para descubrir una sala nueva es `custom_ls_roomlist`.

Los mensajes de `secuencia-dos-clientes.json` son payloads JSON lógicos; el framing/cifrado de sesión no forma parte de esos objetos.

## 1. Constructores, callbacks y correlación `pid`/`ack`

| Operación | Constructor | Callback de respuesta | Lectura principal |
|---|---:|---:|---|
| create | `0x141450cb0` | `0x14143bd90` | `0x14146b030` (`gameWaitRoom`) + `0x1414605b0` (`result` de error) |
| join | `0x141451300` | trampolín `0x14143bf20` -> `0x141436ee0` | `gameWaitRoom`, luego `result` |
| roomlist | `0x141451520` | `0x14143be00` | `0x14146b4f0` (`gameWaitRoomList`) + `0x1414605b0` |
| info | `0x1414501b0` | trampolín `0x14143bea0` -> `0x1414363a0` | refresco condicionado de `gameWaitRoom` + `result` |

`custom_ls_info` no añade campos propios a la petición. Los otros constructores serializan exactamente los campos ya catalogados en `analysis-scan/outgoing-packet-catalog.tsv`.

La ruta común está confirmada por:

- `0x141d7df70`: construye el identificador del protocolo.
- `0x141a48be0`: crea el JSON raíz y escribe `Protocol` como string.
- `0x141a4f670`: genera un entero `pid` no repetido entre las solicitudes pendientes.
- `0x141a716b0`: registra el callback, escribe `pid` como number en la petición y envía por `manager+0x30`.
- `0x141a61cf0`: al recibir, busca `ack` como number, lo convierte a entero y localiza el callback por ese valor. Si no existe `ack`, llama a `0x141a62790`.

Por tanto, los cuatro protocolos usan protocolo **con ack**:

```json
{"Protocol":"custom_ls_join","pid":100000003,"GameWaitRoomID":"room-1","password":""}
```

```json
{"Protocol":"custom_ls_join","ack":100000003,"result":0,"gameWaitRoom":{}}
```

`ack` es obligatorio para que la respuesta llegue al callback. `Protocol` se incluye en las respuestas propuestas por coherencia, pero la rama con `ack` de `0x141a61cf0` no lo consulta para escoger el callback. La petición lleva `pid`, no `ack`.

Las notificaciones no usan esta correlación: se procesan por la rama sin `ack`.

## 2. Respuesta mínima de éxito y campos obligatorios

Hay que separar lo que el parser tolera de lo que completa la operación. Los getters inicializan valores ausentes o de tipo incorrecto a number `0`, boolean `false`, string vacío, array vacío u objeto vacío (`0x141d9ca10`, `0x141d9cd80`, `0x141d9cd00`, `0x141d9cf90`, `0x141d9d020`, `0x141d9d230`). En consecuencia, el binario no demuestra que todas las claves internas sean obligatorias para el servidor original.

| Clave raíz | Tipo JSON | create | roomlist | info | join |
|---|---|---|---|---|---|
| `ack` | number entero | obligatorio para callback | obligatorio | obligatorio | obligatorio |
| `gameWaitRoom` | object | necesario para establecer la sala | no usado por este callback | necesario para refrescar | necesario para establecer la sala |
| `gameWaitRoomList` | array de objetos resumen | no | necesario para entregar la lista; puede ser vacío | no | no |
| `result` | number entero | recomendado `0`; ausente no impide parsear sala | recomendado `0` | recomendado `0` | **necesario para completar la señal de join**; usar `0` |

Dentro de `gameWaitRoom`, dos campos tienen efectos operativos directos:

- `GameWaitRoomNumber:number`: `0x14146b030` comprueba que sea mayor que cero antes de disparar la señal de sala y limpiar la lista previa. Para activar esa ruta debe ser `>0`.
- `GameWaitRoomID:string`: es el identificador que luego debe enviar el segundo cliente en `custom_ls_join`.

Para una sala visible con jugadores también deben entregarse las listas y `HostUser`; el parser admite que falten, pero entonces produce roster vacío/valores por defecto.

### Éxito normal y errores

- En join (`0x141436ee0`), `result < 1` toma la rama normal y emite la señal con argumento `1`. El valor canónico sustentado para una implementación es `0`.
- `result == 25` evita el popup de error pero emite la señal con argumento `0`; es una rama especial cuyo significado semántico no quedó determinado.
- Otros `result > 0` llaman a `0x1414605b0` para construir el error y cancelan la señal normal.
- En create/list/info, `0x1414605b0` sólo construye el error cuando `result > 0`.
- `0x14146b030` además reconoce `result == 12` para limpiar el indicador interno de inicio; no es un código de éxito de create.

### `error_code` y `s_result`

- `s_result` es boolean, pero no se lee en los callbacks de create/join/roomlist/info. La referencia cercana `0x14146a219` pertenece a `0x14146a1b0`, manejador de `hero_id`/`equip_info`, no a estos protocolos.
- `error_code` es number entero. El despachador general **sin ack** `0x141a62790` lo procesa después de llamar a los manejadores. No sustituye a `result` en las respuestas de sala con `ack`.
- El mínimo para estos cuatro intercambios omite `s_result` y `error_code`. Añadir `s_result:true,error_code:0` a un ACK sería ignorado por los callbacks dirigidos; no aporta el estado de sala.
- No se debe añadir `error_code:0` por rutina a un push: en la ruta sin `ack` sí entra en el procesador global de errores.

Formas mínimas operativas propuestas, manteniendo `Protocol` y `result` explícitos:

```json
{"Protocol":"custom_ls_create","ack":100000001,"result":0,"gameWaitRoom":{"GameWaitRoomNumber":1,"GameWaitRoomID":"room-1"}}
```

```json
{"Protocol":"custom_ls_roomlist","ack":100000002,"result":0,"gameWaitRoomList":[{"GameWaitRoomNumber":1,"GameWaitRoomID":"room-1"}]}
```

```json
{"Protocol":"custom_ls_info","ack":100000004,"result":0,"gameWaitRoom":{"GameWaitRoomNumber":1,"GameWaitRoomID":"room-1"}}
```

```json
{"Protocol":"custom_ls_join","ack":100000003,"result":0,"gameWaitRoom":{"GameWaitRoomNumber":1,"GameWaitRoomID":"room-1","Team1List":[],"Team2List":[],"Spectators":[],"HostUser":{}}}
```

Estas formas demuestran el mínimo de despacho/estado, no un roster útil. La secuencia para dos clientes usa objetos completos.

## 3. Esquemas completos

La tabla navegable con tipos, offsets y parsers está en `room-schema.tsv`. Los tamaños internos recuperados son: sala completa `0x138`, resumen de lista `0x90` y jugador `0x80` bytes. Los tamaños y offsets describen la representación C++ del cliente; en el cable se usan los tipos JSON indicados.

### `GameWaitRoom` — parser `0x141463270`

| Campo | Tipo JSON | Almacenamiento cliente |
|---|---|---|
| `Region` | string | `0x00`; constructor `AP - TEST`, getter ausente vacío |
| `GameWaitRoomNumber` | number | int32 `0x10` |
| `GameWaitRoomID` | string | `0x18` |
| `RoomName` | string | `0x28` |
| `RoomPassword` | string | `0x38` |
| `CreationDate` | string | `0x48` |
| `MaxPlayer` | number | int8 `0x58` |
| `GamePickType` | number | int8 `0x59` |
| `TimeLimitType` | number | int8 `0x5a` |
| `SpectatorsAllow` | boolean | bool `0x5b` |
| `SpectatorsMaxNum` | number | int8 `0x5c` |
| `MapName` | string | `0x60` |
| `ServerVersion` | string | `0x70` |
| `GameRoomState` | number | int8 `0x80` |
| `HostUser` | object `RoomPlayer` | `0x88` |
| `Team1List` | array de `RoomPlayer` | `0x108` |
| `Team2List` | array de `RoomPlayer` | `0x118` |
| `Spectators` | array de `RoomPlayer` | `0x128` |

### Elemento de `gameWaitRoomList` — parser `0x1414646b0`

| Campo | Tipo JSON | Almacenamiento cliente |
|---|---|---|
| `GameWaitRoomNumber` | number | int32 `0x00` |
| `GameWaitRoomID` | string | `0x08` |
| `RoomName` | string | `0x18` |
| `RoomPassword` | string | `0x28` |
| `MapName` | string | `0x38` |
| `MaxPlayer` | number | int8 `0x48` |
| `PlayerCount` | number | int8 `0x49` |
| `PickType` | number | int8 `0x4a` |
| `SpectatorsCount` | number | int8 `0x4b` |
| `SpectatorsMaxNum` | number | int8 `0x4c` |
| `HostUserNickname` | string | `0x50` |
| `HostUserIdp` | string | `0x60` |
| `HostUserIdpId` | string | `0x70` |
| `HostUserIdpNickname` | string | `0x80` |

El resumen no incluye `CreationDate`, `SpectatorsAllow`, `ServerVersion`, `TimeLimitType`, `GameRoomState`, `Region` ni las listas de jugadores. Esos campos pertenecen al objeto completo.

### Jugador de `Team1List`/`Team2List`/`Spectators`/`HostUser` — parser `0x141464f30`

| Campo | Tipo JSON | Almacenamiento cliente |
|---|---|---|
| `SlotIndex` | number | int8 `0x08` |
| `UserLoginID` | string | `0x10` |
| `Nickname` | string | `0x20` |
| `ProfileImg` | string | `0x30` |
| `IsHost` | boolean | bool `0x40` |
| `TeamSlotType` | number | int8 `0x41` |
| `Level` | number | int8 `0x42` |
| `IsReady` | boolean | bool `0x43` |
| `IsPlaying` | boolean | bool `0x44` |
| `IsBot` | boolean | bool `0x45` |
| `BotHeroId` | number | int32 `0x48` |
| `BotPosition` | number | int32 `0x4c` |
| `Idp` | string | `0x50` |
| `IdpId` | string | `0x60` |
| `IdpNickname` | string | `0x70` |

Las tres referencias pendientes quedan resueltas así:

- `0x144aad294` -> `Idp`, string, offset `0x50`.
- `0x144b76fcc` -> `Level`, number almacenado en int8, offset `0x42`.
- `0x1445f5da8` -> `IsPlaying`, boolean, offset `0x44`.

Las cuatro ubicaciones usan exactamente el mismo parser de jugador; no hay un esquema reducido distinto para `HostUser` o espectadores.

## 4. Notificaciones y conexión receptora

`0x141a5bcd0` devuelve el manager en el subsistema `+0x1a8`. Los envíos usan ese manager y su wrapper `manager+0x30`; `0x141a61cf0` recibe por ese mismo wrapper. Si el JSON no tiene `ack`, `0x141a62790` difunde el objeto a los manejadores, incluido `0x141468b50` en la llamada `0x141a628f0`.

Esto sitúa los push en la **misma conexión persistente de lobby/sesión** que transporta las peticiones `custom_ls_*`; no se encontró una conexión de sala independiente para estas notificaciones.

### Unión de otro jugador

En `0x141468b50`:

1. Comprueba la presencia de `custom_ls_Join_Not` (`0x141468baf`).
2. Si existe `join_user_nickname`, lo lee como string y genera el aviso.
3. Al final, en `0x14146a179` y `0x14146a184`, procesa respectivamente `gameWaitRoom` y `gameWaitRoomList` si están presentes.

Para que A vea directamente la unión y el roster B, el push propuesto es:

```json
{
  "Protocol":"custom_ls_Join_Not",
  "custom_ls_Join_Not":true,
  "join_user_nickname":"B",
  "gameWaitRoom":{"GameWaitRoomNumber":1,"GameWaitRoomID":"room-1","Team1List":[],"Team2List":[],"Spectators":[],"HostUser":{}}
}
```

En la secuencia real del artefacto, `gameWaitRoom` contiene A+B. Si el push carece de `gameWaitRoom`, el cliente puede pedir:

```json
{"Protocol":"custom_ls_info","pid":100000004}
```

y el servidor responde con el mismo `ack`, `result:0` y el `gameWaitRoom` actualizado.

El valor de `custom_ls_Join_Not` sólo se somete a una comprobación de presencia/no nulidad; su tipo original no quedó determinado. `true` en los ejemplos es una elección de implementación válida para esta ruta, no una constante recuperada de una captura.

Otros push confirmados en el mismo manejador son:

- `custom_ls_leave_Not` + `leave_user_nickname:string`.
- `custom_ls_changeHost_Not` + `change_host_nickname:string`.
- `custom_ls_kickUser_Not` + `kickuser_nickname:string`.
- `custom_ls_gameStart_Not`.

El código cliente demuestra cómo procesar los mensajes que reciba; la lista exacta de destinatarios y si el servidor original incluía siempre una sala completa son decisiones del servidor no recuperables de este manejador.

## 5. IP, puerto, token y arranque

- Ninguno de los 18 campos de `GameWaitRoom`, los 14 del resumen o los 15 del jugador es `ip`, `port`, `token` o equivalente consumido por estos parsers.
- `0x141436ee0` (join) y `0x14143bd90` (create) no leen datos de endpoint ni llaman al transporte de partida.
- En la rama dirigida de `custom_ls_gameStart_Not` sólo se recuperaron `UseDediServer:boolean`, `force_join:object` y `match_type:number` dentro de `force_join`; no se leyó ahí una IP, puerto o token.

Por tanto, create/join no aportan un endpoint de partida implementable a partir de esta evidencia. No se afirma que el servidor original nunca enviara campos extra desconocidos: el parser los ignoraría. El arranque posterior no se rastreó porque no era necesario para mantener dos clientes en la misma sala.

## 6. Secuencia sustentada para dos clientes

`secuencia-dos-clientes.json` contiene siete mensajes completos y válidos:

1. A -> servidor: `custom_ls_create`, `pid=100000001`.
2. Servidor -> A: `ack=100000001`, `result=0`, sala completa con A como host.
3. B -> servidor: `custom_ls_roomlist`, `pid=100000002`.
4. Servidor -> B: lista con `GameWaitRoomID="room-1"` y el esquema resumido.
5. B -> servidor: `custom_ls_join`, `pid=100000003`, ID y password.
6. Servidor -> B: `ack=100000003`, `result=0`, sala completa A+B.
7. Servidor -> A: `custom_ls_Join_Not` sin `ack`, nickname B y la misma sala completa A+B.

Los valores `MAP_NAME`, `VERSION`, `REGION`, `CREATION_DATE`, IDs y números de enums son ejemplos. Sus claves y tipos sí están recuperados; los valores válidos concretos de mapa, versión, región y enums no se determinaron.

## 7. Indeterminado

- Valores válidos y significado de `pickType`, `GamePickType`, `filterType`, `pickFilterType`, `TeamSlotType`, `GameRoomState`, `TimeLimitType` y posiciones de bots.
- Formato semántico de `CreationDate`; el cliente sólo demuestra string.
- Tipo/valor exacto que el servidor original asociaba a las claves marcadoras de notificación. El cliente sólo comprueba presencia.
- Obligaciones del servidor original para campos internos que el parser sustituye por defaults.
- Fanout exacto de push, recepción del propio join por B y presencia original de `gameWaitRoom` en cada notificación.
- Existencia de campos extra ignorados por el cliente y cualquier endpoint entregado fuera de las rutas examinadas.
- Compatibilidad dinámica con el ejecutable final: no se ejecutó el juego ni se enviaron paquetes, conforme al alcance.

## 8. Evidencia y verificación

Artefactos principales:

- `address-map.tsv`: mapa de constructores, callbacks, parsers y push.
- `room-schema.tsv`: esquema completo con tipos y offsets.
- `secuencia-dos-clientes.json`: secuencia A/B completa.
- `decoded-schema-strings.tsv` y `decoded-default-strings.tsv`: claves decodificadas.
- `directed-references.tsv`, `callback-thunks.tsv`, `join-callback-entry.tsv`: referencias e instrucciones de apoyo.
- `decompiled-requests-schema/`: constructores y los tres parsers de esquema.
- `decompiled-core/`, `decompiled-join-info/`, `decompiled-transport/`: callbacks, envío, recepción y notificaciones.
- `decompiled-json/`, `decompiled-defaults-and-manager/`: getters, defaults y manager de conexión.
- `decompiled-followup/`: separación del uso cercano de `s_result` del flujo de salas.

Todas las ejecuciones exitosas usaron:

```bash
JAVA_HOME='C:\Program Files\Android\openjdk\jdk-21.0.13.1' \
  /c/Users/Pablo/ghidra_12.2_PUBLIC/support/analyzeHeadless.bat \
  /c/Users/Pablo/overprime-revival/ghidra/scan-project OverprimeScan \
  -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly
```

Se invocaron `DecodeStringsAt`, `DecompilePeFunctionsAt`, `DecompileAtAddresses`, `ExportInstructions` y `ScanAddressReferences`. El proyecto principal abrió sin bloqueo. Las funciones `.pdata` usadas en las conclusiones terminaron con estado `ok` en sus `summary.tsv`. Los trampolines `0x14143bea0` y `0x14143bf20` no tenían entrada `.pdata` propia; se resolvieron mediante desensamblado dirigido: saltan respectivamente a `0x1414363a0` y `0x141436ee0`.
