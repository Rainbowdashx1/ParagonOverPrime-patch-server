# Primer flujo de movimiento de `OP_Character`

## Resultado utilizable

- La build tiene habilitado por defecto **`p.NetUsePackedMovementRPCs=1`** y **`p.NetPackedMovementMaxBits=2048`**. El primer envío normal usa `ServerMovePacked` por el **ActorChannel del `OP_Character`**, handle **39**, máximo nativo **50**, RPC **cliente→servidor no fiable**. La respuesta de ACK/corrección usa `ClientMoveResponsePacked`, handle **30**, servidor→cliente no fiable.
- La ruta legacy está presente y es necesaria si se desactiva packed: `ServerMove=33`, `ServerMoveDual=34`, `ServerMoveDualHybridRootMotion=35`, `ServerMoveDualNoBase=36`, `ServerMoveNoBase=37`, `ServerMoveOld=38`; todas son cliente→servidor no fiables.
- **No existe `ServerAckGoodMove` en los descriptores ni en las cadenas de esta build.** El RPC real es **`ClientAckGoodMove`**, handle **23**, servidor→cliente no fiable. `ClientAdjustPosition` tiene handle **24**; `ClientVeryShortAdjustPosition`, **31**.
- `InAccel` es **`Vector_NetQuantize10`** y `ClientLoc` es **`Vector_NetQuantize100`**. `ClientAdjustPosition.NewLoc/NewVel` son `FVector` plano, tres `float32` por vector. No se debe sustituir estos tipos por el formato UE4 que suele asumirse.
- Todos los validators generados de `ServerMove*` y de las respuestas packed resuelven a `0x140802f70`, que devuelve `true`. Las comprobaciones efectivas están en el procesamiento posterior: timestamp, estado del componente, límites de serialización y validación de posición.
- Para movimiento normal inicial no aparece ningún RPC Overprime adicional obligatorio. `UOPCharacterMovementComponent` hereda el procesamiento `ServerMove`; añade demora/corrección y RPC para blackhole, tokens y movimiento sincronizado de habilidades, pero esos RPC no participan en la cadena normal encontrada.
- El RPC del propietario no se reenvía a otros clientes. Para que éstos vean movimiento, el servidor debe actualizar y replicar el estado del actor, principalmente `AActor.ReplicatedMovement`, `ACharacter.ReplicatedBasedMovement`, `ReplicatedMovementMode`, timestamps de smoothing y, cuando proceda, crouch/jump/root motion. Los componentes de movimiento tienen **cero propiedades replicadas propias**.

Tabla operativa: `rpc-summary.tsv`. Handles nativos completos: `movement-rpc-handle-map.tsv`. Parámetros: `movement-rpc-parameters.tsv`.

## 1. Método e identidad del binario

Se usó Ghidra 12.2 con `analyzeHeadless -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly`. El programa principal fue:

```text
path   C:/Users/Pablo/overprime-revival/client-patched/ParagonClient-Win64-Shipping.exe
SHA256 57531342d90760f1132a2e71b3d18426f21f8bcda48812e2e7185b9ddbd6f60f
base   0x140000000
```

Las últimas lecturas se repitieron en `OverprimeQuick` porque otro agente bloqueó `OverprimePatched`. No se guardaron cambios en los programas Ghidra. Una sonda de desensamblado llegó a invocar analizadores automáticos; fue cancelada y el archivo read-only descartó los cambios. Ese método no se volvió a usar.

Los registros `0x1454b3b40…0x1454b3d68` asocian nombre y thunk. La otra tabla, en `0x1454b1f80…0x1454b2210`, contiene pares `(getter,nombre)`; no son writers. Esta distinción evita desplazar una posición los getters de `UFunction`.

## 2. Handles RPC y máximo nativo

### 2.1 Cache de campos, no expansión RepLayout

Los handles RPC se derivan de `0x141e2f790`:

1. construir primero el padre;
2. `BaseHandle = parent.BaseHandle + parent.FieldCount`;
3. añadir **una entrada por propiedad neta**, ordenada por offset/nombre;
4. añadir las funciones net propias, ordenadas por nombre;
5. `SerializeInt.max = BaseHandle + FieldCount + 1`.

Los structs no multiplican handles en este cache. La expansión recursiva de `0x1438ba9d0` pertenece a los comandos de propiedades RepLayout y se documenta aparte en la sección 9.

| Clase | Propiedades net | Funciones net | Campos acumulados al terminar |
|---|---:|---:|---:|
| `AActor` | 10 | 0 | 10 |
| `APawn` | 3 | 0 | 13 |
| `ACharacter` | 10 | 17 | 40 |
| `AOP_Character` | 2 | 7 | 49 |

Por tanto, el máximo nativo de `AOP_Character` es `49+1=50`. Las funciones de `ACharacter` empiezan después de sus diez propiedades, en handle 23.

| RPC | Handle | Dirección | Flags | ParmsSize |
|---|---:|---|---|---:|
| `ClientAckGoodMove` | **23** | S→C | `0x1020c40` | `0x04` |
| `ClientAdjustPosition` | **24** | S→C | `0x1820c40` | `0x38` |
| `ClientAdjustRootMotionPosition` | 25 | S→C | `0x1820c40` | `0x40` |
| `ClientAdjustRootMotionSourcePosition` | 26 | S→C | `0x1820c40` | `0x80` |
| `ClientMoveResponsePacked` | **30** | S→C | `0x81020c40` | `0x98` |
| `ClientVeryShortAdjustPosition` | **31** | S→C | `0x1820c40` | `0x28` |
| `ServerMove` | **33** | C→S | `0x80220c40` | `0x40` |
| `ServerMoveDual` | **34** | C→S | `0x80220c40` | `0x58` |
| `ServerMoveDualHybridRootMotion` | **35** | C→S | `0x80220c40` | `0x58` |
| `ServerMoveDualNoBase` | **36** | C→S | `0x80220c40` | `0x40` |
| `ServerMoveNoBase` | **37** | C→S | `0x80220c40` | `0x28` |
| `ServerMoveOld` | **38** | C→S | `0x80220c40` | `0x14` |
| `ServerMovePacked` | **39** | C→S | `0x80220c40` | `0x98` |

Ninguno tiene `FUNC_NetReliable=0x80`. `ServerAckGoodMove` y `ServerMoveDualHybridBase` no aparecen; la variante hybrid real es `ServerMoveDualHybridRootMotion`.

### 2.2 Límite de clase Blueprint

Los handles heredados no cambian en una subclase. El máximo sí puede aumentar con propiedades/funciones net de `OP_CharacterBP_C`, `Hero_Twinblast_C` y la skin concreta. No se extrajo ese máximo BP en esta investigación. En consecuencia, **50 es el máximo nativo demostrado**, y los vectores lo usan explícitamente; no se afirma que sea el máximo de `Hero_Twinblast_0301_C`.

## 3. Thunks, writers y métodos efectivos

