# Causa del NACK: despacho de bunch y relación con spawn

## Resultado

El bit de ACK a cero admite dos mecanismos nativos distintos:

1. **NACK explícito:** `0x143752e00` termina con estado `R12B!=0` y ejecuta `0x14373f2f0(..., received=0)` en `0x1437548d2..0x1437548d5`.
2. **Cierre antes de actualizar ACK:** varias ramas fatales salen por `0x1437549f8 -> 0x143754a50` sin ejecutar ni `received=0` ni `received=1`. Una actualización posterior del historial deja ese paquete como hueco.

El out-param de `0x14358b030` selecciona el primer mecanismo mediante esta cadena demostrada en instrucciones:

```text
0x14375477b  byte [RSP+0x38] = 0
0x14375476b  R8 = RSP+0x38
0x14375478d  call 0x14358b7f0
0x14358b804  R14 = R8
0x14358b925  R8 = R14
0x14358b92e  call 0x14358b030
0x14358b54b  byte [R11] = 1       // primera escritura
0x14358b777  byte [R11] = 1       // segunda escritura
0x143754792  cmp byte [RSP+0x38],0
0x1437547a5  cmovnz R12D,1
0x1437548c9  test R12B,R12B
0x1437548d2  R8D=0; call 0x14373f2f0  // received=0
```

**Actor nulo o canal roto no basta para ninguno de los dos mecanismos.** La apertura fija `channel+0x30 bit0` antes de invocar ActorChannel. Spawn nulo no borra ese bit. El flag roto `0x20` hace que el wrapper ignore el contenido posterior, pero tampoco escribe el out-param.

**Un error de reader en `0x14358b74a` tampoco basta:** ese bloque llama a `0x141d79f60` y retorna sin escribir el byte apuntado por R11. RepLayout no queda como causa directa de `received=0` por esta ruta.

No se demostró una condición runtime fallida ni un campo que deba corregirse. El siguiente checkpoint queda reducido a **`0x14358b85b`**, inmediatamente después de procesar exports, por la razón de la sección 5. No hay fix ni vector de corrección validado.

## 1. Semántica exacta de las tres ramas de `0x14358b030`

Evidencia principal: `received-bunch-impl.instructions.tsv`, `received-bunch-wrapper.instructions.tsv`, `received-packet-caller.instructions.tsv` y `received-packet-final.instructions.tsv`. Tabla resumida: `nack-paths.tsv`.

### `0x14358b54b`

Escribe `*out=1`. Todas las entradas a este bloque están dentro del procesamiento de `partial` (`bVar11 & 0x10`): fragmento inicial ausente, secuencia de fragmentos incoherente o reconstrucción incompatible. Los siete bunches del plan tienen `partial=0`; esta escritura es inalcanzable para ellos.

### `0x14358b777`

Escribe `*out=1` cuando el bunch no es fiable y no se cumple:

```text
bVar17 || (channel->flags & 0x1001) != 0
```

Para una apertura recibida, `0x14358b72a` ejecuta `OR channel+0x30,1` antes del virtual `Channel+0x290`. Por eso un update posterior no llega a `b777` sólo porque el actor sea nulo o se haya añadido el flag roto `0x20`.

Sí puede llegar si la apertura retornó antes de `0x14358b72a`, por ejemplo un error de exports en el wrapper, o si el canal nunca se instaló.

### `0x14358b74a`

Llama a `0x141d79f60(bunch)` y sale por `0x14358b56e`. No escribe R11/out-param. En el caller, el estado de NACK se obtiene del byte de pila anterior; no hay un test del flag de reader que lo sustituya. Por tanto, marcar error de reader en este bloque no selecciona por sí solo `received=0`.

Esto separa las capas:

- Un ActorContent/RepLayout defectuoso puede cerrar o marcar error por sus propias rutas.
- Para convertirlo en el NACK observado hace falta además una transición de estado del caller o una salida fatal antes de ACK.
- No es válido deducir “primer campo RepLayout inválido” únicamente del historial a cero.

