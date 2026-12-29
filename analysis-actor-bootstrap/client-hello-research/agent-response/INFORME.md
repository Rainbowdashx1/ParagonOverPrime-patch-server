# RPC `HadServerRevisionCheck` (S→C, handle 113, max 212)

## Resultado

Se reconstruyó el formato RepLayout de los parámetros, del struct `ResponseClientHello`, de los tres arrays y del bunch fiable posterior a la apertura del `PlayerController`. La implementación está en `server/src/unreal.rs:1368-1822`; no forma parte de la integración de `game.rs` ni de `main.rs`.

El caso inicial queda cerrado cuando `PlayerArray` está vacío y `PlayerBotName` es el `FText` vacío del CDO:

| Capa | Bits |
|---|---:|
| `ResponseClientHello` | 92 |
| parámetros | 175 |
| comando handle 113/max 212 | 198 |
| `ActorContentBlock` | 216 |
| bunch fiable, canal 1, `ChSequence=2`, sin exports | 366 |

Los bytes exactos de las cinco capas están en `had-server-revision-check-vectors.tsv`, vector `new_server_empty_player_array`. La secuencia 2 es válida para el primer fiable posterior a la apertura que consumió 1, siempre que no exista otro fiable intermedio. El encoder Rust recibe la secuencia explícitamente y no fija ese estado runtime.

`PreviousPlayerInfos` se construye desde `GameState+0x238`, que el descriptor heredado identifica como `PlayerArray`. Por tanto, «servidor nuevo sin partida previa» no demuestra por sí solo que este array esté vacío cuando se procesa el primer `ClientHello`: puede contener jugadores actuales. Rust lo representa como una lista proporcionada por el llamador. El vector mínimo está condicionado expresamente a `PlayerArray` vacío; no selecciona jugadores ni nombres por cuenta propia.

## 1. Parámetros y presencia

La `UFunction` es `0x145d90630`, handle 113, flags `0x1020cc0` (cliente y fiable), con `parms_size=0x60`. Sus propiedades están en `../agent-native/had-server-revision-check-properties.tsv`.

| Orden | Campo | Default/presencia | Valor presente |
|---:|---|---|---|
| 0 | `InServerRevision` | `FString` vacío; bit de presencia | `FString` ANSI o UTF-16LE |
| 1 | `InServerRoundStatus` | `ERS_WAITING=0`; bit de presencia | 7 bits, máximo nativo 100 |
| 2 | `InServerData` | el writer nativo lo emite siempre | campos del struct, sin bits de presencia internos |

La razón de que `InServerData` no se omita aunque todos sus miembros sean default está en `decompiled-created-comparison/141f5f7f0.c:20-25`: `StructProperty::Identical` devuelve falso cuando el otro puntero es nulo. El writer RPC `0x1438e04f0` escribe por tanto presencia 1. El decoder Rust admite también la forma ausente como caso genérico, pero `HadServerRevisionCheckParams::new_server` siempre usa `Some(ResponseClientHello)`.

El comando conserva el framing ya demostrado: `SerializeInt(113,212)`, `packed(parameterBitLength)` y los bits exactos. El contenido usa `P=0`, `A=1`, longitud packed y ese comando. No se añaden handles ni enteros del thunk receptor al payload.

## 2. Esquema de `ResponseClientHello`

Los metadatos estáticos parten de `0x145d792f0`: tamaño `0x48`, alineación 8, doce descriptores en la tabla `0x144c1c6e0`. Los descriptores de elemento y de array son entradas distintas; sus índices no son handles de red.

| Offset | Campo | Serialización dentro de `InServerData` |
|---:|---|---|
| `0x00` | `RespawnTimers` | `u16 Num`; por elemento, `UnitBase` como NetGUID y `RespawnRemainTimeSecond` como `float` de 32 bits |
| `0x10` | `PreviousPlayerInfos` | `u16 Num`; elementos descritos abajo |
| `0x20` | `ARAMSelectables` | `u16 Num`; cada elemento es un `FName` de red |
| `0x30` | `RejoinStatus` | `EUserRejoinedType`, 2 bits |
| `0x31` | `GamePauseState` | `EGamePauseState`, 2 bits |
| `0x38` | `Pauser` | referencia NetGUID |
| `0x40` | `PausedSince` | `float` de 32 bits, little-endian |

`0x1438e3300` escribe o lee el contador dinámico como `uint16` y después procesa cada elemento (`decompiled-replayout/1438e3300.c:25-44,57-72`). No hay un `u32 Num`, una longitud por elemento ni bits de presencia por miembro anidado. Los CppOps de los tres structs devuelven falso en el slot de serialización nativa custom (`property-vtable-slots.tsv`), por lo que `0x1438ba9d0` expande sus propiedades.

### `UnitRespawnTimeInfo`, tamaño `0x10`

Getter `0x141a90e60`, descriptor `0x145d79390`, tabla `0x144c1cf70`:

```text
0x00  UnitBase                  ObjectProperty -> NetGUID
0x08  RespawnRemainTimeSecond   FloatProperty  -> 32 bits
```

Evidencia: `unit-respawn-time-info-properties.tsv`, `initial-pointers.tsv` y `decompiled-struct-ops/141a91400.c`.

### `PlayerInfoForRejoinedUser`, tamaño `0x50`

Getter `0x141a90e90`, descriptor `0x145d79340`, tabla `0x144c1cca8`:

```text
0x00  PlayerState    ObjectProperty -> NetGUID
0x08  HeroID         NameProperty   -> FName de red
0x10  HeroSkinID     NameProperty   -> FName de red
0x18  PlayerName     StrProperty    -> FString
0x28  PlayerBotName  TextProperty   -> FText
0x40  SpellID        u16 Num + FName de red por elemento
```

Evidencia: `previous-player-info-properties.tsv` y `decompiled-struct-ops/141a91380.c`. El tipo 20 quedó corregido como `NameProperty`: su `SerializeItem=0x141f55080` llega al virtual de archive `+0x140`; `0x141e25570` y `decompiled-created-class-reference/141f13f40.c` demuestran el serializador de `FName`. No son punteros `UClass`.

Un `FName` usa un bit de mapeo. La forma mapeada lleva índice packed; la literal lleva `FString` y `u32 number`. El writer admite índices hasta `0x19a` y el receptor hasta `0x2be`. Rust reutiliza `NetworkName` sin crear mappings concretos.

### `FText` vacío

`TextProperty+0x98 = 0x141f7a830` llega al virtual de archive `+0x138`; la vtable del bit writer lo resuelve a `0x141d71dd0`, y de ahí a `0x141cbbb00/0x141cbbb70`. En el caso default, `FUN_141c89bc0` fija flags cero y el serializador escribe:

```text
flags: u32 = 0
history: i8 = -1 (0xff)
```

Total: 40 bits. Evidencia: `decompiled-ftext/141cbbb70.c:417-466`, `decompiled-class-reference/141c89bc0.c` y `net-bit-writer-vtable.tsv`.

El codec implementa únicamente este valor demostrado como `NetText::Empty`. Rechaza flags no default e historiales no vacíos; no inventa la gramática de historiales con formato, argumentos o tablas para bots que los utilicen.

## 3. Enums

Los descriptores y pares nombre/valor están en `decompiled-initial/141aa6560.c`, `decompiled-initial/141aa34d0.c` y `enum-and-struct-pointers.tsv`.

```text
EUserRejoinedType:
  0 EURT_FirstJoined
  1 EURT_RejoinedButFirstClientHello
  2 EURT_Rejoined

EGamePauseState:
  0 EGPS_None
  1 EGPS_Paused
  2 EGPS_ResumeCountDown
```

Al ser máximo 2, el serializador `0x141e37e90` usa 2 bits. Rust rechaza el valor 3. `ERoundStatus` conserva los dieciséis valores ya recuperados y sus 7 bits.

## 4. Valores iniciales demostrados

- **Revisión `80843`.** El constructor concreto `0x141b55f20` de `OP_GameInstance` reserva seis unidades para el `FString+0x478` y copia `0x144ae1098` (`decompiled-leaf-codecs/141b55f20.c:40-49`). `game-instance-version-strings.tsv` decodifica `80843`. Es el mismo campo copiado por `0x14191dad0` para la respuesta.
- **Round status `ERS_WAITING=0`.** `0x141bbc9a0` escribe `0x02010a00` en `RoundHandler+0x1f8`; su byte bajo es cero. Los helpers anteriores a la respuesta leen ese estado, pero no lo sustituyen en la rama inicial examinada (`decompiled-created-pre-response/141689990.c:93-115` y `decompiled-pre-response-helpers/141775d40.c`).
- **Rejoin default `EURT_FirstJoined=0`.** El constructor `0x1417510e0` pone a cero el dword `PC+0x600`; la implementación de `ClientHello` no contiene una escritura directa a ese campo antes de construir la respuesta.
- **Pausa default.** El constructor `0x141bbc9a0` deja `RoundHandler+0x190` (`Pauser`), `+0x198` (`GamePauseState`) y `+0x1a0` (`PausedSince`) a cero. Por tanto: `EGPS_None`, null y `0.0f`.
- **RespawnTimers vacío.** La fuente es `GameState+0x288 -> OPUnitManager+0x270`. El constructor `0x1416de660` pone a cero `+0x270/+0x278` (`decompiled-array-component-constructors/1416de660.c:63-64`).
- **ARAMSelectables vacío.** El virtual `0x141866780` copia el valor asociado al modo en el mapa `GameState+0x5d8`; ese mapa nace vacío y el valor por defecto insertado contiene el array vacío. La copia de salida está en `decompiled-aram-producer/141866780.c:32-55`.
- **PreviousPlayerInfos depende de runtime.** `0x141761fe0` recorre directamente `GameState+0x238/+0x240`, el `PlayerArray` heredado. Deben suministrarse sus entradas reales, incluidos NetGUID, nombres y `FName`; el array vacío sólo corresponde al estado en que no hay entradas.