| RPC | Thunk | Writer público | Validación / implementación efectiva |
|---|---|---|---|
| `ClientAckGoodMove` | `0x143abdf00` | `0x143abc300` | wrapper `0x143499890`; componente `+0xa20 → 0x1434c5490` |
| `ClientAdjustPosition` | `0x143abdf80` | `0x143abc340` | wrapper `0x1434998b0`; OP `+0xa28 → 0x141634250`, base `0x1434c55a0` |
| `ClientMoveResponsePacked` | `0x143abea80` | `0x143abc6e0` | validate `0x140802f70`; `0x143499bf0`; deserializer `0x1434e1450` |
| `ClientVeryShortAdjustPosition` | `0x143abeb70` | `0x143abc7a0` | wrapper `0x143499c00`; `+0xa30 → 0x1434c6910` |
| `ServerMove` | `0x143abfc70` | `0x143abd190` | validate `+0xa70 → true`; impl. `+0xa68 → 0x1434e3180` |
| `ServerMoveDual` | `0x143abffb0` | `0x143abd240` | validate `+0xa88 → true`; impl. `+0xa80 → 0x1434e26a0` |
| `ServerMoveDualHybridRootMotion` | `0x143ac0440` | `0x143abd340` | validate `+0xaa0 → true`; impl. `+0xa98 → 0x1434e24f0` |
| `ServerMoveDualNoBase` | `0x143ac08d0` | `0x143abd440` | entra en dual con base/bone nulos |
| `ServerMoveNoBase` | `0x143ac0cd0` | `0x143abd520` | entra en single con base/bone nulos |
| `ServerMoveOld` | `0x143ac0f70` | `0x143abd5c0` | validate `+0xab8 → true`; impl. `+0xab0 → 0x1434e2e30` |
| `ServerMovePacked` | `0x143ac10e0` | `0x143abd620` | validate directo `0x140802f70`; impl. `0x1434ad160`; deserializer `0x1434e1af0` |

Los wrappers single/dual están en `0x1434ad170/0x1434ad210`, `0x1434ace00/0x1434acee0`, `0x1434aca80/0x1434acb60`, `0x1434acfc0/0x1434ad050` y `0x1434ad0e0/0x1434ad120`. Las vtables base y Overprime están en `component-movement-vtables.tsv`; Overprime conserva los mismos métodos `ServerMove*`.

Emisión packed:

```text
0x141631760  OP: demora/condición de envío
  └─ 0x1434c33e0
       ├─ prepara bitstream CharacterMovement+0x690/+0x6a0
       └─ 0x143abd620  ACharacter.ServerMovePacked(PackedBits)
```

El receptor `0x1434ad160` copia los bits, los pasa al objeto embebido `CharacterMovement+0x4d8` y procesa el movimiento. El bitstream no incluye un canal nuevo: todo usa el ActorChannel del personaje.

## 4. Parámetros exactos de los RPC legacy

Todos los offsets siguientes son offsets en la estructura de parámetros nativa. El orden de red es el orden de esta tabla, no el orden alfabético.

### `ServerMove`, `ParmsSize=0x40`

```text
+0x00  TimeStamp             float32
+0x04  InAccel               Vector_NetQuantize10, 12 bytes en memoria
+0x10  ClientLoc             Vector_NetQuantize100, 12 bytes en memoria
+0x1c  CompressedMoveFlags   uint8
+0x1d  ClientRoll            uint8
+0x20  View                  uint32
+0x28  ClientMovementBase    ObjectProperty
+0x30  ClientBaseBoneName    FName
+0x38  ClientMovementMode    uint8
```

### `ServerMoveDual`, `ParmsSize=0x58`

```text
TimeStamp0:f32, InAccel0:NQ10, PendingFlags:u8, View0:u32,
TimeStamp:f32, InAccel:NQ10, ClientLoc:NQ100, NewFlags:u8,
ClientRoll:u8, View:u32, ClientMovementBase:object,
ClientBaseBoneName:FName, ClientMovementMode:u8
```

`ServerMoveDualHybridRootMotion` tiene los mismos 13 parámetros y offsets. `ServerMoveDualNoBase` omite `ClientMovementBase` y `ClientBaseBoneName`; conserva los otros once en el mismo orden.

### `ServerMoveNoBase`, `ParmsSize=0x28`

```text
TimeStamp:f32, InAccel:NQ10, ClientLoc:NQ100,
CompressedMoveFlags:u8, ClientRoll:u8, View:u32, ClientMovementMode:u8
```

### `ServerMoveOld`, `ParmsSize=0x14`

```text
+0x00  OldTimeStamp  float32
+0x04  OldAccel      Vector_NetQuantize10
+0x10  OldMoveFlags  uint8
```

### `ClientAckGoodMove`

