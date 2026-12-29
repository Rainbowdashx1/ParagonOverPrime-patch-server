# Protocolo `lobby_inven_info`

## Resultado

- El request real es `{"Protocol":"lobby_inven_info","pid":1265370624}` y no recibió respuesta en la captura examinada.
- El constructor nativo es `FUN_1414f9910` (`0x1414f9910`). No añade campos propios al paquete: `pid` lo incorpora la capa común `FUN_141a716b0` (`0x141a716b0`).
- La respuesta debe devolver `ack` numérico igual a `pid` para que llegue al callback `FUN_1414d3de0` (`0x1414d3de0`). La recepción `FUN_141a61cf0` (`0x141a61cf0`) despacha por ese número.
- El nombre recomendado para la respuesta es **`lobby_inven_info`**. Es el único literal asociado a este intercambio; no aparecen `lobby_inven_info_response` ni `lobby_inven_info_ack` en `analysis-quick/game-strings.tsv`.
- Límite del nombre: cuando existe `ack`, el dispatcher no compara `Protocol` con ese literal. Por tanto, el cliente procesa el contenido por correlación `pid`/`ack`, y la decompilación por sí sola no demuestra qué nombre emitía el servidor original. Usar `lobby_inven_info` es la opción compatible y fundamentada; confirmar el nombre original requiere una captura de respuesta o el handler del servidor original.
- Sí incluye héroes: `hero_info` se procesa incondicionalmente al ejecutar el callback. También procesa skins, emblemas, emociones, monedas y recompensa diaria. No se encontró una lista general de objetos de inventario en esta ruta.

## Request observado

Fuente: `captures/front/1798343352229-0-127.0.0.1_60777-packets.jsonl:4`.

```json
{"Protocol":"lobby_inven_info","pid":1265370624}
```

Copia aislada en `request-observed.json`. La misma captura continúa con `lobby_request`, sin un `out` para `lobby_inven_info`.

El comportamiento ausente en el servidor actual se explica por `server/src/overprime.rs:270-299`: primero busca plantilla/handler y el caso por defecto devuelve una lista vacía. No hay una plantilla previa de inventario de la que tomar datos.

## Cadena nativa del intercambio

1. `FUN_1414f9910` crea el objeto a partir del literal `lobby_inven_info` en `0x144b7c928` y registra `FUN_1414d3de0` como callback. Evidencia: `decompiled/1414f9910.c:17-26`.
2. `FUN_141a48be0` escribe la clave `Protocol` (`0x144b795b8`). Evidencia: `decompiled-envelope/141a48be0.c:99-112`.
3. `FUN_141a716b0` obtiene un identificador, guarda el callback en la tabla situada en el objeto de transporte y escribe `pid` (`0x144ae1290`). Evidencia: `decompiled-envelope/141a716b0.c:57-70`.
4. Al recibir, `FUN_141a61cf0` busca `ack` (`0x144becf24`), lo lee como número, localiza el callback por ese entero y lo ejecuta. Evidencia: `decompiled-envelope/141a61cf0.c:104-118` y `:173-224`.
5. `FUN_1414d3de0` lee `s_result` y, según el estado de error, ejecuta once lectores sobre el mismo JSON. Evidencia: `decompiled/1414d3de0.c:24-135`.

`FUN_141a5a280` confirma que `Protocol` se obtiene como un campo más del JSON (`decompiled-envelope/141a5a280.c:21-103`). El callback de inventario no contiene una comparación contra `lobby_inven_info` ni contra otro nombre de respuesta.

## Sobre y estado de la respuesta

Forma recomendada:

```text
{
  "Protocol": "lobby_inven_info",
  "ack": <pid numérico del request>,
  "s_result": <booleano>,
  "error_code": <número; opcional, rama de error>,
  ...campos de contenido opcionales...
}
```

- `ack` es necesario para esta ruta de callback.
- `s_result` se lee como booleano. Conviene `true` para la respuesta satisfactoria.
- Si `s_result` es falso y existe `error_code`, el callback lee el código y retorna antes de procesar héroes/inventario (`decompiled/1414d3de0.c:40-124`).
- Si `s_result` es verdadero, o si no se entra en la rama de error, los campos de contenido se procesan de forma independiente. Cada lector comprueba primero la existencia de su campo.

