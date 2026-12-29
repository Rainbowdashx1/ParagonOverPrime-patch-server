# Exports y primer campo discrepante: ChSequence

## Resultado

`0x1437749f0` **no puede marcar `bunch+0x29 bit0` con los exports NetGUID del primer PC bunch por su contenido actual**. El stream tiene marker 0, count 2, profundidad máxima 3, strings completos, sin checksums y 1425 bits exactos. Una referencia unresolved se registra/resuelve como pendiente sin marcar error de reader. NetField no se ejecuta.

El siguiente guarda sí revela una discrepancia demostrada: **las cuatro aperturas Actor llevan `ChSequence=1`, pero el primer fiable de cada canal independiente debe ser 987 en `peer56901`**. El array `InReliable/OutReliable` se siembra con la secuencia inicial de la sesión, no con cero. Con seed 986, wire 1 se extiende a 1025 y queda encolado; wire 987 se extiende a 987 y se despacha.

Se generó un vector corregido de 635 bytes que conserva header, exports, payloads y tamaño, y cambia únicamente los cuatro campos `ChSequence` a 987. El ordenador fiable real entrega los cuatro opens corregidos y deja pendientes los originales. La corrección está validada offline; no se ejecutó el cliente.

## 1. Qué hace `0x1437749f0`

Evidencia: `decompiled/1437749f0.c`, `export-reader.instructions.tsv` y `export-reader-tail.instructions.tsv`.

```text
si bunch ya tiene error: termina la lectura normal
lee marker:1 bit
  marker=1 -> 0x1437743b0 (NetField) y retorna
  marker=0 -> NetGUID
activa temporalmente NetGuidCache+0x152=1 (modo export)
lee count:u32
si count>2048: error
si no, decodifica count referencias mediante 0x14376b100
  detiene el bucle si bunch+0x29 bit0 queda a 1
restaura NetGuidCache+0x152
```

Condiciones de error relevantes:

- marker/count/flags/FString/checksum truncados;
- count mayor que 2048;
- profundidad recursiva mayor que 16;
- packed integer o lectura de string inválidos;
- en la rama NetField, además, modo de conexión incompatible y errores de su propio stream.

`0x14376b100` no marca error por el simple hecho de que un path todavía no produzca objeto: registra el mapping, intenta resolver mediante `0x1437695c0` y, si devuelve nulo, usa `0x14377b7d0` para dejarlo pendiente. Esto es distinto de un fallo de lectura.

Si alguna condición anterior pusiera el bit, `0x14358b860/0x14358b864` haría retornar el wrapper antes de `0x14358b030` y antes del bit de apertura. Un update posterior podría entonces contribuir a un NACK explícito por `0x14358b777`. **Ese test no se activa con este vector**; no hay cierre fatal en exports.

## 2. Exports concretos del PC

Traza completa: `pc-export-trace.tsv`.

```text
marker=0
count=2

export 0: nivel 5, flags 1
  outer mundo 7, flags 1
    outer paquete 9, flags 1
      outer 0
      path /Game/Maps/Agolith/LV_Agolith_P
    path LV_Agolith_P
  path PersistentLevel

export 1: clase 15, flags 1
  outer paquete 17, flags 1
    outer 0
    path /Game/InGame/Core/PlayerController/OP_PlayerControllerBP
  path OP_PlayerControllerBP_C
```

Posiciones y consumo:

| Elemento | Bits |
|---|---:|
| marker + count | 33 |
| cadena nivel 5/mundo 7/paquete 9 | 640 |
| cadena clase 15/paquete 17 | 752 |
| exports totales | 1425 |
| ActorNetGUID 4 | 8 |
| LevelNetGUID 5 | 8 |
| ActorClassNetGUID 15 | 8 |
| cuatro transform flags | 4 |
| payload total | 1453 |

No hay truncamiento, count excesivo, profundidad excesiva, flags desconocidos ni checksum. PC4 se lee después de exports en `SerializeNewActor`; no es una entrada de este stream. Nivel 5 y clase 15/paquete 17 tienen paths compatibles con los objetos recuperados y con el registro outer+path. No hay que modificar exports.

## 3. Primera discrepancia: secuencia fiable

`0x14358b7f0` procesa exports y después comprueba en `0x14358b8a8`:

```text
Bunch.ChSequence == InReliable[channel] + 1
```

Si no coincide, inserta el open en la cola fiable en vez de llamar inmediatamente a `0x14358b030`. Por tanto no se fija el bit de apertura ni se procesa spawn en ese momento.

`0x14374f6a0` inicializa:

```text
InReliable[]  = param_2 & 0x3ff
OutReliable[] = param_3 & 0x3ff
```

