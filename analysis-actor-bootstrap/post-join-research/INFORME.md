# Investigación posterior a Join: NACK del plan y cierre del cliente

## Resultado

El cliente **no confirma el datagrama que contiene el plan inicial** y cierra activamente el canal de Control 16 ms después de enviar `Join`. En `peer56901`, el plan sale como paquete 3038; el último datagrama del cliente contiene `ack=3039`, `history=0x3d`, cuyo bit correspondiente a 3038 es cero. Por tanto, los paquetes de 9/18 bytes no son ACK de ActorChannels ni evidencia de aceptación parcial del plan.

El patrón se repite en las 32 sesiones con plan del log: 32 cierres de Control con `close_reason=0`, cero bunches Actor entrantes y 31 datagramas posteriores al cierre que marcan explícitamente el plan como no recibido/aceptado. El peer restante, 55999, no envió ese datagrama posterior antes de terminar el log.

No hay un timeout esperando otra respuesta: el cliente inicia el cierre casi inmediatamente. La repetición sistemática y el NACK señalan procesamiento/contenido inválido del datagrama; una pérdida UDP sistemática e idéntica en loopback es una alternativa sin apoyo, aunque la captura del emisor no puede excluir físicamente pérdida antes del socket cliente.

No quedó determinado un primer bunch/campo binario discrepante. Los siete bunches consumen exactamente sus bits y sus formatos coinciden con las rutas Ghidra revisadas. El primer fallo runtime posible sigue siendo la resolución/spawn de PC en el bunch 0; una apertura fallida también puede invalidar los updates posteriores. No hay un fix mínimo validado. La siguiente función concreta queda indicada en la sección 7.

## 1. Fuentes y alcance

- Log: tarea `bash-nmnpt4n4`, sesiones reales posteriores a Login.
- Capturas: `captures/game-udp/*-{received,sent}.bin`.
- Decodificación completa de `peer56901`: `session-peer56901.tsv` (49 filas: stateless, received, sent, plan, cierre y keepalives; incluye hex crudo).
- Censo de todos los planes: `repetitions.tsv`.
- Sondas temporales Rust en `server/target`, compiladas contra `server/src/unreal.rs`; fueron eliminadas después de generar los TSV.
- Ghidra: `OverprimeQuick`, `-noanalysis -readOnly`; decompilaciones nuevas en los directorios `decompiled-*` de esta carpeta.

No se lanzó cliente/UI, no se descargó contenido, no se modificó Rust de producción ni `analysis-actor-bootstrap/INFORME.md`. HadServerRevisionCheck y región no forman parte de esta investigación.

## 2. Sesión completa `peer56901`

Los detalles bit a bit, paths y payloads están en `session-peer56901.tsv`. Resumen temporal:

| Captura | Dirección | Bytes | Decodificación |
|---|---|---:|---|
| 6 | C→S / S→C | 29 / 29 | stateless inicial y respuesta con cookie/timestamp |
| 7 | C→S / S→C | 29 / 29 | cookie devuelta y challenge/ACK stateless |
| 8 | C→S | 27 | paquete 15675; Control open, fiable 316; `NMT_Hello`, NetworkVersion 1001000, token vacío |
| 8 | S→C | 31 | paquete 3034; Control fiable 987; Challenge `E8C4EBB0` |
| 9 | C→S | 164 | paquete 15676; Control fiable 317; Login, 1176/1176 bits consumidos |
| 9 | S→C | 42 | paquete 3035; Control fiable 988; Welcome `LV_Agolith_P`, 208/208 bits |
| 10 | C→S / S→C | 9 / 9 | ACK de paquete, sin bunches |
| 11 | C→S | 22 | paquete 15678; Control fiable 318; Netspeed 100000 |
| 11 | S→C | 9 | paquete 3037; sin bunches |
| 12 | C→S | 18 | paquete 15679; Control fiable 319; Join |
| 12 | S→C | 635 | paquete 3038; siete bunches Actor; ACK de Join `ack=15679`, history `0x1f` |
| 13 | C→S | 9 | paquete 15680; `ack=3037`, history `0x0f`; sin bunches; no incluye 3038 |
| 13 | S→C | 9 | paquete 3039; ACK de 15680, sin bunches |
| 14 | C→S | 18 | paquete 15681; Control 0, fiable 320, `close=1`, `close_reason=0`, payload vacío; `ack=3037` |
| 14 | S→C | 9 | paquete 3040; ACK del paquete de cierre, sin bunches |
| 15 | C→S | 9 | paquete 15682; `ack=3039`, history `0x3d`; bit de 3038 = **0** |
| 15 | S→C | 9 | paquete 3041; ACK de 15682 |
| 16–220 | S→C | 9 cada uno | keepalives 3042–3069, sin bunches; ningún nuevo datagrama entrante |

