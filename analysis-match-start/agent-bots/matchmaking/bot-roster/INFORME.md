# VS_AI `Legacy_NewAgora` / `EHST_None0`: roster, bots y `SyncDraftState21`

## Resultado

1. `0x141674ac0`, ejecutado en `AllConnected10`, **no crea ni completa jugadores**. Lee el `GameState.PlayerArray` existente, separa los PS con `TeamNum==1/2`, construye `DraftStateInfo`, emite `SyncDraftState21` y pasa a `SelectDesiredPosition20`. No valida un mínimo de jugadores ni rellena equipos.
2. En VS_AI con `GameModeType=3` y `HeroSelectionType=EHST_None=0`, `0x14168afc0` devuelve false. Por ello se omite la rama especial de equipos y se conserva el orden de inserción de `PlayerArray` dentro de cada equipo.
3. `RoundHandler` **no selecciona héroe ni hace lock de bots en esta configuración**. La selección automática de `0x141676b60 -> 0x1414e2240` exige `HeroSelectionType==3` o modo `8/9`. En `VS_AI/None0`, `all_locked` significa únicamente «ningún humano válido queda sin lock».
4. El creador completo de bots localizado, `0x1416162f0`, sí crea `AOPPlayerAIController + AOP_PlayerState`, asigna equipo, carriles, IDs, nombre, héroe, skin y lock, y añade el controller a `GameState+0x5c8`. Sus rutas de inicialización localizadas son custom=5 o clonación de un `AOP_Character`; no demuestran el roster de VS_AI=3.
5. No se encontró en `ParagonClient-Win64-Shipping.exe` una cadena de creación inicial específica de VS_AI=3. Por tanto, **no quedan determinados el número real de bots, su distribución, nombres, HeroIDs ni PlayerIDs para uno o varios humanos**. `MaxTeamLimit=5`, `GameTeamRuleValue=5`, `num_players=5` y las 25 filas de `DT_AIPlayer` no prueban un 5v5 ni una regla de relleno.

Consecuencia implementable: todos los PS que deban aparecer en el `SyncDraftState21` inicial tienen que existir y estar insertados en `PlayerArray` antes de ejecutar la sincronización de `AllConnected10`. Un bot creado después no entra en ese DraftState inicial.

## 1. Línea temporal cerrada

```text
login humano / creación de AIController según la ruta de origen
  -> InitPlayerState
  -> spawn de OP_PlayerState
  -> APlayerState.BeginPlay
       -> GameState.AddPlayerState(PS)
       -> AddUnique(GameState+0x238, PS)

Waiting0
  -> SyncGameModeType23(VS_AI=3)
AllConnected10
  -> 0x141674ac0
       -> leer PlayerArray actual
       -> T1 = PS con PS+0x42a == 1
       -> T2 = PS con PS+0x42a == 2
       -> PS.MMR=-1 para cada bot válido recorrido
       -> construir DraftStateInfo en RoundHandler+0x2a0
       -> SyncDraftState21
       -> SetRoundStatus(20)
SelectDesiredPosition20
  -> SelectDesiredPositionWaiting25
Picking50
  -> locks humanos
  -> VS_AI/None0: cuando todos los humanos válidos están lockeados,
     RoundStartTimerCountdown = DraftTimer_AllReady (5 en el INI local)
```

No hay una etapa posterior en `0x141674ac0` que añada los PS que faltaran.

## 2. Offsets y campos utilizados

