# Paragon: The Overprime — arranque y conexión de salas personalizadas

## Resultado

La transición recuperada tiene dos formas:

- `UseDediServer=false`: `0x14144e6e0 -> 0x14143bf00 -> 0x141436a90` copia `gameWaitRoom.MapName` desde `manager+0xc8`, muestra `OPLoadingScreen` y termina llamando a la UFunction `ClientTravelInternal` con esa cadena.
- Con endpoint: el manejador general de lobby `0x14155fd20` reconoce una clave raíz `force_join`, lee `ip:string`, `port:number` y `match_type:number`, compone `ip + ":" + decimal(port)` y llega al mismo `ClientTravelInternal` mediante loading. Puede ocurrir en el propio `custom_ls_gameStart_Not` o en un push posterior.

`UseDediServer=true` sin `force_join` entra en espera de conexión (`0x1415035a0 -> 0x1414d3e70 -> 0x141503040`). `mm_matched` también entra en esa espera y aporta datos de partida/cola, pero ninguna IP o puerto.

La UFunction final está identificada por su inicializador: `0x1407da5a0` carga la cadena UTF-16LE `ClientTravelInternal` de `0x1455ad600` y construye el `FName` global `0x1462dc0e0`. `0x143ba5c30` resuelve ese nombre con `0x141f6db20` y lo despacha mediante el virtual `+0x220`, cuyo patrón objeto/`UFunction*`/buffer de parámetros corresponde a `UObject::ProcessEvent`.

La secuencia lógica para A/B está en `secuencia-dos-clientes.json`; los campos y su obligatoriedad están en `message-schema.tsv`.

## 1. Petición `custom_ls_gamestart` y ACK

### Constructor

`0x141450230` hace exactamente lo siguiente:

1. Construye el identificador `custom_ls_gamestart` —todo en minúsculas— mediante `0x141d7df70`.
2. Crea el JSON raíz con `Protocol:string` mediante `0x141a48be0`.
3. Obtiene el manager de sesión con `0x141a5bcd0`.
4. Marca `manager+0x1f1=1`.
5. Registra `0x14143bd90` como callback y envía mediante `0x141a716b0`.

No serializa `GameWaitRoomID`, mapa, modo ni ningún otro campo propio. La petición mínima es:

```json
{"Protocol":"custom_ls_gamestart","pid":100000005}
```

`pid:number` lo agrega la capa común `0x141a716b0`, igual que en create/join/info.

### Callback de ACK

Existe ACK con callback: `0x14143bd90`, compartido con create. Ejecuta:

- `0x14146b030`: si hay `gameWaitRoom:object`, reemplaza el estado de sala; si `result:number==12`, limpia el indicador de inicio.
- `0x1414605b0`: si `result>0`, construye el error de sala.

El ACK no llama a `0x14144e6e0`, `0x1415035a0`, loading ni viaje. Forma recomendada:

```json
{"Protocol":"custom_ls_gamestart","ack":100000005,"result":0}
```

`ack` debe igualar `pid` para llegar al callback. `result:0` es la forma de éxito adoptada; el parser no exige esa clave para evitar el error. Omitir `gameWaitRoom` en este ACK conserva el estado ya recibido. Si se incluye en la ruta no dedicada, debe conservar `MapName`, porque el parser reinicializa la estructura antes de rellenarla.

## 2. Notificaciones para host y demás jugadores

### `custom_ls_gameStart_Not`

El manejador `0x141468b50` comprueba la presencia no nula del marcador `custom_ls_gameStart_Not`. Después:

| Clave | Tipo | Condición y efecto |
|---|---|---|
| `custom_ls_gameStart_Not` | Indeterminado | Presencia obligatoria para esta rama; `true` es una elección de implementación. |
| `UseDediServer` | boolean | Debe estar presente para escoger ruta. `false` llama a `0x14144e6e0`; `true` llama a `0x1415035a0`. |
| `force_join` | object | Opcional. El manejador de sala sólo lee su `match_type`; el manejador de lobby lee además el endpoint. |
| `force_join.match_type` | number | Opcional, default 0. Si vale 5, actualiza estados internos y mantiene marcado el inicio. |
| `mm_server_full` | Indeterminado | Marcador opcional por presencia; limpia `manager+0x1f1`. |
| `gameWaitRoom` | object | Opcional; se procesa al final junto con cualquier push de sala. |

El despachador sin ACK `0x141a62790` invoca, en este orden, `0x141507050` (matchmaking), `0x14155fd20` (lobby, incluido `force_join`) y `0x141468b50` (sala). Por eso un mismo `gameStart_Not` puede entregar el endpoint antes de ejecutar la rama `UseDediServer`.

Para una implementación de dos clientes, A y B deben recibir un desencadenante de arranque: el ACK sólo completa el callback del host y no activa a B. La secuencia propuesta envía una notificación a cada uno. El fanout original, y si host/resto recibían valores distintos, no se puede recuperar del código cliente.

La combinación `UseDediServer:false` con `force_join` activa tanto el procesamiento de endpoint como la ruta de `MapName`; la secuencia propuesta usa `true` cuando incluye endpoint.

