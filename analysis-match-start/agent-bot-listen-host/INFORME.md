# Host nativo standalone/listen para una primera partida Custom con bots

## Resultado y recomendación

**Investigación:** quedó demostrada estáticamente una ruta Custom local desde la sala hasta `AIController + PlayerState + Pawn + Possess + BehaviorTree`. No se ejecutó la partida.

**Recomendación práctica al orquestador:** la primera prueba debe ser **Custom standalone, un humano y bots explícitos en `LV_Agolith_P`**, usando `custom_ls_gameStart_Not` con `UseDediServer:false`. No es VS_AI y no necesita rellenar 5v5. En esta ruta el shipping actúa como autoridad standalone y ejecuta el GameMode, los spawns y la IA originales. Rust sólo tendría que preparar la sala y el arranque local; no tendría que emular movimiento, BT o combate ni hace falta un parche cliente para el camino standalone identificado.

La alternativa listen para amigos también tiene evidencia del engine: la opción URL exacta es **`listen`**, y el helper de red la convierte en `NM_ListenServer(2)`. La URL de mapa reconocida es `LV_Agolith_P?listen`. Sin embargo, falta cerrar que colocar esa URL directamente en `gameWaitRoom.MapName` no rompa las consultas de configuración Custom anteriores al viaje, y no se verificó el bind del NetDriver. Por eso listen es la segunda fase, no la primera prueba recomendada.

La emulación completa en Rust sigue siendo mucho más costosa: el host nativo reutiliza los sistemas reales ya presentes, mientras que el servidor actual carece de física/movimiento autoritativo completo, daño/cooldowns y ejecución de habilidades.

No hay etiquetas **Fuente**, **Desplegado** o **Visual**. No se editó producción/cliente, no se escribieron lanzadores, no se ejecutaron UI/servicios y no se descargó contenido.

## 1. Alcance y procedencia

Entrega exclusiva:

- `analysis-match-start/agent-bot-listen-host/INFORME.md`.
- Scripts/salidas Ghidra, decompilaciones, tablas, bytecode y assets bajo el mismo directorio.

Se continuó desde `agent-bot-ai-runtime/INFORME.md`. No se tocó el mapa de estados UI del otro agente, documentos compartidos de `docs/`, plantillas activas, estado durable ni código Rust.

Pasadas nuevas:

```text
Proyecto: OverprimeParallel
Programa: ParagonClient-Win64-Shipping.exe
Flags: -noanalysis -readOnly
MD5: ca6d010b79ccb2020a5a21df23d90c68
SHA-256: 36b26c91f313e57dfe4585c854ea639687a1d0e566c71779474b951250747b6f
```

Las direcciones pertenecen a esa procedencia y no son offsets de parcheo para otro ejecutable sin revalidación.

PAK local:

```text
E:/SteamLibrary/steamapps/common/Overprime/Overprime/Content/Paks/pakchunk0-WindowsClient.pak
SHA-256: 9e68b40fe3d76a3f59e80007ba8497cdca696840f034cc0209b6bd45630e63fb
PAK v11; 135882 archivos; índice/directorio SHA-1 correctos
```

Los GameMode extraídos de nuevo y sus hashes están en `assets/pak-extract.tsv`.

## 2. Qué modos sí llevan a viaje local

| Modo | Ruta demostrada | Resultado respecto a bots |
|---|---|---|
| Practice/Training `matching_type=4` | `0x141a19a20 -> 0x1414fa990(4)` y viaje local `Training_P` | Mundo local; no está conectado al creador Custom de bots |
| Tutorial local `matching_type=6` | mismo dispatcher, mapa `LV_Agolith_P` | Ruta local histórica; tiene lógica tutorial propia, no prueba VS_AI |
| VS_AI `3` | Matchmaking/`mm_request` y endpoint dedicado | No se encontró productor inicial VS_AI ni relleno nativo |
| Custom `5` | Sala + `UseDediServer:false` -> mapa local | Productor explícito de AI+PS y spawn posterior de Pawn demostrado |

`0x1414fa990` sólo emite `join_game_mode_noserver` cuando el byte es 4 o 6:

```c
if ((matching_type - 4 & 0xfd) == 0) {
    send({"Protocol":"join_game_mode_noserver","matching_type":matching_type});
}
```

No genera `pid` ni espera respuesta. `0x141a19a20` no espera al frontal para continuar:

```text
4 -> "Training_P"   -> 0x14175bfb0(...,4)
6 -> "LV_Agolith_P" -> 0x14175bfb0(...,6)
```

Esos dos caminos pasan nombres de mapa fijos, sin opciones listen. No hay que enviar `join_game_mode_noserver` con Custom5 o VSIA3: el constructor los rechaza.

La captura histórica de la ruta 6 contiene después:

```json
{"Protocol":"ls_add","mapname":"LV_Agolith_P","ip":"192.168.1.82","gameport":7777,"maxplayer":10,"state":90,"no_add":true,"pid":1696368384}
```

Demuestra que el cliente llegó a un mundo local y lo anunció. El constructor `ls_add` no es la función que abre el socket y esa captura no es una partida Custom con bots.

## 3. Secuencia exacta de viaje local Custom

### 3.1 Entrada desde la sala

El handler de `custom_ls_gameStart_Not` selecciona la ruta no dedicada con `UseDediServer:false`. La secuencia nativa es:

```text
0x141468b50  handler gameStart_Not
  -> 0x14144e6e0
       0x14145da20(manager,1)     prepara registros, no crea bots todavía
       MatchmakingManager+0x178 = 5
       conserva el estado de sala
  -> 0x14143bf00 / 0x141436a90
       copia gameWaitRoom.MapName desde manager+0xc8
  -> 0x14175bfb0(MapName,0,2,0)
  -> 0x1417591c0
  -> 0x14386a010
  -> 0x143ba5c30
       ProcessEvent(ClientTravelInternal)
```

`0x14144e6e0` fija explícitamente el modo **5**. Por tanto el viaje local no necesita que Rust afirme que VSIA3 tiene bots ni que añada un endpoint `force_join`.

El ACK de `custom_ls_gamestart` sigue siendo necesario para completar el callback de la petición, pero el ACK por sí solo no viaja. La notificación de inicio es el desencadenante.

### 3.2 `ClientTravelInternal` y URL pendiente

Se corrigió la base del vtable usando el ancla independiente `JoinBattle`:

```text
AOP_PlayerController vtable base = 0x144bbf7b0
JoinBattle +0x10e0 -> 0x14176a600
ClientTravelInternal +0x8c8 -> 0x14386a050
```

La cadena completa es:

```text
exec ClientTravelInternal 0x143ba9400
  -> 0x14386a050(URL,TravelType,bSeamless,Guid)
       virtual PC+0xdb8 (PreClientTravel)
       si no es seamless:
         0x143a1cc10(GEngine,World,URL,TravelType)
```

`0x143a1cc10` localiza el `WorldContext` y guarda:

```text
WorldContext+0xb8 = TravelURL
WorldContext+0xc8 = TravelType
```

Es la etapa de viaje pendiente que consume el engine posteriormente. `MapName` llega literalmente: las funciones de sala no añaden IP, puerto, token ni `?listen`.

### 3.3 Ruta ServerTravel nativa independiente

Existe además una UFunction real:

```text
AOP_PlayerController.ServerTravelCommandBP
  exec 0x141aec340
  -> 0x1417740d0
  -> 0x143a71530(World,URL,false,false)  // UWorld::ServerTravel
```

`0x143a71530` guarda el URL en `World+0x5f0` y fija el tipo de viaje; no concatena `listen`. Es una secuencia de funciones demostrada, no evidencia de que exista un comando de consola `open` utilizable en Shipping. No se encontró ni se necesita un argumento CLI para la primera prueba standalone.

## 4. Opción listen: qué está cerrado y qué falta

El binario contiene las cadenas wide:

```text
0x145459770 = "Listen"
0x145459850 = "listen"
```

La función engine `0x143a02a10` procesa el URL y consulta la opción `listen`. También contiene inicialización de red y errores explícitos como `Error initializing the network driver`.

`0x143a67721` combina el URL de viaje/opciones y devuelve:

```text
2 si existe la opción "listen"
3 para el otro estado de red comprobado
0 en el camino local restante
```

El valor 2 corresponde a `NM_ListenServer` en la numeración ya utilizada por el proyecto. Por tanto la opción URL nativa es **`listen` en minúsculas**, y la forma aplicada al mapa instalado es:

```text
LV_Agolith_P?listen
```

