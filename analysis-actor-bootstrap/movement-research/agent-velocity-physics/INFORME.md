# `CalcVelocity` base y postproceso OP

## Resultado

Se creó `server/src/velocity_physics.rs`, std-only y con `#![forbid(unsafe_code)]`. No se editaron los archivos prohibidos ni se registró el módulo.

La entrega contiene:

- helpers independientes para gates, fricción, velocidad máxima, normalización, braking, integración y clamp;
- `calc_velocity_unrequested`, que cierra de principio a fin la ruta base con `ApplyRequestedMove=false`, `bForceMaxAccel=false` y sin virtual posterior `+0xb10`;
- `op_calc_velocity_post`, que cierra las cancelaciones y el impulso OP posteriores a la llamada base.

No se implementó `PerformMovement`, ningún sweep ni integración de posición. La salida es velocidad, no un `AuthoritativeMovement` completo. No se afirma movimiento UDP activo.

## 1. Cobertura y rutas rechazadas

La ruta base ejecutable exige explícitamente:

```text
requested_move_applied = false
force_max_acceleration = false
post_velocity_update = false
```

Si alguna no se cumple:

```text
UnsupportedRequestedMove
UnsupportedForceMaxAcceleration
UnsupportedPostVelocityUpdate
```

Esto evita omitir los efectos de:

- `0x1434befa0`, `ApplyRequestedMove`, exportado con 189 instrucciones;
- la rama `CMC+0x1f1 bit1`, que reescribe aceleración y analogue input;
- el virtual posterior condicionado por `CMC+0x389 bit0x10`.

Las gates tempranas se evalúan antes de estos errores y devuelven velocidad sin cambios, como el retorno nativo.

## 2. Gates y velocidad máxima

### 2.1 Retorno temprano

`calc_velocity_skipped` reproduce:

```text
!component_active
has_anim_root_motion                         CMC+0xa80
!(delta_time >= 0x358637bd = 1e-6)
owner_present && owner_byte_f0 == 1
                 && component_byte_389 >= 0  comparación signed
```

La comparación de delta usa `COMISS/JC`: NaN también salta. La condición de owner corresponde al contexto `CharacterOwner+0xf0` y `CMC+0x389`.

La fricción se prepara con `MAXSS(friction,+0)`, no con `f32::max`.

### 2.2 Min analog y límites

`0x1434d0530` devuelve `CMC+0x1a4` para modos 1, 2 y 3; para los demás devuelve cero positivo. `min_analog_speed` exige el valor configurado real.

`effective_max_speed` conserva separados los dos límites nativos:

```text
integration_limit = MAXSS(max_speed * analogue_input,
                          minimum_analogue_speed)
effective_limit   = MAXSS(integration_limit, requested_speed)
```

En la ruta sin requested move, `requested_speed` es el cero inicializado antes de `+0x6a0`; el cuerpo falso no escribe la salida. La distinción importa porque la integración final consulta `integration_limit`, no el máximo con requested speed.

### 2.3 Exceso de velocidad

`0x14350f870` hace:

```text
max = MAXSS(max_speed, 0)
threshold = max * max * 0x3f8147ae  ; 1.01
exceeding = |velocity|² > threshold ; COMISS/SETA ordenado
```

`is_exceeding_max_speed` fija el factor `1.01` exportado de `0x1450d2e74`. NaN en la comparación devuelve false.

`MaxSpeed` sigue siendo una entrada real del virtual `+0x410`. No se sustituyó por un atributo de héroe supuesto.

## 3. Normalización y fricción

### 3.1 `safe_normal`

La normalización común conserva el orden nativo:

1. si `UCOMISS(magnitude,1)` es igual o desordenado, devuelve el vector original;
2. si `magnitude < 1e-8` o la comparación ordenada no alcanza el mínimo, devuelve cero;
3. en otro caso necesita la semilla real de `RSQRTSS` y ejecuta dos iteraciones Newton-Raphson.

El primer paso implica que magnitude NaN sigue la ruta raw. La rama normalizada devuelve `MissingRsqrtSeed` si no hay semilla; no se usa `1.0 / sqrt` como sustituto.

### 3.2 Fricción con aceleración

`friction_velocity` implementa la ruta no nula y no overmax:

```text
direction = SafeNormal(acceleration)
speed     = SQRTSS(|velocity|²)
factor    = MINSS(delta_time * friction, 1)
velocity  = velocity - (velocity - direction * speed) * factor
```

Las restas/multiplicaciones se realizan por componente en el orden exportado. El seed solo se consulta si la dirección realmente necesita normalización no unitaria.

## 4. Braking `0x1434c0610`

`apply_velocity_braking` reproduce el helper completo exportado, con las entradas runtime:

- velocidad inicial;
- delta y fricción seleccionada;
- braking deceleration;
- active/root motion para su gate independiente;
- `CMC+0x1a8`, braking friction factor;
- `CMC+0x1b0`, braking substep;
- seed de normalización solo si hace falta.

### 4.1 Factor y dirección

```text
deceleration = MAXSS(braking_deceleration, 0)
factor = MAXSS(MAXSS(CMC+0x1a8,0) * friction, 0)
```

Si factor y deceleration son cero según `UCOMISS`, retorna la velocidad original.

Con deceleration distinta de cero:

```text
direction = SafeNormal(velocity)
braking = direction * -deceleration
```

La fricción entra como sign flip del factor mediante la máscara `0x80000000`.

### 4.2 Substeps

Constantes exportadas:

```text
0x145371ea0 = 0x3c5a740e = 0.013333334  minimum
0x144501db4 = 0x3d4ccccd = 0.05         maximum
```

El cap es el clamp nativo de `CMC+0x1b0`. En cada iteración:

```text
step = remaining
       si remaining <= cap o es desordenado o friction_factor == 0
step = MINSS(remaining * 0.5, cap)
       en otro caso

remaining -= step
velocity = ((velocity * -factor) + braking) * step + velocity
```

Se conserva la velocidad inicial para el dot de reversa. Si el dot es menor o igual a cero o desordenado, el resultado es cero. El bucle continúa mientras `remaining >= 1e-6` ordenado.

### 4.3 Parada

Al terminar:

```text
|velocity|² <= 0.0001 o desordenado       -> zero
con deceleration y |velocity|² <= 100
                   o desordenado          -> zero
```

`100.0` viene de `0x1444fa2d4 = 0x42c80000`.

Si la ruta necesita settings y no están presentes, devuelve `MissingBrakingConfig`. La gate de velocidad cero retorna antes de exigir settings, como el helper nativo retorna antes de leerlos.

## 5. Recuperación overmax, fluid e integración

### 5.1 Después de braking

`recover_overmax_after_braking` solo reemplaza la velocidad cuando:

- antes se excedía el máximo;
- después de braking la velocidad quedó por debajo del máximo;
- `old_velocity dot acceleration > 0` ordenado.

Entonces devuelve `SafeNormal(old_velocity) * effective_max_speed`. En los demás casos conserva el resultado de braking.

### 5.2 Fluid

`apply_fluid_braking` implementa:

```text
velocity *= 1 - MINSS(delta_time * friction, 1)
```

solo cuando `fluid=true`.

### 5.3 Integración y clamp

`integrate_velocity` calcula primero el nuevo máximo:

```text
new_max = |velocity| si currently_exceeding
new_max = integration_limit en otro caso
```

Después:

```text
integrated = velocity + delta_time * acceleration
```

y aplica el clamp nativo:

- `new_max < 0.0001` o NaN: cero;
- `|integrated|² <= new_max²` o desordenado: conserva;
- si excede: semilla `RSQRTSS`, dos iteraciones y escala a `new_max`.

La API devuelve también el máximo usado para que el productor pueda auditar la rama overmax.

## 6. Ruta base estrecha completa

`calc_velocity_unrequested` conecta los subpasos en el orden de `0x1434c1f70`:

1. early gates;
2. rechazo de rutas no implementadas;
3. clamp de fricción;
4. min analog y límites;
5. zero acceleration con `UCOMISS` por componente;
6. overmax inicial;
7. braking + recuperación, o fricción;
8. fluid;
9. si la aceleración no es cero, integración y clamp;
10. omite requested acceleration porque la ruta exige requested move falso.

`CalcVelocityInput` exige velocidad, aceleración preparada, delta, fricción, fluid, braking deceleration, MaxSpeed, min analog configurado, analogue input, modo y settings reales cuando se alcanza braking.

`CalcVelocityRsqrtSeeds` separa:

```text
friction_direction
braking_direction
recovery_direction
integration_clamp
```

Las opciones solo se consultan en las ramas correspondientes. No hay seeds ni estadísticas neutras por defecto.

Para separate braking friction (`CMC+0x1f0 bit0`), el valor `CMC+0x1ac` es opcional en la estructura pero obligatorio cuando el flag está activo; su ausencia devuelve `MissingSeparateBrakingFriction`.

## 7. Override OP `0x141630fe0`

El override llama primero a la función base y puede notificar al listener `CMC+0xc60` mediante `0x1416c1e00`. El listener es integración externa; el módulo cierra la aritmética posterior.

### 7.1 Cancelación pendiente

Si `CMC+0xce0 != 0`:

- pone el flag a false;
- devuelve velocidad cero;
- retorna antes de contadores e impulso;
- conserva el impulso restante sin consumirlo.

### 7.2 Contadores

Calcula con wrapping de 32 bits:

```text
CMC+0xc78 - CMC+0xca4 > 0 signed
```