Login conserva `first="0"`, URL con `Name` y `OPUserID=25874078`, UniqueNetId `flags=08` con texto de 48 caracteres y `fourth="Null"`.

### Cómo se leyó el historial ACK

`0x14373f2f0` desplaza el historial e inserta el resultado del paquete actual en bit 0 (`analysis-packet-framing/INFORME.md:32-48`). Por tanto, el bit 0 corresponde al propio `ackSequence`; el bit 1, al paquete anterior.

El último datagrama entrante decodifica:

```text
3039:1  3038:0  3037:1  3036:1  3035:1  3034:1
         ^ plan inicial sin ACK
```

El datagrama 14 de cierre todavía tiene `ack=3037`. El datagrama 15 sí alcanza a anunciar 3039, pero deja 3038 como hueco negativo. No existe otro ACK posterior que lo repare.

`0x143752e00` llama al final a `0x14373f2f0(..., received=1)` sólo si su estado de procesamiento queda limpio; en caso contrario usa `received=0` (`analysis-packet-framing/decompiled-datagram-boundaries/143752e00.c:1174-1188`). Por ello el bit cero es relevante para el procesamiento del paquete completo y no identifica por sí solo cuál de los siete bunches falló.

## 3. Plan saliente decodificado

| # | Canal | Apertura/fiabilidad | Exports | Bits payload | Contenido |
|---:|---:|---|---|---:|---|
| 0 | 1 | open=1, reliable=1, ChSequence=1 | sí | 1453 | PC dinámico GUID 4; nivel 5; clase 15 |
| 1 | 2 | open=1, reliable=1, ChSequence=1 | sí | 781 | GameState dinámico GUID 2; nivel 5; clase 11 |
| 2 | 3 | open=1, reliable=1, ChSequence=1 | sí | 841 | WorldSettings estático GUID 3 |
| 3 | 4 | open=1, reliable=1, ChSequence=1 | sí | 669 | PlayerState dinámico GUID 6; nivel 5; clase 19 |
| 4 | 4 | update no fiable | no | 35 | `PS.Owner=PC4`, RepLayout comando 35 |
| 5 | 4 | update no fiable | no | 507 | `PlayerId=256` comando 44 + UniqueId comando 47 |
| 6 | 1 | update no fiable | no | 35 | `PC.PlayerState=PS6`, RepLayout comando 38 |

Las cuatro aperturas usan `ChType` literal `Actor`, número 0, `close=0`, `partial=0`, `hasMustBeMappedGUIDs=0` y cuatro flags de transformación a cero. Los tres updates no llevan `ChSequence` ni `ChType`, como exige el envelope ordinario.

Mappings:

```text
PC actor 4 / canal 1
  clase /Game/InGame/Core/PlayerController/OP_PlayerControllerBP.OP_PlayerControllerBP_C
  clase GUID 15, paquete GUID 17

GameState actor 2 / canal 2
  clase /Game/InGame/Core/GameMode/OP_GameStateBP_NewAgora.OP_GameStateBP_NewAgora_C
  clase GUID 11, paquete GUID 13

WorldSettings actor 3 / canal 3
  /Game/Maps/Agolith/LV_Agolith_P.LV_Agolith_P:PersistentLevel.WorldSettings
  nivel 5, mundo 7, paquete 9

PlayerState actor 6 / canal 4
  clase /Game/InGame/Core/GameMode/OP_PlayerStateBP.OP_PlayerStateBP_C
  clase GUID 19, paquete GUID 21
```

`PlayerId` vale `00010000` (256). UniqueId replica el mismo `flags=08` y FString de 48 caracteres recibido en Login; no contiene array count, longitud exterior ni bit de presencia adicional.

### Canales abiertos y cerrados por el cliente

