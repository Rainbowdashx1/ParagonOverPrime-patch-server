# Auditoría de red: inventario, selección, skins y gestos

## Resultado

- **Falta una respuesta de red para aplicar el equipamiento.** En la captura actual, `lobby_inven_info` lleva `ack`; ese sobre ejecuta el callback de inventario `FUN_1414d3de0`, pero no ejecuta `FUN_14146a1b0`, que es quien lee `hero_id/equip_info`. Esos dos campos son válidos para otro camino, pero quedan sin efecto en la respuesta ACK actual.
- **`user_equip_not` sin `ack` es la respuesta compatible encontrada.** Atraviesa el despachador general, ejecuta el agregador de inventario y después sí procesa `hero_id` numérico + `equip_info` como cadena `"[1002001]"`. Se entrega una candidata para la cuenta capturada en `candidates/user_equip_not-current-capture.json`.
- **El ACK actual de `lobby_inven_change_equip` tiene el mismo límite.** Su `ack` cierra el callback por PID, pero sus `hero_id/equip_info` no alcanzan el parser de equipamiento. Para aplicar el cambio hacen falta el ACK y una notificación `user_equip_not` sin `ack`; no se encontró evidencia de que el ACK solo baste.
- **Existe además un protocolo real de cambio de gestos:** `emotion_change_equip`. El constructor envía `hero_id` y un array numérico `equip_info`, sin `pid`. La respuesta nativa compatible es `user_equip_not` con `emotion_equip_info`. El servidor actual no contiene esos tres nombres y ninguna de las 35 capturas frontales los muestra.
- **Nada de lo anterior escribe la selección visual local.** Los parsers auditados actualizan inventario o el mapa de equipamiento, pero no llaman a los setters de `InventoryClientData+0x28/+0x30/+0x38`. Por tanto, Vista/Aspectos/Gesto pueden seguir sin héroe visual aun después de corregir el equipamiento por red.
- **Las 41 skins base no están duplicadas en el JSON.** La sonda comprobó 41 IDs únicos, exactamente `HeroID*1000+1` para cada uno de los 41 héroes. Las 16 tarjetas repetidas no proceden de 16 entradas del servidor.
- **`emotion_info:[]` es una forma válida para la política local de gestos base.** Los ocho gestos `1010001..1010008` son `IsBaseEmotion=1`, `HeroID=0` y `EEGT_Default`; no se añadieron adquisiciones ni timestamps. Para una acción real de cambio sí falta implementar la secuencia `emotion_change_equip` → `user_equip_not`.
- **Se corrige otra conclusión previa:** el timestamp `0` de una entrada explícita `skin_info` no queda necesariamente reemplazado por el cliente. El inicializador nativo se ejecuta antes del bucle de `skin_info`; después, `[id,0]` escribe la fecha Unix cero. Omitir `skin_info` para una cuenta base-only, o enviar después la candidata `user_equip_not`, conserva/restablece la inicialización nativa sin inventar fechas.

## 1. Evidencia de captura

Archivo principal: `../../captures/front/1798397762461-0-127.0.0.1_49255-packets.jsonl`.

- Línea 4: solicitud `lobby_inven_info`, `pid:1494680704`.
- Línea 5: respuesta con `ack:1494680704`, `s_result:true`, 41 `hero_info`, 41 `skin_info`, `hero_id:1002`, `equip_info:"[1002001]"`, `emotion_info:[]` y `emblem_info:[]`.
- Líneas 21-23 y 34-36: solicitud de maestría con `hero_id:0`; el servidor responde `user_hero_mastery_record` y `hero_mastery_detail_info` con `1002`. Estas respuestas no llevan `ack` y constituyen un control positivo de la ruta general.

Resultados mecánicos en `capture-observed.tsv` y `capture-protocol-counts.tsv`:

| Clave | Ocurrencias en 35 capturas `captures/front` |
|---|---:|
| `user_equip_not` | 0 |
| `emotion_equip_info` | 0 |
| `emotion_change_equip` | 0 |
| `lobby_inven_change_equip` | 0 |

No hay una captura del servidor oficial que revele el sobre o el orden original. Los contratos siguientes proceden del ejecutable original; la captura demuestra qué está enviando este servidor local.

## 2. El `ack` decide qué parser recibe el mensaje

`FUN_141a61cf0` busca `ack` y el callback asociado:

- Si no hay `ack`, llama al despachador general `FUN_141a62790` (`decompiled-existing/141a61cf0.c:173-207`).
- Si hay un `ack` registrado, invoca ese callback y lo elimina de pendientes (`:210-224`).

El despachador general ejecuta, en este orden (`decompiled-existing/141a62790.c:259-264`):

```text
FUN_141506ac0  -> hero/skin/emblem/emotion/mastery y otros campos de inventario
FUN_14146a1b0  -> hero_id/equip_info y user_equip_not/emotion_equip_info
```

En cambio, el callback ACK `FUN_1414d3de0` sólo llama al conjunto de parsers de inventario; no llama a `FUN_14146a1b0` (`decompiled-existing/1414d3de0.c:124-135`). `FUN_141506ac0` contiene ese mismo conjunto para mensajes generales (`decompiled-existing/141506ac0.c:121-131`).

Los constructores confirman el callback registrado:

- `lobby_inven_info`: `FUN_1414f9910` registra `FUN_1414d3de0` (`decompiled-existing/1414f9910.c:17-26`).
- `lobby_inven_change_equip`: `FUN_1414f9260` escribe `hero_id`, `equip_skin_id`, usa `FUN_141a716b0` para PID y también registra `FUN_1414d3de0` (`decompiled-existing/1414f9260.c:32-56,60-91`).

Por tanto, la afirmación anterior de que añadir `hero_id/equip_info` a **este** `lobby_inven_info` actualizaba equipamiento era incompleta: sólo es cierta cuando el mensaje sigue la ruta general sin `ack`.

## 3. Captura actual, campo por campo

| Campo de la línea 5 | Parser y efecto en el sobre ACK actual | Conclusión |
|---|---|---|
| `Protocol:"lobby_inven_info"` | El callback se localiza por `ack`; el nombre no sustituye esa correlación. | Correcto para identificar el intercambio, no selecciona héroe. |
| `ack:1494680704` | Coincide con `pid` y dirige el mensaje a `FUN_1414d3de0`. | Correcto para inventario; impide que el mensaje pase por `FUN_14146a1b0`. |
| `s_result:true` | Supera la puerta de éxito del callback. | Correcto. |
| `hero_id:1002` | `FUN_1414d3de0` no lo lee como equipamiento. | Valor poseído, pero sin efecto en este sobre. |
| `equip_info:"[1002001]"` | El getter de cadena y el parser están en `FUN_14146a1b0`, no en el callback ACK. | Forma correcta, mensaje incorrecto para aplicarla. |
| `hero_info`: 41 arrays de 4 números | `FUN_141513ec0` sí se ejecuta; exige al menos cuatro posiciones. | Estructura válida y 41 héroes únicos; no hay campo de selección visual. |
| `skin_info`: 41 pares únicos | `FUN_141514760` inserta/actualiza por ID y emite `+0x450/+0x480`. | Posesión base sin duplicados; no equipa ni selecciona. Ver timestamps en §6. |
| `emotion_info:[]` | `FUN_1415129b0` recorre cero entradas y aun así emite `+0x5d0` (`decompiled-existing/1415129b0.c:345-366`). | Válido para no declarar adquisiciones; no crea héroe visual ni equipamiento de gesto. |
| `emblem_info:[]` | `FUN_141512250` tiene el mismo formato de pares `[id,unix_seconds]`. | Válido; no interviene en selección de héroe/skin/gesto. |

`equip_info` de respuesta es una **cadena**. `FUN_14146a1b0` la obtiene con `FUN_141d9d380` (`decompiled-existing/14146a1b0.c:258-286`), y `FUN_141449050` separa los números entre `[`, `,` y `]` (`decompiled-existing/141449050.c:27-71`). No debe cambiarse por un array JSON en esta respuesta.

## 4. `user_equip_not`: respuesta compatible que falta

Las cadenas nativas están verificadas en `decoded-strings.tsv`:

```text
144b77968  user_equip_not
144b77978  emotion_equip_info
```

La primera rama de `FUN_14146a1b0` no exige un `Protocol` concreto, pero sí exige:

| Campo | Forma | Evidencia |
|---|---|---|
| `s_result` | boolean `true` | `decompiled-existing/14146a1b0.c:67-84` |
| `hero_id` | número | `:85-186` |
| `equip_info` | cadena con enteros entre corchetes | `:187-310` |

