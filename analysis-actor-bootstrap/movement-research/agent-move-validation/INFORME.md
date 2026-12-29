# Guarda nativa de movimiento antes de `ServerMovePacked`

## Resultado

Se exportaron de `ghidra/parallel-project/OverprimeParallel` con `-noanalysis -readOnly` los cuerpos e instrucciones de la guarda, sus llamadores, los overrides Overprime y el emisor de respuesta. La evidencia está en `native/`; `constants.tsv` conserva los bits de las constantes.

Se creó `server/src/movement_validation.rs`, std-only y sin unsafe. Implementa las reglas cerradas de timestamp/orden, overrides de decisión Overprime y selección/supresión temporal de respuesta. Los resultados base de posición, la simulación y los datos de una corrección son entradas: el módulo no crea una posición ni una respuesta a partir del timestamp.

## 1. Guarda de timestamp `0x1434efcf0`

Estado:

```text
componente +0x4d0       W: ventana completa, f32
componente +0x4d4       último server time de reset por deriva, f32
server data +0x14       bit 0x04: movimiento viejo
server data +0x60       timestamp actual C, f32
server data +0x64       timestamp anterior P, f32
```

Constantes de instrucciones:

```text
0x1444fa294 = 0x3f000000 = 0.5
0x14450f9e8 = 0x358637bd = incremento mínimo f32 de 1e-6
0x1444f6da0 = máscara ANDPS 0x7fffffff para valor absoluto
```

Sea `T` el timestamp recibido, `H = f32(W * 0.5)`, `D = f32(T - C)` y `A = from_bits(D.to_bits() & 0x7fffffff)`. Las comparaciones siguen `COMISS`, incluido su resultado desordenado:

1. Si `T <= 0` o es NaN (`JBE` inicial), se rechaza. Si es positivo pero no finito (`+Inf`), también se rechaza. En ambas rutas `viejo = !(T > P)`, de modo que NaN en `T` o `P` produce `viejo=true`.
2. Si `A <= H` o la comparación es desordenada:
   - acepta solo si `T > C` y `D >= 0x358637bd`;
   - devuelve `ProceedWithTimeSmoothing` y ejecuta el virtual `+0xa08 = 0x1434dcc40`;
   - si no, rechaza y aplica `viejo = !(T > P)`.
3. Si `A > H` y `D >= 0`, rechaza sin recalcular `viejo` (queda false).
4. Si `A > H`, `D < 0` y `f32(server_time - last_reset) < H` o es desordenada, rechaza sin recalcular `viejo`.
5. Si `A > H`, `D < 0` y `f32(server_time - last_reset) >= H`:
   - guarda `last_reset = server_time`;
   - llama `+0xa00 = 0x140802e00`, vacío tanto en base como en OP;
   - actualiza `C = f32(C - W)`;
   - resta `W` a timestamps de saved moves, según abajo;
   - acepta con `ProceedAfterDriftReset`, sin llamar `+0xa08`.

Todas las salidas escriben `P = T`, limpian el bit `0x04` y luego lo fijan según `viejo`. Las ramas de aceptación lo dejan limpio. La guarda no escribe `C = T` en la aceptación normal.

### Saved moves del reset

`0x1435ece30(componente+0x980, W)` recorre dos colecciones. Para cada objeto no nulo, resta `W` al float `objeto+0x20`, salvo si `UCOMISS` lo considera igual o desordenado respecto de:

```text
0x145369408 = 0xff7fc99e = -3.4e38 (sentinel)
```

Por tanto, NaN también se conserva. `adjust_saved_move_timestamps` reproduce esta regla sobre slices; GameConnection debe aplicarla a ambos contenedores reales.

## 2. Camino packed y orden

- `0x1434e2f60` recibe `ServerMovePacked`; después del límite y deserialización llama `+0xa48 = 0x1434e3020`.
- `0x1434e3020` procesa `old` (`+0x0a/+0x20`), luego `pending` (`+0x08/+0x18`) y finalmente `current` (`+0x10`). El codec ya existente sigue siendo la frontera estructural.
- OP `+0xa50 = 0x141651c90` escribe `componente+0xb04 = T` y `componente+0xcf0 = UCOMISS_equal_or_unordered(acceleration.z, 1.0)` antes de saltar a `0x1434e3460`.
- `0x1434e3460` llama la guarda `+0x9f8`; si devuelve false termina ese submovimiento.
- Si `server_data+0x8c == 0`, delta es `MINSS(f32(T-C), f32(world_delta * [+0x7c]))`; si no, toma `[+0x90]`.
- Solo con delta positivo escribe `C=T`, acumula `double(delta)` en `+0x68` y copia world time a `+0x08/+0x74`. `commit_packed_current_timestamp` cubre únicamente la parte `C=T` usada por esta guarda.
- La decisión de posición `+0x9a8 = 0x1434e2850` se llama solo para el submovimiento tipo 0. El mundo, el controller y las condiciones de simulación `+0x9c8` permanecen fuera del autómata cerrado.

