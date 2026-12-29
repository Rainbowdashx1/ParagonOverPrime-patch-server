# RPC entrantes en las capturas UDP del tutorial

## Resultado

No hay `ClientHello` (handle estático 95) ni `ClientSyncID` (handle estático 96) en los datagramas recibidos disponibles en `captures/game-udp`. Tampoco hay ningún bunch entrante por un ActorChannel: los 207 bunches decodificados pertenecen al canal 0 de Control.

El corpus examinado contiene 13 sesiones, desde `2026-12-26T13:16:54.238-03:00` hasta `2026-12-27T00:49:19.747-03:00`, incluidos los intentos recientes de los puertos cliente 55425, 61900 y 56051. Se seleccionaron primero por fecha y tamaño y después se completó el censo de las 13 sesiones: 586 datagramas recibidos, 23.626 bytes en total y un máximo de 126 bytes por datagrama.

Resultados del censo:

- 26 datagramas stateless válidos.
- 560 paquetes conectados decodificados por completo.
- 136 paquetes con bunches y 424 sin bunches.
- 123 `NMT_Hello` del connection checker.
- 60 mensajes `OPControlMsg:PID:25874078`.
- 24 cierres del canal Control.
- 0 bunches en canales distintos de cero.
- 0 exports NetGUID/NetField entrantes, 0 `ActorContentBlock` y 0 comandos RepLayout/NetField.

Por tanto, no existen valores reales que recuperar para los argumentos de esas dos RPC en esta captura. Las aperturas de actores que el servidor local envía por sus canales 1/2/3/4 no son datagramas entrantes del cliente y no se contaron como tales.

## Método y consumo de bits

Se usó una sonda temporal en `server/target` que incorporó el código actual de `server/src/unreal.rs` sin alterar sus decoders. La sonda y su ejecutable se retiraron al terminar.

Para cada archivo `received.bin`:

1. `decode_stateless_datagram` separó el handshake stateless.
2. `decode_oodle_identity_packet` procesó el paquete original y conservó cualquier error.
3. Cuando el error era exclusivamente el rechazo de más de ocho entradas de historial, la sonda cambió el nibble codificado a 7 para representar ocho entradas. Esto reproduce el `min(historyCount, 8)` del receptor Ghidra; no cambia secuencia, ACK, historial ni cuerpo.
4. `decode_oodle_uncompressed_packet`, `decode_bunch`, `decode_hello`, `decode_checker_control` y los demás codecs existentes decodificaron el contenido.
5. Un wrapper temporal alrededor del mismo `decode_bunch` registró `[inicio, fin)` en bits del paquete identidad. El bucle termina exactamente en `data_bit_count`; los payloads Hello y PID consumen respectivamente 344/344 y 248/248 bits.
6. La ruta preparada para llamar a `decode_actor_content_block`, exports NetGUID/NetField y `decode_replication_command` con el máximo BP 212 no encontró ningún bunch actor sobre el que operar.

Los 560 paquetes conectados usan Oodle sin compresión. 309 necesitaron la normalización de historial: 244 eran paquetes sin bunches y 65 transportaban bunches de Control. Ningún paquete conectado quedó sin decodificar después de aplicar el comportamiento de clamp demostrado por Ghidra.

## Primer error concreto del decoder

El log detenido entregado acepta en sus líneas 21-23 el datagrama 8 de 55425 y registra en las líneas 24-25 este fallo para el datagrama 9:

```text
1798342979168-9-127.0.0.1_55425-received.bin
bytes=37
error=Unreal packet history exceeds eight entries
```

El archivo se conserva como `55425-seq9-history-error.bin`.

Decodificación de su encabezado:

```text
header original LE:       6e af 15 34
packed original:          0x3415af6e
packetSequence:           3333
ackSequence:              6902
nibble bajo:              0xe
historyCount codificado:  0xe + 1 = 15
palabras presentes:       8 = 32 bytes
```

El tamaño lo confirma: `4 + 8*4 + 1 = 37` bytes. `decode_packet_header` rechaza el valor 15 en `server/src/unreal.rs:73-75`. En cambio, el receptor original calcula el mismo valor, pero lee `min(historyCount,8)` palabras en `analysis-packet-framing/decompiled-datagram-boundaries/143752e00.c:359-384`.

La normalización temporal deja el encabezado `67 af 15 34` (`0x3415af67`). Con ella, los codecs existentes producen:

```text
packetSequence=3333
ackSequence=6902
historyWords=8
Oodle compressed=0
firstPacket=false
identity data_bit_count=289
headerBits=288
bits tras cabecera y firstPacket=289/289
bunches=0
```

Es un ACK sin bunches. El primer error no oculta un `ActorContentBlock` ni un RPC mal decodificado.

En la sesión más reciente, 56051, el primer fallo equivalente es `1798343356947-6-127.0.0.1_56051-received.bin` (38 bytes, secuencia 1601, ACK 8548, ocho palabras, `firstPacket=true`, cero bunches tras el clamp). Los datagramas 7/8/9 retransmiten Hello de checker y cierre de Control.

## Bunches realmente presentes

### `NMT_Hello` del connection checker