| Objeto | Offset | Significado comprobado |
|---|---:|---|
| GameState | `+0x238/+0x240/+0x244` | `PlayerArray`: data/count/capacity |
| GameState | `+0x280` | `RoundHandlerComponent` |
| GameState | `+0x368` | `HeroSelectionType`; VS_AI estudiado usa 0 |
| GameState | `+0x5c8/+0x5d0/+0x5d4` | `SpawnedPlayerAIControllers` |
| GameMode | `+0x318` | `Moba_AIController` |
| GameMode | `+0x320` | `Fighter_AIController` |
| GameMode | `+0x328` | `StayHome_AIController` |
| RoundHandler | `+0x118` | backlink a GameState |
| RoundHandler | `+0x188` | countdown |
| RoundHandler | `+0x1f8` | `RoundStatus` |
| RoundHandler | `+0x2a0` | `DraftStateInfo` |
| RoundHandler | `+0x300/+0x308/+0x30c` | array T1: data/count/capacity |
| RoundHandler | `+0x310/+0x318/+0x31c` | array T2: data/count/capacity |
| PlayerState | `+0x0e0` | `Owner` |
| PlayerState | `+0x224` | `PlayerId` |
| PlayerState | `+0x22a bit 0x08` | `bIsABot` |
| PlayerState | `+0x22a bit 0x20` | `bIsInactive`; impide el alta en PlayerArray |
| PlayerState | `+0x250` | `UniqueId` |
| PlayerState | `+0x300` | `PlayerNamePrivate` |
| PlayerState | `+0x328` | `ClientLoginID` |
| PlayerState | `+0x340` | `MMR`; el productor pone -1 a bots |
| PlayerState | `+0x42a` | `TeamNum` |
| PlayerState | `+0x459` | flag de espectador consultado por draft/selección |
| PlayerState | `+0x5cc` | `SelectedHeroID` |
| PlayerState | `+0x5d4` | `SelectedHeroSkinID` |
| PlayerState | `+0x5dc` | `bIsHeroLockIn` |
| PlayerState | `+0x5ec` | `DesiredLanePosition` |
| PlayerState | `+0x5ed` | `SelectedLanePosition` |
| PlayerState | `+0x738` | texto usado como `PlayerBotName` para bots |
| AOPPlayerAIController | `+0x228` | PlayerState |
| AOPPlayerAIController | `+0x3dc` | HeroID copiado por el creador genérico |
| AOPPlayerAIController | `+0x3e4` | TeamNum copiado por el creador genérico |
| OP_DataManager | `+0x2248` | `PlayerBotDataTable` |

Fuentes principales: `core-memory.tsv`, `gamemode-ai-properties.tsv`, `decompiled-spawn1/1416162f0.c` y `decompiled-round-original/`.

## 3. Alta en `GameState.PlayerArray`

La validación sobre el proyecto original terminó en `decompiled-player-array-original/`:

```c
APlayerState_BeginPlay_0x1438ae540(PS):
    Actor_BeginPlay(PS)
    if PS.World.GameState != null:
        PS.World.GameState.AddPlayerState(PS)

AddPlayerState_0x14360fda0(GameState, PS):
    if (PS.flags_22a & 0x20) == 0:       // no inactivo
        AddUnique_0x140ae56b0(GameState + 0x238, PS)

AddUnique:
    si el puntero ya existe: devolver su índice
    si no: append al final
```

`PlayerArray` no tiene serialización RepLayout propia. En cliente, cada PS abierto ejecuta el mismo alta local durante su ciclo de vida. Para Rust hay que abrir GameState antes que los PS y después abrir/exportar cada PS; no hay que inventar un array serializado en canal 2.

`BeginPlay` también deriva `bIsABot` según el Owner. Además, el creador genérico de bots ejecuta explícitamente el setter `0x1438b2a10(PS,1)`:

```asm
AND byte ptr [PS+0x22a], 0xf7
SHL DL, 3
OR  byte ptr [PS+0x22a], DL
```

El PC humano limpia ese bit en `0x1417687d0`. El flag de espectador `+0x459` parte a cero en el CDO; la rama de espectador humano lo pone a 1 y asigna equipo 5.

## 4. Productor de roster en `AllConnected10`

Pseudocódigo fiel de `decompiled-round-original/141674ac0.c`:

```text
T1.clear(); T2.clear()                 // arrays persistentes RH+0x300/+0x310

for PS in GameState.PlayerArray:       // orden de inserción
    if PS == null: continue
    if PS no es AOP_PlayerState: continue
    if PS está pendiente de eliminación: continue

    if PS.bIsABot:
        PS.MMR = -1                    // PS+0x340

    if PS.TeamNum == 1:
        T1.append(PS)
    else if PS.TeamNum == 2:
        T2.append(PS)
    else:
        omitir                         // incluye TeamNum 0 y 5

special = FUN_14168afc0(RoundHandler)
if special:
    mezcla y preparación especial de equipos
else:
    StartTeam = 1                      // camino VS_AI/None0

DraftStateInfo = constructor_0x14143bf80(T1, T2)
DraftStateInfo.IsSet = true
DraftStep = 0
IsPreparing = false
SyncDraftState21(DraftStateInfo)
SetRoundStatus(special ? 30 : 20)
```

No hay comprobación de 5, 10 o equipos equilibrados. Un array incompleto se serializa igualmente.

## 5. Creador genérico de AIController + PlayerState

### 5.1 Firma y defaults

`decompiled-spawn1/1416162f0.c` recibe, tras resolver sus wrappers:

```text
contexto/mundo
TeamNum                  param_2, byte bajo
HeroID                   param_3, FName
posición de carril       param_4, byte
PlayerBotName explícito  param_5, FString
ClientLoginID explícito  param_6, FString
HeroSkinID               param_7, FName
AIControllerClass        param_8; si es null, GameMode+0x318 Moba_AIController
```

`0x141616870` valida el HeroID recibido mediante `0x1414edd90`; si falla, usa FName cero. Después llama al creador con skin y clase nulas, por lo que se usan la skin por defecto y `Moba_AIController`.

El CDO de `OP_GameModeBP` fija:

```text
Moba_AIController    = /Game/InGame/AI/MobaPlayer/OPAIControllerMobaBP.OPAIControllerMobaBP_C
Fighter_AIController = /Game/InGame/AI/StreetFighter/OPAIControllerFighterBP.OPAIControllerFighterBP_C
StayHome_AIController= /Game/InGame/AI/StayHome/StayHomeAIControllerBP.StayHomeAIControllerBP_C
```

### 5.2 Pseudocódigo del creador

```text
AI = SpawnActor(AIControllerClass)
PS = AI.PlayerState                  // InitPlayerState lo crea durante el spawn
if PS es AOP_PlayerState válido:
    PS.DesiredLanePosition  = lane       // +0x5ec
    PS.SelectedLanePosition = lane       // +0x5ed
    PS.SetTeamNum(TeamNum)               // +0x42a, setter 0x1417aa470

    PS.PlayerId = GameState.PlayerArray.ArrayNum
                                           // lectura exacta de GameState+0x240
    if explicit_login.length < 2:
        PS.ClientLoginID = format("%d%d", TeamNum, PS.PlayerId)
    else:
        PS.ClientLoginID = explicit_login
    PS.OnChangeClientLoginID(PS.ClientLoginID)

    PS.SetSelectedHero(HeroID, lock=true)  // 0x1417aa070; no hace nada si HeroID==0
    PS.SetSelectedHeroSkin(HeroSkinID)     // cero no sustituye la default válida
    PS.SetIsABot(true)                     // bit 0x08 de +0x22a
    PS.SetUseCustomPlayerNames(true)       // writer 0x141af1db0; FName 0x144cd79a0

    if explicit_bot_name.length < 2:
        PS.SetPlayerBotName(BotNameForHero(PS.SelectedHeroID))
    else:
        PS.SetPlayerBotName(FText.FromString(explicit_bot_name))

    RoundHandler.RegisterBotName(TeamNum, PS.GetPlayerName()) // 0x141662620
    AI.HeroID = HeroID                    // +0x3dc

AI.TeamNum = TeamNum                      // +0x3e4
GameState.SpawnedPlayerAIControllers.append(AI)
return AI
```

