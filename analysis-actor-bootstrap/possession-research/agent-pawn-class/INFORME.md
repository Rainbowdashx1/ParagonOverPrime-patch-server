# Pawn y disparador de la primera posesión normal

## Resultado utilizable

- La primera posesión normal no se obtiene de `DefaultPawnClass`. El Pawn es un `OP_Character` cuya clase BP se resuelve dinámicamente desde **`SelectedHeroSkinID`**.
- El disparador nativo del **spawn** es `AOP_PlayerController.JoinBattle`, RPC cliente→servidor fiable con validación, **handle 122**. Su thunk `0x141ae8200` llama al slot `PC+0x10e0`, que es `0x14176a600`.
- La creación y la posesión son operaciones separadas. La rama que crea un héroe nuevo enlaza `PS.ControllingCharacter` y `PC.CurrentCharacter`, pero no llama directamente a `AController.Possess`. La posesión nativa posterior la ejecuta **`PossessToMyCharacter_Internal`, handle 132**, sobre ese `CurrentCharacter` ya existente.
- Para el **tutorial local 1**, `OPTutorialManagerBP` configura `DefaultHeroID[1]="1002006"`. `DT_HeroSkin` asocia ese SkinID al grupo `1002` y a `HeroBP=Hero_Twinblast_0301`. La clase configurada y resoluble por la ruta de spawn es:

```text
/Game/InGame/Heroes/Hero_Twinblast_0301.Hero_Twinblast_0301_C
```

  `hero_name:"1002"` identifica el grupo; no implica que el Pawn sea la skin base `Hero_Twinblast_C` ni `1002001`.
- Para **dedicated** no hay una clase fija que pueda copiarse del tutorial. La clase real depende de la selección/lock-in del `PlayerState`. Sin ella, `JoinBattle` emite `SYS.HeroNotChoosedOrSpawned` y no crea el héroe.
- Quedan dos límites explícitos: no se capturó el actor runtime y no se localizó el write que copia `DefaultHeroID[1]` a la selección del PS; tampoco quedó cerrado qué emisor origina el primer `PossessToMyCharacter_Internal` después de la rama nueva de `JoinBattle`.

El detalle tabular está en `rpc-chain.tsv` y `tutorial-stage1-class.tsv`.

## 1. Por qué `RestartPlayer` no aporta el Pawn

Se compararon las vtables de `AGameModeBase`, `AOP_GameModeBase` y `AOP_GameMode` (`gamemode-vtables.tsv`). Las entradas relevantes de `AOP_GameMode` conservan los métodos base:

| Slot | Método base | Cuerpo | Resultado |
|---|---|---|---|
| `+0x790` | `RestartPlayer` | `0x14362fdc0` | Busca start y llama al slot `+0x798` |
| `+0x798` | `RestartPlayerAtPlayerStart` | `0x14362feb0` | Obtiene transform y continúa restart |
| `+0x7a0` | `RestartPlayerAtTransform` | `0x143630130` | Usa los helpers de pawn default y termina en `+0x7f8` |
| `+0x7f8` | `FinishRestartPlayer` | `0x14361af80` | Posee un Pawn ya asignado y ajusta rotación |

Evidencia: `decompiled-base-restart-spawn/14362fdc0.c`, `14362feb0.c`, `143630130.c` y `14361af80.c`.

Los getters UFunction de `GetDefaultPawnClassForController`, `RestartPlayer*`, `SpawnDefaultPawnAtTransform` y `SpawnDefaultPawnFor` están identificados en `analysis-actor-bootstrap/player-state-research/game-mode-base-function-getters.tsv`. No aparece un override de Overprime que convierta esa ruta en selección de héroe. La cadena base no resuelve el problema con el CDO ya demostrado:

```text
OP_GameModeBP.DefaultPawnClass = null
OP_BattleGameModeBP / OP_GameMode_NewAgora = heredado
```

`FinishRestartPlayer` puede poseer un Pawn previamente asignado, pero no demuestra la creación del primer héroe. La ruta normal de Overprime encontrada es la de `JoinBattle`, descrita a continuación.

## 2. Disparador de spawn: `JoinBattle` handle 122

### Identidad RPC

| Campo | Valor |
|---|---|
| Descriptor | `0x145d90e00` |
| Handle | **122** |
| Flags | `0x84220cc0` |
| Dirección | cliente→servidor |
| Parámetros | `FromRespawn:bool`, `InReConnected:bool` |
| Thunk | `0x141ae8200` |
| Validación | vtable `+0x10d8` → `0x140802f70`, true |
| Implementación | vtable `+0x10e0` → **`0x14176a600`** |

