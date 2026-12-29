# Fases jugables 1–4: checkpoints, transiciones, mapas y recompensas

## Conclusión

El soporte genérico actual basta para la secuencia de progresión `clear1 → clear2 → clear3 → clear4`, para replay sin bajar `cleared_stage`, para ACK de cualquier `{group_id,step}` y para recuperar el estado tras reconexión o recarga del archivo durable. Así se demostró con una sonda que ejecuta los handlers reales, sin cliente.

Hay dos precisiones que no deben ocultarse:

1. **Lobby entre checkpoint y primer clear:** el servidor guarda el checkpoint, pero actualmente no lo devuelve si `cleared_stage==0`. Es la única laguna funcional encontrada en el soporte de estado pedido. Abajo se especifica el cambio mínimo para una implementación posterior; no se aplicó.
2. **Monedas por fase:** las cuatro filas declaran `Reward_Item=10000201` y `RewardValue=100`, y ese ID es una moneda. No hay un ACK de `tutorial_state_set`, un request de recompensa por fase ni grupos `DT_Reward` para esos 100. El desbloqueo no depende de ellos. El otorgamiento original de saldo no puede reconstruirse con la evidencia cliente disponible, por lo que no se propone un JSON inventado.

No se modificó producción, el `INFORME.md` principal, skip-all ni la identidad de cuenta. No se lanzó cliente/UI ni se descargó contenido.

## 1. Tabla de fases

`DT_TutorialPage` tiene ocho filas: cuatro PC (`101..104`) y cuatro PlayStation (`201..204`). Los valores de fase son los de `TutorialNum`, no una deducción a partir del nombre de fila. Ambas plataformas tienen los mismos cuatro umbrales y recompensas (`inspect/DT_TutorialPage-rows.tsv`; resumen en `tutorial-page.tsv`).

| Fila PC | `stage` / `TutorialNum` | Completada cuando `cleared_stage >=` | Habilitada cuando `cleared_stage >=` | Mapa local | `matching_type` | Checkpoint `CompleteTutorial` propio | Recompensa declarada |
|---|---:|---:|---:|---|---:|---|---|
| 101 | 1 | 1 | 0 | `LV_Agolith_P` | 6 | `group_id=1, step=1`, `ProcessValue="1"` | item `10000201`, cantidad `100` |
| 102 | 2 | 2 | 1 | `LV_Agolith_P` | 6 | Ninguno | item `10000201`, cantidad `100` |
| 103 | 3 | 3 | 2 | `LV_Agolith_P` | 6 | Ninguno | item `10000201`, cantidad `100` |
| 104 | 4 | 4 | 3 | `LV_Agolith_P` | 6 | Ninguno | item `10000201`, cantidad `100` |

Evidencia de campos:

- Fase 1: `inspect/DT_TutorialPage-rows.tsv:2-12`.
- Fase 2: `inspect/DT_TutorialPage-rows.tsv:13-23`.
- Fase 3: `inspect/DT_TutorialPage-rows.tsv:24-34`.
- Fase 4: `inspect/DT_TutorialPage-rows.tsv:35-45`.
- `TutorialEnable=true` y `TutorialLock=false` en las cuatro. Las comparaciones nativas de completada/habilitada están en `../completion/decompiled-slot-state/1419ee1a0.c:140-178`.

### Habilitar la siguiente no es completarla

| Estado antes | Evento real recibido | `cleared_stage` posterior | Efecto en el selector |
|---:|---|---:|---|
| 0 | `tutorial_state_set {stage:1,is_clear:true}` | 1 | 1 queda completada; 2 queda habilitada |
| 1 | `tutorial_state_set {stage:2,is_clear:true}` | 2 | 2 queda completada; 3 queda habilitada |
| 2 | `tutorial_state_set {stage:3,is_clear:true}` | 3 | 3 queda completada; 4 queda habilitada |
| 3 | `tutorial_state_set {stage:4,is_clear:true}` | 4 | 4 queda completada; no existe fase 5 en la tabla |
| 4 | inicio o clear repetido de 1, 2 o 3 | 4 | Replay conserva el máximo |