Un único `TimeStamp:float32`, `ParmsSize=4`.

### `ClientAdjustPosition`, `ParmsSize=0x38`

```text
+0x00  TimeStamp             float32
+0x04  NewLoc                FVector, 3*f32
+0x10  NewVel                FVector, 3*f32
+0x20  NewBase               ObjectProperty
+0x28  NewBaseBoneName       FName
+0x30  bHasBase              bool de red
+0x31  bBaseRelativePosition bool de red
+0x32  ServerMovementMode    uint8
```

`ClientVeryShortAdjustPosition` elimina `NewVel` y conserva timestamp, posición plana, base, bone, los dos bool y modo. Las variantes root-motion están desglosadas en `movement-rpc-parameters.tsv`.

## 5. Framing RepLayout de una llamada

Para una clase cuyo máximo sea `M`:

```text
parameterPayload =
    por cada parámetro, en orden:
        present: 1 bit
        si present != 0: valor serializado por su propiedad

inner =
    SerializeInt(handle, M)
    packed(parameterPayloadBitLength)
    parameterPayload

ActorContentBlock, RPC sobre el actor del canal =
    0: 1 bit                  // no property payload
    1: 1 bit                  // target = actor del canal
    packed(innerBitLength)
    inner
```

Todo es LSB-first y no hay alineación entre estos elementos. Un cero/default se omite después de su bit de presencia. `bool` presente añade su bit de valor; `float` y `uint32` usan 32 bits; `uint8`, ocho; objetos y FNames usan los codecs PackageMap/NetworkName ya recuperados por el proyecto.

El terminador `P_FINISH` del thunk no añade un campo de red. El bit de checksum del bunch ActorChannel pertenece a otra capa; ninguno de estos serializers añade un checksum propio.

## 6. Cuantización, vista, flags y modo

### 6.1 `Vector_NetQuantize10/100`

Funciones nativas:

```text
NQ10  read 0x143b8c590, write 0x1434b64c0, escala 10,  maxBits 0x18=24
NQ100 read 0x143b8c450, write 0x1434b67a0, escala 100, maxBits 0x1e=30
```

Escritura, con aritmética `float32`:

1. multiplicar cada componente por la escala;
2. si alguno no es finito, escribir el vector cero y devolver `bOutSuccess=false`;
3. clamp preliminar a `[-2^30, 0x4e7fffff]` escalados, donde el upper float es `2^30-64`; si cambia un valor, `bOutSuccess=false`;
4. cuantizar con `CVTSS2SI(x+x+0.5f) >> 1`; la instrucción está en `0x1434b65d6…0x1434b65f4`;
5. `maxAbs = max(abs(qx),abs(qy),abs(qz))`;
6. para `maxAbs>0`, `n = BSR(2*maxAbs+1)`; para cero, `n=0`;
7. `size=clamp(n,1,maxBits)`, `header=size-1`;
8. escribir `SerializeInt(header,maxBits)`;
9. `bias=1<<(header+1)`, `componentMax=1<<(header+2)`;
10. escribir cada `SerializeInt(q+bias,componentMax)`. Un valor fuera de rango se clampaa y pone `bOutSuccess=false`.

Lectura: cabecera con máximo 24/30, tres componentes sesgados y multiplicación por `0.1f/0.01f`. La lectura pone `bOutSuccess=true`; los límites del archivo de bits y de `SerializeInt` siguen aplicando.

Capacidad del formato de bits, antes del clamp particular del writer:

```text
NQ10   [-2^24, 2^24-1]
NQ100  [-2^30, 2^30-1]
```

El vector cero ocupa 11 bits: cinco de cabecera y dos por componente. No se añade checksum.

### 6.2 Vista y rotadores

`ServerMove_Implementation=0x1434e3180:77-81` descomprime:

```text
pitch = (View & 0xffff) * 0.0054931640625  // 360/65536
yaw   = (View >> 16)    * 0.0054931640625
roll  = ClientRoll      * 1.40625          // 360/256
```

