# Ruta `join_game_mode_noserver` / tutorial sin `force_join`

## Resultado e implementación recomendada

Para la secuencia capturada, el frontal no debe devolver una aceptación de matchmaking ni un endpoint. La única respuesta necesaria demostrada es el ACK de `ls_add`.

| Orden de entrada | Acción mínima del frontal | Salida |
|---|---|---|
| 1. `join_game_mode_noserver`, `matching_type:6` | Consumir la notificación. No crear sala, partida dedicada ni `force_join`. | Ninguna |
| 2. `ff_round_state` | Consumir/almacenar el estado si se necesita. | Ninguna |
| 3. `tutorial_state_set` | Consumir/almacenar el progreso si se necesita. | Ninguna |
| 4. `ls_add`, con `pid` y `no_add:true` | Omitir el alta en la lista pública y conservar la correlación del request. | Un ACK inmediato con el mismo `pid` |

Forma recomendada para integrarlo con el resto del frontal, usando como ejemplo el valor runtime de esta captura:

```json
{"Protocol":"ls_add","ack":1696368384}
```

El mínimo que consume el cliente nativo es todavía menor:

```json
{"ack":1696368384}
```

`Protocol:"ls_add"` es una convención recomendada para la implementación y los logs; el dispatcher por ACK no valida ese campo. `result`, `s_result`, `error_code`, `ip`, `port`, `map`, `mapname`, `match`, `match_type` y `matching_type` no forman parte del ACK mínimo. El archivo `response-minimal.json` contiene la forma recomendada con el PID observado.

En seudocódigo de comportamiento, sin proponer aquí una ubicación concreta en producción:

```text
on join_game_mode_noserver(matching_type = 4 or 6):
    reply nothing

on ff_round_state:
    reply nothing

on tutorial_state_set:
    reply nothing

on ls_add(request):
    if request.no_add == true:
        do not add to public server list
    if request.pid is a number:
        send {"Protocol":"ls_add", "ack":request.pid}
```

El servidor original no está en el binario analizado. La omisión de registro para `no_add:true` es la implementación recomendada del indicador emitido por el cliente; su ejecución remota original no puede verificarse con esta evidencia. El ACK sigue siendo necesario aunque no se registre nada.

## 1. `join_game_mode_noserver`: no espera respuesta

### Constructor

`FUN_1414fa990` (`0x1414fa990`) construye sólo:

```json
{"Protocol":"join_game_mode_noserver","matching_type":<valor>}
```

La condición `(param_2 - 4 & 0xfd) == 0` admite los valores byte `4` y `6`; para los demás no envía el paquete. Serializa `matching_type` como número y termina con `FUN_141a71cf0` (`decompiled-constructors/1414fa990.c:16-34`). Ese helper sólo envía: no genera `pid`, no registra callback y no crea una espera de ACK (`decompiled-local-flow/141a71cf0.c:7-8,31-118`).

El barrido dirigido del literal `0x144b7d0d8` sólo encontró sus referencias en el constructor, no un receptor que valiera como parser de una respuesta homónima (`references.tsv:26-27`). En consecuencia, no hay esquema nativo demostrado para una respuesta `join_game_mode_noserver` con `result`, `ack` o endpoint.

### Inicio local y significado de `matching_type:6`

La ruta `FUN_141a19a20` despacha conjuntamente los casos `4` y `6` (`decompiled-pe/141a19a20.c:227-233`). Cuando no hay ya un identificador pendiente:

1. Llama a `FUN_1414fa990` con el valor interno y no intercala ninguna espera de red (`decompiled-pe/141a19a20.c:304-315`).
2. Si el valor es `4`, construye `Training_P` y llama a `FUN_14175bfb0(...,4)` (`decompiled-pe/141a19a20.c:331-342`; `strings.tsv:2-3`).
3. Si es `6`, construye `LV_Agolith_P` y llama a `FUN_14175bfb0(...,6)` (`decompiled-pe/141a19a20.c:391-403`; `strings.tsv:4-5`).

