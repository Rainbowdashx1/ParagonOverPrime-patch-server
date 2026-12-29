# Runtime de bots Moba: spawn, posesión, BehaviorTree y autoridad

## Resultado y etiquetas

**Investigación:** quedó cerrada la cadena nativa desde un Pawn hasta la selección y arranque de los árboles Moba, sus assets de combate y las diferencias entre autoridad y cliente replicado. No se implementó comportamiento.

**Conclusión práctica:** abrir/replicar `OPAIControllerMobaBP_C + OP_PlayerStateBP_C + Pawn` en un cliente conectado a Rust **no activa el cerebro**. En esa recepción se crean/enlazan actores, pero `OnRep_Pawn` y `OnRep_Controller` no llaman a `OnPossess`; `BrainComponent` y `Blackboard` no son propiedades replicadas; y el autoposesionador nativo sale en `NM_Client`.

La ruta nativa candidata para reutilizar el comportamiento real es un **host standalone o listen server**, con un mundo autoritativo y posesión de un Pawn Moba. Ese código está presente en el binario cliente. Es una candidata estática: no se lanzó ni se validó una partida listen/local. El cliente que viaja al servidor Rust actual funciona como `NM_Client`, por lo que no obtiene esta ruta por el solo hecho de recibir actores.

Para un servidor Rust remoto hay dos alternativas de arquitectura:

1. Integrar un host nativo standalone/listen que ejecute el mundo y la IA originales, y replicar el resultado a los clientes. Conserva el comportamiento de los assets, pero su arranque/integración con el flujo actual todavía debe construirse y validarse.
2. Mantener a Rust como autoridad y emular posesión, blackboard, árboles/tareas, navegación, percepción, movimiento, habilidades y combate. Esto encaja con la arquitectura actual, pero requiere mucho más que identidad/draft y no debe sustituirse por una política de bots inventada.

No hay etiqueta **Fuente**, **Desplegado** ni **Visual**. No se editó producción, no se ejecutó Paragon/UI, no se iniciaron ni detuvieron servicios y no se desplegó nada.

## 1. Alcance y archivos

Entrega exclusiva:

- `analysis-match-start/agent-bot-ai-runtime/INFORME.md`: este informe.
- El mismo directorio: scripts reproducibles, decompilaciones, tablas nativas, assets extraídos, bytecode, vectores de consumo y logs.

Se leyeron los informes previos de `agent-explicit-bot-replication`, `agent-bots/matchmaking/bot-roster`, posesión/Pawn y los documentos de estado. No se modificó `server/src/bot_replication.rs` ni el trabajo de identidad/draft del otro agente. Tampoco se editaron documentos compartidos de `docs/`.

## 2. Procedencia y compatibilidad de la evidencia

Todas las pasadas nativas nuevas usaron:

```text
Ghidra: OverprimeParallel
Programa: ParagonClient-Win64-Shipping.exe
Flags: -noanalysis -readOnly
MD5 del programa Ghidra: ca6d010b79ccb2020a5a21df23d90c68
SHA-256 del programa Ghidra: 36b26c91f313e57dfe4585c854ea639687a1d0e566c71779474b951250747b6f
```

Véase `native/inspect/program-metadata.tsv`. El `.exe.original` instalado tiene SHA-256 `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4`. Son procedencias distintas: las direcciones nuevas de este informe pertenecen a **OverprimeParallel/36b26c91…** y no deben utilizarse como offsets de parcheo sobre otro binario sin revalidación.

PAK local leído:

```text
E:/SteamLibrary/steamapps/common/Overprime/Overprime/Content/Paks/pakchunk0-WindowsClient.pak
SHA-256: 9e68b40fe3d76a3f59e80007ba8497cdca696840f034cc0209b6bd45630e63fb
Versión 11; 135882 archivos; índice y directorio SHA-1 correctos
```

Los hashes de cada `.uasset/.uexp` están completos en `assets/pak-extract.tsv`. El Moba extraído coincide con el del trabajo anterior: `.uasset 18417804…`, `.uexp d9484213…`.

## 3. Cadena demostrada de spawn y posesión

### 3.1 El creador de identidad no crea el personaje

El creador ya conocido `0x1416162f0` hace:

```text
SpawnActor(AIControllerClass)
  -> InitPlayerState / OP_PlayerState
  -> identidad, héroe/skin, equipo, carriles, nombre y lock
  -> GameState.SpawnedPlayerAIControllers.append(AI)
```