El resultado se inserta en el mapa `param_1+0x30` mediante `FUN_140bf15f0` y `FUN_14143ddf0` (`:286-310`). La rama específica comprueba después `Protocol == user_equip_not` y lee `emotion_equip_info` como array de objetos con `hero_id` y `equip_info` (`:322-374,433-507,566-698`).

**El mensaje debe ir sin `ack`.** Añadir un `ack` que coincida con otro callback desviaría el mensaje a ese callback y reproduciría el problema actual.

### Candidata entregada

`candidates/user_equip_not-current-capture.json`:

```json
{
  "Protocol": "user_equip_not",
  "s_result": true,
  "hero_id": 1002,
  "equip_info": "[1002001]"
}
```

Todos los valores proceden de la captura: héroe poseído 1002 y su skin base 1002001. No contiene `ack`, `pid`, gestos, emblemas ni fechas.

Secuencias compatibles por parser:

1. **Inicial:** `lobby_inven_info` ACK actual y después esta notificación sin `ack`.
2. **Cambio de skin:** ACK de `lobby_inven_change_equip` para cerrar el PID y una `user_equip_not` con el estado real aceptado por el servidor para actualizar el mapa.

El orden original del servidor oficial no está capturado. El orden inventario → notificación es el que además restablece las skins base nativas, como se explica en §6.

Esta candidata corrige el **modelo de equipamiento**. `FUN_14146a1b0` no emite el delegate de selección de colección ni escribe los campos visuales, por lo que no se le atribuye una corrección de placeholders o tarjetas.

## 5. Gestos: `emotion_change_equip` y `emotion_equip_info`

La cadena `emotion_change_equip` está en `decoded-emotion-strings.tsv`; sus únicas referencias directas pertenecen al constructor `0x141454460` (`emotion-protocol-references.tsv`).

El constructor demuestra (`decompiled-existing/141454460.c`):

- exige un héroe no cero (`:27`);
- escribe `hero_id` numérico (`:28-42`);
- recorre los IDs equipados y construye valores numéricos (`:109-182`);
- escribe `equip_info` con el setter de array `FUN_141d9d3f0` (`:64-74`); `FUN_141d9cb40` crea el nodo JSON tipo 5 y copia el array (`decompiled-existing/141d9cb40.c:23-45`);
- envía con `FUN_141a71cf0`, sin registrar PID/callback (`decompiled-existing/141454460.c:78-82`).

Así, el request de cambio tiene esta forma tipada, sin fijar valores no observados:

```text
Protocol: emotion_change_equip
hero_id: número no cero
equip_info: array JSON de números
sin pid
```

La notificación de vuelta compatible usa `user_equip_not` y `emotion_equip_info`; dentro de cada objeto, la respuesta `equip_info` vuelve a ser **cadena** porque la lee `FUN_141d9d380` (`decompiled-existing/14146a1b0.c:654-680`).

No se entrega una candidata concreta de gestos: la captura no contiene una selección equipada real que se pueda reproducir. Además, las ramas raíz y `emotion_equip_info` insertan el mismo tipo de valor en `param_1+0x30` (`FUN_14142e570`, `decompiled-existing/14142e570.c:13-27`); no se debe combinar arbitrariamente una skin y una lista de gestos para el mismo héroe sin evidencia de la secuencia original.

Para los gestos base, `emotion_info:[]` no es un error de formato. Las filas `1010001..1010008` tienen `IsBaseEmotion=1`, `HeroID=0` y `GainedType=EEGT_Default` (`../agent-hero-selection/hero-emotion/rows.tsv:3-98`). La construcción local contempla las entradas base y sólo consulta posesión adicional para las no base (`../agent-hero-selection/decompiled-skin-logic/14197dd30.c:621-708`).

La falta de un request al **abrir** Gesto no es por sí misma un fallo: `emotion_change_equip` es una acción de cambio. La apertura depende del héroe visual y del inventario ya recibido.

## 6. `skin_info`: orden real y timestamps

`FUN_141514760` ejecuta primero `FUN_1414d9ef0` y sólo después busca y recorre `skin_info` (`decompiled-existing/141514760.c:62-75,125-141`).