El suavizado `+0xa08` puede modificar `+0x84/+0x88/+0x8c/+0x90/+0x94` y flags relacionados. No se sustituye por una tolerancia: su ejecución queda indicada por `ProceedWithTimeSmoothing` y sus resultados runtime deben alimentar el delta.

## 3. Posición: estructura frente a anticheat

La guarda de timestamp y el orden old/pending/current son procesamiento estructural. La comprobación base de posición `+0x9b8 = 0x1434e1dd0` depende del modo servidor/cliente, posición del actor, `GameNetworkManager+0x658` y el umbral almacenado en `componente+0x2e4`; esa decisión sí contiene validación de posición/anticheat. Su resultado es `base_position_error`, una entrada obligatoria del módulo.

`base_local_reconciliation` es igualmente el resultado real de `+0x9c0` base. No se derivó ni aplicó ningún radio, física, coordenada o tolerancia nueva.

### Retorno temprano corregido

Las instrucciones `0x1434e287a…0x1434e28b2` y el llamador `0x1434e33f9…0x1434e3428` demuestran:

```text
si +0xa18 == false (packed desactivado)
y ClientLoc.x == 1.0, ClientLoc.y == 2.0, ClientLoc.z == 3.0
entonces retorno antes de tocar la decisión
```

Las comparaciones son `UCOMISS`, así que un componente NaN cuenta como igual/desordenado en esta comprobación. El argumento es `ClientLoc`, no aceleración, y la condición es packed desactivado, no activado. Esto corrige `agent-server-move/INFORME.md` sección 8 sin modificar ese archivo.

## 4. Overrides Overprime

### `+0x9b0 = 0x1416519c0`

Estado de decisión:

```text
componente+0xf30  position_error_gate_count, i32 con signo
componente+0xf38  position_error_gate_until, f32
componente+0xf48  forced_position_error_count / TArray.Num, i32
componente+0xf4c  capacidad del TArray; si no es cero se vacía al consumir el forzado
```

Reglas:

1. Si `forced_position_error_count > 0`, lo pone a cero, vacía el array `+0xf40` cuando procede y devuelve error de cliente sin evaluar la guarda base.
2. Si no hay forzado, obtiene el error base `0x1434e1d60`. Si es false, devuelve false sin aplicar las reglas siguientes.
3. Con error base y `gate_until > 0`: si `gate_until > server_time`, devuelve false y conserva el valor; en caso contrario pone `gate_until=0` y continúa. NaN sigue los resultados `COMISS` de las instrucciones.
4. Si `gate_count > 0`, o `acceleration.z` es `1.0`, `-1.0` o NaN (`UCOMISS`), devuelve false.
5. En el resto devuelve el error base true.

Aquí true significa error de cliente y prepara corrección, no aceptación.

### `+0x9c0 = 0x141651cd0`

Devuelve `base_local_reconciliation || componente+0xf78 > 0`. El entero es con signo y no se modifica.

### Selección en `0x1434e2850`

- Si `server_data+0x80 bit0` está forzado o el override `+0x9b0` devuelve error, actualiza estado desde el servidor y prepara corrección: timestamp en `server_data+0x18`, tipo en `+0x58=0`.
- Si no hay error y `+0x9c0` devuelve true, ejecuta la reconciliación local necesaria y prepara ACK: `+0x18=T`, `+0x58=1`.
- Si `+0x9c0` devuelve false, conserva la respuesta anterior.

`resolve_position` reproduce esa selección como `PendingResponse`, pero `ReconcileAndQueueAck` exige que la integración haga primero la reconciliación real.

### `+0xa28 = 0x141634250`

Es la aplicación cliente de `ClientAdjustPosition`, alcanzada también desde la respuesta packed deserializada. No es una guarda de aceptación servidor ni el emisor de la corrección. El servidor no debe ejecutar una corrección geométrica ficticia para producir ACK; `CorrectionRequired` solicita un snapshot real del mundo.

## 5. ACK handle 30 frente a corrección

`0x1434e0799…0x1434e0d46` implementa el pump. El estado pendiente se limpia al final tanto si emite como si se suprime por tiempo.

