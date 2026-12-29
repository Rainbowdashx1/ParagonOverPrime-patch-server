# Runtime nativo de `ServerMovePacked`

## Resultado

Se creó `server/src/movement_runtime.rs`, std-only y sin unsafe. El runtime recibe `ServerMovePackedEvent`, procesa old → pending → current con `MovementValidator`, ejecuta el suavizado temporal cerrado, calcula el delta packed y exige backends para todo dato o mutación que dependa del mundo.

Un ACK handle 30 solo se devuelve después de `reconcile(...) -> Ok(Reconciliation)` y de superar los intervalos de `MovementValidator`. Una corrección se construye exclusivamente desde `correction_snapshot(...)`; el runtime no crea posiciones, velocidades, bases ni root motion.

La evidencia Ghidra nueva está en `native/`; los 21 cuerpos exportados y sus listados se catalogan en `native/summary.tsv`. Se usó `OverprimeParallel -noanalysis -readOnly`.

## 1. Orden estructural y separación anticheat

`0x1434e3020` procesa:

1. `old` cuando `+0x0a/+0x20` están presentes;
2. `pending` cuando `+0x08/+0x18` están presentes;
3. `current` desde `+0x10`.

`0x1434e3460`, con preámbulo OP `0x141651c90`, ejecuta la guarda de timestamp antes del controller, delta, simulación o posición. `MovementRuntime::process_event` conserva este orden y devuelve un `SubmovementResult` por elemento, incluso cuando el timestamp lo descarta.

Solo current llama `position_decision`. La guarda de timestamp, los contadores de orden y los límites del decoder son procesamiento estructural. `base_position_error`, `base_local_reconciliation`, simulación y reconciliación pertenecen al backend de mundo/anticheat. Ningún error de backend se traduce a “sin error” ni a ACK.

## 2. Reloj y delta packed

`WorldClock` exige tres valores reales:

```text
server_time               World+0x5a0
game_state_delta_seconds  virtual GameState+0x648
owner_time_dilation       CharacterOwner+0x98
```

`0x1433955e0` y `0x143395620` devuelven:

```text
character_delta_seconds = game_state_delta_seconds * owner_time_dilation
```

Sin fixed delta (`server_data+0x8c == 0`), `0x1434e3460` calcula:

```text
timestamp_delta = f32(T - C)
world_delta     = f32(character_delta_seconds * [server_data+0x7c])
delta           = MINSS(timestamp_delta, world_delta)
```

El helper `sse_min` devuelve el segundo operando en NaN y respeta ceros con signo. Con fixed delta toma directamente `[+0x90]`.

Con `delta > 0`, el runtime:

- ejecuta `commit_packed_current_timestamp(T, delta)`;
- suma `f64(delta)` a `PredictionState.accumulated_delta_seconds` (`+0x68`);
- copia `server_time` a `last_server_time` (`+0x08`) y `last_smoothing_server_time` (`+0x74`).

## 3. Suavizado `0x1434dcc40`

### Estado y configuración

`PredictionState` representa:

```text
+0x08  last_server_time
+0x68  accumulated_delta_seconds, f64
+0x74  last_smoothing_server_time
+0x7c  time_scale
+0x80 bit0 force_position_error
+0x84  smoothing_total_84
+0x88  smoothing_average_88
+0x8c/+0x90 fixed_delta: Option<f32>
+0x94  smoothing_accumulator_94
```

`TimeSmoothingConfig` conserva los offsets de `GameNetworkManager` para no asignar nombres semánticos supuestos:

```text
+0x2ac enabled_2ac
+0x2ad allow_fixed_2ad
+0x2b0 threshold_2b0
+0x2b4 floor_2b4
+0x2b8 ratio_2b8
+0x2bc decay_2bc
+0x2c0 force_position_error_2c0
```

La consulta al backend solo ocurre si `+0x74` es distinto de cero y ordenado. `Ok(None)` representa ausencia nativa confirmada del manager; `Err` representa datos no disponibles y aborta sin respuesta.

### Ramas implementadas

`apply_native_time_smoothing` reproduce el orden de instrucciones:

1. Sale si `enabled_2ac == false` o `UCOMISS(0,+0x74)` es igual/desordenado.
2. Calcula:

   ```text
   real_delta = f32((server_time - [+0x08]) * owner_time_dilation)
   error      = f32(f32(T-C) - real_delta)
   average    = f32([+0x88] + error)
   [+0x84]    = f32(error + [+0x84])
   ```

