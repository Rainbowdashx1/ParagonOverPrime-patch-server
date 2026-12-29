# Transform de `DynamicActorSpawn` y modelo de `FirstSpawn`

## Resultado

Queda cerrada la serialización **por defecto** del cliente analizado para los cuatro campos de transform:

- `Archive+0x54 EngineNetVer = 17`; se usa la rama `>=13`, que incluye el bit `Quantize` después del bit de presencia de cada vector presente.
- `net.QuantizeActorLocationOnSpawn = 1`; Location usa enteros cuantizados a una decimal.
- Rotation usa `0x141d0aea0`: Pitch, Yaw y Roll, cada uno con bit de presencia y un `uint16` cuando su valor comprimido no es cero.
- Scale y Velocity tienen sus flags de presencia a cero en los vectores de Point1/Point6; restauran `(1,1,1)` y `(0,0,0)` respectivamente.

Se generaron dos payloads completos de exports + `DynamicActorSpawn`, uno para el ROOT de Point1 y otro para el ROOT de Point6. Ambos miden **663 bits/83 bytes**, superan lectura inversa y consumo exacto y están en `transform-vectors.tsv`. `transform-validation.tsv` contiene la comprobación independiente.

También quedó implementado y ejecutado un modelo de `FirstSpawn` para la llamada normal de `JoinBattle`, con RNG, validez de puntos, equipos, reglas 0/1/2 y ajuste inyectados. La tabla de 21 escenarios está en `first-spawn-simulation.tsv`.

Esto no fija un único transform runtime para una sesión: el punto depende del orden mezclado, RNG y actores presentes; cuando hay un `OP_Character` para el ajuste, Location final también depende de colisión del mundo. Point1 y Point6 son ejemplos ROOT validados, no una afirmación de selección runtime.

## 1. Versión, flags y CVars

`0x141d773f9` llama al getter `0x141d4a1b0` y guarda su resultado en `Archive+0x54`. El getter devuelve el dword en `0x145dee2e0`, cuyo valor es **17** (`linear-final-helpers.tsv:12-13`, `analysis-network-version/accessors/141d4a1b0.c` y `analysis-network-version/version-data.tsv:2`).

En `0x1437600b0`:

```text
hasVector = SerializeBits(...,1)
si hasVector=0: vector=default; terminar
si EngineNetVer<13: Quantize=1, sin bit adicional
si EngineNetVer>=13: Quantize=SerializeBits(...,1)
si Quantize=0: tres float32
si Quantize=1: Precision + tres enteros acotados
```

El `TEST byte ptr [Archive+0x28],0x02` distingue el writer cuantizado `0x1434b64c0`. La máscara es **0x02**, no `0x20000`; Rotation confirma además que el bit `0x01` de ese mismo byte distingue la lectura.

| Global | CVar | Byte inicial | Uso en estos vectores |
|---|---|---:|---|
| `0x145e425ac` | `net.QuantizeActorLocationOnSpawn` | 1 | Location presente, modo cuantizado |
| `0x1462bb79d` | `net.QuantizeActorScaleOnSpawn` | 0 | Scale ausente; no añade datos |
| `0x145e425ad` | `net.QuantizeActorVelocityOnSpawn` | 1 | Velocity ausente; no añade datos |

Nombres y ayudas están en `cvar-strings.tsv`; bytes iniciales en `transform-globals-qwords.tsv`. Los call sites cargan esos bytes en `R9B` (`linear-targeted-instructions.tsv:266-303`). Los vectores usan estos defaults. Una configuración externa que cambie `net.QuantizeActorLocationOnSpawn` a 0 exige regenerar Location como tres floats; ese override runtime no fue leído.

## 2. Vector cuantizado

El writer `0x1434b64c0` multiplica XYZ por `10.0f`, redondea a entero y calcula Precision a partir del mayor valor absoluto. La forma equivalente para valores válidos es:

```text
M         = max(abs(round(X*10)),abs(round(Y*10)),abs(round(Z*10)))
Precision = max(1,min(24,bit_length(M)))-1       // bit_length(0)=0
Bias      = 1 << (Precision+1)
Max       = 1 << (Precision+2)
wireXYZ   = round(XYZ*10)+Bias
```

`Precision` se serializa con `SerializeInt(value,24)`. Cada componente usa `SerializeInt(component,Max)`. El receptor reconstruye:

```text
XYZ = (wireXYZ-Bias)*0.1f
```

Para Point1/Point6, **Precision=17**, Bias=262144 y Max=524288. Cada componente ocupa 19 bits; Precision ocupa 5 bits. Con presencia y modo, Location ocupa:

```text
1 + 1 + 5 + 3*19 = 64 bits
```

La rama raw alternativa ocupa `1+1+3*32=98 bits` y conserva exactamente los bits float32. La sonda verificó esa rama por separado, pero no es la elegida por el CVar Location por defecto. Para `EngineNetVer<13`, la ausencia del bit de modo daría 63 bits en estos ejemplos; tampoco es la rama del cliente con versión 17.

