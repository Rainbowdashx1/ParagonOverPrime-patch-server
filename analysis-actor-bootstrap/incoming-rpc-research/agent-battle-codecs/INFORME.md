# Codecs de los RPC iniciales de batalla

## Resultado

Se añadieron codecs RepLayout en `server/src/unreal.rs:1386-1699` para `JoinBattle` (122), `PossessToMyCharacter_Internal` (132), `ClientRestart` (40) y `ServerAcknowledgePossession` (66). Todos usan `SerializeInt(..., 212)`, exigen el handle esperado, delimitan parámetros/comando/contenido por consumo exacto y rechazan padding físico distinto de cero.

La única producción modificada es `server/src/unreal.rs`. No se modificó dispatcher, posesión, `game.rs`, `main.rs` ni otra lógica; tampoco se añadió ninguna respuesta automática.

## Identidad verificada

| RPC | Clase | Handle | Descriptor | Flags | Parámetros nativos | Thunk |
|---|---|---:|---|---|---|---|
| `JoinBattle` | `AOP_PlayerController` | 122 | `0x145d90e00` | `0x84220cc0` | `FromRespawn:bool`, `InReConnected:bool`; `parms_size=2` | `0x141ae8200` |
| `PossessToMyCharacter_Internal` | `AOP_PlayerController` | 132 | `0x145d917b0` | `0x84220cc0` | ninguno; `parms_size=0` | `0x141ae9670` |
| `ClientRestart` | `APlayerController` | 40 | `0x145e8f7a0` | `0x01020cc0` | `NewPawn:ObjectProperty(APawn)`; `parms_size=8` | `0x143ba8250` |
| `ServerAcknowledgePossession` | `APlayerController` | 66 | `0x145e90b00` | `0x80220cc0` | `P:ObjectProperty(APawn)`; `parms_size=8` | `0x143bac3e0` |

Los handles se regeneraron en `native-field-map/pc-native-handle-map.tsv`: líneas 42, 68, 124 y 134. Los descriptores y propiedades se exportaron de nuevo en `*-descriptor.tsv` y `*-properties.tsv`; los cuatro thunks tienen estado `ok` en `decompiled-thunks/summary.tsv`.

El máximo 212 es el del `OP_PlayerControllerBP_C` ya usado por 95/96. El mapa nativo vuelve a fijar la base BP en 208 (`native-field-map/native-handle-validation.tsv`); las tres funciones net del BP y el `+1` del máximo producen `208 + 3 + 1 = 212`, conforme a `analysis-actor-bootstrap/player-link-research/INFORME.md:80-88`.

## Serialización exacta

`0x1438e04f0` escribe un bit de presencia para las cuatro propiedades porque ninguna tiene el flag `0x20000`. El valor sólo aparece con presencia 1.

### JoinBattle

```text
FromRespawn.present: 1 bit
if present: FromRespawn: 1 bit
InReConnected.present: 1 bit
if present: InReConnected: 1 bit
```

`None` representa ausencia; `Some(false)` representa presencia con valor falso. La llamada nativa con ambos valores default `false,false` se codifica canónicamente como ambos ausentes: dos bits, hex `00`.

### ClientRestart y ServerAcknowledgePossession

```text
Pawn.present: 1 bit
if present: Pawn NetObjectReference, exporting=false
```

El serializador `FObjectProperty+0x98 = 0x141f51e70` llama a `PackageMap+0x278 = 0x14377a690`; éste termina en `0x14376bdb0` y serializa el NetGUID packed. Para un Pawn ya mapeado con NetGUID distinto de 0 y 1 no se añaden outer, path, flags ni exports inline: el valor es únicamente `packed(NetGUID)`. El bit de presencia del parámetro RPC es adicional y sí está presente.

`None` y `Some(NetObjectReference::mapped(0))` son distintos: ausencia de un bit frente a presencia más `packed(0)`, nueve bits en total. Los exports necesarios para resolver un objeto viajan en su stream previo; estos codecs no crean mappings.

### PossessToMyCharacter_Internal

El descriptor tiene `property_count=0` y `parms_size=0`; el thunk pasa directamente al terminador del frame y a validación/implementación sin deserializar propiedades. Por tanto:

```text
parameterPayload: 0 bits
command = SerializeInt(132,212) + packed(0)
command: 16 bits, hex 84 00
content: 26 bits, hex 82 10 02 00
```

No hay bits de presencia ocultos ni un Pawn en este RPC.

### Framing común

```text
command =
    H = SerializeInt(handle, 212)
    M = packed(parameterPayload bit length)
    parameterPayload: M bits

content =
    P = 0: 1 bit
    A = 1: 1 bit
    N = packed(command bit length)
    command: N bits
```

Todo es LSB-first y consecutivo, sin alineación entre campos. El hex incluye padding cero sólo para completar el último byte; el número de bits devuelto delimita el valor real. El desglose está en `wire-format.tsv`.

## API pública

Constantes en `server/src/unreal.rs:1386-1389`:

- `JOIN_BATTLE_HANDLE = 122`
- `POSSESS_TO_MY_CHARACTER_INTERNAL_HANDLE = 132`
- `CLIENT_RESTART_HANDLE = 40`
- `SERVER_ACKNOWLEDGE_POSSESSION_HANDLE = 66`

Tipos:

```rust
JoinBattleParams {
    from_respawn: Option<bool>,
    in_reconnected: Option<bool>,
}
ClientRestartParams {
    new_pawn: Option<NetObjectReference>,
}
ServerAcknowledgePossessionParams {
    pawn: Option<NetObjectReference>,
}
```

Funciones:

- `encode_join_battle_params` / `decode_join_battle_params`
- `encode_join_battle_command` / `decode_join_battle_command`
- `encode_join_battle_content` / `decode_join_battle_content`
- `encode_possess_to_my_character_internal_params` / `decode_possess_to_my_character_internal_params`
- `encode_possess_to_my_character_internal_command` / `decode_possess_to_my_character_internal_command`
- `encode_possess_to_my_character_internal_content` / `decode_possess_to_my_character_internal_content`
- `encode_client_restart_params` / `decode_client_restart_params`
- `encode_client_restart_command` / `decode_client_restart_command`
- `encode_client_restart_content` / `decode_client_restart_content`
- `encode_server_acknowledge_possession_params` / `decode_server_acknowledge_possession_params`
- `encode_server_acknowledge_possession_command` / `decode_server_acknowledge_possession_command`
- `encode_server_acknowledge_possession_content` / `decode_server_acknowledge_possession_content`

Salvo las funciones vacías de 132, los encoders devuelven `Result<(Vec<u8>, usize), String>` y los decoders `(params, bits_consumidos)`. El encoder de parámetros de 132 devuelve `(Vec::new(), 0)`; sus decoders devuelven sólo los bits consumidos. Los comandos/contenidos de 132 no reciben argumentos.

## Vectores sintéticos

Los bytes se generaron con el script independiente `ExportBattleRpcVectors.java`; no proceden de una captura runtime. La tabla completa incluye parámetros, comando y contenido en `battle-rpc-vectors.tsv`.

| Vector | Bits parámetros/comando/contenido | `content_hex` |
|---|---:|---|
| JoinBattle, ambos ausentes | 2 / 17 / 27 | `8A E8 09 00` |
| JoinBattle, `FromRespawn=true`, otro ausente | 3 / 18 / 28 | `92 E8 0D 06` |
| JoinBattle, ambos presentes `false,false` | 4 / 19 / 29 | `9A E8 11 0A` |
| JoinBattle, ambos presentes `true,true` | 4 / 19 / 29 | `9A E8 11 1E` |
| PossessToMyCharacter_Internal | 0 / 16 / 26 | `82 10 02 00` |
| ClientRestart, NewPawn ausente | 1 / 17 / 27 | `8A A0 08 00` |
| ClientRestart, null presente | 9 / 25 / 35 | `CA A0 48 04 00` |
| ClientRestart, NetGUID 8 | 9 / 25 / 35 | `CA A0 48 84 00` |
| ClientRestart, NetGUID 300 | 17 / 33 / 43 | `0A A1 88 CC 22 00` |
| ACK, P ausente | 1 / 17 / 27 | `8A 08 09 00` |
| ACK, null presente | 9 / 25 / 35 | `CA 08 49 04 00` |
| ACK, NetGUID 8 | 9 / 25 / 35 | `CA 08 49 84 00` |
| ACK, NetGUID 300 | 17 / 33 / 43 | `0A 09 89 CC 22 00` |

## Verificación

- Ghidra `analyzeHeadless -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly`, proyectos `OverprimeQuick` y `OverprimeParallel`. Las funciones transientes creadas para thunks/hojas se descartaron al cerrar.
- Sonda Rust temporal bajo `server/target`: **13/13 vectores** coincidieron en bytes y bits en parámetros, comando y contenido; todos hicieron roundtrip con consumo exacto. Se probaron truncados en cada capa no vacía y **20 casos inválidos adicionales**: handles cruzados en los cuatro decoders, trailing bits, padding no cero, payload no vacío en 132 y referencias con flags inválidos. Resultado: `rust-probe-validation.tsv`.
- `rustfmt --edition 2024 --check src/unreal.rs`: **OK**.
- `cargo test --offline --target-dir target/battle-codecs-test`: **OK**, lib/main/patch_client/doc-tests, 0 pruebas permanentes.
- `cargo fmt --check`: `unreal.rs` no produjo diff, pero el comando global sigue fallando por diferencias ajenas en `server/src/overprime.rs:304` y `server/src/rooms.rs:95,103,645,682,756`. Esos archivos no se editaron.
- Se eliminaron `server/target/battle-rpc-probe`, `server/target/battle-rpc-probe-build` y `server/target/battle-codecs-test`. No quedan fuentes de sonda, ejecutables, PDB ni capturas temporales.

## Límites para integrar en game.rs

1. `content` empieza en `ActorContentBlock`. El orquestador debe añadir el bunch fiable del canal PC 1, secuencia, paquete y datagrama con las funciones existentes. Estas funciones no implementan NetField ni retransmisión.
2. `ClientRestart` es servidor→cliente. Debe usarse sólo con el Pawn real ya creado y mapeado; el codec no selecciona clase, crea actores, exporta NetGUID ni ejecuta posesión.
3. `JoinBattle`, `PossessToMyCharacter_Internal` y el ACK entrante necesitan que la integración decida estado y autorización. Aquí sólo se decodifican bytes; no se invoca spawn ni `Possess`.
4. `ServerAcknowledgePossession` se origina en el cliente tras su posesión local. El servidor no debe sintetizarlo ni responder automáticamente a `ClientRestart`.
5. La presencia se conserva explícitamente. Para el `JoinBattle(false,false)` canónico se usan ambos `None`; `Some(false)` fuerza un valor presente y produce otro wire válido.
6. Los vectores cubren referencias mapeadas, null y ausencia. La resolución de objetos y los exports pertenecen al PackageMap del orquestador.
7. No se lanzó cliente/UI y no se verificó aceptación runtime; esa prueba corresponde a una integración posterior.
