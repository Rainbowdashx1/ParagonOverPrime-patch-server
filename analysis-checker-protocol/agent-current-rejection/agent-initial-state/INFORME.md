# Estado inicial y framing nativo: causa resuelta

## Resultado implementable

La inicialización genérica era correcta. El error está en la posición del flag de **Oodle sin compresión**: el cliente lo escribe en el **bit 0 del datagrama**, antes de `PacketHeader`; nuestro decoder/encoder lo colocaba después del header y una palabra de historial.

Esto producía tres efectos:

1. El Hello nativo `packetSequence=879`, `ackSequence=11816`, `ChSequence=880` se interpretaba localmente como `1759/7248/880`.
2. El servidor usaba esos valores desplazados al confirmar y construir respuestas.
3. El cliente reinterpretaba nuestras respuestas con headers e historiales incorrectos. En 60602 ninguna entregaba el bunch fiable; en 55425 un reintento pasó accidentalmente las ventanas y por eso sí apareció PID.

El fix mínimo es usar `header_bits=0` en la transformación Oodle de entrada y salida. No hay que cambiar la cookie, `InitSequence`, `OutReliable`, `InReliable`, el payload checker ni el layout genérico de `PacketHeader`.

Vector corregido para la primera respuesta de 60602:

```text
44 bytes
e06d487103000000fe8f0050f1bf0036e0b0000000902a1b2b4bb32b23432a63637b6b2a9b9b0b3b2b730118
```

Decodifica como:

```text
packetSequence=11817
ackSequence=879
history=[00000001]
firstPacket=true
timestamp=1023
canal=0, reliable=true, open=false
Control=Mapped(255)
ChSequence=554
payload=ReceivedHelloMessage., 216/216 bits
```

## 1. Cadena de creación e inicialización

### Socket y conexión

- La vtable de `UIpNetDriver` comienza en `0x144619080`.
- `+0x280 = 0x140e95a50`; `+0x288 = 0x140e964d0`.
- `0x140e95a50` delega en `+0x468`, cuyo destino concreto es **`0x140e86310`** (`ip-net-driver-468-vtable.tsv`).
- `0x140e86310` crea/configura el socket mediante `+0x460`; no crea el objeto `UNetConnection` (`decompiled/140e86310.c`).
- `0x140e964d0` sí crea `ServerConnection`: toma la UClass de `NetDriver+0x170`, prepara el constructor con `0x141f63d70` y llama al constructor reflexivo `0x141f7c930`. Después invoca `connection+0x310` (`analysis-unreal-handshake/decompiled-transport-config/140e964d0.c:54-75`).

La ruta IP usa `UIpConnection`: su constructor es **`0x140e7aab0`**, que instala la vtable primaria **`0x144618ca0`** (`decompiled/140e7aab0.c`). Los derivados IP/EOS examinados conservan el mismo destino en el slot de secuencias.

### Virtual `+0x328`

Para la vtable IP `0x144618ca0`, el slot está en `0x144618fc8` y contiene **`0x14374f6a0`** (`connection-vtables-328.tsv`). Las tablas de los derivados examinados tienen el mismo puntero.

Por tanto, en el ACK stateless de 60602 se ejecuta:

```text
inSequence  = uint16LE(cookie[0..2]) & 0x3fff = 11817
outSequence = uint16LE(cookie[2..4]) & 0x3fff = 879
```

`0x14374f6a0` deja:

```text
InPacketId       = 11816
OutPacketId      = 879
OutAckedPacketId = 878
InReliable[0]    = 11817 & 0x3ff = 553
OutReliable[0]   = 879   & 0x3ff = 879
```

El writer fiable preincrementa, así que el Hello usa `ChSequence=880`. Después de emitir el primer paquete, `OutPacketId` pasa a 880.

## 2. Por qué el header real parecía contradecir la cookie

El paquete identidad nativo inicial contiene:

```text
packetSequence=879
ackSequence=11816
historyCount=1
history[0]=0
firstPacket=true
ChSequence=880
```

El entero genérico del header es:

```text
native packed = 0x0dbee280
```

Al anteponer el bit Oodle `0`, los primeros 32 bits de red son:

```text
wire packed = 0x1b7dc500 = native packed << 1
```

Nuestro decoder anterior leía ese entero sin retirar primero el bit 0, produciendo exactamente:

```text
wire packetSequence = 1759
wire ackSequence    = 7248
```

El bit alto del ACK nativo pasa al bit bajo del supuesto `packetSequence`; por eso aparecen valores `2*out` o `2*out+1`. `ChSequence` no cambia porque está en el cuerpo y la alineación posterior se conserva.

La decodificación con `decode_oodle_uncompressed_packet(data, 0)` recupera `879/11816/history0/880`, como demuestra `native-oodle-zero-decoding.log`.

## 3. Evidencia nativa de la posición del flag

- `0x1432bfb10` construye el reader sobre el datagrama completo y ejecuta los componentes sin haber consumido antes un `PacketHeader` (`analysis-packet-transform/decompiled-core/1432bfb10.c:33-46,66-100`).
- `0x1412acad0` lee el flag en la posición actual del reader (`param_2+0xb0`), que en esta entrada es cero (`analysis-packet-transform/decompiled-core/1412acad0.c:22-27`).
- La salida `0x1432c0960` reinicia el writer y ejecuta los componentes; la rama Oodle escribe flag y datos desde el inicio (`analysis-packet-transform/decompiled-activation/1432c0960.c` y `analysis-packet-transform/decompiled-outgoing/1412ae0d0.c`).

