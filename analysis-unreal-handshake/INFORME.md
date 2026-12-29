# Paragon: The Overprime — transporte y handshake posterior a ClientTravelInternal

## Resultado ejecutivo

- El endpoint `force_join` con forma `ip:puerto` usa **UDP** en la ruta `UIpNetDriver`/`UIpConnection`. La cadena binaria completa llega hasta `socket(..., SOCK_DGRAM, IPPROTO_UDP)` y los envíos/recepciones terminan en `sendto`/`recvfrom`.
- Antes de `NMT_Hello`, `UNetConnection::InitLocalConnection` crea explícitamente `StatelessConnectHandlerComponent`. Con el valor predeterminado vacío de `net.MagicHeader`, el **primer datagrama UDP** es un pre-hello stateless de **29 bytes**:

```text
01 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 08
```

- El cliente acepta en su estado inicial un ACK stateless inmediato, sin challenge HMAC previo. Con timestamp `-1.0` y cookie de 20 bytes a cero, la respuesta mínima concreta también ocupa 29 bytes:

```text
05 00 00 00 00 00 80 FF 05 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 08
```

  Esta forma fija los dos valores iniciales de secuencia a cero. Es una reducción permitida por la máquina de estados cliente; la secuencia fiel implementada por el servidor incluye challenge/respuesta antes del ACK.
- Después del pre-handshake, la secuencia estándar reconstruida es:

```text
C -> S  NMT_Hello(0):     endian=1, networkVersion:u32, EncryptionToken:FString
S -> C  NMT_Challenge(3): challenge:FString
C -> S  NMT_Login(5):     FString, FString, UniqueNetId, FString
S -> C  NMT_Welcome(1):   map/URL:FString, game:FString, options:FString
C -> S  NMT_Netspeed(4):  speed:u32
```

- `force_join` entrega sólo `ip:puerto`; no añade mapa, token ni opciones a la URL. Por ello `EncryptionToken` queda vacío y `NMT_EncryptionAck` no pertenece a la secuencia mínima de esta ruta.
- Los bytes stateless anteriores son datagramas completos bajo el prefijo predeterminado. Los mensajes NMT se describen como **payload lógico de control**: el `PacketHeader`, bunch, ACK y flags necesarios para convertirlos en datagramas UDP completos no se reconstruyeron por completo. Un servidor local todavía necesita ese framing y un nombre de mapa válido.

## 1. Binario y método

- Programa: `ParagonClient-Win64-Shipping.exe`.
- SHA-256: `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4`.
- Base de imagen: `0x140000000`; x86-64 little-endian.
- Proyectos usados: `ghidra/scan-project/OverprimeScan.gpr` y `ghidra/quick-project/OverprimeQuick.gpr`.
- Todas las invocaciones usaron `-noanalysis -readOnly`. Las funciones se recuperaron mediante referencias dirigidas, `.pdata`, vtables y desensamblado lineal. No se ejecutó autoanálisis general.
- No se ejecutó el juego, no se enviaron paquetes, no se descargó contenido y no se modificó el ejecutable ni código de cliente/servidor.

El punto de partida es el resultado previo: `force_join.ip + ":" + decimal(force_join.port)` llega a `ClientTravelInternal`. Aquí sólo se continúa desde la creación del NetDriver.

## 2. UDP: prueba desde UIpNetDriver hasta Winsock

La ruta queda fijada por esta cadena:

1. `0x140e964d0` es `UIpNetDriver::InitConnect`; crea `ServerConnection` después de la inicialización base.
2. La vtable de `UIpNetDriver` tiene su base en `0x144619080`: el puntero `0x144619300` corresponde a `0x140e95a50` en el slot `+0x280`, y `0x144619308` a `0x140e964d0` en `+0x288`.
3. `0x140e95c53` llama al virtual `+0x468`, cuyo destino es `0x140e86310`.
4. `0x140e86310` llama al virtual `+0x460`, destino `0x140e894b0`.
5. `0x140e894b0` construye el `FName` con índice `0x118`; `0x141d81700` y la cadena en `0x144f098b8` identifican ese índice como `DGram`. Después llama a `0x1421ea1a0`.
6. `0x1421ea1a0` invoca el virtual `+0x18` del socket subsystem. La implementación `0x1421e9fa0` ejecuta:

```text
protocol = DGram ? 0x11 : 6
type     = DGram ? 2    : 1
socket(addressFamily, type, protocol)
```

Por tanto `DGram` produce tipo 2 (`SOCK_DGRAM`) y protocolo `0x11` (`IPPROTO_UDP`). El otro valor produce tipo 1 y protocolo 6, pero no es el seleccionado por esta ruta.

Envío y recepción:

- `0x1421ee640`: `FSocketBSD::SendTo`; llamada real a `sendto` en `0x1421ee6ad`, IAT `0x1444b9478`.
- `0x1421ee170`: `FSocketBSD::RecvFrom`; llamada real a `recvfrom` en `0x1421ee1ca`, IAT `0x1444b9490`.
- `0x140eac4df`: `UIpNetDriver::TickDispatch`, incluida la ruta sin conexión usada por el pre-handshake.
- `0x1421ef720`: escribe el puerto como `htons(port)`, por lo que el `sockaddr` usa orden de red; esto no cambia el orden little-endian de los archives de payload.

El puerto destino es el entero decimal incluido en `force_join`. No se encontró una necesidad de TCP para este endpoint.

## 3. Activación del pre-handshake stateless

La presencia de cadenas no es la única evidencia:

- `0x14374e3e0`: entrada de `UNetConnection::InitLocalConnection`.
- `0x14374eceb`: inicializa el `PacketHandler` mediante `0x1432bffa0`.
- `0x14374ed26`: construye literalmente `Engine.EngineHandlerComponentFactory(StatelessConnectHandlerComponent)`.
- `0x14374ed46`: pasa esa cadena a `0x1432be4f0`, que separa fábrica y componente, lo crea/recupera y lo registra.
- `0x14379dab0`: enlaza el componente con la conexión e inicializa secretos cuando corresponde al lado servidor.
- Constructor: `0x1437808e0`; vtable: `0x1453f53e0`; tamaño de objeto: `0xf0`.

El componente se añade de forma explícita durante la inicialización local, además de los componentes que pueda cargar el perfil.

### Prefijo

`0x140798ad0` registra `net.MagicHeader` con una `FString` predeterminada vacía. El constructor del componente copia esos bits y los antepone a los paquetes. Los hex exactos de este informe suponen el valor predeterminado de 0 bits. Una configuración externa no vacía desplaza todos los campos y aumenta el tamaño; su valor no puede obtenerse del ejecutable sólo.

## 4. Primer datagrama, bit a bit

El emisor inicial es `0x143795650`. Reserva `prefixBits + 0xe4` bits y escribe el prefijo, tres bits de control, 28 bytes a cero y un bit final 1. El parser `0x143796bd0` y la copia `0x141d7be70` demuestran que los bits se colocan **LSB primero dentro de cada byte**.

Sin prefijo:

| Bits | Longitud | Valor | Campo |
|---|---:|---|---|
| 0 | 1 | 1 | Marcador stateless |
| 1 | 1 | 0 | Forma corta, sin segunda cookie |
| 2 | 1 | 0 | Hello inicial |
| 3–66 | 64 | 0 | Timestamp inicial |
| 67–226 | 160 | 0 | Cookie de 20 bytes |
| 227 | 1 | 1 | Bit final/terminador |

Total: 228 bits, redondeados a 29 bytes con padding cero. El resultado es el hex del resumen y de `stateless-packets.tsv`.

`0x1437a10c0` retransmite según el estado aproximadamente cada segundo y contiene la lógica de timeout/reinicio. No hace falta esperar un datagrama TCP ni un `connect()` de stream.

## 5. Intercambio stateless fiel

### Challenge del servidor

`0x14379b0b0` escribe:

```text
1, 0, C, timestamp:double, cookie[20], 1
```

- `C` selecciona uno de dos secretos de 64 bytes.
- El timestamp procede del tiempo de conexión.
- La cookie se calcula en `0x14378f390` y se envía como 20 bytes.