## Esquema de contenido de `lobby_inven_info`

Los ángulos indican tipos o datos pendientes; no son valores JSON literales. Todas estas propiedades son opcionales para el parser.

```text
{
  "hero_info": <lista de [n0, n1, n2, n3, ...]>,
  "skin_info": <lista de [id, unix_seconds]>,
  "emblem_info": <lista de [id, unix_seconds]>,
  "emotion_info": <lista de [id, unix_seconds]>,
  "gold_point": <número>,
  "diamond_point": <número>,
  "diamond_free_point": <número>,
  "free_change_nickname": <número>,
  "user_daily_reward": {
    "login_day": <número>,
    "reward_day": <número>,
    "show": <número; el cliente evalúa > 0>,
    "reward_list": <lista de {
      "day": <número>,
      "item_id": <número>,
      "item_count": <número>
    }>
  },
  "smart_shop_product_list": <tipo indeterminado>
}
```

La tabla completa con direcciones de cadena, funciones y líneas está en `protocol-fields.tsv`.

### Héroes y colecciones

- `hero_info` (`0x144b7cbc8`), lector `FUN_141513ec0` (`0x141513ec0`): cada entrada debe tener al menos cuatro posiciones para seguir la ruta principal (`decompiled-parsers/141513ec0.c:164-223`).
- Las posiciones 0, 1 y 2 se leen como números y se reducen a un triplete de enteros. `FUN_1414d37e0` almacena ese triplete y usa la primera posición como clave (`decompiled-envelope/1414d37e0.c:15-45`). Los nombres semánticos de las tres posiciones no quedan determinados por estas funciones.
- La posición 3 se lee numéricamente y participa en una conversión de fecha basada en 1970 (`decompiled-parsers/141513ec0.c:386-417`). Su significado concreto queda indeterminado.
- `skin_info`, `emblem_info` y `emotion_info` son listas de pares numéricos. En cada una, la posición 0 se usa como ID entero y la posición 1 se convierte desde segundos Unix a la representación temporal interna. Referencias: `decompiled-parsers/141514760.c:168-308`, `decompiled-parsers/141512250.c:166-305` y `decompiled-parsers/1415129b0.c:164-304`.

Esto confirma relación directa con héroes/colección, pero no proporciona IDs de héroes, skins, emblemas o emociones, ni valores de cuenta.

### Monedas y flags numéricos

`FUN_1415118d0` (`0x1415118d0`) lee `gold_point`, `diamond_point`, `diamond_free_point` y `free_change_nickname` mediante getters numéricos y conversión a entero. `free_change_nickname` no se lee con el getter booleano, por lo que el esquema conserva `número`.

### Recompensa diaria y smart shop

`FUN_141517600` (`0x141517600`) lee `user_daily_reward` como objeto, sus tres escalares y `reward_list` como lista de objetos con `day`, `item_id` e `item_count`. Referencias: `decompiled-parsers/141517600.c:59-179`, `:180-340` y `:385-435`.

`FUN_1415193d0` (`0x1415193d0`) sólo comprueba la existencia de `smart_shop_product_list` y emite una notificación (`decompiled-parsers/1415193d0.c:21-88`). No lee sus elementos: afirmar que es un array u objeto excede la evidencia.

## Protocolos separados que comparten callback

No deben insertarse como campos obligatorios de la respuesta `lobby_inven_info`:

- `user_hero_mastery_record`: rama condicionada por `Protocol` en `FUN_141516590` (`decompiled-parsers/141516590.c:63-76`). Sus campos `level`, `point`, `levelup`, `reward_item_id` y `mastery_info` pertenecen a esa rama.
- `hero_mastery_detail_info`: rama condicionada en `FUN_141514f30` (`decompiled-parsers/141514f30.c:56-112`).
- `exceed_quantity_reward_not`: rama condicionada en `FUN_1415187a0`; `reward_item`, `item_id` e `item_count` de esa función no constituyen el inventario general (`decompiled-parsers/1415187a0.c:46-53`).
- `shop_featured_activation`: rama condicionada en `FUN_141518dd0`; `product_info` pertenece a esa rama (`decompiled-parsers/141518dd0.c:53-60`).
- `user_daily_login_reward_ack`, `check_user_nickname_duplicate_ack` y `change_user_nickname_ack` también tienen ramas propias dentro de los mismos lectores.

