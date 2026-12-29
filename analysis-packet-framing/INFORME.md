# Framing UDP conectado posterior al stateless

## Resultado

Quedó reconstruido el orden de escritura y lectura del framing conectado: `PacketHeader`, secuencias y ACK history, bunch fiable de Control, timestamp inicial, terminador y redondeo final a byte. El wrapper `0x14375c440` explica la aparente doble escritura del header: la segunda pasada pisa los bits 0..63 y restaura la longitud del writer.

El primer Challenge del servidor lleva `packetSequence=0`, `ackSequence=0`, `historyCount=1`, `history[0]=1`, canal 0, `ChSequence=1`, `reliable=1`, `open=0`, `partial=0` y un payload de 112 bits cuando el texto tiene ocho caracteres hexadecimales ASCII.

No hay un único datagrama binario real determinado por las secuencias iniciales 0,0. El timestamp y el texto proceden de QPC; jitter y PacketHandler dependen del estado de ejecución, y no quedó demostrado si la tabla moderna de nombres contiene `Control` al emitirlo. Se entregan un decoder exacto para el layout moderno y dos vectores completos condicionados, sin seleccionar una variante por convención.

## 1. PacketHeader y estado de secuencias

Writer: `0x14375c2b0` (`decompiled-writer-candidates/14375c2b0.c`). Wrapper: `0x14375c440`.

Para `out`, `ack` y `count`:

```text
word = ((((out & 0x3fff) << 14) | (ack & 0x3fff)) << 4)
       | ((count - 1) & 0x0f)

wire: u32LE(word), seguido de count palabras u32LE de history
```

`count` se calcula con `diff=(ack-oldAck)&0x3fff`:

```text
si diff < 0x2000: count = max(1, (diff + 31) >> 5)
si no:            count = 8
count = min(count, 8)
```

Inicialización con `inSeq=0`, `outSeq=0` en `0x14374f6a0`:

```text
latestAcceptedIn = ackSequence = oldAck = 0x3fff
outSequence = 0
outAcked = 0x3fff
history[0..7] = 0
```

Al procesar correctamente el paquete entrante 0, `0x14373f2f0` avanza ACK de `0x3fff` a 0, desplaza las ocho palabras un bit a la izquierda e inserta el éxito en bit 0. De ahí los dos headers comprobados:

```text
Hello inicial:     f0ff030000000000
Challenge servidor: 0000000001000000
```

Después de emitir el Challenge, el servidor incrementa `outSequence` de 0 a 1. Cuando el cliente procesa ese paquete 0, su ACK pasa de `0x3fff` a 0 y `history[0]` queda en 1. Las posiciones y transiciones completas están en `sequence-state.tsv`.

## 2. Bunch fiable de Control

Writer: `0x143756670`. Orden demostrado:

```text
 1 bit  openOrClosePresent
 si presente: open(1), close(1), closeReason=SerializeInt(0xf) si close
 1 bit  dormant
 1 bit  reliable
 varint channelIndex: grupos de 7 bits; byte=(payload7<<1)|continuation
 1 bit  hasExports
 1 bit  hasMustBeMappedGUIDs
 1 bit  partial
 si reliable: ChSequence=SerializeInt(0x400), 10 bits LSB-first
 si partial: partialInitial(1), partialFinal(1)
 si reliable || open: ChType como FName de red
 13 bits payloadBitLength = SerializeInt(MaxPacket*8), MaxPacket=1024
 N bits  payload, sin alineación previa a byte
```

`FOutBunch` en `0x14356df20` marca `reliable`. El constructor base deja exports y GUIDs a cero. Para este Challenge no hay partial y `payloadBitLength=112`.

### `open=0` queda demostrado

La creación del canal por el receptor pasa flags `1` en `0x143754637..0x143754649` (`control-channel-received-init-disassembly.tsv`). El inicializador `0x143582680` copia el bit 1 de esos flags al bit `0x1000` del canal, por lo que queda a cero. `0x14358f280` sólo marca `open` cuando ese bit `0x1000` vale uno. En esta ruta, el Challenge de respuesta no vuelve a abrir el canal.

### Las dos formas de `Control`

`0x141f14d90` tiene dos salidas exactas:

```text
mapping conocido:    1 bit 1 + SerializeIntPacked(0xff) = bit 1 + bytes ff 02
mapping desconocido: 1 bit 0 + FString("Control") + u32LE(0)
```

Con todos los demás campos fijados:

- forma conocida: 166 bits de bunch;
- forma desconocida: 278 bits de bunch.

La diferencia es 112 bits. El índice legacy `ChType 1 -> 0xff` del receptor no prueba que la tabla hash moderna contenga esa entrada. La BSS comienza a cero y el escaneo acotado sólo encontró las lecturas del lookup (`fname-network-map-data.tsv`, `fname-network-map-region-references.tsv`); esto no basta para afirmar el estado de ejecución tras el arranque.

