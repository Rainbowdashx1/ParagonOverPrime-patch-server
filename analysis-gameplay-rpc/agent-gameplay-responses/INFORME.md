# Respuestas S2C mínimas para gameplay

## Resultado

Se localizaron las cuatro UFunctions S2C y se reconstruyeron sus formatos mínimos. La implementación está en `server/src/gameplay_responses.rs`, es autónoma y `std`-only; no se registró en `lib.rs` ni se conectó al dispatcher.

| Clase / RPC | Handle | Max | Fiabilidad | Target de contenido |
|---|---:|---:|---|---|
| PC `ResponseTargetStatInfo_S2OC` | **155** | 212 | fiable | Actor `OP_PlayerController` |
| Skill `OnServerSideCastSkillFailed_S2C_Reliable` | **21** | 41 | fiable | SubObject `SkillComponent`, `stable=1` |
| Skill `PlaySkillNetworkError_S2C` | **25** | 41 | no fiable | SubObject `SkillComponent`, `stable=1` |
| Skill `RequestCancelAttackFunction_S2C_Reliable` | **29** | 41 | fiable | SubObject `SkillComponent`, `stable=1` |

Las respuestas de SkillComponent pertenecen al ActorChannel del Pawn que posee el componente; el contenido direcciona después al SubObject mediante su NetGUID. `UnitBase` y `ReplicationTerminal` no sustituyen ese target.

Skill21 está cerrado para el `FText` vacío demostrado. Los historiales `FText` no vacíos quedan fuera del codec mínimo y se rechazan explícitamente. Las otras tres respuestas no tienen campos indeterminados.

## 1. Respuesta a PC202

`TryGetTargetStatInfos_C2S` es PC202/max212, fiable, con `InTargetPlayerBase:ObjectProperty(AActor)`. La respuesta concreta es `ResponseTargetStatInfo_S2OC`, PC155/max212, también fiable.

La cadena nativa comprobada es:

```text
PC202 descriptor       0x145d933d0
PC202 receiver thunk   0x141aeedd0
PC202 implementation   0x14177d710
PC155 sender wrapper   0x141ae1360
PC155 descriptor       0x145d91fd0
PC155 receiver thunk   0x141aeaa70
```

`0x14177d710` recorre el mapa nativo y construye dos arrays: claves de un byte y valores `f32`. Después llama a `0x141ae1360`, que copia ambos arrays y ejecuta ProcessEvent para PC155. El thunk receptor `0x141aeaa70` deserializa un objeto y dos arrays antes de llamar al virtual `+0x1008`.

El nombre `ResponseTargetStatInfo_S2OC` está en `0x144ccc4e0`; sus referencias y el registro que conduce a `0x141aeaa70` están en `metadata/name-references.tsv`. El handle 155 procede del field cache PC ya validado, no del índice físico 126 del descriptor.

## 2. Esquemas de parámetros

Cada parámetro `Parm` de nivel superior usa `present:1` y el valor sólo cuando `present=1`. `Option` en Rust conserva la diferencia entre ausente y default presente. Los campos internos de structs no llevan presencias propias.

### PC155 `ResponseTargetStatInfo_S2OC`

```text
present(InTargetPlayerBase):1
si present: packed(NetGUID)                 // ObjectProperty(AActor)

present(InStatMap_Key):1
si present:
    u16 count
    count × EStatusType                     // SerializeInt(...,35): 6 bits

present(InStatMap_Value):1
si present:
    u16 count
    count × float32                         // 32 bits por valor
```

Son dos arrays wire independientes, en ese orden; no se intercalan pares clave/valor. El llamador debe proporcionar las claves y valores correspondientes producidos por su mapa runtime. El codec preserva orden, contadores y presencias, y no reordena ni inventa estadísticas.

`EStatusType` tiene 35 entradas, valores 0..34 (`None` hasta `EST_MAX`), descriptor `0x145d7cdc0`. La lista completa está en `schemas/enum-entries.tsv`.

### Skill21 `OnServerSideCastSkillFailed_S2C_Reliable`

```text
present(InSlotData):1
si present: SlotData

present(InResult):1
si present: SkillCanUseResult
```

`SlotData` conserva el formato ya cerrado:

```text
i32 ReplicatedTableUniqueIndex
ESkillSlot:6
ESlotDataType:2
```

Total: 40 bits. `SkillCanUseResult` tiene descriptor `0x145dcf0a0`, tamaño nativo `0x58`, y `HasNetSerialize=false`; se serializa campo a campo:

```text
u16 CantUseReaons.Count                      // grafía nativa
repetir Count veces:
    ECanUseSkillResult ReasonType:5
    SlotData ReasonArgument:40
FName Result
float32 ResultValue
FText ResultStringOverride                  // este codec: vacío, 40 bits
```

