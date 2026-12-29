# Arquitectura

Las rutas son relativas a este repositorio. El estado funcional y los hashes completos están en `PROJECT_STATE.md`; esta guía explica cómo se relacionan los componentes.

## 1. Procesos

| Servicio | Modo CLI | Endpoint local | Función |
|---|---|---|---|
| CDN | `http` | `127.0.0.1:18080` | Configuración local desde `server/site`. |
| Login | `overprime` | `127.0.0.1:19000` | Login y anuncio del frontal. |
| Frontal | `overprime` | `127.0.0.1:19001` | Lobby, catálogo, tutorial, party, Custom y matchmaking. |
| UDP | `unreal` | `127.0.0.1:7777` | Handshake Unreal, actores y ronda dedicada parcial. |
| Ping | `ping` | `127.0.0.1:27760` | Eco UDP de región. |

El frontal de la ruta Custom validada recibe `--custom-standalone`. Los lanzadores lo activan con:

```bat
set OVERPRIME_CUSTOM_STANDALONE=1
```

La flag sólo se pasa al frontal. OFF conserva el comportamiento Custom dedicado. `start-network.cmd IP [MAPA]` cambia bind/advertise/game-endpoint para red, pero no valida una sesión LAN/Internet.

## 2. Transporte frontal y sesión

`overprime.rs` implementa:

- transporte inicial Snappy/XOR;
- welcome con clave/IV;
- AES-256-CBC con delimitador para los JSON posteriores;
- correlación login `ack=pid`, `enter_server`, `enter_server_response` y `login_load_ok`;
- `RoomSink` para ACK, respuestas y pushes.

`rooms.rs` mantiene identidad de sesión, membresía, salas y selección. El ACK de inventario y la notificación de equipamiento siguen contratos distintos:

```text
lobby_inven_info
  <- ACK con hero_info/skin_info/emotion_info
  <- user_equip_not sin ACK

lobby_inven_change_equip
  <- ACK
  <- user_equip_not sin ACK

emotion_change_equip
  <- user_equip_not con emotion_equip_info
```

`unlocked_catalog.rs` entrega 41 héroes, 227 skins y 58 gestos para cuentas nuevas/existentes. Estos IDs proceden del catálogo de assets. La entrega de red no crea por sí sola slots visuales ni escribe `ProductClientData` en el cliente.

Después del primer lobby response, si no hay party autoritativa, se emite una vez:

```json
{"Protocol":"oneway","party_info":[],"party_guid":-1,"party_region":"Local"}
```

`my_profile` y la respuesta self de `request_userprofile` alinean el GUID/nickname del host. Región vacía se normaliza a Local; valores explícitos se conservan. El lobby contiene Agolith tipo 3 para VS IA y tipo 5 para Custom.

Tutorial combina `tutorial_state:4`, overlay de checkpoint sin reescribir ese durable y el guard nativo de onboarding heredado. `OVERPRIME_PLAY_TUTORIAL=1` retira el skip del servidor, no los bytes del cliente.

## 3. Custom standalone y dedicado

| Aspecto | Standalone ON | OFF/dedicado |
|---|---|---|
| Humanos por sala | Exactamente uno | Coordinación dedicada anterior |
| Mapa | `LV_Agolith_P` | Configuración dedicada |
| Bots | Alta/borrado explícito por slot | Handlers Custom standalone no intervienen |
| Gamestart | ACK + push con `gameWaitRoom` | ACK + push dedicado |
| `UseDediServer` | `false` | `true` |
| `force_join` | Ausente | Endpoint Rust |
| Directiva `matches.json` | No se crea | Directiva dedicada |
| Autoridad | GameMode/mundo nativo del cliente host | Ruta Rust en desarrollo |

No autocompleta bots y permite iniciar con cero. Al desconectar el único humano se retira una sala que quedaría sólo con bots.

### Slots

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

Equipo 0 = Team1 y equipo 1 = Team2. Posiciones: None 0, Guardian 1, SpiritRange 2, SpiritSupport 3, Mid 4 y Jungle 5. Sólo el host puede mutar/iniciar. Actualizar un bot conserva orden y no duplica registro.

Cada operación válida devuelve ACK y un objeto con `gameWaitRoom`. Error `result:1` no muta ni publica una actualización.

### Gamestart y latch

```text
custom_ls_gamestart ACK result0
custom_ls_gameStart_Not {
  custom_ls_gameStart_Not:true,
  UseDediServer:false,
  gameWaitRoom: MapName + humano + bots explícitos
}
```

No contiene endpoint, `force_join`, `?listen` ni directiva. El primer request emite la notificación; repeticiones reciben ACK sin push adicional. El latch evita los timers independientes asociados a los crashes investigados.

