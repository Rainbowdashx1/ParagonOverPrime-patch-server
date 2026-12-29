# Subpasos de `PhysWalking`, suelo y sweeps

## Resultado

Se creó `server/src/walking_physics.rs`, módulo independiente, std-only y con `#![forbid(unsafe_code)]`. Contiene 20 puntos de entrada para aritmética y predicados cerrados de `PhysWalking`, `FindFloor`, `ComputeGroundMovementDelta` y `CharacterFloorSweep`.

El módulo exige velocidad posterior a `CalcVelocity`, delta, estadísticas, cápsula, flags y hits como entradas. No contiene una fórmula de desplazamiento `location += velocity * delta`, no fija `MAX_STEP_HEIGHT`, fricción o gravedad y no fabrica normales, hit locations ni tolerancias.

No se cerró el cuerpo completo de `PhysWalking`. El bloqueo concreto está en la ejecución de `MoveAlongFloor`/`StepUp`/`StepDown` y sus consultas al mundo: sin `MoveUpdatedComponent`, PhysX y el estado runtime de componentes no existe una nueva posición real que pueda seguir procesándose. Por tanto, esta entrega no activa movimiento UDP ni afirma colisión Agolith funcional.

No se modificó `movement_physics.rs`, ningún archivo prohibido, `Cargo.toml` ni locks. Tampoco se duplicó `CalcVelocity` ni se exportaron `SkillComponent` o habilidades.

## 1. Mapa nativo y corrección de roles

La vtable base y OP comparte estos métodos de walking/suelo:

| Slot | Dirección | Rol demostrado | Uso |
|---|---|---|---|
| `+0x6c0` | OP `0x141630fe0` | `CalcVelocity` | Externo; trabajo de otro agente |
| `+0x708` | `0x1434eafd0` | `StepDown` | Exportado; no implementado |
| `+0x7d0` | `0x1434c4340` | `StepUp` | Callback externo en ledge |
| `+0x7d8` | `0x1434d00d0` | `CheckLedgeDirection` | Implementado con callback |
| `+0x7e0` | `0x1434c4270` | `HandleWalkingOffLedge` | Exportado |
| `+0x848` | `0x1434d29b0` | `IsWalkable` | Predicado implementado |
| `+0x888` | `0x1434c77d0` | `ComputeGroundMovementDelta` | Implementado |
| `+0x890` | `0x1434d3f00` | `MoveAlongFloor` | Bloqueo de posición |
| `+0x898` | `0x1434d51a0` | Virtual de walking | Exportado, sin nombre forzado |
| `+0x8a0` | `0x1434d3960` | `MaintainHorizontalGroundVelocity` | Implementado |
| `+0x8c0` | `0x1434d2a80` | `IsWithinEdgeTolerance` | Implementado |
| `+0x8c8` | `0x1434cb6f0` | `FindFloor` | Subpasos implementados |
| `+0x8d8` | `0x1434c7050` | `CharacterFloorSweep` | Requests y distancia implementados |
| `+0x8e8` | `0x1434cc390` | Wrapper de shape sweep | Backend externo |
| `+0x8f8` | `0x1434e6d10` | Perch/edge predicate | Exportado |
| `+0x900` | `0x1434e6e40` | Landing predicate | Implementado |
| `+0x908` | `0x1434c7ba0` | `ComputeFloorDist` | Exportado |

`0x1434d00d0` no es la proyección de rampa: prueba `[Delta.Y,-Delta.X,0]` y su opuesto mediante `StepUp`. La proyección usada por `MoveAlongFloor` es `0x1434c77d0`. Los nombres del export final reflejan esta distinción.

Las direcciones de cada bloque y su uso están en `address-evidence.tsv`; `native/summary.tsv` contiene 41 cuerpos, todos con estado `ok`.

## 2. Lazo temporal y delta de `PhysWalking`

### 2.1 Time tick