ACK pendiente (`+0x58 != 0`):

```text
elapsed = f32(server_time - componente+0x12c)
emitir solo si elapsed > componente+0x198
al pasar la guarda: componente+0x12c = server_time
```

Corrección pendiente (`+0x58 == 0` con timestamp pendiente):

```text
si componente+0xb2 bit0 != 0:
    interval = MINSS(componente+0x1a0, componente+0x19c)
si no:
    interval = MAXSS(componente+0x1a0, componente+0x19c)
elapsed = f32(server_time - componente+0x130)
emitir solo si elapsed > interval
al pasar la guarda: componente+0x130 = server_time
```

`MINSS/MAXSS` devuelven el segundo operando para NaN y empates con cero con signo; el módulo usa helpers SSE explícitos, no `f32::min/max`.

Después de cualquiera de las dos guardas temporales, `+0xa18 = 0x1434e7160` lee `p.NetUsePackedMovementRPCs`:

- packed activo: `0x1434e3710` serializa y llama `0x143abc6e0`, RPC handle 30. El bit interno distingue ACK de corrección.
- packed inactivo: ACK usa `+0xac0`, handle 23; corrección usa las variantes legacy de ajuste.

El emisor packed todavía exige conexión/canal, serialización y flags de transporte en `0x1434e3710`. `ResponseAction` representa la decisión nativa previa a ese envío, no una confirmación de red.

## 6. API creada

Archivo: `server/src/movement_validation.rs`.

- `MovementValidator::check_packed_submovement(T, acceleration.z, TimestampRuntime)` aplica el preámbulo OP y la guarda. Devuelve `Drop`, `ProceedWithTimeSmoothing` o `ProceedAfterDriftReset { saved_move_subtract }`.
- `TimestampState::commit_packed_current_timestamp(T, delta)` aplica `C=T` solo para delta positivo.
- `adjust_saved_move_timestamps(slice, W)` aplica el reset, sentinel y NaN incluidos.
- `MovementValidator::resolve_position(T, PositionRuntime)` recibe resultados base reales y devuelve corrección, reconciliación+ACK o conservación de respuesta.
- `MovementValidator::pump_response(ResponseRuntime)` aplica las ventanas y devuelve `Ack` o `CorrectionRequired`, con `ResponseProtocol::Packed/Legacy`.
- `TimestampState`, `OverprimeState` y `ResponseState` tienen campos públicos y no constructores con defaults inventados.

El archivo no está registrado en `lib.rs` porque esa edición estaba prohibida.

## 7. Verificación

- Exportación Ghidra completada sin errores; el log termina descartando cambios del archivo read-only.
- Sonda temporal `rustc --edition=2024` bajo `server/target`: 18 vectores de timestamp, commit positivo, reset de saved moves, overrides OP, separación posición/respuesta y ventanas ACK/corrección. Resultado: `ALL MOVEMENT VALIDATION CHECKS PASSED`.
- `rustfmt --edition 2024 --check src/movement_validation.rs`: código 0.
- `cargo test` en `server`: build y todos los targets/doc-tests correctos; el crate no contiene tests permanentes (0 tests).

Los bits y estados esperados de los 18 casos principales están en `timestamp-vectors.tsv`.

## 8. Falta para GameConnection

1. Registrar el módulo cuando se permita editar `lib.rs` y conectar el decoder ya existente, sin duplicar codec.
2. Inicializar/restaurar los campos nativos desde el componente y server data reales; no usar ceros como defaults de sesión.
3. Ejecutar old → pending → current y aplicar el preámbulo OP/guarda a cada uno. Solo current llega a `resolve_position`.
4. Implementar el suavizado `+0xa08`, world delta y las condiciones reales de controller/simulación. Aplicar el reset a ambos contenedores de saved moves.
5. Suministrar `base_position_error` y `base_local_reconciliation` desde posición, modo, mundo, estadísticas y `GameNetworkManager` reales. Hasta entonces no hay decisión final de movimiento.
6. Ejecutar la reconciliación antes de ACK. Para `CorrectionRequired`, obtener posición, velocidad, base, modo y root motion reales y usar `movement_rpc.rs`; el autómata deliberadamente no contiene esos datos.
7. Invocar el pump con los tiempos e intervalos de sesión y pasar por las guardas de transporte. Handle 30 solo cuando `packed_movement_rpcs=true`.
8. `+0xa28` corresponde al cliente que recibe la corrección; no sustituye ninguna de las dependencias servidor anteriores.