`GameState+0x5c8/+0x5d0` es `SpawnedPlayerAIControllers`; `GameMode+0x318/+0x320/+0x328` contiene Moba/Fighter/StayHome. Este helper **no crea un Pawn ni llama a `Possess`**. Por tanto, la réplica del agente88 termina en identidad/draft y no puede producir por sí sola aparición o IA en partida.

### 3.2 Ruta `AutoPossessAI`

`APawn::PostInitializeComponents`, entrada `0x143822c10`, slot `Pawn+0x490`, evalúa `AutoPossessAI` en `Pawn+0x231` y llama al slot `Pawn+0x710` cuando se cumplen las condiciones.

Condiciones demostradas:

- `AutoPossessPlayer` debe ser cero.
- `AutoPossessAI != Disabled(0)`.
- `Pawn.Controller` (`+0x258`) debe ser nulo.
- `GetNetMode()!=3` (`NM_Client`).
- `PlacedInWorld(1)`: exige el estado de mundo comprobado en `World+0x10d & 0x10`.
- `Spawned(2)`: exige lo contrario, el alta runtime sin ese estado de colocado en mundo.
- `PlacedInWorldOrSpawned(3)`: admite ambos.

`APawn::SpawnDefaultController`, entrada `0x143827f80`, vuelve a comprobar:

```text
Controller == null
GetNetMode() != NM_Client
AIControllerClass (Pawn+0x238) válido y subclase de AController
  -> SpawnActor(AIControllerClass, transform del Pawn)   // 0x1436ebcb0
  -> AController::Possess(Pawn)                           // 0x143585320
```

El constructor base de `APawn`, `0x143b9be00`, escribe `AutoPossessAI=1`. Esto no prueba el valor final de todos los héroes ni una `AIControllerClass` concreta válida: hay que comprobar el CDO del Pawn elegido o asignar explícitamente esos campos en una integración nativa. Una ruta explícita `SpawnActor(AIController)` + `Possess(Pawn)` evita depender de `AutoPossessAI`.

### 3.3 Guard de autoridad en `Possess`

La implementación pública `AController::Possess` llega a `0x143585320`. Su guard es:

```c
if (((flags_at_controller_0x294 & 4) == 0) && (Role_at_0xf0 != 3)) {
    // rama de diagnóstico; no ejecuta la posesión normal
} else {
    // conserva estado anterior y llama al virtual Controller+0x6e8
}
```

`Role==3` es autoridad. El bit excepcional de `+0x294` no se nombró por falta de evidencia suficiente. En la ruta automática, `SpawnDefaultController` ya impide `NM_Client`, de modo que no hay una excepción cliente demostrada.

## 4. Arranque del cerebro

### 4.1 `AAIController::OnPossess` y sustituciones Moba/Player

Las vtables volcadas están en `native/inspect/controller-vtables.tsv`:

| Clase | Vtable | Slot `+0x6e8` | Función |
|---|---:|---:|---:|
| `AAIController` | `0x14567af30` | `+0x6e8` | `0x143d8fac0` |
| `AOPPlayerAIController` | `0x144ba2a28` | `+0x6e8` | `0x14160c600` |
| `AOPMobaAIController` | `0x144e057e8` | `+0x6e8` | `0x14160bc90` |

La herencia se confirmó también en los getters/constructores:

```text
AOPMobaAIController     size 0x488; getter 0x141b98df0; ctor 0x141b99220
  -> AOPPlayerAIController size 0x478; getter 0x141baed60; ctor 0x141bad7f0
     -> AAIController       size 0x328; getter 0x143e002e0; ctor 0x143dffc50
```

`0x143d8fac0` llama a la base y, con Pawn válido:

- configura `PathFollowingComponent`;
- registra/inicializa percepción y el componente de gameplay tasks;
- si `bStartAILogicOnPossess` (`AI+0x2d0`, bit `1`) está activo y `BrainComponent` (`AI+0x2e0`) existe, llama a `BrainComponent+0x410` (`StartLogic`).

Las versiones Player/Moba llaman primero a esa base. Moba añade inicialización de Character/PlayerState, equipo, héroe, carriles, blackboard y tareas propias. La limpieza de unpossess detiene path following y, cuando corresponde, la lógica del cerebro.

### 4.2 `RunBehaviorTree`, `UseBlackboard` y `StartLogic`