Si es positivo, reemplaza la velocidad base por cero. Después todavía puede ejecutarse el impulso y sobrescribirla.

### 7.3 Impulso

Estado:

```text
CMC+0xcd0/+0xcd4/+0xcd8  impulse_velocity
CMC+0xcdc                impulse_remaining
```

Para `remaining > 0` ordenado:

```text
consumed = SQRTSS(|impulse_velocity * delta_time|²)
```

Si `!(remaining >= consumed)` —incluida la rama desordenada—:

```text
ratio = remaining / consumed
velocity = impulse_velocity * ratio
remaining = 0
cancel_pending = true
```

En otro caso:

```text
remaining -= consumed
velocity = impulse_velocity
```

`op_calc_velocity_post` devuelve la velocidad y el nuevo `OpVelocityState`, incluidos flag y remaining. El vector de impulso y contadores se conservan.

## 8. Datos que siguen fuera de la ruta general

`indeterminate-fields.tsv` detalla todas las entradas. Los bloqueos principales para un `CalcVelocity` general son:

1. `ApplyRequestedMove` activo, con su velocidad solicitada, virtual `+0x7b0` y requested acceleration;
2. fuerza máxima de aceleración y su fallback de dirección;
3. virtual posterior `+0xb10`;
4. getters runtime `MaxSpeed`/`MaxAcceleration` como datos reales;
5. dispatch del listener OP.

Estos casos producen errores o entradas explícitas; no se omiten silenciosamente.

Para movimiento completo todavía hacen falta las etapas externas de `PerformMovement` y colisión. Este módulo no produce posición ni ReplicatedMovement.

## 9. API y vectores

Archivo: `server/src/velocity_physics.rs`.

Puntos de entrada principales:

```text
calc_velocity_skipped
clamp_friction
min_analog_speed
effective_max_speed
is_exceeding_max_speed
safe_normal
friction_velocity
apply_velocity_braking
recover_overmax_after_braking
apply_fluid_braking
integrate_velocity
clamp_velocity_to_max_size
calc_velocity_unrequested
op_calc_velocity_post
```

`api.tsv` documenta datos y errores. `algorithms.tsv` conserva las fórmulas ordenadas. `vectors.tsv` contiene las entradas y resultados verificados, incluidos NaN, seeds, substeps y cancelaciones.

Ejemplos cerrados:

```text
fricción:  velocity[0,5,0], acceleration[1,0,0],
           delta0.25, friction0.8 -> [1,4,0]
ruta base: mismo caso + integración -> [1.25,4,0]
impulso:   impulse[3,4,0], delta1, remaining10
           -> velocity[3,4,0], remaining5
parcial:   impulse[2,0,0], delta1, remaining1
           -> velocity[1,0,0], remaining0, cancelPending=true
```

## 10. Verificación

Sonda temporal `rustc --test` bajo `server/target/agent-velocity-physics-check`:

```text
23 tests passed
0 failed
```

Cobertura:

- early gates y delta NaN;
- MAXSS/MINSS y velocidad máxima;
- `safe_normal` unit/tiny/NaN/seed;
- fricción y fluid;
- braking simple, substeps, stop y datos ausentes;
- recuperación overmax;
- integración y clamp;
- ruta base estrecha, skip y errores de rutas no implementadas;
- cancelación OP, contadores, impulso completo/parcial/NaN.

También pasaron:

```text
cargo test  # servidor original
rustfmt --edition 2024 --check src/velocity_physics.rs
```

Se eliminaron la sonda, sus ejecutables/PDB y el `rlib` temporal. No hay tests permanentes.

No se ejecutó Paragon ni UI. `verification.tsv` contiene el resumen.

## 11. Evidencia Ghidra

Se usó:

```text
proyecto: ghidra/parallel-project/OverprimeParallel
programa: /ParagonClient-Win64-Shipping.exe
-noanalysis -readOnly
JAVA_HOME=C:\Program Files\Android\openjdk\jdk-21.0.13.1
```

`native/summary.tsv` contiene siete cuerpos `ok`:

```text
0x1434c1f70 base CalcVelocity
0x141630fe0 OP CalcVelocity
0x1434befa0 ApplyRequestedMove
0x1434d0530 GetMinAnalogSpeed
0x14350f870 IsExceedingMaxSpeed
0x1434c0610 ApplyVelocityBraking
0x1434d68c0 PerformMovement context
```

También se exportaron vtables `0x400..0x9d0`, constantes, referencias, decompilados e instrucciones. `scripts/ExportVelocityPhysics.java` reproduce la exportación final.

Un intento amplio para decompilar también los getters MaxSpeed se desvió a `0x143234970`; se canceló y se sustituyó por la exportación reducida completada. MaxSpeed permanece como entrada runtime. El proyecto read-only descartó los cambios en la exportación final.

No se descargaron dependencias ni se modificaron locks.