Fuentes: `analysis-actor-bootstrap/player-state-research/pc-native-static-functions.tsv:71`, `joinbattle-properties.tsv`, `joinbattle-vtable-slots.tsv` y `decompiled-joinbattle-and-callback/141ae8200.c:36-42`.

El cuerpo de primer spawn no consulta los dos booleanos; no se les asigna una semántica adicional.

### Condiciones normales

`0x14176a600` distingue el estado del PS (`decompiled-pc-spawn-flow/14176a600.c`):

1. Exige `PC+0x228 PlayerState` válido.
2. Si `PS+0x459 bIsSpectator == 0`:
   - exige `PS+0x5dc bIsHeroLockIn != 0`, el estado que distingue `SelectedHeroID` de `PreSelectedHeroID`;
   - obtiene la skin mediante `0x14178f2c0`: usa `PS+0x5d4` si está presente o deriva la skin default de `PS+0x5cc`;
   - si no hay lock-in o la skin resultante es cero, emite `SYS.HeroNotChoosedOrSpawned` y sale sin crear el héroe (`:271-335`);
   - obtiene el transform por equipo con tipo `0`, correspondiente a `EGetPlayerSpawnLocationType::EGPSLT_FirstSpawn` (`:354-361`);
   - si falta un personaje utilizable, llama a `UOPUnitManager.SpawnUnit` con esa skin (`:550-551`).
3. Tras crear un `OP_Character`, escribe `PS+0x450 ControllingCharacter`, establece el enlace `Pawn+0x240 ↔ PS+0x280`, guarda `PC+0x7d0 CurrentCharacter` y emite `RefreshStatInfo_S2C` (`:618-643`).
4. Si `PS+0x459 != 0`, entra en una rama separada que crea la clase de espectador del PC (`:804-842`). Esa rama no determina el Pawn del héroe ni demuestra que toda entrada dedicated empiece como espectador.

`GetPreSelectedHeroID=0x14178eea0` devuelve `PS+0x5cc` cuando `PS+0x5dc==0`; `GetSelectedHeroID=0x14178f2a0` devuelve ese campo cuando `PS+0x5dc!=0`. Véase `decompiled-hero-getter-leaf/`. El thunk `IsHeroLockIn=0x141af3b20` devuelve exactamente `PS+0x5dc`, confirmando la etiqueta (`decompiled-hero-lockin-check-leaf/141af3b20.c:9`).

### Segundo llamador nativo

El otro call site del slot `+0x10e0` está en `0x141766200`. Ese cuerpo es `AOP_PlayerController::HandlePlayerLogout`, llamado por el override de logout `0x14173d2f0`; contiene el literal `AOP_PlayerController::HandlePlayerLogout - !RemainedHuman && bIsDediServer && RoundStatus != ERS_WAITING`. Su llamada condicionada a `JoinBattle(0,0)` no es evidencia del primer login ni se usa aquí como disparador normal.

## 3. Creación real: `UOPUnitManager.SpawnUnit`

`SpawnUnit` no es una RPC; su thunk es `0x141c05340` y su implementación `0x141713f60`. Los argumentos recuperados son:

```text
InWorldContextObject : Object
InHeroSkinID         : FName
InSpawnTransform     : Transform
InSpawnArgument      : OPSpawnUnitArgument
ReturnValue          : Actor
```

Fuente: `spawnunit-properties.tsv`.

La cadena de clase queda cerrada así:

```text
JoinBattle / 0x14176a600
  -> SpawnUnit(InHeroSkinID) / 0x141713f60
  -> 0x141531dd0 = GetHeroClassBySkinID
  -> búsqueda de la fila por SkinID
  -> carga del objeto indicado por la cadena HeroBP
  -> 0x143612200 = SpawnActor
```

Evidencia:

- `decompiled-spawnunit-implementation/141713f60.c:33-38,85-87` obtiene la clase y crea el actor.
- `decompiled-hero-class-resolver-followup/141be2a30.c:33` identifica el thunk `GetHeroClassBySkinID` con `0x141531dd0`.
- `decompiled-hero-class-resolver-followup/141531dd0.c:25-35` busca por skin y carga la ruta almacenada en la fila.

`UOPSpawnerManager` cumple otra función: `GetPlayerSpawner` devuelve un array de **`APoint_PlayerSpawn`** filtrado por equipo (`get-player-spawner-properties.tsv`, `decompiled-player-spawner-impl/141735010.c`). Esos actores aportan puntos/estado de aparición; `UOPUnitManager` es el componente creador.

## 4. Clase concreta del tutorial local 1