La V positiva confirma viaje, draft, carga y gameplay. La cadena nativa investigada es:

```text
sala Custom local
  -> Agolith/GameMode nativo
  -> AIController + PlayerState para registros IsBot
  -> draft/lock humano
  -> Activated90
  -> SpawnAllAI / SpawnUnit
  -> AController::Possess
  -> AOPMobaAIController.OnPossess
  -> ReceivePossess Blueprint
  -> Blackboard/BehaviorTree
  -> subárbol OPHeroBTList
```

Esta autoridad nativa explica por qué Custom puede usar navegación, habilidades y combate originales sin haber reimplementado esos sistemas en Rust.

### Selección y cosméticos

El draft humano y los bots usan replicación de selección/lock-in. La ruta de Aspectos llega a `SelectHeroSkin158` y `PS91`; el cliente `131b` tiene V positiva de tarjetas, selección y modelo no base.

Lobby Equipment usa otra cadena: writer de callback `0x141937b6c`, thunk `0x141919020` y handler `0x1419173a0`. Su request sigue ausente; la V de draft no prueba esta ruta.

## 4. Selector nativo de bots

`SetBot (0x1419ad6b0)` copia availability del equipo, añade el HeroID actual, ordena los IDs y crea una opción por elemento. Availability se inicializa en `0x14145c890` con seis candidatos:

```text
1002 Twinblast
1005 Kallari
1006 Grux
1009 Sparrow
1010 Sevarog
1019 Belica
```

Después se eliminan héroes ya usados en el equipo. No se recorre el catálogo 41. Countess 1027 aparece materializada fuera del bucle de seis y no forma parte de la enumeración demostrada.

El parche availability evita el descarte Disabled/Banned en ese callsite; no cambia la fuente de seis ni la eliminación de duplicados. Ampliar el menú requeriría una extensión y soporte de IA por héroe.

## 5. VS IA, matchmaking y bots dedicados

El autómata frontal existente es:

```text
mm_request válido -> mm_matched(wait20)
mm_accept vigente -> directiva VS_AI3 + force_join al UDP Rust
mm_decline/remove -> cancela
timeout -> mm_timeout
```

No hay V de `mm_request` real ni partida VS_AI; el botón continúa desactivado.

`bot_replication.rs` está integrado con:

- `round_teams.rs`: array opcional `bots` con seis campos;
- allocator de controller/PlayerState sin colisiones;
- `GameConnection`: mappings, canales, retransmisión y snapshots;
- roster y sincronización antes de draft;
- `PreviousPlayerInfos` con `PlayerBotName`.

Una configuración sin `bots` produce cero bots. El archivo `local-vs-ai-five-enemies.json` es una candidata validada por parser, no estado persistente publicado ni prueba visual.

Estos bots dedicados replican identidad/draft. El módulo no proporciona por sí solo Pawn posesionado, BrainComponent, Blackboard, navegación, habilidades ni daño. OnRep de Pawn/Controller y las propiedades replicadas no inician `OnPossess` en `NM_Client`.

`LV_Agolith_P?listen` y `NM_ListenServer` están identificados, pero quedan URL/MapName, NetDriver, puerto, autenticación, fanout y prueba con varios humanos.

## 6. Pawn, inventario y gameplay dedicado

`hero_skin_runtime.rs` está integrado con `game.rs` para:

- resolver clase/package base o derivado;
- búsqueda inversa por NetGUID en snapshots;
- construir planes de Pawn;
- exportar SkillComponent e InventoryManager;
- conservar movimiento base y mappings derivados.

La batería P cubre 227 selecciones × cuatro combinaciones = 908 planes, 227 planes completos, compatibilidad de 164 bases y proxies locales/remotos. No son 227 validaciones visuales.

`game_inventory*` puede decodificar Buy/Combine/Swap/Sell/Undo, pero el runtime conserva:

```text
inventory_rpc_handler = None
```

No se configura `InventoryRuntime` por faltar balance inicial, allocator y contexto. Los ocho PC RPC y siete Skill RPC decodificados no implican targeting, cooldown, ejecución o daño completos. Movimiento/física y trazas Agolith conservan límites. `profile_responses.rs` no está registrado/conectado.

## 7. Colección y ProductClientData

Datos nativos cerrados:

- `OP_GameInstance+0x278`: HeroClientData.
- `OP_GameInstance+0x2a0`: InventoryClientData.
- `OP_GameInstance+0x2f8`: ProductClientData.
- Mapa `ProductClientData+0x28`, stride `0x1c`: tipo en entrada `+0x10`, activación `+0x11`.
- Disabled: clave ausente o activación 0; Activated 1; Banned 2.
- `DataManager+0x11f8`: ProductDataMap.
- Producto derivado `+0x10`: Category; `+0x30`: Sell_Type.
- Category Both 1/Collection_Only 3 y Sell_Type 1 pasan las puertas estudiadas.