Cada razón ocupa 45 bits. El struct anidado tiene descriptor `0x145dcf140`, tamaño `0x24`, con `ReasonType` en offset 0 y `ReasonArgument` en offset 4; su CppOps también tiene `HasNetSerialize=false`. `ECanUseSkillResult` tiene descriptor `0x145d7df80` y exactamente 28 entradas, valores 0..27, exportadas en `schemas-final/enum-entries.tsv`. `Result` es **FName**, no un entero de enum. Las razones y el resultado son entradas del llamador.

El `FText` vacío usa:

```text
flags: u32 = 0
history: i8 = -1 (0xff)
```

El thunk `0x141bd8fa0` inicializa este texto mediante `0x141c89bc0` y serializa el struct completo. No se sustituye por un string ni por un código de error inventado.

### Skill25 `PlaySkillNetworkError_S2C`

El descriptor `0x145dd0950` tiene `ParmsSize=0`, `PropertyCount=0` y array de propiedades nulo. Por tanto:

```text
params = 0 bits
```

No existe un código de error en los parámetros de esta UFunction.

### Skill29 `RequestCancelAttackFunction_S2C_Reliable`

```text
present(InSkillTableUniqueIndex):1
si present: i32
present(InPreparationStateFinishedReason):1
si present: ESkillPreparationStateStatusType:2
```

El enum tiene cuatro valores 0..3: `Started`, `Stopped_Casted`, `Stopped_UserCanceled`, `Stopped_Interrupted`. El campo `UnderlyingType` de metadata no viaja.

## 3. Comando, contenido y transporte

Comando común:

```text
command = SerializeInt(handle,classMax)
        + packed(paramsBitLen)
        + params
```

Contenido PC155:

```text
P=0:1 + A=1:1
+ packed(commandBitLen)
+ command
```

Contenido Skill21/25/29 para el default `SkillComponent`:

```text
P=0:1 + A=0:1
+ packed(componentNetGUID)
+ stable=1:1
+ packed(commandBitLen)
+ command
```

No se añade clase inline en la forma estable. El bit `stable` pertenece al sentido S→C; el contenido C2S anterior no lo llevaba. La forma `stable=0` con referencia de clase queda fuera de este módulo y se rechaza al decodificar.

La fiabilidad procede de flags nativos (`0x80`) y debe aplicarse al bunch de transporte. No es un campo del payload. `handle()` e `is_reliable()` exponen la metadata; el módulo no elige canal, `ChSequence` ni retransmisión.

Referencias y objetos:

- Los objetos usan NetGUID packed ya mapeado; NetGUID 1/exports inline se rechaza.
- El componente target debe tener NetGUID no nulo.
- `InTargetPlayerBase` admite null wire y su metadata declara `AActor`; no se añadió una restricción de clase inventada.
- `FName` usa `1 + packed(index)` en forma mapeada, o `0 + FString + u32 number` en forma literal.

## 4. API Rust

`TargetStatInfoResponse` y `SkillGameplayResponse` implementan:

```text
encode_params / decode_params
encode_command / decode_command
encode_content / decode_content
handle / is_reliable
```

El contenido de habilidad recibe `component_net_guid` en el encoder y devuelve `(component_net_guid,response)` en el decoder. Los datos públicos son:

- `TargetStatInfoResponse`: target y arrays `Option<Vec<StatusType>>` / `Option<Vec<f32>>`.
- `ServerSideCastSkillFailedParams`: `Option<SlotData>` y `Option<SkillCanUseResult>`.
- `SkillCanUseResult`: razones, `Result:NetworkName`, `ResultValue:f32` y `NetText::Empty`.
- `CancelAttackParams`: índice y estado de preparación opcionales.
- `SkillGameplayResponse::PlaySkillNetworkError`: variante sin payload.

La tabla de firmas está en `api.tsv`; los handles y máximos son constantes públicas en `server/src/gameplay_responses.rs:3-9`.

## 5. Vectores wire

`wire-vectors.tsv` contiene once vectores sintéticos generados por una implementación Java independiente dentro de Ghidra. No son capturas oficiales ni asignaciones NetGUID de producción. Todos incluyen params, comando y contenido con bits y hex.