## 2. Actor nulo y canal roto

Evidencia: `actor-null-and-broken.instructions.tsv` y `decompiled-flow/143591f90.c` ya existente.

En la apertura fiable del plan, actor nulo llega normalmente a:

```text
0x1435869e0  OR channel+0x30,0x20
0x143586a38  payload byte = 0x10
0x143586a6d..0x143586aa9  añade channelIndex u32
0x143586aca  ControlChannel+0x2c8  // envío
```

No hay escritura del out-param ni borrado del bit de apertura. `0x143591f90` asigna `Channel->Actor`, pero no cambia `channel+0x30 bit0`.

Además, cuando Control está disponible, esta rama intenta emitir `0x10 + channelIndex`. Los datagramas posteriores ya decodificados de la sesión ejemplo contienen ACK vacíos y el cierre de Control; no contienen ese payload. Esto no prueba que todos los spawns sean válidos, pero no apoya actor nulo como explicación del patrón NACK/cierre.

Consecuencia:

- Spawn/mapping nulo puede impedir el avance del juego.
- No explica por sí solo el NACK.
- RepLayout tampoco debe heredar la sospecha sólo porque ocurra después del spawn.

## 3. NACK directo y cierres anteriores al despacho

`0x143752e00` tiene otra transición explícita a estado 1 cuando un bunch para un canal inexistente no cumple las condiciones de creación. Un update no fiable cuyo open nunca instaló el canal puede producir este caso sin pasar por `0x14358b030`.

También existe una rama especialmente compatible con el patrón observado:

```text
0x143754348  call 0x14198d8e0(NetDriver+0x1a8, ChType)
0x14375434d  resultado == -1
0x143754350  jump 0x143754945
0x143754945..0x143754976  construye el error
0x143754924/0x143754936  cierra mediante 0x143742340
0x1437549f8  jump 0x143754a50
```

Esta rama cierra antes de exports/spawn y omite la actualización ACK. Un historial posterior presentaría el paquete como hueco, igual que la captura.

El lookup `0x14198d8e0` compara el FName completo de 64 bits contra las definiciones del driver (`decompiled-channel-lookup/14198d8e0.c`). Sin embargo, nuestro valor no es discrepante:

- `0x141f14d90` construye el literal con FString + número recibido.
- El emisor nativo Actor usa índice interno `0x66` en `0x1435b76d0`.
- `0x1435b76fc` fija su número a cero.

Por tanto, `Actor/number=0` es el valor correcto. La rama explica una forma posible de NACK+cierre, pero no hay evidencia de que el plan la active y no se propone cambiar ChType.

## 4. PC: rama de spawn y primeras condiciones de actor nulo

Detalle tabulado en `pc-null-conditions.tsv`. Valores leídos de producción sin modificarla:

```text
ActorNetGUID = 4 (par)
LevelNetGUID = 5
ClassNetGUID = 15

nivel 5  = PersistentLevel
mundo 7  = LV_Agolith_P
paquete 9 = /Game/Maps/Agolith/LV_Agolith_P

clase 15 = OP_PlayerControllerBP_C
paquete 17 = /Game/InGame/Core/PlayerController/OP_PlayerControllerBP
```

La rama par de `0x143779cb0` produce actor nulo en este orden:

1. El GUID inicial resuelve algo incompatible o el payload termina inmediatamente. El plan tiene GUID 4 y aporta nivel/clase/transforms; no falla por forma.
2. **`lStack_130 == 0`: el nivel 5 no resolvió.** Es la primera condición del plan que omitiría SpawnActor.
3. `lStack_e8 == 0`: la clase 15 no resolvió.
4. La clase resuelta no supera la comprobación de derivación de Actor.
5. `0x1436ebd60/0x1436eb180` devuelve nulo; llamada concreta en `0x14377a5bd`.