`clear2` produce `tutorial_state:2`; enviar `3` afirmaría que la fase 3 ya está completada. La misma regla se aplica a todos los clears. `tutorial_state_set(false)` anuncia inicio/selección y no altera el máximo.

El máximo nativo se calcula recorriendo las entradas y conservando el mayor `TutorialNum` (`decompiled-rewards/1414b5e10.c:23-61,78-114`). Con esta tabla es `4`. La continuación de clear sólo busca siguiente si la fase actual es menor que ese máximo (`../completion/decompiled-completion/14183ff90.c:379-385,470-478`); por eso clear4 no debe producir estado 5 ni una transición a otra fase.

## 2. Mapa y protocolos de entrada

El CDO de `OPTutorialManagerBP` contiene `TutorialLevelName`, un mapa con seis entradas. Sus claves `1,2,3,4,5,6` tienen todas el `FName` índice 108; la tabla de nombres identifica ese índice como `LV_Agolith_P`:

- `inspect/OPTutorialManagerBP-cdo-properties.tsv:10`.
- `inspect/OPTutorialManagerBP-names.tsv:110`.
- Exportación validada con stride 104 y offsets coherentes en `inspect/OPTutorialManagerBP-summary.tsv` e `inspect/OPTutorialManagerBP-exports.tsv`.

`FUN_141853e50` busca el mapa por la fase seleccionada y llama a `FUN_14175bfb0(...,6,stage)` (`../completion/decompiled-stage-selection/141853e50.c:22-27,41-80`). El fallback también es `LV_Agolith_P`. Por tanto las cuatro fases usan la ruta local noserver ya analizada:

1. `join_game_mode_noserver {matching_type:6}`: sin respuesta.
2. Viaje local a `LV_Agolith_P`.
3. `ff_round_state`: sin respuesta.
4. `tutorial_state_set`: sin respuesta.
5. `ls_add` con `no_add:true`: ACK correlacionado por `pid` según el soporte existente.

No aparece un mapa, endpoint dedicado, `force_join` o `matching_type` adicional para fases 2–4. La tabla normalizada está en `maps.tsv`.

## 3. Checkpoints: no equivalen a números de fase

`DT_User_CheckPoint` tiene 19 filas (`inspect/DT_User_CheckPoint-summary.tsv`). La única con `ProcessType=CompleteTutorial` es:

```text
row_name=4  GroupID=1  Step=1  Seq=4  ProcessValue="1"
```

Está en `inspect/DT_User_CheckPoint-rows.tsv:26-33`. No hay filas `CompleteTutorial` con `ProcessValue` 2, 3 o 4. El manager convierte precisamente `ProcessValue` en la fase pendiente (`decompiled-flow/141554500.c:383-395`).

Los grupos posteriores no representan fases del tutorial:

- `group_id=1, step=2`: recompensa/popup de onboarding posterior al primer tutorial.
- `group_id=2`: primera victoria.
- `group_id=3`: primera derrota.
- Otros grupos: rango, battle pass y colección.

Véanse `inspect/DT_User_CheckPoint-rows.tsv:34-153` y la extracción del grupo 1 en `checkpoint-group1.tsv`. En particular, **`checkpoint_set(group=1,step=2)` no significa clear de la fase 2**.

La finalización de una fase no depende exclusivamente del callback de checkpoint: hay llamadas directas a la continuación de clear desde `0x14184bc53`, `0x141858fc4`, `0x141859f26` y `0x141859f38`, además de las rutas del callback (`clear-call-references.tsv:2-3,16-20`). Esto es consistente con que 2–4 no necesiten una fila `CompleteTutorial` propia.

### ACK genérico suficiente

Para cualquier checkpoint que el cliente realmente emita:

```json
{"Protocol":"checkpoint_set_ack","ack":483358272,"error_code":0,"group_id":1,"step":1}
```

Es el ejemplo runtime ya conocido. La regla general es `ack=request.pid`, `group_id=request.group_id`, `step=request.step`; no hay constantes por fase. `tutorial_state_set(stage,true)` se espera como evento real posterior y no tiene ACK. Un checkpoint de onboarding que llegue durante o después de otra fase se ACK-igual, pero no debe elevar `tutorial_state` por sí mismo.

