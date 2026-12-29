# Entrega de recompensas: fases 1–4 y onboarding 1:2

## Conclusión

- **Onboarding:** el protocolo existente `checkpoint_set` / `checkpoint_set_ack` basta. El request tiene `pid`; el ACK debe usar `ack=request.pid`. Para el paso `group_id=1, step=2`, `reward_group_id="Reward_UserCheckPoint_NewUser_Tutorial1st"` activa la rama de recompensa. Esa cadena hace que el cliente lea `DT_Reward` para el popup, pero **no inserta los cinco héroes por sí sola**. El mismo ACK puede llevar `hero_info`; el parser nativo lo procesa antes de construir el popup. Hay una candidata completa en `candidate-onboarding-ack.json`.
- **Fases 1–4:** `tutorial_state_set` es fire-and-forget, sin `pid`, callback ni ACK. Tampoco existe una fila `DT_Reward` con `Reward_Item_ID=10000201` y cantidad `100`. Una respuesta `lobby_response` sin `ack`, normalmente tras el siguiente `lobby_request`, ya pasa por el parser general y puede sincronizar el saldo absoluto y el inventario. **No hace falta crear otro protocolo para una implementación compatible.** Si el servidor oficial concedía esas recompensas, la modificación durable tenía que producirse fuera del cliente; su payload y momento exacto no están capturados.
- **Saldo:** `gold_point`, `diamond_point` y `diamond_free_point` son valores absolutos, no deltas. Los tres setters terminan en `MOV [RCX+offset],EDX`. Enviar `100` como `gold_point` fijaría el saldo a 100; no significa “sumar 100”.
- **Replay:** el cliente deduplica héroes por `HeroID` y vuelve a escribir el mismo saldo absoluto sin acumular. El popup de `reward_group_id` no tiene deduplicación nativa y `pid` sólo correlaciona un callback. El servidor debe persistir grants independientes por fase y por onboarding, como máximo una vez por cuenta.
- **Cierre oficial pendiente:** no hay captura de una recompensa original que decida si el servidor usaba `hero_info` en el ACK, una sincronización posterior, o ambas. Para las fases tampoco hay saldo inicial/final oficial. No se ha emitido un JSON concreto de fase ni se han inventado timestamps o saldos.

## 1. Recepción, ACK y notificaciones

`FUN_141a61cf0` separa dos rutas (`analysis-lobby-data/agent-inventory/decompiled-envelope/141a61cf0.c`):

1. Si existe `ack`, lo lee como número, busca ese identificador en la tabla de callbacks y ejecuta el callback (`:173-224`). Después llama a `FUN_141a705b0` para eliminar la correlación (`:223-224`).
2. Si no existe `ack`, ejecuta `FUN_141a62790` (`:205-206`). Ese handler llama, entre otros, a `FUN_14155fd20` y a `FUN_141506ac0(...,1)` (`analysis-scan/decompiled-receive/141a62790.c:241-267`). Por eso `lobby_response` puede transportar economía sin correlación `pid`.

Los mensajes relevantes quedan así:

| Flujo | Request saliente | Respuesta/notificación nativa |
|---|---|---|
| Clear de cualquier fase | `tutorial_state_set {stage,is_clear:true}` mediante `FUN_14145c1c0` | Ningún ACK; envío simple `FUN_141a71cf0` |
| Onboarding | `checkpoint_set {group_id,step,pid}` mediante `FUN_1415569e0` | `checkpoint_set_ack` con `ack=pid`; callback `FUN_141526bb0` |
| Recuperar economía | `lobby_inven_info {pid}` mediante `FUN_1414f9910` | Respuesta con `ack=pid`, `s_result:true` y contenido opcional |
| Volver al lobby | `lobby_request`, sin `pid` | `lobby_response`, sin `ack`; pasa por el parser general |
| Exceso de objetos | No ligado al tutorial | `exceed_quantity_reward_not`; sólo popup de `reward_item` |

La captura local confirma el orden real del cliente para el primer onboarding (`captures/front/1798358583036-0-127.0.0.1_62730-packets.jsonl:26-30`):