La cadena de registros nativos quedó resuelta sin confundir getters de `UFunction` con implementaciones:

| Función | Entrada/thunk | Destino real |
|---|---:|---:|
| `AAIController::RunBehaviorTree` | `0x143e02480` | virtual `AI+0x7c8` -> `0x143d95870` |
| `AAIController::UseBlackboard` | `0x143e02e60` | `0x143d9afa0` |
| `UBrainComponent::StartLogic` | `0x143ac7140` | virtual `Brain+0x410` |
| `UBehaviorTreeComponent::StartLogic` | vtable `0x14567c638+0x410` | `0x143d97ab0` |
| `UBehaviorTreeComponent::RestartLogic` | vtable `+0x418` | `0x143d950e0` |
| `UBehaviorTreeComponent::StopLogic` | vtable `+0x420` | `0x143d97b20` |

La entrada `0x143d950e0` de `RestartLogic` aparece en el decompilado como thunk hacia `0x143d950f0`; se conserva la dirección real registrada en la vtable.

`0x143d95870`:

1. Rechaza árbol nulo.
2. Obtiene o crea `BlackboardComponent` (`AI+0x2f8`) y selecciona el `BlackboardData` del árbol.
3. Obtiene o crea `BehaviorTreeComponent` como `BrainComponent` (`AI+0x2e0`).
4. Instala el `BehaviorTree` solicitado y entra en la inicialización/arranque `0x143d920f0`, que llega a `0x143d92470` para cargar el árbol, sus nodos y servicios.

Ni `RunBehaviorTree` ni los cuerpos examinados de `StartLogic` contienen un guard `NM_Client`. Esto **no** convierte la replicación en activación: el camino normal de recepción no los invoca. Una llamada local deliberada sería otro experimento, necesitaría los componentes/mundo y no tendría autoridad de gameplay demostrada.

## 5. Blueprint Moba: selección real de IA

El asset es:

```text
/Game/InGame/AI/MobaPlayer/OPAIControllerMobaBP.OPAIControllerMobaBP_C
```

Su CDO consume exactamente 13 propiedades y fija:

```text
BTAgentLinner          = BTAgentMobaLinner
BTAgentJungler         = BTAgentMobaJungler
BBAgent                = BBFighter
bStartAILogicOnPossess = true
bAllowStrafe           = true
bWantsPlayerState      = true
```

Véase `inspect/assets/OPAIControllerMobaBP/Default__OPAIControllerMobaBP_C-properties.tsv`.

Se decodificó el `ExecuteUbergraph` completo, no sólo nombres sueltos:

```text
stored bytecode: 3397/3397 bytes
logical bytecode: 2449/2449 bytes
ReceivePossess wrapper:   48/48 stored; 36/36 logical; entrypoint 1665
ReceiveUnPossess wrapper: 48/48 stored; 36/36 logical; entrypoint 2403
PerceptionUpdated wrapper:48/48 stored; 36/36 logical; entrypoint 1592
```

### 5.1 `ReceivePossess`

El grafo en `inspect/OPAIControllerMobaBP/ubergraph-instructions.tsv` demuestra esta secuencia:

```text
StopMovement
Cast PossessedPawn -> OP_CharacterBP_C
Cast BrainComponent -> BehaviorTreeComponent

OPHeroBTList.GetDataTableColumnAsString("index")
  -> recorrer filas y comparar con Character.GetCharacterID()
  -> fila coincidente: SetDynamicSubtree(
         GameplayTag "bt_ai_hero.fight.skill",
         row.skillBT)

UpdateTeamInfos
SetActorTickEnabled(true)
UseBlackboard(BBFighter)

GetLane() == 5
  true  -> RunBehaviorTree(BTAgentJungler)
  false -> RunBehaviorTree(BTAgentLinner)
OnStartedAIBT
```

Para jungler también escribe `SpawnerActorType` en el blackboard, eligiendo mediante `RandomBool` entre los bytes reales 52 y 53. No se les asignó un significado de enum no demostrado.

El mismo grafo contiene rutas específicas para tutorial (`BTAgentMoba_TutorialLinner/Jungler`, modo 100) y ARAM (`BTAgentMoba_ARAM`, map type 4, `SetLane(4)`). No se usaron para inferir el comportamiento VS_AI normal.

### 5.2 Percepción y salida

`PerceptionUpdated`:

```text
AIPerception.GetCurrentlyPerceivedActors(sense=null, OutActors)
  -> UpdateRecognitionActors(OutActors)
```