El `SetSelectedHero(...,true)` escribe HeroID/lock y calcula la skin default en `0x1417aa360`. Con HeroID inválido/cero no debe suponerse un lock válido.

Durante `AIController.InitPlayerState`, `0x141768810` reconoce `AOPPlayerAIController` y llama a `0x141763280` con el literal `USER_LOGIN_ID`. Después de que `SpawnActor` devuelve el AI, el creador anterior sobrescribe `PS+0x328` con el login explícito o con `%d%d`. `USER_LOGIN_ID` es un valor temporal de inicialización, no el ID final demostrado de todos los bots.

`0x141a581c0` construye el nombre con la clave `CHAR.Bot_Hero_Name` y el texto del héroe obtenido del DataManager. Si no puede resolverlo, usa `CHAR.Bot_Default_Name`. La cadena localizada final depende del idioma/runtime. `GetPlayerName` de un bot devuelve el texto de `PS+0x738`; para humanos usa el nombre normal.

El helper no asigna `UniqueId`; tampoco convierte el valor de `PlayerId` en el contador humano global iniciado en 256. Son fuentes de ID distintas.

### 5.3 Alcance de las rutas que lo invocan

- `0x14145da20` recorre registros de sala de `0x80` bytes en `manager+0xb0/+0xb8` y `+0xc0/+0xc8`. Crea un bot por registro marcado como bot, primero T1 y después T2, usando los HeroID/nombres/login ya presentes en esos registros. No rellena slots por cuenta propia.
- `0x14187a360` sólo llama a `0x14145da20(...,0)` cuando `MatchmakingManager+0x178 == 5`. Es custom, no VS_AI=3.
- `0x14144e6e0` usa `0x14145da20(...,1)`, fija modo 5 y viaja; ese argumento evita el spawn en esa fase.
- `SpawnLocalAIController`, entrada completa `0x141261240`, requiere un `AOP_Character` existente y copia su equipo/héroe/skin. Usa el literal `STAICONTROLLER`; no es una creación inicial de roster.
- `0x1416187b0` crea `StayHome_AIController` para tomar un Character/PS ya existentes y marca ese PS como bot. Tampoco crea el roster inicial.

Estas funciones documentan el formato de un bot completo, pero no justifican copiar su cantidad o distribución a VS_AI.

## 6. Héroe, lock y `all_locked` en VS_AI/None0

### 6.1 Condición exacta

En `Picking50`, `decompiled-round-original/141676b60.c` hace:

```text
all_human_locked = true
for PS in GameState.PlayerArray:
    if PS no es AOP_PlayerState válido o está pendiente de eliminación:
        continue
    if PS.spectator_459 != 0:
        continue
    if (PS.flags_22a & 0x08) != 0:
        continue                          // bot
    if PS.bIsHeroLockIn == 0:
        all_human_locked = false
        break

if GameModeType != 2:
    if HeroSelectionType == 3 || GameModeType == 8 || GameModeType == 9:
        if !all_human_locked: return
        seleccionar/lock de bots mediante 0x1414e2240
    else:
        if !all_human_locked: return

if HeroSelectionType == 3:
    return
RoundStartTimerCountdown = DraftTimer_AllReady   // 5 localmente
```

Para VS_AI=3/None0 se ejecuta el `else`: no hay selección de bots. Uno o varios humanos se comportan así:

| Estado | Resultado |
|---|---|
| 1 humano válido sin lock | countdown no cambia a 5 |
| 1 humano válido con lock | countdown=5, independientemente de bots o sus locks |
| H humanos; queda al menos uno sin lock | retorno sin all-ready |
| H humanos; el último hace lock | countdown=5 |
| bots sin lock | ignorados por la condición |
| espectadores | ignorados por la condición |

La comprobación es vacuamente verdadera sin humanos; ese caso no demuestra una partida válida.

Un lock recibido en `Waiting0` no ejecuta esta transición. El evento exige `Picking50` o `Drafting60`.

### 6.2 Timeout de Picking

