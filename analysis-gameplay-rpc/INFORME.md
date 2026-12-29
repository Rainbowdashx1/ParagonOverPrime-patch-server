# RPC cliente→servidor para gameplay básico

## Resultado

Se cerraron e implementaron **15 RPC C→S**: ocho en `AOP_PlayerController` y siete en `UOPSkillComponent`. La producción está únicamente en `server/src/gameplay_rpc.rs`; es autónoma, `std`-only y no añade dependencias ni lógica de habilidades.

La tabla completa con descriptores, thunks, flags, validadores y parámetros está en `rpc-summary.tsv`. Los 24 vectores están en `gameplay-rpc-vectors.tsv`; el resultado de Rust está en `rust-probe-validation.tsv`.

## 1. RPC cerrados

Todos los RPC de esta tabla son **fiables** y viajan por el ActorChannel del PC o del personaje, según el target indicado.

| Clase / RPC | Handle | Max | Parámetros de red | Validación nativa |
|---|---:|---:|---|---|
| PC `AutoLearnSkill` | 91 | 212 | ninguno | `0x140802f70`, siempre true |
| PC `BuyItem` | 92 | 212 | `ItemName:FName`, `InToInventory:ESkillSlot` | siempre true |
| PC `CombineItem` | 103 | 212 | `InTopItemName:FName`, `InToInventorySlot:ESkillSlot` | siempre true |
| PC `LearnSkill` | 124 | 212 | `InSkillSlot:ESkillSlot` | siempre true |
| PC `RequestSwapItem` | 154 | 212 | `OriginSlot`, `TargetSlot:ESkillSlot` | siempre true |
| PC `SellItem` | 160 | 212 | `OriginSlot:ESkillSlot` | siempre true |
| PC `ShopItemUndo` | 187 | 212 | ninguno | siempre true |
| PC `TryGetTargetStatInfos_C2S` | 202 | 212 | `InTargetPlayerBase:ObjectProperty(AActor)` | siempre true |
| Skill `FireChargingSkill_C2S` | 9 | 41 | `SlotData`, `FVector`, `OPCastSkillC2SArgument` | sin `_Validate` generado |
| Skill `NotifyFailedToActivateNextAutoActive_C2S` | 16 | 41 | dos `SlotData` | sin `_Validate` generado |
| Skill `NotifySkillPreparationState_C2S` | 17 | 41 | `SlotData`, `ESkillPreparationStateStatusType` | sin `_Validate` generado |
| Skill `RequestActivateSkillIndex_C2S` | **27** | 41 | `SlotData`, `FVector`, `OPCastSkillC2SArgument` | sin `_Validate` generado |
| Skill `RequestActivateSkill_C2S` | **28** | 41 | `SlotData`, `FVector`, `OPCastSkillC2SArgument` | sin `_Validate` generado |
| Skill `SendCastCancelRequest_C2S` | 32 | 41 | `TArray<SlotData>` | sin `_Validate` generado |
| Skill `SendRangeBaseAttackHitResult_C2S` | 34 | 41 | timestamp, slot, dos IDs, target, location, normal, surface | sin `_Validate` generado |

El orden entre 27 y 28 se verificó regenerando el field cache: lexicográficamente `RequestActivateSkillIndex_C2S` precede a `RequestActivateSkill_C2S` porque `I < '_'`. No se usó el orden físico de la tabla UFunction como handle wire.

Las guardas de oro, espacio de inventario, aprendizaje, cooldown, recursos, posesión, distancia, equipo y checksum pertenecen a las implementaciones posteriores. Los validators triviales o ausentes no proporcionan esas comprobaciones.

## 2. Field caches y clases inspeccionadas

`component-classes/component-class-summary.tsv` se generó desde constructores y class-info, no desde nombres aislados.

| Clase | Class-info | Propiedades net | Funciones net propias | Base | SerializeIntMax | C→S |
|---|---|---:|---:|---:|---:|---|
| `UOPSkillComponent` | `0x144e5a220` | 6 | 32 | 2 | **41** | 7, todos implementados |
| `UPSInventoryManager` | `0x144ec9150` | 4 | 3 | 2 | **10** | 0 |
| `UUnitBase` | `0x144ed3580` | 21 | 5 | 2 | **29** | 0 |
| `UOPSkillSystemReplicationTerminal` | `0x144e6caf0` | 0 | 38 | 2 | **41** | 0 |
| `UOPSkillCrosshairManager` | `0x144e66a60` | 0 | 0 | 2 | **3** | 0 |
| `UUnitRadar` | `0x144e9b790` | 0 | 0 | 2 | **3** | 0 |
| `UOPDirectionComponent` | `0x144d63af0` | 0 | 9 | 2 | **12** | 0 |