La ruta frontal ya demostrada para `matching_type=6` viaja localmente a `LV_Agolith_P`. Ese mapa usa `OP_GameMode_NewAgora` y carga `LV_Agolith_Tutorial`; no implica que una conexión dedicated tenga los defaults del tutorial.

La trazabilidad del primer escenario es:

| Paso | Evidencia | Valor |
|---|---|---|
| Configuración | `OPTutorialManagerBP-CDO-properties.tsv:2` | `DefaultHeroID[1]` usa FName índice 35 |
| FName | `OPTutorialManagerBP-names.tsv:37` | `1002006` |
| Skin | `analysis-lobby-data/agent-hero-catalog/hero-skin/selected-rows.tsv:67-70` | grupo `1002`, `HeroBP=Hero_Twinblast_0301` |
| Asset extraído | `Hero_Twinblast_0301-exports.tsv:2-3` | `Hero_Twinblast_0301_C` y su CDO |
| Herencia | `Hero_Twinblast_0301-imports.tsv:4`; `Hero_Twinblast-exports.tsv:13`; `Hero_Twinblast-imports.tsv:6` | `0301_C → Hero_Twinblast_C → OP_CharacterBP_C` |

El pak contiene y la extracción verificó:

```text
Overprime/Content/InGame/Heroes/Hero_Twinblast_0301.uasset
Overprime/Content/InGame/Heroes/Hero_Twinblast_0301.uexp
```

Por tanto:

```text
/Game/InGame/Heroes/Hero_Twinblast_0301.Hero_Twinblast_0301_C
```

es la clase configurada para `stage=1` y la que `GetHeroClassBySkinID("1002006")` carga para `SpawnActor`. No es `BP_OPSpectator`, `OP_ReplayPawn`, `/Script/Engine.DefaultPawn` ni necesariamente la skin base `Hero_Twinblast_C`.

El CDO del manager se consumió exactamente: **2762/2762 bytes**, sin resto (`OPTutorialManagerBP-CDO-metadata.tsv`). Los dos CDO de héroe también se consumieron exactamente y no serializan `AutoPossessPlayer` o `AutoPossessAI`.

### Límite de esta identificación

La correspondencia configuración→fila→clase→loader está demostrada. No se ejecutó el cliente para capturar la clase del actor y no se localizó el write concreto que aplica `DefaultHeroID[1]` al `PlayerState`. `RunNextTutorial`, `0x14183ff90` y `0x14185c8d0` gestionan etapas, bots y hechizos, pero no mostraron esa asignación. En consecuencia, no se convierte esta conclusión en una captura runtime ni en una regla para dedicated.

## 5. Qué ejecuta realmente `Possess`

### Rama de héroe nuevo

La rama nueva de `JoinBattle` termina con enlaces y `RefreshStatInfo_S2C`; no contiene una llamada directa a `0x143585320` (`AController.Possess`). El callback de spawn `0x141759150` asigna `Owner`, configura identidad y limpia un flag, pero tampoco posee (`decompiled-spawn-callback-leaf/141759150.c`).

La rama que reutiliza un `CurrentCharacter` existente sí llama a `0x143585320` en `0x14176b21c`. Son dos caminos distintos dentro de `0x14176a600`.

### Posesión posterior

`PossessToMyCharacter_Internal`:

| Campo | Valor |
|---|---|
| Handle | **132**, PC/canal 1 |
| Dirección | cliente→servidor, fiable, validación |
| Thunk | `0x141ae9670` |
| Implementación | `0x14176e1f0` |
| Entrada efectiva | `PC+0x7d0 CurrentCharacter` |
| Posesión | `0x14176e1f0 → 0x143585320(PC,CurrentCharacter)` |

No crea el Pawn. Una vez que el servidor posee, se aplica la secuencia ya demostrada en el informe base:

```text
ClientRestart handle 40, PC/canal 1
  -> posesión local del cliente
  -> ServerAcknowledgePossession handle 66, PC/canal 1
```

La cadena normal queda así, con el emisor intermedio aún abierto:

```text
JoinBattle(122)
  -> SpawnUnit(HeroSkinID)
  -> PS.ControllingCharacter + PC.CurrentCharacter
  -> [emisión de PossessToMyCharacter pendiente de cerrar]
  -> PossessToMyCharacter_Internal(132)
  -> AController.Possess
  -> ClientRestart(40)
  -> ACK(66)
```

### RPC que no sustituyen ese paso