El low word de `View` es pitch y el high word yaw. El codec candidato conserva también el `View` crudo, evitando una conversión de grados innecesaria al reenviar.

Packed usa `0x141d04690 → 0x141d0aea0`: por cada eje, un bit de presencia y, si es distinto de cero, `uint16`; decodifica multiplicando por `360/65536`. La variante byte `0x141d0aca0` usa presencia + `uint8` y decodifica con `1.40625`.

### 6.3 Compressed flags

`0x1434efa40` demuestra:

```text
flags & 0x01 → Character+0x330, máscara 0x04; en Authority llama Crouch/UnCrouch
flags & 0x02 → CharacterMovement+0x388, máscara 0x10
```

Los slots `+0x7a0/+0x7a8` fijan/limpian ese mismo bit de Character; el override OP de crouch termina en el setter base tras sus guardas. Por tanto bit0 corresponde al estado de crouch y bit1 al estado de jump en esta ruta.

Los bits `0x04…0x80` no se leen en `0x1434efa40`. No se les asigna un significado custom sin otro call site.

### 6.4 Movement mode

En wire es un `uint8`. `ApplyNetworkMovementMode=0x1434be9a0` llama a `UnpackNetworkMovementMode=0x1434edfa0`:

```text
si packed < BYTE_1462a8494:
    out0 = packed & BYTE_1462a8495
    custom = 0
    outMode = ((packed >> (DWORD_1462a8490 & 0x1f)) != 0) + 1
si no:
    out0 = 6
    custom = packed - BYTE_1462a8494
    outMode = 1
```

Las tres constantes están en BSS y son cero en la imagen. Sus escritores están en la función hoja `0x140783fc0…0x140784143`, sin entrada `.pdata`; el intento de decompilación PE no produjo cuerpo. Por ello no se fija un reparto numérico 3+5 bits. El byte puede conservarse y reenviarse sin inventar esa inicialización.

## 7. Formato packed por defecto

### 7.1 Configuración y envelope

Las cadenas nativas en `packed-config-strings.tsv` identifican:

```text
p.NetUsePackedMovementRPCs = 1       // 0x145e40e08
p.NetPackedMovementMaxBits = 2048    // 0x145e40e0c
```

`0x140783cb0` registra la primera como variable de consola; `0x140783af0`, la segunda. El valor 1 es el default estático de la build. No se capturó una sesión para excluir un cambio posterior por consola/configuración.

`CharacterServerMovePackedBits::NetSerialize=0x143ac5b20`:

```text
SerializeIntPacked(numBits)
si numBits > 2048: error/sin éxito
SerializeBits(data, numBits)
padding alto de la última palabra = 0
```

La propiedad RPC añade su propio bit de presencia fuera de este envelope. `ServerMovePacked` y `ClientMoveResponsePacked` vuelven a comprobar `numBits<=2048` antes de copiar el contenido.

### 7.2 Contenedor `ServerMovePacked`

`0x1434e1af0` serializa:

1. submovimiento tipo 0;
2. un bit en `+0x08`; si vale uno, otro bit en `+0x09` y submovimiento tipo 1;
3. un bit en `+0x0a`; si vale uno, submovimiento tipo 2;
4. un bit final en `+0x0b`.

Los tres submovimientos comparten `0x1434e1840`:

```text
+0x0c  timestamp: float32
+0x10  acceleration: NQ10 mediante 0x1434b3e80
+0x1c  location: NQ100 mediante 0x1434b67a0
+0x28  rotation: 3 ejes presence + optional uint16
+0x34  compressed flags: presence + optional uint8, default 0
sólo tipo 0:
+0x38  base: presence + ObjectProperty
+0x40  bone: presence + FName
+0x48  movement mode: presence + optional uint8, default 1
```

`0x1434b3dc0` implementa el patrón presence/default de flags y modo. No hay checksum dentro del submovimiento.