### Respuesta del cliente

`0x14379ae00` escribe:

```text
1, longFlag, C, timestamp:double, cookie[20], [secondCookie[20]], 1
```

El parser acepta `0xe2` bits restantes en la forma corta y `0x182` en la larga. Con el marcador y terminador, los tamaños sin prefijo son 228 bits/29 bytes y 388 bits/49 bytes respectivamente.

### ACK del servidor

Tras validar timestamp, orden y cookie, `0x14379abb0` escribe:

```text
1, 0, 1, -1.0:double, cookie[20], 1
```

El cliente recibe en `0x143793db0`; para timestamp negativo almacena la cookie, pasa a estado 3 y notifica al `PacketHandler` mediante `0x1432c07b0`.

### Cookie

`0x141d67550` implementa HMAC-SHA1: estado inicial SHA-1, pads `0x36` y `0x5c`, clave de 64 bytes y salida de 20 bytes. `0x141d63ad0` produce el digest SHA-1 en orden de bytes estándar. `0x14378f390` serializa primero el timestamp de 8 bytes y después la cadena obtenida por el virtual `+0x78` de la dirección con argumento 1; la cadena se escribe con el serializador `FString` `0x141c418e0`.

`0x1437a57d0` genera y rota dos secretos de 64 bytes mediante `rand()`. Para reproducir el challenge fiel hay que igualar la representación `FString` de la dirección y el buffer exacto que entra en HMAC. Esta parte no es necesaria para el ACK directo reducido.

## 6. ACK directo mínimo

En estado inicial (`state < 2`), el receptor cliente `0x143793db0` no exige haber pasado por estado 1: si el primer flag es cero y el timestamp es negativo, ejecuta directamente la rama de éxito. Por eso un servidor local puede responder al primer hello con el ACK de 29 bytes del resumen.

Con cookie cero:

- Los dos valores entregados al virtual `+0x328` son `0` y `0`.
- En una cookie arbitraria, esos valores se calculan como `uint16LE(cookie[0..1]) & 0x3fff` y `uint16LE(cookie[2..3]) & 0x3fff`, en ese orden.
- El receptor del ACK entrega esos dos valores al virtual `+0x328` de `UIpConnection`, cuya vtable comienza en `0x1453ebfe0`; `0x1453ec308` contiene `0x14374f6a0`.
- `0x14374f6a0(inSequence, outSequence)` guarda `outSequence` en `connection+0x1300`, copia `outSequence&0x3fff` al campo de paquete saliente `connection+0x1a82` y `outSequence&0x3ff` a la base fiable `connection+0x1350`.
- `0x143749460` escribe el campo de paquete desde `connection+0x1a82`, incrementa ese campo y `connection+0x1300` después del envío (`analysis-packet-framing/final-validation/143749460.c:177-197,239`).
- Por tanto, el cliente toma `inSequence=cookie[0..2]&0x3fff` y `outSequence=cookie[2..4]&0x3fff`. El servidor local aplica la orientación inversa: su primer `packetSequence` es `cookie[0..2]&0x3fff`, y su primer `ChSequence` es `(cookie[0..2]&0x3ff)+1` módulo 1024.
- Los siguientes `PacketHeader` deben confirmar el `packetSequence` recibido actual; los reintentos conservan el `ChSequence` del mensaje fiable original.
- La escritura del servidor original no está en el ejecutable cliente; la orientación inversa es la implementación compatible derivada del receptor cliente.

Esta reducción está demostrada estáticamente en el cliente. No se probó dinámicamente contra el juego.

## 7. Mensajes Unreal posteriores

### NMT_Hello (0)

`0x143825750` tiene cuerpo completo y envía:

```text
00 01 <networkVersion:u32> <EncryptionToken:FString>
```

- El segundo byte se inicializa a 1: cliente little-endian.
- La versión la calcula `0x141d4ab00` y se serializa en 32 bits.
- El token se obtiene de `EncryptionToken=` en la URL cuando el cvar de cifrado está activo; en otro caso queda como `FString` vacía.
- Como `force_join` no incorpora esa opción, el payload lógico mínimo termina con el contador `FString` cero: `00 00 00 00`.

