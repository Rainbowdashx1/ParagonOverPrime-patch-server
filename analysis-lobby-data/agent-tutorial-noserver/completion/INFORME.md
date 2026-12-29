# Finalización de tutorial noserver: ACK, persistencia y paso 2

## Resultado mínimo

La finalización reconocida requiere esta secuencia:

1. `tutorial_state_set {stage:1,is_clear:false}` anuncia el estado de inicio. No tiene respuesta y no debe borrar un clear anterior.
2. `checkpoint_set {group_id:1,step:1,pid:P}` sí tiene callback. Persistir el checkpoint de la cuenta y responder con un único JSON que combine el ACK del PID y el protocolo oficial `checkpoint_set_ack`:

```json
{"Protocol":"checkpoint_set_ack","ack":483358272,"error_code":0,"group_id":1,"step":1}
```

El PID `483358272` es el primer ejemplo de la captura. El esquema es `ack = request.pid`, `group_id = request.group_id` y `step = request.step`; no son constantes. `result` y `s_result` no se leen en esta rama. `reward_group_id`, `gold_point`, `diamond_point`, `diamond_free_point` y `reward_info` no son necesarios para el camino mínimo sin recompensas.

3. Después de procesar ese ACK, la ruta nativa de tutorial contiene la emisión de `tutorial_state_set(stage_actual,true)`. El servidor debe esperar ese mensaje real y entonces conservar `cleared_stage = max(cleared_stage,stage)`. No tiene ACK.
4. En cada `lobby_request` posterior, devolver el estado completo del perfil en la raíz de `lobby_response`. Tras recibir realmente `stage:1,is_clear:true`:

```json
{"Protocol":"lobby_response","lobby_response":0,"user_options":{"tutorial_state":1},"user_checkpoint":{"1":1}}
```

Este JSON es el mínimo específico de tutorial y debe combinarse con los demás campos que ya necesite la respuesta de lobby. `tutorial_state` es un número, no `{stage,is_clear}`. `user_checkpoint` es un objeto completo `group_id_decimal -> step`, no un array.

5. Para permitir el paso 2 no se envía `stage:2`, `is_clear:true` anticipado ni otro push. El cliente compara el `tutorial_state` cargado con los umbrales de su propia tabla de tutoriales. El valor `1` representa el paso 1 completado; enviar `2` afirmaría que el paso 2 ya está completado.

Los archivos `checkpoint-ack-runtime.json` y `lobby-load-stage1-cleared.json` contienen los dos JSON concretos. El segundo es condicional: sólo se usa después de recibir el clear real. Si el ACK llega pero no aparece `is_clear:true`, se conserva el checkpoint y no se eleva `tutorial_state`.

## 1. Evidencia runtime más reciente

La captura viva más reciente sigue siendo `captures/front/1798353577998-3-127.0.0.1_61950-packets.jsonl`, ahora con 64 líneas. Contiene dos ciclos completos de primer tutorial:

| Líneas | Hecho |
|---|---|
| 19-27 | Inicio `stage:1,false`; a los 301 s, héroe `1002`, nivel 2; `checkpoint_set group=1 step=1 pid=483358272`. |
| 29-30 | `lobby_request` y una `lobby_response` sin `user_options` ni `user_checkpoint`. |
| 39-49 | Segundo inicio del mismo tutorial; a los 302 s repite héroe/nivel y envía checkpoint con `pid=66844692`. |
| 53-54 | Segunda vuelta a lobby, de nuevo sin datos de perfil de tutorial. |

No hay `tutorial_state_set is_clear:true`, `checkpoint_set_ack`, `user_checkpoint`, `ls_update`, `ls_update_state`, respuestas de recompensa ni protocolos nuevos en las 64 líneas. Los heartbeats no transportan estado. La ausencia del clear en runtime concuerda con la falta de ACK de checkpoint, pero la transición posterior descrita abajo procede del binario y todavía no de una captura satisfactoria.

El identificador `bash-4hl0a2f1` no aparece entre las tareas accesibles a este subagente (`TaskOutput`: `Task not found`; `TaskList`: 0 tareas). La evidencia runtime utilizada es la captura viva y sus marcas de modificación, no una salida indirecta atribuida a ese log.

## 2. `checkpoint_set`: constructor y ACK exacto

### Constructor