### 7.3 Respuesta packed

`0x1434e1450` distingue ACK simple de corrección. Incluye un bit de ACK, timestamp `float32`, cuatro flags, posición y velocidad como tres `float32` por vector (`0x141d04770`), rotación opcional de 16 bits/eje, base/bone opcionales, modo con presence/default, posición de montage opcional y root motion condicionado. La rama root-motion añade tres valores `SerializeInt(max=65536)`, sesgo `0x8000` y escala `1/32768`.

El desglose exacto está en `decompiled-packed-serializers/1434e1450.c`. No se generó un vector packed sintético: un envelope válido con bytes interiores arbitrarios no demostraría un movimiento válido.

## 8. Validación y corrección

- Todos los `ServerMove*_Validate` de las vtables base/OP y los validators packed son `0x140802f70 → true`.
- `0x1434efcf0` comprueba timestamp finito/positivo y progresión; admite incrementos `>=1e-6` dentro de su ventana y tiene una rama de reset por deriva. `0x1434e3180` no procesa el movimiento si esta guarda falla.
- `0x1434e2850` contiene la validación/procesamiento de posición y estado. El retorno temprano `(1,2,3)` se aplica a `ClientLoc` cuando packed está desactivado, con comparaciones `UCOMISS`; no se aplica a aceleración con packed activo. La verificación detallada está en `analysis-actor-bootstrap/movement-research/agent-move-validation/INFORME.md`.
- Overprime sobrescribe las guardas `+0x9b0 → 0x1416519c0` y `+0x9c0 → 0x141651cd0`, además de la corrección cliente `+0xa28`. También limita el envío packed en `0x141631760` según su cola/estado.
- La longitud packed está limitada a 2048 bits tanto al serializar como al recibir. Los vectores escriben cero/error para NaN/Inf y marcan error al clampar; los floats planos no reciben una cuantización adicional en estos RPC.
- No se encontró checksum de movimiento, timestamp o packed bits. El checksum opcional de ActorChannel es independiente.

## 9. Qué hay que replicar para otros clientes

El RPC C→S sólo actualiza al servidor. Otros clientes necesitan el actor mapeado/spawneado y actualizaciones RepLayout en sus propios ActorChannels.

### Estado mínimo y condicionado

```text
AActor:
  bReplicateMovement
  ReplicatedMovement        location, rotation, linear velocity; angular si physics
  Owner/Role/Controller     identidad y posesión según el plan de actores

APawn:
  RemoteViewPitch
  PlayerState / Controller  cuando correspondan al enlace de posesión

ACharacter:
  ReplicatedBasedMovement   base, bone, location/rotation relativas y flags
  ReplicatedMovementMode    modo de movimiento para proxies
  ReplicatedServerLastTransformUpdateTimeStamp
  ReplayLastTransformUpdateTimeStamp, si se usa replay
  bIsCrouched
  bProxyIsJumpForceApplied
  AnimRootMotionTranslationScale, JumpMaxHoldTime, JumpMaxCount según defaults/cambios
  RepRootMotion             sólo cuando hay root motion
```

`UCharacterMovementComponent` tiene 0 propiedades net propias entre 153; `UOPCharacterMovementComponent`, 0 entre 13. `MovementMode`, `Acceleration`, `Velocity` internas del componente no son campos RepLayout independientes: el servidor debe trasladar el resultado al estado del actor.

`ReplicatedMovement::NetSerialize=0x143add2c0` escribe flags de dos bits, Location, Rotation, LinearVelocity siempre y AngularVelocity cuando `flags&2`. Location usa su propio nivel y ambas velocidades comparten otro:

```text
level 0: escala de cuantización 1,   maxBits 24
level 1: escala de cuantización 10,  maxBits 27
level 2: escala de cuantización 100, maxBits 30
```

