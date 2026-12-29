# RepLayout de `ReplicatedMovement` para `Hero_Twinblast_C`

## Resultado

El comando queda cerrado para la cadena `Hero_Twinblast_C → OP_CharacterBP_C → AOP_Character`:

| Concepto | Valor |
|---|---:|
| Field cache handle de `AActor.ReplicatedMovement` | 5 |
| Índice absoluto de comando, cero-based | 5 |
| Handle relativo de raíz serializado en wire | **6** |

El valor **26 no es válido**. No procede ningún desplazamiento Blueprint sobre este campo heredado.

También quedan fijados, sólo como evidencia de layout y sin añadir sus codecs:

| Propiedad | Field cache | Comando absoluto cero-based | Handle wire |
|---|---:|---:|---:|
| `bReplicateMovement` | 2 | 2 | **3** |
| `RemoteViewPitch` | 10 | 17 | **18** |
| `Owner` | 7 | 14 | **15** |
| `APawn.PlayerState` | 11 | 18 | **19** |
| `APawn.Controller` | 12 | 19 | **20** |

Los valores 35/39/40 del plan Pawn anterior no son los mismos índices del mapa nativo de movimiento. Pertenecen a un layout distinto, con structs expandidos, expresado como handles wire uno-based.

## 1. Tres numeraciones diferentes

### Field cache

`0x141e2f790` construye el cache de campos y funciones RPC. AActor aporta diez propiedades net; `ReplicatedMovement` conserva el handle 5 y Owner el 7. APawn añade RemoteViewPitch=10, PlayerState=11 y Controller=12. Los structs no se expanden en este cache.

### Comandos RepLayout

`0x1438d4740` construye comandos de propiedades, sin funciones RPC. `0x1438ba9d0` expande structs o crea una hoja según los flags runtime obtenidos por `0x141e15820`.

El mapa `movement-replayout-command-map.tsv` usa índices cero-based. En wire, cero es el terminador y los handles son uno-based. El iterador `0x1438d8150` lee el handle y resta uno para localizar el comando; `0x1438e0ef0` escribe ese handle con `SerializeIntPacked`.

En la raíz del actor:

```text
wire_handle = absolute_zero_based_command + 1
```

Para comandos anidados, el handle relativo se interpreta dentro de su comando padre. Los campos aquí tratados están en la raíz.

## 2. Por qué aparecen 35/39/40

El cálculo antiguo ignoró la capacidad runtime de CppOps:

- FRepMovement: `CppOps+0x68 = 0x140802f70`, devuelve true; `0x141e15820` añade `0x400` y `0x1438ba9d0` crea **una hoja**. Su serializer es `CppOps+0x78 = 0x143add2c0`.
- Si se expandiera incorrectamente, FRepMovement ocuparía 17 comandos: diferencia **+16**.
- FRepAttachment se expande, pero Vector_NetQuantize100 sí es hoja custom. Su total correcto es **8**, frente a 12 en el cálculo antiguo: diferencia **+4**.

Por tanto:

```text
Owner antiguo cero-based = 5 + 17 + 12 = 34
Owner antiguo wire       = 35
Owner real cero-based    = 5 + 1 + 8 = 14
Owner real wire          = 15

extra de expansión        = 16 + 4 = 20
diferencia de convención  = 1
35 - 14                   = 21
```

Ese 21 explica la comparación numérica entre tablas, no una inserción de 21 comandos antes de ReplicatedMovement.

La verificación ejecutable está en `scripts/VerifyHeroRepLayout.java`, `native-layout-metrics.tsv` y `hero-command-map.tsv`.

## 3. Herencia y assets

`0x141e1cda0` prueba el orden de construcción:

1. llama recursivamente al padre;
2. copia primero la lista heredada;
3. añade después las propiedades propias de la clase hija.

Los campos BP nuevos se agregan al final y no renumeran los campos heredados.

Assets locales:

```text
Hero_Twinblast_C
  export de clase: super_index=-5 → OP_CharacterBP_C
  ChildProperties propias: 0

OP_CharacterBP_C
  export de clase: super_index=-54 → /Script/Overprime.OP_Character
  padre nativo: AOP_Character
  ChildProperties propias: 33
  ChildProperties net: 0
  serial completo consumido hasta offset 12443
```

Por tanto, OP_CharacterBP y Hero_Twinblast añaden **cero comandos** al total nativo de 53. `asset-chain.tsv` resume la cadena completa.

