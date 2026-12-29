# RepLayout de `APlayerState.PlayerId` y `APlayerState.UniqueId`

## Resultado

Los dos formatos quedaron cerrados sobre `ParagonClient-Win64-Shipping.exe` (MD5 importado por Ghidra `591134083e0ff1b5e5b60be2ba1a0fe2`) y están implementados en `server/src/unreal.rs:1033-1154`.

| Campo | Handle de cache | Comando RepLayout | Valor serializado |
|---|---:|---:|---|
| `PlayerId` | 16 | **44** | `IntProperty`, 32 bits little-endian |
| `UniqueId` | 19 | **47** | hoja custom `FUniqueNetIdRepl`, bytes auto-delimitados |

`OP_PlayerStateBP_C` conserva `SerializeInt.max = 97`. Ese máximo pertenece al cache de campos/RPC; los comandos RepLayout anteriores se escriben como enteros packed y no usan `SerializeInt(…, 97)`.

## 1. Cálculo de comandos

`AActor` aporta 37 comandos: cuatro bool, `RemoteRole`, 17 de `ReplicatedMovement`, 12 de `AttachmentReplication`, `Owner`, `Role` e `Instigator`. Después, el orden por offset/nombre de las propiedades replicadas de `APlayerState` produce:

```text
38 bFromPreviousLevel
39 bIsABot
40 bIsInactive
41 bIsSpectator
42 bOnlySpectator
43 Score
44 PlayerId
45 Ping
46 StartTime
47 UniqueId
48 PlayerNamePrivate
```

`PlayerNamePrivate=48` valida que `UniqueId` consume un solo comando. Los handles nativos 16/19 no se usaron como comandos.

Descriptores comprobados:

- `PlayerId`: descriptor `0x1455b9868`, tipo 3, offset `0x224`; la vtable del tipo 3 es `0x144f36f90` y su serializador `0x141f54fe0` copia cuatro bytes.
- `UniqueId`: descriptor `0x1455b9a98`, tipo 25, offset `0x250`; getter **real** `0x143b8d4c0`, params `0x145e88710`.
- El getter `0x143b8d4f0 -> 0x145e88310` mencionado en el punto de partida pertenece a `Vector_NetQuantize100`, no a `UniqueId`.

Evidencias: `native-descriptors.tsv`, `numeric-vtables.tsv`, `unique-id-struct.tsv`, `player-state-field-validation.tsv` y `decompiled-initial/`.

## 2. Por qué `UniqueId` es una hoja custom

`FUniqueNetIdRepl` tiene tamaño `0x28`, hereda de `UniqueNetIdWrapper` y refleja únicamente `ReplicationBytes`, un `TArray<uint8>` en offset `0x18`. El constructor `0x143b8b340` deja ese array vacío y el setter `0x140e46cb0` copia el identificador y vuelve a vaciarlo.

Los flags estáticos `0x1` no bastan para calcular el layout. El registro `0x141e15820` consulta las capacidades runtime de CppOps:

- `CppOps+0x68 -> 0x140802f70`, que devuelve 1;
- el registro añade `0x400` (`NetSerializeNative`) a los flags runtime;
- `0x1438ba9d0` crea por ello una hoja, no los comandos de un array dinámico;
- `StructProperty+0x98`, `0x141f5fbe0`, invoca `CppOps+0x78 -> 0x143b8c440 -> 0x14376fc80`.

Al guardar, `0x14376fc80` llama a `0x14376ea40` si `ReplicationBytes` está vacío y escribe directamente sus bytes mediante `Archive+0x150`. No se emiten `uint16 Num`, handles internos de array, change mask, bit de presencia ni longitud exterior. La longitud está delimitada por el propio contenido.

Evidencias: `unique-id-cpp-ops.tsv`, `unique-id-instance-vtable.tsv`, `decompiled-registration/`, `decompiled-serializers/` y `decompiled-unique-net/`.

## 3. Codec de `ReplicationBytes`

La generación en `0x14376ea40` y la lectura en `0x14376fc80` fijan este formato:

```text
flags: u8
if flags >> 3 == 31:
    custom_type: FString
match flags & 3:
    0: text: FString
    1: length: u8; data: [u8; length]
    3: inválido únicamente en la forma canónica flags == 0x03; sin más datos
    2: combinación no emitida; el decoder estricto la rechaza
```

En modo bytes puede estar presente también el flag independiente `0x04`: por ejemplo `0xfd` representa tipo custom (`31 << 3`), modo bytes (`0x01`) y `0x04`. El decoder replicado específico de `unreal.rs:1998` lo admite; el decoder de Login no se modificó.

El identificador inválido/default se codifica como un único byte `03`. Un `UniqueId` presente con otro valor no tiene bit de presencia adicional. El codec conserva `flags`, `custom_type` y datos del `UniqueNetId` recibido; no reutiliza la alternativa de Login formada por `int32 tamaño + datos + FString tipo`.

## 4. Bits y framing

Sea `L` el número de bytes del codec `ReplicationBytes` anterior.