La rama de Browse que rechaza `listen` está condicionada por `UsedCheatCommands`: el error asociado dice `Console commands were used which are disallowed in netplay. You must restart the game to create a match.` El flag comienza en cero. No es un bloqueo general del shipping sin comandos de consola prohibidos.

**Límite restante:** la sala consulta/conserva `MapName` antes de llamar al viaje. No se cerró que sustituir ese campo persistente por `LV_Agolith_P?listen` conserve todas las búsquedas de configuración Custom. Tampoco se ejecutó el bind. Para la fase listen hay que examinar primero `0x14143c310`/`0x14143c790` (uso previo del mapa) y el destino `LoadMap` del engine en `0x143a02a10`, o delimitar una construcción del URL final que no altere el ID de mapa de la sala. No se propone una receta listen completa como si ya estuviera validada.

## 5. Creador Custom: registros necesarios y momento

### 5.1 Persistencia de sala

El parser de `GameWaitRoom` ya recuperado tiene tamaño C++ `0x138`; cada `RoomPlayer` ocupa `0x80`. En el manager usado por `0x14145da20`:

| Datos | Offset |
|---|---:|
| `GameWaitRoom` inline | manager+0x68 |
| `MapName` | manager+0xc8 |
| Team1List | manager+0x170 |
| Team2List | manager+0x180 |
| Spectators | manager+0x190 |

Campos de `RoomPlayer` relevantes:

```text
SlotIndex    +0x08  int8
UserLoginID  +0x10  FString
Nickname     +0x20  FString
IsHost       +0x40  bool
IsReady      +0x43  bool
IsPlaying    +0x44  bool
IsBot        +0x45  bool
BotHeroId    +0x48  int32
BotPosition  +0x4c  int32
Idp/IdpId/IdpNickname +0x50/+0x60/+0x70
```

`0x14145da20(...,1)` antes del viaje convierte los registros y conserva el estado. Después de cargar el mapa, la inicialización nativa `0x14187a360` comprueba:

```text
MatchmakingManager+0x178 == 5
room_manager+0x1f2 == 0
  -> 0x14145da20(room_manager,0)
```

El desensamblado `0x14187affd–0x14187b036` confirma esos guards. Después del creador llama a `0x140802e00`, stub vacío: el Pawn no se crea en ese punto.

### 5.2 AIController + PlayerState

Con `param_2=0`, `0x14145da20` recorre primero Team1 y después Team2. Crea un bot por cada registro `IsBot=true`; no rellena slots vacíos.

Para cada bot llega a:

```text
0x141616870
  -> validar HeroID mediante 0x1414edd90
  -> 0x1416162f0(world,team,HeroID,lane,botName,login,skin=0,class=0)
       SpawnActor(GameMode.Moba_AIController)
       InitPlayerState / OP_PlayerStateBP
       lock de héroe, skin default, equipo, carriles y nombre
       GameState.SpawnedPlayerAIControllers.append(AI)
```

`BotHeroId` debe ser válido; un HeroID inválido termina en FName cero y no produce el lock necesario. `BotPosition` es el carril recibido por el creador. Los textos de sala se usan para nombre/login; el helper tiene fallbacks nativos cuando las cadenas son demasiado cortas. Estos datos deben existir antes del arranque y del `SyncDraftState` correspondiente.

Esto demuestra un roster **explícito Custom**. No demuestra cantidad, equipos ni selección inicial para VSIA3.

## 6. Quién crea y posee el Pawn de cada bot

La cadena que faltaba en el informe anterior quedó cerrada:

```text
0x1416883e0  activación de ronda
  si param_2==0:
    0x141668260(...,0x5a,...)    // RoundStatus=90 Activated
    si el guard especial !=100:
      0x1416161b0(worldContext)
        leer GameState+0x5c8/+0x5d0
        para cada AOPPlayerAIController con OP_PlayerState:
          0x141616d40(AI,AI.TeamNum)
            si PS+0x450 ya tiene Character:
              reutilizar transform
              AController::Possess
            si no:
              SelectedHeroSkinID
              0x141713f60 SpawnUnit(skin,spawnTransform,args)
              callback 0x1415f8100:
                Pawn.AutoPossessAI=0
                ajustar identidad
                0x143585320 AController::Possess(AI,Pawn)
```

El spawner `0x141616d40` obtiene el punto mediante `0x141a58d60`, crea el héroe si no existe y enlaza PS/Pawn. `0x1415f8100` prueba la posesión del Pawn recién creado; no depende de que el CDO del héroe tenga `AutoPossessAI=Spawned`.

