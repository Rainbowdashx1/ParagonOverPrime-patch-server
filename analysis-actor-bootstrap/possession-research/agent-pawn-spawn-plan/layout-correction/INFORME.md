# Corrección RepLayout del plan Pawn, PC y PS

## Resultado

Los valores 35/39/40 del plan Pawn anterior eran handles de un layout con structs expandidos incorrectamente. La corrección afecta RepLayout, no a los handles RPC.

| Clase real | Propiedad | Field cache | Comando antiguo cero-based | Wire antiguo | Comando real cero-based | Wire real |
|---|---|---:|---:|---:|---:|---:|
| `Hero_Twinblast_C` | `bReplicateMovement` | 2 | 2 | 3 | 2 | **3** |
| `Hero_Twinblast_C` | `ReplicatedMovement` | 5 | — | 26 inválido | 5 | **6** |
| `Hero_Twinblast_C` | `Owner` | 7 | 34 | 35 | 14 | **15** |
| `Hero_Twinblast_C` | `APawn.PlayerState` | 11 | 38 | 39 | 18 | **19** |
| `Hero_Twinblast_C` | `APawn.Controller` | 12 | 39 | 40 | 19 | **20** |
| `OP_PlayerControllerBP_C` | `Owner` | 7 | 34 | 35 | 14 | **15** |
| `OP_PlayerControllerBP_C` | `AController.PlayerState` | 10 | 37 | 38 | 17 | **18** |
| `OP_PlayerControllerBP_C` | `AController.Pawn` | 11 | 38 | 39 | 18 | **19** |
| `OP_PlayerStateBP_C` | `Owner` | 7 | 34 | 35 | 14 | **15** |
| `OP_PlayerStateBP_C` | `PlayerId` | 16 | 43 | 44 | 23 | **24** |
| `OP_PlayerStateBP_C` | `UniqueId` | 19 | 46 | 47 | 26 | **27** |
| `OP_PlayerStateBP_C` | `HeroMasteryData` | 28 | 55 | 56 | 35 | **36** |
| `OP_PlayerStateBP_C` | `LastDeadPosition` | 41 | 74 | 75 | 54 | **55** |
| `OP_PlayerStateBP_C` | `ControllingCharacter` | 42 | 77 | 78 | 57 | **58** |

`plan-command-map.tsv` es la salida directa del verificador Ghidra. En todos estos casos, `wire = absolute_zero_based + 1`; cero es el terminador.

## 1. Por qué cambia el prefijo AActor

La evidencia previa de `movement-research/agent-replicated-movement/hero-layout` y la nueva ejecución de `VerifyPlanRepLayouts.java` confirman:

- FRepMovement tiene CppOps `HasNetSerialize=true`, serializer `0x143add2c0`; ocupa una hoja, no 17 comandos.
- FRepAttachment no tiene NetSerialize custom y ocupa 8 comandos, no 12.
- El prefijo AActor correcto tiene 17 comandos cero-based.
- Owner pasa de índice absoluto 34/wire35 a índice14/wire15.
- APawn añade RemoteViewPitch wire18, PlayerState wire19 y Controller wire20.
- AController no tiene RemoteViewPitch: PlayerState es wire18 y Pawn wire19.

La diferencia de 20 procede de `16+4` comandos de sobre-expansión. El 21 que aparecía al comparar algunas tablas mezclaba además índice cero-based con handle wire; no es un desplazamiento aplicable a PS.

## 2. PS verificado sin resta global

El orden del field cache de APlayerState/AOP_PlayerState fija:

```text
AActor corregido                  17 comandos
APlayerState                     +11 -> base 28
AOP_PlayerState antes de mastery  +4 +3
HeroMasteryData                  +7
KDA/team/gold antes de LastDead  +12
LastDeadPosition                 +3
ControllingCharacter              wire 58
```

Capacidades runtime comprobadas en `native-layout-metrics.tsv`:

| Struct | NetSerialize custom | Comandos reales |
|---|---|---:|
| `FUniqueNetIdRepl` | sí | 1 |
| `HeroMasteryData` | no; capability `0x140803190` | 7 |
| `LastDeadPosition` (`FVector`) | no | 3 |

Por eso PlayerId=24 y UniqueId=27. HeroMasteryData empieza en wire36, LastDeadPosition en 55 y ControllingCharacter en 58. Aunque el resultado numérico es 20 menos que el layout antiguo, se obtuvo evaluando cada hoja y cada grupo, no aplicando `-20/-21` de antemano.

## 3. Assets BP y herencia

Los campos BP se añaden al final y no renumeran propiedades heredadas.

| Asset | ChildProperties | Net propias | Consecuencia |
|---|---:|---:|---|
| `OP_CharacterBP_C` | 33 | 0 | no añade comandos |
| `Hero_Twinblast_C` | 0 | 0 | total nativo 53; no añade comandos |
| `OP_PlayerControllerBP_C` | 26 | 0 | no añade comandos |
| `OP_PlayerStateBP_C` | 0 | 0 | no añade comandos |

El escáner se validó primero contra OP_CharacterBP, recuperando 33/33 propiedades y consumo hasta 12443. En PC consumió 26 propiedades desde 40273 hasta 41563, todas net=0. La región serial completa de PS no contiene una secuencia ChildProperties. `asset-net-properties.tsv` resume las regiones y fuentes.

## 4. Producción corregida

