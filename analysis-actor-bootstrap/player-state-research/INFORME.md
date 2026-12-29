# PlayerController ↔ PlayerState: evidencia inicial

## Resultado utilizable

El enlace replicado está en `AController.PlayerState`, descriptor `0x1454bf3f0`, offset `0x228`, con `OnRep_PlayerState` y flags `0x10000100000034`.

La reconstrucción del cache nativo da:

```text
AActor: 10 campos de red
AController.BaseHandle = 10
PlayerState: índice local 0, handle absoluto 10
```

Evidencia: `controller-properties.tsv:2`, `pc-native-handle-map.tsv:12` y `native-handle-validation.tsv:2-6`.

El handle 10 también es válido cuando la instancia es `OP_PlayerControllerBP_C`: la herencia BP no cambia los handles ya asignados por las clases base. Lo que falta para codificar el bloque BP es el `SerializeInt.max`, que depende del total de campos de la clase BP real.

No se entrega una secuencia oficial de creación/login ni un bunch binario: esas dos partes no quedaron demostradas.

## 1. Clases y tablas localizadas

| Clase | Constructor/getter | Registro | Propiedades declaradas | Funciones declaradas |
|---|---|---|---:|---:|
| `AOP_PlayerController` | `0x141adcbd0` | `0x144cc1310` | 60 | 202 |
| `AOP_PlayerState` | `0x141aef960` | `0x144cd68d0` | 91 | 67 |
| `AOP_GameState` | `0x141ad0c00` | `0x144cba230` | 82 | 44 |

Constructores: `decompiled-native-classes/141adcbd0.c`, `141aef960.c` y `decompiled-op-game-state/141ad0c00.c`.

Herencia comprobada:

```text
AOP_PlayerController → APlayerController → AController → AActor → UObject
AOP_PlayerState      → APlayerState      → AInfo      → AActor → UObject
AOP_GameState        → AGameStateBase    → AInfo      → AActor → UObject
```

Las rutas BP utilizadas por el CDO de GameMode son:

```text
/Game/InGame/Core/PlayerController/OP_PlayerControllerBP.OP_PlayerControllerBP_C
/Game/InGame/Core/GameMode/OP_PlayerStateBP.OP_PlayerStateBP_C
```

Evidencia existente: `analysis-game-transition/OP_BattleGameModeBP-CDO-properties.tsv:4-6`.

`AGameModeBase.PlayerStateClass` está en offset `0x248` (`game-mode-base-properties.tsv:6`). El constructor nativo `0x143ae5b90` asigna `APlayerController` a `+0x240` y `APlayerState` a `+0x248` (`decompiled-game-mode-constructors/143ae5b90.c:41-44`). `AOP_GameMode` sustituye GameState y PlayerController, pero no PlayerState (`decompiled-game-mode-constructors/141ad2d70.c:34-39`); el CDO de `OP_BattleGameModeBP` aporta la clase BP de PlayerState.

### Mapas nativos

`BuildNativeFieldMaps.java` reproduce `base + count`, filtros, orden por offset/nombre y orden alfabético de funciones sobre las tablas del ejecutable.

Resultados principales:

| Campo | Handle |
|---|---:|
| `AController.PlayerState` | **10** |
| `AController.Pawn` | 11 |
| `APlayerState.bIsABot` | 11 |
| `APlayerState.bIsSpectator` | 13 |
| `APlayerState.PlayerId` | **16** |
| `APlayerState.UniqueId` | **19** |
| `APlayerState.PlayerNamePrivate` | **20** |
| `AOP_PlayerState.ControllingCharacter` | **42** |
| `AOP_PlayerState.PlayerIndex` | **43** |

Para las clases nativas completas:

```text
AOP_PlayerController: base BP heredada 208; max nativo 209
AOP_PlayerState:      base BP heredada 96;  max nativo 97
```

Esos máximos 209/97 corresponden a las clases nativas, no se pueden usar sin más para las clases BP. Si `N` es el número de campos de red añadidos por el BP correspondiente:

```text
OP_PlayerControllerBP.max = 208 + N + 1
OP_PlayerStateBP.max      = 96 + N + 1
```

Los mapas completos y los TSV de funciones están en `pc-native-handle-map.tsv`, `ps-native-handle-map.tsv`, `native-handle-validation.tsv`, `pc-native-static-functions.tsv` y `ps-native-static-functions.tsv`.

## 2. Creación, enlace y PlayerArray: límite demostrado

Se localizó `K2_PostLogin` en la tabla de `AGameModeBase`, getter `0x143ae5250`, pero las únicas referencias al getter y a su cadena son registros estáticos. No se identificó el método nativo que crea PlayerState, asigna `Controller.PlayerState` o inserta en `PlayerArray`.

Por tanto no se afirma:

- que la creación ocurra en una dirección concreta de `PostLogin`;
- qué spawn helper usa esta build;
- el orden oficial entre PC, PS, GameState y login;
- qué valor recibe `AActor.Owner` en PlayerState;
- cuándo se inserta PlayerState en PlayerArray.

El CDO de PC no contiene una asignación `PlayerState`; el CDO de PS tampoco contiene el enlace ni los IDs de login.

### PlayerArray

`PlayerArray` sí existe en `AGameStateBase`:

```text
descriptor 0x1454f96b0
offset    0x238
tipo      ArrayProperty (22)
flags     0x10000000002014
```

Evidencia: `game-state-base-properties.tsv:5-6`.

Esos flags no contienen el bit `0x20` exigido por `0x141e1cda0` para incluir una propiedad en el cache ordinario. El mapa estático confirma `PlayerArray_selected=false` (`native-handle-validation.tsv:18`). Por ello no se le asigna un handle RepLayout ni se afirma que pueda replicarse mediante ese camino. Una ruta especial o un cambio runtime de flags queda sin determinar.

## 3. Defaults recuperados

Los assets `.uasset/.uexp` de PC y PS se extrajeron del pak local mediante `DecryptPakIndex.java`; sus CDO se decodificaron con `InspectObjectProperties.java`.

El CDO de PS sólo aporta referencias de componentes/configuración y tick:

- `TimerManager`
- `SkillSystemReplicationTerminal`
- `TeamMPC`
- `PrimaryActorTick`
- `bAllowTickBeforeBeginPlay=false`

Evidencia: `OP_PlayerStateBP-CDO-properties.tsv`.

El CDO de PC aporta componentes, clases de UI y configuración, pero no `PlayerState` (`OP_PlayerControllerBP-CDO-properties.tsv`).

Valores explícitos de constructores nativos:

| Dato | Valor inicial demostrado | Evidencia |
|---|---|---|
| `AOP_PlayerState.ClientLoginID` (`+0x328`) | vacío/nulo | `decompiled-cdo-constructors/141af09d0.c:30` |
| `AOP_PlayerState.ControllingCharacter` (`+0x450`) | nulo | `141af09d0.c:67` |
| `AOP_PlayerState.PlayerIndex` (`+0x5e0`) | **-1** | `141af09d0.c:114` |
| `APlayerState.PlayerNamePrivate` (`+0x300`) | FString vacío | `decompiled-cdo-constructors/143bb0930.c:64-66` |

Esta investigación inicial no recuperó un valor inicial demostrable para `PlayerId` ni un valor de login para `UniqueId`; no se sustituyeron por IDs inventados. La investigación posterior cerró ambos orígenes: véase `login-id-research/INFORME.md`.

## 4. Mappings necesarios para una reproducción mínima

PlayerState es un actor, no un default subobject de PC. Necesita su propio ActorChannel y su mapping de actor/clase. Para referenciarlo desde `Controller.PlayerState`, su NetGUID debe estar resoluble antes de serializar la propiedad.

Mappings lógicos:

```text
PlayerState actor: NetGUID dinámico libre + ActorChannel libre
PlayerState class: NetGUID de /Game/InGame/Core/GameMode/OP_PlayerStateBP.OP_PlayerStateBP_C
Package:           NetGUID de /Game/InGame/Core/GameMode/OP_PlayerStateBP
Level:             mapping de nivel ya existente, local 5
PC reference:      PlayerState handle 10 → NetGUID del actor PlayerState
```

Una asignación sintética compatible con el plan local, no oficial, sería:

```text
PlayerState actor 6, canal 4
PlayerState clase 19, paquete 21
nivel 5 existente
PC 4/canal 1 ya existente
```

El orden protocolar mínimo para esa reproducción sería:

1. Mantener los spawns existentes PC → GameState → WorldSettings.
2. Abrir y mapear el actor PlayerState y su clase/nivel.
3. En PC, replicar `PlayerState = NetGUID(PlayerState)` con handle 10 y el max real de `OP_PlayerControllerBP_C`.

Este orden asegura resolución de la referencia, pero no demuestra que sea el orden oficial de login ni que el cliente avance de partida sin los datos runtime restantes.

No se debe poner PC como outer del actor PlayerState por analogía con un componente. El actor dinámico usa el mapping de nivel/clase del actor open. `AActor.Owner` tiene handle 7 en el cache, pero no se demostró que deba contener PC en esta ruta; no se incluye como requisito.

## 5. Próximos pasos implementables

1. Añadir al plan sintético el actor PlayerState con canal/NetGUID/clase propios y los mappings de paquete/nivel.
2. Extender la reconstrucción del cache a los campos BP de `OP_PlayerControllerBP_C` para obtener su `SerializeInt.max`; después codificar `PlayerState` handle 10 con el NetGUID PS.
3. Si se replican defaults PS, usar los handles ya calculados y conservar `PlayerIndex=-1`, nombre vacío y `ControllingCharacter=null` hasta disponer de datos de login.
4. No implementar todavía `PlayerArray` ni asignar `Owner=PC` como si estuvieran probados.
5. Para cerrar la creación oficial, localizar el llamador del virtual `PostLogin` desde el procesamiento de conexión y seguir el helper genérico de spawn hasta la escritura de `Controller+0x228` y `GameState+0x238`.

## Verificación

Todos los análisis nuevos usaron `analyzeHeadless -noanalysis -readOnly`. Las funciones principales y los extractores quedaron `ok`; `native-handle-validation.tsv` confirma handle 10, descriptor correcto y base coherente. Las evidencias nuevas están bajo `analysis-actor-bootstrap/player-state-research/`.

No se ejecutó Paragon, no se descargó contenido y no se modificaron Rust, el ejecutable ni `analysis-actor-bootstrap/INFORME.md`.
