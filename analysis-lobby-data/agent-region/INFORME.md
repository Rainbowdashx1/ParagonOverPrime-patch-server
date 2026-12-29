# Protocolos frontales de región

## Resultado

- `FUN_1415558e0` (`0x1415558e0`) construye una sola vez `{"Protocol":"user_region_setting_request","region":...}` y la envía dos veces: primero por `FUN_141a71cf0`, sin callback ni `pid`, y después por `FUN_141a716b0`, que registra callback y añade `pid`. Esto explica las dos formas consecutivas del log.
- La copia sin `pid` no necesita una respuesta separada para completar la operación nativa. La respuesta útil debe correlacionar la copia con `pid` mediante `ack`.
- El callback registrado es el thunk `0x141526c10`, que salta a `FUN_141522360` (`0x141522360`). Comprueba la presencia de `s_result`, lo lee como booleano y después puede leer `region` como cadena. No lee `result` ni `error_code`.
- Respuesta mínima recomendada para la variante con `pid`:

```text
{
  "Protocol": "user_region_setting_request",
  "ack": <pid numérico del request>,
  "s_result": true,
  "region": <la misma cadena region recibida en ese request>
}
```

- `Protocol` es una elección local compatible. El dispatcher correlaciona por `ack` y el callback no compara el valor de `Protocol`; no hay captura ni literal que confirme el nombre original de respuesta.
- `user_region_ping` es un envío sin callback del mapa `region_ping`; sus valores se insertan como números. El cliente no necesita respuesta para este mensaje. No procede fabricar una respuesta con latencias, regiones, `ack` ni estados.

## Requests observados

Fuente: `captures/front/1798351696064-0-127.0.0.1_61639-packets.jsonl:12-16`.

```json
{"Protocol":"user_region_ping","region_ping":{}}
{"Protocol":"user_region_setting_request","region":"Local"}
{"Protocol":"user_region_setting_request","region":"Local","pid":525528736}
{"Protocol":"user_region_setting_request","region":"Local"}
{"Protocol":"user_region_setting_request","region":"Local","pid":1491476224}
```

La selección aislada está en `requests-observed.json`. No hay ningún `out` de `user_region_setting_request`, `user_region_ping` o `region_ping` en las capturas de `captures/front` examinadas.

`response-minimal.json` contiene un ejemplo válido para el primer request correlacionado anterior:

```json
{"Protocol":"user_region_setting_request","ack":525528736,"s_result":true,"region":"Local"}
```

El `ack` y `region` del ejemplo pertenecen a ese request observado. Una implementación debe copiarlos dinámicamente de cada request con `pid`; el archivo no es una respuesta fija para otros identificadores o regiones.

## Cadena nativa de `user_region_setting_request`

### Constructor y las dos variantes

1. `FUN_1415558e0` crea el JSON con el literal `user_region_setting_request` (`0x144b823b8`) y añade `region` (`0x144aa90c8`) como cadena: `decompiled/1415558e0.c:29-41`.
2. En `decompiled/1415558e0.c:45`, llama a `FUN_141a71cf0(uVar2,lVar4)`. Esa función serializa/envía y no recibe callback: `decompiled-handlers/141a71cf0.c:5-6,29-45,93-105`.
3. A continuación, el mismo constructor copia el contexto y la región, instala el puntero `0x141526c10` y llama a `FUN_141a716b0` con el mismo `lVar4`: `decompiled/1415558e0.c:46-71`.
4. `FUN_141a716b0` genera el identificador, guarda el callback en la tabla y escribe `pid` como número antes de enviar: `decompiled-handlers/141a716b0.c:52-70`.

Por tanto, la forma sin `pid` es la copia fire-and-forget de un constructor que inmediatamente realiza la copia correlacionada. No requiere una respuesta propia para disparar el callback. Responder dos veces, una por cada copia, no es necesario para esta ruta; la implementación mínima puede omitir respuesta a la copia sin `pid` y responder una vez a la copia con `pid`.

### Callback y dispatcher

El puntero `0x141526c10` no es la entrada de una función con información `.pdata`; el desensamblado lineal muestra:

```text
0x141526c10  MOV RDX,qword ptr [RDX]
0x141526c13  JMP 0x141522360
```

Evidencia: `callback-thunks.tsv:2-3` y `callback-impl-ranges.tsv:6`. El thunk desenvuelve el JSON y transfiere el control a la implementación real `FUN_141522360`.