`ReceiveUnPossess`:

```text
BrainComponent.StopLogic("dead")
```

Los cuatro exports de funciones Blueprint y sus wrappers están en `inspect/assets/OPAIControllerMobaBP/exports.tsv` e `inspect/OPAIControllerMobaBP/*-instructions.tsv`.

**Límite del puente nativo→BP:** la asociación del asset con `ReceivePossess/ReceiveUnPossess` y su super nativo está demostrada por imports/exports y por los wrappers. La última sonda no aisló el `ProcessEvent` concreto que despacha esos UFunctions desde C++; además descartó que el slot `Controller+0x688` fuera ese dispatcher (su implementación `0x1435924d0` procesa rotación). Por tanto no se asigna una dirección inventada al puente. Esto no cambia las conclusiones de autoridad, que dependen de `Possess`, `OnPossess` y los guards ya recuperados.

## 6. Assets reales de BehaviorTree y Blackboard

| Asset | Evidencia extraída |
|---|---|
| `/Game/InGame/AI/MobaPlayer/BTAgentMobaLinner` | 504 exports; `RootNode=export68`, `BlackboardAsset=BBFighter`; tareas de carril, target, movimiento y habilidades |
| `/Game/InGame/AI/MobaPlayer/BTAgentMobaJungler` | 383 exports; `RootNode=export75`, `BlackboardAsset=BBFighter`; tareas de jungler, spawners, target y habilidades |
| `/Game/InGame/AI/StreetFighter/BBFighter` | 49 exports: raíz + 48 tipos de clave; array `Keys` con 48 entradas |
| `/Game/InGame/AI/StreetFighter/BTFight` | 66 exports; `RootNode=export14`, `BlackboardAsset=BBFighter`; `BTTask_RunBehaviorDynamic`, movimiento, aim y evasión |
| `/Game/InGame/AI/StreetFighter/OPHeroBTList` | DataTable `RowStruct=StructHeroBT`; 31 filas validadas |
| `/Game/InGame/AI/StreetFighter/StructHeroBT` | `Index` (`NameProperty`) y `skillBT` (`ObjectProperty BehaviorTree`) |

Las rutas/exports completos están bajo `inspect/assets/`.

Ejemplos de clases de comportamiento que aparecen como imports y exports reales de Linner/Jungler:

```text
BTTask_OPMoveTo
OPBTTaskNode_MoveToTargetByTick
OPBTTaskNode_OPT_UseSkillToTarget
OPBTTaskNode_SetTarget
OPBTTaskNode_UpdateAimToTarget
OPBTTaskNode_SetBotGameState
OPBTService_UpdateFindTargetEnemy
OPBTService_CheckPlayerInRange
OPBTService_CheckTowerInRange
OPBTService_CheckBotGroup
MyBTDecorator_CanUseSkills
MyBTDecorator_IsRangeToTargetBySkill
```

Esto prueba que movimiento, selección de objetivo y uso de habilidades forman parte de los árboles originales. No se recorrieron las 504+383 instancias para reescribir sus condiciones una por una; una réplica Rust completa debe hacerlo antes de afirmar equivalencia.

`BBFighter` incluye, entre otras, las claves reales:

```text
SelfActor, TargetedActor, TargetedObject, TargetedActorLocation,
TargetedObjectLocation, TargetedMinion, TargetedTower, TargetedSpawner,
HomeLocation, PatrolLocation, RandomMoveLocation, BotGameState,
SpawnerActorType, HPPerSelf, MPPerSelf, Gold, SelfLevel,
AimingCount, EnemyNearByHeros, EnemyNearByMinions, EnemyNearBySummons
```

### 6.1 Subárboles de héroe

`parse_ai_datatable.rs` consumió `OPHeroBTList` con:

```text
row_count=31
serial_consumed=2463
serial_size=2463
uexp_size=2467
trailing=c1 83 2a 9e
```

La tabla completa está en `inspect/assets/OPHeroBTList/rows.tsv`. Ejemplos reales:

| HeroID | `skillBT` |
|---:|---|
| 1001 | `BTFight_Murdock` |
| 1002 | `BTFight_TwinBlast` |
| 1006 | `BTFight_Grux` |
| 1016 | `BTFight_Aurora` |
| 1030 | `BTFight_Zena` |
| 1033 | `BTFight_Wraith` |