La base 2 está cerrada por `UActorComponent.bIsActive` y `bReplicates`. El parent outer de todos estos class-info es `0x143a86790`, el mismo outer de la tabla nativa de `UActorComponent`.

`OP_CharacterBP_C` y `Hero_Twinblast_C` no añaden funciones net. Las cinco `GetSkillStatInfo_LMB/RMB/Q/E/R` de Twinblast son funciones BP locales; no tienen flag `FUNC_Net`. La metadata ya cerrada del personaje mantiene max 50 para los héroes y no añade RPC de ataque por skin.

## 3. Dirección: respuestas y callbacks

Estas rutas no deben tratarse como C→S:

| RPC | Clase / handle | Dirección y fiabilidad |
|---|---|---|
| `OnServerSideCastSkillFailed_S2C_Reliable` | SkillComponent 21/max41 | S→C fiable |
| `PlaySkillNetworkError_S2C` | SkillComponent 25/max41 | S→C no fiable |
| `RequestCancelAttackFunction_S2C_Reliable` | SkillComponent 29/max41 | S→C fiable |
| `OnSkillPreparationStateChanged_S2C_*` | ReplicationTerminal 9/10, max41 | S→C fiable/no fiable |
| `SyncRangeBaseAttackHitResult_S2C_*` | ReplicationTerminal 24/25, max41 | S→C fiable/no fiable |
| `SyncSkillStateAndColliderCreation_S2C_*` | ReplicationTerminal 30/31, max41 | S→C fiable/no fiable |
| `INV_SyncItem_S2C` | InventoryManager 6/max10 | multicast, fiable; sin bit NetClient |
| `SyncInventoryAll_S2C_Internal` | InventoryManager 7/max10 | multicast, fiable; sin bit NetClient |
| `NotifyDeath_S2C_*` | UnitBase 24/25, max29 | multicast fiable/no fiable |
| `NotifyRespawn_S2C_Reliable` | UnitBase 26/max29 | multicast fiable |
| `SpawnAddExpEffect` | UnitBase 27/max29 | S→C no fiable |
| `UpdateViewDirection` | PC 206/max212 | S→C fiable |

El mapa completo está en `component-classes/component-net-functions.tsv`.

Callbacks locales confirmados por flags sin `FUNC_Net`:

- `AOP_PlayerController.PressAttack` (`0x145d91800`, `0x4020401`).
- `AOP_PlayerController.OnClientSideAttack` (`0x145d90f90`, `0x8020c00`).
- `AOP_PlayerController.CaptureTargetForInfo` (`0x145d8fbe0`, `0x4020401`).
- Las funciones `GetSkillStatInfo_*` y los eventos de input de `Hero_Twinblast_C`.

## 4. Bindings Q/E/R/RMB y ataque

`ini/DefaultInput.ini:145-152` fija:

| Tecla | Action binding | `ESkillSlot` asociado | Valor |
|---|---|---|---:|
| LMB | `Fire`; también `ActivateCast` en modo cast | `ESS_BaseAttack` | 2 |
| Q | `SkillActivation_Q` | `ESS_Q` | 3 |
| RMB | `Fire2`, `SkillActivation_RMB`; también `CancelCast` | `ESS_RMB` | 4 |
| E | `SkillActivation_E` | `ESS_E` | 5 |
| R | `SkillActivation_R` | `ESS_Ultimate` | 6 |

Los valores proceden de `structs/enum-entries.tsv`. Por tanto no hay handles RPC distintos para Q/E/R/RMB: el slot viaja dentro de `SlotData` en los handles 27/28. La cancelación usa 32 y el hit de ataque ranged usa 34.

La correspondencia anterior combina bindings INI y entradas del enum. El call site concreto que despacha cada Action al writer no quedó localizado por referencias directas; no se afirma una selección automática entre 27 y 28 para una tecla concreta.

## 5. Serialización cerrada

### Framing

Para PC:

```text
params    = por cada parámetro Parm: present:1 + valor si present=1
command   = SerializeInt(handle,212) + packed(paramsBitLen) + params
content   = P=0:1 + A=1:1 + packed(commandBitLen) + command
```

Para SkillComponent, C→S:

```text
command   = SerializeInt(handle,41) + packed(paramsBitLen) + params
content   = P=0:1 + A=0:1 + packed(componentNetGUID)
            + packed(commandBitLen) + command
```

No se añade `stable`/clase en este contenido C→S. El bit `stable=1` documentado para componentes S→C pertenece a otra dirección.

### Tipos

- `FName`: mapped `1 + packed(index)`; literal `0 + FString + u32 number`.
- Objeto mapeado: `packed(NetGUID)`. El codec rechaza NetGUID 1/exports inline; los objetos deben estar mapeados previamente.
- `ESkillSlot`: 6 bits, entradas 0..38 (`ESS_Max=38`). `UnderlyingType` no es un parámetro ni un campo wire.
- `ESlotDataType`: 2 bits, 0..3. `ESkillCastType`: 2 bits, 0..2. Estado de preparación: 2 bits, 0..3.
- `SlotData`: `i32 ReplicatedTableUniqueIndex + Slot:6 + DataType:2`, siempre **40 bits** dentro del struct. No hay presencias internas.
- `OPCastSkillC2SArgument`: `SkillCastType:2 + MainTarget object + Target object + bool:1`.
- `FVector`: tres `float32`, 96 bits.
- `TArray<SlotData>`: `u16 count` y luego elementos de 40 bits.
- `Vector_NetQuantize`: `SerializeInt(header,20)` y tres `SerializeInt(component,1<<(header+2))`. Rust conserva header/componentes raw y ofrece el valor escalado.
- `Vector_NetQuantizeNormal`: tres `SerializeInt(raw,65536)`, es decir 16 bits por componente. Rust conserva los valores raw.
- `InHitSurface`: `ByteProperty` con enum `PhysicalSurface`, 6 bits para valores 0..63 (`SurfaceType_Max=63`). El serializer común `0x141f51d30` usa 8 bits sólo cuando no hay enum.

Los CppOps `HasNetSerialize` de `SlotData` y `OPCastSkillC2SArgument` son `0x140803190 → false`; se serializan campo a campo. Los serializers de los dos vectores de hit están en `vtables-and-ops/Hit*-net_serialize-*.c`. La vtable `0x144f36ab0` fija `ByteProperty+0x98 = 0x141f51d30` (`property-vtables.tsv`); las entradas `SurfaceType_Default..SurfaceType_Max` están en `structs/enum-entries.tsv`.

### Decodificación estricta

`server/src/gameplay_rpc.rs` exige handle soportado, máximo de clase, packed integers canónicos, enums conocidos, terminadores/UTF válidos, arrays dentro de los bits restantes, padding físico cero y consumo exacto en parámetros/comando/contenido. `Option` conserva la diferencia entre ausente y valor default presente.

## 6. Exports/mappings requeridos

La tabla operativa completa está en `required-exports.tsv`.

1. **PC inventario/aprendizaje:** el ActorChannel 1 y el PC ya mapeados. No llevan referencia a `InventoryManager`.
2. **Todas las RPC SkillComponent:** exportar/mapear antes el subobjeto default `SkillComponent`, con el héroe/`OPCharacter` como outer. El contenido lleva su NetGUID.
3. **Targets:** `MainTarget`, `Target`, `InTarget` e `InTargetPlayerBase` necesitan el mapping del actor real cuando no son null. La metadata declara `AActor` (`0x143a7f2d0`); no se cerró una restricción de clase a PlayerBase.
4. **FName mapped:** el llamador debe conocer el índice de name map. La forma literal evita ese requisito.
5. **ReplicationTerminal/InventoryManager:** se exportan antes de sus propias respuestas S→C, pero no son targets de los comandos C→S implementados.
6. **UnitBase:** no es target wire de ninguno de estos C→S y no sustituye al actor target.

## 7. Vectores

Son sintéticos, generados por `scripts/ExportGameplayRpcVectors.java` dentro de Ghidra; no son capturas oficiales. La tabla completa incluye parámetros/comando/contenido en `gameplay-rpc-vectors.tsv`.

