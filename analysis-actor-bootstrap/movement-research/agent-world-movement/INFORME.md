# Backend de movimiento apoyado en `WorldCharacters`

## Resultado

Se creó `server/src/world_movement.rs`, std-only y con `#![forbid(unsafe_code)]`. No se registró en `lib.rs` ni se modificaron los archivos prohibidos.

El módulo implementa los cuatro traits de `session_movement.rs` mediante cuatro adaptadores por peer:

- `WorldSessionClock`: `SessionClockBackend`;
- `WorldSessionController`: `SessionControllerBackend`;
- `WorldSessionSimulation`: `SessionSimulationBackend`;
- `WorldSessionPosition`: `SessionPositionBackend`.

`WorldMovement::backends` crea los cuatro adaptadores sobre un `RefCell<WorldMovement>`, cuyos borrows son secuenciales durante `MovementRuntime::process_event`. `WorldMovement::prepare_event` sustituye atómicamente todos los snapshots de un evento y `clear_event` elimina datos obsoletos.

El resultado útil cerrado es:

1. reloj real por tick, sin tiempos neutros;
2. veredictos `+0xd20` exactamente asociados a contenido/slot/timestamp;
3. gates y resultados de simulación externos explícitos, con commit autoritativo en `WorldCharacters`;
4. decisión estructural de posición y anticheat externo obligatorio;
5. reconciliación no-op real, o mutación solo con estado posterior real a transformación/modo/base;
6. correcciones completas externas, validadas contra posición y velocidad autoritativas;
7. `ReplicatedMovement` coherente con la posición de mundo para el outcome y la replicación existente.

No hay integración de gravedad, velocidad, colisiones, tolerancias, base/bone, root motion ni transformaciones aproximadas.

## 1. Reloj por tick

`WorldTick` exige:

```text
server_time               World+0x5a0
game_state_delta_seconds  GameState virtual +0x648
owner_time_dilation       CharacterOwner+0x98
```

`world_clock()` construye el `WorldClock` ya consumido por `movement_runtime.rs`. `response_server_time()` usa el mismo `server_time`, correspondiente a la misma fuente `World+0x5a0` del pump nativo. No se deriva el delta del timestamp ni se supone dilatación uno.

La evidencia de `0x1433955e0/0x143395620` y `0x1434e3460` está catalogada en `address-evidence.tsv`.

## 2. Controller `+0xd20`

`0x1434e3460` comprueba que el objeto en `CharacterOwner+0x258` tenga el tipo esperado y entonces llama su virtual `+0xd20(CharacterOwner,timestamp)`. Si no hay controller válido continúa por la rama `Absent`; si el virtual devuelve false, la aceleración se sustituye por el vector cero ya gestionado por `movement_runtime.rs`.

`WorldControllerState` distingue:

- `Absent`: ausencia nativa confirmada;
- `Present(Vec<WorldControllerVerdict>)`: resultados reales del virtual, identificados por `content_index`, `MovementSlot` y bits de timestamp.

Un veredicto ausente devuelve `Unavailable("world_controller_d20")`. ACK66 no produce `Accepted`.

## 3. Gates y simulación

Con delta positivo, `0x1434e3460` consulta el estado de root motion del mundo y, si está permitido, ejecuta el virtual `+0x9c8 = 0x1434d4400`. El cuerpo de simulación incluye virtuales de aceleración, movimiento, modo, CharacterOwner y estado físico. Es física, no una regla estructural que pueda sustituirse por `location += velocity * delta`.

`WorldSimulationStep` exige el resultado de gate para cada submovimiento. Cuando la gate está abierta, `simulate` exige además `AuthoritativeMovement` posterior a la simulación real. Antes de commit se comprueba que:

```text
AuthoritativeMovement.world_location
    == AuthoritativeMovement.replicated_movement.location
```

bit a bit por componente. Después se usa `WorldCharacters::set_replicated_movement`, que actualiza a la vez `location` y el snapshot replicable. Un paso ausente, incongruente o sin resultado devuelve error y no produce ACK.

### Gate anterior al timestamp

Las comprobaciones `CMC virtual +0x5e0` y `CMC+0x8a bit0` al inicio de `0x1434e3460` retornan antes de la guarda de timestamp. El runtime actual no tiene un hook previo al timestamp para representarlas. El orquestador debe filtrar esos estados antes de llamar al runtime; cerrar únicamente `simulation_allowed` no reproduce ese retorno temprano.

## 4. Decisión de posición: estructura frente a anticheat

