# Protocolos `profile_userrecord` y `profile_recentmatch`

## Resultado

- Los dos requests reales quedan correlacionados mediante `ack` numérico igual al `pid`. Los callbacks registrados son thunks que saltan directamente a los parsers `0x14155fd20` y `0x1414679b0`.
- La respuesta vacía de `profile_recentmatch` es válida para el parser: `profile_recent_match:[]` ejecuta cero lecturas de partidas, actualiza la marca de consulta y notifica el identificador consultado. No borra partidas que ya estuvieran cacheadas.
- La respuesta vacía de `profile_userrecord` también es válida para el parser cuando representa una cuenta local sin partidas: exige la presencia conjunta de `profile_game_info` y `profile_heroes_record`, y `s_result:true` para actualizar. El registro posicional vacío se apoya en un constructor nativo que pone todos sus campos a cero; no se han escrito victorias, XP, ranks, recompensas, IDs ni timestamps en el JSON.
- `profile_game_info:[]` materializa/actualiza un registro general nativo con valores cero. `profile_heroes_record:[]` no añade registros de héroes. Ninguno de los dos arrays vacíos purga entradas anteriores de sus colecciones.
- Los constructores implementados están en `server/src/profile_responses.rs`. Exigen como entradas `pid:i32`, `target_id:&str` y `mode:u8`; no existe una API que convierta datos desconocidos en estadísticas o historiales inventados.
- No se ha usado ni deducido ninguna relación con VSIA.

## Requests reales

Fuente: `captures/front/1798397762461-0-127.0.0.1_49255-packets.jsonl:25-26`.

`request-userrecord.json`:

```json
{"Protocol":"profile_userrecord","target_id":"25874078","mode":0,"region":"Local","pid":1862166272}
```

`request-recentmatch.json`:

```json
{"Protocol":"profile_recentmatch","target_id":"25874078","mode":0,"region":"Local","pid":2008801536}
```

No hay respuestas posteriores para esos dos `pid` en la captura.

## Constructores C2S

| Protocolo | Constructor | Literal | Callback registrado | Parser al que salta |
|---|---:|---:|---:|---:|
| `profile_userrecord` | `FUN_141555e10`, `0x141555e10` | `0x144b823d8` | `0x141526cf0` | `FUN_14155fd20`, `0x14155fd20` |
| `profile_recentmatch` | `FUN_14145ad70`, `0x14145ad70` | `0x144b77f58` | `0x14143be30` | `FUN_1414679b0`, `0x1414679b0` |

Evidencia existente revisada antes de las nuevas pasadas:

- `analysis-scan/decompiled-outgoing/141555e10.c:99-136,140-182`.
- `analysis-scan/decompiled-outgoing/14145ad70.c:69-114`.
- `analysis-scan/outgoing-packet-catalog.tsv:51-53,222-224`.

Los dos constructores escriben siempre estos tres campos propios:

| Campo | Tipo JSON | Origen nativo | Obligatoriedad en C2S |
|---|---|---|---|
| `target_id` | string | `FString` pasado a `FUN_141d9d930` | Siempre escrito |
| `mode` | number entero | byte sin signo convertido a `double`, setter `FUN_141d9d5e0` | Siempre escrito; rango nativo 0..255 |
| `region` | string | `FString`, setter `FUN_141d9d930` | Siempre escrito |

Si el argumento de región tiene longitud menor que dos, ambos constructores obtienen la región actual mediante `FUN_1414e04a0`/`FUN_1414dbbd0`; el campo `region` sigue estando presente. Esto es un fallback del valor runtime, no un campo JSON opcional.

`FUN_141a48be0` escribe `Protocol` (`0x144b795b8`). Después, `FUN_141a716b0`:

1. obtiene un identificador entero con `FUN_141a4f670`;
2. guarda el callback en la tabla de pendientes;
3. escribe `pid` (`0x144ae1290`) como número mediante `FUN_141d9d5e0`.

Evidencia: `analysis-scan/decompiled-transport/141a716b0.c:52-70`.

`profile_userrecord` además comprueba e inserta `target_id` en el conjunto situado en `param_1+0x298`. Si ya existe, no envía otra petición. La rama S2C correspondiente retira ese identificador al completarse, incluso cuando `s_result` no es verdadero, siempre que estén presentes los dos campos de datos (`analysis-scan/decompiled-outgoing/141555e10.c:40-68`; `analysis-scan/decompiled-lobby-full/14155fd20.c:5593-5615,5767-5776`). Por eso un ACK sin esos campos no completa correctamente esta ruta.

`profile_recentmatch` no tiene ese guard en su constructor.

## ACK, `pid` y callbacks

