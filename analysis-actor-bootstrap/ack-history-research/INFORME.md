# ACK history: `Unreal packet history exceeds eight entries`

## Conclusión

La causa inmediata está confirmada: los cuatro datagramas rechazados codifican `historyCount=15` en los cuatro bits bajos del `PacketHeader`, y `server/src/unreal.rs:73-75` devuelve error para todo valor mayor que ocho. El receptor nativo no aplica ese rechazo: calcula el valor codificado `1..16`, lo limita a ocho y lee exactamente `min(historyCount,8)` palabras. No consume ni descarta las supuestas palabras restantes.

En estos datagramas hay ocho palabras de history serializadas. Con la lectura nativa, el header ocupa 36 bytes/288 bits, el flag Oodle está en el bit 288 y vale cero. Las funciones Oodle Rust existentes invierten y vuelven a generar los cuatro datagramas byte a byte. El wrapper Oodle no es la causa del error; la ejecución actual ni siquiera llega a llamarlo porque falla antes en `decode_packet_header` (`server/src/unreal.rs:1627-1630`).

El fix recomendado es limitar el contador a ocho en `decode_packet_header`, manteniendo el límite 1..8 del emisor. No hay evidencia suficiente para atribuir el nibble `0xe` a un bug del cliente, a otra ruta de escritura o a una desincronización anterior: el escritor conocido `0x14375c2b0` limita a ocho y no explica ese valor.

## 1. Valores reales de las capturas

`wire_count=(packed&0xf)+1`; `native_count=min(wire_count,8)`. Los cuatro objetivo contienen history `[00000002,00000000,00000000,00000000,00000000,00000000,00000000,00000000]`.

| Captura | Bytes | `packed` LE interpretado | `packetSequence` | `ackSequence` | `wire_count` | `native_count` | Header nativo | Oodle |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 6, `1798343356947` | 38 | `0x1906164e` | 1601 | 8548 (`0x2164`) | 15 | 8 | 36 bytes / 288 bits | 0 |
| 7, `1798343357747` | 96 | `0x190e164e` | 1603 | 8548 | 15 | 8 | 36 bytes / 288 bits | 0 |
| 8, `1798343358747` | 96 | `0x1916164e` | 1605 | 8548 | 15 | 8 | 36 bytes / 288 bits | 0 |
| 9, `1798343359747` | 96 | `0x191e164e` | 1607 | 8548 | 15 | 8 | 36 bytes / 288 bits | 0 |

Controles aceptados del mismo peer:

| Captura | Bytes | `packed` | `packetSequence` | `ackSequence` | `wire_count` | History | Decoder actual |
|---|---:|---:|---:|---:|---:|---|---|
| 3, `1798343355730` | 68 | `0x18ec2c20` | 1595 | 706 | 1 | `[00000000]` | OK |
| 4, `1798343356730` | 68 | `0x18f42c20` | 1597 | 706 | 1 | `[00000000]` | OK |
| 5, `1798343356747` | 68 | `0x18fc2c20` | 1599 | 706 | 1 | `[00000000]` | OK |

La tabla completa, incluidos los histories y los bytes restaurados, está en `capture-decode.tsv`.

### Longitud y alineación

- Si se leyeran quince palabras, sólo el header necesitaría `4+15*4=64` bytes. Esto es imposible en la captura 6 de 38 bytes. Con ocho palabras, el header ocupa 36 bytes y quedan exactamente dos bytes de cuerpo.
- En las capturas 7 y 8, los 60 bytes posteriores a las ocho palabras (`bytes[36..96]`) son idénticos a los 60 bytes posteriores al header de la captura aceptada 5 (`bytes[8..68]`). La comparación exacta está en `body-comparisons.tsv`.
- El valor 15 describe el nibble recibido; no significa que existan quince histories físicos en el datagrama.

Con `header_bits=288` y el nibble tratado como ocho entradas, la sonda obtuvo:

| Captura | `firstPacket` | Timestamp | Jitter | Bunches | Bits de payload |
|---|---|---:|---|---:|---|
| 6 | true | 486 | false | 0 | - |
| 7 | true | 286 | false | 2 | 344, 0 |
| 8 | true | 286 | false | 2 | 344, 0 |
| 9 | true | 1023 | false | 2 | 344, 0 |

Esto verifica framing y consumo del cuerpo; no se analizaron RPC antiguos ni ClientHello.