OP_CharacterBP se extrajo del pak local mediante Java/Ghidra `DecryptPakIndex`, entradas 2275480/2275508. Los hashes y metadatos están en `asset-sha256.tsv`, `OP_CharacterBP-*-pak.tsv`, `*-imports.tsv`, `*-exports.tsv` y `*-child-*.tsv`.

El localizador inicial termina ocho entradas antes del contador real de propiedades. El inicio válido es 10721, con 33 campos; `StructProperty/UberGraphFrame` y el consumo hasta 12443 lo confirman. `ExportBlueprintPropertiesAt` conserva además el inner completo de `ArrayProperty(HeroType)`, evitando el desplazamiento de cuatro bytes del extractor antiguo.

El número de campos BP añadidos después del prefijo nativo no cambia los comandos 2/5/17 de AActor/APawn.

## 4. Framing implementado

Producción: `server/src/replicated_movement.rs`.

```text
ActorContent:
  has_property_payload:1 = 1
  target_channel_actor:1 = 1
  packed(layout_bit_length)
  layout

layout:
  debug_markers:1 = 0
  packed(6)                         // handle wire ReplicatedMovement
  FRepMovement payload validado
  packed(0)                         // fin; sólo esta propiedad
```

`UStructProperty::SerializeItem`, `0x141f5fbe0`, comprueba el flag runtime `0x400` y llama directamente a `CppOps+0x78`. No añade presencia RPC, longitud individual, `bOutSuccess`, change mask ni alineación alrededor del payload FRepMovement.

API:

```rust
HERO_TWINBLAST_REP_MOVEMENT_FIELD_CACHE_HANDLE       = 5
HERO_TWINBLAST_REP_MOVEMENT_ZERO_BASED_COMMAND       = 5
HERO_TWINBLAST_REP_MOVEMENT_WIRE_HANDLE              = 6

codec.encode_hero_replayout_actor_content(&movement)
codec.encode_scaled_hero_replayout_actor_content(&quantized)
codec.decode_hero_replayout_actor_content(bytes, bit_len)
```

Se conservan `encode`, `encode_scaled` y `decode` para el payload aislado.

El decoder exige:

- actor del canal y payload de propiedades;
- packed integers `u32` canónicos;
- handle exactamente 6; rechaza expresamente 5 y 26 en las pruebas;
- debug markers ausentes;
- terminador cero y ausencia de comandos adicionales;
- longitud interior y exterior exactas;
- padding cero, consumo completo y ausencia de trailing bits/bytes.

Con los 23 payloads previos, el contenido mínimo mide **51 bits** y el máximo **382 bits**.

## 5. Vectores y validación

`scripts/ExportHeroRepLayoutVectors.java` es independiente del código Rust. Toma los 23 payloads ya validados, construye el framing anterior y comprueba handle, longitudes, contenido y consumo. Salida: `replayout-vectors.tsv`.

La sonda Cargo temporal bajo `server/target/hero-layout-check` compara los 23 contenidos, decodifica y reenvía por la ruta escalada, repite los cinco roundtrips float válidos y ejerce framing malformado. Los resultados finales se conservan en `hero-layout-validation.tsv`.

```text
23/23 ActorContent Java/Rust: bytes y longitudes exactos
23/23 decode y reenvío escalado: exactos
23/23 payloads aislados: regresión exacta
5/5 roundtrips float válidos: exactos
51 prefijos truncados del contenido mínimo: todos rechazados
cargo test: 2 passed, 0 failed, con RUSTFLAGS="-D warnings"
cargo fmt --check: PASS
cargo build: PASS, con RUSTFLAGS="-D warnings"
rustc standalone --deny warnings: PASS
```

La sonda usó `#[path]` sobre el archivo real y no modificó `server/src/lib.rs`.

No se añaden dependencias ni tests permanentes.

## 6. Límites

1. El codec cubre un ActorContent con únicamente ReplicatedMovement. No combina varios comandos, subobjetos ni debug markers.
2. No incluye bunch, canal, secuencia, paquete UDP ni selección de valores de movimiento.
3. No se añadió bReplicateMovement ni RemoteViewPitch al código; sus números son evidencia de layout.
4. Los vectores son sintéticos y no sustituyen una captura de proxies.
5. Las constantes 35/39/40 existentes en otros módulos pertenecen al cálculo antiguo y requieren revisión separada; este trabajo no los reutiliza.