El cliente sólo abre Control 0 en Hello. Después envía Netspeed/Join y finalmente cierra ese mismo Control 0 con secuencia fiable 320. No abre ningún ActorChannel ni envía bunches en canales 1–4. Los cuatro canales Actor de la tabla son aperturas del servidor cuya aceptación no queda confirmada por ACK del paquete 3038.

## 4. Repeticiones

`repetitions.tsv` contiene las 32 sesiones y los nombres de captura que permiten auditar cada fila. Resultado agregado:

```text
planes=32
close_reason_0=32
final_plan_bit_0=31
actor_bunches_received=0 en 32/32
connected_decode_errors=0 en 32/32
```

`peer55999` tiene plan y cierre, pero no datagrama entrante posterior que permita evaluar `final_plan_bit`. Los PlayerIds 256–287 no alteran el resultado; por tanto, no es una anomalía de un ID concreto.

## 5. Comparación con Ghidra

### Envelope, exports y MaxPacket

- `0x143756670` y `0x143752e00`: open/close, dormant, reliable, canal packed, exports, must-map, partial, ChSequence, ChType y longitud aparecen en el orden usado.
- `0x14358b7f0 -> 0x1437749f0`: en la rama RepLayout, `hasExports=1` consume bit inicial 0, `u32 count` y referencias recursivas antes de la apertura. El `u16 + GUID[]` de `0x143589f60` pertenece a must-map, aquí ausente.
- `0x14376b100`: flags 1 codifican outer recursivo + FString path; checksum sólo aparece con flag 4. Los exports del plan siguen ese formato.
- `0x140e96f50`, `0x14374e9a0` y PendingNetGame: MaxPacket se limita/pasa como `0x400`; 635 bytes no excede 1024. El tamaño no explica el NACK.
- Los ChSequence fiables explícitos de Hello/Login/Welcome confirman que esta conexión usa la rama con secuencias serializadas.

### Spawn y mappings

`0x143779cb0` lee ActorGUID, nivel, clase y cuatro transformaciones en el orden implementado. GUID par crea actor; GUID impar resuelve actor existente. Un payload sin propiedades después del spawn está permitido por el receiver.

Las decompilaciones nuevas `decompiled-netguid-path-registration/` y `decompiled-object-resolution/` siguen la resolución por `0x143774dc0`, `0x1437695c0`, `0x141f7e2b0` y `0x141f7d980`. Los paquetes con outer cero pueden cargarse; nivel/clase se resuelven mediante outer + path. No aparece una regla de formato que rechace los paths del plan. La existencia runtime del objeto y el resultado de `SpawnActor` no pueden probarse desde la captura del emisor.

### RepLayout

- `P=1` no exige un wrapper RPC alrededor del stream: `0x1435b4b80 -> 0x1438dae80 -> 0x1438dbd50` consume propiedades antes del bucle de comandos RPC.
- `0x1438ddac0` devuelve verdadero cuando cambia el número de bits de propiedades; `P=1` también es válido en updates consecutivos.
- Owner 35, PC.PlayerState 38, PlayerId 44 y UniqueId 47 conservan los comandos reconstruidos previamente. ObjectProperty usa sólo packed(NetGUID) cuando ya está mapeado.
- `0x14376fc80` acepta la forma textual `flags=08`; el orden 44→47 y el terminador cero consumen exactamente el payload.

Estas comprobaciones descartan una discrepancia estructural conocida, pero no prueban que los handles/layouts runtime coincidan con los metadatos estáticos ni que los objetos referenciados se hayan creado.

### ClientHello

La ausencia de ClientHello no localiza por sí sola el último bunch. El llamador normal encontrado es:

```text
0x14168c060  tick/temporizador
  -> obtiene el PC local cuando vence el campo +0x1a4
  -> 0x1417652e0
       -> 0x1415ccb00 (guarda especial; normalmente devuelve 0)
       -> 0x141772d70 (construye/emite ClientHello si sus guards lo permiten)
```

Evidencias: `decompiled-client-hello-entry/14168c060.c`, `decompiled-client-hello-callers/`, `decompiled-spawn-and-client-hello-guard/1415ccb00.c` y los TSV `client-hello-origin-*`. No hay referencia de vtable directa a `0x1417652e0`; el llamador directo normal es el tick anterior. Como el cierre ocurre a los 16 ms, no puede inferirse que `PC.PlayerState` se procesó y falló únicamente porque ClientHello no llegó.

