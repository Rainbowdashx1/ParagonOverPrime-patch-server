# Protocolo `OPConnectionChecker` de Paragon: The Overprime

## Resultado ejecutivo

La secuencia de éxito exigida por el cliente es:

```text
C -> S  NMT_Hello (0)
        endian=1, networkVersion:u32,
        token FString = "OPConnectionCheckerSendingHello."

S -> C  Control custom, ID 28 (0x1c)
        FString = "ReceivedHelloMessage."

C -> S  Control custom, ID 28 (0x1c)
        FString = "OPControlMsg:PID:" + pid_en_minusculas

S -> C  Control custom, ID 28 (0x1c)
        FString = "StartGame."

C -> S  NMT_Hello normal (0), ya en la ruta UPendingNetGame/UIpConnection
        endian=1, networkVersion:u32, EncryptionToken:FString
```

La primera respuesta de éxito es, por tanto, **`0x1c + FString("ReceivedHelloMessage.")`**. El mensaje que autoriza la transición posterior es **`0x1c + FString("StartGame.")`**. Ambos receptores comparan el `FString` completo por igualdad. El prefijo `OPControlMsg:` pertenece al mensaje cliente `PID`, mientras que los valores aceptados en las dos respuestas servidor son exactamente los textos indicados en la secuencia.

`PID` es un **`FString` dinámico**, no un entero serializado como campo independiente. El cliente copia una cadena, la convierte a minúsculas y la interpola en `PID:{0}`; después antepone `OPControlMsg:` mediante el formato `{0}{1}`.

## 1. Alcance y método

Se examinó `ParagonClient-Win64-Shipping.exe` desde `ghidra/quick-project/OverprimeQuick.gpr` con Ghidra 12.2, `-noanalysis -readOnly`, referencias RIP/directas, punteros de tablas, rangos `.pdata` y decompilaciones dirigidas. Las cadenas reflejadas localizadas incluyen `TryInitialHandShake`, `bSucceedHandshake`, `bSentHandshake`, `bReceivedHello`, `CheckerNetConnection`, los dos timeouts y `DedicatedServerURL`; ver `checker-reflection.tsv`.

La verificación final contiene 11 decompilaciones con estado `ok` en `decompiled-final/summary.tsv`. El Hello decodificado en las dos capturas se usa como punto de partida ya demostrado; este informe sólo reconstruye el protocolo de control posterior.

## 2. Receptor del Hello checker y ausencia de un writer servidor local

- `0x141555360` es el writer cliente del Hello checker. Escribe ID `0`, endian `1`, llama a `0x141d4ab00(1)` para la versión y serializa el token global (`decompiled-final/141555360.c:80-129`). Al entrar, pone a `1` el byte `actor+0x244` (`:54-56`).
- `0x141547f80` reconoce ID `0`, lee endian, versión de 32 bits y `FString`, y compara el token con `OPConnectionCheckerSendingHello.` (`decompiled-flow/141547f80.c`). También reconoce Netspeed e ID `0x1c`.
- El desensamblado dirigido demuestra que las copias locales de `StartGame.` en `0x1415482be..0x141548309` y de `ReceivedHelloMessage.` en `0x14154865d..0x1415486a8` se liberan sin pasar por una serialización o envío (`checker-control-disassembly.tsv:202-230` y `:457-483`).
- El escaneo de todas las referencias a los cinco globales de texto no revela otro writer servidor en este ejecutable (`control-global-references.tsv`).

Por ello, las respuestas siguientes se fijan mediante el **receptor que determina éxito o fracaso en el cliente**. El writer del servidor original y sus decisiones de framing no están presentes en las funciones examinadas del binario cliente.

## 3. Primera respuesta: `ReceivedHelloMessage.`

El receptor `0x1415487a0`:

1. exige `param_3 == 0x1c` (`decompiled-final/1415487a0.c:53-55`);
2. deserializa un único `FString` (`:56-59`);
3. lo compara con el global inicializado como `ReceivedHelloMessage.` (`:60-76`; literal en `format-literals.tsv`);
4. en igualdad, escribe `1` en `param_1+0x26`. Como `param_1 = actor+0x220`, el estado concreto es **`actor+0x246 = 1`** (`:29-30`, `:152`);
5. cancela el timer en `actor+0x230` (`:153-164`), construye y envía el mensaje `PID`, cancela `actor+0x248` y ejecuta `0x14155ac60` (`:165-201`).

