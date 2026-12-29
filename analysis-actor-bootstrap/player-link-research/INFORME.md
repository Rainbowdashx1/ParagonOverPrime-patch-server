# Enlace replicado `AController.PlayerState` en las clases BP reales

Las rutas sin prefijo son relativas a `player-link-research/`; las evidencias reutilizadas de otras carpetas llevan el prefijo `analysis-actor-bootstrap/`.

## Resultado

Para `OP_PlayerControllerBP_C` y `OP_PlayerStateBP_C`:

| Clase | base heredada | propiedades BP net | funciones BP net | `SerializeInt.max` |
|---|---:|---:|---:|---:|
| `OP_PlayerControllerBP_C` | 208 | 0 | 3 | **212** |
| `OP_PlayerStateBP_C` | 96 | 0 | 0 | **97** |

El campo heredado `AController.PlayerState` conserva descriptor `0x1454bf3f0`, offset `0x228` y **handle de cache 10**. En el stream RepLayout ordinario, después de expandir los comandos de structs anteriores, su **handle de comando es 38**. Los dos números pertenecen a niveles distintos y no son intercambiables.

Se generó un vector completo de `ActorContentBlock` para el caso aislado en que sólo se serializa `PlayerState`, el PC es el actor del canal, PS ya está mapeado como `NetGUID=6` y no hay marcas de depuración:

```text
35 bits, LSB-first: cb60620000
```

No es un bunch UDP completo; canal, secuencia y estado de retransmisión se integran fuera de este bloque.

## 1. Campos BP y funciones de red

`UStruct::Serialize` está en `0x141e18b60`, `UClass::Serialize` en `0x141e18080` y `UFunction::Serialize` en `0x141e18770`. La vtable obtenida del constructor de `UFunction` confirma este último en `0x144f17110+0xa0` (`ufunction-vtable.tsv`, `decompiled-ufunction-serialize/141e18770.c`).

El extractor `scripts/ExportBlueprintChildProperties.java` reproduce el serial de `ChildProperties`. Cada propiedad contiene el `FName` de tipo, el nombre y el entero heredado serializados por `0x141f13660`, seguidos de:

```text
ArrayDim:u32
ElementSize:u32
PropertyFlags:u64
RepNotifyOffset:u16
RepNotifyFunc:FName
extra:u8
datos específicos del tipo
```

El entero heredado vale `0x00200001` en estas tablas. `StructProperty`, `ObjectProperty` y `ByteProperty` añaden una referencia de tipo de 4 bytes. `BoolProperty` añade seis bytes, confirmado por `0x141f53d50` (`decompiled-bool-serialize/141f53d50.c:18-59`). `FloatProperty`, `IntProperty`, `NameProperty` y `StrProperty` terminan con el bloque base en los registros presentes.

### PlayerState BP

El serial UStruct empieza en file offset 37 de `OP_PlayerStateBP.uexp`. Resultados (`ps-bp-child-metadata.tsv`, `ps-bp-child-properties.tsv`):

```text
super_index        = -7
function_count     = 0
property_count     = 1
net_property_count = 0
properties_end     = 104
```

La única propiedad es `DefaultSceneRoot`, `ObjectProperty`, flags `0x0000000400080004`, sin el bit net `0x20`. Por tanto:

```text
PS max = 96 + 0 + 0 + 1 = 97
```

### PlayerController BP

El serial UStruct empieza en file offset 40081 de `OP_PlayerControllerBP.uexp` (`39872 + 209`). Resultados (`pc-bp-child-metadata.tsv`, `pc-bp-child-properties.tsv`):

```text
super_index        = -64
function_count     = 44
property_count     = 26
net_property_count = 0
properties_end     = 41563
```

Las 26 entradas tienen offsets, tipos, flags y referencias delimitados; ninguna contiene `0x20`. El prefijo posterior `00000000000000002C0000002A010000` queda fuera de la tabla de propiedades.

`UFunction::Serialize` escribe `FunctionFlags:u32` y, cuando contiene `FUNC_Net=0x40`, `RepOffset:u16`. En estos seriales hay ocho bytes posteriores. Por ello una función no net tiene flags en `end-12`, y una net en `end-14`. `pc-bp-function-tails.tsv` conserva ambas posiciones y los ocho bytes finales; los valores coherentes son:

| Función | `FunctionFlags` | `RepOffset` |
|---|---:|---:|
| `CalculateStat` | `0x0c2000c0` | 0 |
| `HandleSTCMessage` | `0x0d400040` | 0 |
| `HandleCTSMessage` | `0x0c600040` | 0 |

Las otras 41 funciones tienen flags no net coherentes en `end-12`. Las tres funciones net tienen `super_index=0` en `analysis-actor-bootstrap/player-state-research/OP_PlayerControllerBP-exports.tsv`, por lo que el filtro de overrides de `0x141e1cda0` no las excluye. Por tanto:

```text
PC max = 208 + 0 + 3 + 1 = 212
```

El constructor del cache `0x141e2f790` fija la base de una clase hija como `parent.BaseHandle + parent.FieldCount`; los campos propios se colocan detrás. La herencia BP no desplaza el handle heredado 10.

## 2. Serialización de `ObjectProperty` para PS `NetGUID=6`

La vtable `ObjectProperty` en `0x144f37dd0` tiene en `+0x98` el serializador de red `0x141f51e70` (`object-property-vtable-full.tsv`, `decompiled-object-property-net/141f51e70.c`). Ese método:

1. obtiene el `UObject*` almacenado;
2. invoca `PackageMap+0x278` con la clase de la propiedad y la dirección del objeto;
3. vuelve a escribir el objeto resuelto en el almacenamiento.