En `0x1434d9d2b..0x1434d9d5f`, después de incrementar la iteración:

```text
timeTick = remainingTime
si remainingTime > CMC+0x29c && nextIteration < CMC+0x2a0:
    timeTick = MINSS(remainingTime * 0.5, CMC+0x29c)
timeTick = MAXSS(timeTick, 0x14450f9e8)  // 1e-6
```

`simulation_time_step` recibe todos los campos runtime y conserva el orden SSE, incluidos NaN y empates.

### 2.2 Delta y cero

`0x1434d9f1a..0x1434d9f81` calcula `Delta = Velocity * timeTick`. La prueba de cero aplica máscara `0x7fffffff` a cada componente y sólo declara no-cero si alguna supera `0.0001` mediante `COMISS/JA`. `is_zero_walking_delta` reproduce también el caso NaN.

`walking_delta` sólo construye la entrada nativa de movimiento; no cambia la transformación del personaje.

### 2.3 Recuperación de tiempo con posición real

Después de `MoveAlongFloor`, si el componente pasa a caída, `0x1434da6a5..0x1434da724` calcula:

```text
deltaLength = SQRTSS(Delta.Y² + Delta.X² + Delta.Z²)
si deltaLength > 0.0001:
    horizontal = SQRTSS((current.Y-old.Y)² + (current.X-old.X)²)
    fraction = MINSS(horizontal * (1 / deltaLength), 1)
    remaining += (1 - fraction) * timeTick
```

`recover_remaining_time_after_fall` exige la posición posterior al sweep. `ledge_transition_remaining_time` cubre el bloque distinto de `StartFalling` (`0x1434ea860`): usa `>=0.0001` y devuelve remaining cero por debajo del umbral. Las transiciones de modo y `StartNewPhysics` quedan fuera.

### 2.4 Velocidad posterior al desplazamiento

`velocity_from_displacement` reproduce `(current-old)*(1/timeTick)` y devuelve `None` fuera del gate temporal `timeTick>=1e-6`. Los gates de ground/root motion/flags que rodean ese bloque en `PhysWalking` pertenecen al orquestador.

`ledge_adjustment_velocity` reproduce el ajuste devuelto por `CheckLedgeDirection` dividido por time tick. El nativo también hace `remaining += timeTick`; esa mutación se documenta y no se oculta en el helper.

## 3. Velocidad horizontal y rampa

### 3.1 `MaintainHorizontalGroundVelocity`

`0x1434d3960` conserva la magnitud 3D y proyecta la velocidad a XY. Si Z es cero ordenado o NaN, retorna sin cambios. Si `CMC+0x387 bit0` está activo, sólo escribe Z positiva cero.

En la rama normal:

```text
xySquared = X² + Y²
magnitude = SQRTSS(Z² + xySquared)
si xySquared != 1:
    si xySquared < 1e-8: dirección = [0,0,0]
    en otro caso:          dirección XY *= refinedRSQRT(xySquared)
output = dirección * magnitude
```

El nativo ejecuta `RSQRTSS` y dos iteraciones Newton-Raphson. El módulo exige la semilla hardware real y devuelve `MissingRsqrtSeed` si la rama la necesita. No sustituye la instrucción por `1.0/sqrt`.

### 3.2 `ComputeGroundMovementDelta`

La proyección de `0x1434c77d0` sólo entra si:

```text
ImpactNormal.Z < 0.9999
ImpactNormal.Z > 0.0001
Normal.Z > 0.0001
floorIsLineTrace == false
IsWalkable(hit) == true
```

Calcula:

```text
projected.Z = -((Delta.X*ImpactNormal.X
               + Delta.Y*ImpactNormal.Y
               + Delta.Z*ImpactNormal.Z) / ImpactNormal.Z)
projected.X = Delta.X
projected.Y = Delta.Y
```