Estas 31 filas demuestran disponibilidad de subárboles, no una composición oficial de bots. Elegir héroes/cantidad/equipos para VS_AI sigue siendo una entrada explícita de prueba o una investigación separada.

## 7. Qué se replica y qué permanece local

Los flags se interpretaron con `CPF_Net=0x20`. Tablas completas: `native/registrations/*-properties.tsv`.

| Campo | Offset | Net | Consecuencia |
|---|---:|---|---|
| `AController.PlayerState` | `+0x228` | sí | identidad enlazable |
| `AController.Pawn` | `+0x250` | sí | enlace visible en proxy |
| `APawn.PlayerState` | `+0x240` | sí | identidad del personaje |
| `APawn.Controller` | `+0x258` | sí | backlink replicado |
| `APawn.AutoPossessAI` | `+0x231` | no | no ordena posesión al recibirlo |
| `APawn.AIControllerClass` | `+0x238` | no | configuración de spawn local/autoritativo |
| `AAIController.bStartAILogicOnPossess` | bitfield base | no | default/clase, no RPC de arranque |
| `AAIController.bWantsPlayerState` | bitfield base | no | configuración local |
| `AAIController.PathFollowingComponent` | `+0x2d8` | no | lógica de navegación |
| `AAIController.BrainComponent` | `+0x2e0` | no | no viaja el cerebro |
| `AAIController.PerceptionComponent` | `+0x2e8` | no | percepción local/autoritativa |
| `AAIController.Blackboard` | `+0x2f8` | no | no viaja el blackboard |
| `UBrainComponent.BlackboardComp` | `+0xb8` | no | enlace interno local |
| `UBrainComponent.AIOwner` | `+0xc0` | no | enlace interno local |

El Blueprint Moba declara tres campos propios serializados (`UberGraphFrame`, `AIPerception`, `Blackboard Component`) y ninguno tiene `CPF_Net`. Esto reproduce el límite ya señalado por el trabajo de identidad.

### 7.1 Recepción en cliente

`AController::OnRep_Pawn`, entrada `0x1435851a0`:

```text
actualiza referencias antiguas/nuevas
  -> virtual Controller+0x6b0 = SetPawn
```

No llama a `Controller+0x6e8 = OnPossess`.

`APawn::OnRep_Controller`, entrada `0x1438218d0`, sincroniza backlinks/estado y notifica sistemas asociados. Tampoco llama a `OnPossess`, `RunBehaviorTree` ni `StartLogic`.

Por tanto, en un cliente remoto sí puede ejecutarse nativamente la instanciación de actores/canales, los `OnRep`, el renderizado/animación y la simulación prevista para proxies. Lo que no queda activado por esa recepción es la toma de posesión autoritativa ni el cerebro Moba. Replicar un componente `BrainComponent` manualmente tampoco está justificado por el layout y no sustituiría las decisiones/tareas autoritativas.

## 8. Ruta listen/local nativa candidata

La ruta que reutiliza el código y los assets originales es:

```text
host standalone/listen, NetMode != NM_Client
  -> mundo/GameMode/GameState y NavigationData listos
  -> AIController + PlayerState (helper nativo o secuencia equivalente)
  -> spawn del Pawn Moba con transform/clase/AIControllerClass válidos
       a) AutoPossessAI apropiado para placed/spawned
       b) o SpawnActor(AIController) + Possess(Pawn) explícito
  -> Role Authority en Possess
  -> AOPMobaAIController.OnPossess
  -> ReceivePossess del Blueprint
  -> BBFighter + BTAgentMobaLinner/Jungler
  -> subárbol skillBT del CharacterID
  -> BehaviorTree tick / percepción / path following / skills / combate
  -> replicación normal de Pawn, movimiento y efectos a clientes
```

Requisitos exactos para que esa candidata sea una prueba válida:

1. Un host que realmente sea standalone/listen y autoridad del nivel. Un cliente conectado al UDP Rust no cumple esta condición.
2. Un mapa/modo cargado con el mundo y navegación requeridos por las tareas; no basta el nombre del asset.
3. Controller, PlayerState y Pawn compatibles; transform de spawn válida y ausencia de otro Controller.
4. `AIControllerClass=OPAIControllerMobaBP_C` si se usa autoposesión, y `AutoPossessAI` coherente con placed/spawned; o posesión explícita.
5. HeroID presente en `OPHeroBTList` para instalar también el subárbol de habilidades; carril explícito para seleccionar liner/jungler.
6. Componentes/estado nativos de Character, movimiento, percepción, equipo, skills y stats. El árbol consulta estos sistemas; abrir el controller no los crea en Rust.
7. Objetivos/oponentes y actores de mundo necesarios para las decoradores/servicios de la rama activa.
8. En listen con otros jugadores, replicación de AI/PS/Pawn/componentes y estado de gameplay a cada cliente.