## 3. Inicio del datagrama, terminador y padding

`0x143751560` y `0x143749460` producen este orden en el primer datagrama:

```text
PacketHeader
1 bit  firstPacket = 1
10 bits timestamp, inicialmente placeholder y parcheado antes de enviar
1 bit  jitterFlag
si server->client && jitterFlag: 8 bits lagByte
bunch(es), sin alinear a byte
1 bit  terminador
bits no escritos hasta completar el último byte: cero
```

La segunda llamada al writer del header vuelve temporalmente a bit 0 y conserva la longitud. El timestamp se parchea en la posición guardada inmediatamente después de `firstPacket`.

`UIpConnection::LowLevelSend` (`0x140e98b20`) envía `ceil(bitLength/8)` bytes. El receptor `0x143754ce0` exige que el último byte sea distinto de cero y recupera la longitud así:

```text
h = índice, 0..7, del bit más alto a 1 en el último byte
dataBits = (byteLength - 1) * 8 + h
el bit en posición dataBits es el terminador
el bitreader recibe los bits [0, dataBits)
```

Por tanto, el padding no es un campo alineado entre bunches: son los bits superiores no escritos del último byte. Para los dos vectores siguientes, el terminador es bit 2 del último byte (`0x04`) y quedan cinco bits de padding.

`0x1432c0960` devuelve los mismos bits y longitud cuando no hay módulos activos de PacketHandler. Los vectores cubren esa ruta identidad; una transformación activa debe invertirse antes de usar este decoder.

## 4. Vectores binarios condicionados

Parámetros comunes:

```text
inSeq=0, outSeq=0
server recibió correctamente Hello con secuencia 0
Challenge ASCII = 00000000
timestamp = 0
jitterFlag = 0, sin lagByte
PacketHandler = identidad
open = 0, reliable = 1, channelIndex = 0, ChSequence = 1
historyCount = 1, history[0] = 1
```

Forma con mapping conocido: 166 bits de bunch, 243 bits incluyendo terminador, 31 bytes.

```text
000000000100000001400004f05f000e0c24000000c0c0c0c0c0c0c0c00004
```

Forma con mapping desconocido: 278 bits de bunch, 355 bits incluyendo terminador, 45 bytes.

```text
0000000001000000014000040001000060e8cd8d4eee8d0d00000000000e0c24000000c0c0c0c0c0c0c0c00004
```

Estos valores son vectores reproducibles con los parámetros anteriores, no capturas atribuidas al juego. `challenge-vector.tsv` registra sus longitudes y condiciones; `missing-fields.tsv` separa los valores de ejecución pendientes.

## 5. Renderer y decoder

Archivo: `scripts/PacketFraming.java`. Usa sólo el JDK, escribe y lee bits LSB-first, implementa `SerializeInt`, `SerializeIntPacked`, FString, FName, ACK history, terminador y padding. El decoder imprime cada campo del header y del bunch; reconoce los payloads de Hello y Challenge para mostrar sus campos ya conocidos.

Desde este directorio:

```bash
JAVA="C:/Program Files/Android/openjdk/jdk-21.0.13.1/bin/java.exe"
"$JAVA" scripts/PacketFraming.java selftest
"$JAVA" scripts/PacketFraming.java vector mapped 0 00000000 false 0
"$JAVA" scripts/PacketFraming.java vector unmapped 0 00000000 false 0
"$JAVA" scripts/PacketFraming.java decode <hex> client
"$JAVA" scripts/PacketFraming.java decode <hex> server
```

`client` indica que el receptor es el cliente y reproduce la lectura del lag byte para server->client. El decoder opera sobre el framing moderno y sobre bytes ya devueltos a la forma identidad de PacketHandler.

## 6. Verificación y evidencia

- `PacketFraming.java selftest`: `SELFTEST OK`; valida ambos headers, packed(0), packed(255), transiciones ACK, ambos vectores, timestamp/lag opcionales y consumo exacto del reader.
- Decodificación mapped en otro proceso: 242 bits de datos, bunch `[76,242)`, un bunch, payload de 112 bits.
- Decodificación unmapped en otro proceso: 354 bits de datos, bunch `[76,354)`, un bunch, mismo payload.
- Ghidra: decompilaciones finales con `-noanalysis -readOnly`; resultados en `final-validation/summary.tsv` y `verification.tsv`.

Tablas principales:

- `packet-header-writer.tsv`
- `bunch-writer.tsv`
- `sequence-state.tsv`
- `datagram-framing.tsv`
- `challenge-vector.tsv`
- `missing-fields.tsv`
- `verification.tsv`