Con `CMC+0x387 bit0` devuelve esa proyección directamente. En otro caso conserva la magnitud original del delta y normaliza la proyección con la misma secuencia `RSQRTSS`+Newton-Raphson. Las ramas `projectedSquared==1`, `<1e-8`, NaN y ceros con signo siguen las instrucciones.

Las constantes usadas están exportadas con bits en `native/constants.tsv`; no se eligió ninguna por semejanza con Unreal.

## 4. Walkable, perch y landing

`is_walkable_hit` reproduce `0x1434d29b0`: exige blocking y ausencia de initial overlap, descarta `ImpactNormal.Z<0.0001` ordenado y compara con el floor Z efectivo.

`effective_walkable_floor_z` cubre los modos del override de superficie:

```text
0/ausente: CMC+0x164
1:         MINSS(cachedOverrideZ, CMC+0x164)
2:         MAXSS(cachedOverrideZ, CMC+0x164)
3:         2.0
```

El valor cacheado debe proceder del objeto de superficie ya inicializado por `0x1434c4210`; no se asigna por nombre de material.

`CMC+0x1dc` se mantiene separado de `CMC+0x164`. El primero alimenta `GetPerchRadiusThreshold`:

```text
radius = MINSS(scale.Y,scale.X) * capsuleRadius
setting = MAXSS(CMC+0x1dc,0)
candidate = radius-setting
result = 0.11 si candidate<0.11 o desordenado
result = MINSS(candidate,radius) en otro caso
```

`is_valid_landing_spot` reproduce `+0x900`: `max(CMC+0x1dc,0)>0.15`, flags válidos y, cuando se comprueba perch, distancia XY entre `ImpactPoint` y `Location` estrictamente fuera del radio calculado. No se inventan esos puntos.

## 5. Requests de suelo y procesamiento de hits

### 5.1 Setup de `FindFloor`

`floor_sweep_setup` usa:

```text
base = 2.4001 si IsMovingOnGround
base = -2.4 en otro caso
sweepDistance = MAXSS(base + CMC+0x154, 2.4)
scaledRadius = MINSS(scale.Y,scale.X)*capsuleRadius
scaledHalfHeight = scale.Z*capsuleHalfHeight
```

No hay un valor de `MAX_STEP_HEIGHT` incorporado: `CMC+0x154` es entrada obligatoria.

### 5.2 Cápsula inicial y retry

`capsule_floor_trace` genera el request geométrico de `CharacterFloorSweep`:

```text
First:
  shapeOffset = (halfHeight-fullRadius) * 0.100000024
  shapeRadius = sweepRadius
  shapeHalfHeight = halfHeight-shapeOffset

Retry:
  shapeRadius = MAXSS((sweepRadius-0.15)-0.0001,0)
  shapeOffset = (halfHeight-fullRadius) * 0.9
  shapeHalfHeight = MAXSS(shapeRadius,halfHeight-shapeOffset)

traceLength = shapeOffset + maxSweepDistance
end = location - Z*traceLength
```

El retry nativo se considera cuando el primer hit es initial overlap o falla `IsWithinEdgeTolerance`; si la primera consulta no produce hit, sigue el fallback de línea. La orquestación completa y las condiciones de previous floor no se presentan como cerradas.

`is_within_edge_tolerance` reproduce `max(radius-0.15,0.15010001)` y una comparación estricta de distancia XY al cuadrado.

### 5.3 Distancia de floor desde hits reales

Para cápsula:

```text
floorDist = hit.Time*traceLength-shapeOffset
floorDist = MAXSS(-MAXSS(fullRadius,2.4),floorDist)
walkable = blocking && !startPenetrating && IsWalkable
           && !(floorDist>maxSweepDistance)
```

Para línea:

```text
traceLength = halfHeight+lineDistance
end.Z = location.Z-traceLength
si hit.Time>0:
    floorDist = MAXSS(-MAXSS(fullRadius,2.4),
                      hit.Time*traceLength-halfHeight)
```

