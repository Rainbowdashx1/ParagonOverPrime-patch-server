# Envelope del bunch ordinario PC→PS

## Resultado

Actualización RepLayout de `PlayerState` en el ActorChannel 1 ya abierto, con PS6 exportado y resuelto:

```text
62 bits, LSB-first: 10c0085806130300
```

El contenido interior es el `ActorContentBlock` ya validado de 35 bits, `cb60620000`. El vector es un bunch completo; no incluye el encabezado de paquete UDP/Unreal exterior.

## Fiabilidad y flags

`FOutBunch` construido por `ReplicateActor` empieza con flags cero cuando el canal no está abriendo (`decompiled-sender/14356e6c0.c:11-29`). La rama de apertura de `ReplicateActor` activa fiabilidad; una actualización posterior ordinaria no pasa por esa rama (`decompiled-sender/14358db20.c:213-217,248-257`). `SendBunch` sólo incrementa y guarda `OutReliable[channel]` cuando el bunch tiene el flag fiable (`decompiled-sender/14358f280.c:233-244`).

Para este plan sintético:

| Campo | Valor |
|---|---:|
| `openOrClosePresent` | 0 |
| `open`, `close`, `closeReason` | ausentes |
| `dormant` | 0 |
| `reliable` | 0 |
| `channelIndex` | `packed(1)=0x02` |
| `hasExports` | 0 |
| `hasMustBeMappedGUIDs` | 0 |
| `partial` | 0 |
| `ChSequence` | ausente |
| `partialInitial`, `partialFinal` | ausentes |
| `ChType/FName Actor` | ausente |
| `payloadBitLength` | `SerializeInt(35,8192)`, 13 bits |
| payload | 35 bits |

El writer `0x143756670` escribe primero un único bit que indica si hay open o close. Al ser cero no escribe bits open/close individuales. Después escribe dormant, reliable, índice packed, exports, GUIDs pendientes y partial. `ChSequence` sólo se serializa en la rama fiable; `ChType` se escribe cuando `open || reliable` (`decompiled-sender/143756670.c:27-58`). Por eso esta actualización no contiene `FName Actor`.

La apertura fiable anterior de PC consumió `ChSequence=1`. Este bunch unreliable no consume secuencia. Si el plan decidiera enviar después otro bunch fiable por canal 1, su valor sería **2**, pero ese campo no pertenece a este vector.

El receptor reproduce las mismas condiciones: open/close condicionales, flags, canal, secuencia condicionada por fiabilidad, `ChType` condicionado por open/fiabilidad y longitud acotada por `MaxPacket*8` (`decompiled-receiver/143752e00.c:145-250,635-750,786-799`). Con el actor ya instalado, `0x1435867d0` omite la apertura y entra en el bucle de contenido (`decompiled-receiver/1435867d0.c:64-70,174-239`).

## Formato bit a bit

Todos los campos son consecutivos, LSB-first, sin alineación antes del payload:

```text
 1 bit      openOrClosePresent = 0
 1 bit      dormant            = 0
 1 bit      reliable           = 0
 8 bits     packed(channel 1)  = 0x02
 1 bit      hasExports         = 0
 1 bit      hasMustBeMappedGUIDs = 0
 1 bit      partial            = 0
13 bits     SerializeInt(35, 1024*8)
35 bits     cb60620000
```

No hay bits de secuencia, ChType, exports, GUIDs pendientes ni flags de fragmentación. Encabezado: **27 bits**. Bunch total: **62 bits**. Los dos bits sobrantes del último byte son padding cero.

Desglose: `playerstate-property-bunch-envelope.tsv`. Vector: `playerstate-property-bunch-vector.tsv`.

## Orden para evitar PS unresolved

`hasExports=0` es válido bajo la condición explícita de que el cliente ya procesó la apertura de PS6. Escribir primero el open en el servidor no basta por sí solo frente a pérdida o reordenación entre canales.

Dos órdenes quedan respaldados por el receptor:

1. Enviar el open fiable de PS por canal 4 antes que este bunch de propiedad por canal 1 **en el mismo datagrama**. El receptor despacha cada bunch antes de continuar con el siguiente, por lo que PS6 queda instalado antes de leer la referencia.
2. Si el contenido PC se envía en un datagrama posterior, esperar la confirmación de la apertura fiable de PS antes de emitirlo. Después se usa este vector sin exports adicionales.

Hacer fiable el bunch PC no sustituye esa condición: la secuencia fiable ordena dentro de cada canal, no entre los canales 1 y 4. Si PS todavía no estuviera resuelto, habría que retrasar el contenido o reevaluar exports; este vector no declara ese estado.

## Verificación

`scripts/BuildPlayerStatePropertyBunchVector.java` lee `playerstate-property-vectors.tsv`, valida de nuevo `P=1`, `A=1`, `N=25`, comando 38, GUID 6 y terminador cero, construye el envelope y decodifica los 62 bits. Comprueba canal 1, todos los flags, longitud 35, ausencia de campos condicionales, payload idéntico y consumo exacto.

Resultado en `playerstate-property-bunch-validation.tsv`: `roundtrip_and_exact_consumption=true`. Las decompilaciones nuevas tienen estado `ok` en `decompiled-sender/summary.tsv` y `decompiled-receiver/summary.tsv`. Todo se ejecutó con Ghidra `-noanalysis -readOnly`; no se modificó Rust ni el informe principal.