No existen ACK especiales de fase 2, 3 o 4. El esquema por fase está resumido en `protocol-phases.tsv`.

## 4. Lobby y estado completo

Tras cada clear real, la respuesta de lobby combina el perfil normal con:

```json
{"Protocol":"lobby_response","lobby_response":0,"user_options":{"tutorial_state":4},"user_checkpoint":{"1":1}}
```

Este ejemplo corresponde a clear4 con sólo el checkpoint mínimo. `user_checkpoint` debe contener siempre el mapa completo de la cuenta, con claves decimales; el ejemplo no ordena borrar otros grupos si existen. No se añade `is_clear`, una fase 5 ni un objeto `{stage,is_clear}`.

Las transiciones esperadas son:

```text
clear1 -> user_options.tutorial_state = 1
clear2 -> user_options.tutorial_state = 2
clear3 -> user_options.tutorial_state = 3
clear4 -> user_options.tutorial_state = 4
replay  -> conserva 4 y conserva todos los checkpoints
```

## 5. Recompensas

### 5.1 Las 100 monedas mostradas por fase

Las cuatro filas usan exactamente:

```text
Reward_Item  = 10000201
RewardValue  = 100
```

`DT_Item_Outgame` resuelve `10000201` como:

```text
ItemType   = EItemOutgameType::Currency
ItemTypeID = 201
MaxAmount  = 999999999
Icon       = T_image_icon_Renar_px_64
```

Evidencia: `inspect/DT_Item_Outgame-rows.tsv:10-13`. No se cambia ese ID por `gold_point` ni por `diamond_point`: la evidencia no demuestra esa correspondencia de entrega.

No son necesarias para habilitar o completar fases. Las comparaciones de estado en `FUN_1419ee1a0` sólo usan `TutorialNum`, `TutorialNumEnableTrigger` y el estado persistido (`../completion/decompiled-slot-state/1419ee1a0.c:139-178`). La información de recompensa `param_3` se usa después para presentación (`:242-334`).

`DT_TutorialPage` no contiene un `Group_ID` ni un enlace a `DT_Reward` para esas entregas. En las 280 filas de `DT_Reward`, la única `Group_ID` que incluye `Tutorial` es `Reward_UserCheckPoint_NewUser_Tutorial1st`, y contiene otros objetos (`inspect/DT_Reward-rows.tsv:126-145`). Tampoco hay respuesta a `tutorial_state_set` donde insertar esos 100. En consecuencia:

- No hace falta enviar recompensa para continuar.
- El soporte actual no envía ninguna y, por tanto, replay no duplica una entrega.
- El método original para modificar el saldo persistente queda sin determinar. No se afirma que los 100 ya se otorguen.

### 5.2 Recompensa de checkpoint separada

La fila `group_id=1, step=2, seq=1` tiene `ProcessType=Reward`, `ProcessValue=Reward_UserCheckPoint_NewUser_Tutorial1st` y `StepCompleteDirect=true` (`inspect/DT_User_CheckPoint-rows.tsv:34-41`). El handler de `checkpoint_set_ack` acepta `reward_group_id:string`; si no está vacío, el cliente consulta ese grupo en sus tablas (`analysis-scan/decompiled-lobby-full/14155fd20.c:5984-6003,6126-6151,6182-6201`). Un esquema compatible de presentación, con ACK sintético, es:

```json
{"Protocol":"checkpoint_set_ack","ack":5001,"error_code":0,"group_id":1,"step":2,"reward_group_id":"Reward_UserCheckPoint_NewUser_Tutorial1st"}
```

Está en `checkpoint-reward-ack-group1-step2.json`. No se añaden `gold_point`, `diamond_point` ni `diamond_free_point` porque este grupo es de objetos. Sus valores exactos son (`checkpoint-reward-tutorial1st.tsv`):

| Secuencia | `Reward_Item_ID` | Cantidad |
|---:|---:|---:|
| 1 | 20001020 | 1 |
| 2 | 20001023 | 1 |
| 3 | 20001012 | 1 |
| 4 | 20001002 | 1 |
| 5 | 20001003 | 1 |

Este ACK pertenece al checkpoint de onboarding `1:2`, no al clear de ninguna fase ni al checkpoint `1:1`. Además, el campo hace que el cliente presente el grupo local; no demuestra por sí solo una entrega de inventario en el servidor.

