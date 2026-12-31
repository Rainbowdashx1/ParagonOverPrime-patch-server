# Arquitectura del servidor, Custom standalone y parche cliente

Rutas relativas a `C:/Users/Pablo/overprime-revival`. Corte activo 2026-12-31: servidor `16463d8b…`, release `e4594761…`, cliente `a4f258a5…`, lobby `77224115…`. **VSIA funciona mediante una adaptación al host Custom5 nativo, validada visualmente en partida y combate.** `mm_request` prepara `gameWaitRoom` antes de `mm_matched`; `mm_accept` reutiliza exactamente esa sala5v5 y después se envía `mm_server_full` como mensaje independiente para limpiar el estado de búsqueda. `custom_ls_info` devuelve `result:0` cuando no hay membresía y conserva salas existentes. OFF mantiene el dedicado anterior y `matches.json` permanece en `0c491cc1…`. El servidor Unreal dedicado original no se presenta como completado. Evidencia final: `analysis-deployments/lote-vs-ai-prepared-room/`, `lote-vs-ai-clear-after-start/` y `lote-custom-info-no-room/`. El resto del documento conserva los cortes de cada investigación.

## 1. Procesos y configuración activa

| Servicio | Modo | Endpoint | Función |
|---|---|---|---|
| CDN | `http` | `127.0.0.1:18080` | Configuración local y archivos `server/site`. |
| Login | `overprime` | `127.0.0.1:19000` | Login y anuncio del frontal. |
| Frontal | `overprime` | `127.0.0.1:19001` | Lobby, catálogo, tutorial, party, Custom standalone y matchmaking. |
| UDP | `unreal` | `127.0.0.1:7777` | Handshake Unreal, actores, ronda dedicada y replicación. |
| Ping | `ping` | `127.0.0.1:27760` | Eco UDP de región. |

Durante desarrollo y pruebas manuales, cada servicio se ejecuta como una tarea Bash monitorizada con `run_in_background=true` y `disable_timeout=true`, directamente con los argumentos documentados. Registrar IDs `bash-…`/PIDs y consultar su salida junto con las capturas ante cada fallo. `start-local.cmd` queda para uso manual; el procedimiento obligatorio está en `AGENTS.md` y `README.md`.

Builds instaladas:

```text
debug   123ce4277c4cce60b60fb99ad497fb07eb8b20036ede2680b2cb0dc1bf817f47
release db69f20a4c7d93d17c7db260cea57fccd0158f98114ee6de8f871a872545b9db
```

El frontal activo añade `--custom-standalone`. `start-local.cmd` y `start-network.cmd` admiten:

```text
OVERPRIME_CUSTOM_STANDALONE=1
```

y lo convierten en esa flag sólo para el frontal. La opción exige `--mode overprime`; está desactivada por defecto y no se pasa al proceso UDP.

UDP conserva:

```text
--round-teams-file ./state/front-19001/round-teams.json
--spawn-random-seed 0 --spawn-random-skip 0 --spawn-selection-rule 0
```

El archivo activo contiene un humano/equipo1 y no contiene bots. Con archivo presente, los lanzadores usan seed/skip/rule0 por defecto salvo overrides explícitos.

`start-network.cmd IP [MAPA]` mantiene bind/advertise/game-endpoint para red. Eso no valida NetDriver listen, LAN/Internet ni una partida externa.

## 2. Artefactos activos y coordinación

`server/responses/` y `server/responses-auto-join/` se releen por petición. Una plantilla con placeholders nuevos exige el binario compatible. Código, plantillas, estado, binarios y parches cliente se instalan en transacciones coordinadas con respaldo y sonda posterior.

La regresión histórica “Haz click” fue causada por placeholders de catálogo instalados con un frontal viejo. No repetir cambios aislados sobre artefactos activos ni editar documentos compartidos fuera de la consolidación del orquestador.

## 3. Frontal común

### Transporte

`overprime.rs` implementa transporte inicial Snappy/XOR, welcome con clave/IV y AES-256-CBC con delimitador para los JSON posteriores. `RoomSink` permite respuestas y pushes a conexiones frontales.