### Push posterior con `force_join`

`0x14155fd20` sólo comprueba la presencia de la clave raíz `force_join`; no consulta `Protocol` ni exige el marcador `gameStart_Not`. Por tanto, también es válida esta entrega posterior:

```json
{"force_join":{"ip":"GAME_SERVER_IP","port":7777,"match_type":0}}
```

No lleva `ack`. El nombre de `Protocol` que el servidor original asociaba a un push independiente queda indeterminado; el JSON mínimo no inventa uno.

## 3. Origen y escritura de `objeto+0xc8`

La cadena no pertenece al `PlayerController`; pertenece al manager de sala capturado como segundo puntero del callback:

1. `0x14144e6e0` obtiene el `PlayerController` con `0x14361e4a0(manager,0)` y conserva también el manager.
2. `0x141436a90` usa `*param_1` como objeto de viaje y `param_1[1]` como manager.
3. `0x14146b030` almacena el `GameWaitRoom` inline en `manager+0x68` y pasa esa dirección a `0x141463270`.
4. En el parser `0x141463270`, `MapName` está en `GameWaitRoom+0x60` (`param_1+0xc` en unidades de `longlong`). Obtiene el valor con `0x141d9d380` y mueve el `FString` a ese campo.
5. `0x68 + 0x60 = 0xc8`. Por eso `0x141436a90` lee el puntero en `manager+0xc8` y la cuenta en `manager+0xd0`.

La escritura original se produce al procesar `gameWaitRoom` en create, join, info o cualquier push que lo incluya. La ruta no dedicada copia el contenido y lo pasa a `0x14175bfb0`; no concatena IP, puerto, token, `?listen` ni otras opciones.

La procedencia demostrada es `MapName:string`. `ClientTravelInternal` la consume como cadena de viaje/URL de Unreal, pero el binario no determina aquí si un valor válido concreto es un nombre corto, una ruta de mapa o una cadena con opciones ya incorporadas. Los valores válidos de mapa y el arranque de un listen server quedan indeterminados.

## 4. Función Unreal final

La identificación se apoya en evidencia directa:

- `0x1407da5a0`: `MOV R8D,1`.
- `0x1407da5a6`: `LEA RDX,[0x1455ad600]`, donde está `ClientTravelInternal` en UTF-16LE.
- `0x1407da5ad`: `LEA RCX,[0x1462dc0e0]`.
- `0x1407da5b4`: salto a `0x141d7e0a0`, constructor ya observado para nombres.
- `0x143ba5cb0`: carga el `FName` global y `0x143ba5ccc` llama a `0x141f6db20` para resolver la función en la clase del objeto.
- `0x143ba5cdc`: llama al virtual `+0x220` con objeto, `UFunction*` y puntero a parámetros.

El buffer construido por `0x143ba5c30` contiene un `FString`, dos bytes y 16 bytes finales, compatible con los argumentos de `ClientTravelInternal`: URL/cadena de viaje, modo de viaje, `bSeamless` y GUID del paquete de mapa.

En las dos rutas de loading examinadas, `0x1417591c0` fija:

- modo de viaje `0` (`TRAVEL_Absolute` en la numeración habitual de Unreal; el valor binario demostrado es 0);
- `bSeamless=false` (`XOR R9D,R9D`);
- GUID de 16 bytes a cero.

El alcance termina en la llamada a `ClientTravelInternal`. El `Browse`, handshake de red, autenticación de Unreal y carga de paquetes posterior no se reconstruyeron.

## 5. Ruta `UseDediServer=true` y endpoint

### Espera dedicada

`0x1415035a0`:

- pone `matchmaking+0x2dc=1`;
- programa el callback `0x1414d3e70`, trampolín a `0x141503040`;
- `0x141503040` incrementa el contador, construye el texto `UI.Connection_Check_Waiting`, lo entrega a `0x141a6e0c0` y señala el delegado en `matchmaking+0x168`.

Esta ruta por sí sola no lee ni construye un endpoint.

`mm_matched`, en `0x141507050`, llama a la misma `0x1415035a0` y almacena:

- `num_players:number`;
- `wait_time:number` con default 20;
- `num_spectators:number`;
- `map:string`;
- `is_rank:boolean`;
- `region:string`;
- `is_spectator`: marcador cuya presencia se guarda; el valor no se lee;
- `matchingType:number`.

Ninguno es `ip` o `port`; `mm_matched` no sustituye a `force_join` como entrega de endpoint.

### Entrega de endpoint mediante `force_join`

En `0x14155fd20`:

1. Lee `force_join.ip` como string.
2. Añade `:`.
3. Lee `force_join.port` como number, lo convierte a decimal y lo añade.
4. Lee `match_type:number` si está presente; default 0.
5. Reconoce los opcionales `IsEscape:boolean` y `connection_check_ok:boolean` dentro de `force_join`, y `is_mapped_othermatch:boolean` en la raíz.
6. Pasa la cadena a `0x14155c1b0` para una ruta de conexión/rejoin dependiente de estado.
7. En la ruta de loading, `0x141526d30` llama a `0x14175bfb0` con la cadena `ip:puerto` y llega a `ClientTravelInternal`.

