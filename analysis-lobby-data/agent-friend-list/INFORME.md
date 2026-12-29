# Protocolo frontal `ff_request_list`

## Resultado

- El request real es exactamente `{"Protocol":"ff_request_list"}`. No tiene `pid` ni campos adicionales y no recibió respuesta en la captura examinada.
- El constructor nativo es `FUN_1414bf7a0` (`0x1414bf7a0`). Envía mediante `FUN_141a71cf0`, sin registrar callback y sin crear `pid`; por tanto, esta ruta no usa el sobre `pid`/`ack` de `lobby_inven_info`.
- El receptor de amigos es `FUN_1414c46f0` (`0x1414c46f0`), llamado por el dispatcher general en `0x141a6286b`. Procesa campos por presencia y no consulta `Protocol`, `ack`, `pid`, `s_result`, `result` ni `error_code`.
- La respuesta mínima recomendada para dejar vacías las tres colecciones, compatible con las ramas del parser, es:

```json
{"Protocol":"ff_request_list","friend_lists":[],"friend_request_sent_lists":{},"friend_request_recv_lists":{}}
```

- `friend_lists` es un array. `friend_request_sent_lists` y `friend_request_recv_lists` son objetos. Sus contenedores no son intercambiables.
- El literal original de respuesta no queda demostrado: el cliente llega al parser por los campos y no compara `Protocol`. Se recomienda `ff_request_list` porque es el único literal asociado al intercambio; no aparece un literal `ff_response_list` ni equivalente en `analysis-quick/game-strings.tsv`.
- La respuesta vacía no inventa amigos, solicitudes, IDs, estados, fechas ni límite `max_friend`. Su aceptación en cliente/UI no se ejecutó.

## Request observado

Fuente: `captures/front/1798343352229-0-127.0.0.1_60777-packets.jsonl:8`.

```json
{"Protocol":"ff_request_list"}
```

La captura termina en la línea 16. Después de `ff_request_list` aparecen `custom_ls_info` y otros mensajes, pero ningún `out` de lista de amigos. La copia aislada está en `request-observed.json`.

No se encontró `ff_request_list`, `friend_lists`, `friend_request_sent_lists` ni `friend_request_recv_lists` en `server/responses-auto-join`.

## Cadena nativa

1. `FUN_1414bf7a0` construye JSON desde el literal en `0x144b7bf20` y llama a `FUN_141a71cf0` (`decompiled/1414bf7a0.c:13-18`). A diferencia de `FUN_141a716b0`, ese envío no recibe callback ni añade `pid`.
2. En recepción, `FUN_141a61cf0` comprueba primero `ack`; si no existe, llama al dispatcher general `FUN_141a62790` (`decompiled-helpers/141a61cf0.c:104-118,173-207`).
3. El dispatcher general obtiene el gestor y llama a `FUN_1414c46f0` (`analysis-scan/decompiled-receive/141a62790.c:241-246`). La referencia directa `0x141a6286b -> 0x1414c46f0` está en `function-references.tsv:7`.
4. `FUN_1414c46f0` procesa independientemente `max_friend`, las tres listas iniciales y varias notificaciones. No contiene referencias a las direcciones de `Protocol` (`0x144b795b8`), `pid` (`0x144ae1290`), `ack` (`0x144becf24`), `s_result` (`0x144b77940`), `result` (`0x144aa4564`) o `error_code` (`0x144b7c320`). La decodificación de esos literales está en `strings.tsv`.

## Sobre y estado

| Campo | Decisión | Fundamento |
|---|---|---|
| `Protocol` | Usar `ff_request_list` como nombre recomendado | Único literal asociado; el parser no valida el valor |
| `ack` | Omitir | El request no tiene `pid` ni callback; la ausencia de `ack` conduce al dispatcher general |
| `pid` | Omitir | No lo genera el constructor ni lo lee el handler |
| `s_result` | Omitir | No se lee en `FUN_1414c46f0` |
| `result` | Omitir | No se lee en `FUN_1414c46f0` |
| `error_code` | Omitir | No se lee en `FUN_1414c46f0` |

No hay una rama de éxito/error demostrada para este request. Agregar `s_result:true`, `result:1` o `error_code:0` no aporta una condición de aceptación al parser de amigos.

## Campos de la respuesta inicial

Todos son opcionales de forma independiente para el parser:

- `max_friend`: número. Si existe, se lee mediante getter numérico y se guarda en el gestor (`decompiled/1414c46f0.c:348-435`). No hay evidencia del valor que debe tener una cuenta.
- `friend_lists`: array. Su presencia vacía la colección interna, recorre sus elementos y emite la actualización (`decompiled/1414c46f0.c:504-517,543-551,629-684`). Un array vacío ejecuta el vaciado sin entrar al parser de entradas.
- `friend_request_sent_lists`: objeto. Su presencia vacía la colección de solicitudes enviadas antes de recorrerlo (`decompiled/1414c46f0.c:779-805`).
- `friend_request_recv_lists`: objeto. Su presencia vacía la colección de solicitudes recibidas antes de recorrerlo (`decompiled/1414c46f0.c:1130-1152`).

`FUN_141d9d020` comprueba el tipo JSON 5 para array (`decompiled-helpers/141d9d020.c:19-32`), mientras `FUN_141d9d230` comprueba el tipo 6 para objeto (`decompiled-helpers/141d9d230.c:19-32`).

### Respuesta mínima implementable

Archivo: `response-minimal.json`.

```json
{
  "Protocol": "ff_request_list",
  "friend_lists": [],
  "friend_request_sent_lists": {},
  "friend_request_recv_lists": {}
}
```

Las tres propiedades se incluyen para vaciar también las solicitudes pendientes. Si sólo se incluye `friend_lists`, las otras dos ramas no se ejecutan. `max_friend` se omite porque no hay un valor demostrado.

Este paquete está cerrado a nivel de estructura consumida por el parser. No demuestra el contenido que devolvía el servidor original ni una respuesta visual correcta de la UI.

## Esquema de entradas no vacías

No se propone ninguna entrada concreta. Las formas siguientes sirven para delimitar lo que el binario lee y qué datos faltan.

### Solicitudes enviadas y recibidas

Las dos colecciones son objetos cuyas claves se copian al campo interno `user_id`. Cada valor se convierte a array y se lee así:

```text
{
  "<user_id>": [
    "<user_name>",             // posición 0, string
    "<user_profile_img>",      // posición 1, string
    <creation_date>,            // posición 2, número; segundos desde 1970
    "<idp>",                   // posición 3, string, rama opcional
    "<idp_id>"                 // posición 4, string, rama opcional
  ]
}
```

Para enviadas, la clave y las posiciones se leen en `decompiled/1414c46f0.c:862-869,917-1028`. Para recibidas, en `:1188-1196,1243-1313`. La correspondencia de nombres con offsets internos se cruza con la rama nombrada `new_pending_friend_request` en `:1547-1548,1561-1562,1575-1576,1589-1590,1618-1639,1655-1686`.

El código lee siempre las tres primeras posiciones; si la longitud es mayor que tres, lee tanto la posición 3 como la 4. No debe emitirse una tupla de cuatro posiciones. Tampoco hay datos reales para rellenar las tuplas de tres o cinco.

### Lista principal de amigos

Cada elemento de `friend_lists` se convierte a array y pasa por `FUN_14149b750` (`0x14149b750`). La llamada en `0x1414c4d34` prepara `RCX`, `RDX` y `R8`; el desensamblado dirigido está en `call-1414c4d34.tsv:8-14`.

El parser común realiza estas lecturas:

```text
 0  número   estado; se compara con 2 y puede cambiar a 6
 1  string   user_id
 2  string   user_name
 3  string   user_profile_img
 4  booleano significado indeterminado
 5  número   matching_type
 6  string   sólo si estado == 2; significado indeterminado
 7  número   sólo si estado == 2; significado indeterminado
 8  número   sólo si estado == 2; significado indeterminado
 9  string   significado indeterminado
10  número   segundos Unix convertidos a fecha; significado indeterminado
11  número   segundos Unix convertidos a fecha; una fecha futura fuerza estado 6
12  no leído por esta función
13  string   idp, cuando longitud > 13
14  string   idp_id, cuando longitud > 13
```

Evidencia principal: `decompiled-helpers/14149b750.c:126-263`. La tabla con offset interno, condición y referencias cruzadas está en `friend-list-tuple.tsv`.

Las posiciones 0-5 y 9-11 se acceden sin una comprobación previa de longitud suficiente. Las posiciones 6-8 se añaden cuando el estado es 2, y las posiciones 13/14 se leen juntas bajo la condición indicada. Por ello no se recomienda fabricar entradas parciales ni asignar nombres a las posiciones aún indeterminadas.

## Protocolos y notificaciones separados

No deben volcarse en la respuesta inicial de `ff_request_list`:

- `ff_request_list_steam` (`FUN_1414bfaa0`) y `ff_request_list_psn` (`FUN_1414bf710`) son requests distintos, con sus propios constructores y temporización. `steam_friends` es una rama de entrada separada: array de objetos que pueden contener `game_info`, `s_id` y `name`; `game_info` reutiliza el parser posicional (`decompiled/1414c46f0.c:2430-2711`). El esquema de respuesta PSN no queda demostrado.
- `friend_added` es una notificación array que reutiliza `FUN_14149b750` y actualiza colecciones (`decompiled/1414c46f0.c:1374-1473`). No es el contenedor `friend_lists`.
- `new_pending_friend_request`, `new_friend_request_sent`, `friend_removed`, `fs_remove_from_sent`, `denied` y `fs_remove_from_recieve` son ramas independientes por presencia de campo.
- `friend_state` y `ff_user_state_change` actualizan estado/presencia y no sustituyen a las tres listas iniciales (`decompiled/1414c46f0.c:2105-2337`). La siguiente función concreta para continuar únicamente la rama `friend_state` es `FUN_141487720` (`0x141487720`), llamada en `decompiled/1414c46f0.c:2141`; no interviene en la respuesta vacía.
- `user_profile` pertenece a la rama de perfil, no a la lista inicial (`decompiled/1414c46f0.c:2820-2838`).

## Límites exactos

1. No hay captura de respuesta ni plantilla original. El nombre `ff_request_list` en la respuesta es una recomendación compatible, no un literal de respuesta observado.
2. No se conocen IDs de usuarios, nombres, avatares, IDP, fechas, estados reales ni el valor de `max_friend`.
3. Permanecen sin nombre las posiciones 4 y 6-9 y el dato temporal concreto de 10/11; la posición 12 no es leída por esta función. No se han rellenado por hipótesis. El catálogo completo de lecturas y la siguiente rama nativa de estados quedan identificados arriba.
4. El esquema PSN no se deriva del de Steam ni del normal.
5. La tolerancia descrita es la del código nativo. No se ejecutó Paragon/cliente/UI y no se afirma aceptación real.

## Reproducción y artefactos

Se consultaron primero `analysis-lobby-data/agent-inventory/INFORME.md`, `analysis-scan/outgoing-packet-catalog.tsv`, `analysis-scan/decompiled-outgoing/`, `analysis-scan/decompiled-receive/` y `analysis-quick/game-strings.tsv`.

Todas las exportaciones nuevas usaron el mismo `ParagonClient-Win64-Shipping.exe`, el proyecto `ghidra/parallel-project/OverprimeParallel`, `-noanalysis -readOnly` y `JAVA_HOME='C:\Program Files\Android\openjdk\jdk-21.0.13.1'`. Forma del comando:

```bash
JAVA_HOME='C:\Program Files\Android\openjdk\jdk-21.0.13.1' \
  C:/Users/Pablo/ghidra_12.2_PUBLIC/support/analyzeHeadless.bat \
  C:/Users/Pablo/overprime-revival/ghidra/parallel-project OverprimeParallel \
  -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly \
  -scriptPath C:/Users/Pablo/overprime-revival/ghidra/scripts \
  -postScript <script> <artefactos-y-direcciones>
```

Scripts dirigidos ejecutados:

- `ScanAddressReferences`: cadenas del request/listas y llamadas a `FUN_1414c46f0`/`FUN_14149b750`.
- `DecompileAtAddresses`: `0x1414bf7a0`, `0x1414c46f0`, `0x14149b750`, getters JSON y `0x141a61cf0`.
- `DecodeStringsAt`: literales de listas, notificaciones, sobre y estado.
- `DisassembleExactRange`: sólo `0x1414c4d10-0x1414c4d45` para confirmar argumentos de la llamada; Ghidra descartó los cambios por `-readOnly`.

Artefactos:

- `request-observed.json` y `response-minimal.json`.
- `string-references.tsv`, `function-references.tsv`, `strings.tsv` y `call-1414c4d34.tsv`.
- `protocol-fields.tsv` y `friend-list-tuple.tsv`.
- `decompiled/`: constructor y receptor, ambos `ok`. Las filas `function_not_found` de direcciones interiores corresponden a código ya contenido en la función extensa `FUN_1414c46f0` exportada con estado `ok`.
- `decompiled-helpers/`: parser común, getters JSON y recepción; todos `ok`.

No se crearon sondas. No se modificó Rust, plantillas, el INFORME principal ni el proyecto Ghidra, y no se ejecutó cliente/UI.