```text
canal=0, open=1, close=0, reliable=1
ControlName=Mapped(255) = Control
hasExports=0
bunch=400 bits
payload=344 bits, 43 bytes, consumo 344/344
networkVersion=1001000
encryptionToken="OPConnectionCheckerSendingHello."
payload hex=000128460f00210000004f50436f6e6e656374696f6e436865636b657253656e64696e6748656c6c6f2e00
```

Con una palabra de historial, el encabezado ocupa 64 bits; tras retirar el bit Oodle y consumir los 12 bits de timing, el bunch está en identidad `[76,476)`. Con ocho palabras, el encabezado ocupa 288 bits y el mismo bunch está en `[300,700)`.

### Mensaje PID del checker

```text
canal=0, open=0, close=0, reliable=1
ControlName=Mapped(255) = Control
hasExports=0
bunch=302 bits
payload=248 bits, 31 bytes, consumo 248/248
message="OPControlMsg:PID:25874078"
payload hex=1c1a0000004f50436f6e74726f6c4d73673a5049443a323538373430373800
```

En el datagrama 8 de 55425 sigue inmediatamente al Hello y ocupa identidad `[476,778)`. El datagrama original está en `55425-seq8-checker-hello-pid.bin`.

### Cierre de Control

```text
canal=0, open=0, close=1, reliable=1
ControlName=Mapped(255) = Control
hasExports=0
bunch=60 bits
payload=0 bits
```

En retransmisiones con ocho palabras de historial aparece, por ejemplo, en `[700,760)` después del Hello. `recent-bunches.tsv` contiene los rangos y las secuencias fiables de los tres intentos recientes; `session-inventory.tsv` contiene las secuencias de las 13 sesiones.

No se capturaron `NMT_Login`, `NMT_Netspeed` ni `NMT_Join`. El PID del checker es el valor real de ese mensaje de Control, pero no se atribuye a `LoginID`, `ClientToken` ni a ningún otro argumento de las RPC buscadas.

## Estado exacto de ClientHello y ClientSyncID

Los handles 95/96 están confirmados estáticamente en `analysis-actor-bootstrap/player-state-research/pc-native-handle-map.tsv:97-98`. Esa evidencia de metadatos no aporta un datagrama entrante.

| Elemento solicitado | Resultado en `game-udp` |
|---|---|
| ActorChannel entrante | Ausente; todos los bunches son canal 0 |
| `ActorContentBlock` | Ausente |
| NetField o NetGUID exports entrantes | Ausentes |
| Reliable sequence de ClientHello/ClientSyncID | Ausente |
| Handle 95 observado en un comando | Ausente |
| Handle 96 observado en un comando | Ausente |
| Payload completo de cualquiera de las dos RPC | Ausente |
| Error de decoder al leer sus argumentos | No alcanzado; el primer error real es el historial descrito arriba |

Campos de `ClientHello`, todos `SIN_DATOS_EN_CAPTURA`:

```text
ClientVersion, ClientName, LoginID, ClientToken,
IsAnonymousMode, MachineID, InCurrentBuildConfig,
MyMMR, MyRankTier, PrevSeasonTier, CommunityLevel,
InClientRevision
```

Campos de `ClientSyncID`, ambos `SIN_DATOS_EN_CAPTURA`:

```text
LoginID, ClientName
```

No se generaron `.bin` de ClientHello/ClientSyncID porque no existe payload que conservar.

## Datos implementables y límite

El cambio de protocolo justificado para una implementación posterior es el comportamiento del encabezado, independiente de las RPC:

```text
encodedHistoryCount = (packedHeader & 0x0f) + 1
wireHistoryWords = min(encodedHistoryCount, 8)
leer exactamente wireHistoryWords u32
headerBits = 32 + 32*wireHistoryWords
```

Eso permite continuar con Oodle y los bunches en lugar de descartar los 309 paquetes afectados. En esta captura sólo deja ver ACKs y retransmisiones del checker; no aporta por sí solo tráfico actor.

Para recuperar ClientHello/ClientSyncID hace falta una captura recibida que avance a la conexión de juego y contenga un bunch por el canal del PlayerController. El límite de este informe es el corpus presente hasta el último archivo indicado; no determina qué podrá enviar un intento posterior.

## Archivos y verificación

- `session-inventory.tsv`: selección temporal/tamaño y censo por sesión.
- `bunch-census.tsv`: los tres tipos de bunch y sus payloads completos.
- `recent-bunches.tsv`: framing, offsets, canal y reliable sequence de 55425, 61900 y 56051.
- `bin-manifest.tsv`: origen, tamaño y SHA-256 de los cinco binarios.
- `55425-seq8-checker-hello-pid.bin`, `55425-seq9-history-error.bin`, `56051-seq7-checker-hello-close.bin`: datagramas originales.
- `payload-nmt-hello-checker.bin`, `payload-checker-pid-25874078.bin`: payloads extraídos tras decodificar.

Verificación final de la sonda:

```text
SUMMARY packets=586 stateless=26 decoded=560 normalized=309 bunches=207
BUNCH channel!=0 / CONTENT / COMMAND / EXPORTS: 0 coincidencias
Hello consumido: 344/344 en las 123 ocurrencias
PID consumido:   248/248 en las 60 ocurrencias
```

No se ejecutó Paragon ni UI, no se descargó ni instaló software, no se lanzó una nueva sesión de Ghidra y no se detuvo ni modificó el servidor UDP activo. No se modificó producción Rust ni `analysis-actor-bootstrap/INFORME.md`.