```text
checkpoint_set(1,1,pid=214120912)
checkpoint_set_ack(ack=214120912)
checkpoint_set(1,2,pid=38196968)
checkpoint_set_ack(ack=38196968)
tutorial_state_set(stage=1,is_clear=true)
```

Por tanto, el checkpoint de recompensa `1:2` puede ocurrir **antes** del clear. No debe esperar a `cleared_stage>=1` ni reemplazarse por un grant genérico de fase 1.

## 2. Onboarding: qué entrega cada campo

### 2.1 Callback y parser

`FUN_1415569e0` serializa `group_id` y `step`, registra `FUN_141526bb0` y usa `FUN_141a716b0`, que genera `pid` (`analysis-lobby-data/agent-tutorial-noserver/completion/decompiled-checkpoint/1415569e0.c:29-86`).

El desensamblado de `FUN_141526bb0` demuestra:

- `0x141526bbf`: llama a `FUN_14155fd20` con el JSON del ACK.
- `0x141526bd8`: si el contexto de tutorial está activo, continúa en `FUN_14183ff90`.

Fuente: `analysis-lobby-data/agent-tutorial-noserver/completion/callback-141526bb0.tsv:4-18`.

Dentro de la rama `checkpoint_set_ack`:

- Lee `reward_group_id`, los tres saldos, `error_code`, `group_id` y `step` (`analysis-scan/decompiled-lobby-full/14155fd20.c:5984-6124`).
- Con `error_code==0`, inserta o actualiza `group_id -> step` (`:6126-6145`).
- Si `reward_group_id` no está vacío, entra en la rama de recompensa (`:6146`). En `0x1415680a0` llama a `FUN_141506ac0(...,0)` con el mismo JSON (`:6167-6169`; referencia exacta en `native-references.tsv:58`). Esta llamada está condicionada además por la disponibilidad del manager y del widget de onboarding (`:6146-6165`), por lo que la candidata de un paquete corresponde al contexto normal de esa UI.
- En `0x141568156` llama a `FUN_1414ab840` para resolver el grupo local (`:6182-6201`; `native-references.tsv:59`). Después configura el widget y lo muestra (`:6201-6350`).

`FUN_141506ac0` procesa `hero_info`, skins, emblemas, emociones, recompensas diarias, exceso y monedas (`analysis-lobby-data/agent-tutorial-noserver/completion/skip-all/ghidra/decompiled/141506ac0.c:121-131`). En esta llamada `param_3=0`, por lo que **no hace falta `s_result` en el ACK de checkpoint**.

### 2.2 `DT_Reward` presenta; `hero_info` sincroniza posesión

`FUN_1414ab840` obtiene filas `FRewardTableRow`, filtra por `Group_ID` y copia `Reward_Item_ID`, `Reward_Item_Amount` y `Seq` a estructuras de presentación (`analysis-lobby-data/agent-tutorial-noserver/phases/decompiled-flow/1414ab840.c:57-117,163-194`). No llama a `FUN_1414d37e0`, no escribe `hero_info` y no toca los saldos.

Las cinco filas, verificadas también contra `DT_Item_Outgame`, son:

| Seq | `Reward_Item_ID` | Cantidad | Tipo | `HeroID` |
|---:|---:|---:|---|---:|
| 1 | 20001020 | 1 | Hero | 1020 |
| 2 | 20001023 | 1 | Hero | 1023 |
| 3 | 20001012 | 1 | Hero | 1012 |
| 4 | 20001002 | 1 | Hero | 1002 |
| 5 | 20001003 | 1 | Hero | 1003 |

Fuente derivada: `onboarding-reward.tsv`. Los nombres de icono corresponden a Fengmao, Khaimera, Gideon, Twin y Muriel, pero la entrega usa los IDs, no esos nombres.

`FUN_141513ec0` exige al menos cuatro posiciones por entrada de `hero_info`; lee las tres primeras como enteros y llama a `FUN_1414d37e0` (`analysis-lobby-data/agent-inventory/decompiled-parsers/141513ec0.c:164-223,386-417`). Éste:

- busca el primer entero como clave;
- actualiza los otros dos si el héroe ya existe;
- añade el héroe y lo marca como nuevo si no existe (`analysis-lobby-data/agent-inventory/decompiled-envelope/1414d37e0.c:15-45`).