La instalación no contiene `ParagonServer`, `OverprimeServer` ni otro ejecutable dedicado; la búsqueda local sólo encontró los ejecutables cliente. El código listen/local está presente, pero no se determinó ni validó una receta de arranque/integración con el lobby actual. El orquestador debe tratarlo como spike nativo separado, no como función ya disponible en producción.

## 9. Qué tendría que emular Rust si sigue siendo la autoridad

Para una réplica jugable, Rust necesita como mínimo los siguientes subsistemas enlazados:

1. **Lifecycle:** spawn/alta de AI+PS+Pawn, transform, equipo/carril, posesión, unpossess, muerte y respawn.
2. **Replicación:** actores y default subobjects necesarios, `Controller.PlayerState`, `Controller.Pawn`, `Pawn.PlayerState`, `Pawn.Controller`, Owner, movimiento y estados/efectos de gameplay. `ClientRestart` pertenece al PC humano poseído, no es una señal para despertar bots.
3. **Inicialización de IA:** `BBFighter`, selección Linner/Jungler por carril, `OPHeroBTList` y `SetDynamicSubtree` del héroe, valores iniciales de blackboard y percepción.
4. **Ejecutor de comportamiento:** composites, servicios, decoradores y tareas de la rama elegida, con tiempos, abortos, cooldowns y prioridades de los assets. Elegir “perseguir y atacar” sin reproducirlos sería otro bot, no esta IA.
5. **Mundo y navegación:** NavData, path following, movimiento de Character, colisión/trazas y commit autoritativo.
6. **Percepción/equipos:** sensores, `UpdateRecognitionActors`, `UpdateTeamInfos`, targets y actores relevantes.
7. **Combate:** `OPT_UseSkillToTarget` y las tareas de aim/target, componentes de skill, aprendizaje/estado, coste/cooldown, ejecución, daño, muerte y replicación de resultados.

El estado actual del proyecto no tiene este conjunto: el runtime activo registra cero bots, movimiento autoritativo incompleto, sin daño/cooldown aplicado y con trazas Agolith pendientes. Los siete SkillGameplayRpc decodificados no ejecutan habilidades. Por ello no hay una implementación Rust pequeña demostrada que convierta el módulo de draft en bots jugables.

## 10. Inputs mínimos para una primera prueba de bot

Sin fijar un roster oficial, la primera prueba debe recibir explícitamente:

```text
Arquitectura: host nativo listen/local o Rust autoritativo
Mapa/modo y mundo cargado
NavData/trazas físicas exigidas por la rama
Un bot: equipo, carril, PlayerId/login/nombre
HeroID + HeroSkinID + clase de Pawn
Transform de spawn
AIControllerClass = OPAIControllerMobaBP_C
AutoPossessAI coherente, o orden explícita de Possess
BBFighter + BTAgentMobaLinner o Jungler según carril
Fila OPHeroBTList del HeroID y su BTFight_*
Estado inicial real de Character/skills/stats/equipo/percepción
Objetivo/oponente y actores de mundo requeridos
Mappings/canales/fanout de AI, PS, Pawn y componentes para cada humano
```

Criterios de comprobación, separando etapas:

1. Pawn visible y enlaces correctos.
2. `Possess/OnPossess` ejecutado en autoridad.
3. `BrainComponent.IsRunning`, árbol liner/jungler correcto.
4. `skillBT` del héroe instalado bajo `bt_ai_hero.fight.skill`.
5. Percepción/target/blackboard actualizados.
6. Movimiento autoritativo replicado.
7. Una habilidad real ejecutada por la tarea del árbol y daño/muerte replicados.

Los pasos 1–2 no prueban IA; 3–4 no prueban combate. La confirmación visual final debe hacerla el usuario.

## 11. Validaciones realizadas

### Ghidra y assets