`FUN_141a61cf0` busca `ack` (`0x144becf24`), lo lee como número, lo reduce a entero nativo de 32 bits, localiza el callback y lo retira después de invocarlo (`analysis-lobby-data/agent-friend-list/decompiled-helpers/141a61cf0.c:104-118,173-224`). Sin `ack` entra en el dispatcher general; esa alternativa no retira el callback pendiente registrado para el request.

Contrato usado por la implementación:

- request: `pid` como número entero con rango `i32`;
- respuesta: `ack` como el mismo número, sin campo `pid`;
- `Protocol`: se incluye el literal del request. Estas ramas de parser no comparan su valor, por lo que la correlación demostrada es `pid`/`ack`, no el nombre;
- `region`: no se lee en ninguna de las dos respuestas.

Los desensamblados nuevos confirman los thunks:

```text
0x141526cf0  MOV RDX,[RDX]
0x141526cf3  MOV RCX,[RCX]
0x141526cf6  JMP 0x14155fd20

0x14143be30  MOV RDX,[RDX]
0x14143be33  MOV RCX,[RCX]
0x14143be36  JMP 0x1414679b0
```

Archivos: `callback-userrecord-disassembly.tsv`, `callback-recentmatch-disassembly.tsv` y `callback-thunks.tsv`.

## Respuesta S2C `profile_userrecord`

Vector concreto para los datos runtime del request real, `response-userrecord-empty.json`:

```json
{"Protocol":"profile_userrecord","ack":1862166272,"s_result":true,"target_id":"25874078","mode":0,"profile_game_info":[],"profile_heroes_record":[]}
```

### Campos de sobre y datos

| Campo | Tipo | Condición y efecto |
|---|---|---|
| `ack` | number `i32` | Obligatorio para seleccionar el callback y retirar el pendiente de transporte |
| `profile_game_info` | array posicional | Debe estar presente junto con `profile_heroes_record` para entrar en la rama |
| `profile_heroes_record` | array de registros posicionales | Debe estar presente junto con `profile_game_info` |
| `s_result` | boolean | Con `true` actualiza el registro; ausente o `false` no realiza esa actualización |
| `target_id` | string | Se lee en la rama de éxito y selecciona la entrada de caché; la implementación exige el valor del request |
| `mode` | number | Se lee como número en la rama de éxito; se conserva el byte del request |
| `Protocol` | string | Incluido para el sobre; esta rama no compara el valor |

La comprobación conjunta está en `analysis-scan/decompiled-lobby-full/14155fd20.c:5529-5593`. La lectura de `s_result`, `target_id` y `mode` está en `:5594-5662`. El parseo de los dos arrays está en `:5679-5764`.

En la decompilación disponible, el valor devuelto por el getter de `mode` no tiene un uso visible posterior en esta rama. Se emite igualmente para conservar el contrato del request; no se le asigna una semántica adicional.

Al terminar la rama con ambos campos presentes, `0x1415676ef` llama a `FUN_14105f9b0` y retira `target_id` del conjunto de solicitudes en curso. En éxito, `0x141567853` emite la actualización mediante `FUN_141526240` (`analysis-scan/decompiled-lobby-full/14155fd20.c:5767-5776,5823-5828`).

### Registro posicional de estadísticas

`FUN_14154ce90` (`0x14154ce90`) parsea tanto `profile_game_info` como cada elemento de `profile_heroes_record`. Las posiciones son opcionales por longitud: si el array termina, las restantes conservan los valores del constructor. El getter numérico reduce a entero nativo de 32 bits.

| Índice | Tipo JSON | Índice | Tipo JSON |
|---:|---|---:|---|
| 0 | number | 7 | number |
| 1 | number | 8 | number |
| 2 | number | 9 | number |
| 3 | string | 10 | number |
| 4 | number | 11 | string |
| 5 | number | 12 | number |
| 6 | number | 13 | number |

Evidencia: `decompiled-userrecord/14154ce90.c:26-118`. Las posiciones posteriores a 13 no son leídas por esta función. No se han asignado nombres semánticos a estas posiciones.

`FUN_14151f430` (`0x14151f430`) inicializa a cero todos los escalares, las dos cadenas/vacíos internos y once valores derivados (`decompiled-userrecord/14151f430.c:14-54`). Con longitud cero, `FUN_14154ce90` no ejecuta ninguna lectura posicional. Si el valor de la posición 6 es menor que uno, pone explícitamente los promedios derivados a cero y no divide (`decompiled-userrecord/14154ce90.c:119-133`). Después construye la lista de once valores derivados, también cero en este caso (`:134-213`).

Por tanto, el array vacío no es una afirmación externa de victorias o rangos: es el registro cero que el propio parser produce por omisión. Sólo debe usarse cuando el estado local afirma que ese objetivo no tiene estadísticas jugadas.

### Efecto sobre caché