## 2. Evidencia nativa del límite de lectura

Se localizó el lector en `0x143752e00`, funclet de header `0x143752ea2`, a partir del análisis previo del writer `0x14375c2b0`. Se volvieron a decompilar únicamente `0x143752e00`, `0x14375c2b0` y `0x1412acad0` en `OverprimeParallel`, con `-noanalysis -readOnly`. Los tres resultados tienen estado `ok` en `decompiled-native/summary.tsv`.

El desensamblado dirigido demuestra:

| Dirección | Operación | Consecuencia |
|---|---|---|
| `0x143752fa9` | `SHR EAX,0x12` | secuencia de 14 bits |
| `0x143752fb5..0x143752fb8` | `SHR EAX,4; AND AX,0x3fff` | ACK de 14 bits |
| `0x143752fa1` | `MOV R15D,8` | límite inicial de lectura |
| `0x143752fc5..0x143752fc8` | `AND EAX,0xf; INC RAX` | `RAX=wire_count`, rango 1..16 |
| `0x143752fcb..0x143752fd5` | `CMP RAX,R15; CMOVBE R15,RAX` | `R15=min(wire_count,8)` |
| `0x143752ff0..0x143753036` | lectura de un `u32`, incremento del destino y `SUB R15,1` | consume exactamente el total limitado |

No hay una rama de error por `wire_count>8` entre el cálculo y el bucle. El valor sin limitar se guarda en stack, pero el bucle usa `R15`, el valor limitado. Evidencia: `native-header-read.instructions.tsv:54-93` y `decompiled-native/143752e00.c:359-385`.

La lectura equivalente es:

```text
packed = read_u32_le()
packetSequence = (packed >> 18) & 0x3fff
ackSequence = (packed >> 4) & 0x3fff
wireCount = (packed & 0xf) + 1
readCount = min(wireCount, 8)
history[0..readCount] = readCount palabras u32LE
nextBit = 32 + readCount*32
```

En particular, para valores 9..16 no se avanzan `wireCount*32` bits ni se saltan histories adicionales.

El emisor es distinto: `decompiled-native/14375c2b0.c:18-44` calcula el count desde la diferencia de ACK, lo limita a ocho y escribe `(count-1)&0xf`. El límite del emisor no debe sustituir la regla de tolerancia del receptor.

## 3. Oodle en estos datagramas

La sonda offline llamó a las funciones Rust existentes `decode_oodle_uncompressed_packet` y `encode_oodle_uncompressed_packet` con `header_bits=288`.

Resultados para las capturas 3..9:

- `compressed=0` en las siete;
- inversa Oodle correcta con 64 bits de header en los controles y 288 en los cuatro objetivo;
- reemisión idéntica a todos los bytes de red originales (`oodle_roundtrip=match`, 7/7);
- los controles 3..5 siguen decodificando con el decoder actual;
- los objetivos 6..9 reproducen el error actual y decodifican con la emulación del límite nativo.

El método nativo `0x1412acad0` lee un bit en la posición actual del reader; la rama de descompresión sólo se ejecuta si ese bit es uno (`decompiled-native/1412acad0.c:22-27`). En estas capturas es cero.

Para no modificar producción, la sonda reutilizó `decode_identity_packet` de esta manera: primero invirtió Oodle con 288 bits y guardó el roundtrip; después, sólo en una copia temporal, cambió el nibble de count de `0xe` a `0x7` para que el decoder actual leyera ocho palabras. Esto emula el cambio recomendado sin alterar el cuerpo. La columna `identity_hex` conserva los bytes restaurados antes de esa normalización.

## 4. Causa confirmada y punto no determinado

Confirmado:

1. Los cuatro paquetes llevan `wire_count=15` y ocho histories reales.
2. El error observado procede de la comprobación estricta `history_count>8` del decoder Rust.
3. El receptor nativo acepta los códigos 1..16, limita la lectura a ocho y continúa en el bit 288 para estos paquetes.
4. Oodle sin compresión funciona con ese offset y reproduce los datagramas exactamente.
5. Aceptar quince palabras o cambiar el wrapper Oodle sería incompatible con la evidencia.

No determinado:

- El origen del nibble `0xe`. El writer conocido no puede producirlo con su límite normal de ocho. Las capturas y las funciones examinadas no identifican otra ruta ni demuestran una desincronización previa. Esta cuestión no impide corregir el error de recepción, porque tanto el layout físico como la lectura nativa están acotados por la evidencia anterior.