- Proyecto `OverprimeParallel`, `-noanalysis -readOnly`; los logs finales usados terminan descartando cambios.
- Todas las funciones citadas tienen `Status: ok` en sus archivos decompilados.
- Vtables y registros se resolvieron con `InspectBotAINative.java`, `InspectBotAIRegistrations.java` y tablas de memoria; no se usaron getters de `UFunction` como si fueran implementaciones.
- PAK v11: índice/directorio SHA-1 correctos y hashes SHA-256 por archivo en `assets/pak-extract.tsv`.
- `ExecuteUbergraph`: consumo exacto `3397/3397`, lógico `2449/2449`; wrappers `48/48`, `36/36`.
- `OPHeroBTList`: 31 filas y consumo exacto `2463/2463`.
- Búsqueda local de ejecutables: ningún servidor dedicado instalado.

Comandos representativos:

```bash
analyzeHeadless .../ghidra/parallel-project OverprimeParallel \
  -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly \
  -postScript DecompileDiscoveredFunctionsAt <salida> <direcciones>

rustc --edition=2024 parse_ai_datatable.rs -O -o target/parse_ai_datatable.exe
target/parse_ai_datatable.exe assets/OPHeroBTList.uexp \
  inspect/assets/OPHeroBTList/names.tsv \
  inspect/assets/OPHeroBTList/imports.tsv 2463 \
  inspect/assets/OPHeroBTList/rows.tsv
```

No se ejecutó Cargo, build del servidor, sockets, cliente ni UI porque la entrega es investigación estática.

### Fallos de trabajo y disposición

- El primer shell no tenía `JAVA_HOME`; se usó el JDK ya instalado. No se instaló nada.
- Varias llamadas encontraron el lock legítimo de OverprimeParallel por otra pasada; no se forzó ni borró el lock y se reanudó cuando quedó libre.
- La extracción principal terminó correctamente para todos los assets citados. Una extensión posterior para tutorial/ARAM se detuvo con `Unreal package magic mismatch`; esos dos árboles no se usan como evidencia nueva. El error queda en `ghidra-assets-and-tables.log`.
- El primer parse de `OPHeroBTList` no consumió el serial por un campo cero previo al count. Se corrigió el parser y se repitió hasta `2463/2463`; ninguna salida parcial se usa.
- La tabla de flags se corrigió a `CPF_Net=0x20` y se regeneró antes de extraer conclusiones.
- La última comprobación de puente BP descartó una identificación incorrecta de `Controller+0x688`; queda documentado el límite en vez de ocultarlo.

## 12. Límites y próximos pasos para bots jugables

1. **Decisión del orquestador:** priorizar un spike listen/local si el objetivo es reutilizar pronto la IA original. Su ventaja es ejecutar los árboles reales; su coste es integrar un host autoritativo y el viaje/lobby. Mantener Rust exige cerrar los subsistemas de la sección 9.
2. **Prueba nativa aislada:** determinar el arranque listen/local y crear un solo bot con entradas explícitas. El usuario debe validar aparición, `IsRunning`, árbol/subárbol, movimiento, habilidad y daño. No se hizo en esta tarea.
3. **Integración con agente88:** conservar su identidad/draft, añadir el Pawn y la posesión autoritativa, y emitir fanout por conexión. No reutilizar `ClientRestart` como activador de bots.
4. **Si se elige Rust:** inventariar las ramas/tareas concretas del bot de prueba y cerrar primero navegación/movimiento y ejecución de habilidades/daño. No declarar réplica completa sin recorrer las condiciones de los 504/383 exports.
5. **Roster VS_AI:** cantidad, equipos, héroes y creador inicial VS_AI siguen indeterminados; `OPHeroBTList` y `DT_AIPlayer` no son una alineación de partida.
6. **Mapa/física:** permanecen la discrepancia de mapa VS_AI y los límites de trazas/NavData ya registrados en el proyecto.
7. **Puente BP:** falta únicamente la dirección concreta del dispatcher `ReceivePossess`; no afecta al guard de autoridad, pero debe cerrarse si un parche nativo depende de hook exacto.
8. **AutoPossessAI por héroe:** el CDO base quedó cerrado; el valor final del Pawn elegido debe comprobarse o fijarse explícitamente en la prueba nativa.

## 13. Limpieza

Sólo se crearon artefactos bajo `analysis-match-start/agent-bot-ai-runtime/`. Los ejecutables y PDB de las sondas Rust se generaron bajo su `target/` y se eliminaron al terminar. No se crearon índices PAK completos temporales, procesos, servicios, capturas ni estados durables. Los scripts, logs, assets y tablas citados se conservan como evidencia reproducible.