Login correlaciona `ack=pid`; `enter_server` registra el GUID y recibe `enter_server_response` + `login_load_ok`.

### Catálogo y equipamiento

`unlocked_catalog` entrega 41 héroes, 227 skins y 58 gestos; `emblem_info=[]`. La plantilla `lobby_inven_info.json` usa placeholders que el servidor actual sustituye antes de parsear.

```text
lobby_inven_info request
  <- ACK con 41/227/58
  <- user_equip_not sin ack, con héroe/equipamiento

lobby_inven_change_equip
  <- ACK
  <- user_equip_not sin ack con selección aceptada

emotion_change_equip
  <- user_equip_not con emotion_equip_info
```

El ACK de inventario no ejecuta el parser general de equipamiento; la notificación sin ACK sí. Skins base/no base válidas persisten en `heroes.json`.

Estos datos alimentan posesión/equipamiento, no el mapa local de clases de `Collection_Hero_List` ni ProductClientData.

### Party y tutorial

Tras el primer lobby response por conexión, si no hay party autoritativa, se añade una vez:

```json
{"Protocol":"oneway","party_info":[],"party_guid":-1,"party_region":"Local"}
```

La región correlacionada vacía se normaliza a `Local` desde el lote `region-default`; cualquier valor no vacío se conserva. El lobby actual contiene Agolith tipos3 (VS IA),5 (Custom) y9 (Fake_AI_2), además de `newest_client_version:"1.1.0"` en la raíz para el guard de versión. La entrada tipo5 evita que el selector nativo Custom quede vacío; la tipo9 corresponde a la selección Fake_AI_2 medida y se negocia conservando el modo pendiente en matched/accept/directiva/force_join.

El ACK de región escribe el estado global, mientras `mm_request` consume el estado deseado `MatchClientData+0xf8`. La propagación requiere setter UI/`my_profile`; no se deduce del ACK. Party_info no debe repetirse para resolverlo.

Tutorial combina `tutorial_state:4`, overlay `user_checkpoint[1]>=3` sin escribirlo en durable y el guard nativo de onboarding heredado del cliente triple. `OVERPRIME_PLAY_TUTORIAL=1` retira el skip de servidor en los lanzadores, no los bytes del parche cliente.

## 4. Custom standalone frente a Custom dedicado

| Aspecto | Standalone ON actual | OFF/dedicado conservado |
|---|---|---|
| Humanos por sala | Exactamente uno | Coordinación Custom anterior, varios según sala |
| Mapa | Exige `LV_Agolith_P` | Configuración Custom anterior |
| Bots | Alta/borrado explícito por slots | Los dos protocolos no se interceptan |
| Gamestart | ACK + push con `gameWaitRoom` | ACK + push dedicado |
| `UseDediServer` | `false` | `true` |
| `force_join` | Ausente | Endpoint Rust, match_type0 |
| Directiva `matches.json` | No se crea | Custom0 |
| `?listen` | No se añade | No corresponde |
| Autoridad esperada | Cliente host standalone nativo | Servidor Rust/clientes NM_Client |

No autocompleta bots y permite cero. La desconexión del único humano elimina una sala que quedaría sólo con bots.

### Protocolos de slots

```text
custom_ls_slotchangebot {
  team_slot_type: 0|1,
  slot_index: 0..4,
  bot_hero_id: ID válido,
  bot_position: 0..5
}

custom_ls_slotdeletebot {
  team_slot_type: 0|1,
  slot_index: 0..4
}
```

Equipo0=Team1, equipo1=Team2. Posiciones: None0, Guardian1, SpiritRange2, SpiritSupport3, Mid4, Jungle5. Sólo el host puede mutar/iniciar. Humanos y bots cuentan contra capacidad; actualizar un bot conserva orden y no duplica registro.

Cada operación exitosa envía ACK mínimo y un segundo objeto con `gameWaitRoom`. Error `result:1` no muta ni envía actualización.

El control postdeploy usó Team2/slot0/Grux1006/Jungle5/skin1006001.

### Gamestart local

