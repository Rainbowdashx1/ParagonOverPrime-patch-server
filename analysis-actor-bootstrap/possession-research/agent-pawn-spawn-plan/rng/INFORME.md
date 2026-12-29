# CRT `rand()` para `FirstSpawn` y el orden de 25 candidatos

## Resultado

- `rand` y `srand` son imports de `API-MS-WIN-CRT-UTILITY-L1-1-0.DLL`, con slots IAT `0x1444b9bf8` y `0x1444b9c00`. El algoritmo y su estado no están implementados en el `.text` de `ParagonClient-Win64-Shipping.exe`.
- Hay una única llamada directa a `srand` localizada por el barrido completo de imports: `0x1408104a0`. En la rama general recibe los 32 bits bajos de un `QueryPerformanceCounter`; no existe una semilla estática recuperable para una sesión normal.
- `Deterministic` o `FixedSeed` fuerzan semilla CRT cero. `UseFixedTimeStep` por sí solo no lo hace. El bloque no consulta un modo dedicated ni contiene otra semilla para GameMode/GameState.
- La evidencia no cierra el generador externo. No se creó `server/src/spawn_rng.rs`: implementar la recurrencia habitual de MSVC sería una suposición ajena a las instrucciones de este ejecutable.
- Para la ruta nativa normal con 10 puntos, el sort consume entre 18 y 47 llamadas (18 valores de conteo posibles). Para la malla de 25 consume entre 48 y 255 (207 valores posibles). Son conteos variables, no desplazamientos fijos.
- Se encontraron dos discrepancias previas: `server/src/spawn.rs:248-251` ejecuta heap sort inmediatamente para los puntos, pero el nativo entra en introsort; además, `spawn.rs:317` usa `log2()`, mientras el thunk nativo `0x1443f7502` importa `logf`. No se editó ese archivo por la restricción de esta tarea.

## 1. Rutas reales de `rand`/`srand`

| Símbolo | Biblioteca importada | IAT | Evidencia |
|---|---|---:|---|
| `rand` | `API-MS-WIN-CRT-UTILITY-L1-1-0.DLL` | `0x1444b9bf8` | `crt-import-references.tsv`, `direct-rand-srand-calls.tsv` |
| `srand` | `API-MS-WIN-CRT-UTILITY-L1-1-0.DLL` | `0x1444b9c00` | mismos archivos |

Las llamadas de `0x141a41050`, `0x14171be00` y `0x141735ad0` usan ese mismo import `rand`; no son `FRandomStream` ni otro RNG de Unreal. El decompilado de la inicialización está en `decompiled-crt/14080f4e4.c`; los argumentos exactos se conservan en `seed-core.instructions.tsv`.

El barrido de ramas directas y referencias RIP no encontró un thunk interno que materialice otro generador. `rng-address-references.tsv` tampoco muestra una copia del slot mediante `MOV`/`LEA`. Como los símbolos `rand`/`srand` son externos, Ghidra no tiene cuerpo que decompilar para ellos dentro de este programa.

## 2. Semilla e inicialización

Las instrucciones `0x140810401–0x1408104a8` implementan, para el estado CRT:

```text
seed = 0
other_seed = 0
si no Deterministic y no rama_fixed interna y no FixedSeed:
    QueryPerformanceCounter(&counter)
    seed = low_u32(counter)
    QueryPerformanceCounter(&counter2)
    other_seed = low_u32(counter2)

srand(seed)                               // 0x1408104a0
otro_rng_init(other_seed)                  // 0x141c710d0; no es el CRT de spawn
```

La lectura exacta de las ramas es:

- `Deterministic`: salta a `0x140810491`, pone `EBX=0` y `EDI=0`; `MOV ECX,EBX` precede a `srand`.
- `FixedSeed`: llega al mismo bloque de ceros cuando `Deterministic` es falso.
- `UseFixedTimeStep`: activa su flag asociado, pero si `Deterministic` y `FixedSeed` son falsos continúa hasta las dos llamadas QPC.
- Sin esos conmutadores: `0x140810479` ejecuta QPC, `0x14081047f` toma el dword bajo y `0x14081049e–0x1408104a0` lo pasa a `srand`.

Los literales UTF-16 están en `seed-strings.tsv`. No hay un valor de semilla por defecto en GameMode o GameState: el único sitio `srand` está en la inicialización global que interpreta línea de comandos. Un proceso dedicated sin `Deterministic`/`FixedSeed` sigue la ruta QPC; la palabra dedicated no interviene en este bloque. Tampoco se encontró un segundo `srand` al construir `AOP_GameMode`, `AOP_GameState` o al entrar en `FirstSpawn`.

Con `FixedSeed` o `Deterministic`, la semilla inicial sí queda cerrada en cero, pero el estado al llegar al spawn sigue dependiendo de todas las llamadas anteriores.