Otro caller directo, `FUN_141852d40`, confirma la variante `4 -> Training_P` (`decompiled-pe/141852d40.c:23-34`). Por tanto, el significado demostrado para esta rama es:

- `4`: selecciona la ruta local de `Training_P`.
- `6`: selecciona la ruta local de `LV_Agolith_P`; es el valor observado al accionar tutorial y coincide con el `mapname` del posterior `ls_add`.

Esto no asigna un nombre de enum global a todos los usos de `matching_type` en otros subsistemas.

`FUN_14175bfb0` prepara el viaje con la cadena de mapa y registra `FUN_1417591c0` como continuación (`decompiled-local-flow/14175bfb0.c:59-90,118-179`). Esa continuación llega a `FUN_14386a010`, ya identificada en los análisis existentes como la llamada a `ClientTravelInternal` (`decompiled-local-server/1417591c0.c:13-18`; `analysis-match-start/INFORME.md:96-115`). La cadena pasada es el mapa; esta ruta no recibe `ip`, `port`, `match` ni `match_type` desde una respuesta.

El `ls_add` posterior se construye dentro del cliente con nombre local `"<jugador>'s Server"`, IP obtenida por `FUN_141a56620`, mapa, versión y puerto del mundo (`decompiled-pe/141775d40.c:38-63,106-125`; `decompiled-constructors/1414f9e70.c:42-43,92-93`; `local-flow-strings.tsv:2-3`). La captura aporta el valor runtime `192.168.1.82:7777`. Esto demuestra la ruta de alojamiento/anuncio local a nivel de protocolo: el frontal no crea ni devuelve esa partida.

El constructor `ls_add` anuncia el endpoint; no es la función que crea el socket. El `Browse`/bind/listen interno de Unreal no se reconstruyó en esta pasada y no se ejecutó el cliente, así que la apertura real del listen server queda fuera de la verificación. No se afirma que una respuesta frontal pueda crearlo.

## 2. `ff_round_state` y `tutorial_state_set`: notificaciones sin ACK

| Protocolo | Constructor | Campos salientes | Envío | Respuesta requerida |
|---|---|---|---|---|
| `ff_round_state` | `FUN_1414bea60`, `0x1414bea60` | `time_since:number`; `user_array:object` con valores `{hero_name:string,user_level:number}` cuando hay usuarios; `spectators:array` cuando hay espectadores | `FUN_141a71cf0` | Ninguna |
| `tutorial_state_set` | `FUN_14145c1c0`, `0x14145c1c0` | `stage:number`, `is_clear:boolean` | `FUN_141a71cf0` | Ninguna |

Pruebas: `decompiled-constructors/1414bea60.c:89-107,300-355,382-396,412-481,512` y `decompiled-constructors/14145c1c0.c:16-45`. Ninguno crea `pid` ni callback. Los únicos usos encontrados para los literales `ff_round_state` y `tutorial_state_set` son sus constructores (`references.tsv:2-3,14-15`). No se debe inventar `ack=pid`, pues esos requests no tienen `pid`, ni una respuesta `result`.

Existe una entrada distinta llamada `tutorial_state`: se lee como número dentro de `user_options` y se guarda en el objeto de jugador (`decompiled-pe/141465e60.c:238-275`). No es un ACK de `tutorial_state_set` y no hay que añadirla a esta secuencia.

## 3. `ls_add`: callback, ACK y `no_add`

### Request y callback

`FUN_1414f9e70` (`0x1414f9e70`) serializa siempre `servername`, `mapname`, `versioncode`, `ip`, `gameport`, `maxplayer`, `state` y `numspectatorseatleft`. Añade condicionalmente:

- `password` si la cadena no está vacía (`decompiled-constructors/1414f9e70.c:149-162`).
- `using_banpick:true` sólo cuando el indicador correspondiente es verdadero (`:164-177`).
- `no_add:true` sólo cuando el indicador interno de alta es falso (`:179-193`). El constructor no emite `no_add:false`.