`0x141676820` tampoco completa bots en VS_AI/None0. En la rama usada por modo 3 recorre PS sin lock, no espectadores, cuyo Owner sea `AOP_PlayerController`; con el roster normal ese filtro selecciona humanos mediante su héroe preseleccionado/recomendado. Después pasa a `SelectSkin70`.

La selección de `RandomSkins` para bots al entrar en 70 está limitada a modos 8/9. No debe copiarse a VS_AI=3.

### 6.3 Selector `DT_AIPlayer`: útil, pero fuera de None0

`0x1414e2240` y `0x141537630` quedaron decompilados en `decompiled-selection/`. El layout de fila es:

```text
row+0x08 HeroID (FName)
row+0x10 MainPosition (byte)
row+0x11 SubPosition (byte)
row+0x18/+0x20 RandomSkins (TArray<FName>)
```

El selector filtra HeroIDs ya usados y, si la posición no es cero, exige MainPosition o SubPosition. Elimina duplicados, mezcla con CRT `rand()` y devuelve el primer candidato. Con `n>1` ejecuta el bucle de mezcla n veces, incluida la última iteración de rango 1; con un candidato no llama a `rand()`. Sin candidatos devuelve FName cero.

Esta lógica puede utilizarse al reproducir HST3 o modos 8/9. No es una justificación para elegir héroes VS_AI/None0 desde Rust.

## 7. Evidencia de assets

- `DT_Map` fila 7: `Legacy_NewAgora`, `GameModeToUse=VS_AI(3)`, `HeroSelectionType=None(0)`, `MaxTeamLimit=5`, `GameTeamRuleValue=5`. Los dos últimos valores son límites/regla de configuración; no aparecen como contador de creación en `0x141674ac0`.
- `OPDataManagerBP` CDO, propiedad en offset serial 3813: `PlayerBotDataTable` apunta al import -5 `DT_AIPlayer (DataTable)`. El parser consumió 128 propiedades y dejó `remaining_bytes=0`.
- `DT_AIPlayer` contiene 25 filas reales, ya catalogadas en `../../bot-catalog.tsv`. Es el catálogo del selector anterior, no una lista de instancias de una partida.
- `DefaultGame.ini` y `DefaultEngine.ini` extraídos no aportan una regla de cantidad/distribución VS_AI.
- El `num_players=5` frontal procede de la configuración de matchmaking. No se lee como número de bots en el productor de DraftState.

## 8. Vectores de roster que sí pueden fijarse

No hay un vector oficial numérico de uno o varios humanos sin conocer los PS runtime. Sí quedan fijados estos controles del productor:

```text
Entrada general, en orden real de PlayerArray:
P = [(PS_1, team_1), ..., (PS_n, team_n)]

T1 = subsecuencia de P con team=1
T2 = subsecuencia de P con team=2
SyncDraftState21 = initial_vs_ai_draft_state(T1, T2)
```

Controles:

| Caso | T1 | T2 | Resultado/alcance |
|---|---|---|---|
| Un humano, TeamNum1, cero bots | `[H]` | `[]` | RPC21 con una sola referencia; control degenerado, no roster original probado |
| Un humano, TeamNum2, cero bots | `[]` | `[H]` | Igual, en T2 |
| H humanos, cero bots | humanos con team1 | humanos con team2 | No se crea ningún bot adicional |
| H humanos + B bots ya presentes | subsecuencia team1 de H+B | subsecuencia team2 de H+B | Fórmula válida; B sigue siendo dato runtime |
| PS TeamNum0/5 o inactivo | no entra por filtro/alta | no entra por filtro/alta | No completar equipos con esas entradas |

En el creador custom, si el array previo es `P` y las listas de sala contienen bots `B1` y `B2`, el orden de creación es `P -> B1 en orden de sala -> B2 en orden de sala`. El alta concreta en PlayerArray sigue dependiendo de que cada spawn complete BeginPlay.