Los exports usan flags 1, outer recursivo y paths coincidentes con los objetos recuperados. La clase es `OP_PlayerControllerBP_C`, derivada de PlayerController/Actor. No hay una condición estática fallida demostrada. La resolución runtime de nivel 5 sigue siendo la primera operación que podría producir actor nulo, pero actor nulo no explica el NACK por la sección 2.

## 5. Eslabón reducido

El siguiente punto concreto es **`0x14358b85b`, llamada a `0x1437749f0`, y el test de `bunch+0x29 bit0` en `0x14358b860`**.

Si exports deja ese bit de error:

1. `0x14358b7f0` retorna antes de llamar a `0x14358b030`.
2. No se ejecuta `OR channel+0x30,1` en `0x14358b72a`.
3. Un update posterior no fiable de ese canal puede cumplir la condición de `0x14358b777`.
4. `b777` escribe el out-param y el caller ejecuta `received=0`.

Esto afecta especialmente a PC/canal 1 y PS/canal 4 porque tienen updates posteriores en el mismo plan. Es un enlace causal concreto entre exports y NACK que no pasa por spawn ni RepLayout.

La comprobación pendiente no es volver a decodificar paths: es determinar si el receptor queda con `Archive error` en ese test. Los bytes conocidos no muestran truncamiento, count inválido ni profundidad excesiva; una referencia simplemente unresolved no equivale a ese flag. Si el bit está limpio, las alternativas restantes son las salidas fatales previas de `0x143752e00` o pérdida antes del procesamiento.

No hay un campo que corregir ni un test/vector de fix mientras ese bit y la rama previa no estén determinados.

## 6. Hechos e hipótesis

### Hechos

- `b54b` y `b777` escriben el byte que el caller convierte en `R12B=1` y `received=0`.
- `b74a` no escribe ese byte.
- `b54b` es inalcanzable con los bunches no parciales del plan.
- La apertura fija el bit 0 del canal antes del procesamiento del actor.
- Actor nulo/canal roto no borra ese bit ni escribe el out-param.
- La rama actor nulo tiene una emisión Control `0x10+channelIndex` que no aparece en los datagramas ejemplo.
- Existen cierres fatales que omiten completamente la actualización ACK.
- La rama de ChType desconocido tiene esa omisión, pero `Actor/0` coincide con el FName nativo.
- La primera condición de PC que omite SpawnActor es nivel 5 no resuelto; no se demostró que falle.

### Hipótesis

- Un error en exports antes del bit de apertura, seguido de un update PC/PS, puede producir el NACK explícito mediante `b777`.
- Una salida fatal anterior del parser puede producir cierre y hueco de ACK sin `received=0` explícito.
- Spawn nulo o RepLayout podrían contribuir al cierre de la aplicación, pero necesitan otra transición para explicar el NACK; no son la causa directa demostrada.
- La captura del emisor todavía no distingue esas rutas de pérdida del datagrama antes del socket cliente.

## 7. Verificación y alcance

- Ghidra `OverprimeQuick` y `OverprimeParallel`, `-noanalysis -readOnly`.
- Desensamblados nuevos: `received-bunch-impl`, `received-bunch-wrapper`, `received-packet-caller`, `received-packet-final`, `actor-null-and-broken`, `channel-create-caller`, `channel-type-lookup`, `unknown-channel-close-and-ack`.
- Decompilación nueva `14198d8e0`: estado `ok` en `decompiled-channel-lookup/summary.tsv`.
- `target-direct-callers.tsv` fija llamadas SpawnActor `0x14377a5bd`, lookup `0x143754348` y ACK `0x1437548d5/0x1437549fd`.
- Una ejecución Quick entró inesperadamente en análisis prolongado; se canceló. Los rangos necesarios se repitieron en Parallel y el proyecto se mantuvo en modo readOnly.
- No se repitió el censo de sesiones, no se ejecutó cliente/UI, no se descargó contenido y no se crearon sondas Rust en esta iteración.
- No se modificó producción ni `analysis-actor-bootstrap/INFORME.md`.
