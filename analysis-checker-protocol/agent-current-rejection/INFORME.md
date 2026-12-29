# Rechazo actual tras `ReceivedHelloMessage.` — peer 60602

> **Actualización:** la causa quedó resuelta en `agent-initial-state/INFORME.md`. El flag de Oodle sin compresión está en el bit 0 del datagrama; colocarlo tras el header desplazaba las secuencias y los historiales. El vector corregido y el fix exacto están en ese informe. Las secciones posteriores de este archivo conservan la investigación previa y sus conclusiones de causa no cerrada quedan sustituidas por ese resultado.

## Resultado ejecutivo

La causa raíz del descarte no queda cerrada con las evidencias disponibles. Sí quedan fijados estos hechos:

1. El segundo bunch de los datagramas 8/9/10/12/13/14/15 de 60602 es **cierre de Control** (`open=0`, `close=1`, `close_reason=0`, `reliable=1`, `ChSequence=881`, payload de 0 bits). No es un PID oculto ni otro mensaje de Control.
2. El servidor envía nueve veces el payload exacto `0x1c + FString("ReceivedHelloMessage.")`. El bunch es fiable, canal 0, `open=0`, `FName=Mapped(255)` y conserva siempre `ChSequence=554`. Las retransmisiones no cambian la secuencia fiable.
3. El cliente no emite ningún PID. Por ello `GameConnection` permanece en `CheckerStage::ReceivedHelloSent`; tampoco puede enviar `StartGame.` ni aparecen `NMT_Login`/`NMT_Join`.
4. La respuesta tiene la misma forma binaria y lógica que la de las sesiones 55425 y 61900, donde el cliente sí emitió PID. La comparación no señala un error en FString, `FName`, `open`, tamaño, terminador, Oodle o conservación de `ChSequence`.
5. Hay una discrepancia previa a cualquier respuesta: el primer header real del cliente no coincide con la predicción documentada a partir de la cookie y `0x14374f6a0`. En 60602, la cookie predice `packetSequence=879` y `ackSequence=11816`; el primer Hello real usa `1759` y `7248`, mientras el `ChSequence=880` sí coincide. Esta discrepancia es común a las sesiones examinadas y todavía no explica por sí sola por qué unas emiten PID y otras cierran.

El primer punto que falta resolver es la **clase y el estado de secuencia efectivos de la conexión creada por el checker**. El factory `0x140e95a50`, localizado en `UIpNetDriver+0x280`, delega la creación en otro virtual `+0x468` (`decompiled-checker-connection/140e95a50.c:124-125`). Hay que resolver esa implementación y después el `+0x328` de la clase concreta antes de aplicar las condiciones de `0x1437531a3..0x14375323d` con valores internos afirmados como reales.

## 1. Alcance y método

Se revisó el log indicado y los 27 archivos `179834588*` de `captures/game-udp`: 16 recibidos y 11 enviados. Se decodificaron stateless, header, Oodle sin compresión, flags, todos los bunches y payloads crudos con los codecs actuales de `server/src/unreal.rs`, sin cambiar producción.

La sesión contiene 14 paquetes conectados recibidos, 9 respuestas conectadas y 4 datagramas stateless. Los 16 bunches entrantes son 9 Hello y 7 cierres; las 9 respuestas contienen un bunch `ReceivedHelloMessage.` cada una. No hay otros bunches.

Las comprobaciones nativas se hicieron con Ghidra headless, `-noanalysis -readOnly`, sobre `OverprimeQuick`. No se lanzó cliente ni UI y no se descargó contenido.

## 2. Secuencia real de 60602

| ID | Recibido | Respuesta enviada |
|---|---|---|
| 2 | seq 1759, ACK 7248, Hello `ChSequence=880`, `open=1` | seq 11817, ACK 1759, history `00000001`, first=1, ReceivedHello `ChSequence=554` |
| 3–6 | seq 1761/1763/1765/1767, sin bunches | ninguna |
| 7 | seq 1769, Hello 880 | seq 11818, ACK 1769, history `00000401`, first=0, ReceivedHello 554 |
| 8 | seq 1771, Hello 880 + close 881 | seq 11819, ReceivedHello 554 |
| 9 | seq 1773, Hello 880 + close 881 | seq 11820, ReceivedHello 554 |
| 10 | seq 1775, Hello 880 + close 881 | seq 11821, ReceivedHello 554 |
| 11 | seq 1777, ACK 11820, ocho palabras de historial, sin bunches | ninguna |
| 12 | seq 1779, Hello 880 + close 881 | seq 11822, ReceivedHello 554 |
| 13 | seq 1781, ACK 11822, Hello 880 + close 881 | seq 11823, ReceivedHello 554 |
| 14 | seq 1783, ACK 11822, Hello 880 + close 881 | seq 11824, ReceivedHello 554 |
| 15 | seq 1785, ACK 11824, Hello 880 + close 881 | seq 11825, ReceivedHello 554 |