Con esos defaults y `PlayerArray` vacío, `InServerData` son 48 bits de tres contadores cero, 2+2 bits de enums, 8 bits de NetGUID nulo y 32 bits de float cero: **92 bits**. La revisión presente `80843` ocupa 81 bits incluyendo presencia; round status default se omite con un bit y el struct añade presencia más 92 bits, dando **175 bits** de parámetros.

## 5. Implementación Rust

`server/src/unreal.rs` incorpora:

- `UserRejoinedType`, `GamePauseState`, `NetText`, `UnitRespawnTimeInfo`, `PlayerInfoForRejoinedUser`, `ResponseClientHello` y `HadServerRevisionCheckParams`.
- `OP_SERVER_REVISION="80843"`, handle 113 y canal Actor 1.
- `HadServerRevisionCheckParams::new_server(previous_player_infos)`, que fija revisión, round status default y defaults de pausa/rejoin, pero exige al llamador la lista de jugadores.
- encode/decode de `ResponseClientHello`, parámetros, comando, contenido y bunch.
- contadores `u16` con comprobación de rango y de bits restantes antes de reservar elementos.
- rechazo de valores enum desconocidos, `FName` fuera de rango, padding no cero, bits sobrantes y truncados.
- bunch sin open/close, sin exports, canal 1 y secuencia explícita. Los objetos no nulos deben estar ya mapeados o usar la referencia inline que corresponda; el encoder no crea exports ni mappings.

Para el primer fiable después de la apertura de PC se usa el vector con secuencia 2. `0x14358f280` preincrementa `OutReliable[channel]` y `0x143756670` serializa ese valor con máximo `0x400`; por ello una apertura con 1 deja 2 como siguiente valor. Una retransmisión conserva su secuencia original.

## 6. Vectores y verificación

`ExportHadServerRevisionCheckVectors.java` generó cinco vectores dentro de Ghidra y un decoder independiente validó framing, valores y consumo en todas las capas:

```text
new_server_empty_player_array   92 / 175 / 198 / 216 / 366 bits
absent_scalars_default_data     92 /  95 / 110 / 120 / 270 bits
present_default_scalars         92 / 134 / 157 / 175 / 325 bits
runtime_status_defaults         92 / 182 / 205 / 223 / 373 bits
nested_arrays_utf16           1010 /1228 /1251 /1269 /1419 bits
```

El último cubre arrays no vacíos, NetGUIDs sintéticos ya mapeados, `FName` mapeados y literales, ANSI/UTF-16, floats, enums 2 y `FText` vacío. Los GUIDs y nombres de prueba no se atribuyen a una sesión oficial. `vector-validation.tsv` registra `valid=true` en los cinco.

Una sonda Rust temporal bajo `server/target/response-rpc-probe` comparó bytes y bits en las cinco capas, hizo roundtrip y comprobó consumo exacto, padding cero, padding no cero, bits sobrantes y **todos los truncados** de cada vector. También verificó canal/secuencia, enums 3, contador sin elementos, `FText` no vacío y límites de secuencia/tamaño. Resultado:

```text
validated 5 vectors at data/params/command/content/bunch layers
```

Comandos del proyecto:

```text
rustfmt --edition 2024 --check src/unreal.rs   PASS
cargo fmt --check                            PASS
cargo test --offline                          PASS (0 tests, lib/main/patch_client/doc-tests)
cargo build --offline --target-dir target/response-rpc-check
                                                PASS
```

Una ejecución anterior de `cargo fmt --check` encontró únicamente un diff concurrente ajeno en `game.rs:881`; el propietario de ese archivo lo corrigió y la repetición global posterior pasó. No se añadieron tests permanentes. Las sondas y directorios de build temporales se eliminan después de los checks.

Todos los análisis usaron `analyzeHeadless -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly` sobre `ghidra/parallel-project/OverprimeParallel`. Las funciones sin definición inicial se disasemblaron o crearon localmente en ejecución read-only; los `summary.tsv` conservan los resultados. No se ejecutó Paragon, cliente, UI, descargas ni despliegue.

## 7. Qué puede responderse y qué falta

Puede emitirse inmediatamente el bunch completo del vector mínimo cuando el estado real es primer join, `RoundStatus=0`, pausa default, arrays de respawn/ARAM default, `PlayerArray` vacío y el siguiente fiable de canal 1 es 2.

Si `PlayerArray` contiene jugadores, el llamador debe proporcionar sus `PlayerInfoForRejoinedUser` reales y asegurar los mappings de objetos/`FName`. El codec ya representa esas entradas con `PlayerBotName` vacío. Para una entrada con historial `FText` no vacío falta implementar ese subtipo; el decoder lo señala y el encoder no ofrece un valor arbitrario. Tampoco se selecciona automáticamente una respuesta en `game.rs`, integración reservada al otro agente.