`FUN_141525610` inserta o actualiza el registro general según sus claves internas; no vacía la colección (`decompiled-cache-effects/141525610.c:14-35`). `FUN_141524dc0` hace lo mismo para cada registro de héroe (`decompiled-cache-effects/141524dc0.c:15-38`). Con cero elementos de héroes no se añaden ni eliminan héroes previos.

## Respuesta S2C `profile_recentmatch`

Vector concreto, `response-recentmatch-empty.json`:

```json
{"Protocol":"profile_recentmatch","ack":2008801536,"target_id":"25874078","mode":0,"profile_recent_match":[]}
```

| Campo | Tipo | Condición y efecto |
|---|---|---|
| `ack` | number `i32` | Obligatorio para el callback correlacionado |
| `profile_recent_match` | array | Su presencia activa la rama; vacío recorre cero partidas |
| `target_id` | string | Se lee al entrar y selecciona, junto con `mode`, la caché |
| `mode` | number | Se reduce a byte y forma parte de la clave interna |
| `Protocol` | string | Incluido para el sobre; esta rama no compara el valor |
| `s_result` | ausente | No es leído por esta rama y no se incluye |

Evidencia: `analysis-lobby-data/agent-tutorial-noserver/rewards/decompiled-targeted/1414679b0.c:142-230,280-324`.

La rama obtiene o crea la entrada para `target_id`/`mode`, guarda la marca temporal de consulta, recorre el array y después ordena y emite la actualización (`:280-324,495-538`). No hay una llamada de borrado antes del recorrido. En consecuencia:

- para una caché inicialmente vacía, el resultado visible sigue siendo una lista vacía;
- para una caché con elementos, `[]` no representa una purga y no elimina esos elementos.

### Entrada de partida no vacía

`FUN_14144e080` (`0x14144e080`) accede a las ocho posiciones siguientes sin comprobar antes una longitud suficiente. Todas son necesarias para construir una entrada segura:

| Índice | Tipo JSON | Uso demostrado |
|---:|---|---|
| 0 | number | Entero nativo |
| 1 | number | Entero nativo |
| 2 | number | Entero nativo |
| 3 | number | Entero nativo |
| 4 | string | Cadena |
| 5 | number | Segundos sumados a 1970-01-01 y convertidos a ticks de 100 ns |
| 6 | array | Jugadores; cada elemento se vuelve a convertir a array |
| 7 | array | Cada elemento se convierte a string |

Evidencia: `decompiled-recentmatch/14144e080.c:71-164`.

Cada jugador es parseado por `FUN_14144e420` (`0x14144e420`):

| Índice | Tipo JSON | Índice | Tipo JSON |
|---:|---|---:|---|
| 0 | string | 7 | number |
| 1 | string | 8 | number |
| 2 | string | 9 | no leído |
| 3 | number | 10 | no leído |
| 4 | number | 11 | boolean |
| 5 | number | 12 | array de strings |
| 6 | number | 13 | string |

Evidencia: `decompiled-recentmatch-players/14144e420.c:19-112`. Para alcanzar las posiciones 11-13 hacen falta catorce posiciones; 9 y 10 pueden ser placeholders porque esta función no los lee. No se propone ninguna entrada no vacía con placeholders ni valores de partida desconocidos.

## API entregada

Archivo: `server/src/profile_responses.rs`.

```rust
pub fn profile_userrecord_empty_response(pid: i32, target_id: &str, mode: u8) -> String
pub fn profile_recentmatch_empty_response(pid: i32, target_id: &str, mode: u8) -> String
```

También expone `PROFILE_USERRECORD_PROTOCOL` y `PROFILE_RECENTMATCH_PROTOCOL`.

- `pid:i32` reproduce el entero nativo de correlación.
- `mode:u8` reproduce el byte de los constructores C2S.
- `target_id` se serializa con `crate::json::quote`, incluidos escapes y Unicode.
- Las funciones no tienen valores por defecto para identificadores runtime.
- No se exponen constructores no vacíos ni campos de victorias, XP, ranks, recompensas, IDs o timestamps.

El módulo no está registrado en `lib.rs`, según lo solicitado.

## Qué falta exactamente para integrar

1. El orquestador debe añadir `pub mod profile_responses;` en `server/src/lib.rs`.
2. En el dispatcher frontal debe reconocer los dos valores de `Protocol`, extraer `pid`, `target_id`, `mode` y `region`, y validar sus tipos. El servidor actual obtiene `pid` como `i64`; debe hacer una conversión comprobada con `i32::try_from` y tratar el desbordamiento como error. `mode` debe convertirse de forma comprobada a `u8`. No debe sustituirse un dato ausente por cero.
3. Debe resolver `target_id` contra una cuenta/perfil local conocido. El request por sí solo no demuestra que el objetivo sea local ni que esté vacío.
4. Para usar los constructores entregados, el estado local debe demostrar:
   - `profile_userrecord`: objetivo sin estadísticas jugadas;
   - `profile_recentmatch`: objetivo sin historial registrado.
   Para un objetivo desconocido o con datos ya jugados hace falta una política de error explícita o un serializador alimentado por datos reales; no debe llamarse indiscriminadamente al constructor vacío.