El callback de timeout `0x141527140` comprueba ese mismo `actor+0x246` antes de desechar la conexión (`decompiled-callbacks/141527140.c:33-34`). Esto demuestra que esa rama es la que hace exitoso el handshake.

Los literales reflejados `bSucceedHandshake` y `bSentHandshake` están en `0x144d1dc00` y `0x144d1dc18`. El análisis usa los offsets concretos `+0x246` y `+0x244`, porque la correspondencia nombre-offset de los metadatos no se resolvió de forma independiente. La semántica de esos bytes sí queda fijada por sus escritores y lectores.

Un texto distinto en ID `0x1c` recorre las comparaciones de `StartGame.` y `StartGameFailed.` y termina en `0x141529480(actor,0)` (`decompiled-final/1415487a0.c:76-112`).

## 4. Mensaje cliente `PID`

Al aceptar `ReceivedHelloMessage.`, el cliente ejecuta:

```text
obj = FUN_14153d080(actor)
pid = ToLowerFString(*(obj+0x28)+0x30)
tmp = Format("PID:{0}", pid)
SendOPControl(Format("{0}{1}", "OPControlMsg:", tmp))
```

Evidencia:

- Lectura y conversión: `decompiled-final/1415487a0.c:165-173` y `decompiled-final/141c56030.c:13-27`. La conversión suma `0x20` a las letras ASCII `A`..`Z`.
- Formatos exactos: `PID:{0}` en `0x144b82aa0` y `{0}{1}` en `0x144b77bf8` (`format-literals.tsv`). No se añade espacio entre ambos fragmentos.
- Writer: `decompiled-final/141555080.c:34-75` construye el texto; `:104-119` escribe **ID `0x1c` más un único `FString`**.
- Envío fiable: la llamada virtual `+0x2c8` recibe el argumento final `1`; después se hace flush mediante `+0x2c0` (`:118-123`).

El valor, longitud y significado semántico del contenido de `pid` no quedaron determinados. En concreto, el código de red no convierte un PID numérico a `uint32`: serializa todo el texto como `FString`.

## 5. `StartGame.` y llegada al Hello normal

Tras el mensaje `PID`, la respuesta de éxito que procesa el mismo receptor es:

```text
ID 0x1c
FString "StartGame."
```

La comparación está en `decompiled-final/1415487a0.c:77-92`. En igualdad, el cliente:

- pone a cero `actor+0x229` y cancela el timer `actor+0x248` (`:135-147`);
- llama a `0x14155be30` (`:148`), que puede esperar el float de configuración `float_init_controlmessagebeforedestroywaitingtime` antes de ejecutar `0x14155bda0`;
- `0x14155bda0` copia el `FString` almacenado en **`actor+0x288`**, la propiedad `DedicatedServerURL`, y llama a `0x14175bfb0` (`decompiled-final/14155bda0.c:20-21`);
- `0x14175bfb0` registra la continuación `0x1417591c0` (`decompiled-final/14175bfb0.c:118-173`), que despacha el viaje mediante `0x14386a010`.

El campo de red de `StartGame.` es únicamente el `FString` indicado. La URL se toma del estado local del actor, no de un campo adicional de este mensaje.

En la ruta normal, `0x143825750` escribe otro `NMT_Hello`, asociado a la conexión de `UPendingNetGame`:

```text
uint8  0
uint8  1
uint32 FUN_141d4ab00(1)
FString EncryptionToken obtenido de la URL
```

Ver `decompiled-final/143825750.c:26-33` y `:59-94`. Este writer no utiliza el token del checker. Para la ruta implementada con `force_join`, `0x14155c1b0` copia en `actor+0x288` el endpoint construido como `force_join.ip + ":" + decimal(force_join.port)` (`analysis-match-start/decompiled-travel/14155c1b0.c:51-53` y `analysis-match-start/INFORME.md:142-154`). Ese endpoint plano no aporta la opción `EncryptionToken=` consultada por el writer, de modo que la ruta actual usa un token vacío. Esto no determina el token de otras rutas de matchmaking que pudieran incorporar opciones a la URL.

La alternativa `StartGameFailed.` ejecuta la rama de limpieza/fracaso de `decompiled-final/1415487a0.c:94-131`.

### Separación entre checker y conexión normal

La continuación posterior confirma dos conexiones lógicas distintas:

- El Hello normal obtiene su conexión desde `Pending+0x30` y su objeto de transporte en `connection+0x88`, no desde `actor+0x260` del checker (`decompiled-final/143825750.c:26-27`).
- `0x14155bda0` solicita el viaje y después llama a `0x141529480(param_1,1)` (`decompiled-final/14155bda0.c:20-24`). La limpieza obtiene la conexión checker `actor+0x260`, su transporte `+0x88` y ejecuta `0x143742340` (`analysis-game-transition/decompiled/141529480.c:39,61-79`).
- `0x143742340` cierra el canal Control de `connection+0x1310`, escribe estado `1` en `connection+0x134`, solicita el flush y limpia campos de conexión (`analysis-game-transition/decompiled-close/143742340.c:25-42`).
- `0x140e964d0` crea una nueva `ServerConnection` en `UIpNetDriver+0x88` y la inicializa con el socket, URL y estado del viaje (`analysis-unreal-handshake/decompiled-transport-config/140e964d0.c:54-75`). La inicialización `0x14374e3e0` prepara su propio `PacketHandler` y registra el componente stateless (`analysis-game-transition/decompiled-connection-init/14374e3e0.c:220-249`).

Por ello, el servidor debe iniciar un nuevo handshake stateless y nuevos contadores para el Hello normal. Una cookie stateless nueva identifica esta transición; reintentos de la misma ACK no deben reiniciar la sesión. Reutilizar el `ChSequence` o el `packetSequence` del checker como estado del nuevo canal es incompatible con esta ruta.

## 6. Canal fiable y `ChSequence`

### Ruta demostrada en el cliente

Los writers de Hello (`0x141555360`) y PID (`0x141555080`) usan la misma ruta:

- conexión almacenada en `actor+0x260`;
- conexión de red obtenida de su campo `+0x88`;
- puntero de canal obtenido de `connection+0x1310`;
- `FOutBunch` y llamada virtual `+0x2c8` con argumento fiable `1`;
- flush de la misma conexión mediante `+0x2c0`.

Así, el `PID` cliente sale por la **misma ruta de Control fiable** que el Hello checker. Para una implementación compatible, las respuestas deben entregarse como mensajes Control de la conexión checker existente; la ruta coherente es el canal Control fiable ya establecido. El receptor `0x1415487a0` sólo recibe ID y archive: no comprueba el índice de canal ni los flags del bunch. Sin el writer servidor no se puede atribuir al servidor original un `open`, `reliable` o `ChSequence` concreto para sus respuestas.

### Inicialización y avance

`0x14374f6a0(inSequence,outSequence)` inicializa dos estados separados (`decompiled-final/14374f6a0.c:26-33`):

```text
incomingBase = inSequence  & 0x3ff
outgoingBase = outSequence & 0x3ff
rellenar connection+0x1330 con incomingBase
rellenar connection+0x1320 con outgoingBase
```

Al emitir un bunch fiable, `0x14358f280` toma la entrada del canal en `connection+0x1320`, **la preincrementa** y copia el resultado a `bunch+0xec` (`decompiled-final/14358f280.c:239-244`). Por tanto:

```text
primer ChSequence saliente = ((outgoingBase + 1) mod 0x400)
```

En las dos capturas, si el Hello es el primer envío tras esa inicialización, `494` y `873` corresponden a contadores previos `493` y `872`. Son resultados de ejecuciones distintas. Las tablas de entrada y salida son independientes: el servidor toma su respuesta de **su propio contador de salida**, no del `ChSequence` entrante del cliente.

El receptor del ACK stateless `0x143793db0` sí fija el origen: invoca el virtual `+0x328` de `UIpConnection` con `inSequence = uint16LE(cookie[0..2]) & 0x3fff` y `outSequence = uint16LE(cookie[2..4]) & 0x3fff` (`analysis-unreal-handshake/decompiled-stateless-vtable/143793db0.c:69-89`). La base de esa vtable es `0x1453ebfe0`, por lo que su slot `+0x328` en `0x1453ec308` contiene `0x14374f6a0` (`analysis-game-transition/vtable-bases.tsv` y `connection-references.tsv`). No debe usarse la base `0x1453eb658`, que corresponde a otra clase y desplaza los slots.

`0x14374f6a0` guarda `outSequence` en `connection+0x1300`, inicializa `outSequence-1` como último paquete confirmado y guarda `outSequence&0x3ff` como base del contador fiable. El emisor incrementa `connection+0x1300` al cerrar el envío (`analysis-game-transition/outgoing-sequence-accesses.tsv:100-103`). Así, el primer paquete saliente usa `outSequence`, y el primer bunch fiable usa `(outSequence+1)&0x3ff`. El servidor aplica la orientación inversa para sus envíos: `cookie[0..2]` para su `packetSequence` y `ChSequence` iniciales, `cookie[2..4]` para recibir los del cliente. Esto fija la inicialización de la implementación local; el writer del servidor original sigue sin estar presente en el ejecutable cliente.

