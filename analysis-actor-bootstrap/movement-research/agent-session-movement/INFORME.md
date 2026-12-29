# Configuración y backend de sesión para movimiento

## Resultado

Se creó `server/src/session_movement.rs`, std-only y sin unsafe. Contiene:

- constantes OP verificadas de CDO;
- loader de capas INI `BaseGame → DefaultGame → dedicated overrides`;
- construcción de `MovementRuntimeConfig`, `PredictionState` y `MovementValidator` sin `Default`;
- snapshot independiente de ownership ACK66;
- adaptador `MovementBackend` con referencias acotadas a reloj, controller, simulación y posición externos.

No se usan `42`, `96`, cero ni uno como sustitutos de datos desconocidos. Los ceros/unos utilizados en la construcción inicial tienen escritura explícita en el constructor nativo o en INI.

## 1. Valores cerrados

### CDO de `UOPCharacterMovementComponent`

```text
MinTimeBetweenTimeStampResets                         240.0  0x43700000
NetworkMinTimeBetweenClientAckGoodMoves                0.06  0x3d75c28f
NetworkMinTimeBetweenClientAdjustments                 0.06  0x3d75c28f
NetworkMinTimeBetweenClientAdjustmentsLargeCorrection  0.03  0x3cf5c28f
```

La ventana de timestamp es el campo `CMC+0x4d0`; `0x1434b9a0a` escribe un qword cuyo dword alto también deja `last_drift_reset_server_time` en cero. Los tres intervalos OP se escriben en `0x1415bcee0`, cuerpo al que salta el thunk `0x141acdc80`.

Los tiempos iniciales de respuesta son:

```text
CMC+0x26c last_ACK_server_time        -1.0  ; 0x1434b97c0
CMC+0x270 last_correction_server_time -1.0  ; 0x1434b97ca
```

`use_min_correction_interval` no es una constante de sesión: corresponde al flag mutable `CMC+0x1f2 bit0`, usado por el pump para elegir el intervalo de corrección grande. Por eso `from_packaged_ini` exige `initial_use_min_correction_interval` y `from_parts` permite proporcionar toda la configuración explícitamente.

### INI efectivo empaquetado

`BaseGame.ini` y `DefaultGame.ini` están extraídos localmente en `agent-movement-levels/ini/`. Después de aplicar DefaultGame:

```text
MaxMoveDeltaTime                                      0.125
bMovementTimeDiscrepancyDetection                     true
bMovementTimeDiscrepancyResolution                    true
MovementTimeDiscrepancyMaxTimeMargin                  0.25
MovementTimeDiscrepancyMinTimeMargin                 -0.25
MovementTimeDiscrepancyResolutionRate                 1.0
MovementTimeDiscrepancyDriftAllowance                 0.0
bMovementTimeDiscrepancyForceCorrectionsDuringResolution true
```

DefaultGame cambia detection/resolution/force desde false en BaseGame. El loader conserva el orden de capas y deja que una capa dedicated sobrescriba solo las claves presentes.

Los `Game.ini` y `Engine.ini` instalados en `AppData/Local/Overprime/Saved/Config/WindowsClient` no contienen overrides para estas claves; se comprobaron también como última capa en la sonda.

`MaxClientSmoothingDeltaTime=0.50`, `MoveRepSize=42.0` y otros valores del mismo INI no se asignan a campos que no los consumen.

## 2. Constructor de predicción `0x1434d0f10`

El constructor perezoso se obtiene de `CMC+0x140 vtable+0x30`, entrada `0x145371930`.

Cierra:

- `current_timestamp+0x60 = 0`;
- `accumulated_delta+0x68 = 0`;
- `last_smoothing_server_time+0x74 = 0`;
- `force_position_error+0x80 bit0 = false`;
- `smoothing_total+0x84 = 0`, `smoothing_average+0x88 = 0`;
- fixed flag `+0x8c = false` y `+0x90/+0x94 = 0`;
- `last_ACK/correction = -1` desde CMC;
- contadores y flags OP `+0xf30/+0xf38/+0xf48/+0xf78` inicializados por el CDO OP.

`time_scale+0x7c` comienza en `0.125` y, si existe GameNetworkManager, se sustituye por `GNM+0x280`, correspondiente a `MaxMoveDeltaTime`. El loader toma ese valor de las capas INI.

`last_server_time+0x08` y `prediction+0x98` reciben `World+0x5a0` cuando el mundo existe. `SessionPredictionInit.world_server_time` es por tanto obligatorio y no se reemplaza por cero.

`previous_timestamp+0x64` no tiene escritura en el constructor exportado. `SessionPredictionInit.previous_timestamp` exige el valor del estado real en lugar de inventar su inicialización.

## 3. Valores estrictamente runtime

No hay un valor fijo demostrable para:

- `GameState virtual +0x648`: delta del tick;
- `CharacterOwner+0x98`: dilatación del owner;
- `World+0x5a0` durante ticks posteriores;
- controller nativo `+0xd20`;
- gates/física de simulación;
- posición, estadísticas, reconciliación y snapshots;
- flag mutable de corrección grande.

`SessionClockBackend` los solicita por evento/respuesta. `SessionClockState` permite conectar snapshots independientes y devuelve:

```text
Unavailable("session_world_clock")
Unavailable("session_response_server_time")
```

cuando el dato no está presente.