## 3. Profundidad real de los sorts

Cada comparador aleatorio hace una llamada y evalúa:

```text
(rand() & 0x7fff) < 0x4000
```

En ambos sorts, la entrada convierte `count` a float, llama a `0x1443f7502`, duplica el resultado y lo trunca a entero. Ese thunk es:

```text
0x1443f7502: JMP qword ptr [0x1444b9708]
0x1444b9708: import logf de API-MS-WIN-CRT-MATH-L1-1-0.DLL
```

Fuentes: `log-helper.instructions.tsv` y las filas `logf` de `crt-import-references.tsv`. Por tanto:

```text
initial_depth = trunc(2 * logf(n)) = trunc(2 * ln(n))
initial_depth(10) = 4
initial_depth(25) = 6
```

Las instrucciones de conversión, llamada, duplicación y truncado están en `sort-depth.instructions.tsv`. El call site de puntos `0x141a59050–0x141a59057` carga `EDX=count`, `RCX=first` y llama directamente a `0x141a41050` (`first-spawn-sort-call.instructions.tsv`). `R8D=0` es el contexto del comparador, no una profundidad que sustituya ese cálculo.

## 4. Consumos dentro de la selección

La exploración exhaustiva de las ramas de partición, selection sort, heap fallback e introsort produjo:

| Etapa nativa | Entrada | Mínimo | Máximo | Todo `rand=0` | Todo `rand=32767` |
|---|---:|---:|---:|---:|---:|
| `0x141a41050` | 10 puntos, `ln`, depth 4 | 18 | 47 | 24 | 18 |
| `0x14171be00` | 25 candidatos, `ln`, depth 6 | 48 | 255 | 94 | 48 |

No todos los enteros dentro de los intervalos son alcanzables: hay 18 y 207 conteos distintos respectivamente. `consumption-vectors.tsv` conserva los conjuntos completos y los órdenes exactos para los vectores constantes. Estos vectores usan resultados CRT inyectados; no representan una semilla elegida.

La mezcla de puntos se ejecuta sobre los 10 actores antes del filtro por equipo, por lo que no se reducen a cinco consumos de lista para regla 0. La ordenación de la malla se ejecuta una vez sobre los 25 candidatos antes del primer barrido; aceptar temprano un impacto cambia el número de trazas, pero no el consumo del sort.

Consumos posteriores condicionados:

- Reglas 0/1: puntuar actores no llama a CRT `rand`.
- Regla 2 (`0x141735ad0`): añade exactamente una llamada si no encontró un punto ya asignado al equipo y existe al menos un punto libre. No consume si retorna por asignación existente o si no hay libres.
- Sin `OP_Character` para el ajuste: no se llama al sort de malla.
- Con `OP_Character`: se añade el sort completo de 25.

Así, para la ruta normal sin tutorial:

```text
reglas 0/1, sin Character: N10
reglas 0/1, con Character: N10 + N25
regla 2, sin Character:    N10 + R2
regla 2, con Character:    N10 + R2 + N25

N10 ∈ conjunto de 18 valores entre 18..47
N25 ∈ conjunto de 207 valores entre 48..255
R2  ∈ {0,1}, según el estado de SpawnerManager
```

## 5. Discrepancias con `spawn.rs`

### Mezcla inicial

`shuffle_initial` invoca heap sort inmediatamente. El nativo `0x141a41050` comienza con introsort depth 4 para 10 puntos y sólo usa heap como fallback de profundidad. El heap actual consume 24–44 y produce órdenes distintos:

```text
nativo ln depth 4, todo 0:      24 llamadas, orden 6,9,8,7,5,0,4,3,2,1
heap Rust actual, todo 0:       44 llamadas, orden 5,9,2,6,8,4,0,1,3,7
nativo ln depth 4, todo 32767:  18 llamadas, orden 5,1,2,3,4,0,6,7,8,9
heap Rust actual, todo 32767:   24 llamadas, orden 1,2,3,4,5,6,7,8,9,0
```

### Malla de 25

`random_intro_sort` calcula `(depth + depth) as i32` desde `log2()` y obtiene depth 9 para 25. El nativo usa `logf` y obtiene depth 6. Los vectores todo 0/todo 32767 coinciden en estos dos modelos, con 94/48 llamadas, pero el conjunto completo no: el modelo Rust actual tiene máximo 280 y 232 valores posibles; el nativo tiene máximo 255 y 207 valores posibles. El TSV conserva también el conjunto del modelo `log2` actual para separar ambos comportamientos.

Las correcciones de estos modelos requieren una tarea que permita editar `spawn.rs`; aquí sólo se documentan.

## 6. Consumos runtime que impiden fijar el desplazamiento

Hay cientos de sitios directos `rand` en el ejecutable. Dos ejemplos conectados con el flujo previo demuestran que no puede fijarse un índice absoluto desde la semilla:

1. **Secretos stateless.** `0x1437a57d0` siempre consume 64 valores para el secreto seleccionado. Si `param_1+0x50 == -1`, consume otros 64 antes para inicializar el segundo búfer: total 128 en esa rama. `0x14379dab0` entra en esta inicialización del componente de conexión. Fuentes: `analysis-unreal-handshake/decompiled-stateless-codec/1437a57d0.c:22-50` y `decompiled-packet-handler-init/14379dab0.c:49-79`.
2. **PID de solicitudes pendientes.** `0x141a4f670` consume al menos un valor por PID y repite mientras el entero generado ya exista en la tabla de solicitudes pendientes. Sus dos llamadores directos localizados son `0x141a716fe` y `0x141a71bb9`. Fuentes: `analysis-room-flow/decompiled-core/141a4f670.c:13-35` y `rng-address-references.tsv`.

Entre la mezcla de puntos y la malla, reglas 0/1 no añaden CRT; regla 2 puede añadir el consumo descrito. Antes de la mezcla de puntos quedan toda la inicialización, conexión y actividad runtime. Por tanto, incluso con semilla cero hace falta reproducir o medir todos esos consumos en el mismo contexto de estado CRT.

## 7. Entrada externa necesaria

Para elegir fielmente sin inventar aleatoriedad se necesita una de estas dos formas de entrada:

1. **Secuencia real de resultados `rand()`**, empezando inmediatamente antes de `0x141a41050`, para alimentar el `RandomSource` existente; o
2. **Generador verificado de la DLL CRT usada por la sesión y estado actual**, incluyendo el contexto al que pertenece ese estado. Si se parte de `srand`, hacen falta además la semilla QPC efectiva —o el flag que fija cero— y todos los consumos posteriores hasta el spawn.

Una recurrencia copiada de otra versión de Windows no satisface la condición de generador verificado. Capturar únicamente la semilla tampoco fija el orden por los consumos previos y por las ramas variables de los sorts.

## 8. Verificación y límites

Todos los análisis nuevos usaron `analyzeHeadless -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly` sobre `ghidra/parallel-project/OverprimeParallel`, con el JDK indicado. Los logs `ghidra-*.log` registran la apertura read-only.

Sonda temporal Rust std, sin dependencias:

```text
rustc --edition=2024 -A dead_code server/target/rng-consumption-probe.rs -o server/target/rng-consumption-probe.exe
server/target/rng-consumption-probe.exe analysis-actor-bootstrap/possession-research/agent-pawn-spawn-plan/rng/consumption-vectors.tsv
# native initial 10 ln depth4: min=18, max=47, distinct=18; native grid 25 ln depth6: min=48, max=255, distinct=207
```

La sonda:

- recorrió exhaustivamente los árboles de decisión de heap, partición, selection sort e introsort;
- comprobó `trunc(2*ln(10))=4` y `trunc(2*ln(25))=6`;
- usó una copia temporal del modelo Rust cambiando únicamente `log2()` por `ln()` para los vectores nativos;
- comparó el sort genérico temporal con `TraceRequest::for_point` en los vectores de 25;
- conservó separados los resultados nativos, el heap inicial actual y el modelo de malla `log2` actual.

No se ejecutó juego/UI, no se descargó contenido y no se reiniciaron servicios. Las fuentes, copias y binarios de la sonda se borraron. No se añadió código ni tests permanentes de producción porque el generador no quedó cerrado.

## 9. Actualización: recurrencia verificada en el CRT local

Se importó como datos `C:/Windows/System32/ucrtbase.dll` en `ghidra/crt-project/CrtRandom` y se decompilaron sus exports con Ghidra. `ucrt/rand-180020a60.c` demuestra:

```text
state = state * 0x343fd + 0x269ec3  (u32 wrapping)
output = (state >> 16) & 0x7fff
```

`ucrt/srand-180020d10.c` escribe la semilla directamente en el mismo estado del bloque por hilo. La recurrencia ya no procede de una suposición sobre otra versión del CRT.

`server/src/spawn_rng.rs` implementa `UcrtRandom` con semilla/estado explícitos, `reseed`, `skip` y `RandomSource`. Una sonda temporal cargó la DLL instalada mediante `LoadLibraryW`/`GetProcAddress` y comparó 1024 salidas para cada semilla `0`, `1`, `0x12345678` y `0xffffffff`: las 4096 comparaciones coincidieron. Primeras salidas:

```text
seed 0: 38, 7719, 21238, 2437
seed 1: 41, 18467, 6334, 26500
```

También coincidieron el estado tras skip257, reseed y el uso mediante `RandomSource`. La compilación completa y las pruebas offline pasaron. La semilla inicial y los consumos runtime anteriores al spawn siguen siendo entradas necesarias para reproducir una sesión concreta; el generador no fija ese desplazamiento por sí solo.
