# Guard nativo/UMG del botón `VS_AI`

## Resultado y candidato exacto

El botón actual es `Bind_BTN_Start` de `EntryMenuBottomBar`, clase derivada de `UOPLobbyMainBottomBarWidget`. La captura `1798397762461-0-127.0.0.1_49255-packets.jsonl` ya contiene el mapa VS_AI, la región `Local` y el héroe, pero no contiene `party_info` ni `mm_request`. El estado ausente es la inicialización/actualización autoritativa de `PartyInfo` y, especialmente, el evento nativo que refresca la barra inferior. El valor que `PartyInfo+0x28` tenía antes de esa ausencia no se leyó en runtime.

El candidato mínimo para una sesión local **sin party real** es una respuesta del protocolo nativo:

```json
{
  "Protocol": "oneway",
  "party_info": [],
  "party_guid": -1,
  "party_region": "Local"
}
```

Archivo listo para el orquestador: `candidato-party-info.json`. Parámetros y precondiciones: `candidate-parameters.tsv`.

Emisión recomendada: una vez después del `lobby_response` existente en una sesión nueva. Para comprobar el refresco sobre una pantalla VS_AI ya abierta, el mismo push ejerce la ruta de evento en vivo. No debe enviarse como sustituto de una party real: si el backend tiene miembros, master, readiness o waiting reales, debe enviar esa `party_info` real y conservar sus guards.

La habilitación queda demostrada en la ruta nativa/UMG: el parser acepta esta forma, `-1` es el centinela nativo de ausencia de party, el parser publica evento de party y `OnPartyClientDataEventFired` tiene una rama explícita que restablece `ButtonState=0`, emite el evento booleano asociado con `0` y llama `Show_LobbyPlayButton`. No se ejecutó la UI gráfica; la observación visual y el click manual quedan como validación del orquestador.

No hay bytes de parche candidatos ni cambios de producción. La corrección propuesta usa la respuesta nativa y su ruta existente, no un click forzado, bots, IDs inventados ni `join_game_mode_noserver`.

## 1. Evidencia de la sesión

En `captures/front/1798397762461-0-127.0.0.1_49255-packets.jsonl`:

- línea 7: `lobby_response` con `LV_Agolith_P`, `use:true`, `lock:false`, `numplayers:[5]`, `match_type:3`, región `Local` y `tutorial_state:4`;
- líneas 4-5: inventario con héroe `1002` y skin `1002001`;
- líneas 12-18: configuración de región `Local` aceptada;
- no hay `party_info`, `pt_ready_list`, `mm_is_searching`, `mm_request` ni `mm_matched`.

Al cierre se revisó de nuevo el crecimiento de la captura: las líneas 40-87 sólo añaden `heartbeat`; no cambia la ausencia de party ni de request.

La plantilla activa real es `server/responses-auto-join/lobby_request.json`; ya contiene la entrada VS_AI. El gate de mapas descrito por `agent-bots/INFORME.md` está resuelto en los datos, pero la ausencia de `mm_request` sigue siendo consistente con un botón que no permite el click.

`mm_matched` no puede solucionar este estado inicial: pertenece a la fase posterior a `mm_request` y habilita aceptación de matchmaking, no el botón inicial.

## 2. UMG exacto

### 2.1 `EntryMenuBottomBar`

Asset: `/Game/UI/Lobby/Slot/EntryMenuBottomBar`, extraído de:

- `Overprime/Content/UI/Lobby/Slot/EntryMenuBottomBar.uasset`, encoded offset `3979160`, 67109 bytes, SHA-256 `2612cd865e09faa11d8904e834caa4e578dd40e3f1c7fcb4febf8d6f9ad776a9`;
- `Overprime/Content/UI/Lobby/Slot/EntryMenuBottomBar.uexp`, encoded offset `3979188`, 138541 bytes, SHA-256 `f14294bea9824a6a6f9a67fa88fd4f2dcaa633efcf548ec4523a3a9c44c3e0e4`.

El índice y el directorio del pak validaron sus SHA-1. El paquete tiene 723 nombres, 263 imports y 295 exports; `Bind_BTN_Start` es el export zero-based 284 y usa `TextButton_Big_C` (`inspect/EntryMenuBottomBar/exports.tsv:286`).

Elementos relevantes:

- `Bind_BTN_Start`: botón real de inicio;
- `Bind_CanvasPannel_PlayButton`: visibilidad del contenedor;
- `Show_LobbyPlayButton_BP(InIsShow, InIsEnabled)`: export 24, EntryPoint lógico `1881/0x759`;
- `SetSwitchEnableState(is enabled state, is hitable)`: export 23, EntryPoint `2384/0x950`;
- `UpdateDisableStatus`: export 32 con script propio, no simple thunk.

Los EntryPoints y tamaños están en `umg-entrypoints.tsv`.

### 2.2 Guard UMG de deshabilitación

El script propio de `UpdateDisableStatus` se consumió exactamente: `448/448` bytes almacenados y `328/328` lógicos. Su política, en `update-disable-instructions.tsv`, es:

```text
HasParty = OP_PartyClientData.HasParty()
si HasParty:
    si MainLobbyComponent.GetNextLobbyFlowType() == ELFT_Home(1):
        Bind_BTN_CancelReady.SetButtonState(3)
        Bind_BTN_Start.SetButtonState(3)
        Bind_BTN_Start.OnButtonStateDisabled_BPNE(true)
```

`HasParty` no cuenta jugadores: su thunk `0x141ba48d0` compara directamente `PartyInfo+0x28 != -1`. Por tanto `party_guid=-1` evita esta escritura de estado `3` mediante la política nativa, sin alterar el guard para una party real.

`Show_LobbyPlayButton_BP`, cuando `InIsShow=true`, llama `UpdateDisableStatus` y después `SetSwitchEnableState(InIsEnabled, ...)`. Visibilidad y enabled son parámetros separados; el candidato debe producir ambos `true`, no limitarse a hacer visible el contenedor.

### 2.3 Subflujo VS_AI

`Play_SubFlow_Fake_AI_2` hereda `OPLobbyPlayFlowWidget_Normal` y contiene cinco slots visuales de party. Su Ubergraph completo sólo ejecuta:

```text
Party_Lobby.UpdatePartyMemberInfo()
```

Se consumieron `62/62` bytes almacenados y `50/50` lógicos (`fake-ai-ubergraph-instructions.tsv`). No contiene `SetIsEnabled`, comparación de número de ocupantes, `IsBot`, `BotHeroId` ni llamada de inicio. Los cinco slots no son una exigencia de cinco humanos para el botón.

## 3. Guards nativos

### 3.1 `CanShowPlayButton`

Cadena reflejada:

```text
UFunction getter 0x141b80400
exec thunk      0x141b82980
implementación  0x141a06350
```

Para la pantalla Jugar, el widget principal debe estar en `ELobbyFlowType::ELFT_Play=2`; el subflujo FakeAI cuelga de `LobbyMainFlow`. La función también contempla CustomMatch, Training y Tutorial, y comprueba el contador de penalización de perfil en `+0x268`.

La parte relevante es:

```text
enabled = valor_solicitado && penalty < 1 && flujo_principal_permitido

si PartyInfo+0x28 == -1:
    return enabled

si el usuario local es PartyMaster:
    enabled &= !IsSearchingMatchOrStarting
    readiness = todos los miembros no master tienen ready(+0x4d)
    si subflujo Ranked(15):
        readiness &= CanDuoPlayForRank(...)
    Bind_BTN_Start recibe ButtonState 0 si readiness, 3 si no
    se llama 0x141b14180 con !readiness y button+0x301=readiness
si el usuario es miembro no master:
    se aplica la política ready/cancel-ready de su propio miembro
```

`IsPartyMaster` está en `0x1414ee360`: exige party y compara la identidad local con el miembro en `PartyMasterIndex`. El chequeo de readiness de no masters está en el leaf `0x1414ed100`; sus bytes inician `AL=1`, recorren miembros de `0x80` bytes, excluyen `+0x4f` (master) y hacen `AND` con `+0x4d` (ready). El master no necesita marcarse ready para esta comprobación.

La rama del dúo sólo aparece para el subflujo Ranked `15`; VS_AI/FakeAI es `16`. No hay una comprobación de dúo o de cinco jugadores para VS_AI.

### 3.2 Waiting, búsqueda y región