Después se aplica la cadena del informe anterior:

```text
AOPMobaAIController.OnPossess 0x14160bc90
  -> ReceivePossess del Blueprint
  -> BBFighter + BTAgentMobaLinner/Jungler
  -> subárbol skillBT del héroe
  -> RunBehaviorTree
```

La rama de spawn exige además `param_2==0` y que el campo `+0x823` sea distinto de 100. El valor 100 es compatible con una separación de tutorial, pero no se le asigna un nombre al campo sólo por esa coincidencia. La prueba runtime debe confirmar que este guard y las demás condiciones de mundo se cumplen para Custom.

Para el humano, el creador de Pawn es distinto: `JoinBattle` RPC122, implementación `0x14176a600`, exige PS no espectador, héroe lockeado y skin válida, y llama al mismo `SpawnUnit`. Los bots no necesitan emitir ese RPC: su alta colectiva es `0x1416161b0` en Activated90.

## 7. Mapa, GameMode y navegación compatibles

La elección respaldada para la prueba es:

```text
MapID/LevelFile: LV_Agolith_P
World'/Game/Maps/Agolith/LV_Agolith_P.LV_Agolith_P'
DT_Map fila 13: GameModeToUse=Custom
Mapa instalado: sí
```

`DT_Map` fila 9 es `Training_P`/Training y también está instalada; no tiene el productor Custom anterior. Las filas VS_AI conocidas apuntan a mapas ausentes y no resuelven el productor VSIA.

`LV_Agolith_P.WorldSettings` contiene:

```text
DefaultGameMode=/Game/InGame/Core/GameMode/OP_GameMode_NewAgora.OP_GameMode_NewAgora_C
NavigationSystemConfig=export131
```

El mapa incluye:

```text
NavigationSystemModuleConfig  export130
NavMeshBoundsVolume           export131
RecastNavMesh-Default         export160, serial 561218 bytes
WorldSettings                 export211
```

Jerarquía y CDO verificados con los assets extraídos de nuevo:

```text
OP_GameModeBP_C
  Moba_AIController=OPAIControllerMobaBP_C
  DefaultPawnClass=null
OP_BattleGameModeBP_C
  PlayerControllerClass=OP_PlayerControllerBP_C
  PlayerStateClass=OP_PlayerStateBP_C
OP_GameMode_NewAgora_C
  GameStateClass=OP_GameStateBP_NewAgora_C
```

`OP_GameStateBP_NewAgora` crea los managers nativos de unidades, spawns, round, daño, skills, inventario, stats y timers. Esto es la parte que el host nativo reutiliza y que una emulación Rust tendría que reconstruir.

### Ubergraphs consumidos completos

`OP_BattleGameModeBP`:

```text
ExecuteUbergraph: stored 159/159; logical 127/127
ReceiveBeginPlay: stored 14/14; logical 18/18
K2_PostLogin:     stored 48/48; logical 36/36
```

El grafo sólo despacha BeginPlay/PostLogin y comprueba `IsDedicatedServer`; no crea bots, no añade listen ni cambia el Pawn por defecto.

`LV_Agolith_P`:

```text
ExecuteUbergraph: stored 3103/3103; logical 2211/2211
```

Contiene lógica de nivel/UI y `RequestForceRoundStart`; no contiene `SpawnUnit`, `SpawnAIController`, `JoinBattle`, `Possess`, `ServerTravel` ni `ClientTravel`. La aparición de bots procede de la cadena nativa de las secciones 5–6.

Hashes relevantes:

```text
LV_Agolith_P.umap d669793e430fd332a8c38c54dc5b95313bfdfc45280aa662e4ee2ffca365d106
LV_Agolith_P.uexp 49dc15151f4adf86e55c382cb6870204ccd818cb85d2e42396a679642ddfdb45
OP_BattleGameModeBP.uasset 9495210fcc917fa06036acb8f412f169feeb62fc6c86fdba5c343f90389c4200
OP_BattleGameModeBP.uexp 7e9bddbca59107cf8ab9ecb37ab930b7a414d8727dd000ba3b049407e13284b5
OP_GameMode_NewAgora.uasset 62feede92b327173199d615b19d81228d7fba5f3c36fae9d93dcb773b7a6383b
OP_GameMode_NewAgora.uexp 2c48bc0c191241ae91f5c0e57700980040adf4281fa95cf2a525e9a73447cf5d
```