`server/src/unreal.rs` actualiza:

```text
ACTOR_OWNER_REP_LAYOUT_COMMAND                         35 -> 15
CONTROLLER_PLAYER_STATE_REP_LAYOUT_COMMAND             38 -> 18
PLAYER_ID_REP_LAYOUT_COMMAND                           44 -> 24
PLAYER_UNIQUE_ID_REP_LAYOUT_COMMAND                    47 -> 27
PAWN_PLAYER_STATE_REP_LAYOUT_COMMAND                   39 -> 19
PAWN_CONTROLLER_REP_LAYOUT_COMMAND                     40 -> 20
CONTROLLER_PAWN_REP_LAYOUT_COMMAND                     39 -> 19
PLAYER_STATE_CONTROLLING_CHARACTER_REP_LAYOUT_COMMAND  78 -> 58
```

Owner=15 es válido para Hero, PC/BP y PS/BP examinados; no se declara una constante universal para cualquier otra subclase de Actor.

`PawnSpawnPlan` reutiliza estos helpers y queda corregido sin cambiar sus firmas. Los proxies existentes de `game.rs` también reutilizan Owner, Controller.PlayerState y PlayerState fields, por lo que sus bytes cambian mediante `unreal.rs` sin editar `game.rs`.

Los decoders de objetos compartidos ahora exigen padding cero, consumo exacto y ausencia de trailing bits. Los handles antiguos se rechazan por comando inesperado o no soportado.

No cambian:

```text
ClientRestart RPC 40
ServerAcknowledgePossession RPC 66
OnPossessToBattleCharacter RPC 71
PC SerializeInt.max 212
PS SerializeInt.max 97
```

## 5. Vectores independientes

`BuildCorrectedPlanVectors.java` generó 20 vectores corregidos y conservó 20 vectores antiguos etiquetados `obsolete_wrong_layout`.

### Contenidos y bunches de objetos

| Caso | Wire | Contenido 35 bits | Bunch 62 bits |
|---|---:|---|---|
| Hero Owner PC4 | 15 | `cbf0400000` | `50c0085886070200` |
| Hero PlayerState PS6 | 19 | `cb30610000` | `50c0085886090300` |
| Hero Controller PC4 | 20 | `cb40410000` | `50c00858060a0200` |
| PC PlayerState PS6 | 18 | `cb20610000` | `10c0085806090300` |
| PC Pawn Pawn8 | 19 | `cb30810000` | `10c0085886090400` |
| PS Owner PC4 | 15 | `cbf0400000` | `40c0085886070200` |
| PS Controlling Pawn8 | 58 | `cba0830000` | `40c00858061d0400` |

### PlayerState fields

| Caso | Capa | Bits | Hex |
|---|---|---:|---|
| PlayerId 256 | contenido | 59 | `8b81010800000000` |
| PlayerId 256 | bunch | 86 | `40c00e580c0c4000000000` |
| UniqueId inválido | contenido | 35 | `cbb0190000` |
| UniqueId inválido | bunch | 62 | `40c0085886cd0000` |
| PlayerId+UniqueId inválido | contenido | 75 | `0b8201080000b0190000` |
| PlayerId+UniqueId inválido | bunch | 102 | `40c01258100c40000080cd0000` |

Todos los hex están en `corrected-vectors.tsv`; `obsolete-vectors.tsv` conserva los valores antiguos sólo como evidencia de regresión.

## 6. Verificación

Ghidra: `analyzeHeadless -noanalysis -readOnly` sobre OverprimeParallel, sin análisis ni escritura del proyecto.

Sonda Rust std temporal:

```text
20/20 corrected Java vectors match Rust
10/10 obsolete contents rejected; strict padding/consumption/trailing passed
proxy helpers and PawnSpawnPlan use corrected handles; RPC vectors unchanged
10/10 bunches packetized and decoded exactly; peer56901 full plan not regenerated
```

`rust-validation.tsv` contiene el resumen. Se comprobaron contenido local y proxies, cinco enlaces del PawnSpawnPlan, ClientRestart/ACK/PS71 inalterados y todos los bunches dentro de paquetes de identidad.

El baseline completo peer56901 de 635 bytes no se regeneró, siguiendo el alcance indicado. Sus helpers PS/PC producen los nuevos bytes; el orquestador regenerará el plan completo.

Verificación final aislada y offline:

```text
rustfmt --check unreal.rs pawn.rs: PASS
cargo fmt --all -- --check: PASS
cargo test --locked: PASS (0 tests existentes, 0 fallos)
cargo build --locked: PASS
```

`CARGO_TARGET_DIR` fue `server/target/layout-correction-cargo`; los temporales se eliminaron al terminar.

## 7. Límites

- No se editaron `game.rs`, `main.rs`, `lib.rs`, `round*`, `movement*` ni `spawn*`.
- No se modificó el codec RPC ni se afirmó aceptación por un cliente real.
- No se añadió soporte para comandos arbitrarios combinados fuera de los campos ya implementados.
- UnitBase no se renumera en esta corrección: no usa el prefijo AActor tratado aquí y sus campos no forman parte del plan base.
- Los vectores antiguos de `pawn-spawn-plan-vectors.tsv` afectados quedan declarados obsoletos; no deben usarse para despliegue.
- No se lanzó UI, no se descargó contenido y no se añadieron dependencias ni tests permanentes.