3. Si `decay_2bc > 0`, aplica las dos ramas de decaimiento y los `MAXSS/MINSS` con cero y `floor_2b4`; en otro caso entra en la rama común. El cociente `adjusted/average * error` se omite cuando `UCOMISS(average,0)` es igual/desordenado en esa rama común.
4. Si no hay fixed delta previo con `old_average > 0`:
   - limpia `+0x8c`;
   - si `adjusted <= threshold_2b0` o es desordenado, guarda `+0x88=adjusted` y retorna;
   - si `allow_fixed_2ad == false`, pone `+0x88=0` y retorna;
   - si está permitido, guarda el nuevo promedio y entra en fixed delta.
5. En fixed delta, `force_position_error_2c0` hace OR sobre `+0x80 bit0`.
6. Calcula `max_delta = MINSS(character_delta * time_scale, T-C)` y actualiza `+0x94` con la doble suma nativa cuando `real_delta <= 0` o es desordenado. Limita con `MINSS(...,real_delta)` y convierte negativo/NaN del `COMISS` final a cero.
7. Limita `ratio_2b8` a `[0,1]` según instrucciones, obtiene el ajuste con `MINSS`, aplica el incremento mínimo `0x358637bd`, escribe `+0x90` y actualiza `+0x88` con las restas en el orden nativo.

El virtual `+0xa10` es vacío en base y OP, por lo que no necesita backend.

## 4. Controller y simulación

Después de timestamp/smoothing, el backend devuelve `ControllerDecision`:

- `Absent`: equivale a no tener controller válido para esa comprobación y continúa.
- `Accepted`: continúa y puede simular.
- `Rejected`: reproduce la aceleración cero de la rama nativa. Si delta es positivo, actualiza tiempo y termina ese submovimiento antes de posición. Si delta no es positivo, no simula pero current todavía puede llegar a posición.

Con delta positivo y controller no rechazado, `simulation_allowed` representa las condiciones de mundo/root motion de `0x1434e3460`. Si devuelve true, `simulate` ejecuta el equivalente de `+0x9c8 = 0x1434d4400`. El runtime no implementa física ni estima velocidad.

## 5. Posición y reconciliación antes de ACK

`PositionBackendDecision::Skip` cubre retornos nativos previos, incluidos los filtros temporales/mundo de `0x1434e2850`. Conserva la respuesta anterior.

`Evaluate(PositionEvaluation)` debe provenir de:

- posición resuelta real, incluida base/bone cuando exista;
- `0x1434e1d60/0x1434e1dd0`, modo servidor/cliente, `GameNetworkManager+0x658` y umbral `componente+0x2e4` para `base_position_error`;
- `0x1434e38c0` para `base_local_reconciliation`.

La distancia base es `server_actor_location - resolved_client_location`. El modo distinto marca error inmediatamente. El backend debe conservar estos datos o devolver `Unavailable`; no hay tolerancia local en el runtime.

Después de `MovementValidator::resolve_position`:

- error de cliente: prepara corrección y anula cualquier autoridad de ACK anterior;
- sin cambio de respuesta: no llama reconciliación;
- reconciliación+ACK: llama obligatoriamente `reconcile`.

### No-op válido frente a reconciliación aplicada

Las instrucciones `0x1434e2ad9…0x1434e2c63` omiten la mutación de transformación solo cuando:

- las tres restas de posición son cero según `UCOMISS`;
- el modo de movimiento servidor coincide con el recibido;
- base y bone coinciden con el estado del CharacterOwner.

En caso contrario se ejecuta la rama de `0x14353db60`, modo/base y caches de transformación. Ambos caminos llegan al estado de ACK.

`Reconciliation { applied, authoritative }` representa esa distinción: `applied=false` es un no-op válido, no ausencia de reconciliación. Un `Err` limpia el ACK pendiente y devuelve error. El runtime mantiene además `ack_authoritative` privado; un `ResponseAction::Ack` sin esa autoridad produce `MissingReconciliation`.

## 6. Estado autoritativo y corrección

`AuthoritativeMovement` contiene:

```text
world_location: [f32;3]          para WorldCharacters::set_location
replicated_movement              valor ReplicatedMovement completo
```

El backend lo obtiene del estado real posterior a reconciliación o del snapshot de corrección. La cápsula opcional de `WorldCharacters.character` solo es necesaria si el backend de simulación/trazas la requiere; el runtime no deriva cápsula, física ni ajustes de spawn.