Evidencia: `linear-writer-and-gamestate.tsv:1-176`, `instructions-vector-conditional.tsv` e `instructions-vector-helpers.tsv`.

## 3. Rotation

`0x141d04690` llama a `0x141d0aea0`. El orden de memoria y serialización es:

```text
+0x0 Pitch
+0x4 Yaw
+0x8 Roll
```

Por eje, el writer calcula un `uint16` equivalente a `round(angle*(65536/360)) & 0xffff`, escribe un bit indicando si ese valor es distinto de cero y, si lo es, escribe los 16 bits. El receptor multiplica por `360/65536` (`instructions-rotator-codec.tsv`). Las constantes exportadas están en `codec-constants.tsv`.

Point1/Point6 tienen Pitch=0 y Roll=0. Por tanto:

```text
hasRotation = 1
Pitch: presente=0
Yaw:   presente=1 + uint16
Roll:  presente=0
```

Incluyendo `hasRotation`, son **20 bits**.

| Punto | Yaw original | Yaw uint16 | Pitch/Yaw/Roll decodificados |
|---|---:|---:|---|
| Point1 | -90.00005 | `0xc000` / 49152 | `0,270,0` |
| Point6 | +90.000114 | `0x4000` / 16384 | `0,90,0` |

El rotador no conserva los floats originales bit a bit. `270` representa la orientación equivalente a `-90`, pero se documenta el valor decodificado real.

## 4. Vectores Point1/Point6

Se conservaron los primeros **576 bits** del payload estructural previo: exports de clase/paquete y referencias Actor=8, Level=5, Class=23. Esos GUID son los mappings locales sintéticos del plan padre.

Después se escriben:

| Campo | Bits | Contenido |
|---|---:|---|
| Location | 64 | presencia=1, Quantize=1, Precision=17, XYZ |
| Rotation | 20 | presencia exterior + ejes comprimidos |
| Scale | 1 | presencia=0; default `(1,1,1)` |
| Velocity | 1 | presencia=0; default `(0,0,0)` |
| InitialContent | 1 | vacío |
| **Total con prefijo** | **663** | 83 bytes, padding físico cero |

| Punto | Equipo | XYZ original | enteros X/Y/Z | XYZ decodificado |
|---|---:|---|---|---|
| Point1 | 1 | `-830.5717,15898.364,2100` | `253838,421128,283144` | `-830.60004,15898.4,2100` |
| Point6 | 2 | `628.3101,-15891.615,2100` | `268427,103228,283144` | `628.3,-15891.601,2100` |

`input_location_hex_le` reproduce exactamente el hex ROOT extraído del mapa. `decoded_location_hex_le` muestra la pérdida real de la cuantización. Los payloads hex completos están en `transform-vectors.tsv`; no incluyen cabecera de bunch, paquete UDP ni datagrama Oodle.

## 5. Modelo ejecutable de `FirstSpawn`

### Ámbito normal

`JoinBattle` llama a `0x141a58d60` con los argumentos de colisión/tipo especiales en cero. El modelo cubre esa ruta normal de dedicated y no la rama de tutorial ni el caso `param_5==2`.

El constructor real `AOP_GameState 0x1417506f0` escribe `word [GameState+0x350]=0x0100` en `0x141750797`. Por tanto:

```text
GameState+0x350 HeroSpawnZoneSelectionRule = 0
GameState+0x351 GameTeamRule               = 1
```

Los CDO `OP_GameStateBP` y `OP_GameStateBP_NewAgora` no serializan un override de `HeroSpawnZoneSelectionRule` (`linear-writer-and-gamestate.tsv:192-213` y sus tablas de propiedades). La regla inicial examinada es **0**.

### Mezcla y reglas 0/1

La llamada inicial a `0x141a41050` usa depth=0. El modelo reproduce su heap sort aleatorio; cada comparación inyectada consume un `rand()` y equivale a:

```text
(rand() & 0x7fff) < 16384
```

Para cada punto mezclado:

1. Descartar candidatos marcados inválidos por las comprobaciones nativas.
2. Regla 0: exigir `Point+0x248 TeamNum == equipo solicitado`.
3. Regla 1: no filtrar por equipo.
4. `0x1416f6130 -> 0x1416f6a10` copia sin filtro `UnitManager+0x280`, cantidad en `+0x288`. El score es la distancia XY al actor más cercano de esa lista.
5. Con actores, ganar el mayor score; los empates conservan el primer punto mezclado. Distancia cero sigue siendo un actor encontrado.
6. Sin actores, el flag de encontrado es falso y score=0 para todos; cada candidato válido sustituye al anterior. Gana el **último válido** del orden mezclado.

Si no hay candidato válido, el modelo devuelve ausencia de punto. La función nativa toma su fallback en `0x141a591e2`; no sustituye ese caso por un ROOT de Point ni por coordenadas cero inventadas.

### Regla 2

`0x141735ad0` ya quedó modelado:

1. Recorrer `SpawnerManager+0xd0`, cantidad `+0xd8`.
2. Devolver inmediatamente el primer punto con `Point+0x23c == Team`.
3. Si no hay coincidencia, reunir los puntos con `Point+0x23c == 0`.
4. Si hay libres, elegir:

```text
index=min(trunc((rand()&0x7fff)*count*(1/32767)),count-1)
```

   y escribir `Point+0x23c=Team` en el elegido.
5. Si no hay libres pero la lista no está vacía, devolver el primer elemento.
6. Lista vacía: null.

`Point+0x23c` es el estado usado por esta regla y no se confunde con `Point+0x248 TeamNum` de la regla 0. La constante está verificada en `rule2-constants.tsv`.

### Transform final y ajuste

`0x141603e30` no siempre devuelve directamente el ROOT:

- `0x141704ba0` recorre `UnitManager+0x270`, cantidad `+0x278`; el callback `0x1415f8170` busca un `OP_Character` (`character-class-string.tsv`).
- Si no encuentra Character, devuelve el ROOT completo.
- Si lo encuentra, prepara Start=ROOT.Location y End=ROOT.Location+Z150 y llama a `0x141733a70`. El resultado de Location depende de `0x141733bbb -> 0x141733c20` y del mundo de colisión.
- Rotation y Scale se conservan del ROOT en ambos casos.

El modelo permite inyectar ausencia de Character o el Location de salida de la traza. Las filas con actores de score pero sin datos de `UnitManager+0x270` marcan Location como `unresolved_root_or_adjusted`; no presuponen ROOT ni un ajuste concreto.

## 6. Resultados de simulación

`first-spawn-simulation.tsv` conserva órdenes, posiciones, scores y salidas. Casos principales:

| Escenario | Resultado |
|---|---|
| Sin actores, orden 1..10, equipo 1 | Point5 |
| Sin actores, orden 1..10, equipo 2 | Point10 |
| Sin actores, orden inverso, equipo 1 | Point1 |
| Un actor en Point1, equipo 1 | Point5, score XY `1413.4365` |
| Un actor en Point6, equipo 2 | Point10, score XY `1463.3568` |
| Dos actores en Point1/Point6 | Point5 equipo 1; Point10 equipo 2 |
| Empate sintético A/B | Primer punto mezclado |
| Último candidato inválido | Se conserva Point4; no se selecciona Point5 inválido |
| RNG inyectado 0, sin actores | Orden registrado, 44 llamadas; Point4 |
| RNG inyectado 32767, sin actores | Orden registrado, 24 llamadas; Point1 |
| Regla 2 con RNG 0 / 32767 | Primer / último libre y asignación de Team |
| Ajuste inyectado que conserva End | ROOT.Location+Z150; Rotation ROOT |

## 7. Verificación

Sonda temporal Rust std, sin dependencias:

```text
rustc --edition=2024 server/target/transform_probe.rs -o server/target/transform_probe.exe
server/target/transform_probe.exe .../transform
# transform probe: all assertions passed
```

Validador independiente de los archivos entregados:

```text
rustc --edition=2024 server/target/validate_transform_vectors.rs -o server/target/validate_transform_vectors.exe
server/target/validate_transform_vectors.exe .../transform
# independent transform validation: 2 vectors passed
```

Comprobaciones superadas:

- prefijo de 576 bits idéntico al estructural;
- Precision=17, enteros XYZ y uint16 de Rotation;
- Scale/Velocity/InitialContent ausentes;
- 663 bits leídos de 663 y padding cero en ambos payloads;
- raw float roundtrip bit-perfect en la rama alternativa;
- error Location cuantizada acotado y valores decodificados explícitos;
- cero/uno/varios actores, equipos 1/2, empates, invalidez, reglas 0/1/2, RNG y ajuste inyectado;
- aserciones de resultado para cada escenario, no sólo generación de tabla.

El análisis usó `analyzeHeadless -noanalysis -readOnly` en OverprimeParallel/OverprimeQuick. `LinearInstructions.java` conserva el exportador lineal usado para los tramos que el decompiler no terminó. La evidencia consolidada está en `serialization-evidence.tsv`.

## 8. Límites exactos para una sesión

Para calcular el transform final de una sesión hacen falta:

1. Orden original y validez de los `APoint_PlayerSpawn`, estado de RNG/semilla o la secuencia de resultados `rand()`.
2. Regla runtime y equipo.
3. Contenido/posiciones de `UnitManager+0x280/+0x288`.
4. Para regla 2, orden de `SpawnerManager+0xd0` y estados `Point+0x23c`.
5. Para el ajuste, resultado de `UnitManager+0x270/+0x278` y de la traza `0x141733c20` contra el mundo.
6. Cualquier override runtime de `net.QuantizeActorLocationOnSpawn` si se quiere describir una sesión configurada fuera de los defaults.

Sin esos datos se pueden enumerar resultados y validar el wire format, como hace este modelo, pero no elegir fielmente un Point ni su Location ajustada. Los vectores entregados son utilizables para los ROOT indicados con el codec por defecto; no se presentan como captura del servidor original ni como despliegue verificado en el cliente.