`hero_info` escribe posesión en InventoryClientData, no ProductClientData. No se identificó un writer oficial Activated para los 41 ni se inventó un JSON para ello.

`FUN_14197f830` aplica UObject/overview/roles/producto/disabled/Category/Sell_Type antes de crear slots. Collection-unlock elimina únicamente el descarte disabled de esa secuencia; los parches posteriores tratan ownership y visibilidad por separado.

## 8. Cadena del cliente

```text
6b1abb… original
  -> 64f976… CDN/login/local/GUID/selección antigua
  -> 1082d843… selección + lifecycle + onboarding
  -> 585d9ccb… direct-tabs + .oprev
  -> 52adeea1… runtime-probe + .oplog
  -> 8c82db7b… collection-unlock
  -> 0d278cba… HasHero JZ -> JMP (--unlock-hero-ownership)
  -> 27429f3e… skin ownership
  -> cad11569… Karma
  -> 4dca7d97… visibilidad Aspectos/Gesto
  -> 2340c242… bot availability
  -> 87f4b44d… defaults AddBot
  -> 980f29f0… acceso héroes draft
  -> d88b86a9… Aspectos draft
  -> 131b0bd1… fallback Equipment lobby
```

Tamaño desde runtime-probe: 107014536 bytes. La línea activa conserva `.oprev` y `.oplog`; no `.oplist`.

Desde original, `--collection-auto-select --legacy-collection-auto-select` reproduce el stub histórico de 85 bytes y la base `64f976…` cuando se usan el CDN/GUID/flags documentados. El triple selectivo la actualiza al stub nuevo. Ownership de héroes está integrado en Rust; el generador JS se conserva sólo como evidencia histórica.

Modos principales:

```text
--update-collection-auto-select       64f976… -> 1082d843…
--update-collection-direct-tabs       1082d843… -> 585d9ccb…
--update-collection-runtime-probe     585d9ccb… -> 52adeea1…
--unlock-collection-heroes            52adeea1… -> 8c82db7b…
--unlock-hero-ownership               8c82db7b… -> 0d278cba…
--unlock-skin-ownership               0d278cba… -> 27429f3e…
--unlock-karma                        27429f3e… -> cad11569…
--unlock-skin-emotion-visibility      cad11569… -> 4dca7d97…
--unlock-custom-bot-availability      4dca7d97… -> 2340c242…
--init-custom-bot-defaults            2340c242… -> 87f4b44d…
--unlock-custom-draft-heroes          87f4b44d… -> 980f29f0…
--unlock-custom-draft-skins           980f29f0… -> d88b86a9…
--unlock-lobby-skin-equip             d88b86a9… -> 131b0bd1…
```

La sonda opcional `--probe-lobby-skin-equip` parte de `131b` y genera `499e6984…` con registros OPRP0006 de binding/input/handler. Es diagnóstico aislado, no instalado ni ejecutado; no pertenece a la cadena funcional. Su informe está en `analysis-lobby-data/agent-lobby-skin-equip/runtime-probe/`.

`cdfc9acd…` population-probe está retirado por dos crashes y no pertenece a la línea. Cada modo exige base exacta. Comandos, hashes completos y manifiestos: `PATCHING.md` y `patch-manifests/`.

## 9. Transporte Unreal dedicado

La ruta UDP implementa componentes de:

1. Stateless challenge/cookie.
2. Oodle sin compresión con flag bit 0 antes de PacketHeader.
3. Control channel para checker/Login/Welcome/Netspeed/Join.
4. ActorChannels fiables ordenados, dedupe y wrap de secuencias.
5. ACK/NACK de datagrama independiente de RPC.
6. Keepalive, expiración y datagramas acotados.

`GameConnection` conserva estado por peer; allocators/mundo/ronda se comparten en el bucle. PlayerArray se mantiene por BeginPlay/EndPlay de PlayerState. Los NetGUID locales son asignaciones del servidor Rust, no capturas del oficial.

## 10. Operación y publicación

- `OVERPRIME_DRY_RUN=1`: inspección de lanzadores sin abrir procesos.
- Plantillas/flags/binarios se cambian juntos; `responses*` se relee en cada petición.
- `restore-original.cmd` restaura el `.original` completo; no es rollback selectivo.
- `server/state/`, capturas y respaldos no se distribuyen.
- `scripts/build-release.ps1` compila/testa y empaqueta servidor y parcheador.

Fases: **1 colección + bots Custom → 2 privadas/listen → 3 matchmaking**. La fase 1 tiene una ruta Custom positiva; las posteriores siguen abiertas.