La rotación usa `uint8` por eje en nivel0, `uint16` por eje en nivel1 y se omite en los demás valores. El nivel2 coincide con NQ100; el nivel1 no debe confundirse con el NQ10 de los RPC, cuyo máximo es24. El codec validado está en `server/src/replicated_movement.rs` y su evidencia en `analysis-actor-bootstrap/movement-research/agent-replicated-movement/INFORME.md`.

### Numeración de estado separada

`movement-replayout-command-map.tsv` contiene sólo comandos de propiedades. Aplicando `CppOps+0x68` y el flag runtime `0x400` de `0x141e15820`, los totales son:

```text
AActor      17 comandos
APawn        3
ACharacter  31
OP añade     2
total       53
```

Estos índices no son los handles RPC de la sección 2. `movement-rpc-handle-map.tsv` y `movement-replayout-command-map.tsv` deben usarse para finalidades distintas.

## 10. RPC Overprime adicionales

`AOP_Character` añade siete funciones net, ninguna en la cadena normal de `ServerMove`. `UOPCharacterMovementComponent` declara:

```text
BroadcastBlackholeRemoval_S2C
BroadcastBlackholeState_S2C
BroadcastMovementTokenChanged_S2C
SendAckServerClientSyncedMovementData_S2C
SendServerClientSyncedMovementData_S2C
SyncLockMoveDelay_S2C
TeleportToServerLocationToSolveDesync_S2C_Reliable
```

Son rutas de blackhole, tokens, habilidades sincronizadas o corrección específica. Ninguna aparece como requisito en `0x1434c33e0 → 0x143abd620 → 0x1434ad160`, ni en el procesamiento single/dual. No se les asigna una posición obligatoria en el primer movimiento normal.

La posesión previa ya recuperada usa `ClientRestart` y `ServerAcknowledgePossession` por el canal del PC; es anterior al flujo aquí reconstruido.

## 11. Vectores y comprobación Rust std

Archivos:

```text
movement-quantization-vectors.tsv  13 casos de cuantización y uno de vista cruda
movement-rpc-vectors.tsv            4 contenidos Actor RPC
movement-codec-validation.tsv       resultado de la comparación
```

Los cuatro contenidos RPC son `ClientAckGoodMove(23)`, `ServerMoveNoBase(37)`, `ServerMove(33)` y `ClientAdjustPosition(24)`, todos con `M=50`. Los valores son sintéticos. `content_bits` manda; el último byte contiene padding cero.

Una sonda Rust std, compilada directamente con `rustc --edition=2021` bajo `server/target`, comprobó:

- igualdad de los TSV con la referencia Java generada dentro de Ghidra, normalizando CRLF/LF;
- bytes y longitudes de todos los vectores;
- roundtrip de cuantización y consumo exacto;
- handles, longitudes `packed`, contenido Actor y padding;
- rechazo de escritura fuera de rango, patrón no canónico con resto y vector truncado.

Resultado: `ALL MOVEMENT CODEC CHECKS PASSED`; ambos `cmp` terminaron con código 0. La sonda, su binario y sus salidas temporales se eliminaron.

## 12. Límites restantes

1. **Máximo de la clase BP concreta:** no se extrajeron las funciones/propiedades net de `OP_CharacterBP_C` y la cadena de skins. Usar 50 con `AOP_Character` nativo; recalcular `M` para una BP antes de emitir sobre esa clase.
2. **Packing numérico de movement mode:** byte y algoritmo cerrados; shift/máscara/umbral dependen de inicialización runtime en `0x140783fc0…0x140784143`, sin `.pdata`. No se asigna el layout genérico 3+5.
3. **Default frente a sesión:** `p.NetUsePackedMovementRPCs=1` es el valor estático registrado. No se lanzó el cliente ni se capturó un bunch oficial posterior a posesión para descartar override runtime.
4. **Bits custom 0x04…0x80:** no son leídos por `0x1434efa40`; su significado no se rellena por analogía.

No se editó producción ni se crearon tests permanentes.