`WorldPositionFrame` contiene la posición cliente ya resuelta a mundo. Esa resolución debe incluir `0x1435ff750` o la transformación base/bone de `0x1434a33b0` cuando corresponda; el módulo no usa `event.current.common.location` como sustituto.

La parte cerrada implementada es:

```text
si client_error_check_disabled (CMC+0x388 bit0):
    base_position_error = false
si server_movement_mode != movement_mode recibido:
    base_position_error = true
en otro caso:
    base_position_error = network_position_error
```

`network_position_error` debe ser el retorno real de `GameNetworkManager+0x658` para el delta `server_actor_location - resolved_client_location`. El módulo no implementa ese virtual ni inventa su umbral. `base_local_reconciliation` también es una entrada real de `0x1434e38c0`; los overrides OP posteriores ya pertenecen a `MovementValidator`.

`WorldPositionSnapshot::Skip` representa un retorno nativo previo confirmado, incluidos los filtros temporales/mundo de `0x1434e2850`. No equivale a ausencia de datos: la ausencia de snapshot es error.

### Umbral de corrección grande

El constructor escribe en `0x1434b97f2`:

```text
CMC+0x2e4 = 0x41700000 = 15.0
```

En `0x1434e1e94..0x1434e1ecb`, después de que `GameNetworkManager+0x658` ya devolvió error, se compara:

```text
distance_squared > CMC+0x2e4 * CMC+0x2e4
```

y se actualiza `CMC+0x1f2 bit0`. El modo distinto también pone ese bit en `0x1434e1deb`. Por tanto, `15.0` clasifica corrección grande; no es una tolerancia local para aceptar posiciones.

`0x1434e2a41..0x1434e2a50` copia antes `server_data+0x80 bit0` al mismo bit CMC. El flag es mutable. La API actual fija `MovementRuntimeConfig.use_min_correction_interval` al construir el runtime, de modo que los intervalos de correcciones grandes posteriores requieren una ampliación fuera de este alcance para actualizarlo sin reinicializar la sesión.

## 5. Reconciliación antes de ACK

`reconcile` solo es alcanzable después de que `MovementValidator` haya decidido `ReconcileAndQueueAck`.

### No-op

Se reproduce la condición de `0x1434e2ad9..0x1434e2c63`:

- las tres restas `server_location - resolved_client_location` son iguales a cero;
- el modo servidor coincide con el recibido;
- base y bone coinciden.

Si la base recibida es nula y el modo es `1`, primero se reproduce la sustitución de base/bone de CharacterOwner de `0x1434e2a21..0x1434e2a3a`.

Un no-op devuelve `Reconciliation { applied: false, authoritative }`, pero exige que `WorldCharacters` tenga un `ReplicatedMovement` coherente. Es una reconciliación validada; no una ausencia de reconciliación.

### Mutación

Si falla cualquiera de las condiciones, el código nativo ejecuta `0x14353db60`, cambio de modo, base y caches. `WorldCharacters` no contiene esos objetos ni sus efectos laterales.

Por ello `WorldPositionFrame.transformed` debe contener el `AuthoritativeMovement` posterior a toda esa rama real. Si falta, se devuelve:

```text
Unavailable("world_reconciliation_transform")
```

y `movement_runtime.rs` limpia la autoridad de ACK pendiente. El módulo no copia directamente la posición cliente para fabricar una mutación.

## 6. `correction_snapshot`

`WorldCorrectionSnapshot` contiene un `ClientMoveCorrection` completo, asociado a contenido y timestamp. Rotación, modo, base/bone, posición relativa, montaje y root motion deben venir del estado real; sus `Option` indican presencia/ausencia confirmada, no valores por defecto.

Al emitir se comprueba:

- contenido y timestamp del snapshot, incluidos los bits de `correction.timestamp`;
- `correction.location == AuthoritativeMovement.world_location`;
- `correction.velocity == ReplicatedMovement.linear_velocity`;
- coherencia entre `world_location` y `ReplicatedMovement.location`.

Una discrepancia devuelve `Failed`; un snapshot ausente devuelve `Unavailable("world_correction_snapshot")`. El runtime sigue verificando además el timestamp antes de crear la respuesta handle 30.

## 7. API e integración por peer

La preparación usa `WorldMoveEventState`:

```text
tick         WorldTick
controller   WorldControllerState
simulation   Vec<WorldSimulationStep>
position     WorldPositionSnapshot
correction   Option<WorldCorrectionSnapshot>
```

Patrón de llamada:

```rust
let shared = RefCell::new(WorldMovement::new(player_id, &mut world));
shared.borrow_mut().prepare_event(snapshot);
let mut backends = WorldMovement::backends(&shared);
let outcome = game.process_client_move_event(
    &event,
    &mut backends.clock,
    &mut backends.controller,
    &mut backends.simulation,
    &mut backends.position,
)?;
```

Después se descartan `backends` y `shared` para volver a prestar `world`. El `outcome` contiene la respuesta packed validada y el estado autoritativo. `MovementDispatcher` codifica ACK/corrección handle 30; `movement_replication.rs` y las funciones de difusión existentes consumen el `ReplicatedMovement`. Este módulo no extrae mapas ni cambia niveles de serialización.

Las APIs y errores están detallados en `api.tsv`.

## 8. Inicialización de `previous_timestamp`

La cadena exportada muestra:

```text
0x1434d0f29  size = 0xa0
0x1434d0f33  call 0x141a00890
0x141a008a1  tail jump 0x141cb3430
0x141cb346a  tail jump GMalloc virtual +0x10
```

`0x1434d0f88` escribe solo dword `+0x60 = 0`. No hay escritura de `+0x64` en el constructor. Los wrappers exportados no contienen `memset` ni otra escritura del bloque; el virtual concreto del allocator y sus posibles efectos no quedan demostrados por esta evidencia.

Conclusión: el valor inicial de `previous_timestamp` sigue indeterminado. Debe seguir entrando por `SessionPredictionInit.previous_timestamp`. La primera guarda escribe `P=T` en todas sus salidas, pero en un primer movimiento rechazado el valor previo puede influir en `is_old_move`; no es correcto sustituirlo por cero.

## 9. Bit inicial `CMC+0x1f2 bit0`

Cadena revisada:

```text
0x1434b92a0 CharacterMovement
  -> 0x1434f4fa0 PawnMovement
     -> 0x1434f4f00 MovementComponent
        -> 0x1434b87d0 ActorComponent
           -> 0x141f63f90 UObject
              -> 0x141f20fa0 UObjectBase
```

En toda la cadena exportada, incluido `0x141f20fa0`, no hay escritura de `CMC+0x1f2`. `0x1434f4f00` solo alcanza offsets locales hasta `0xea`; `0x141f20fa0` no escribe campos del objeto. En `0x1434b993b..0x1434b9954` se conserva bit0 con `old&0x0f|0x30`.

La referencia a `0x1434b92a0` en `native/references.tsv` procede de `.pdata`; no demuestra un puntero de datos ni inicialización. `native/constructor-pointer-window.tsv` lo confirma. La ruta de creación sí demuestra el borrado previo:

```text
0x141f1c790  default subobject creation
  -> 0x141f6bb00
     -> 0x141f7c930 StaticConstructObject
        -> 0x141f7c040 StaticAllocateObject
```

`0x141f7c040` toma `iVar7 = UClass+0x58`, usa ese tamaño para la reserva y, en la rama de objeto nuevo (`cVar4 == 0`), ejecuta:

```text
0x141f7c5e4  R8  = iVar7
0x141f7c5e7  EDX = 0
0x141f7c5e9  RCX = objeto
0x141f7c5ec  call 0x1443f7460
```

`0x1443f7460` es el thunk importado identificado por Ghidra como `memset`. Después se inicializan los campos base en `0x141f7c5f1...`; el llamador `0x141f7c930` invoca el constructor de clase más tarde mediante `UClass+0xb0` en `0x141f7cb1d`. Por tanto, el objeto llega a la cadena CMC con todos sus bytes iniciales a cero, incluido `+0x1f2`.

Conclusión: para un CMC nuevo creado por esta ruta nativa, el bit inicial es **false** y el byte queda `0x30` tras `old&0x0f|0x30`. `SessionMovementConfig::from_packaged_ini(..., false)` ya tiene base demostrable para una sesión nueva. No se editó `session_movement.rs`. Para restaurar una sesión existente debe usarse el flag real mediante `from_parts`, ya que las ramas de posición lo mutan posteriormente.

## 10. Evidencia Ghidra

Se usó exclusivamente:

```text
C:/Users/Pablo/ghidra_12.2_PUBLIC
proyecto: ghidra/parallel-project/OverprimeParallel
programa: /ParagonClient-Win64-Shipping.exe
-noanalysis -readOnly
JAVA_HOME=C:\Program Files\Android\openjdk\jdk-21.0.13.1
```