Si se implementa esa entrega más adelante, el grant debe ser una operación durable a lo sumo una vez por cuenta y `reward_group_id`, persistida antes del ACK. Los reintentos siempre reciben ACK de checkpoint, pero no vuelven a insertar objetos. Para evitar también popups duplicados en replay, se omite `reward_group_id` después de la primera entrega confirmada; la recuperación de una notificación cuyo ACK se perdió requeriría una política aparte y no está determinada por el original.

## 6. Evaluación estática del soporte actual

| Requisito | Código actual | Resultado |
|---|---|---|
| Clear eleva la fase recibida | `server/src/rooms.rs:267-292`: `max(cleared_stage,stage)` sólo si `is_clear` | Correcto; no calcula `stage+1` |
| Inicio/replay `false` | `server/src/rooms.rs:285-291` | No baja clear ni toca checkpoints |
| Replay de clear antiguo | `server/src/rooms.rs:288-290` | `max` conserva el mayor |
| ACK genérico | `server/src/rooms.rs:295-322` | Copia PID, grupo y paso del request |
| Mapa completo | `server/src/rooms.rs:317-319`; `server/src/overprime.rs:359-390` | Conserva claves arbitrarias y devuelve todo el `BTreeMap` |
| Reconexión | `server/src/rooms.rs:173-194`; `server/src/overprime.rs:273-276` | Clave por `machine_id`, no por conexión |
| Disco | `server/src/rooms.rs:325-336,537-857` | Guarda antes de publicar y recarga el estado completo |
| Recompensa duplicada | `server/src/rooms.rs:320-322` | No emite recompensas; replay no reotorga |

No hay ninguna tabla `switch(stage)` en el servidor que deba ampliarse para 2, 3 o 4. Tampoco hay que añadir ACK nuevos para los clears.

### Laguna pre-clear y cambio mínimo posterior

`server/src/overprime.rs:348-361` calcula primero `cleared_stage`. Con skip-all desactivado, un progreso que todavía tiene `cleared_stage==0` cae en el brazo final y retorna antes de serializar checkpoints:

```rust
let cleared_stage = match progress {
    Some(progress) if skip => progress.cleared_stage.max(TUTORIAL_STATE_ALL_COMPLETE),
    Some(progress) if progress.cleared_stage > 0 => progress.cleared_stage,
    None if skip => TUTORIAL_STATE_ALL_COMPLETE,
    _ => return Ok(responses),
};
```

Por eso, después de aceptar `checkpoint_set(1,1)` pero antes del primer clear, el archivo y la memoria tienen el checkpoint mientras `lobby_response` omite `user_checkpoint`. La sonda lo observó dos veces (`probe-results.tsv:1,9`).

Cambio mínimo especificado para una fase posterior de implementación, sin alterar la lógica de skip-all:

```rust
Some(progress) if !progress.checkpoints.is_empty() => 0,
```

Ese brazo se añade antes de `_ => return Ok(responses)`. El filtro de checkpoints ya existente en `server/src/overprime.rs:359-361` entonces incluirá el mapa. Con ello, ese lobby devuelve `tutorial_state:0` y `user_checkpoint:{"1":1}` sin inventar un clear. Deben añadirse entonces las pruebas `checkpoint sin clear -> lobby0 + checkpoint`, reconexión y recarga durable del mismo estado. No se aplicó este cambio.

## 7. Pruebas ejecutadas

La sonda `room_service_probe.rs` incluye los módulos reales `json.rs`, `crypto.rs`, `rooms.rs` y `overprime.rs`, y expone el dispatcher privado mediante un wrapper dentro del mismo módulo. Se compiló con `rustc --edition=2024`; no usa cliente ni red. Los resultados están en `probe-results.tsv` y el estado durable final en `durable-final-state.json`. El ejecutable, el estado temporal y el directorio `server/target/tutorial-phases-probe` se retiraron después de la ejecución.