La vtable concreta de PackageMap sitúa `0x14377a690` en `+0x278` (`analysis-actor-bootstrap/package-map-vtables.tsv:81`). En escritura, `0x14377a690` obtiene el NetGUID y llama a `0x14376bdb0`; éste usa `Archive+0x168`, el serializador packed (`analysis-actor-bootstrap/decompiled-serializers/14377a690.c:49-55`, `analysis-actor-bootstrap/final-validation/14376bdb0.c:81-97`).

Para una referencia ya mapeada, distinta de cero y de uno, la referencia inline normal es únicamente:

```text
packed(6) = 0x0c lógico = 8 bits
```

Outer, nombre y export no se insertan dentro de este `ObjectProperty`. El plan ya validó el spawn y mapping de PS6; cualquier export necesario viaja en su stream previo independiente.

## 3. Framing de propiedad y comando RepLayout 38

La ruta ordinaria usa `0x1438e0ef0`/`0x1438dbd50`, no el framing de parámetros RPC:

- `0x1438e0ef0` escribe el handle de comando con `Archive+0x168` y llama directamente a `Property+0x98` (`decompiled-property-framing/1438e0ef0.c:137-157`).
- Al terminar los cambios, `0x1438ddac0` escribe `packed(0)` (`analysis-actor-bootstrap/rpc-research/decompiled-writer/1438ddac0.c:473-495`).
- El primer bit del payload selecciona marcas de depuración. Con valor cero no se insertan marcas `0xABADF00D`.
- No hay change mask ni bit de presencia por esta propiedad. La secuencia de handles identifica los valores presentes.
- No hay una longitud individual alrededor de `ObjectProperty`; la longitud exterior delimita todo el payload RepLayout.

`0x1438dac80` pertenece a la ruta custom-delta y exige el flag correspondiente del comando. No se usó para construir este `ObjectProperty`, ni se copiaron los bits de presencia de parámetros RPC.

El builder de clase `0x1438d4740` recorre propiedades, no funciones RPC. `0x1438ba9d0` expande structs sin `NetDeltaSerializeNative`; `0x1438bb080` incluye miembros heredados. Los metadatos extraídos fijan:

```text
Vector, Rotator                  = 3 floats cada uno
Vector_NetQuantize100            = hereda los 3 de Vector
FRepMovement                     = 4*3 + 2 bool + 3 enum = 17 comandos
FRepAttachment                   = 2 objetos + 3*3 + 1 FName = 12 comandos
```

Ninguno de esos structs tiene el flag `0x400` que lo convertiría en una hoja custom-delta. Los descriptores auxiliares `UnderlyingType` no añaden miembros: el registro de `EnumProperty` consume uno como subpropiedad (`analysis-actor-bootstrap/decompiled-property-registration/141f68a40.c:1640-1688,1761-1769`). Fuentes: `rep-struct-params.tsv`, `vector-struct-params.tsv`, `rep-movement-properties.tsv`, `rep-attachment-properties.tsv`, `vector-properties.tsv`, `rotator-properties.tsv` y `decompiled-struct-iterator/140bdc250.c:29-49`.

El prefijo resultante está en `playerstate-replayout-prefix.tsv`:

```text
1-4    cuatro bool iniciales de AActor
5      RemoteRole
6-22   ReplicatedMovement expandido: 17
23-34  AttachmentReplication expandido: 12
35     Owner
36     Role
37     Instigator
38     PlayerState
```

## 4. Vectores

Archivo: `playerstate-property-vectors.tsv`. Los bytes se emiten LSB-first y el último byte contiene padding cero.

### Payload de la referencia

```text
packed(NetGUID 6)
8 bits: 0c
```

### Payload RepLayout de una sola propiedad

```text
debug:1          = 0
handle:packed    = packed(38) = 0x4c
value:packed     = packed(6)  = 0x0c
end:packed       = packed(0)  = 0x00
```

Total: **25 bits**, hex **`98180000`**.

### `ActorContentBlock` para el PC actor del canal

`0x143597650` escribe el bit de payload de propiedades, el bit de actor del canal, `packed(payloadBitLength)` y el payload (`analysis-actor-bootstrap/rpc-research/decompiled-writer/143597650.c:18-43`). Para este caso:

```text
P:1              = 1
A:1              = 1
N:packed         = packed(25) = 0x32
payload:25 bits  = 98180000
```

Total: **35 bits**, hex **`cb60620000`**. No contiene `SerializeInt(handle=10,max=212)`: ese código pertenece al framing de una entrada del cache; el stream RepLayout ordinario transporta aquí `packed(38)`.

`scripts/BuildPlayerStatePropertyVectors.java` comprueba en Ghidra los descriptores, flags de structs, herencia, totales 17/12, comando 38 y longitudes. Después decodifica los tres vectores y exige `P=1`, `A=1`, `N=25`, `debug=0`, comando 38, GUID 6, terminador cero y consumo exacto. Resultados en `playerstate-property-validation.tsv`: `roundtrip_and_exact_consumption=true`.

## 5. Verificación y alcance restante

Todos los análisis nuevos usaron `analyzeHeadless -noanalysis -readOnly` sobre `OverprimeQuick`; los `summary.tsv` de las carpetas `decompiled-*` registran estado `ok`. No se ejecutó el juego ni se modificó Rust o `analysis-actor-bootstrap/INFORME.md`.

Para emitir un datagrama real todavía hay que integrar este contenido en el canal 1 del PC con el `ChSequence` y el estado de bunch que corresponda al envío. En una replicación con más cambios, el payload RepLayout incluirá también esos comandos; el vector anterior representa deliberadamente el caso de una sola propiedad.