`ip` y `port` son operacionalmente necesarios para un endpoint útil, aunque los getters toleran su ausencia con string vacío y 0. `IsEscape` se inicializa a true, `connection_check_ok` a false y los demás valores opcionales tienen los defaults descritos en `message-schema.tsv`.

El constructor saliente `ls_join` (`0x1414faa80`) también tiene `ip`, `port`, `myversion`, `myrevision` y `password`, pero no aparece en la cadena `gameStart_Not/force_join -> ClientTravelInternal` examinada. No es necesario para explicar esta transición.

## 6. Secuencia JSON mínima para dos clientes

`secuencia-dos-clientes.json` contiene dos pasos comunes y tres variantes exclusivas:

1. A envía `custom_ls_gamestart` con `pid`.
2. El servidor responde al callback de A con el mismo `ack` y `result:0`.
3. Variante `combined_force_join`: A y B reciben cada uno un `gameStart_Not` con `UseDediServer:true` y `force_join{ip,port,match_type}`.
4. Variante `deferred_force_join`: A y B reciben primero `gameStart_Not` con `UseDediServer:true`; después cada uno recibe un push sin ACK con sólo `force_join{ip,port,match_type}`.
5. Variante `non_dedicated_map_load`: A y B reciben `UseDediServer:false`; exige que sus salas ya tengan `MapName` no vacío. Esta variante demuestra el viaje con mapa, no un endpoint compartido.

Forma combinada mínima por cliente:

```json
{
  "Protocol":"custom_ls_gameStart_Not",
  "custom_ls_gameStart_Not":true,
  "UseDediServer":true,
  "force_join":{"ip":"GAME_SERVER_IP","port":7777,"match_type":0}
}
```

Los identificadores, IP, puerto y `match_type:0` son ejemplos. Las claves y conversiones de tipo sí proceden del binario.

## Indeterminado y trabajo posterior acotado

- Fanout original y diferencias de payload entre host y demás jugadores.
- Tipo/valor original del marcador `custom_ls_gameStart_Not`; el cliente sólo comprueba presencia.
- Nombre de `Protocol` de un push independiente `force_join`; el despacho demostrado usa la clave.
- Valores válidos de `MapName`, `match_type` y demás enums; 1/7 y 5 tienen efectos especiales observados, pero no una tabla semántica completa.
- Formato de mapa/opciones necesario para una partida escuchando en la ruta false.
- Endpoint y autenticación posteriores a `ClientTravelInternal`, incluso si Unreal exige token u opciones adicionales.
- Condiciones internas que seleccionan rejoin/draft en `0x14155c1b0` y los flags opcionales.
- Retardo concreto obtenido de `Delay_Time_for_Force_Join`; no es una clave JSON.
- Compatibilidad dinámica: no se ejecutó el juego ni se enviaron paquetes.

## Evidencia y verificación

Artefactos principales creados en `analysis-match-start`:

- `INFORME.md`: conclusiones y límites.
- `secuencia-dos-clientes.json`: pasos comunes y variantes A/B.
- `message-schema.tsv`: campos, tipos, defaults y efectos.
- `address-map.tsv`: mapa de funciones y transiciones.
- `decompiled-core/`: `0x141507050`, `0x14361e4a0`, `0x141f6db20`, `0x1414e04a0`, `0x141a6e0c0`.
- `decompiled-travel/`: `0x141526d30`, `0x14155c1b0`, `0x141432020`, `0x141503040`.
- `decompiled-json-followup/`: getter opcional `0x141d9dae0`.
- `linear-disassembly.tsv`, `travel-thunks.tsv`, `client-travel-arguments.tsv`: instrucciones dirigidas, incluidos `ClientTravelInternal`, `ProcessEvent` y argumentos.
- `decoded-mm-strings.tsv`, `decoded-force-join-strings.tsv`, `fname-neighborhood-strings.tsv`: cadenas decodificadas.
- `force-join-string-references.tsv`: referencias a los tres marcadores principales.
- `scripts/LinearDisassembleAt.java`: desensamblado de instrucciones individuales sin seguimiento de flujo.
- `scripts/ValidateArtifacts.java`: validación de JSON, campos, TSV y estados de decompilación con Gson incluido en Ghidra.
- `verification.tsv`: resultado final de esas comprobaciones.

Todas las funciones usadas de los nuevos `summary.tsv` terminaron con estado `ok`. La validación final comprobó los dos pasos comunes, las tres variantes, correlación `pid`/`ack`, tipos de `force_join`, nueve TSV y diez funciones; todos los resultados figuran como `ok` en `verification.tsv`. Los thunks sin `.pdata` se resolvieron con desensamblado lineal de pocas instrucciones. Se usó `OverprimeScan.gpr` con `-noanalysis -readOnly`; Ghidra informó `Discarding changes` al cerrar. No se repitió el `DisassembleRange` cancelado ni se ejecutó autoanálisis general. No se ejecutó el juego, no se descargó contenido y no se modificó código Rust, cliente, servidor ni base de datos Ghidra.
