# Transformación del primer paquete conectado real de Paragon: The Overprime

## Resultado ejecutivo

Las dos capturas de 60 bytes quedan decodificadas por completo. El componente presente en la ruta conectada es **OodleNetworkHandlerComponent**, pero en estos dos datagramas selecciona la rama **sin compresión**. La única transformación aplicada por Oodle es insertar un bit `0` de flag en el bit absoluto 64, inmediatamente después del `PacketHeader`; PacketHandler añade después su terminador exterior.

Al retirar ese bit se recupera un paquete conectado válido, con un bunch fiable de apertura de Control y este payload de 43 bytes en ambas sesiones:

```text
000128460f00210000004f50436f6e6e656374696f6e436865636b657253656e64696e6748656c6c6f2e00
```

Su interpretación es:

```text
00                         NMT_Hello (0)
01                         little endian
28 46 0f 00                networkVersion LE = 0x000f4628 = 1001000
21 00 00 00                FString: 33 bytes
4f 50 ... 2e 00            "OPConnectionCheckerSendingHello." + NUL
```

El emisor que coincide con las capturas es **`0x141555360`**, el Hello de `AOPConnectionChecker`. No es el Hello normal de `UPendingNetGame` en `0x143825750`: el token, el inicializador del token y el payload completo identifican el emisor checker.

No hay una capa XOR/AES adicional en estos datagramas. Después de retirar un único bit, todos los campos, el payload y ambos terminadores decodifican; la transformación directa reproduce cada uno de los 60 bytes originales. No intervienen clave, IV, nonce ni contador criptográfico.

## 1. Valores decodificados

| Campo | Captura 1 | Captura 2 |
|---|---:|---:|
| `packetSequence` | 15322 (`0x3bda`) | 3792 (`0xed0`) |
| `ackSequence` | 12552 (`0x3108`) | 13504 (`0x34c0`) |
| `historyCount` | 1 | 1 |
| `history[0]` | 0 | 0 |
| Oodle `compressed` | 0 | 0 |
| `firstPacket` | 1 | 1 |
| timestamp | 1023 (`0x3ff`) | 1023 (`0x3ff`) |
| jitter flag | 0 | 0 |
| `openOrClosePresent` | 1 | 1 |
| `open` / `close` | 1 / 0 | 1 / 0 |
| `reliable` | 1 | 1 |
| canal | 0 | 0 |
| `ChSequence` | **494 (`0x1ee`)** | **873 (`0x369`)** |
| FName de red | conocido, índice 255 | conocido, índice 255 |
| longitud de payload | 344 bits / 43 bytes | 344 bits / 43 bytes |
| networkVersion | `0x000f4628` | `0x000f4628` |
| FString de Hello | `OPConnectionCheckerSendingHello.` | igual |

La variación del cuerpo entre las sesiones está en **`ChSequence`**, no en el timestamp. El timestamp ya vale 1023 en ambas. El escritor confirma el campo: `0x14358f280` preincrementa la secuencia del canal y la guarda en `bunch+0xec`; `0x143756670` la serializa con máximo `0x400`.

Los paquetes restaurados a la forma identidad, incluidos sus terminadores internos, son:

```text
Captura 1:
80106bef00000000ff3701e0de7f01ac00108062f40010020000f00435f4e6e656364697f6e636845636b656263755e64696e6768654c6c6f6e60210

Captura 2:
004c433b00000000ff370190f67f01ac00108062f40010020000f00435f4e6e656364697f6e636845636b656263755e64696e6768654c6c6f6e60210
```

La tabla completa está en `decoded-packets.tsv`; el volcado campo a campo generado por Ghidra está en `capture-probe/capture-fields.tsv`.

### Por qué fallaban las búsquedas anteriores