Al final registra `FUN_1414d3ea0` como callback y envía mediante `FUN_141a716b0` (`:194-198`). Ese wrapper genera un PID numérico, lo guarda en la tabla de callbacks y añade el campo `pid` al JSON (`decompiled-local-flow/141a716b0.c:51-69`). Por eso el PID de la captura es runtime y debe copiarse, no fijarse como constante.

### Dispatcher de recepción

`FUN_141a61cf0` comprueba primero la presencia de `ack` en la raíz. Si existe, lo lee como número, busca el PID en la tabla de callbacks, invoca el callback y lo elimina (`decompiled-local-flow/141a61cf0.c:104-118,173-224`). Si no existe `ack`, entrega el mensaje al dispatcher general `FUN_141a62790` (`:204-207`). Esta bifurcación explica por qué una notificación sin ACK no necesita respuesta y por qué `ls_add` sí tiene una continuación correlacionada.

`FUN_1414d3ea0` pone `*(param_1 + 0x49)=1` al comenzar, antes de procesar campos opcionales ajenos a este ACK (`decompiled/1414d3ea0.c:158-160`). No contiene referencias a `result` (`0x144aa4564`), `s_result` (`0x144b77940`) ni `error_code` (`0x144b7c320`). Tampoco consulta `Protocol`; el ACK se resuelve por el número.

El efecto es funcional: en modo 2, `FUN_1414faee0`/`ls_update` y `FUN_1414fb1b0`/`ls_update_state` no envían mientras `param_1+0x49` sea cero (`decompiled-constructors/1414faee0.c:32-34`; `decompiled-constructors/1414fb1b0.c:17-19`). Así, `{"ack":pid}` basta para desbloquear esa continuación. Agregar `result:0` no activa ninguna rama demostrada en este callback.

### `no_add:true`

El cliente demuestra la intención de no alta mediante la serialización condicional descrita. Para esta ruta se recomienda:

1. No insertar el servidor en la lista que atiende `ls_request` ni crear una `GameWaitRoom`.
2. Responder igualmente con el ACK del `pid`, porque el callback y su indicador se registran con independencia de `no_add`.
3. No reenviar `ip`, `gameport` ni `mapname`: el emisor ya los tiene y el callback no los lee.

No hay una captura de respuesta original ni código del servidor original que permita afirmar cómo aplicaba remotamente `no_add`; la regla de no registro es la recomendación compatible con el indicador, separada de lo verificado en el cliente.

## 4. Esquema frente a valores runtime

| Dato | Naturaleza | Uso correcto |
|---|---|---|
| `matching_type:6` | Selector fijo de esta ruta nativa | Selecciona `LV_Agolith_P` en la rama 4/6; no exige respuesta |
| `pid` / `ack` | Entero numérico runtime | Copiar exactamente el `pid` de cada `ls_add` en `ack`; `1696368384` sólo es el ejemplo capturado |
| `Protocol:"ls_add"` en respuesta | Convención recomendada | Útil para la implementación; el cliente correlaciona por `ack` y no valida el literal |
| `ip`, `gameport`, `mapname`, `servername`, `versioncode` | Valores del request saliente | No reflejar en el ACK ni sustituirlos por valores del frontal |
| `stage`, `is_clear`, `time_since`, `user_array` | Estado notificado por el cliente | No generan respuestas de aceptación |
| `no_add:true` | Indicador booleano opcional, sólo emitido como true | En la implementación recomendada suprime el alta pública, no el ACK |
| `result`, `s_result`, `error_code` | Sin lectura demostrada en estas cuatro rutas | Omitir de las respuestas mínimas |

## 5. Relación con `rooms.rs`