Por tanto, la respuesta principal confirma héroes y cosméticos; la maestría tiene mensajes de protocolo propios y no debe volcarse entera en la plantilla principal por el hecho de compartir callback.

## Recomendación implementable

### 1. Sonda mínima de transporte

Para comprobar que la respuesta alcanza el callback sin inventar datos de cuenta, el esquema mínimo derivado del parser es:

```json
{"Protocol":"lobby_inven_info","ack":{pid},"s_result":true}
```

Aquí `{pid}` representa la sustitución que ya realiza el cargador de plantillas. Este paquete evita la rama de error y todos los lectores de contenido salen al no encontrar sus campos. Sirve para validar sobre/correlación; no puebla héroes ni demuestra que la pantalla de Héroes funcione.

### 2. Inventario real

Para servir contenido, mantener el mismo sobre y alimentar `hero_info`, `skin_info`, `emblem_info`, `emotion_info`, monedas y recompensa diaria desde datos verificados de cuenta. No hay base para rellenar IDs, cantidades, timestamps ni catálogo en este análisis.

Antes de afirmar una réplica completa de héroes hace falta determinar la semántica de `hero_info[][0..3]` y disponer de tuplas reales. La sonda mínima y el esquema no sustituyen esos datos.

## Límites exactos

1. El nombre original de respuesta no queda demostrado por una comparación nativa: el dispatcher usa `ack`. `lobby_inven_info` es el nombre recomendado por el único literal asociado y por la ausencia de otro literal específico.
2. No hay respuesta original capturada ni plantilla previa que revele datos concretos.
3. Se conocen las formas posicionales, pero no los nombres semánticos de las cuatro posiciones de `hero_info`.
4. El tipo de `smart_shop_product_list` es indeterminado porque sólo se comprueba su presencia.
5. La tolerancia descrita es la del parser nativo. No se ejecutó Paragon/UI ni se probó qué campos exige cada pantalla para renderizar correctamente.
6. Los IDs de catálogo, valores de cuenta, monedas y fechas permanecen indeterminados.

## Reproducción y artefactos

Se consultaron primero `analysis-quick/game-strings.tsv`, `analysis-quick/network-strings.tsv`, `analysis-scan/outgoing-packet-catalog.tsv` y las decompilaciones previas. El catálogo ya situaba el request en `0x1414f9910`; las nuevas búsquedas se limitaron a referencias de las cadenas candidatas y funciones alcanzadas desde ellas.

`OverprimeParallel` estaba bloqueado por otro proceso en los dos intentos iniciales (`LockException`). Las exportaciones se realizaron con el mismo `ParagonClient-Win64-Shipping.exe`, `-noanalysis -readOnly`, en el proyecto ya importado `ghidra/quick-project/OverprimeQuick`. Forma del comando utilizado:

```bash
JAVA_HOME='C:\Program Files\Android\openjdk\jdk-21.0.13.1' \
  C:/Users/Pablo/ghidra_12.2_PUBLIC/support/analyzeHeadless.bat \
  C:/Users/Pablo/overprime-revival/ghidra/quick-project OverprimeQuick \
  -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly \
  -scriptPath C:/Users/Pablo/overprime-revival/ghidra/scripts \
  -postScript DecompileAtAddresses <directorio-de-este-informe> <direcciones>
```

Artefactos:

- `request-observed.json`: request real aislado.
- `string-references.tsv`: referencias RIP exactas al literal del request y a cadenas candidatas.
- `strings.tsv`: decodificación de 36 direcciones de cadenas usadas en el análisis.
- `protocol-fields.tsv`: esquema y separación entre contenido principal y otros protocolos.
- `decompiled/`: constructor y callback; ambos con estado `ok`.
- `decompiled-parsers/`: once lectores; todos con estado `ok`.
- `decompiled-envelope/`: constructor JSON, envío, recepción, getter de `Protocol` y almacenamiento del triplete de héroe; todos con estado `ok`.

No se modificó Rust, plantillas de respuesta, Ghidra ni el INFORME principal, y no se ejecutó Rust ni Paragon/UI.