En recepción, `FUN_141a61cf0` busca `ack` (`0x144becf24`), lo lee como número, localiza el callback por ese entero y lo ejecuta: `decompiled/141a61cf0.c:104-118,173-224`. Si no hay `ack`, usa el dispatcher general en `:205-207`. La respuesta con `ack` debe contener el mismo número que el `pid` para alcanzar este callback.

`FUN_141522360` no contiene referencias a `Protocol`, `pid`, `ack`, `result` o `error_code`. La correlación ya ocurrió antes de entrar. La tabla completa está en `protocol-fields.tsv`.

## Campos de la respuesta de configuración

### `ack`

Número obligatorio para esta ruta. Debe ser exactamente el `pid` del request correlacionado. Sin `ack`, el receptor no selecciona este callback; con otro número tampoco encuentra su entrada.

### `s_result`

Booleano. La primera parte de `FUN_141522360` comprueba que la clave exista (`decompiled-callback-impl/141522360.c:26-90`). Si existe, vuelve a construir la clave y llama al getter booleano `FUN_141d9d170` en `:91-103`.

El valor devuelto no se prueba: el desensamblado en `callback-s-result-disassembly.tsv:29-38` pasa directamente de llamar al getter a liberar la clave y preparar `region`. La condición de entrada sí depende de la presencia de la clave (`callback-s-result-disassembly.tsv:8-9`).

Se recomienda `true` como estado satisfactorio del sobre mínimo. La evidencia no permite definir una semántica de error para `false`; tampoco justifica añadir `result` o `error_code`.

### `region`

Cadena. Después de `s_result`, el callback comprueba la presencia de `region` y usa el getter de cadena `FUN_141d9d380`: `decompiled-callback-impl/141522360.c:104-195`. Después copia la cadena al estado interno en `:197-210`.

Para el parser, `region` es opcional: si falta, el callback termina sin actualizar ese estado. Para la respuesta mínima que confirma la configuración se incluye la misma cadena del request. Así no se inventa una región ni se presupone un catálogo. Que el servidor original siempre devolviera eco del valor pedido no queda demostrado.

### Campos que no deben añadirse al mínimo

- `result`: no aparece en `FUN_141522360`.
- `error_code`: no aparece en `FUN_141522360`.
- `pid`: la respuesta se correlaciona con `ack`.
- `region_ping`, `ping` o latencias: pertenecen a otro mensaje y no son leídos por este callback.

## `user_region_ping`

`FUN_141500740` (`0x141500740`) construye el protocolo desde `0x144b7e920`: `decompiled/141500740.c:48-51`. Recorre una colección interna y escribe cada valor con el setter numérico `FUN_141d9d5e0` en `:169-180`; después inserta esa colección como el objeto `region_ping` (`0x144b7e938`) en `:182-191`.

El envío final es únicamente `FUN_141a71cf0` en `decompiled/141500740.c:209-212`. No hay llamada a `FUN_141a716b0`, registro de callback ni creación de `pid`. El escaneo global `string-and-function-references.tsv:2-5` sólo encuentra las referencias de `user_region_ping` y `region_ping` dentro de este constructor; no encuentra un receptor que compare esos literales.

Consecuencia implementable:

```text
user_region_ping -> no enviar respuesta
```

El `{}` observado es un mapa vacío de salida. No hay base para rellenarlo ni para devolver `region_ping`, `ping`, `region`, `s_result`, `result`, `error_code` o `ack`. Esta conclusión significa que el cliente no espera una respuesta para completar un callback; no demuestra qué telemetría procesaba o emitía opcionalmente el servidor original.

## Nombre de protocolo compatible

Los únicos literales asociados son `user_region_setting_request` y `user_region_ping` (`decoded-strings.tsv:2-7`). No aparece `user_region_setting_response`, `user_region_setting_ack` ni otro nombre específico de respuesta en `analysis-quick/game-strings.tsv`.

Como el dispatcher con `ack` no selecciona por `Protocol`, usar:

```json
"Protocol":"user_region_setting_request"
```

es una elección local compatible y consistente con los patrones de `agent-inventory` y `agent-friend-list`. Confirmar el nombre original requiere una respuesta capturada o código del servidor original.

## Esquema implementable

1. Al recibir `user_region_setting_request` sin `pid`, no generar una respuesta independiente.
2. Al recibir la variante con `pid`, conservar su número y su cadena `region`.
3. Emitir una sola respuesta con `Protocol:user_region_setting_request`, `ack:pid`, `s_result:true` y `region` copiada del request.
4. No añadir `result`, `error_code` ni datos de ping.
5. Al recibir `user_region_ping`, no emitir respuesta.