- El cuerpo tiene un bit adicional de Oodle en la posición 64. El resto del paquete queda desplazado un bit en el datagrama de red.
- El bunch tiene `openOrClosePresent=1` y `open=1`; asumir la apertura usada en el Challenge posterior rompe el alineamiento.
- `Control` no aparece como FString: se serializa como FName conocido, bit `1` seguido del packed integer 255 (`ff 02` antes de su alineamiento en el bitstream).
- El prefijo real del payload es `00 01 28 46 0f 00`, no `00 01 6b f5 07 42`. La versión observada en estas ejecuciones es 1001000.
- El Hello contiene el texto checker de 32 caracteres más NUL, por eso el payload ocupa 43 bytes y el datagrama 60 bytes.

## 2. Transformación directa e inversa de estas capturas

Los bits se numeran LSB primero dentro de cada byte, como exigen los readers/writers del binario.

### Datagrama de red

| Bits absolutos | Contenido |
|---|---|
| `0..63` | `PacketHeader`, incluida una palabra de history |
| `64` | Oodle `compressed=0` |
| `65..477` | Paquete original desde su bit 64, incluido su terminador interno en el bit de red 477 |
| `478` | Terminador exterior añadido por PacketHandler |
| `479` | Padding cero hasta completar 60 bytes |

Después de retirar el bit 64, el paquete identidad tiene datos en `0..475`, terminador interno en `476` y padding cero en `477..479`. El bunch empieza en el bit identidad 76 y el payload ocupa `132..475`.

### Inversa, recepción

```text
1. Localizar el terminador exterior por el bit más alto del último byte.
2. Conservar los bits 0..63 del PacketHeader.
3. Leer compressed en el bit 64.
4. Si compressed=0, copiar los bits 65..477 a las posiciones 64..476.
5. Interpretar el bit 476 restaurado como terminador interno.
6. Decodificar timing, bunch y payload sobre los bits anteriores a ese terminador.
```

La implementación de Oodle en `0x1412acad0` lee el flag con la posición del bitreader. Si el flag es cero no desplaza ni reescribe el resto del stream, por lo que queda exactamente el paquete original.

### Directa, envío

```text
1. Conservar los bits 0..63 del paquete identidad.
2. Insertar compressed=0 en el bit 64.
3. Copiar los bits identidad 64..476 a los bits de red 65..477.
4. Añadir el terminador exterior 1 en el bit 478.
5. Rellenar con cero hasta el límite de byte.
```

Oodle escribe el flag y copia los bits originales en `0x1412ae3c5..0x1412ae3eb`. El terminador exterior se escribe en `0x1432c0960`, no forma parte del compresor.

`ProbeConnectedCaptures.java` realiza ambas direcciones dentro de Ghidra. Resultados finales:

```text
capture1: source_file_match=1, consumed_exactly=1, oodle_roundtrip_match=1
capture2: source_file_match=1, consumed_exactly=1, oodle_roundtrip_match=1
```

El roundtrip no sólo conserva el payload: reproduce headers, secuencias, timestamp, `ChSequence`, flags, terminadores y padding de cada captura.

## 3. Rama comprimida de Oodle

La rama general también quedó delimitada, aunque no es necesaria para invertir las capturas suministradas.

### Escritor

- Entrada de la virtual saliente: `0x1412ae0b0`; implementación principal en el funclet `0x1412ae0d0`.
- Vtable del componente: `0x144b03a68`; slot `+0x20` en `0x144b03a88`.
- Copia la entrada a `0x146097370` y llama al compresor **`0x1440738a0`** en `0x1412ae1fb`.
- El estado se selecciona entre `component+0x48` y `component+0x58` según el lado de la conexión; se cargan desde la configuración de diccionarios.
- Sólo marca compresión si el resultado es menor que la entrada y cabe en el presupuesto de bits.
- Forma comprimida:

```text
compressed: 1 bit = 1
originalBytes - 1: SerializeInt(max=0x400), 10 bits en este caso
compressedBytes: datos comprimidos
```

- Si comprimir no mejora el tamaño, escribe flag cero y copia los bits originales.

### Lector