La compra nativa de un héroe crea `[HeroID,0,0]` antes del mismo almacenador (`analysis-lobby-data/agent-hero-catalog/decompiled-pe-accessors/141513010.c:534-554`). La cuarta posición se lee por la exigencia de longitud, pero no se conserva en el triplete. El cuarto cero de la candidata es una elección local de alta nueva; no se afirma que sea un timestamp oficial.

### 2.3 Candidata concreta

`candidate-onboarding-ack.json` combina:

- `ack=38196968`, tomado del request real en la captura, no una constante para futuras conexiones;
- `error_code=0`, `group_id=1`, `step=2`;
- el grupo exacto de `DT_User_CheckPoint`;
- cinco entradas `[HeroID,0,0,0]` en el orden de `DT_Reward`.

Es una **candidata local parser-compatible para altas nuevas**, no una respuesta oficial capturada. En otro request debe sustituirse `ack` por su `pid`. Para un héroe ya poseído deben conservarse sus enteros opacos en vez de sobrescribirlos con ceros.

También es compatible enviar el ACK con `reward_group_id` para el popup y sincronizar `hero_info` en un paquete sin `ack` (`lobby_response`) o en la siguiente respuesta `lobby_inven_info`. El parser admite ambas separaciones; la evidencia no decide cuál usaba el servidor oficial.

No se necesitan `gold_point`, `diamond_point`, `diamond_free_point`, `s_result` ni `reward_info` para este grupo de héroes. `reward_info` en `0x144b82090` se usa como nombre de binding de UI en `FUN_141d7df70`, no como getter de un campo JSON (`analysis-scan/decompiled-lobby-full/14155fd20.c:6230-6235`).

## 3. Recompensa por fase

Las cuatro filas PC declaran lo mismo (`per-stage-metadata.tsv`):

| Fase | Fila | `Reward_Item` | `RewardValue` | Tipo/subtipo |
|---:|---:|---:|---:|---|
| 1 | 101 | 10000201 | 100 | Currency / 201 |
| 2 | 102 | 10000201 | 100 | Currency / 201 |
| 3 | 103 | 10000201 | 100 | Currency / 201 |
| 4 | 104 | 10000201 | 100 | Currency / 201 |

`DT_Item_Outgame` asocia 10000201 al icono Renar. El parser de assets recorrió las 280 filas de `DT_Reward` y encontró **cero** filas con item 10000201 y cantidad 100; el único grupo cuyo nombre contiene `Tutorial` es el grupo de cinco héroes (`asset-verification.tsv:6-8`). Así, no hay un `reward_group_id` de fase que pueda derivarse legítimamente.

El último límite nativo del clear es concreto:

- `FUN_14183ff90` contiene llamadas a `FUN_14145c1c0` en `0x141840174` y `0x1418403fc` (`analysis-lobby-data/agent-tutorial-noserver/phases/clear-call-references.tsv:13-14`).
- `FUN_14145c1c0` escribe `stage`, `is_clear` y termina en `FUN_141a71cf0` (`analysis-scan/decompiled-outgoing/14145c1c0.c:16-46`).
- No registra callback, no añade `pid`, no consulta `Reward_Item` y no modifica saldo.

Después, el parser sin `ack` sí acepta una sincronización de esta forma abstracta:

```text
Protocol = lobby_response
lobby_response = 0
user_options.tutorial_state = <mayor clear persistido>
user_checkpoint = <mapa completo de la cuenta>
gold_point = G
```

`G` debe ser el **saldo absoluto persistido después del grant**, no el número 100 ni un valor inicial supuesto. Esta forma no se ha guardado como JSON concreto porque `G` no está determinado. La sincronización puede diferirse al `lobby_request` posterior; una notificación sin `ack` también llega al mismo parser, pero no se afirma que el servidor oficial la emitiera inmediatamente.

La correspondencia de `gold_point` con el contador nativo `GetGoldAmount` está demostrada abajo. La asociación Renar/Gold hace que sea el campo coherente para una política local de esas recompensas. No se localizó una conversión nativa directa `ItemTypeID=201 -> gold_point`; esa última asociación de entrega oficial queda sin demostrar y no se presenta como un hecho de servidor.