Un mínimo de transporte todavía más pequeño, con `ack` y `s_result` pero sin `region`, alcanza el callback y evita todas sus lecturas de contenido; no confirma la región en el estado interno. Por eso el esquema recomendado incluye el eco de `region`.

## Límites exactos

1. No hay respuesta original capturada. El nombre original de `Protocol`, la política de selección de región y los errores del servidor permanecen indeterminados.
2. `s_result` es obligatorio por presencia en este callback y se lee como booleano, pero el binario no prueba su valor. No se deriva una tabla de éxitos/errores ni se asigna significado a `error_code`.
3. `region` es opcional para el parser y necesaria para la actualización de estado observada. El eco del request es la opción local mínima sin inventar datos; no se conocen otras regiones válidas ni una región canónica distinta de la pedida.
4. `region_ping` es un objeto de salida con valores numéricos. No se determinaron valores concretos de latencia, unidades adicionales ni procesamiento del servidor. El cliente no requiere respuesta correlacionada.
5. La compatibilidad afirmada es con la recepción y los parsers nativos decompilados. No se ejecutó cliente/UI ni se comprobó el efecto visual o la desaparición del bucle de lobby.
6. La nueva decompilación del receptor general `FUN_14155fd20` agotó su límite de tiempo; no se usó para inventar campos. Las referencias globales de literales sí se exportaron y la exportación previa `analysis-scan/decompiled-lobby-full/14155fd20.c` tiene estado `ok`; sus usos de `s_result`/`error_code` pertenecen a otras ramas y no añade referencias a `region`, `region_ping` o los dos protocolos tratados.

## Reproducción y artefactos

Se consultaron primero `analysis-lobby-data/agent-inventory/INFORME.md`, `analysis-lobby-data/agent-friend-list/INFORME.md`, `analysis-quick/game-strings.tsv`, `analysis-scan/outgoing-packet-catalog.tsv` y las decompilaciones existentes.

Las exportaciones nuevas usaron `ParagonClient-Win64-Shipping.exe`, `-noanalysis -readOnly` y `JAVA_HOME='C:\Program Files\Android\openjdk\jdk-21.0.13.1'`, con los proyectos `ghidra/parallel-project/OverprimeParallel` y `ghidra/quick-project/OverprimeQuick`. Forma del comando:

```bash
JAVA_HOME='C:\Program Files\Android\openjdk\jdk-21.0.13.1' \
  C:/Users/Pablo/ghidra_12.2_PUBLIC/support/analyzeHeadless.bat \
  <directorio-del-proyecto> <OverprimeParallel|OverprimeQuick> \
  -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly \
  -scriptPath C:/Users/Pablo/overprime-revival/ghidra/scripts \
  -postScript <script> <artefactos-y-direcciones>
```

Sondas dirigidas:

- `ScanAddressReferences`: protocolos, `region`, `region_ping`, constructor, thunk y envío de ping.
- `DecompileAtAddresses`: constructores, receptor, dispatcher, envíos y `FUN_141522360`.
- `DecompileDiscoveredFunctionsAt`: resolución inicial del thunk `0x141526c10`; Ghidra descartó los cambios por `readOnly`.
- `ReadPeFunctionRanges`: límites del thunk y de la implementación real.
- `DecodeStringsAt`: diez literales de protocolo, sobre y estado.
- Una sonda temporal `DisassembleLinearRange` limitó el desensamblado sin seguir flujo; se eliminó tras exportar `callback-thunks.tsv` y `callback-s-result-disassembly.tsv`.

Artefactos:

- `requests-observed.json`, `response-minimal.json`, `protocol-fields.tsv` y `decoded-strings.tsv`.
- `string-and-function-references.tsv` y `region-references.tsv`.
- `decompiled/`: constructores de configuración y ping, receptor y dispatcher.
- `decompiled-handlers/`: envíos con y sin callback, y candidatos de recepción general.
- `decompiled-callback/`: resolución inicial del thunk.
- `decompiled-callback-impl/`: callback real `FUN_141522360`, estado `ok`.
- `callback-thunks.tsv`, `callback-s-result-disassembly.tsv`, `callback-pe-ranges.tsv` y `callback-impl-ranges.tsv`.

No se modificó Rust, plantillas, el INFORME principal ni los proyectos Ghidra, y no se ejecutó cliente/UI.