`line_floor_hit_sample` devuelve `None` para Time cero/negativo/NaN. Con un hit de Time positivo conserva `floorDist` aunque el resultado sea `walkableFloor=false`.

`TraceHit` es un tipo de movimiento independiente. No se reutilizan `TraceRequest`, `ClassifiedHit` ni `ClassifiedTrace` de spawn.

### 5.4 Límite del backend

Los requests anteriores no son resultados de colisión. La ruta nativa continúa por:

```text
0x1434ebdf0  wrapper world capsule/shape/line
0x1434b5f80  world shape sweep
0x1434b4d00  world line sweep
```

Además se necesitan `InitCollisionParams`, object type, rotación, filtros, actores ignorados y los `FHitResult` completos. El backend debe suministrar hits reales o un error; un array vacío por falta de mundo no es válido.

## 6. Punto exacto de bloqueo de `PhysWalking`

El módulo llega hasta preparar time tick, delta, ajuste de rampa y operaciones de suelo con datos reales. El cuerpo completo se bloquea en `MoveAlongFloor` (`0x1434d3f00`):

1. llama `ComputeGroundMovementDelta`;
2. ejecuta `MoveUpdatedComponent` (`0x143516240`) con el `UpdatedComponent` y su rotación;
3. procesa blocking/initial overlap, impactos y posibles segundos movimientos;
4. puede ejecutar `StepDown`, `SlideAlongSurface` y actualizaciones de velocidad;
5. devuelve al lazo de `PhysWalking`, que consulta falling/swimming, vuelve a `FindFloor` y puede hacer ledge, based movement o `StartNewPhysics`.

`StepUp` y `StepDown` tienen sus propios sweeps y scoped movement. `FindFloor` además conserva cache de base, copia `FFindFloorResult` y puede ejecutar `ComputeFloorDist`. Esos objetos y resultados no existen en las estructuras actuales del servidor.

Por eso no se devuelve una localización nueva ni un `AuthoritativeMovement`. Completar esa ruta requiere el backend de movimiento/colisión y la orquestación de los cuerpos exportados, además del resultado de `CalcVelocity` y de los pasos posteriores de `PerformMovement`.

## 7. API y vectores

`api.tsv` describe entradas, salidas y errores de cada función. Los tipos principales son:

```text
Vec3, Capsule, TraceHit
WalkableSlopeOverride, CapsuleFloorAttempt
CapsuleFloorTrace, LineFloorTrace, FloorSweepSetup, FloorHitSample
WalkingPhysicsError / RsqrtOperation
```

`vectors.tsv` contiene casos de tiempo, NaN, ledge, velocidad, rampa, slope, perch, edge tolerance, requests First/Retry y hits aceptados/rechazados. Las semillas de prueba son resultados `RSQRTSS`, no valores obtenidos con una raíz exacta.

## 8. Verificación y limpieza

- Exportación final Ghidra: 41/41 funciones `ok`, proyecto `ghidra/parallel-project/OverprimeParallel`, `-noanalysis -readOnly`; el log confirma que se descartaron cambios.
- `rustfmt --edition 2024 --check server/src/walking_physics.rs`: correcto.
- Compilación standalone con `rustc --crate-type lib --emit metadata`: correcta.
- Sonda temporal principal: 65 comprobaciones, todas correctas.
- Sonda final sobre los nombres y requests First/Retry: correcta.
- `cargo test --manifest-path server/Cargo.toml`: falló por un error ajeno en `server/src/game.rs:1261`, inicializador de `PawnSnapshot` sin `skill_component_net_guid`. No se modificó esa área.
- Se eliminaron `server/target/agent-walking-physics-check` y todas sus fuentes, ejecutables, PDB y RMeta. No hay tests permanentes.
- No hubo descargas, dependencias, Paragon ni UI.

`verification.tsv` resume los comandos. `ghidra-export.log`, `scripts/ExportWalkingPhysics.java` y `native/` conservan la evidencia reproducible.