El detalle byte a byte está en `decoded-current-session.log`. Los Hello consumen 344/344 bits y todas las respuestas 216/216. El datagrama 11 no presenta error de historial con el clamp ya desplegado.

Payloads relevantes:

```text
Hello:
000128460f00210000004f50436f6e6e656374696f6e436865636b657253656e64696e6748656c6c6f2e00

ReceivedHelloMessage.:
1c16000000526563656976656448656c6c6f4d6573736167652e00

Close:
sin payload; no debe pasarse por decode_checker_control como si contuviera un mensaje.
```

## 3. Qué exige el receptor nativo

`0x1415487a0` exige ID `0x1c`, lee un único FString y lo compara con `ReceivedHelloMessage.`. En esa rama escribe `actor+0x246=1`, cancela el timer y construye/envía PID. Esas operaciones están en `../decompiled-final/1415487a0.c:53-76,152-173`.

Antes de llegar a ese receptor existen dos filtros relevantes:

- Header y ventanas de secuencia/ACK en `0x1437531a3..0x14375323d`; instrucciones en `native-header-validation.instructions.tsv`.
- Secuencia fiable: el receptor descarta el bunch cuando su secuencia extendida ya fue entregada (`../../analysis-packet-framing/decompiled-datagram-boundaries/143752e00.c:928-932`). Con la semilla genérica documentada, el primer valor esperado sería `(cookie_in+1)&0x3ff`, que para 60602 es 554.

El callback `0x141527140` comprueba `actor+0x246`; si sigue a cero ejecuta el cierre de la conexión en `../decompiled-callbacks/141527140.c:33,51-91`. El cierre observado aproximadamente un segundo después del Hello es compatible con esa ruta de timeout. Sin una traza interna del actor no se afirma que se haya leído directamente el byte, pero no hay evidencia de que la rama de éxito cancelara ese timer.

## 4. Comparación con una respuesta que sí produjo PID

La respuesta inicial actual y la antigua aceptada comparten todos estos campos:

```text
Oodle compressed=0
historyCount=1; history[0]=1
firstPacket=true; timestamp=1023; jitter=false
channel=0; open=0; close=0; reliable=1
FName=Mapped(255)
payload=1c16000000526563656976656448656c6c6f4d6573736167652e00
payloadBitLength=216; consumo=216/216
```

La retransmisión antigua 55425/7 y la actual 60602/7 también comparten `firstPacket=false`, history `00000401`, mismo bunch y mismo payload; ambas conservan el `ChSequence` original. La antigua produjo PID 16 ms después; la actual produjo close 17 ms después.

Los valores completos y hexadecimales están en `response-comparison.tsv`. Por tanto, una sonda que vuelva a decodificar nuestra propia respuesta no demuestra aceptación, pero la captura antigua sí demuestra que esta forma de bunch puede atravesar el cliente real en algún estado de secuencia.

## 5. Primera discrepancia concreta: inicialización real frente al modelo

Para 60602:

```text
cookie = 29ae6f03ce2d47983ab3737e3ddd06e26ff9c055
cookie_in  = uint16LE(29ae) & 0x3fff = 11817
cookie_out = uint16LE(6f03) & 0x3fff = 879

Predicción genérica del primer Hello cliente:
  packetSequence = 879
  ackSequence    = 11816
  ChSequence     = (879 + 1) & 0x3ff = 880

Hello real:
  packetSequence = 1759
  ackSequence    = 7248
  ChSequence     = 880
```

`native-stateless-ack.instructions.tsv:208-213` confirma que el receptor stateless toma los dos uint16 de la cookie y llama al virtual `+0x328`. `native-sequence-init.instructions.tsv` confirma qué campos escribe la implementación genérica `0x14374f6a0`. Lo que no queda demostrado es que ese sea el único camino/estado efectivo de la conexión concreta en el momento del primer Hello.

`initial-state-comparison.tsv` muestra la misma discrepancia de header en cinco sesiones con respuestas basadas en cookie. El `ChSequence` siempre coincide con la fórmula genérica; el `packetSequence` y ACK inicial no. En consecuencia, no es válido afirmar que una respuesta supera las condiciones nativas sólo porque coincide con una simulación basada en esos dos valores de cookie.