La versión no es una constante segura para hardcodear: `0x141d4ab00` la deriva y cachea a partir de la cadena de versión, valores Engine/Game y el override `networkversionoverride`. Un servidor local puede aceptar el valor recibido; si exige otro, `NMT_Upgrade(2)` lleva la versión requerida de 32 bits.

El análisis dirigido posterior de `analysis-network-version` fija la cadena base sin override como `Overprime 1.0.0, NetCL: 0, EngineNetVer: 17, GameNetVer: 0`; su CRC-32 UTF-16LE es `4207f56b`. El cálculo está implementado en `server/src/unreal.rs`.

### NMT_Challenge (3)

`0x14375612a` y `0x14375650a` generan el challenge con `QueryPerformanceCounter`, formatean sus 32 bits bajos como `%08X`, lo guardan en `connection+0x190`, marcan estado 5 y envían:

```text
03 <challenge:FString>
```

El receptor `0x143820afc` lee esa `FString`. El dispatcher `0x143820900` ejecuta `DEC EAX` antes de indexar la tabla, de modo que el índice 2 de la tabla corresponde al ID real 3; esto también confirma los ID 1, 2, 5 y 6 de los demás casos.

### NMT_Login (5)

El emisor está en `0x143821062` y escribe físicamente:

1. ID `5`.
2. `FString` de `this+0x1a0`; `0x143820fce` apunta a ese campo y, antes de enviar, `0x143821016` copia el literal UTF-16 `"0"` si no contiene ya otro valor.
3. `FString` construida desde la URL/opciones.
4. Identificador único mediante `0x14375f8f0`.
5. Otra `FString` de identidad.

El orden y los tipos anteriores están demostrados. No se afirma que el primer campo sea el challenge-response: su contenido inicial demostrado es `"0"`. Tampoco se asignan nombres adicionales a cada subcampo de identidad sin evidencia suficiente. Para una respuesta local mínima no hace falta reproducir la autenticación original: el servidor puede aceptar el Login y avanzar a Welcome.

### NMT_Welcome (1)

El receptor `0x1438211e7` lee **tres `FString` en este orden**:

1. Cadena usada para reconstruir mapa/URL.
2. Cadena de juego; si tiene contenido, se añade como `game=%s`.
3. Cadena conservada con las opciones.

Después `0x1438213b4` envía `NMT_Netspeed(4)` con un entero de 32 bits y `0x143821479` marca `this+0x80=1` para continuar la unión.

Forma lógica mínima:

```text
01 FString(validMap) FString("") FString("")
```

`validMap` sigue indeterminado: el ejecutable no basta para elegir un mapa cargable en el servidor local. Cadenas vacías tienen contador `FString` cero; el nombre ASCII usa la codificación `FString` de archive (contador positivo y bytes con NUL, o representación Unicode si el archive la selecciona).

### NMT_Netspeed (4)

El cliente envía `04 <speed:u32>`. El servidor `0x140e9a6a6` lo lee y lo limita al mínimo `0x708` (1800) y al máximo configurado en el driver. No se encontró una respuesta NMT inmediata obligatoria a Netspeed.

### NMT_EncryptionAck y Upgrade

- La cadena `0x1453ef290` documenta que `EncryptionToken` se inserta en `NMT_Hello` desde la URL y que se carga un componente de cifrado cuando esa opción existe.
- Esa rama no se activa con el `ip:puerto` simple de `force_join`; EncryptionAck no se incluye en la respuesta mínima.
- En caso de versión incompatible, `NMT_Upgrade(2)` transporta un entero de 32 bits; el cliente lo asocia con `ClientOutdated`.

## 8. Secuencia mínima para un servidor local

La secuencia más corta compatible con las ramas cliente reconstruidas es:

1. Escuchar **UDP** en `force_join.port`.
2. Recibir el pre-hello stateless de 29 bytes y responder al origen con el ACK directo de 29 bytes del resumen. Usar secuencias iniciales `0,0` si se usa la cookie cero propuesta.
3. Recibir el paquete regular que contiene `NMT_Hello(0)`. Leer versión y token; para el endpoint simple el token está vacío.
4. Responder `NMT_Challenge(3)` con una `FString` de ocho dígitos hexadecimales. `00000000` es una elección local válida para el formato; el servidor original usa QPC.
5. Recibir `NMT_Login(5)` y aceptarlo en la implementación local.
6. Responder `NMT_Welcome(1)` con mapa válido y, como mínimo lógico, cadenas game/options vacías.
7. Recibir `NMT_Netspeed(4)` y la unión que el cliente tiene armada tras Welcome.

La variante fiel sustituye los pasos 2–4 por challenge stateless, respuesta del cliente y ACK stateless antes de `NMT_Hello`.

Estos pasos no constituyen todavía un servidor listo para enchufar: los NMT deben ir dentro del `PacketHeader` y bunch fiable de control correspondientes. El contenido lógico y el orden sí están reconstruidos; el framing UDP completo de esos mensajes y el mapa cargable quedan pendientes.

## 9. Handshake custom AOPConnectionChecker

Existe un protocolo Overprime adicional, localizado y delimitado:

- `0x141555360`: envía `NMT_Hello(0)` con la `FString` `OPConnectionCheckerSendingHello.` en el campo de token.
- `0x141547f80`: reconoce ese token y también procesa Netspeed y el mensaje custom `0x1c`.
- `0x141555080`: envía `OPControlMsg` como ID `0x1c` más una `FString`.
- `0x1415487a0`: reconoce `ReceivedHelloMessage.`, `StartGame.` y `StartGameFailed.` y cambia los estados/temporizadores del checker.
- Reflexión: `AOPConnectionChecker`, `ConnectToCheckerHost`, `SendInitialhelloToHost`, `TryInitialHandShake`, `CheckerNetConnection` y `DedicatedServerURL`.

Este intercambio pertenece al objeto de pre-conexión/checker que termina desencadenando el inicio mediante StartGame. No se encontró evidencia de que sea una respuesta adicional obligatoria después de que `force_join` ya haya ejecutado `ClientTravelInternal`; el handshake posterior demostrado es el stateless más los NMT anteriores.

## 10. Indeterminado

- Nombre de mapa y valores game/options válidos para un servidor local.
- `PacketHeader`, bunch, ACK y flags exactos de los datagramas NMT posteriores al pre-handshake.
- Posible override externo de `networkVersion`; la versión base sin override quedó calculada como `4207f56b` en `analysis-network-version`.
- Negociación EncryptionAck cuando se habilita explícitamente cifrado/token.
- Valor externo efectivo de `net.MagicHeader`; los hex suponen su default binario vacío.
- Puerto local efímero y política completa de reintentos bajo pérdida real.
- Validación dinámica: no se ejecutó el juego ni se transmitió ningún paquete.

## 11. Artefactos y verificación

Síntesis:

- `address-map.tsv`: funciones, vtables, imports y evidencia asociada.
- `stateless-wire-format.tsv`: offsets y valores bit a bit.
- `stateless-packets.tsv`: hello inicial y ACK directo renderizados por un writer LSB-first ejecutado dentro de Ghidra.
- `handshake-sequence.tsv`: secuencia fiel, reducida, NMT y checker custom.
- `control-message-schema.tsv`: ID, dirección, campos y límites.
- `verification.tsv` y `manifest.tsv`: comprobaciones finales e inventario con hashes.

La evidencia sin procesar incluye `handshake-strings-complete.tsv`, `socket-import-calls.tsv`, las tablas de saltos `client-control-jump-table.tsv`, `server-control-jump-table.tsv` y `pending-control-direct-table.tsv`, desensamblados dirigidos y directorios `decompiled-*/`.

Los decompiladores grandes que quedaron sin progreso se cancelaron; las conclusiones usadas en el informe se apoyan en funciones con estado `ok`, instrucciones concretas y tablas de saltos. No se utilizó autoanálisis general para sustituirlos.