La configuración empaquetada queda probada; no se capturó ni se reinició una sesión native dedicated para afirmar que ningún Blueprint/código runtime cambia esos valores después del CDO/INI.

## 4. API de configuración

- `op_native_character_movement_config()`: devuelve los cuatro valores OP verificados.
- `load_game_network_movement_config(base, default, overrides)`: parsea solo la sección `[/Script/Engine.GameNetworkManager]`, sufijos `f/F`, comentarios `;` y booleanos true/false. Las claves ausentes o valores inválidos producen `SessionConfigError` con clave/línea.
- `SessionMovementConfig::from_packaged_ini(...)`: combina CDO OP, INI y flag inicial explícito.
- `SessionMovementConfig::from_parts(...)`: admite una configuración runtime completa obtenida externamente.
- `SessionMovementConfig::build_runtime(channel, SessionPredictionInit)`: crea `SessionRuntime { runtime, smoothing }` sin defaults.

El módulo no lee archivos por sí mismo: el llamador decide qué INI cargar y en qué orden.

## 5. ACK66 y ownership

`SessionOwnership::from_session_apis` recibe los resultados acotados de las APIs ya existentes:

```text
GameConnection::local_pawn_plan()
GameConnection::local_pawn_acknowledged()
GameConnection::server_acknowledge_possession()
```

No conserva `&GameConnection`. Copia `actor_net_guid`, `pawn_channel` y acknowledged. Cuando acknowledged=true, exige que ACK66 exista y que su Pawn sea exactamente `NetObjectReference::mapped(actor_net_guid)`; un simple NetGUID coincidente con export flags distintos no basta.

`from_parts` permite obtener el mismo snapshot desde otro backend y valida NetGUID par no nulo y canal `1..=1023`.

Sin ownership reconocido o con canal incorrecto, `SessionMovementBackend`:

- devuelve `ControllerDecision::Rejected` sin consultar el controller externo;
- devuelve `simulation_allowed=false`;
- devuelve `PositionBackendDecision::Skip`;
- rechaza llamadas directas a simulate/reconcile/snapshot con `session_ownership_ack66` o `session_ownership_channel`.

Con ownership válido, el controller nativo sigue siendo obligatorio: ACK66 no se convierte en `ControllerDecision::Accepted` por sí solo.

## 6. Adaptador sin ciclos de borrow

`SessionMovementBackend<'a,'b,'c,'d>` contiene referencias independientes y de vida acotada a:

- `SessionClockBackend`;
- `SessionControllerBackend`;
- `SessionSimulationBackend`;
- `SessionPositionBackend`.

Ownership y smoothing son valores copiados. No contiene `WorldCharacters`, `GameConnection` ni `MovementRuntime`; se crea para una operación y se descarta, permitiendo después prestar `session.runtime` y los estados externos sin autorreferencias.

`time_smoothing_config` devuelve el snapshot proporcionado al construir el adaptador. Para aplicar un cambio runtime de smoothing se construye el siguiente adaptador con el nuevo snapshot mediante `SessionMovementConfig::from_parts` o actualizando el valor pasado a `new`.

Los traits externos devuelven `MovementBackendError` sin sustituir errores por estados válidos.

## 7. Verificación

Sonda temporal `rustc --edition=2024` bajo `server/target`:

- CDO: bits y valores `240/.06/.06/.03`;
- INI Base/Default, override dedicated y Game/Engine instalados;
- claves ausentes, float inválido y bool inválido;
- construcción completa del estado inicial con world time y previous timestamp explícitos;
- ACK66 correcto, ausente, Pawn incorrecto, NetGUID/canal inválidos;
- bloqueo de movimiento sin ACK66;
- ACK66 válido pero controller nativo ausente;
- aceptación completa con controller externo, gate de simulación false, posición y reconciliación externas y ACK autoritativo;
- forwarding de errores y estados de reloj independientes.

Resultado: `ALL SESSION MOVEMENT CHECKS PASSED`.

También pasaron `rustfmt --check` y `cargo test` (build y todos los targets/doc-tests, 0 tests permanentes).

La exportación Ghidra principal terminó correctamente y produjo `native/summary.tsv` y el constructor de predicción. Los reintentos complementarios para volver a exportar cuerpos OP ya disponibles en investigaciones anteriores encontraron el proyecto compartido bloqueado; `ghidra-export-retry-lock.log` conserva ese límite. No se alteraron locks ni proyectos.

## 8. Límites de integración

1. `GameConnection/main` debe leer o recibir los INI y suministrar `world_server_time` y `previous_timestamp` reales al crear el runtime.
2. Debe implementar reloj por tick, controller nativo, simulación/física, posición/estadísticas, reconciliación y snapshots. `WorldCharacters` puede aportar estado autoritativo, pero no rellena esos datos ausentes.
3. `use_min_correction_interval` queda fijado en `MovementRuntimeConfig` por la API actual de `movement_runtime.rs`; si el flag nativo cambia durante la sesión, se necesita una ampliación posterior para actualizarlo sin reinicializar el runtime.
4. La configuración CDO/INI no demuestra ausencia de mutaciones Blueprint/runtime; para una sesión ya avanzada se debe usar `from_parts` con snapshots reales.
5. El transporte saliente sigue fuera de este módulo.

Los valores y su procedencia están resumidos en `config-values.tsv` y los casos de prueba en `session-config-vectors.tsv`.