**Resultado de ruta:** `lobby_response` y, para recuperación, `lobby_inven_info` bastan para una entrega compatible. `match_reward`, correo, daily login, attendance o battle pass no aportan una vinculación adicional demostrada con estas cuatro filas.

## 4. Campos de saldo e inventario

Los nombres Blueprint de los getters están registrados en `analysis-lobby-data/agent-hero-catalog/helper-function-pairs.tsv:6-15`. Sus implementaciones y los setters cierran la correspondencia:

| Campo JSON | Setter y escritura | Campo nativo | Getter registrado |
|---|---|---:|---|
| `diamond_point` | `0x141556df0`: `MOV [RCX+0xa8],EDX; RET` | `+0xa8` | `GetDiamondAmount` → `FUN_1414dbdf0` |
| `diamond_free_point` | `0x1413d9cb0`: `MOV [RCX+0xac],EDX; RET` | `+0xac` | `GetDiamondFreeAmount` → `FUN_1414dbe20` |
| `gold_point` | `0x1413d99b0`: `MOV [RCX+0xb0],EDX; RET` | `+0xb0` | `GetGoldAmount` → `FUN_1414dc2f0` |

Fuentes: `setter-diamond-141556df0.tsv:2-3`, `setter-diamond-free-1413d9cb0.tsv:2-3`, `setter-gold-1413d99b0.tsv:2-3` y `decompiled-currency-accessors/`. `GetTotalDiamondAmount` devuelve `+0xa8 + +0xac` (`decompiled-currency-accessors/1414e89b0.c:11-16`), confirmación adicional de los dos campos Diamond.

Los lectores de `FUN_1415118d0` comprueban la presencia de cada campo y llaman al setter correspondiente (`analysis-lobby-data/agent-inventory/decompiled-parsers/1415118d0.c:77-163,165-250,252-338`). Son asignaciones absolutas de `int32`; no hay suma oculta en el cliente.

Inventario relevante:

- `hero_info`: alta/actualización incremental por `HeroID`.
- `skin_info`, `emblem_info`, `emotion_info`: listas separadas procesadas por el mismo parser.
- No aparece una lista general de `DT_Reward` que el cliente convierta automáticamente en posesión.

`exceed_quantity_reward_not` lee `reward_item[].item_id/item_count` y crea `Popup_ExceedItemRewardWidget` (`analysis-lobby-data/agent-inventory/decompiled-parsers/1415187a0.c:46-53,113-127,174-210,237-273`). No demuestra conversión de héroes repetidos ni reembolso. La política para duplicados previos o `MaxAmount` queda sin determinar.

`match_reward` es un campo de perfil parseado por `FUN_1414679b0`: limpia una lista y almacena entradas numéricas de exactamente tres posiciones (`decompiled-targeted/1414679b0.c:539-698`). No llama a los setters de moneda ni al alta de héroes. No basta por sí solo como entrega efectiva y no hay evidencia que lo vincule al tutorial.

## 5. Replay e idempotencia

### Comportamiento nativo demostrado

- Repetir el mismo `gold_point=G` escribe dos veces el mismo valor; no suma dos veces.
- Repetir una entrada `hero_info` con el mismo `HeroID` actualiza el triplete; no duplica la posesión.
- Repetir un ACK con `reward_group_id` no consulta un flag de “grant ya realizado”. La actualización del checkpoint ocurre antes y no condiciona la rama a que el paso cambie; el popup puede repetirse.
- `pid` se consume tras el callback. Un request nuevo con el mismo grupo/paso y otro `pid` vuelve a despachar. No hay `transaction_id`, `reward_id` ni timestamp de idempotencia en esta rama.

La matriz completa está en `replay-policy.tsv`.

### Política local posible, no comportamiento oficial recuperado

