# Productor físico parcial para `ServerMovePacked`

## Resultado

Se creó `server/src/movement_physics.rs`, std-only y con `#![forbid(unsafe_code)]`. No se modificaron los archivos prohibidos ni se registró el módulo.

La entrega contiene operaciones ejecutables demostradas para:

1. resolver `ClientLoc` a mundo en rutas unbased y based;
2. derivar suelo/caída desde modo y UpdatedComponent;
3. producir el flag y código de transición OP de aceleración;
4. aplicar el filtro base de Z;
5. clasificar y ejecutar el máximo de aceleración, exigiendo la semilla real de `RSQRTSS` para la rama de clamp;
6. calcular la entrada analógica `CMC+0x28c`;
7. decidir la llamada OP a `PerformMovement` y la aceleración visible durante esa llamada.

No se cerró una ruta móvil completa, incluso sin root motion. `PerformMovement`, `CalcVelocity`, `PhysWalking`, `PhysFalling`, suelo y colisión siguen siendo necesarios para producir el `AuthoritativeMovement` posterior a `+0x950`. Por tanto, este módulo todavía no construye por sí solo un `WorldMoveEventState` completo ni activa movimiento UDP.

## 1. Orden nativo de `0x1434d4400`

El virtual `+0x9c8` ejecuta, cuando el componente está activo:

```text
+0x9d0                     0x1434efa40: flags de modo
CharacterOwner+0x848      0x1434d29b0: gates temporales del owner
+0x920 OP                 0x1416349b0: raw acceleration y notificación
  -> base                 0x1434c7da0: filtro Z
+0x6f0                    0x1434d0360: CMC+0x1a0 max acceleration
                           clamp de CMC+0x22c/+0x230/+0x234
+0x5a8 OP thunk           0x141634950 -> 0x1434c6fc0
                           entrada analógica CMC+0x28c
+0x950 OP                 0x14164d370
  -> base                 0x1434d68c0 PerformMovement
```

Después puede ejecutar pasos de root motion y depuración de transformación. La nueva posición y velocidad no existen antes de la rama `+0x950`; la preparación de aceleración entregada no es una integración de movimiento.

Las direcciones y el uso de cada cuerpo están en `address-evidence.tsv`.

## 2. Resolución completa de `ClientLoc`

### 2.1 Selección unbased/based

`0x1434a5c40` considera movimiento basado solo si el puntero base existe y `base+0x14f == 2`. `is_movement_base` reproduce esa condición. `ClientMovementBase` distingue ausencia, componente no válido y base válida.

En `0x1434e2850`:

- unbased llama `0x1435ff750`;
- based obtiene un anchor mediante `0x1434a33b0` y suma ese anchor a `ClientLoc`.

### 2.2 Unbased y origen de mundo

`0x1435ff750` copia el vector cuando CMC es nulo o el global `0x1462acec8 <= 0`. En otro caso pasa `World+0x5b8` a `0x1435ff650`.

El helper vuelve a copiar si el global es menor o igual a cero o el `FIntVector` es cero. Si no:

```text
resolved.x = ClientLoc.x - f32(origin.x)
resolved.y = ClientLoc.y - f32(origin.y)
resolved.z = ClientLoc.z - f32(origin.z)
```

Las conversiones son `CVTDQ2PS` y las restas `SUBSS`. El valor empaquetado de `0x1462acec8` y del vector cero global está exportado en `native/constants.tsv`; el código exige el estado runtime y no presupone que nunca cambie.

`resolve_unbased_client_location` implementa todas estas ramas.

### 2.3 Base, hueso y socket

En `0x1434a33b0`:

1. si el número de hueso es cero y `FName` es None, se usa la transformación del actor base;
2. si el virtual `+0x448` dice que el socket no existe, también se usa el actor base;
3. si existe, `0x143531530` invoca `+0x428` y copia la posición del socket.

`BasedBoneState` exige el resultado None, el número, la existencia y, solo para socket existente, la posición real de `+0x428`. Si esa posición falta, devuelve `MissingSocketWorldLocation`.

`based_anchor_location` cierra la selección/fallback. `resolve_client_location` realiza la suma final y devuelve directamente el array apropiado para `WorldPositionFrame.resolved_client_location`.

No se infiere ningún socket desde el mapa ni se extraen trazas de Agolith.

## 3. Suelo y caída

Los dos virtuales usados por el filtro base quedaron identificados por instrucciones:

```text
+0x570 = 0x1434d2710  ground
                       mode 1 o 2 && UpdatedComponent != null
+0x568 = 0x1434d2480  falling
                       mode 3 && UpdatedComponent != null
```

`movement_ground_state(movement_mode, updated_component_present)` calcula ambos desde `CMC+0x168` y la presencia real de `CMC+0xb0`. `prepare_server_acceleration_for_mode` los conecta al filtro en el orden nativo ground → falling.

