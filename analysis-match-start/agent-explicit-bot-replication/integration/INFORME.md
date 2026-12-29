# Integración offline de bots explícitos en ronda y draft

## Estado por etiqueta

**Fuente:** los bots explícitos están registrados e integrados en configuración de equipos, allocator, `GameConnection`, roster de ronda, draft y `PreviousPlayerInfos`. No se instaló ningún binario.

**Protocolo:** dos escenarios UDP reales contra binarios aislados pasaron: dos humanos con dos bots y dos humanos con el archivo antiguo sin bots. Se comprobaron draft exacto, orden de aperturas, `PreviousPlayerInfos`, ACK y retransmisión.

**Desplegado:** no hay cambios desplegados. Los procesos activos y sus argumentos se leyeron antes de trabajar y quedaron intactos. El ejecutable usado por las sondas estaba en un target temporal y fue eliminado.

**Visual:** sin validación. No se ejecutó Paragon ni UI. La aparición gráfica de bots en draft requiere despliegue transaccional del orquestador y confirmación manual del usuario.

## 1. Objetivo y alcance

Esta fase implementa la parte prioritaria de infraestructura necesaria para colección/jugar contra bots: replicar PlayerStates/AIControllers de bots dados por configuración y hacer que participen en el draft compartido. Sirve como base para salas privadas posteriores; no implementa matchmaking rápido ni composición oficial de equipos.

Archivos modificados:

| Archivo | Cambio |
|---|---|
| `server/src/lib.rs` | registra `bot_replication` |
| `server/src/bot_replication.rs` | fija mappings locales Moba/PS/nivel usados por la integración |
| `server/src/round_teams.rs` | añade array opcional `bots`, validación y catálogo |
| `server/src/round_runtime.rs` | reserva runtime, roster humano+bot y readiness humano |
| `server/src/game.rs` | asigna canales, almacena/coda bots, colas, ACK/retransmisión y PreviousPlayerInfos |
| `server/src/main.rs` | crea/sincroniza bots antes de ronda/draft y snapshots de nuevas conexiones |
| `server/src/unreal.rs` | admite `NetText::FromString` en PreviousPlayerInfos |

`round_match.rs`, `round_replication.rs` y `draft_state.rs` se reutilizan sin cambios: sus APIs ya construyen y codifican el roster requerido.

No se editaron `overprime.rs`, `rooms.rs`, plantillas, `server/state`, lanzadores, cliente/Steam, `patch_client.rs` ni documentos compartidos de `docs/`.

## 2. Configuración compatible

El formato antiguo sigue siendo válido sin cambios:

```json
{
  "version": 1,
  "teams": [
    {"machine_id": "GUID_A", "team": 1},
    {"machine_id": "GUID_B", "team": 2}
  ]
}
```

Su resultado es cero bots. Un archivo nuevo puede añadir:

```json
"bots": [
  {
    "team": 1,
    "client_login_id": "synthetic.bot.1",
    "player_bot_name": "Bot Twinblast",
    "hero_id": 1002,
    "hero_skin_id": 1002001,
    "lane": 1
  },
  {
    "team": 2,
    "client_login_id": "synthetic.bot.2",
    "player_bot_name": "Bot Muriel",
    "hero_id": 1003,
    "hero_skin_id": 1003001,
    "lane": 4
  }
]
```

Cada entrada exige exactamente esos seis campos. No hay equipo, nombre, login, héroe, skin o carril por defecto. `is_hero_lock_in=true` procede del creador genérico `0x1416162f0`, no de una selección automática del roster.

Validaciones de carga:

- equipos 1/2 y carriles del enum nativo 0–5;
- login/nombre no vacíos y sin NUL; logins únicos;
- héroe duplicado dentro del mismo equipo de bots rechazado;
- `unlocked_catalog::validate_skin(hero_id, hero_skin_id)` obligatorio;
- IDs fuera del catálogo o skin de otro héroe producen error de archivo;
- mismo límite de tamaño/entradas que el formato de equipos.

La validación del catálogo admite las 227 skins conocidas. Esto sólo valida la selección replicada; no afirma que exista un Pawn derivado o que esa skin sea jugable.

## 3. Runtime y ausencia de colisiones

### NetGUID y PlayerId

`PlayerIdAllocator::allocate_bot_net_guids` reserva controller/PS desde el mismo espacio dinámico usado por humanos, Pawns, SkillComponents e InventoryManagers. No consume el contador humano de PlayerId ni reutiliza valores activos.

El PlayerId del bot se deriva del tamaño actual del PlayerArray más el índice de creación, reproduciendo la lectura `GameState+0x240` del creador genérico. Se rechaza overflow o colisión con IDs humanos.

En el escenario con bots, creado tras el primer humano:

```text
humano A: PlayerId256, PS6
bot 1:    PlayerId1, controller22, PS24
bot 2:    PlayerId2, controller26, PS28
humano B: PlayerId257, PS32
```