## 8. Primera prueba acotada propuesta

**Etiqueta:** candidata de integración Custom standalone, no secuencia oficial capturada y no VSIA.

### Entradas

- Un humano con sala Custom y equipo/héroe propios.
- Al menos un bot explícito en el equipo contrario para que la prueba incluya combate. Más bots sólo como registros explícitos; sin autocompletado.
- Por bot: `SlotIndex`, equipo, `IsBot=true`, `BotHeroId` válido y con Pawn/BT disponibles, `BotPosition`, y textos de sala necesarios.
- `MapName=LV_Agolith_P` para esta primera prueba standalone.
- Selección/lock del humano y avance nativo de draft hasta Activated90.

### Mensajes mínimos en la frontera Rust→cliente

La secuencia lógica es:

```text
custom_ls_gamestart request con pid
  <- ACK correlacionado, result=0
  <- custom_ls_gameStart_Not
       custom_ls_gameStart_Not=true
       UseDediServer=false
       gameWaitRoom actualizado, incluyendo MapName y bots explícitos
```

El estado de sala ya puede haber llegado en create/join/info; incluirlo de nuevo en la notificación es una forma de conservarlo, no un campo que el handler exija siempre. Para standalone no hace falta `force_join` ni endpoint. `0x14144e6e0` fija Custom5 internamente.

La adición de bots puede usar los protocolos salientes nativos ya identificados:

```text
custom_ls_slotchangebot {team_slot_type,slot_index,bot_hero_id,bot_position}
custom_ls_slotdeletebot {team_slot_type,slot_index}
```

Rust debe mantener el `gameWaitRoom` resultante y publicar sus cambios. Este informe no fija un ACK/fanout original nuevo para esos handlers.

### Qué ocurre después sin más Rust de gameplay

```text
viaje local -> GameMode NewAgora
  -> creación Custom de AI+PS antes de draft
  -> selección/lock humano
  -> Activated90
  -> SpawnAllAI + SpawnUnit + Possess
  -> BT, movimiento, habilidades y combate nativos
  -> JoinBattle humano
```

La validación visual debe confirmar por separado draft, Pawn bot, `BrainComponent` activo, movimiento, una habilidad y daño. La cadena estática no sustituye esa prueba.

## 9. Reutilización de la sala Rust actual

La base es reutilizable, pero el arranque actual no sirve sin una rama nueva:

1. `RoomPlayer` ya tiene y serializa `is_bot`, `bot_hero_id` y `bot_position` (`server/src/rooms.rs:157-174,1573-1575`).
2. `RoomPlayer::new` siempre fija `is_bot=false`, HeroID/posición cero (`rooms.rs:1553-1555`). No existe alta de bots ni handlers para los dos protocolos anteriores.
3. `gamestart` actual envía a todos (`rooms.rs:847-872`):
   ```text
   UseDediServer=true
   force_join={IP/puerto del UDP Rust}
   match_type=0
   ```
   Eso viaja al servidor Rust y no activa el host nativo.
4. Para la prueba standalone se necesita una política de arranque `native_local_custom` que envíe al host `UseDediServer:false` y conserve el roster/MapName. No hace falta tocar el UDP Rust para esta prueba.
5. El frontal ya implementa `ls_add` con `no_add:true`: valida `pid` y devuelve `{"Protocol":"ls_add","ack":pid}` (`server/src/overprime.rs:410-417`). Es reutilizable si el host local emite esa variante. Otros tipos de `ls_add` no quedan cubiertos por ese handler.

**Mínimo de cambios futuros:** estado/handlers de bots Custom y una rama de gamestart local. No se identificó un parche cliente necesario para standalone. La implementación y el despliegue quedan fuera de esta tarea.

## 10. Red con amigos

Para una fase listen posterior:

- Sólo el host debe cargar el mundo autoritativo con opción `listen` y crear los bots. Los amigos serán `NM_Client`; recibirán los Pawn/IA replicados y no ejecutarán cerebros locales.
- El host necesita un NetDriver realmente enlazado y un endpoint alcanzable. La captura tutorial `gameport=7777` no prueba el puerto de una futura partida Custom listen.
- Los clientes podrían viajar al endpoint del host mediante `force_join`; el endpoint actual de `rooms.rs` apunta al UDP Rust y tendría que sustituirse por el endpoint real del host en esa política.
- El fanout original host/resto y las opciones de autenticación del listener nativo no quedaron determinados. La sesión frontal Rust no autentica automáticamente una conexión Unreal al host nativo.
- El UDP Rust activo ya ocupa 7777. Una prueba listen debe coordinar puertos/procesos para evitar colisión; esta tarea no detuvo ninguno.
- LAN exige IP alcanzable y firewall; Internet añade NAT/port forwarding y conectividad real. No hay evidencia para prometer partidas Internet.
- Cada instalación necesita su propia identidad/GUID y los mismos assets/versión. No se validó una sesión multipersona.

El siguiente bloqueo concreto para amigos es cerrar el URL final listen sin romper la configuración Custom y observar el NetDriver/handshake nativo. No hace falta reabrir la IA de cliente.

## 11. Validaciones y fallos corregidos

- Todas las funciones nuevas citadas tienen `Status: ok`; logs con `-noanalysis -readOnly` y descarte de cambios.
- `spawnunit-callers.tsv` localizó los dos spawners contiguos al creador AI+PS. Después se identificó su activador colectivo y su llamador de ronda.
- `0x141616263` resultó ser un fragmento `.pdata` dentro de una función mayor. El desensamblado encontró la entrada real `0x1416161b0`; no se usa el fragmento con registros no inicializados como evidencia independiente.
- La primera base de vtable usada para ClientTravel estaba desplazada. Se corrigió con `JoinBattle+0x10e0` y la base `0x144bbf7b0`; la evidencia final usa `0x14386a050`, no los destinos descartados.
- Los textos `UsedCheatCommands` y `listen` cerraron la condición de Browse; no se infirió el significado del flag sólo por su dirección.
- Los seis archivos GameMode se extrajeron de nuevo del PAK y los hashes de Battle/NewAgora coinciden con los usados para bytecode.
- Consumos exactos: BattleGameMode `159/159`, `14/14`, `48/48`; Agolith `3103/3103`.
- No se ejecutó Cargo, cliente, UI, sockets ni servicios. Las sondas de parsing se compilaron únicamente bajo `server/target/agent-bot-listen-host`.

Comandos representativos:

```bash
analyzeHeadless .../parallel-project OverprimeParallel \
  -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly \
  -postScript DecompileDiscoveredFunctionsAt <salida> <direcciones>

RosterPakExtract <pak-local> assets/pak-extract.tsv <offset> <archivo> ...
parse_properties <uexp> <names> <inicio> <tamaño> <salida>
bytecode <uexp> <names> <imports> <exports> <inicio> <script> <stored> <logical> ...
```

## 12. Handoff al orquestador

1. **Priorizar host nativo Custom standalone.** Es la ruta con menor superficie de integración y conserva la IA/combate reales. La primera entrega de código debería limitarse a bots explícitos en sala y arranque `UseDediServer:false`.
2. **No presentarla como VSIA.** El creador localizado es Custom5 y los bots son los registros de sala. VSIA3 sigue sin productor inicial demostrado.
3. **Preparar una prueba manual única:** humano + enemigo bot en Agolith; verificar viaje, draft, Activated90, spawn, posesión/BT, movimiento, habilidad y daño. Conservar capturas y logs.
4. **Si la ruta standalone falla:** capturar el último punto —viaje, `0x14187a360`, `0x1416883e0`, `0x1416161b0`, `SpawnUnit` o `Possess`— antes de añadir lógica. El siguiente dato útil sería runtime de esos guards, no otro roster supuesto.
5. **Después, listen/LAN:** cerrar `MapName` frente al URL final, NetDriver y autenticación; separar los mensajes host/clientes. No desplegar Internet directamente.
6. **Rust emulación:** mantenerla como alternativa de mayor alcance si el host nativo no puede integrarse. La evidencia actual no justifica elegir ese coste antes de probar el camino Custom standalone.

## 13. Limpieza

Los artefactos están sólo en `analysis-match-start/agent-bot-listen-host/` y la compilación temporal en `server/target/agent-bot-listen-host/`. Ejecutables/PDB y el target temporal se eliminan al finalizar. No se crearon índices PAK completos, procesos, capturas, estados durables, lanzadores ni parches. Se conservan decompilaciones, scripts/tablas, assets y logs citados.