No se generan vectores hex: los NetGUIDs de PS y los FName mappings son runtime y los valores concretos de héroe/nombre tampoco están determinados.

## 9. Próximos pasos concretos para Rust

### Implementación segura ya acotada

1. Mantener un roster autoritativo compartido de partida, en orden de alta, por encima de las conexiones individuales. Cada entrada necesita PS/NetGUID, humano/bot, activo, espectador, equipo, PlayerId, ClientLoginID, PlayerBotName, carriles, héroe, skin y lock.
2. Antes de `RoundMatch::synchronize_draft` (`server/src/round_match.rs:129-147`), congelar ese roster y convertirlo a `DraftRosterEntry` conservando el orden. Reutilizar `initial_vs_ai_draft_state_from_roster` de `server/src/draft_state.rs`; ese archivo no requiere cambios para este trabajo.
3. Abrir GameState y exportar todos los PS antes de RPC21. Mantener `bIsABot`, `TeamNum`, espectador e inactivo coherentes en el estado autoritativo y en la replicación. No serializar `PlayerArray` como propiedad nueva.
4. Para VS_AI/None0, alimentar `RoundMatch::set_all_locked` con `all_human_locked`, no con «todos los PS» ni «todos los bots». No invocar el selector `DT_AIPlayer` al último lock humano en esta configuración.
5. Los bots que se incluyan deben llegar con los datos de creación necesarios. Mientras la fuente oficial VS_AI siga desconocida, el integrador debe recibir ese roster explícitamente o detenerse con un error de configuración antes de RPC21; una regla `5-H + 5` sería inventada.
6. Para héroe/skin/lock usar el estado autoritativo y las RPC/sincronización de PS ya identificadas. No inventar comandos RepLayout para campos que no los tienen ni suponer que emitir RPC21 crea actores.

### Evidencia externa necesaria para fijar el roster oficial

1. Analizar el GameMode del servidor dedicado original si está disponible; el binario cliente analizado no muestra el productor VS_AI=3.
2. En una sesión original, registrar al entrar en `0x141674ac0`: orden de PlayerArray, Owner, TeamNum, flags `+0x22a/+0x459`, PlayerId, UniqueId, ClientLoginID, PlayerBotName, carriles, héroe/skin/lock y NetGUID. Repetir con 1, 2 y 5 humanos.
3. Capturar el call stack de `0x1416162f0`/`0x1436ebcb0` y de `0x14360fda0` para identificar el creador y el momento exacto respecto de RPC21.
4. Con esos datos, añadir pruebas Rust de uno/varios humanos, equipos 1/2, espectadores, inactivos, orden de inserción y bots prelockeados. El caso vacío debe distinguirse de una partida válida: el nativo lo serializa, mientras `RoundMatch` actual devuelve `EmptyRoster`.

## 10. Verificación y límites

- Todas las pasadas nuevas usaron `OverprimeParallel`, `ParagonClient-Win64-Shipping.exe`, `-noanalysis -readOnly` y scripts propios de este directorio. Los `summary.tsv` finales usados tienen estado `ok`; los logs terminan con `Discarding changes` cuando la decompilación creó funciones temporales.
- Un primer lote amplio se detuvo por stall y no se usa como evidencia. Los lotes pequeños posteriores terminaron correctamente.
- La extracción del pak validó SHA-1 del índice y del directorio. Los hashes SHA-256 de los cuatro archivos extraídos están en `assets/pak-extract.tsv`.
- No se ejecutó UI/cliente, no se descargó contenido, no se instalaron dependencias y no se modificó producción ni `server/src/draft_state.rs`.
- No se compilaron sondas ni se generaron ejecutables. Los artefactos son fuentes Java, decompilaciones, tablas y assets de evidencia bajo este directorio.
- Límite principal: cantidad, equipos, nombres, IDs, héroes y instante de creación del roster VS_AI=3 original siguen sin determinar. El informe no sustituye esos datos por una composición 5v5 habitual.