`FUN_1415569e0` (`0x1415569e0`) serializa `group_id:number` y `step:number` (`decompiled-checkpoint/1415569e0.c:29-53`). Después registra `FUN_141526bb0` como callback y usa `FUN_141a716b0`, que añade el `pid` (`:57-86`). Esto diferencia `checkpoint_set` de `tutorial_state_set`.

### Callback

El desensamblado exacto de `0x141526bb0` demuestra (`callback-141526bb0.tsv`):

1. `MOV RDX,[RDX]` obtiene el JSON de respuesta.
2. `MOV RCX,[RCX]` obtiene el manager.
3. `CALL 0x14155fd20` ejecuta directamente el handler general con ese JSON.
4. Si el indicador guardado en `context+8` es verdadero, salta a `0x14183ff90` con el contexto de tutorial y argumentos cero.

Por ello un solo paquete con `ack` y `Protocol:"checkpoint_set_ack"` ejecuta tanto la correlación del callback como el handler de finalización. No hace falta una segunda notificación. El C de `decompiled-checkpoint/141526bb0.c` incorpora también el destino del salto final; para delimitar el callback real prevalece el desensamblado de 51 bytes, y la continuación está exportada limpia por separado como `decompiled-completion/14183ff90.c`.

### Handler `checkpoint_set_ack`

`FUN_14155fd20` lee `Protocol` en `analysis-scan/decompiled-lobby-full/14155fd20.c:5829-5846` y lo compara con `checkpoint_set_ack` en `:5949-5984`. Dentro de esa rama lee:

- `reward_group_id:string` (`:5984-6003`).
- `gold_point`, `diamond_point`, `diamond_free_point` (`:6005-6064`; decodificación en `strings.tsv`).
- `error_code:number` (`:6065-6083`).
- `group_id:number` (`:6085-6103`).
- `step:number` (`:6105-6124`).

Con `error_code==0`, inserta o actualiza el mapa interno `group_id -> step` en `:6126-6145`. El valor se copia al mismo mapa que después se restaura desde `user_checkpoint`. Si `reward_group_id` está vacío, no entra en la rama de recompensa que empieza en `:6146`; el checkpoint ya se ha actualizado antes.

No hay lectura de `result` en esta rama. `error_code:0`, no `result:0`, es el indicador de éxito demostrado.

## 3. Transición `stage:1,false -> true`

`FUN_14183ff90` (`0x14183ff90`) es la continuación de tutorial invocada por el callback cuando su indicador está activo. Sus rutas de finalización contienen:

- `FUN_14145c1c0(..., player+0x934, 1)` en `decompiled-completion/14183ff90.c:313-317`.
- Una segunda llamada equivalente en `:333-336`.
- Después, `player+0x930 = max(player+0x930,player+0x934)` en `:337-339`.

`FUN_14145c1c0` es el constructor ya identificado de `tutorial_state_set`; el último argumento `1` produce `is_clear:true`. El campo `player+0x934` es la etapa actual seleccionada. `FUN_141853e50` la escribe desde su argumento de selección antes de iniciar el viaje (`decompiled-stage-selection/141853e50.c:22-27`).

Por tanto:

- `stage/is_clear` saliente describe el evento que el servidor debe conservar.
- `player+0x930` es el mayor nivel de tutorial completado y se carga desde el perfil.
- El clear del paso 1 eleva `player+0x930` a `1`; no lo cambia a `2`.

La continuación tiene ramas internas de estado. Como todavía no hay captura con ACK, la llegada efectiva de `is_clear:true` debe comprobarse en la siguiente prueba. El servidor no debe simular ese mensaje ni marcar clear sólo por haber enviado el ACK.

## 4. Formato y origen de carga inicial

### `user_options.tutorial_state`

`FUN_141465e60` busca `user_options` como objeto en la raíz del mensaje (`decompiled-completion/141465e60.c:173-248`). Dentro lee `tutorial_state` con getter numérico y escribe `player+0x930` (`:259-275`). El formato exacto es:

```json
"user_options":{"tutorial_state":1}
```

No contiene `is_clear` y no es un array. Otros campos de `user_options` son independientes.

### `user_checkpoint`

`FUN_14155fd20` comprueba la presencia de `user_checkpoint`, limpia el mapa interno anterior y obtiene el valor como objeto (`analysis-scan/decompiled-lobby-full/14155fd20.c:2422-2473`). Recorre las claves del objeto, convierte cada clave al identificador de grupo y lee su valor numérico como paso (`:2504-2540`). El formato para esta captura es:

```json
"user_checkpoint":{"1":1}
```

Como la presencia del campo limpia primero el mapa, debe enviarse el mapa completo de la cuenta en cada carga, no sólo un delta ni un objeto vacío después del clear.

### Respuesta que los transporta

Los dos constructores de `lobby_request`, `FUN_1415275d0` y `FUN_141555b80`, usan envío simple sin PID. La respuesta `lobby_response` pasa por el dispatcher general, que llama tanto a `FUN_14155fd20` como a `FUN_141465e60`. El propio handler de lobby contiene referencias próximas a `lobby_response`, `user_options` y `user_checkpoint` (`references.tsv:28-39`; `analysis-scan/decompiled-lobby-full/14155fd20.c:1619-1794,2422-2473`).

La entrega oficial compatible recomendada es `lobby_response` tanto en el primer lobby como al volver de una partida. No hay evidencia de que `enter_server_response` o `login_load_ok` deban llevar estos campos; las capturas los muestran como respuesta de acceso y notificación de carga, respectivamente.

Para una cuenta sin progreso todavía no hay captura original que determine si el servidor enviaba `tutorial_state:-1`, `0` u omitía el campo. El cliente contiene un valor inicial `-1` y `FUN_141992b20` lo normaliza a `0` para el menú (`decompiled-stage-selection/141992b20.c:65-71`). La implementación mínima puede conservar la omisión actual hasta tener un estado confirmado; no debe inventar un clear inicial.

## 5. Decisión de desbloqueo del paso 2

`FUN_141992b20` copia `player+0x930` al estado del selector `menu+0x2f0` (`decompiled-stage-selection/141992b20.c:65-71`). Después recorre las entradas de la tabla de tutoriales.

`FUN_1419ee1a0` inicializa cada entrada y lee ese estado en `decompiled-slot-state/1419ee1a0.c:139-146`. La lógica tiene dos umbrales:

- `estado >= entry+0xc`: rama de tutorial completado (`:180-213`). Este campo corresponde al número usado para comparar el clear.
- Si `estado < entry+0xc`, compara además `estado` con `entry+0x10` (`:145-178`). Alcanzar ese segundo umbral habilita la entrada; quedar por debajo de ambos la deja inhabilitada.

Los literales de datos incluyen `TutorialNum` y `TutorialNumEnableTrigger` en `analysis-quick/game-strings.tsv:21478-21479`. Sin volcar la tabla, los nombres operativos seguros son `N_clear = entry+0xc` y `N_enable = entry+0x10`.

La condición para habilitar el paso 2 es, por tanto, `tutorial_state_persistido >= N_enable(paso2)`, con las demás condiciones internas de la entrada. No se calcula como `stage_actual + is_clear` en una respuesta del servidor. La etapa actual `player+0x934` sirve para jugar y notificar el clear; el estado persistido `player+0x930` gobierna la disponibilidad al reconstruir el selector.

Tras confirmar el clear del paso 1 se devuelve `tutorial_state:1` y se deja que la tabla nativa evalúe el paso 2. No se ha extraído el valor `N_enable` de cada fila ni se afirma una apariencia de UI.

## 6. Estado que debe conservar el frontal

El estado es de perfil, no de `GameWaitRoom` ni de una conexión TCP:

```text
AccountTutorialProgress:
    cleared_stage: entero monotónico
    checkpoints: mapa entero group_id -> entero step
    last_stage / last_is_clear: opcional, sólo diagnóstico
```

Reglas mínimas:

1. Clave estable: `enter_server.machine_id` es la identidad que el frontal ya registra. Si existe una asociación confirmada con `OPUserID`, guardar éste como identificador canónico o alias de la misma cuenta. No usar `connection_id`, que cambia entre conexiones.
2. `checkpoint_set`: guardar `{group_id,step}` para esa cuenta al aceptar el request y responder el ACK. Un request repetido con los mismos valores es idempotente.
3. `tutorial_state_set false`: actualizar como mucho el diagnóstico `last_*`; no reducir `cleared_stage` ni eliminar checkpoints.
4. `tutorial_state_set true`: `cleared_stage = max(cleared_stage,stage)`. No hay respuesta.
5. `lobby_request`: devolver `user_options.tutorial_state = cleared_stage` y el mapa completo `user_checkpoint`.