- Virtual entrante: **`0x1412acad0`**, slot `+0x18` en `0x144b03a80`.
- Si el flag es cero, deja intactos los bits restantes.
- Si es uno, lee `originalBytes-1`, suma uno y valida el rango `1..1024`.
- Lee los bytes comprimidos y llama a **`0x144073850`** en `0x1412acca0` con el estado de diccionario, entrada, longitud comprimida, salida `0x146096b70` y longitud original.
- En caso de éxito restaura `originalBytes*8` bits mediante `0x141d79e40`; en error marca el archive.

El inicializador `0x1412acd70` lee `bEnableOodle`, `ServerDictionary`, `ClientDictionary`, `ServerEnableMode` y `ClientEnableMode`. Reserva un bit de flag más los diez del `SerializeInt`, once bits en total. Las decompilaciones están en `decompiled-core/` y `decompiled-outgoing/`; los desensamblados completos de ambos métodos están en `oodle-incoming-full.tsv` y `oodle-outgoing-full.tsv`.

Los bytes de los diccionarios y el interior de los dos codecs no se reconstruyeron. Esto no deja pendiente ninguna operación para las capturas actuales: ambas tienen flag cero.

## 4. Instalación y activación tras stateless

La secuencia real de inicialización es:

1. **`0x1432bffa0`** inicializa PacketHandler y lee `PacketHandlerComponents` (`0x144608520`). Cada entrada se registra mediante **`0x1432be4f0`**.
2. La inicialización de la conexión, en el funclet **`0x14374ec38`**, llama a `0x1432bffa0` y después registra explícitamente `Engine.EngineHandlerComponentFactory(StatelessConnectHandlerComponent)` (`0x1453ec3d0`).
3. Oodle se configura en **`0x1412acd70`** y termina llamando a **`0x1432c07b0`**.
4. `0x1432c07b0` pone `component+0x1b=1` y salta a **`0x1432bf690`**. Esta función comprueba los componentes y pone `PacketHandler+0x1d4=2` cuando todos están inicializados.
5. En el éxito stateless, **`0x143794161`** selecciona estado 3 y **`0x14379416e`** llama a `0x1432c07b0` sobre el componente stateless. Esto completa la activación del modo conectado.
6. Al enviar, **`0x140e98b20`** llama a **`0x1432c0960`**. En modo 2 recorre los componentes hacia delante y ejecuta la virtual `+0x20`.
7. Al recibir, **`0x143754ce0`** pasa por `0x14374e1b0` hasta **`0x1432bfb10`**, que recorre los componentes en orden inverso y ejecuta la virtual `+0x18`.

Por tanto, la finalización stateless activa el procesamiento conectado de los componentes ya registrados; no instala una transformación AES nueva en ese momento.

## 5. Hello real y EncryptionToken

La evidencia que fija el emisor es interna al binario:

- **`0x14065ac80`** copia el literal UTF-16 `OPConnectionCheckerSendingHello.` de `0x144b7fc90` al global `0x14609fe40`, con 33 caracteres incluido el NUL.
- **`0x141555360`** copia ese global, escribe ID 0, endian 1, llama a **`0x141d4ab00(1)`** para la versión y serializa la FString.
- Es exactamente el esquema y el texto recuperados de ambas capturas.
- **`0x143825750`** sí es un emisor de Hello, pero corresponde a la ruta normal de `UPendingNetGame`; en `0x1438257c9` consulta la opción URL `EncryptionToken=`. Ese emisor no explica el token checker observado.

En este paquete, el campo que ocupa la posición `EncryptionToken` del Hello contiene una cadena mágica del checker. No contiene una clave ni provoca cifrado del datagrama.

La versión serializada es **`0x000f4628` (1001000)**. `0x141d4ab00` contiene caché y rutas de configuración/override; el valor de las capturas está probado, pero la configuración concreta que produjo 1001000 no se derivó en este trabajo.

## 6. EncryptionHandler, XOR y AES

Se buscaron literales ASCII y UTF-16LE en toda la memoria inicializada mediante un script Ghidra. Resultados relevantes de `component-literals/literal-search-summary.tsv`:

```text
EncryptionHandler                  0
OodleNetworkHandlerComponent       5
PacketHandlerComponents            1
StatelessConnectHandlerComponent   2
EncryptionToken                    3
OPConnectionCheckerSendingHello.   1
```

La ausencia del literal es evidencia auxiliar. La conclusión para estos paquetes se apoya en la prueba fuerte: una única inversión de framing permite decodificar todos sus campos y volver a emitirlos byte a byte. Cualquier XOR/AES/compresión adicional incompatible con esa transformación haría fallar el consumo exacto o el roundtrip, y ambos son correctos.

Las cadenas AES encontradas en otras regiones no se usaron como prueba de cifrado de paquetes. Para estos datagramas no hay claves, IV ni contadores que entregar.

## 7. Artefactos y reproducción

Tablas principales:

- `decoded-packets.tsv`: bytes restaurados, payload y valores de ambas sesiones.
- `capture-probe/capture-fields.tsv`: salida completa del decoder y del roundtrip.
- `framing.tsv`: coordenadas de bits antes y después de Oodle.
- `algorithm.tsv`: transformación, dirección, condiciones y direcciones.
- `address-map.tsv`: mapa de funciones y vtables.
- `indeterminate.tsv`: límites explícitos.
- `verification.tsv`: comprobaciones y resultados.
- `initial-string-references.tsv` y `final-references.tsv`: referencias RIP, llamadas y punteros.
- `component-literals/`: búsqueda completa de literales y recuentos.
- `oodle-rdata-pointers.tsv`: vtables y métodos del componente.

Descompilaciones dirigidas, todas con estado `ok` en sus `summary.tsv`:

- `decompiled-core/`
- `decompiled-outgoing/`
- `decompiled-activation/`
- `decompiled-registration/`
- `decompiled-stateless-registration/`
- `decompiled-version/`

Scripts nuevos en `scripts/`:

- `ProbeConnectedCaptures.java`: lee los `.bin` originales, invierte Oodle, decodifica, aplica la transformación directa y compara los 60 bytes.
- `FindPacketHandlerLiterals.java`: búsqueda ASCII/UTF-16LE acotada a los términos de componentes.
- `ExportPeInstructionsAt.java`: desensamblado lineal de rangos `.pdata` seleccionados.

Reproducción del decoder dentro de Ghidra:

```bash
export JAVA_HOME='C:\Program Files\Android\openjdk\jdk-21.0.13.1'
'C:\Users\Pablo\ghidra_12.2_PUBLIC\support\analyzeHeadless.bat' \
  'C:\Users\Pablo\overprime-revival\ghidra\quick-project' OverprimeQuick \
  -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly \
  -scriptPath 'C:\Users\Pablo\overprime-revival\analysis-packet-transform\scripts' \
  -postScript ProbeConnectedCaptures \
  'C:\Users\Pablo\overprime-revival\analysis-packet-transform\capture-probe'
```

Todas las invocaciones finales usaron `-noanalysis -readOnly`, `.pdata`, referencias y rangos dirigidos. Un lote inicial de decompilación se canceló por falta de progreso; una invocación en `OverprimeScan` agotó su timeout al cerrar después de escribir TSV. Los datos usados se repitieron en `OverprimeQuick` con ejecuciones terminadas normalmente. No se ejecutó autoanálisis general.

No se descargó contenido, no se ejecutó el juego y no se modificaron ejecutables ni código Rust.

## 8. Puntos indeterminados

- Interior algorítmico de `0x1440738a0`/`0x144073850` y contenido de los diccionarios Oodle configurados. La rama comprimida está delimitada, pero no se reconstruyó el codec; no afecta a estos dos paquetes sin compresión.
- Lista completa de componentes de otras configuraciones o sesiones. Aquí queda demostrada la ruta efectiva de las dos capturas.
- Configuración concreta que hace que `0x141d4ab00(1)` produzca 1001000 en estas ejecuciones.
- Semillas iniciales de las secuencias; sus valores en los paquetes sí quedaron decodificados y el campo variable del cuerpo quedó identificado como `ChSequence`.