| Vector | Bits params/comando/contenido | `content_hex` |
|---|---:|---|
| `pc_auto_learn` | 0 / 15 / 25 | `7A 6C 01 00` |
| `pc_buy_mapped_300_slot11` | 25 / 40 / 50 | `42 71 65 CE 22 B8 00` |
| `pc_learn_q` | 7 / 22 / 32 | `B2 F0 1D 0E` |
| `pc_swap_11_12` | 14 / 30 / 40 | `F2 68 72 5C 32` |
| `pc_target_guid300` | 17 / 33 / 43 | `0A 29 8B CC 22 00` |
| `skill_activate_base_attack` | 166 / 187 / 213 | `50 DC 09 F0 26 81 FF FF FF FF 82 01 00 00 7F 00 00 40 80 01 00 00 00 06 90 45 00` |
| `skill_activate_index_q` | 158 / 179 / 205 | `50 9C 09 EC 1E 81 2A 00 00 00 83 01 00 00 00 00 00 00 00 00 00 00 00 00 00 0A 01 10` |
| `skill_prepare_rmb_started` | 44 / 57 / 75 | `50 C8 45 AC 07 00 00 00 84 01` |
| `skill_cancel_two` | 97 / 111 / 129 | `50 78 83 C2 05 00 6E 00 00 00 06 71 00 00 00 0C 01` |
| `skill_hit_full` | 231 / 253 / 279 | `50 EC 0B 88 CF 02 01 00 90 82 36 01 00 00 08 46 1F 00 00 08 7D 00 00 30 8B A0 48 DB 00 80 FF FF 00 00 09` |

## 8. Verificación

- Binario de `OverprimeParallel`: SHA256 `36b26c91f313e57dfe4585c854ea639687a1d0e566c71779474b951250747b6f`, base `0x140000000`.
- Ghidra 12.2 con `analyzeHeadless -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly`, JDK indicado por el usuario.
- Una sonda `DisassembleExactRange` inició analizadores automáticos; se canceló, no se usó su salida y el archivo read-only descartó los cambios. Las evidencias citadas proceden de lecturas de memoria, descriptores y decompilaciones dirigidas `.pdata`.
- Rust: **24/24 vectores** idénticos en bytes/bits en parámetros, comando y contenido; roundtrip completo. **208 casos inválidos** rechazados: truncados en cada capa, trailing bits, padding no cero, enums/handles inválidos, targets incorrectos y property payload.
- `rustc --edition=2024 --crate-type=lib server/src/gameplay_rpc.rs`: OK.
- `rustfmt --edition 2024 --check server/src/gameplay_rpc.rs`: OK.
- `cargo test --offline --target-dir target/gameplay-rpc-standard-test`: OK en lib, main, `patch_client` y doc-tests.
- Sondas, fuentes temporales, ejecutables/PDB y targets de verificación fueron eliminados. No se añadieron tests permanentes, dependencias, UI, descargas ni reinicios.

## 9. Límites de integración

1. No se lanzó cliente/servidor ni se validó aceptación runtime posterior a posesión; los vectores son derivados de metadata.
2. El módulo no está registrado en `lib.rs` ni conectado al dispatcher porque esos archivos estaban fuera del alcance. La integración debe resolver mappings y bunch fiable/secuencia.
3. No se implementó lógica de compra, aprendizaje, cast, daño, cooldown o targeting. Los codecs no prueban autorización ni validez semántica.
4. La elección nativa entre handle 27 y 28 para cada situación de input no quedó cerrada. Ambos formatos están implementados y no deben tratarse como intercambiables por nombre.
5. Las conversiones float→wire de writers para `Vector_NetQuantize` y `Normal` no se exponen; los codecs raw sí codifican/decodifican todos sus patrones wire válidos.
6. No se implementaron exports inline NetGUID, name-map resolution ni los schemas de respuestas S→C. Esas rutas necesitan su propia integración.
7. Los máximos corresponden a las clases nativas instanciadas por Twinblast. Si otra skin sustituye un componente por una subclase BP con campos net, debe recalcularse su máximo.

## 10. Integración posterior del dispatcher PC

El orquestador registró `gameplay_rpc` y añadió `ClientRpcEvent::PcGameplay`. Los ocho RPC de OP_PlayerController se decodifican en el canal1 fiable y pueden compartir un mismo bunch con JoinBattle/selección/posesión, conservando orden y parámetros. Main los registra con `decoded_only=true`; no produce ACK, compras, aprendizaje, daño ni cambios de inventario automáticos. Una sonda temporal cubrió los ocho formatos y un bunch LearnSkill+JoinBattle, y fue eliminada.

Los siete SkillComponent C2S permanecen sin conectar al dispatcher hasta disponer del export/mapping real del default SkillComponent con su Pawn como outer. Los targets no nulos también requieren mappings reales. La versión final del codec usa PhysicalSurface de6 bits y los24 vectores/208 casos inválidos descritos arriba.