Standalone revalida host, humano único, mapa, slots/capacidad y bots, y devuelve:

```text
custom_ls_gamestart ACK result0
custom_ls_gameStart_Not {
  custom_ls_gameStart_Not:true,
  UseDediServer:false,
  gameWaitRoom: MapName + humano + bots explícitos
}
```

No contiene endpoint, `force_join`, `?listen` ni directiva. El handler nativo `UseDediServer:false` fija Custom5 y prepara viaje local del mapa. La sonda P termina en esta frontera; viaje y mundo deben probarse visualmente.

### Cadena de IA nativa esperada

La investigación `agent-bot-ai-runtime`/`agent-bot-listen-host` cierra estáticamente:

```text
sala Custom local
  -> carga Agolith/GameMode nativo
  -> creación de AIController + PlayerState desde registros IsBot
  -> draft/lock humano
  -> Activated90
  -> SpawnAllAI / SpawnUnit
  -> AController::Possess
  -> AOPMobaAIController.OnPossess
  -> ReceivePossess Blueprint
  -> BBFighter + BTAgentMobaLinner/Jungler
  -> subárbol OPHeroBTList del héroe
```

Esto explica la arquitectura elegida: el host standalone ejecuta mundo, navegación, BT, habilidades y combate originales. No hay confirmación runtime de esta cadena en el lote actual.

## 5. VS_AI, bots dedicados y listen

### Matchmaking dedicado existente

```text
mm_request válido -> mm_matched(wait20)
mm_accept vigente -> directiva VS_AI3 + force_join al UDP Rust
mm_decline/remove -> cancela
timeout -> mm_timeout
```

Es infraestructura de fase3, no Custom standalone ni una partida rápida visualmente terminada.

### Bots explícitos dedicados agente88

`bot_replication` está registrado e integrado en:

- `round_teams.rs`: array opcional `bots` con seis campos obligatorios.
- `PlayerIdAllocator`: controller/PS sin colisiones.
- `GameConnection`: mappings, aperturas, canales, retransmisión y snapshots.
- `main.rs`/round runtime: roster humano+bot y sincronización antes de draft.
- `HadServerRevisionCheck`: PreviousPlayerInfos con `PlayerBotName`.

Formato conceptual:

```json
{
  "team": 2,
  "client_login_id": "explicit.unique.id",
  "player_bot_name": "Nombre explícito",
  "hero_id": 1006,
  "hero_skin_id": 1006001,
  "lane": 5
}
```

El archivo antiguo sin `bots` sigue siendo válido y produce cero bots. La configuración activa usa esa forma antigua.

La candidata `analysis-match-start/agent-explicit-bot-replication/integration/local-vs-ai-five-enemies.json` contiene Sevarog1010, Sparrow1009, Steel1007, TheFey1013 y Grux1006 en Team2. Está validada por parser pero **no instalada** en `server/state`.

Estos bots dedicados replican identidad/draft. No reciben por ese módulo Pawn, posesión, BrainComponent, Blackboard, movimiento, habilidades ni daño.

### Por qué NM_Client no inicia el cerebro

- OnRep_Pawn/OnRep_Controller no llaman OnPossess.
- AutoPossessAI/SpawnDefaultController rechazan `NM_Client`.
- BrainComponent, Blackboard, percepción y AutoPossessAI no son propiedades replicadas que activen autoridad.
- AIController+PS+Pawn replicados pueden dar actores/proxies, no decisiones de IA.

Por ello draft dedicado no se presenta como bot jugable. Una autoridad Rust completa necesitaría emular lifecycle, navegación, percepción, BT y combate; no está implementada.

### Listen queda después

`LV_Agolith_P?listen` y `NM_ListenServer` están identificados, pero faltan:

- construir URL sin romper MapName/configuración Custom;
- bind NetDriver y puerto sin colisión con UDP7777;
- endpoint host y llegada de amigos;
- autenticación, fanout host/clientes y prueba LAN.

No es una opción activada por Custom standalone actual.

## 6. Pawn de 227 selecciones y componentes

`hero_skin_runtime` está registrado en `lib.rs` e integrado en `game.rs` para:

- resolver clase/package base o derivado por héroe/skin;
- búsqueda inversa por NetGUID en snapshots remotos;
- `hero_skin_pawn_plan_config` y `pawn_plan_for_hero_skin`;
- exportar SkillComponent e InventoryManager;
- mantener layout/movimiento base y mappings derivados.

`match_spawner` reserva en orden Pawn, SkillComponent e InventoryManager. Primer caso validado: 8/22/24; segundo:26/28/30.

Batería live-source/offline:

- 227 selecciones × cuatro combinaciones = 908 planes.
- 227 planes completos Skill+Inventory.
- 164 planes base idénticos a implementación anterior.
- Spawn local base1002001 y derivado1002006, clase231/package233.
- Proxies remotos base/derivado con mismos GUID dinámicos.
- 454 class/package únicos y controles de colisión/inversa.

Está compilado en b450. No hay V de apariencia, spawn o partida.

## 7. Inventario y gameplay

`game_inventory` y `game_inventory_runtime` están registrados. `GameConnection` puede instalar un `InventoryRpcHandler`, procesar Buy/Combine/Swap/Sell/Undo y responder mediante InventoryManager exportado.

En runtime activo:

```text
inventory_rpc_handler = None
```

No se crea `InventoryRuntime` por faltar balance inicial, allocator de instancias y contexto (filtro modo, hidden slot, sell rate, etc.). Exportar InventoryManager en el Pawn no configura la tienda. No hay compras funcionales.

Los ocho PC RPC y siete Skill RPC están decodificados; skills siguen decoded-only. Daño, cooldown, targeting y ejecución de habilidades no se afirman. Movimiento/física y trazas Agolith conservan sus límites.

`profile_responses.rs` permanece sin registrar/conectar. Sus respuestas vacías están condicionadas a cuentas locales sin estadísticas/historial.

## 8. Población de colección y ProductClientData

### Datos nativos cerrados

- `OP_GameInstance+0x278`: HeroClientData.
- `OP_GameInstance+0x2a0`: InventoryClientData.
- `OP_GameInstance+0x2f8`: ProductClientData.
- Constructor `FUN_141bb3820`: mapa de estados y filtro de roles vacíos.
- Mapa `ProductClientData+0x28`, stride `0x1c`: product_type `entry+0x10`, activation `entry+0x11`.
- Disabled: clave ausente o activation0; Activated1; Banned2.
- `DataManager+0x11f8`: ProductDataMap, filas `0xc0`.
- Producto derivado `+0x10`: Category; `+0x30`: Sell_Type.
- Category Both1/Collection_Only3 y Sell_Type1 pasan las puertas de población.
- 41 productos ordinarios válidos; duplicado Khaimera990000003 rechazado por Category/Sell_Type.

`hero_info` escribe posesión en InventoryClientData, no ProductClientData ni el mapa de clases HeroClientData. No se identificó writer de Activated ni contrato JSON que active los41.

### Secuencia de población relevante

`FUN_14197f830` recorre clases registradas y aplica UObject/overview/roles/producto/disabled/Category/Sell_Type antes de crear slots. IsHeroBanned se conserva como estado de slot, no exclusión.

El parche actual NOP elimina sólo el descarte disabled en esa secuencia. No resuelve writer oficial, mapa vacío de clases, fallos de overview/roles/Category/Sell_Type, hijo nulo o publicación de HeroID.

La siguiente medición, si hace falta después de la prueba8c82, debe ser pasiva/segura y diseñada desde cero. No reutilizar cdf ni invocar getters nativos desde su arnés.

## 9. Mapa de parches del cliente actual

### Cadena de hashes