## 7. Vectores binarios de payload Control

Estos vectores contienen exclusivamente:

```text
uint8 NMT_ID
int32 FStringCountLE, positivo para ASCII e incluyendo NUL
bytes ASCII del texto y NUL
```

El serializador `0x141c418e0` usa esta forma para texto ASCII puro (`decompiled-final/141c418e0.c:40-100`). Son payloads lógicos compatibles con el writer de este binario, no datagramas completos ni capturas del servidor original.

### Primera respuesta de éxito

`ReceivedHelloMessage.`: 21 caracteres + NUL, count `22 = 0x16`; 27 bytes / 216 bits:

```text
1c16000000526563656976656448656c6c6f4d6573736167652e00
```

### Mensaje que conduce al Hello normal

`StartGame.`: 10 caracteres + NUL, count `11 = 0x0b`; 16 bytes / 128 bits:

```text
1c0b000000537461727447616d652e00
```

### Alternativa de fracaso demostrada

`StartGameFailed.`: 16 caracteres + NUL, count `17 = 0x11`; 22 bytes / 176 bits:

```text
1c11000000537461727447616d654661696c65642e00
```

Los tres vectores fueron generados dentro de Ghidra por `scripts/ExportCheckerVectors.java` y están tabulados en `control-payload-vectors.tsv`. No se genera un vector binario fijo para `PID`, porque su `FString` es dinámico.

## 8. Timeouts y reintentos demostrados

Sólo se afirman los usos visibles:

- `TryInitialHandShake` (`0x14155dd60`) comprueba el byte de envío `actor+0x244`, compara el contador `actor+0x240` con el límite `actor+0x23c`, lo incrementa y reprograma su callback con el valor `actor+0x238` (`decompiled-flow/14155dd60.c`).
- Tras enviar el Hello, `0x141555360` programa `0x141527140` con el valor `actor+0x250`; ese callback comprueba el éxito `actor+0x246`.
- La transición de `StartGame.` usa el float `float_init_controlmessagebeforedestroywaitingtime`: si es mayor que cero espera; en otro caso entra directamente en `0x14155bda0` (`decompiled-initial/14155be30.c`).

No se determinaron los valores numéricos predeterminados de esos intervalos, límites o contadores.

## 9. Puntos indeterminados

1. Writer y framing de las respuestas del servidor original; los vectores anteriores son la forma ASCII exigida/compatible con el receptor y writer cliente.
2. El origen de `inSequence`/`outSequence` en el cliente está determinado por `0x143793db0 -> 0x14374f6a0` y la cookie stateless, como se detalla en la sección 6. La orientación del servidor local se deriva de ese contrato; el writer servidor original sigue ausente.
3. Valor y semántica del contenido dinámico `PID`, además de su conversión demostrada a minúsculas.
4. `DedicatedServerURL` está determinado para la ruta `force_join` actual; siguen sin determinarse posibles URLs y tokens de otras rutas de matchmaking no analizadas.
5. Correspondencia completa nombre-offset de `bReceivedHello` y de los demás campos reflejados; el informe usa offsets cuyos accesos sí están demostrados.
6. Valores numéricos de timeouts y límites de reintento.

## 10. Artefactos principales

- `logical-protocol.tsv`: secuencia lógica, dirección y efectos.
- `control-payload-vectors.tsv`: vectores binarios fijos.
- `state-and-sequence.tsv`: estado, canal, contadores y temporización.
- `format-literals.tsv`, `checker-literals.tsv`, `checker-reflection.tsv`: literales y formatos.
- `control-global-references.tsv`, `checker-references.tsv`: referencias dirigidas.
- `checker-control-disassembly.tsv`, `checker-actor-disassembly.tsv`: comprobación de ramas y falsos writers.
- `decompiled-final/`: funciones centrales verificadas; `decompiled-flow/` y `decompiled-callbacks/`: reintentos y timeout.
- `sequence-investigation/`: call sites y bytes de las rutas descartadas para el origen de `outSequence`.
- `logs/`: ejecuciones headless, incluidos los intentos cancelados que delimitan lo indeterminado.
- `verification.tsv`: comprobaciones de los artefactos entregados.