La comprobación independiente sobre todas las capturas recibidas disponibles dio:

```text
stateless=28
connected=574
decoded with header_bits=0=574
exact re-encode byte for byte=574
current 60602=14/14
failures=0
```

Ver `native-oodle-census.log`. Esto incluye los 560 paquetes del corpus anterior y los 14 de 60602.

El nibble `0xe` que antes parecía codificar 15 historiales era otra consecuencia del desplazamiento. Con el flag retirado del bit 0, los mismos datagramas tienen los valores normales de una u ocho palabras y decodifican sin errores.

## 4. Validación real de nuestras respuestas incorrectas

Las condiciones de `0x1437531a3..0x14375323d` son:

```text
seq != InPacketId
(seq - InPacketId) & 0x3fff < 0x2000
(ack - OutAckedPacketId) & 0x3fff < 0x2000
ack != OutPacketId
(OutPacketId - ack) & 0x3fff < 0x2000
signed14(seq - InPacketId) > 0
```

### 60602, respuesta inicial realmente enviada

El cliente la ve como `seq=14100`, `ack=9071`, ocho palabras de historial. Con `InPacketId=11816`, `OutAcked=878`, `OutPacketId=880`:

```text
seq_delta    = 2284  -> pasa
ack_delta    = 8193  -> FALLA
recent_delta = 8193  -> FALLA
signed_delta = 2284  -> pasa
```

La primera rama de rechazo es **`0x143753201`**, después de comparar `ack_delta` con `0x2000`.

En el reintento 7, la vista nativa es `seq=14101`, `ack=884`; las ventanas pasan con `OutPacketId=885`, pero el header induce ocho palabras de historial y el cuerpo queda desalineado. Por eso tampoco llega `ReceivedHelloMessage.` al receptor custom.

### Por qué 55425/7 sí produjo PID

La vista nativa de ese reintento es `seq=11643`, `ack=9856`, una palabra de historial. Con `InPacketId=6901`, `OutAcked=9850`, `OutPacketId=9857`:

```text
seq_delta=4742, ack_delta=6, recent_delta=1
```

Las seis condiciones pasan, el bunch conserva alineación y `ChSequence=759` es el sucesor de la base 758. El cliente emitió PID 637. La primera respuesta de esa misma sesión tenía `ack_delta=8193` y fue rechazada; el éxito del reintento fue accidental, no prueba de que el framing anterior fuera correcto.

La tabla completa está en `header-validation.tsv` y los cálculos ejecutados en `fix-validation.log`.

## 5. Fix exacto

### Entrada

En `server/src/unreal.rs::decode_oodle_identity_packet_with_lag`, no se debe predecir el header sobre el datagrama desplazado. La operación es:

```rust
let identity = decode_oodle_uncompressed_packet(data, 0)?;
decode_identity_packet_with_lag(&identity, max_packet_bytes, lag_enabled)
```

Se eliminan la lectura previa de `wire_bit_count` y de `header_bits` usada sólo para localizar el flag.

### Salida

En `server/src/game.rs::encode_outgoing`, la llamada Oodle debe ser:

```rust
encode_oodle_uncompressed_packet(&identity, 0)
```

El parámetro `header_bits` de ese wrapper puede eliminarse posteriormente; para un cambio mínimo basta con dejar de utilizarlo. Las funciones `encode_oodle_uncompressed_packet` y `decode_oodle_uncompressed_packet` ya implementan la transformación correcta cuando reciben cero: copian cada bit identidad `i` a/desde el bit de red `i+1` y añaden/retiran el terminador exterior.

No se modificó Rust en esta investigación.

## 6. Verificación del vector corregido

`fix-validation.log` registra:

```text
FIX bytes=44
FIX decoded seq=11817 ack=879 history=00000001 first=true
FIX ChSequence=554, Control=Mapped(255), ReceivedHelloMessage. 216/216
checks=[true,true,true,true,true,true]
reliable base=553, received=554, successor=true
```

Con el estado real posterior al Hello:

```text
seq_delta=1
ack_delta=1
recent_delta=1
signed_delta=1
```

El paquete pasa el filtro de header y el filtro de duplicado fiable; el siguiente mensaje saliente del cliente en Control debe usar `ChSequence=881` para PID.

## 7. Artefactos

- `native-oodle-zero-decoding.log`: valores nativos de capturas actuales y antiguas, incluida la vista nativa de respuestas incorrectas.
- `native-oodle-census.log`: 574/574 decodificados y 574/574 roundtrips exactos.
- `fix-validation.log`: validaciones de respuestas incorrectas y corregida, hex y roundtrip.
- `header-validation.tsv`: estados y ramas de aceptación/rechazo.
- `native-header-writer.instructions.tsv`, `native-header-wrapper.instructions.tsv`: layout genérico del header y escritura de bits.
- `ip-net-driver-468-vtable.tsv`, `ip-eos-connection-vtables.tsv`, `connection-vtables-328.tsv`: cadena virtual.
- `decompiled/`: constructores y factories dirigidos.
- `ip-connection-class-references.tsv`: constructor y vtables de `UIpConnection`.

No se ejecutó cliente/UI, no se descargó contenido y no se modificó producción. La aceptación del vector se verificó contra todas las condiciones nativas estáticas; una sesión real posterior al despliegue sigue siendo la prueba dinámica pendiente.