`server/src/rooms.rs:158-189` sólo admite `custom_ls_create`, `custom_ls_roomlist`, `custom_ls_info`, `custom_ls_join` y `custom_ls_gamestart`. Su ruta `gamestart` construye una sala gestionada y un push `force_join` con endpoint (`server/src/rooms.rs:342-389`). Ese flujo es contexto de salas personalizadas; no es la aceptación de `join_game_mode_noserver` y no debe reutilizarse para responder al tutorial local.

La recomendación para esta ruta es manejar los cuatro protocolos fuera del ciclo de vida de `GameWaitRoom`: silencio en los tres primeros, no alta cuando `no_add:true`, y ACK correlacionado para `ls_add`. No se modificó `rooms.rs`.

## 6. Límites

1. No se ejecutó cliente ni UI y no se afirma aceptación visual o jugable.
2. No hay respuesta original capturada para `ls_add`; el ACK mínimo se deriva del dispatcher y del callback nativos.
3. El literal `Protocol:"ls_add"` de respuesta es recomendado, no observado ni exigido por el callback.
4. El comportamiento remoto original de `no_add:true` no está demostrado; la omisión de registro indicada arriba es la implementación recomendada.
5. Se demostró viaje local al mapa y anuncio posterior del endpoint propio. El bind/listen de Unreal, el handshake UDP posterior y cualquier paquete `10B` quedan fuera de este análisis.
6. No se reconstruyó una respuesta de error para valores distintos de 4/6: el constructor cliente simplemente no los envía.

## 7. Reproducción y artefactos

Se consultaron primero `analysis-scan/outgoing-packet-catalog.tsv`, `analysis-scan/decompiled-outgoing/`, `analysis-scan/decompiled-receive/`, `analysis-quick/game-strings.tsv`, `analysis-match-start/INFORME.md`, `analysis-game-start/travel-followup/`, los informes de `analysis-lobby-data` y la captura `captures/front/1798353577998-3-127.0.0.1_61950-packets.jsonl`.

Las exportaciones nuevas usaron `ParagonClient-Win64-Shipping.exe` en `ghidra/parallel-project/OverprimeParallel`, con `-noanalysis -readOnly`, y los scripts existentes `ScanAddressReferences`, `DecompileAtAddresses`, `DecompilePeFunctionsAt` y `DecodeStringsAt`. Forma del comando:

```bash
JAVA_HOME='C:\Program Files\Android\openjdk\jdk-21.0.13.1' \
  C:/Users/Pablo/ghidra_12.2_PUBLIC/support/analyzeHeadless.bat \
  C:/Users/Pablo/overprime-revival/ghidra/parallel-project OverprimeParallel \
  -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly \
  -scriptPath C:/Users/Pablo/overprime-revival/ghidra/scripts \
  -postScript <script> <artefactos-y-direcciones>
```

`DecompilePeFunctionsAt` creó funciones únicamente en la copia en memoria a partir de `.pdata`; los logs terminan con `Discarding changes ... read-only file`. Las entradas `function_not_found` de `decompiled/summary.tsv` corresponden a callers aún no identificados en la primera pasada y fueron resueltos en `decompiled-pe/summary.tsv`, cuyas siete funciones tienen estado `ok`.

Artefactos principales:

- `capture-observed.jsonl`, `response-minimal.json` y `protocol-fields.tsv`.
- `references.tsv`, `strings.tsv`, `local-server-references.tsv` y `local-flow-strings.tsv`.
- `decompiled-constructors/`: los cuatro constructores y los envíos posteriores condicionados por el ACK, todos `ok`.
- `decompiled/`: constructor principal y callback `FUN_1414d3ea0`.
- `decompiled-pe/`: callers, selección de mapas y handlers relacionados.
- `decompiled-local-flow/`: loading, envío simple, envío con PID y dispatcher ACK.
- `decompiled-local-server/`: continuación de viaje y caller del anuncio local.
- `ghidra-*.log`: ejecuciones dirigidas en modo lectura.

No se crearon sondas sobre el cliente; no hay sondas temporales que retirar. No se modificó producción, el INFORME principal, `rooms.rs` ni el proyecto Ghidra.