Son valores del caso sintético, no una regla oficial de roster.

### Canales y secuencias por conexión

`GameConnection::snapshot_explicit_bots`:

1. deduplica por PlayerId/NetGUID y rechaza estado distinto ya replicado;
2. comprueba colisiones con humanos, Pawns, componentes y bots existentes;
3. reserva dos canales desde `next_actor_channel` para cada bot;
4. usa la semilla fiable de apertura propia de esa conexión;
5. construye los planes con el validador de `bot_replication` y las listas de ocupados reales;
6. conserva `BotMappingState` entre bots.

Mappings locales elegidos sin solapar las clases de héroe existentes:

```text
Moba class/package = 187/189
PS class/package   = 19/21
level              = 5
GameState          = 2
```

La primera apertura Moba exporta clase/package; las siguientes usan referencias mapeadas. PS ya forma parte del plan humano y se considera mapeado.

### Plan inicial y fanout posterior

Si el bot llega durante Login, sus pasos se almacenan y se incluyen al construir el plan inicial. Si el plan inicial ya existe, cada datagrama se valida con el historial ACK máximo y se añade a `pending_remote_actor_bunches`.

Por tanto los bots posteriores usan la ruta existente:

```text
pending_remote_actor_bunches
  -> unacked_remote_datagrams
  -> retry a 0.2 s mientras falte ACK
  -> borrado al recibir ACK/history
```

Las salidas de ronda se encolan después de sincronizar los bots. Los PS y sus RPC preceden a `SyncDraftState21` en el orden de envío; una retransmisión pendiente tiene prioridad sobre nuevos datagramas remotos.

## 4. Roster, draft y readiness

`ensure_vs_ai_bots` crea una sola vez el runtime de la ronda y sincroniza cualquier conexión VS_AI que todavía no tenga esos snapshots.

`vs_ai_roster` construye:

```text
humanos VS_AI ordenados por PlayerId, como antes
  -> bots en orden explícito de configuración
```

Ese roster alimenta `initial_vs_ai_draft_state_from_roster` antes de RPC21. No se serializa PlayerArray: cada PS abierto mantiene el alta nativa mediante BeginPlay.

`drive_vs_ai_round` ya no recibe `bots_all_locked`. Llama a `set_all_locked(humans_locked)` usando únicamente `vs_ai_humans_all_locked`, que recorre conexiones humanas VS_AI y exige al menos una. Los bots no contribuyen a readiness humana ni invocan selección `DT_AIPlayer`.

Esta fase validó draft y replicación. No ejecutó una transición visual de lock/countdown/Activated ni afirma que ésta funcione en cliente.

## 5. PreviousPlayerInfos y FText

`encode_had_response` conserva la lista humana ordenada por PlayerId y añade los bots en orden de configuración. Cada bot aporta:

- referencia a su PS;
- HeroID/HeroSkinID;
- `PlayerNamePrivate` vacío;
- `PlayerBotName` con `NetText::FromString`;
- lista de spells vacía.

El productor nativo `0x141761fe0` copia `PS+0x738` a `PlayerInfoForRejoinedUser.PlayerBotName`, por lo que no se sustituye por un texto vacío.

`unreal.rs` añade `NetText::FromString(String)` y mantiene `NetText::Empty` con los bytes anteriores. El caso FromString usa flags `0x12`, historia Base0, namespace/key vacíos y source string. Encoder y decoder hacen roundtrip de Empty/ASCII/Unicode.

## 6. Verificación

### Configuración y codecs

La sonda comprobó:

```text
old_zero=true
explicit_bots=2
catalog_rejection=true
net_text_roundtrip=true
```

Todos los archivos de configuración de prueba se escribieron bajo `server/target/bot-integration-runtime`; ninguno se escribió en `server/state`.

### UDP: dos humanos y dos bots

Se lanzó el binario aislado con directivas VS_AI para dos GUID sintéticos, dos peers UDP independientes y el archivo con dos bots reales 1002/1002001 y 1003/1003001.

Resultados:

1. Stateless real, Hello, Login, Netspeed y Join completados en ambos peers.
2. ClientHello95 y HadServerRevisionCheck reales.
3. Cuatro PreviousPlayerInfos por peer: humanos PS6/PS32 y bots PS24/PS28.
4. Nombres no vacíos `Bot Twinblast` y `Bot Muriel` decodificados correctamente.
5. Opens 22/24/26/28 anteriores a SyncDraftState21 en ambos peers.
6. DraftState idéntico al resultado de `initial_vs_ai_draft_state_from_roster` para:
   `[human A/team1, human B/team2, bot1/team1, bot2/team2]`.
7. Se descartó el ACK del primer open22. El servidor retransmitió el mismo contenido con nueva packet sequence; tras ACK continuó el fanout y draft.
8. Todos los datagramas quedaron dentro del límite de 1024 bytes del handler.

Salida observada:

```text
UDP_BOTS humans=2 bots=2 draft=true previous_infos=4 retransmitted_open=22 ack=true
```

### UDP: dos humanos y cero bots

Se repitió el escenario con el objeto antiguo `{version:1,teams}` sin clave `bots`.

Resultados:

- draft exacto de humanos PS6/team1 y PS24/team2;
- dos PreviousPlayerInfos, ambos con `PlayerBotName=Empty`;
- ninguna apertura de clase Moba187;
- compatibilidad de cero bots sin nuevos bunches.

```text
UDP_ZERO humans=2 bots=0 draft=true previous_infos=2 moba_open=false
```

La ejecución completa de sondas tardó 154.807 s y terminó:

```text
BOT_INTEGRATION_PROBE=PASS
```

### Build estándar final

```text
cargo fmt --all -- --check
  PASS
cargo test --offline --target-dir target/bot-integration-final-build
  PASS, 0 tests permanentes
cargo build --offline --target-dir target/bot-integration-final-build
  PASS
```

Las rutas recientes de `InventoryManager`, `SkillComponent`, respuestas y movimiento permanecen en `game.rs` y compilan. Esta fase no ejecutó compras, habilidades, posesión ni movimiento.

Fallos corregidos durante validación: la primera compilación de la sonda importó el decoder de draft desde el módulo equivocado y dejó una cookie sin uso; se corrigió antes de ejecutar. Dos comandos auxiliares de inspección de procesos tuvieron quoting PowerShell incorrecto; la inspección final se repitió correctamente. No fueron fallos de producción ni se usaron como resultados de protocolo.

## 7. Hashes de fuente final

```text
a2b4ada8083a3909e0bda4cc2d142122ba9af18143f0ed72104cb8f627a4aad1  bot_replication.rs
8205fdb152205b2d398e2d84ac56d6bcacd6f79d139c42df33576f3ba69b50ac  round_teams.rs
b975cd2834c55759ce6d5842346c6c51c9445dbaa597338ae8e97e212584609b  round_runtime.rs
82077964e85cfd8acec958686fb5f5205b588a360526df6d04a223b760d38d17  game.rs
693f2a0beae5a4217d33d70452d39685a916703f4d174bb5435bfaf236d19843  main.rs
7edc8166b714f0bcbe126a46db6818262d2fd2047caf94fc89b34d310f3e3685  lib.rs
214a0eb9f50838880a4db7bf47c2e69de3ebf2c1c75edf46ccb39e0622f26efd  unreal.rs
```

## 8. Límites y trabajo restante

- **Jugabilidad:** los bots tienen AIController/PS y selección para draft. No reciben Pawn, spawn, InventoryManager, SkillComponent, movimiento autoritativo, targeting, daño ni combate. Las clases visibles en draft no equivalen a bots jugables.
- **Carriles:** el snapshot conserva Desired/Selected. RPC86 sigue fuera del plan automático porque el creador escribe ambos campos localmente; la sincronización visual de carriles requiere evidencia adicional.
- **UniqueId:** no se crea ni inventa para bots.
- **Recarga:** cambios del array `bots` después de crear el runtime no alteran una ronda activa. Se aplican al reiniciar el runtime cuando no quedan sesiones VS_AI; no hay add/remove dinámico.
- **Salas privadas:** esta fase cubre sesiones VS_AI. Custom/private rooms con jugadores y bots necesitan extender el mismo roster/runtime a su ciclo de partida.
- **Matchmaking:** no hay autocompletado, selección oficial, 5v5 implícito ni emparejamiento nuevo.
- **Skins derivadas:** el catálogo valida selección, pero el runtime de Pawn derivado sigue siendo trabajo separado.
- **Despliegue/visual:** falta instalación coordinada y prueba manual de draft, nombres, equipos, héroes/skins y posterior lock.

## 9. Handoff

El orquestador puede combinar esta fuente con los arreglos visuales y desplegar transaccionalmente. Para la primera prueba manual debe proporcionar un `round-teams.json` con bots explícitos y directivas VS_AI, verificar el log `explicit_bots=N`, y pedir al usuario confirmación visual del draft.

Para salas privadas, reutilizar `BotPlayerStateSnapshot`, `snapshot_explicit_bots` y la composición de roster, pero integrar el ciclo Custom sin activar bots implícitamente. Para jugar realmente contra bots hace falta una fase independiente de Pawn/spawn/IA/gameplay con evidencia propia.

## 10. Limpieza

Se eliminaron:

```text
server/target/bot-integration-check
server/target/bot-integration-server
server/target/bot-integration-probe
server/target/bot-integration-probe-build
server/target/bot-integration-final-build
server/target/bot-integration-runtime
```

No quedan fuentes de sonda, Cargo.lock temporales, EXE, PDB, RMeta/RLib ni targets `bot-integration*`. Los dos procesos aislados terminaron mediante sus guards. La inspección final muestra únicamente los cinco procesos de servicio preexistentes; no se detuvo ni reinició ninguno.