También hay una diferencia previa a la respuesta en 60602 y 56051: su Hello inicial tiene history `00000000`, mientras 55425/61900 tienen `00000001`. No se atribuye causalidad: 62046 tiene history `00000001` y tampoco emitió PID.

### Hipótesis de bit 13, todavía no confirmada

En las cinco sesiones comparables:

```text
PID:     cookie_in 6902 y 1198   (< 0x2000)
sin PID: cookie_in 8546, 12618 y 11817 (>= 0x2000)
```

Es una correlación real y merece comprobarse al resolver el estado efectivo. No basta para fijar un fix: las instrucciones nativas usan `MOVZX`, máscara `0x3fff` y aritmética modular, por lo que el valor alto no es intrínsecamente ilegal. Enmascarar el bit o filtrar cookies sería una modificación sin fundamento demostrado.

## 6. Función concreta que falta

El siguiente paso estático queda acotado así:

1. `UIpNetDriver` tiene en `+0x280` el factory `0x140e95a50` (`ip-net-driver-factory-vtable.tsv`).
2. Ese factory invoca otro virtual `+0x468` para crear cada conexión (`decompiled-checker-connection/140e95a50.c:124-125`).
3. Falta resolver ese `+0x468`, la clase instanciada y su entrada `+0x328`; después hay que contrastar el writer `0x143749460` y el filtro `0x1437531a3..0x14375323d` con ese estado.

Hasta cerrar ese eslabón, el primer campo discrepante verificable es el **primer `packetSequence` cliente real frente al derivado de la cookie** (1759 frente a 879 en 60602), seguido del ACK inicial. No se ha identificado un campo incorrecto concreto en nuestro `ReceivedHelloMessage.`.

## 7. Fix mínimo confirmado para el siguiente bloqueo: Hello+PID

Existe además un bug independiente y sí confirmado en `server/src/game.rs:300-308`: `handle_datagram_inner` busca primero Hello y retorna desde `handle_checker_hello`; por eso no llega a procesar un PID que comparta datagrama con Hello.

La captura real 55425/8 contiene:

```text
Hello ch_seq=636
OPControlMsg:PID:25874078 ch_seq=637
```

La respuesta real fue otra vez ReceivedHello 759, no StartGame. El cambio mínimo para esa etapa es, dentro de la rama cuyo token es `CHECKER_HELLO_TOKEN`, comprobar primero si existe un PID válido y llamar a `handle_checker_control` con ese bunch; si no hay PID, mantener la retransmisión de Hello. No hace falta reordenar Login ni otros mensajes.

Con los mismos campos reales de 55425/8, la respuesta esperada tras ese cambio es:

```text
packetSequence=6904, ACK=3330, history=00001005, firstPacket=false
ChSequence=760, Control=Mapped(255), StartGame. 128/128 bits

20d0e06b051000001000f8fe1700041c0b000000537461727447616d652e0003
```

El vector y su roundtrip están en `post-pid-fix-vector.tsv`. Este fix hace progresar las capturas antiguas Hello+PID, pero no genera un PID en 60602 ni resuelve su cierre; no se aplicó a producción.

## 8. Verificación y artefactos

- Sonda Rust temporal: decodificó los 27 archivos actuales y todos sus bunches; ningún error de decoder. Ejecutables y fuentes temporales se retiraron.
- Censo temporal: `session-correlation.tsv` compara las sesiones existentes y la presencia de PID/cierre.
- Vector StartGame: 32 bytes, decodificado de vuelta con seq 6904, ACK 3330, `ChSequence=760`, `StartGame.`, consumo 128/128.
- `cargo test --offline`: terminó correctamente; el proyecto declara 0 tests.
- Ghidra: exportaciones headless read-only completadas para stateless ACK, inicialización, validación de header y factory.

Archivos principales:

- `decoded-current-session.log`: hex y decodificación completa de la sesión actual.
- `response-comparison.tsv`: respuesta actual frente a respuestas antiguas aceptadas y PID real.
- `initial-state-comparison.tsv`: cookie, primer header real y resultado por sesión.
- `session-correlation.tsv`: censo amplio de sesiones.
- `native-stateless-ack.instructions.tsv`, `native-sequence-init.instructions.tsv`, `native-header-validation.instructions.tsv`: evidencia de instrucciones.
- `ip-net-driver-factory-vtable.tsv` y `decompiled-checker-connection/140e95a50.c`: eslabón de creación pendiente.
- `post-pid-fix-vector.tsv`: vector real derivado para el bug Hello+PID.

No se modificó `server/src`, el `analysis-checker-protocol/INFORME.md` principal ni las capturas originales.