```text
PlayerId solo:
  debug:1 = 0
  packed(44):8
  player_id:32
  packed(0):8
  total = 49 bits

UniqueId solo:
  debug:1 = 0
  packed(47):8
  replication_bytes:8*L
  packed(0):8
  total = 17 + 8*L bits

Ambos, en orden 44 -> 47:
  total = 57 + 8*L bits
```

`ActorContentBlock` añade `P=1`, `A=1`, `packed(payload_bit_count)` y el payload. El bunch usa actor channel 4, no fiable, sin open ni exports; reutiliza `encode_unreliable_actor_bunch_on_channel`.

Todos los vectores son **sintéticos generados con Ghidra; ninguno procede de una captura oficial**. Están en `player-state-field-vectors.tsv`. Ejemplos:

| Caso sintético | Capa | Bits | Hex |
|---|---|---:|---|
| PlayerId 256 | valor | 32 | `00010000` |
| PlayerId 256 | RepLayout | 49 | `b0000200000000` |
| PlayerId 256 | contenido | 59 | `8bc1020800000000` |
| PlayerId 256 | bunch canal 4, max 1024 | 86 | `40c00e580c164000000000` |
| PlayerId 257 | RepLayout | 49 | `b0020200000000` |
| UniqueId inválido | valor | 8 | `03` |
| UniqueId inválido | RepLayout | 25 | `bc060000` |
| UniqueId custom bytes | valor | 216 | `f90f00000053796e7468657469634279746573000600017f80feff` |
| UniqueId custom bytes + flag `0x04` | valor | 216 | `fd0f00000053796e7468657469634279746573000600017f80feff` |
| PlayerId 256 + UniqueId custom bytes | RepLayout | 273 | `b000020000bcf21f000000a6f2dce8d0cae8d2c684f2e8cae6000c0002fe00fdff0100` |
| PlayerId 256 + UniqueId custom bytes | contenido | 291 | `8f10c002080000f0ca7f00000098ca73a3432ba34b1b13caa32b9b03300008f803f4ff0700` |
| PlayerId 256 + UniqueId custom bytes | bunch canal 4, max 1024 | 318 | `40c048788400164000008057fe030000c0549e1b1d5a195dda98501e5dd91c800140c01fa0ff3f00` |

Los bytes finales tienen padding cero. Los decoders exigen consumo exacto y rechazan padding distinto de cero, comandos desconocidos, duplicados, orden invertido y packed no canónico.

## 5. API Rust

`PlayerStateReplicationFields` contiene `player_id: Option<u32>` y `unique_id: Option<UniqueNetId>`; al menos uno debe estar presente. Funciones públicas:

- `encode_player_state_fields_replayout` / `decode_player_state_fields_replayout`
- `encode_player_state_fields_content` / `decode_player_state_fields_content`
- `encode_player_state_fields_bunch`

Constantes: `PLAYER_ID_REP_LAYOUT_COMMAND=44`, `PLAYER_UNIQUE_ID_REP_LAYOUT_COMMAND=47` y `PLAYER_STATE_ACTOR_CHANNEL_INDEX=4`.

## 6. Verificación

La sonda Rust temporal se ejecutó con:

```text
cargo run --offline --manifest-path target/player-fields-probe/Cargo.toml \
  --target-dir target/player-fields-probe-build
```

Resultados (`rust-probe-validation.tsv`):

- 27 vectores Ghidra comparados byte a byte y por longitud en siete casos;
- roundtrip y consumo exacto de RepLayout/contenido;
- siete bunches encapsulados y decodificados en un paquete de identidad real del codec;
- valores límite PlayerId `0`/`u32::MAX` y 255 bytes de UniqueId;
- 18 grupos de entradas inválidas rechazadas;
- padding cero comprobado en todas las salidas.

Los seis bunches previos se capturaron antes del cambio mediante las mismas llamadas públicas de `game.rs` y se compararon después: **idénticos en bytes y bits**. CRC y longitudes: `existing-bunches-validation.tsv`.

Comandos finales, todos satisfactorios:

```text
cargo fmt --check
cargo test --offline                 # 0 tests, resultado ok; la cobertura es la sonda anterior
cargo build --offline --target-dir target/player-fields-check
```

Los vectores y metadatos se regeneran con `scripts/BuildPlayerStateFieldVectors.java` mediante `analyzeHeadless -noanalysis -readOnly` sobre `OverprimeQuick`.

Después de validar se eliminaron `target/player-fields-probe`, `target/player-fields-probe-build`, `target/player-fields-baseline` y `target/player-fields-check`.

## 7. Alcance

No se modificó `game.rs`, `main.rs`, `lib.rs` ni `reliable.rs`, y no se lanzó cliente/UI. La aceptación por un cliente real queda pendiente de la integración posterior. El decoder deliberadamente acepta sólo los comandos 44/47. El bunch implementado es la actualización posterior al open de PS6; apertura, exports, retransmisión y scheduling pertenecen a otra capa.

La representación Rust conserva y reproduce el identificador, pero no crea objetos nativos de plataforma ni valida la pertenencia de un tipo a un subsistema concreto. Los valores de los vectores son artificiales y no identifican cuentas reales.