`FUN_1414d9ef0` recorre los héroes ya cargados, obtiene cada skin base y la inserta o actualiza con `GetLocalTime + 9999 días` (`decompiled-existing/1414d9ef0.c:29-78`; las funciones de fecha están citadas en `../agent-hero-selection/INFORME.md:104-116`).

Después, para cada `[id,seconds]` explícito, `FUN_141514760` convierte `seconds` desde 1970 y, si el ID ya existe, escribe ese tiempo (`decompiled-existing/141514760.c:227-233,282-308`). En consecuencia:

- con la lista actual `[id,0]`, la escritura posterior corresponde a Unix cero;
- si se omite `skin_info`, el alta base nativa ya se produjo antes del retorno por campo ausente (`:63,125-130`);
- si se envía la candidata `user_equip_not` después del ACK, el despachador general vuelve a llamar `FUN_141506ac0` → `FUN_141514760` → `FUN_1414d9ef0`, por lo que restablece la inicialización base antes de procesar `hero_id/equip_info`.

Para una política local base-only hay dos opciones compatibles: omitir `skin_info` desde el inventario inicial, o mantener el inventario y emitir después la notificación. La omisión también evita los delegates `+0x450/+0x480` del final de `FUN_141514760`; en la secuencia actual el inventario llega al entrar, antes de abrir Colección. No se afirma que el timestamp sea la causa de placeholders o duplicados.

No se propone sustituir `0` por una fecha inventada.

## 7. Qué puede arreglarse por servidor y qué no

| Área | Conclusión |
|---|---|
| Inventario de 41 héroes | Estructuralmente correcto en la captura; no falta un request de apertura equivalente a Maestría. |
| Posesión de 41 skins base | IDs únicos y correctos. No hay duplicación de red. |
| Equipamiento inicial de skin | Falta `user_equip_not` sin `ack`; los campos dentro del ACK actual no se aplican. |
| Cambio de skin | ACK por PID + `user_equip_not` con el estado real; el ACK solo no actualiza el mapa. |
| Timestamps base | Se puede omitir `skin_info` o usar inventario → notificación; no hace falta fabricar fechas. |
| Gestos base en inventario | `emotion_info:[]` es válido para no declarar compras. |
| Cambio de gestos | Falta implementar `emotion_change_equip` y la notificación `user_equip_not/emotion_equip_info` con datos reales. |
| Héroe visual `+0x28/+0x30/+0x38` | Ningún parser auditado lo escribe. La selección inicial y el refresco de Vista/Aspectos/Gesto son locales. |
| 16 tarjetas/coreano/placeholders | No se corrigen añadiendo skins, booleans de posesión ni claves JSON de selección. |
| Maestría | La secuencia record → detail sin `ack` ya sigue la ruta general y explica que funcione. |

El barrido de referencias a los tres setters está en `selection-setter-references.tsv`. No contiene llamadas desde `FUN_14146a1b0`, `FUN_1414d3de0`, `FUN_141506ac0`, `FUN_141a61cf0` o `FUN_141a62790`. Esto complementa la traza previa de selección local en `../agent-hero-selection/runtime-default/INFORME.md` y `runtime-default/fix/INFORME.md`.

## 8. Verificación y alcance

Sonda temporal ejecutada desde `server/target`:

```text
node server/target/selection-network-capture-probe.js
capture_ok files=35 heroes=41 skins=41 ack=1494680704 candidate_ok=true
```

Comprobó tipos, `ack == pid`, 41 héroes/skins únicos, relación `HeroID*1000+1`, correspondencia de la candidata con objetos poseídos y ausencia de `ack/pid/emotion_equip_info`. Resultados persistentes: `capture-observed.tsv`, `capture-protocol-counts.tsv` y `candidate-validation.tsv`.

Ghidra se ejecutó sobre una instantánea de `OverprimeParallel` bajo `server/target`, con `-process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly` y `DecompileAtAddresses`, que reutiliza funciones existentes sin lanzar análisis. Resultado: **20/20 funciones `ok`** (`decompiled-existing/summary.tsv`). Logs: `ghidra-existing.log` y `ghidra-decompile-full.log`.

No se ejecutó Paragon/UI, no se descargó contenido, no se editó producción ni se parcheó el cliente. La instantánea y las sondas temporales se eliminaron. La candidata es compatible por parser y transporte JSON, pero no está integrada ni verificada visualmente; la respuesta y el orden del servidor oficial siguen sin captura oficial.