## 6. Hechos e hipótesis

### Hechos

1. El plan 3038 no recibe ACK; el historial final lo marca con bit cero.
2. El cliente cierra Control 0 activamente, `close_reason=0`, 16 ms después de Join.
3. Ningún ActorChannel entrante, ClientHello o ClientSyncID aparece en las 32 sesiones.
4. El resultado es independiente de PlayerId 256–287.
5. Los siete bunches decodifican sin error de framing ni bits sobrantes.
6. Las rutas Ghidra revisadas no revelan un campo binario necesariamente inválido.
7. El servidor sigue enviando keepalives; sus expiraciones posteriores son consecuencia del silencio del cliente, no la causa del primer cierre.

### Hipótesis acotadas

1. **Rechazo de contenido/procesamiento:** es la explicación mejor sostenida por NACK + cierre inmediato + 31 repeticiones exactas. El log no captura el socket receptor, así que no distingue físicamente pérdida de descarte tras leer.
2. **Primer fallo posible:** bunch 0, resolución de nivel/clase o spawn de PC en `0x143779cb0`. Si no instala PC/canal 1, los updates posteriores no pueden completar el flujo. También puede fallar una apertura posterior o un RepLayout; el ACK se decide tras procesar el paquete completo.
3. **Owner posterior al spawn:** puede ser una diferencia temporal respecto a la creación nativa, que pasa Owner en los parámetros de spawn, pero las decompilaciones revisadas no demuestran que cause este NACK. Mover Owner al open sería una prueba experimental, no un fix validado.
4. **PlayerId/UniqueId:** su serialización es consistente con Ghidra; no hay evidencia para señalarlos como primer fallo.
5. **Falta de RPC/propiedades iniciales:** podría impedir avance posterior, pero no explica por sí sola el NACK del datagrama sin recorrer antes una rama de error.

`close_reason=0` se conserva como valor de wire; no se le asigna una causa de alto nivel no demostrada.

## 7. Siguiente función Ghidra concreta

Revisar **`0x14358b030`**, en particular las ramas `0x14358b54b`, `0x14358b777` y `0x14358b74a`, junto con el out-param que `0x14358b7f0` devuelve a `cStack_3b0/cVar30` en `0x143752e00`.

Pregunta concreta a cerrar:

```text
¿Un actor nulo/canal roto en ActorChannel+0x290 basta para received=0,
o el NACK exige además Archive error / ordenación de bunch fallida?
```

Ese resultado separa dos familias sin ejecutar cliente:

- Si actor nulo/canal roto propaga `received=0`, continuar por `0x143779cb0 -> 0x1436ebd60 -> 0x1436eb180` y el primer spawn runtime.
- Si el NACK exige error de reader, continuar por `0x1438dc110` y el consumo de las hojas RepLayout; exports/spawn con actor nulo quedarían como causa menos directa.

La decompilación base ya existe en `player-link-research/bunch-envelope/decompiled-receiver/14358b030.c`; falta cerrar esa propagación de estado y sus condiciones runtime, no volver a decodificar el envelope.

## 8. Verificación y limpieza

- Sonda de sesión: decodificó 49 archivos received/sent de `peer56901`; stateless, Oodle bit0, PacketHeader, bunches, Control, exports, spawns y propiedades. Todos los paquetes conectados consumen correctamente.
- Sonda de censo: 32 planes, 32 cierres, 31 NACK posteriores, cero ActorChannels entrantes y cero errores de decoder.
- Ghidra: 10 decompilaciones nuevas, 10 `ok`; consultar cada `decompiled-*/summary.tsv`. Escaneos de llamadas/referencias guardados en TSV.
- Dos intentos Ghidra encontraron proyectos bloqueados por otros trabajos; se repitió sólo el trabajo necesario cuando `OverprimeQuick` quedó disponible. No se alteraron proyectos Ghidra (`-readOnly`).
- Sondas y artefactos `target/post_join_*`, `target/pe_ptr_probe*` eliminados tras generar la evidencia.
- No se ejecutaron pruebas Cargo porque no cambió código de producción; la verificación fue la decodificación de capturas y el análisis nativo dirigido.