La evidencia previa del ordenador confirma que el relleno cubre los canales y que la semilla depende de la secuencia inicial (`incoming-rpc-research/agent-reliable/RESULTADO.md:21-25`). No es un cero universal.

Para `peer56901`:

```text
cookie -> initial_out_sequence = 3034
seed = 3034 & 0x3ff = 986
primer fiable esperado por canal = (986 + 1) & 0x3ff = 987
```

Control confirma la misma semilla: Challenge usa 987 y Welcome 988. Los canales Actor 1–4 son independientes de Control 0 y todavía no han consumido una secuencia; sus cuatro primeros opens deben usar 987.

Con la extensión modular nativa:

```text
wire 1, InReliable 986 -> secuencia extendida 1025 -> adelantado/pendiente
wire 987, InReliable 986 -> secuencia extendida 987 -> sucesor inmediato
```

`sequence-validation.tsv` demuestra además con `ReliableChannelReceiver::with_initial_sequence` real:

```text
original:  ready=0, pending=1  en canales 1/2/3/4
corregido: ready=1, pending=0  en canales 1/2/3/4
```

Ésta es la primera condición runtime incompatible demostrada por los valores de sesión. No hace falta invocar un cierre fatal para explicarla. El NACK explícito y el cierre fatal siguen siendo mecanismos distintos; exports no produjo ninguno de ellos.

## 4. Corrección mínima propuesta y vector

No se modificó producción. El cambio mínimo, en una tarea autorizada de producción, es:

1. Añadir `reliable_sequence: u32` a `encode_dynamic_actor_bunch` y `encode_world_settings_bunch`, sustituyendo el literal 1 de `server/src/game.rs:1237` y `:1249`.
2. Pasar ese valor desde `encode_initial_actor_bunches` a las cuatro aperturas.
3. En la llamada de `server/src/game.rs:1006`, calcular:
   ```rust
   (u32::from(initial_out_sequence(&self.cookie)) + 1) & 0x3ff
   ```
   y pasarlo a `encode_initial_actor_bunches`.
4. Usar el mismo valor para los cuatro primeros opens porque cada canal tiene su propio contador. No usar el contador actual de Control —en Join ya sería 989— ni incrementar un contador global entre canales Actor.

Vector: `corrected-plan-peer56901.hex`.

Validaciones de la sonda:

- Reconstruir el datagrama original antes de modificarlo produce igualdad byte por byte con la captura.
- El corregido conserva 635 bytes, PacketHeader, canales, exports, payloads y longitudes.
- Las cuatro secuencias cambian de 1 a 987.
- Los cuatro opens corregidos son sucesores inmediatos y se entregan una vez.
- No se ejecutó el cliente; el vector demuestra la corrección del guarda protocolar, no aceptación end-to-end.

## 5. Hechos, condiciones y siguiente acción

### Hechos

- El PC usa NetGUID exports, no NetField.
- Sus exports no cumplen ninguna condición de error de `0x1437749f0/0x14376b100`.
- Path unresolved no equivale a `bunch+0x29 bit0=1`.
- Los cuatro opens actuales tienen `ChSequence=1` hardcodeado.
- La sesión exige 987 por canal; wire 1 queda pendiente y wire 987 se despacha.
- El vector corregido cambia únicamente esos cuatro campos y pasa el ordenador real.

### Condiciones

- La validación es offline; no se afirma que el cliente real complete Join con este vector.
- Futuros bunches fiables en canales Actor ya abiertos necesitan continuar el contador propio de cada canal. El cambio propuesto cubre las cuatro aperturas iniciales del plan.
- La resolución runtime de nivel/clase y el resultado de SpawnActor sólo se evalúan después de superar esta secuencia; este análisis no los declara correctos o incorrectos.

### Siguiente acción exacta

Parametrizar la secuencia en los helpers de `game.rs` indicados y aplicar la fórmula del cookie al construir el plan. Reutilizar `sequence-validation.tsv` y `corrected-plan-peer56901.hex` como regresión: secuencias `[987,987,987,987]` para esta cookie, entregas inmediatas y payloads sin cambios. No modificar exports.

## Verificación y limpieza

- Ghidra Parallel readOnly: `1437749f0`, `14376b100`, `1437695c0`, 3/3 `ok`.
- Traza independiente de exports y reconstrucción binaria mediante sondas Rust temporales en `server/target`.
- Sondas, ejecutables y PDB eliminados; barridos exploratorios de flags descartados.
- No se repitieron censos, no se ejecutó cliente/UI, no se descargó contenido y no se modificó producción ni el INFORME principal.