Un `HashMap` en memoria por `machine_id` es almacenamiento local opcional suficiente para sobrevivir a viajes lobby/partida dentro del mismo proceso. Para sobrevivir a reinicios se necesita repositorio durable; esta elección no cambia el protocolo. La respuesta oficial exigida por el cliente es independiente del medio de almacenamiento.

`game.rs:860-865` obtiene `OPUserID` de la URL de login Unreal. La clave `25874078` de `ff_round_state.user_array` no basta por sí sola para afirmar una correspondencia con ese OPUserID; hasta cerrar ese mapeo, `machine_id` es la clave frontal demostrada.

En la instantánea leída de producción, `rooms.rs` ya tenía un `HashMap` de `{stage,is_clear}` por `machine_id`, pero sobrescribía el valor con cada notificación y no almacenaba checkpoints. Además, `overprime.rs` devolvía `lobby_response` sin ambos campos y no había rama `checkpoint_set`. Esto explica la pérdida de estado, pero no se modificó ningún archivo de producción.

## 7. Orden de implementación propuesto

```text
on tutorial_state_set(stage, false):
    retain cleared_stage and checkpoints
    reply nothing

on checkpoint_set(group_id, step, pid):
    account = identity established by enter_server.machine_id
    account.checkpoints[group_id] = step
    send {
      "Protocol":"checkpoint_set_ack",
      "ack":pid,
      "error_code":0,
      "group_id":group_id,
      "step":step
    }

on tutorial_state_set(stage, true):
    account.cleared_stage = max(account.cleared_stage, stage)
    reply nothing

on lobby_request:
    send normal lobby_response plus:
      user_options.tutorial_state = account.cleared_stage
      user_checkpoint = all account.checkpoints with decimal string keys
```

Si no llega el `true` tras el ACK, el siguiente lobby puede incluir `user_checkpoint:{"1":1}`, pero conserva el `tutorial_state` anterior. Esto evita desbloquear el paso 2 sin evidencia del cliente.

## 8. Límites

1. No hay todavía captura de `checkpoint_set_ack` ni de `tutorial_state_set is_clear:true`; ambos JSON y la transición están derivados del código nativo.
2. El desbloqueo efectivo del paso 2 no se ejecutó. Se reconstruyó su comparación de estado y umbrales, no su apariencia visual.
3. No se determinaron valores originales de recompensas ni se propone otorgarlas. El ACK mínimo deja fuera esa rama.
4. El valor inicial original de una cuenta completamente nueva no está capturado; el ejemplo con `tutorial_state:1` es posterior al clear confirmado.
5. La numeración concreta `N_enable` de cada fila de la tabla no se extrajo. No se sustituye por una suposición.
6. No se ejecutaron cliente/UI ni descargas, no se instrumentó el proceso y no se modificó producción ni el INFORME principal.

## 9. Reproducción y artefactos

Se usaron primero los análisis existentes `analysis-scan/decompiled-lobby-full/14155fd20.c`, `analysis-scan/decompiled-outgoing/`, `analysis-quick/game-strings.tsv` y los artefactos de la investigación noserver anterior.

Las nuevas exportaciones usaron `OverprimeParallel`, `-noanalysis -readOnly` y los scripts `ScanAddressReferences`, `DecodeStringsAt`, `DecompilePeFunctionsAt` y `DisassembleExactRange`. `ScanTutorialFieldOffsets.java` es un escáner estático auxiliar incluido para reproducir la búsqueda de `+0x930/+0x934`; su salida cruda contiene falsos positivos de pila y sólo se usaron los candidatos confirmados mediante decompilación. Los logs de funciones `.pdata` terminan con `Discarding changes ... read-only file`.

Artefactos principales:

- `checkpoint-ack-runtime.json`, `lobby-load-stage1-cleared.json`, `runtime-events.tsv`, `protocol-fields.tsv`.
- `references.tsv`, `strings.tsv`, `callback-141526bb0.tsv`, `getter-candidates.tsv`.
- `decompiled-checkpoint/`, `decompiled-completion/`, `decompiled-stage-selection/`, `decompiled-slot-state/`.
- `tutorial-field-offsets.tsv`, `ScanTutorialFieldOffsets.java` y `ghidra-*.log`.

No se crearon sondas runtime; no hay sondas target que retirar.