- `0x1414d42e0`: si hay party y el usuario es master, cualquier `is_waiting` en `+0x4e` produce `MatchMaking_CantPlay_HasWaitingMember` y bloquea. Sin miembros devuelve `1`.
- `0x1414ee2e0`: comprueba `MatchMakingQueueInfo.IsSearchingMatch(+0x28)` e `IsStarting(+0x2a)`. Una búsqueda/inicio real sigue bloqueando el estado normal.
- La región se conserva para el request; no hay un requisito de matchmaking remoto en la rama `party_guid==-1` del refresco.

El candidato no escribe estos flags ni elimina ninguna de estas comprobaciones.

### 3.3 Setter y `CanRequestMatchmaking`

`SetDisabled_LobbyPlayButton` sigue esta cadena:

```text
getter 0x141b80a50
thunk  0x141b83c60
cuerpo 0x141a2fae0
```

Los bytes del cuerpo leen `this+0x2c0` (`Bind_BTN_Start`), escriben el booleano en `button+0x7df` y terminan con salto a `0x141b04180`. No se propone modificar ni invocar este setter.

`CanRequestMatchmaking` tiene thunk `0x141262d50` y cuerpo leaf `0x14125f900`. Sus bytes demuestran exactamente:

```c
return *(void **)(this + 0xb0) != 0 &&
       *(uint8_t *)(*(uint64_t *)(this + 0xb0) + 0x38) == 0;
```

El nombre reflejado del byte `+0x38` no se recuperó. Este predicado no contiene party, bots, mapa ni número de jugadores, y no es el cuerpo de `CanShowPlayButton`. Permanece intacto como guard separado.

## 4. Por qué el push refresca el botón

El parser `0x14150d5d0` reconoce la clave raíz `party_info` y procesa:

- `party_info` como array;
- `party_guid:number` hacia `PartyInfo+0x28`;
- `party_region:string` hacia `PartyInfo+0x30`;
- cada miembro en registros de `0x80` bytes.

Después publica por el delegado de party el evento `0`, y puede publicar también `5` según la actualización de invitaciones. `Protocol:"oneway"` es la etiqueta nativa de mensajes no solicitados; el receptor también distribuye los parsers por claves raíz. La combinación exacta del candidato se derivó del parser, no de una captura del servidor original.

Cadena del refresco:

```text
0x14150d5d0(party_info=[], party_guid=-1)
  -> PartyInfo+0x28 = -1, PartyMember.Count = 0
  -> evento party 0
  -> thunk OnPartyClientDataEventFired 0x141b83690
  -> implementación 0x141a25e20
```

`0x141a25e20` acepta los eventos `0,1,2,5`. En su rama `PartyInfo+0x28 == -1`, líneas 31-48 del archivo decompilado:

1. calcula `CanShowPlayButton`;
2. llama `0x141b14180(button, 0)`, el mismo evento booleano que recibe `1` en la rama deshabilitada;
3. fija `ButtonState=0`;
4. escribe `Bind_BTN_Start+0x301=1`;
5. actualiza el contenedor;
6. llama `Show_LobbyPlayButton(this, canShow, 1)`.

Con `Play=2`, penalización cero y matchmaking inactivo, `canShow=true`. En UMG, `HasParty=false` impide que `UpdateDisableStatus` restaure el estado `3`. Ésta es la habilitación demostrada a nivel de código nativo/UMG.

## 5. Datos de party y conservación de guards

Un miembro no vacío usa estos campos del parser:

- strings: `user_id`, `user_name`, `user_profile_img`, `idp`, `idp_id`, `idp_nickname`;
- numbers: `avatar_id`, `tier`, `honor_point`;
- boolean: `ready`;
- marcadores por presencia: `is_p_master` e `is_waiting`.

Offsets escritos en el registro nativo:

- `+0x4d`: `ready`;
- `+0x4e`: `is_waiting`;
- `+0x4f`: `is_p_master`.

El candidato no necesita ninguno de esos miembros: el array vacío y el centinela `-1` representan la política local sin party. No se propuso una party ficticia de un jugador porque exigiría identidad y un GUID sin necesidad.

Si existe una party real, el orquestador debe conservarla:

- miembros no master sin `ready` siguen deshabilitando;
- `is_waiting` sigue bloqueando al master;
- un miembro no master mantiene la política ready/cancel-ready;
- ranked conserva su guard de dúo;
- `GetNextLobbyFlowType()==Home` conserva la deshabilitación UMG durante esa transición.

## 6. Habilitación frente a inicio de request