| Etapa | SHA-256 | Contenido incremental |
|---|---|---|
| Triple | `1082d8438c04310c077ecd680bfc0b85f25cc0717d652b9604e7040df91b13d7` | Selección218, lifecycle188, onboarding81. |
| Direct-tabs | `585d9ccb699e772d67b49871a87f4f8ec9bc5820520df7964b6bdf7c434a8cee` | Vista/Aspectos/Gesto directos, `.oprev`, Vista256. |
| Runtime-probe | `52adeea141cee11a099ac10994e647dd34b0bd397fe4b72ec6e83bd6873782c4` | `.oplog`, nueve hooks/13 eventos v2. |
| Population-probe retirado | `cdfc9acd05cc326d07a716fc36723d39272228882d19870622af92d380a533dc` | `.oplist`; dos crashes y rollback a52ad. No está en la línea actual. |
| **Actual** | `8c82db7bbe592ef4010619da9683b377eddd4bf4dd1c42ab2768ff6853d8c154` | 52ad + seis NOP disabled. |

Tamaño actual: 107014536 bytes. GUID conservado: `E8DFB0A34B4447428B6D8FF59B4F9147`.

### Sitios heredados y actuales

- GUID getter `0x141c69220`; StableNullID `0x1413b1604`; auto-start `0x141a1e877`.
- Selección: hook `0x141934f25`, stub218 `0x140575d31`; call antiguo `0x141934f4f` restaurado.
- Lifecycle: hook `0x141980290`, stub188 `0x140557008`.
- Onboarding: hook `0x141527730`, stub81 `0x140575e10`, raw `0x575410`.
- Vista directa: hook `0x141934ec8`, stub256 en `.oprev`.
- Aspectos/Gesto: stubs directos conservados de direct-tabs; `.oplog` observa opens/receivers/guards sin añadir setters.
- `.oplog`: RVA `0x68d3000`, VA `0x1468d3000`, sección RWX de diagnóstico; no es corrección.
- Collection-unlock: VA `0x14197fb9b`, raw `0x197f19b`, seis NOP; CALL `0x1414ede60`, TEST y continuación Category `0x14197fba1` preservados.
- Actual tiene `.oprev` y `.oplog`; `.oplist` sólo pertenecía al cdf retirado.

### CLI selectiva de la línea reciente

```text
--update-collection-direct-tabs       1082d843… -> 585d9ccb…
--update-collection-runtime-probe     585d9ccb… -> 52adeea1…
--update-collection-population-probe  52adeea1… -> cdfc9acd… (retirado)
--unlock-collection-heroes            52adeea1… -> 8c82db7b… (actual)
```

Cada modo exige su base exacta y rechaza flags incompatibles/idempotencia. No encadenar cdf como paso necesario para llegar al actual.

Manifiestos/candidatos: `server/target/agent-direct-tabs-integration/`, `agent-runtime-probe-integration/`, `agent-population-probe-integration/` y `agent-collection-unlock/`.

## 10. Transporte Unreal común

1. Stateless challenge/cookie.
2. Oodle sin compresión con flag bit0 antes de PacketHeader.
3. Control channel para checker/Login/Welcome/Netspeed/Join.
4. ActorChannels fiables ordenados, dedupe, cola255, wrap10bits.
5. ACK/NACK de datagrama independiente de RPC.
6. Keepalive, expiración30s y datagramas <=1024 bytes.

`GameConnection` conserva estado por peer; allocators/mundo/ronda son compartidos por el bucle. PlayerArray se mantiene por BeginPlay/EndPlay de PlayerState, no mediante una propiedad inventada. Los NetGUID locales no son capturas del servidor oficial.

## 11. Operación, rollback y fases

- `OVERPRIME_DRY_RUN=1`: inspección de lanzadores sin abrir/cerrar procesos.
- Plantillas/flags/binarios: cambio coordinado, nunca tarea aislada.
- Rollback cliente8c82: respaldo52ad `before-collection-unlock.exe`; retira sólo NOP.
- Rollback Custom standalone: `server/backups/overprime-local-server-before-custom-standalone.exe` (4e54578e…) y reinicio sin flag según informe del lote.
- cdf no es rollback válido: está retirado por crashes.
- `restore-original.cmd` elimina todos los parches; no es rollback selectivo.

Fases: **1 colección+bots → 2 privadas/listen → 3 matchmaking**. La primera validación pendiente es8c82 colección y Custom standalone humano+bot; las fases posteriores no deben adelantarse como funcionalidad visual.