1. En `tutorial_state_set(N,true)`, mantener `cleared_stage=max(cleared_stage,N)` y un conjunto durable de fases ya recompensadas. Para cada fase 1–4, aplicar el grant de 100 y marcar esa fase en la misma transición. Los replays devuelven el saldo persistido y no vuelven a sumar.
2. En `checkpoint_set(1,2)`, usar una clave durable independiente para el grupo `Reward_UserCheckPoint_NewUser_Tutorial1st`. Insertar los cinco héroes y marcar el grant antes del ACK. Todo reintento recibe ACK de checkpoint; ninguno repite el alta económica.
3. No reutilizar el ledger de fase 1 para onboarding: el orden capturado permite `1:2` antes del clear.
4. Para suprimir popups repetidos puede omitirse `reward_group_id` después del primer grant. Esto es una política local de presentación. Si se incluye otra vez, el cliente puede volver a mostrarlo aunque el servidor no reotorgue nada.
5. Conservar los campos opacos de héroes existentes. No se propone una compensación por duplicados ni una regla de overflow porque el original no la demuestra.

## 6. `DT_Reward`: tablas y callbacks localizados

- Nombre de struct `FRewardTableRow`: `0x144b7ba28`.
- Nombre `DT_Reward`: `0x144b7bb00`.
- Referencias nativas: `0x1414a5017`, `0x1414a6c4d`, `0x1414a78cc` y `0x1414ab8d4` (`native-references.tsv:2-9`).
- Lector de grupos: `FUN_1414ab840` (`0x1414ab840`).
- Último call site de resolución en el ACK: `0x141568156 -> FUN_1414ab840`.
- Grupo necesario para onboarding: únicamente `Reward_UserCheckPoint_NewUser_Tutorial1st`, filas 32–36 de la tabla.
- Grupo necesario para fases: ninguno localizado; en particular no existe una fila 10000201/100.

Assets necesarios y su función:

| Asset | Uso |
|---|---|
| `DT_TutorialPage` | Declara item/cantidad mostrados por fase |
| `DT_User_CheckPoint` | Relaciona `group=1,step=2` con el grupo de recompensa |
| `DT_Reward` | Lista los cinco items de onboarding para presentación |
| `DT_Item_Outgame` | Resuelve Currency/201 y los cinco items como Hero/HeroID |

La exportación amplia del manager no produjo C: el último rango pendiente quedó en `0x1414a4e00–0x1414a5487`, solicitado por la referencia `0x1414a5017` (`ghidra-reward-table-manager.log:41-45`). Las referencias y el lector independiente `FUN_1414ab840` sí están exportados y bastan para las conclusiones anteriores.

## 7. Verificación y reproducción

- Ghidra: proyecto `OverprimeScan`, `ParagonClient-Win64-Shipping.exe`, siempre con `-noanalysis -readOnly`. Los cambios temporales de funciones se descartaron al cerrar. Logs `ghidra-*.log` en este directorio.
- `decompiled-targeted/`: wrappers de getters y parser de `match_reward`, todos `ok`.
- `decompiled-currency-accessors/`: cuatro getters, todos `ok`; setters verificados por desensamblado exacto.
- `derive-assets-and-candidate.js` usa sólo módulos estándar de Node. Comprueba consumo completo de los exports TSV, las cuatro fases, los cinco héroes, la ausencia del grupo de 100 y toma el `pid` del request capturado. También genera hashes de las fuentes en `source-hashes.tsv`.
- Ejecución: `node --check .../derive-assets-and-candidate.js` correcta; ejecución del derivador: `OK: 4 fases, 5 héroes, pid=38196968` y `OK: DT_Reward no contiene una fila 10000201/100; no se emitió ningún saldo concreto`.
- `candidate-onboarding-ack.json` se validó como JSON y se regenera desde los assets y la captura; su aceptación se apoya en el parser nativo, no en una ejecución de UI.
- No se modificó producción ni `analysis-lobby-data/agent-tutorial-noserver/phases/INFORME.md`; no se lanzó UI, no se descargó contenido, no se crearon tests permanentes ni sondas en `server/target`.

### Límites restantes

1. No hay respuesta de recompensa del servidor oficial ni saldos originales en las capturas examinadas.
2. La elección oficial entre economía en el ACK y sincronización posterior queda abierta; ambas son compatibles con el parser.
3. La conversión directa `ItemTypeID=201 -> gold_point` no se localizó. Se mantiene separada la asociación local Renar/Gold del comportamiento oficial demostrado.
4. No se ejecutó el cliente/UI y no se afirma aceptación visual ni persistencia real de producción.
5. La política de duplicados previos, compensación y límites de saldo sigue indeterminada.