El candidato cubre habilitación/refresco. Después de un click manual real, la ruta nativa ya identificada es:

```text
0x141a019e0
  -> 0x1414ebb60
  -> 0x1414e0510 / 0x1414dbac0 (admisión de mapa)
  -> 0x1414fb5c0 (serializa/envía mm_request)
```

Con la plantilla activa, el marcador esperado es:

```text
mm_request matchingType="3" map="LV_Agolith_P" num_players=5
mm_request_extend_region
```

`numplayers:[5]` es una condición de admisión del mapa para serializar el request, no una exigencia de cinco miembros en party ni de cinco bots. No se encontró lectura de bot catalog, `IsBot`, `BotHeroId`, roster o conteo mínimo de jugadores en el camino de habilitación del botón.

La emisión de `mm_request` sería evidencia de inicio de la ruta. No prueba `mm_matched`, aceptación, travel, spawn ni partida con bots; esas fases permanecen bajo los informes de matchmaking ya existentes.

## 7. Integración y validación para el orquestador

Secuencia mínima en una sesión local sin party:

```text
C->S lobby_request
S->C lobby_response (plantilla actual, sin cambios)
S->C {"Protocol":"oneway","party_info":[],"party_guid":-1,"party_region":"Local"}
[usuario entra en Jugar > Batalla contra la IA]
[botón habilitado por la ruta nativa]
[click manual]
C->S mm_request ...
```

Validación solicitada:

1. confirmar en captura el push exacto posterior a `lobby_response`;
2. observar que el botón pasa a enabled, sin automatizar el click;
3. pulsar manualmente y comprobar `mm_request` tipo 3 y `mm_request_extend_region`;
4. mantener separadas las conclusiones de habilitación, request y travel.

Si el botón siguiera deshabilitado después del push, los estados runtime concretos a inspeccionar son `PartyInfo+0x28`, el flujo principal usado por `0x141a06350` (`+0x301`), penalización `+0x268`, `MatchMakingQueueInfo+0x28/+0x2a` y el byte `[[this+0xb0]+0x38]` de `CanRequestMatchmaking`. No corresponde añadir flags de lobby a ciegas.

## 8. Verificación y límites

- Ghidra: todas las pasadas usadas se ejecutaron sobre `OverprimeParallel`, `-noanalysis -readOnly`; los `summary.tsv` dirigidos terminan `ok`. Los leafs sin `.pdata` (`0x14125f900`, `0x141a2fae0`, `0x1414ed100`, `0x1414ecd80`) se verificaron con bytes del PE original SHA-256 `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4`.
- Assets: hashes de índice/directorio del pak y hashes individuales registrados en `assets/pak-extract-*.tsv`.
- Bytecode: Ubergraph principal `13957/13957` almacenados y `10477/10477` lógicos; `UpdateDisableStatus` `448/448` y `328/328`; FakeAI `62/62` y `50/50`.
- Sonda offline: `probe-results.tsv`, `13/13 pass`. Usó el `server/src/json.rs` real, la plantilla activa y modelos de los guards recuperados. Incluye controles negativos para no-master sin ready, miembro waiting, transición Home y mapas vacíos.
- Las sondas y binarios temporales se retiraron de `server/target`. No se crearon tests permanentes.
- No se descargó contenido, no se ejecutó UI, no se editaron plantillas de producción, servidor, cliente ni ejecutables.

Limitación concreta: la habilitación está probada por la cadena nativa/UMG y por evaluación offline, pero no se observó gráficamente en esta tarea. Tampoco se afirma emisión real de `mm_request`, travel ni partida funcional; esos pasos requieren la validación en vivo indicada.

## 9. Archivos principales

- `candidato-party-info.json`: respuesta exacta candidata.
- `candidate-parameters.tsv`: parámetros, emisión, precondiciones y resultados esperados.
- `guards.tsv`: matriz de guards y comportamiento VS_AI.
- `evidence-map.tsv`: índice de evidencia y límites.
- `probe-results.tsv`: resultados de la sonda offline.
- `umg-entrypoints.tsv`, `*-properties.tsv`, `*-instructions.tsv`: serialización y bytecode UMG.
- `decompiled-*/`, `ghidra-*.log`, `*-references.tsv`, `*-bytes.tsv`: evidencia nativa dirigida.
- `assets/`, `inspect/`: assets extraídos y metadatos de paquetes.