## 4. Preparación OP/base de aceleración

### 4.1 Flag y notificación OP

`0x1416349b0` guarda la aceleración recibida en `CMC+0xce4..+0xcec`. Para cada componente:

```text
absolute = from_bits(bits(component) & 0x7fffffff)
nonzero = absolute > 0.0001
```

El epsilon es `0x38d1b717`. La comparación es `COMISS` + `JA`, por lo que NaN y el epsilon exacto no activan el flag.

El nuevo flag se guarda en `CMC+0xce1`. El código de transición es:

```text
0  false -> true
1  true  -> false
2  sin cambio
```

`ServerAccelerationPreparation` devuelve el vector raw, el flag, el código y el vector filtrado. La entrega al listener vivo `CMC+0xc60` queda para la integración; el módulo no fabrica ese objeto.

### 4.2 Filtro Z base

`0x1434c7da0` conserva el vector completo si:

- `UCOMISS(0,z)` es igual o desordenado; o
- ni ground ni falling son verdaderos.

En otro caso conserva X/Y y escribe Z positiva cero. Por eso NaN Z sigue la ruta raw.

### 4.3 Máximo de aceleración

`0x1434d0360` lee el máximo de `CMC+0x1a0`; es una estadística real que el productor debe suministrar.

`limit_acceleration` reproduce la clasificación:

```text
si !(max >= 0.0001):             Zero
magnitude = x*x + y*y + z*z
si !(magnitude > max*max):       Preserve(input)
en otro caso:                     Clamp(...)
```

Esto cubre NaN max → Zero y NaN magnitude → Preserve, siguiendo `COMISS/JNC/JBE`.

Para `Clamp`, el nativo ejecuta `RSQRTSS` y dos iteraciones Newton-Raphson. `apply_acceleration_clamp` reproduce todo lo posterior a la instrucción de hardware:

```text
half = 0.5 * magnitude
r1 = seed + seed * (0.5 - half * seed * seed)
r2 = r1 + r1 * (0.5 - half * r1 * r1)
scale = r2 * max
output = input * scale
```

La semilla debe ser el resultado real de `RSQRTSS(magnitude)`. No se sustituye por `1.0 / sqrt`, porque eso cambiaría los bits y el comportamiento de la instrucción original.

### 4.4 Entrada analógica

`0x1434c6fc0`, alcanzado por el thunk OP `0x141634950`, calcula:

```text
si !(magnitude > 0) o !(max > 1e-8):  +0
input = SQRTSS(magnitude) * (1 / max)
si !(input >= 0):                     +0
si no:                                MINSS(input, 1)
```

`analogue_input` implementa esas ramas, incluida la relación infinito/infinito → NaN → cero. El valor corresponde a `CMC+0x28c` y se calcula sobre la aceleración ya limitada.

## 5. Wrapper OP `+0x950`

`0x14164d370` no llama la física base si `CMC+0xf68 > 0`. En otro caso consulta:

- `0x143a679e0`, que depende de los objetos de mundo `+0x38/+0xe0` y su virtual `+0x378`;
- `0x141632130`, que depende de los objetos OP `+0xc68/+0xc50/+0xc60`, sus estados y contadores.

Esos resultados son entradas `world_gate` y `op_gate`.

La rama de supresión se activa si:

```text
!op_gate || (world_gate && z distinto de cero ordenado)
```

Antes de llamar la base escribe un qword cero en `CMC+0x22c`, es decir **solo X/Y**. Z permanece intacta. Después restaura la aceleración original. `op_perform_movement_call` devuelve `Skip` o `Call([x,y,z])` con la aceleración visible durante la llamada base; no modifica el estado persistente.

La notificación posterior `CMC+0xbb0/+0xbb4` no forma parte de este helper y queda documentada como integración pendiente.

## 6. Por qué no hay una ruta básica móvil completa

La ausencia de root motion simplifica el predicado `0x1434a5da0` cuando `CharacterOwner+0x280` es nulo, pero no elimina `0x1434d68c0`.

La ruta base todavía ejecuta actualización de estado, scoped movement, velocidad, `StartNewPhysics` y pasos posteriores. `0x1434ea960` exige delta mínimo `1e-6`, iteración menor que `CMC+0x54`, componente activo y `UpdatedComponent+0x408 == false`; después selecciona:

```text
modo 0  sin virtual de física
modo 1  +0x858 = 0x1434d9b50 PhysWalking
modo 2  +0x860
modo 3  +0x748 = 0x1434d73c0 PhysFalling
modo 4  +0x870
modo 5  +0x868
modo 6  +0x878
```

Los cuerpos exportados muestran:

- `PhysWalking`: 675 instrucciones;
- `PhysFalling`: 1051 instrucciones;
- `CalcVelocity` base: 638 instrucciones;
- `CalcVelocity` OP: cancelaciones, impulso y listener adicionales;
- `NewFallVelocity`: integración de dirección, velocidad terminal y proyección.

Walking/falling incluyen subdivisión temporal, fricción/estadísticas, normalizaciones, suelo, sweeps y colisión. `WorldCharacters` no conserva todos esos estados. Sustituir esta parte por `location += velocity * delta` omitiría operaciones nativas y no se hizo.

En consecuencia, todavía falta para `WorldSimulationStep.authoritative`:

1. resultado real de `CalcVelocity` o su implementación completa;
2. velocidad de caída cuando aplique;
3. floor/traces/colisión y navegación;
4. estado final de transformación, velocidad, rotación y flags;
5. pasos posteriores de `PerformMovement`.

`indeterminate-fields.tsv` enumera también las estadísticas y objetos OP necesarios.

## 7. API entregada

Archivo: `server/src/movement_physics.rs`.

Puntos de entrada principales:

```text
resolve_client_location                 ClientLoc -> resolved_client_location
resolve_unbased_client_location         ruta unbased completa
based_anchor_location                   actor base/socket
movement_ground_state                   modo -> ground/falling
prepare_server_acceleration             flag/transición/filtro Z
prepare_server_acceleration_for_mode    helper desde CMC+0x168
limit_acceleration                      Zero/Preserve/Clamp
apply_acceleration_clamp                NR con seed RSQRTSS real
analogue_input                          CMC+0x28c
op_perform_movement_call                Skip o aceleración para base
```

El productor puede usar `resolve_client_location` directamente al llenar `WorldPositionFrame`. Para simulación, puede preparar la aceleración y entrada analógica, pero debe devolver un error antes de construir `WorldSimulationStep.authoritative` mientras no tenga el resultado real de `+0x950`.

Las estructuras y datos requeridos están detallados en `api.tsv`; las fórmulas ordenadas y NaN están en `algorithms.tsv`.

## 8. Vectores y verificación

`vectors.tsv` contiene los casos de origen de mundo, base/socket, modos, epsilon, notificaciones, clamp, entrada analógica y gates OP.

La semilla de hardware usada para magnitude 25 fue:

```text
RSQRTSS(25) = 0x3e4cc800 = 0.19998169
```

Para `[3,4,0]`, max `0.5`, las dos iteraciones producen:

```text
bits = [0x3e999999, 0x3ecccccc, 0x00000000]
     = [0.29999998, 0.39999998, 0.0]
```

Verificación temporal con copia del crate bajo `server/target/agent-movement-physics-check`:

```text
14 pruebas de movement_physics: 14 passed, 0 failed
otros targets del crate: build y tests correctos
doc-tests: correctos
```

También pasaron:

```text
cargo test  # servidor original
rustfmt --edition 2024 --check src/movement_physics.rs
```

La sonda independiente de `RSQRTSS` se usó solo para generar vectores, no forma parte del módulo. Se eliminaron `agent-movement-physics-check` y `agent-movement-physics-probe`, incluidas fuentes, ejecutables, PDB y targets.

No se ejecutó Paragon ni UI. `verification.tsv` resume los resultados.

## 9. Evidencia Ghidra

Se usó:

```text
proyecto: ghidra/parallel-project/OverprimeParallel
programa: /ParagonClient-Win64-Shipping.exe
-noanalysis -readOnly
JAVA_HOME=C:\Program Files\Android\openjdk\jdk-21.0.13.1
```

`native/summary.tsv` cataloga 29 cuerpos, todos `ok`: simulación, overrides OP/base, aceleración, entrada analógica, `PerformMovement`, `StartNewPhysics`, walking, falling, `CalcVelocity`, caída y resolución ClientLoc/base/socket.

También se exportaron:

- `native/base-vtable.tsv` y `native/op-vtable.tsv`, slots `0x480..0x9d0`;
- `native/constants.tsv`;
- `native/references.tsv`;
- decompilados e instrucciones por dirección;
- `scripts/ExportMovementPhysics.java`;
- `ghidra-export.log`.

El archivo read-only descartó los cambios al terminar. No se descargaron dependencias ni se modificaron locks.

## 10. Integración posterior

Para cerrar el productor completo hace falta implementar o suministrar los resultados reales de física y colisión antes de preparar el snapshot. Hasta entonces, el uso correcto de esta entrega es:

- producir `resolved_client_location` con estado real;
- preparar aceleración y entrada analógica;
- propagar errores de datos ausentes;
- no marcar `WorldSimulationStep.authoritative` como disponible ni afirmar movimiento UDP activo.

El orquestador podrá registrar el módulo y conectar estas funciones sin cambiar los backends existentes.