`native/summary.tsv` cataloga los 24 cuerpos de la última exportación completada, todos con estado `ok`. Hay decompilados e instrucciones para la cadena completa de constructores hasta `UObjectBase`, creación/reserva/borrado de subobjetos, allocator, posición, reconciliación y simulación. El script reproducible está en `scripts/ExportWorldMovement.java`. El proyecto read-only descartó los cambios en la exportación completada. Los reintentos bloqueados no alteraron locks ni proyectos.

## 11. Verificación

Sonda temporal completa bajo `server/target/agent-world-movement-check`, con copia del crate y registro del módulo solo en esa copia:

```text
cargo test --manifest-path .../agent-world-movement-check/Cargo.toml
```

Resultado: 6/6 pruebas del backend, más build de todos los targets y doc-tests, sin fallos:

1. ACK no-op, decodificación handle 30 y round-trip de ReplicatedMovement;
2. reconciliación transformada, commit en mundo y replicación;
3. simulación autoritativa aplicada antes de posición;
4. ausencia de transformación: error en `reconcile`, sin ACK ni cambio de posición;
5. corrección desde mundo autoritativo y round-trip handle 30;
6. ausencia de snapshot: error en `correction_snapshot`.

También pasaron:

```text
cargo test  # servidor original, todos los targets y doc-tests
rustfmt --edition 2024 --check src/world_movement.rs
```

No se ejecutó Paragon ni se automatizó UI. No hay tests permanentes; las fuentes, ejecutables, PDB y targets de la sonda se eliminaron. `verification.tsv` resume los resultados.

## 12. Campos pendientes e integración

`indeterminate-fields.tsv` separa inicializaciones nativas indeterminadas, entradas runtime obligatorias y límites de la API actual. Los puntos principales para el orquestador son:

1. obtener `previous_timestamp` real; para una sesión nueva, usar `initial_use_min_correction_interval=false` con la evidencia de borrado previo ya exportada;
2. proporcionar reloj, controller, anticheat, física y transformación reales;
3. filtrar las gates anteriores al timestamp hasta que el runtime tenga un hook apropiado;
4. ampliar posteriormente el flag mutable de corrección grande si se necesita fidelidad después de la configuración inicial;
5. alimentar las correcciones con todos sus campos reales;
6. difundir el `ReplicatedMovement` autoritativo mediante el transporte existente.

La ausencia de cualquiera de estos datos impide la respuesta correspondiente; no se convierte en aceptación ni en una corrección ficticia.

## 13. Integración posterior del orquestador

El runtime ya incorpora dos límites que este informe dejó originalmente pendientes:

- `PositionEvaluation.use_min_correction_interval` actualiza el flag mutable en cada evaluación. `WorldPositionFrame.large_correction` aporta la clasificación real; fuerza o modo distinto activan el intervalo corto, error pequeño selecciona el largo y PositionSkipped no cambia el flag. El constructor sigue usando false para un CMC nuevo.
- `MovementBackend.pre_timestamp_gate` se ejecuta antes del reloj/timestamp. `WorldMoveEventState.pre_timestamp_gates` contiene virtual+0x5e0 y CMC+0x8a bit0 por contenido/slot. Un cierre devuelve PreTimestampGateClosed sin timestamp_decision ni mutaciones; el reloj queda diferido hasta la primera gate abierta.

Además, `WorldMovement::commit` usa ahora `WorldCharacters::set_movement_state`. La igualdad world_location==ReplicatedMovement.location dejó de ser una guarda: una posición replicada relativa puede diferir de la posición de mundo. Las correcciones siguen exigiendo location igual al mundo autoritativo y velocity igual a ReplicatedMovement.linear_velocity, además de sus datos base/bone reales. Las pruebas temporales cubrieron intervalos30/60ms, gates cerradas/abiertas y reconciliación+corrección con world[100,200,300] y replicated[10,20,30].

## 14. Timestamp previo indeterminado representado sin valor ficticio

La integración posterior cambió `TimestampState.previous_timestamp` y `SessionPredictionInit.previous_timestamp` a `Option<f32>`, e `is_old_move` a `Option<bool>`. Una sesión nueva puede comenzar con previous=None; si el primer movimiento se rechaza, is_old_move=None porque el valor nativo no quedó determinado. La primera guarda siempre fija previous=Some(T), por lo que las comprobaciones siguientes ya calculan el flag. Una sesión restaurada admite Some(valor). Las decisiones de aceptación, deriva y commit no cambian y no se sustituye previous por cero.

La sonda integrada comprobó primer rechazo, primera aceptación, duplicado tras commit, restauración y construcción con BaseGame/DefaultGame reales. Resultado: UNKNOWN PREVIOUS TIMESTAMP CHECKS PASSED; archivos temporales eliminados.