## 5. Cambio recomendado

En `server/src/unreal.rs`, dentro de `decode_packet_header`:

```diff
-    let history_count = (packed & 0xf) as usize + 1;
-    if history_count > 8 {
-        return Err("Unreal packet history exceeds eight entries".into());
-    }
+    let history_count = ((packed & 0xf) as usize + 1).min(8);
```

El resto del decoder ya lee `history_count` palabras y devuelve `reader.position`; con este cambio devuelve 288 bits para los cuatro paquetes. `decode_oodle_identity_packet_with_lag` usa ese valor para localizar el flag, por lo que el mismo cambio cubre la prepasada Oodle y la decodificación identidad posterior.

El emisor debe conservar `history.len() <= 8`, de acuerdo con `0x14375c2b0`. No se recomienda ampliar `PacketHeader.history` a quince palabras ni consumir `wire_count` palabras.

No se modificó Rust durante esta investigación.

## 6. Casos de prueba para el cambio

1. **Capturas reales 6..9:** `decode_packet_header` debe devolver seq/ack de la tabla, ocho histories `[2,0,0,0,0,0,0,0]` y posición 288. `decode_oodle_identity_packet(...,1024)` debe terminar sin error y producir los valores de cuerpo de la tabla.
2. **Roundtrip real 6..9:** tras invertir Oodle, `encode_oodle_uncompressed_packet(identity,288)` debe reproducir exactamente los 38/96 bytes originales.
3. **Controles 3..5:** deben conservar count/history originales, posición 64, dos bunches y roundtrip exacto de 68 bytes.
4. **Frontera codificada 9..16:** para cada `wire_count` en ese rango, construir packed con nibble `wire_count-1`, ocho palabras y un centinela a continuación. El decoder debe devolver ocho entradas y posición 288; el siguiente bit leído debe ser el centinela. Esto comprueba que no se saltan palabras inexistentes.
5. **Valores normales 1..8:** para cada count, usar exactamente ese número de palabras y comprobar longitud del vector y posición `32+count*32`.
6. **Truncado:** con count codificado 15 pero menos de 36 bytes disponibles para el header, debe seguir produciéndose un error de lectura, sin panic ni aceptación de un header incompleto.
7. **Escritura:** `encode_packet_header` debe seguir aceptando 1..8 histories y rechazando cero o más de ocho.

La sonda ya cubre 1, 2 y 3 sobre las capturas reales. Los casos 4..7 quedan especificados para la prueba del parche; no se añadieron archivos de test porque este encargo era de investigación y no se modificó producción.

## 7. Reproducción y artefactos

Ghidra:

```bash
export JAVA_HOME='C:\Program Files\Android\openjdk\jdk-21.0.13.1'
'C:\Users\Pablo\ghidra_12.2_PUBLIC\support\analyzeHeadless.bat' \
  'C:\Users\Pablo\overprime-revival\ghidra\parallel-project' OverprimeParallel \
  -process 'ParagonClient-Win64-Shipping.exe' -noanalysis -readOnly \
  -scriptPath 'C:\Users\Pablo\overprime-revival\ghidra\scripts' \
  -postScript DecompileAtAddresses \
  'C:\Users\Pablo\overprime-revival\analysis-actor-bootstrap\ack-history-research\decompiled-native' \
  143752e00 14375c2b0 1412acad0
```

El desensamblado usó el mismo proyecto y opciones con `DisassembleExactRange`, rango `143752ea2..143753100`.

Artefactos:

- `capture-decode.tsv`: packed, seq, ack, counts, history, flag Oodle, error actual, roundtrip y decodificación con límite nativo.
- `native-header-read.instructions.tsv`: instrucciones nativas del cálculo y del bucle.
- `decompiled-native/`: decompilaciones nuevas y `summary.tsv`.
- `body-comparisons.tsv`: igualdad de cuerpos entre capturas aceptadas y rechazadas.
- `verification.tsv`: resumen de comprobaciones y resultados.
- `ghidra-decompile.log`, `ghidra-disassemble.log`: ejecuciones finales.

La sonda temporal y su ejecutable se compilaron únicamente en `server/target` y se eliminaron tras generar `capture-decode.tsv`. No se lanzó cliente/UI, no se detuvo el servidor y no se descargó contenido.