`AcceptedMovement` expone timestamp, si se aplicó la reconciliación y el estado autoritativo incluso si el intervalo suprime el ACK. `MovementRuntimeResponse` incluye también el estado autoritativo asociado a ACK o corrección.

Para corrección, `correction_snapshot(timestamp)` devuelve `ClientMoveCorrection` y estado autoritativo reales. El timestamp debe coincidir bit a bit con el pendiente; una discrepancia devuelve `CorrectionTimestampMismatch`.

## 7. Respuesta handle 30

Después de procesar los submovimientos, si hay respuesta pendiente, el runtime solicita `response_server_time` y llama `MovementValidator::pump_response` con:

- `timestamp_window` solo para la guarda temporal de movimientos;
- `min_ack_interval`;
- `min_correction_interval` y `max_correction_interval`;
- `use_min_correction_interval`;
- `packed_movement_rpcs=true`.

ACK exige autoridad de reconciliación. Corrección exige snapshot real. Si el intervalo suprime la respuesta, la autoridad de ACK pendiente se descarta junto con ella. Si falla la obtención del reloj antes del pump, la respuesta válida permanece pendiente para reintentar.

El resultado es `ClientMoveResponsePacked`, listo para `MovementDispatcher::encode_client_move_response_packed_bunch`. La codificación y el envío no fiable pertenecen al trabajo de transporte separado.

## 8. API principal

- `MovementRuntime::new(channel_index, config, validator, prediction)`: no proporciona defaults nativos.
- `process_event(event, backend, saved_moves)`: devuelve submovimientos, aceptación autoritativa y respuesta opcional.
- `MovementBackend`: reloj, configuración de smoothing, controller, simulación, posición, reconciliación, snapshot y reloj de respuesta.
- `SavedMoveBackend`: resta de deriva. `SavedMoveTimestampStore` implementa dos vectores reales usando `adjust_saved_move_timestamps`.
- `apply_native_time_smoothing`: helper cerrado y probado por separado.
- `MovementRuntimeError`: canal, backend/operación, falta de reconciliación, timestamp de corrección y respuesta legacy inesperada.

El archivo no está registrado en `lib.rs` porque esa integración está reservada.

## 9. Pruebas

Sonda temporal `rustc --edition=2024` bajo `server/target`:

- old → pending → current y orden exacto de llamadas;
- timestamp duplicado/descartado;
- reconciliación no-op válida y estado autoritativo;
- ACK emitido y ACK suprimido por intervalo;
- ausencia de ACK con reconciliación deshabilitada;
- corrección real, discrepancia de timestamp y snapshot ausente;
- controller rechazado con delta positivo/no positivo;
- world delta, fixed delta y NaN de `MINSS`;
- deriva y ambos contenedores saved-move, sentinel y NaN;
- errores de canal, reloj, posición, reconciliación, smoothing, saved moves y respuesta;
- cinco grupos de ramas cerradas de smoothing.

Resultado final: `ALL MOVEMENT RUNTIME CHECKS PASSED`.

También pasaron:

```text
rustfmt --edition 2024 --check src/movement_runtime.rs
cargo test  # build y todos los targets/doc-tests, 0 tests permanentes
```

Los casos numéricos principales están en `closed-branch-vectors.tsv` y `time-smoothing-vectors.tsv`.

## 10. Integración concreta pendiente

1. Registrar `movement_runtime` y construirlo con estado nativo/configuración de sesión.
2. Implementar `WorldClock` desde mundo/GameState/Owner reales. Si no existen, devolver `Unavailable` en vez de valores neutros.
3. Implementar `TimeSmoothingConfig` desde `GameNetworkManager`; `None` solo para ausencia confirmada.
4. Conectar controller `+0xd20`, simulación `+0x9c8`, posición base y reconciliación. La simple `location` de `WorldCharacters` no basta para estadísticas, física o base/bone ausentes.
5. Aplicar `AuthoritativeMovement.world_location` a `WorldCharacters` y usar `replicated_movement` con el codec/replicación existente.
6. Para correcciones, llenar todos los campos desde el snapshot real; root motion/base ausentes deben permanecer ausentes solo si el estado lo confirma.
7. Pasar la respuesta al dispatcher y al transporte saliente no fiable que se integra por separado.

El runtime es específico de respuesta packed handle 30; las respuestas legacy no se generan aquí.