- `AOP_PlayerController.OnPossessToClient`, handle **128**, conserva implementación vacía `0x140802e00`.
- `RequestForceRoundStart`, handle **144**, valida pero su implementación nativa también es el stub vacío. Su nombre en `LV_Agolith_P` no prueba spawn.
- `AOP_PlayerState.OnPossessToBattleCharacter(InCharacter)`, handle **71** en PS/canal 4, es una ruta real pero distinta. Su writer `0x141af1320` tiene como único llamador directo `0x1417a9890`; la rama nueva de `JoinBattle` no lo invoca. El receptor `0x141797470 → 0x14176cd00` prepara `CurrentCharacter` y estado cliente, pero no ejecuta `Possess`. La preparación posterior `0x14175a000` puede emitir `OpenShop`, no `PossessToMyCharacter_Internal`.

## 6. Tutorial local frente a dedicated

| Aspecto | Tutorial local 1 | Dedicated normal |
|---|---|---|
| Viaje | `join_game_mode_noserver matching_type=6` → `LV_Agolith_P` local | Endpoint/mapa de la sesión dedicated |
| Selección | Asset configura SkinID `1002006` para stage 1 | Debe proceder del PS real; no se hereda el default del tutorial |
| Clase | `Hero_Twinblast_0301_C`, condicionada a la aplicación de esa selección | Clase BP devuelta por `GetHeroClassBySkinID(SelectedHeroSkinID)` |
| Spawn | Ruta nativa `JoinBattle` disponible en listen/local | `JoinBattle` handle 122 en el PC del servidor |
| Sin lock-in/skin | Error y ausencia de spawn | Error y ausencia de spawn |
| Espectador | Existe rama separada si `PS+0x459=1` | No queda demostrado que la espera inicial sea siempre espectador |

No se encontró en `OPTutorialManagerBP`, `OPTutorialSpawnerBP` o `LV_Agolith_Tutorial` un llamado Blueprint a `JoinBattle`, `PossessToMyCharacter` o `SpawnUnit`. `OPTutorialSpawnerBP` sólo aporta un CDO derivado nativo. Esto no prueba ausencia en todos los assets de selección; limita los tres assets examinados.

## 7. Límites y siguiente evidencia concreta

1. **Emisor del primer pase a posesión.** La función pública `PossessToMyCharacter` tiene thunk `0x141ae9650` e implementación nativa `0x14176e0f0`; cuando no es espectador emite `PossessToMyCharacter_Internal`. Sus llamadores nativos directos localizados son `0x14183db30`, `0x141861530`, `0x1418e26d0` y `0x1418e3180`. La recepción de `OnPossessToBattleCharacter` no es uno de ellos. El siguiente paso acotado es identificar cuál de esos caminos, o qué llamada Blueprint por reflexión, ocurre después del `JoinBattle` inicial; no debe inventarse el ACK ni enviar handle 132 antes de que exista `CurrentCharacter`.
2. **Aplicación del default del tutorial.** El siguiente dato a cerrar es el setter que recibe `1002006` y escribe `PS+0x5cc/+0x5d4/+0x5dc`. La ruta de selección existente `analysis-sdk-agent/decompiled-options-and-guest/14183db30.c:283-350` llega a setters de héroe y llama a `0x14176e0f0`, pero no demostró leer el mapa del manager. Es el punto concreto para contrastar la selección sin reabrir catálogos de héroes.
3. **Runtime.** No hay captura del actor ni del canal de red del Pawn. Las clases y triggers proceden de código/assets estáticos y de la ruta local ya jugable comunicada; no se afirma una posesión dedicated observada.
4. **Espera como espectador.** La rama de espectador está identificada, pero su uso como estado inicial de dedicated o tutorial no quedó demostrado.

## 8. Verificación y alcance

- Análisis con `analyzeHeadless -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly` sobre `OverprimeParallel` y `OverprimeQuick`. Los cambios transientes de funciones se descartaron al cerrar.
- Las decompilaciones citadas tienen estado `ok` en sus archivos `.c` y, cuando el script lo genera, en sus respectivos `summary.tsv`. Los thunks hoja sin `.pdata` se exportaron por separado.
- Assets extraídos exclusivamente del pak local ya instalado con `DecryptPakIndex.java`; los SHA-1 del índice/directorio constan en los `*-pak.tsv`. No se descargó contenido.
- `OPTutorialManagerBP` CDO: 2762/2762 bytes; `Hero_Twinblast_0301`: 762/762; `Hero_Twinblast`: 1402/1402.
- Los índices temporales, barridos exploratorios y directorios vacíos se eliminaron. No se crearon sondas persistentes.
- No se lanzó cliente ni UI, no se modificaron Rust/producción, ejecutables, proyectos Ghidra ni `analysis-actor-bootstrap/INFORME.md`. Todos los artefactos nuevos están bajo `analysis-actor-bootstrap/possession-research/agent-pawn-class/`.