5. Debe emitir una sola respuesta por request, conservando `ack=pid`, y encolarla por el transporte frontal existente.
6. Para soportar cuentas con partidas reales falta persistencia de historial/estadísticas y serializadores posicionales. Antes de rellenar posiciones no vacías hay que cerrar la semántica de los índices con más evidencia nativa; este análisis cierra sus tipos, no sus nombres oficiales.
7. Si se exige el literal de respuesta original 1:1, hace falta una captura S2C o código del servidor original. El dispatcher demuestra que los nombres usados aquí son compatibles, pero no que fueran los emitidos oficialmente.

## Validación

Se compiló una sonda temporal bajo `server/target` directamente con los archivos reales `server/src/json.rs` y `server/src/profile_responses.rs`:

```bash
rustc --edition=2024 server/target/profile-responses-probe.rs \
  -o server/target/profile-responses-probe.exe
./server/target/profile-responses-probe.exe
rustfmt --edition 2024 --check server/src/profile_responses.rs
```

Comprobaciones superadas:

- parseo de los dos requests reales y extracción de `pid`, `target_id`, `mode` y `region`;
- igualdad exacta con los cuatro vectores JSON de este informe;
- `ack` numérico, `s_result` booleano, `target_id` string, `mode` number y arrays realmente vacíos;
- ausencia de `s_result` en `profile_recentmatch`;
- serialización y nuevo parseo con `json.rs`, comparando los árboles `JsonValue`;
- escapes de comilla, barra, salto de línea y Unicode;
- límites `i32::MIN` para `pid` y `u8::MAX` para `mode`;
- formato Rust sin cambios pendientes.

Resultado final en `validation.txt`:

```text
escape_and_integer_bounds_roundtrip=ok
all_profile_response_probes=ok
```

La fuente de la sonda, el EXE y el PDB fueron eliminados. No se ejecutó cliente/UI, servidor ni otro servicio, y no se desplegó nada.

## Reproducción Ghidra y artefactos

Se consultaron primero los decompilados existentes de constructores, transporte, recepción y parsers. Las nuevas exportaciones usaron `ghidra/parallel-project/OverprimeParallel`, el mismo `ParagonClient-Win64-Shipping.exe`, `-noanalysis -readOnly` y lotes pequeños:

```bash
JAVA_HOME='C:\Program Files\Android\openjdk\jdk-21.0.13.1' \
  C:/Users/Pablo/ghidra_12.2_PUBLIC/support/analyzeHeadless.bat \
  C:/Users/Pablo/overprime-revival/ghidra/parallel-project OverprimeParallel \
  -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly \
  -scriptPath C:/Users/Pablo/overprime-revival/ghidra/scripts \
  -postScript <script> <artefactos-y-direcciones>
```

Lotes nuevos:

- `decompiled-userrecord/`: `0x14151f430`, `0x14154ce90`, ambos `ok`.
- `decompiled-recentmatch/`: `0x14144e080`, `0x141431c10`, ambos `ok`.
- `decompiled-recentmatch-players/`: `0x14144e420`, `ok`.
- `decompiled-cache-effects/`: `0x141525610`, `0x141524dc0`, ambos `ok`.
- Desensamblado dirigido de los dos thunks y decodificación de literales en `strings.tsv`.
- Logs `ghidra-userrecord.log`, `ghidra-recentmatch.log`, `ghidra-players-and-callbacks.log`, `ghidra-cache-effects.log` y `ghidra-strings.log`.

Los intentos iniciales registraron `LockException` porque otra pasada headless de `agent-vs-ai-button` tenía el proyecto abierto. No se borró el bloqueo ni se interrumpió ese proceso; las exportaciones se hicieron cuando quedó libre. Los logs iniciales se conservan como `ghidra-callbacks*.log`.

## Límites

1. No hay respuesta original capturada para ninguno de los dos protocolos.
2. Los nombres `Protocol` de respuesta son elecciones compatibles basadas en el request; la correlación nativa demostrada es `ack`.
3. Los tipos posicionales no vacíos están cerrados, pero no todos sus significados semánticos. El módulo no los rellena.
4. Las respuestas vacías son válidas para el parser, con las condiciones de estado local descritas. No son operaciones de borrado de caché.
5. La aceptación visual final en cliente/UI no se ejecutó; la conclusión procede de los constructores, callbacks y parsers nativos y de las sondas JSON locales.
6. No se afirma ninguna dependencia respecto al botón VSIA.