| Vector | Bits params/comando/contenido | `content_hex` |
|---|---:|---|
| `pc_stats_absent` | 3 / 19 / 29 | `9A 6C 1A 00` |
| `pc_stats_empty_present_guid300` | 51 / 67 / 77 | `1A 6E 9A CD 22 08 00 10 00 00` |
| `pc_stats_two_guid300` | 127 / 143 / 161 | `7E 08 6C FA CF 22 28 00 10 58 05 00 00 00 F4 86 00 00 00 7D 00` |
| `pc_stats_independent_array_presence` | 25 / 41 / 51 | `4A 6D CA 18 00 20 00` |
| `skill_network_error_guid12` | 0 / 13 / 32 | `60 D4 C8 00` |
| `skill_cancel_absent_guid12` | 2 / 15 / 34 | `60 F4 E8 04 00` |
| `skill_cancel_values_guid300` | 36 / 49 / 76 | `64 11 14 EB 48 81 C4 03 00 0A` |
| `skill_failed_absent_guid12` | 2 / 15 / 34 | `60 F4 A8 04 00` |
| `skill_failed_basic_guid300` | 147 / 168 / 203 | `64 11 8C 12 A8 27 02 0F 00 00 00 06 03 00 CC 22 00 00 00 FD 05 00 00 00 F8 07` |
| `skill_failed_reasons_literal_guid12` | 373 / 394 / 421 | `60 AC 30 A8 EB 04 0A 00 BC 2D 00 00 80 41 48 FA FF FF 4F 08 02 00 00 60 2A CF 8D 0E AD 8C 2E 6D 4C AA 6C AE 8E 8D 0E E0 00 00 00 00 00 00 0C 08 00 00 00 E0 1F` |
| `skill_failed_empty_result_guid12` | 99 / 112 / 131 | `60 04 AF C6 02 00 04 00 00 00 00 00 00 00 00 F8 07` |

`SyntheticResult` en el penúltimo vector es únicamente una cadena sintética para ejercitar FName literal; no se propone como resultado runtime.

## 6. Verificación

- Binario: SHA256 `36b26c91f313e57dfe4585c854ea639687a1d0e566c71779474b951250747b6f`, base `0x140000000`.
- Ghidra 12.2, proyecto `ghidra/parallel-project/OverprimeParallel`, `-process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly`. Las decompilaciones dirigidas usan rangos `.pdata`; los cambios read-only se descartan.
- Se fijó `JAVA_HOME=C:\Program Files\Android\openjdk\jdk-21.0.13.1`; el launcher seleccionó JDK 25 ya instalados (Temurin 25.0.5.1 en las decompilaciones y 25.0.4.1 en la última exportación de esquemas). No se descargó ningún runtime.
- Java contra Rust: **11/11 vectores idénticos** en bytes y bits de params/comando/contenido. `diff --strip-trailing-cr` no produjo diferencias.
- Rust: **11/11 roundtrips** completos y **3.224 casos inválidos rechazados**: todos los truncados bit a bit en cada capa, padding no cero, bit sobrante, handles/enums inválidos, NetGUID 0/1 en componente, NetGUID 1 en objeto, targets cruzados, `stable=0` y FText no vacío.
- `rustc --edition=2024 --crate-type=lib --deny warnings server/src/gameplay_responses.rs`: OK.
- Compilación de la sonda real con `--deny warnings`: OK.
- `rustfmt --edition 2024 --check server/src/gameplay_responses.rs`: OK.
- `cargo test --offline --target-dir target/agent-gameplay-responses-standard-test`: OK en lib, main, `patch_client` y doc-tests; el proyecto contiene cero tests registrados.
- Resultado por vector: `rust-validation.tsv`.

## 7. Huecos y límites de integración

1. `ResultStringOverride` sólo tiene codec para `FText` vacío. Flags no default e historiales no vacíos requieren reconstruir los subtipos de historial; el decoder los rechaza. Detalle en `fields-indeterminate.tsv`.
2. Los valores de estadísticas, razones, `Result`, `ResultValue`, NetGUIDs y name-map indices son entradas runtime. El módulo no los deriva ni selecciona respuestas automáticamente.
3. La forma de componente no estable con clase inline y los exports inline NetGUID 1 no están implementados.
4. El llamador debe exportar/mapear antes el `SkillComponent` y sus objetos target, aplicar la fiabilidad en el bunch y administrar secuencias/canales.
5. No se lanzó cliente/servidor para validar aceptación runtime de estos cuatro mensajes. La verificación cubre metadata, decompilación y codecs.
6. No se añadió lógica de cast, cancelación, daño, cooldown, targeting ni combate.

## Archivos

- `handles.tsv`: handles, máximos, dirección, fiabilidad, targets y thunks.
- `addresses.tsv`: direcciones nativas y evidencia asociada.
- `metadata/`: descriptores, parámetros, qwords y referencias FName.
- `schemas/`, `schemas-followup/`, `schemas-final/`: structs, enums y CppOps.
- `decompiled-*/`: implementaciones, senders, thunks y serializers.
- `api.tsv`: API pública.
- `wire-vectors.tsv`: once vectores completos.
- `rust-validation.tsv`: resultados Rust.
- `fields-indeterminate.tsv`: límites y datos runtime no prefijados.