| Prueba pedida | Resultado |
|---|---|
| `clear1 → lobby1` | Pass; `tutorial_state=1`, checkpoint `1:1` |
| `clear2 → lobby2` | Pass; exactamente `2`, no `3` |
| `clear3 → lobby3` | Pass |
| `clear4 → estado completo` | Pass; `tutorial_state=4`; assets fijan máximo 4 |
| Replay de fase 1 con clear previo 4 | Pass; inicio `false`, checkpoint repetido y clear repetido conservan 4 |
| Checkpoints completos | Pass tras clear; mapa `1:2,2:1,3:1` íntegro |
| Reconexión con mismo `machine_id` | Pass; clear 4 y mapa completo |
| Recarga desde disco | Pass; clear 4 y mapa completo |
| Lobby entre checkpoint y primer clear | Observada la laguna: omite ambos campos de tutorial |

La secuencia para 2–4 no inyecta checkpoints, precisamente para probar que el soporte genérico no depende de inventar `group=stage`. Los checkpoints adicionales usan pares reales de `DT_User_CheckPoint` y prueban el handler genérico, no se atribuyen a fases 2/3.

Comprobaciones del crate:

- `cargo fmt -- --check`: correcto.
- `cargo test --offline`: correcto en todos los targets y doc-tests; hay 0 tests permanentes. Salida en `cargo-test.log`.
- La sonda específica de fases compiló y todas sus aserciones pasaron.

## 8. Evidencias y reproducción

Fuentes extraídas de la instalación local `pakchunk0-WindowsClient.pak`, sin descargas:

- `DT_TutorialPage`: fases, umbrales y recompensa declarada.
- `DT_User_CheckPoint`: grupos, pasos, secuencias y único `CompleteTutorial`.
- `DT_Reward`: grupos locales de recompensa.
- `OPTutorialManagerBP`: mapa `TutorialLevelName` por fase.
- `DT_Item_Outgame`: tipo del item `10000201`.

Los `.uasset`, `.uexp` y metadatos de extracción están en `assets/`. Los volcados completos están en `inspect/`; las tablas derivadas son `tutorial-page.tsv`, `checkpoint-group1.tsv`, `checkpoint-reward-tutorial1st.tsv`, `maps.tsv`, `transitions.tsv`, `protocol-phases.tsv`, `reward-scope.tsv` y `static-support.tsv`.

Scripts añadidos dentro de esta carpeta:

- `DumpDataTable.java`: parsea nombres, exportación, propiedades y todas las filas; verifica consumo exacto (`remaining_bytes=0`).
- `InspectPackageExports.java`: variante con stride de exportación explícito para el CDO del manager.
- `room_service_probe.rs`: sonda de handlers y persistencia.

Ghidra se usó con `OverprimeParallel` u `OverprimeQuick`, `-process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly`. Los logs `ghidra-*.log` documentan cada ejecución. Las funciones creadas desde `.pdata` fueron cambios en memoria descartados al cerrar; no se guardaron en los proyectos.

Artefactos nativos principales:

- `decompiled-flow/`: checkpoint, carga de escenas y recompensa local.
- `decompiled-rewards/`: cálculo del máximo de fases.
- `native-field-references.tsv` y `clear-call-references.tsv`.

## 9. Límites

1. No se ejecutaron cliente ni UI; no se afirma aceptación visual ni que una partida real haya terminado.
2. No hay capturas runtime originales de clears 2–4 ni de entrega de las 100 monedas. Las fases y transiciones se cierran con assets, descompilación y sondas de los handlers locales.
3. El otorgamiento original de saldo por fase y su posible actualización de inventario/perfil no son recuperables del protocolo saliente analizado. Los 100 quedan determinados como metadato exacto, no como saldo ya concedido.
4. El JSON con `reward_group_id` describe la rama nativa de presentación para el checkpoint de onboarding `1:2`; no es una recompensa de fase 2 ni una prueba de grant remoto original.
5. El replay probado conserva `cleared_stage` y no borra grupos de checkpoints. Un grupo repetido con un `step` distinto se trata como actualización del valor recibido; no se inventó una regla `max(step)` que el protocolo no demuestra.
6. La exportación auxiliar de un caller grande superó 900 s y no produjo archivos; se descartó. La independencia respecto al callback se apoya en las referencias directas verificadas de `clear-call-references.tsv`, no en esa exportación incompleta.
