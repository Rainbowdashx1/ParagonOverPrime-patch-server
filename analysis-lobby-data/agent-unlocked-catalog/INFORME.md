# Catálogo local desbloqueado y forma wire

## Resultado

Se reconstruyó el catálogo a partir de las tablas instaladas y de los parsers nativos:

- **41 héroes** válidos y habilitados en `DT_HeroList`.
- **227 skins** válidas para el inventario: 41 base y 186 no base.
- **58 gestos**: 25 globales y 33 específicos de héroe; ocho globales son base.
- Los IDs son únicos en cada tabla. Las listas wire están ordenadas por ID y son exactamente `hero-info.json`, `skin-info.json` y `emotion-info.json`.
- El timestamp de transporte de esta política es **`253402300799`**, correspondiente a `9999-12-31T23:59:59Z`. Todas las tuplas explícitas de skins y gestos lo usan.
- Se entrega `server/src/unlocked_catalog.rs`, aislado y std-only, con catálogo, búsquedas, validación y constructores JSON. No se registró en el crate ni se modificó producción.

`DT_HeroSkin` tiene 441 filas, pero no son 441 skins coleccionables de héroes. La tabla mezcla héroes, contenido `EditorOnly`, NPC, minions, estructuras y summons. El desglose completo está en `all-skins.tsv` y `excluded-skins.tsv`.

## 1. Fuentes y criterio de validez

Fuentes primarias:

- `../agent-hero-catalog/hero-catalog.tsv`: join ya validado entre `DT_HeroList`, overview y skin base.
- `../agent-hero-catalog/assets/DT_HeroSkin.uexp` y tablas de nombres/imports.
- `../agent-hero-selection/hero-emotion/rows.tsv`: las 58 filas y doce propiedades por fila.
- Parsers y consumidores nativos citados en las secciones siguientes.

Se repitió la exportación completa de `DT_HeroSkin`, sin el filtro de cuatro columnas del análisis anterior. El decoder consumió exactamente **614849/614849 bytes**, 441 filas y 15435 propiedades, sin bytes restantes (`hero-skin-full/rows-metadata.tsv`). Esto permitió leer `UnitType` y `EditorOnly`, además de `SkinID`, `HeroGroupID`, `SkinName` y `HeroBP`.

El criterio aplicado para una skin de inventario es:

1. `HeroGroupID` corresponde a uno de los 41 héroes registrados y habilitados.
2. `EditorOnly=0`.

En las 227 filas resultantes, `SkinName` y `HeroBP` son valores reales. Las 41 bases cumplen además `SkinID=HeroID*1000+1` y su `HeroBP` coincide exactamente con la clase registrada en `DT_HeroList`.

La exclusión de `EditorOnly=1` es la decisión de validez del catálogo basada en ese flag real del asset. No se ejecutó el cliente para afirmar el comportamiento visual del filtro.

### Desglose de las 441 filas

| Categoría | Filas | Tratamiento |
|---|---:|---|
| Héroe registrado, `EditorOnly=0` | 227 | Incluidas en `skin_info` |
| Héroe registrado, `EditorOnly=1` | 42 | Excluidas; identificadas una por una |
| Sin héroe registrado, `EditorOnly=1` | 3 | Placeholders excluidos |
| Otros `HeroGroupID`, `EditorOnly=0` | 169 | Registros de otros actores/grupos, excluidos |
| **Total** | **441** | 441 IDs únicos |

Los 269 registros asociados a los 41 héroes son, por tanto, 227 incluidas + 42 editor-only. El resto no debe copiarse a `skin_info` por el mero hecho de aparecer en `DT_HeroSkin`.

Los tres placeholders sin héroe registrado son:

- `1008001`, grupo `1008`, `SkinName=None`, `HeroBP=None`.
- `1039001`, grupo `1039`, `SkinName=None`, `HeroBP=None`.
- `1044001`, grupo `1044`, `SkinName=None`, `HeroBP=Hero_Ikra`.

Los tres tienen `EditorOnly=1` y no existe una fila correspondiente en `DT_HeroList`. Entre las 42 filas editor-only de héroes válidos, las cuatro que además carecen de `HeroBP` son `1003006`, `1009006`, `1013006` y `1017005`.

Los 169 registros de otros grupos incluyen 49 building, 63 jungle minion, 24 lane minion, 24 summons, uno `EAMT_None` y ocho con `UnitType=Hero` que tampoco pertenecen al `DT_HeroList` de jugadores: siete estatuas `4001002`–`4001008` y `5000001`.

## 2. IDs y relaciones

### Héroes

Los IDs son `1001`–`1007`, `1009`–`1038` y `1040`–`1043`: 41 valores únicos. `heroes.tsv` contiene ID, nombre de fila, clase, skin base y número de skins válidas por héroe.

`hero_info` usa exactamente:

```json
[1001,0,0,0]
```

para cada héroe, con su ID real. La lista completa está en `hero-info.json`.

La posesión se representa por presencia. Las posiciones 1 y 2 son enteros opacos conservados por el cliente; el cero reproduce el alta nativa ya analizada. La posición 3 satisface el mínimo de cuatro elementos y su conversión temporal no se conserva en `CollectionHeroInfo` (`../agent-hero-catalog/INFORME.md`, secciones 1 y 1.3).

### Skins

`skins.tsv` y `skin-info.json` contienen las 227 entradas exactas. `skins.tsv` añade:

- `source_row`: índice original cero-based en `DT_HeroSkin`.
- `skin_id` y `hero_id`: relación explícita de `HeroGroupID`.
- `name_key` y `pawn_class`: valores reales de la fila.
- `is_base`: si es la skin base del héroe.

No se completaron huecos numéricos ni se derivaron IDs inexistentes. El orden del JSON es ascendente por `skin_id`; `source_row` conserva la trazabilidad al orden original de la tabla.

### Gestos

Los 58 IDs forman estos grupos exactos:

- Globales `1010001`–`1010016`: 16 `EET_Emote`.
- Globales `2010001`–`2010009`: nueve `EET_Emote_Ani`.
- Específicos `3020001`–`3020032` y `3030001`: 33 `EET_Emotion`.

`emotions.tsv` contiene la relación `emotion_id -> hero_id`, donde `hero_id=0` significa global, además de `NameKey`, `GainedType`, `EmotionType`, `Grade`, `IsBaseEmotion` y fila original. Todas las relaciones específicas apuntan a uno de los 41 héroes.

Sólo `1010001`–`1010008` tienen `IsBaseEmotion=1`. Que otras filas tengan `EEGT_Default` no las convierte en base. La política incluye explícitamente las 58, incluidas las ocho base.

## 3. Listas `lobby_inven_info`

Las formas cerradas son:

```text
hero_info    = [[hero_id,0,0,0], ...]             // 41
skin_info    = [[skin_id,253402300799], ...]      // 227
emotion_info = [[emotion_id,253402300799], ...]   // 58
emblem_info  = []
```

`emblem_info` se mantiene vacío: esta política y estas tablas no aportan un catálogo de emblemas que debiera añadirse. El objeto completo de ejemplo es `vectors/lobby_inven_info.json`; no añade saldos, recompensas ni progreso.

El parser de skins actualiza o inserta por ID, y el de gestos hace lo mismo. `HasSkin` termina consultando presencia por ID en el inventario cuando la ruta no queda resuelta por datos locales (`decompiled-ownership/1414eccc0.c:17-43`). `HasEmotion` tiene una rama automática para la emoción base y, para el resto, busca el ID en `InventoryClientData+0x70` (`decompiled-ownership/1414ec240.c:190-216,239-259,283-292`). Estos chequeos de posesión no comparan el timestamp.

## 4. Timestamp de transporte

El `0` del alta automática de skin base no es una regla general para los pares explícitos:

1. `FUN_1414d9ef0` asegura la base con `FDateTime(GetLocalTime)+FTimespan(9999 días)` (`../agent-hero-catalog/decompiled-initial/1414d9ef0.c:47-78` y funciones de tiempo ya citadas en el informe anterior).
2. `FUN_141514760` llama primero a esa alta automática (`../agent-inventory/decompiled-parsers/141514760.c:62-75`).
3. Después lee cada `skin_info`. Si hay dos posiciones, calcula `FDateTime(1970-01-01)+seconds*10000000` y actualiza una entrada existente (`:282-308`). Por tanto, una tupla base explícita `[base_id,0]` puede sustituir la fecha futura recién asegurada por 1970.
4. `FUN_1415129b0` hace la misma conversión para `emotion_info` (`../agent-inventory/decompiled-parsers/1415129b0.c:278-304`). No hay `+9999` días en ese parser.

El cero es sintácticamente aceptado y la posesión por ID puede seguir funcionando, pero su fecha almacenada es 1970. Para representar desbloqueo permanente de forma explícita se fijó:

```text
TRANSPORT_EXPIRY_UNIX_SECONDS = 253402300799
FDateTime ticks = 621355968000000000 + 253402300799*10000000
                = 3155378975990000000
```

`FUN_141d39700` valida años `1..=9999` (`decompiled-time/141d39700.c:14-18`), por lo que `9999-12-31T23:59:59Z` está dentro del rango nativo. El valor es una constante de la política local, no una fecha recuperada de una cuenta oficial.

## 5. Equipamiento de skins

La petición nativa conserva el contrato ya localizado:

```json
{
  "Protocol": "lobby_inven_change_equip",
  "hero_id": 1002,
  "equip_skin_id": 1002006,
  "pid": 4243
}
```

Para la skin base, el cliente envía `equip_skin_id:0`. El servidor debe resolver ese cero contra la base del héroe; para una no base debe conservar y validar el ID solicitado. `resolve_skin_request` implementa ambas ramas y exige que `Skin.HeroGroupID` coincida con el héroe.

Respuestas de ejemplo:

- Base: `vectors/lobby_inven_change_equip-base.json` -> `equip_info:"[1002001]"`.
- No base: `vectors/lobby_inven_change_equip-nonbase.json` -> `equip_info:"[1002006]"`.

`equip_info` es una **cadena** con números entre corchetes, no un array JSON. En `lobby_inven_info`, la raíz contiene además `hero_id` y la selección resuelta. El módulo acepta el `ack` numérico para correlar la respuesta con `pid`.

## 6. Equipamiento de gestos

Hay dos formas wire relacionadas pero distintas.

Petición del constructor `FUN_141454460`:

```json
{"Protocol":"emotion_change_equip","hero_id":1002,"equip_info":[1010001,2010001,3020018]}
```

La función construye valores numéricos y los inserta como array mediante `FUN_141d9d3f0` (`decompiled-wire/141454460.c:27-82,109-182`; `decompiled-ownership/141d9d3f0.c`). El vector exacto está en `vectors/emotion_change_equip-request.json`.

Notificación aceptada por `FUN_14146a1b0`:

```json
{"Protocol":"user_equip_not","emotion_equip_info":[{"hero_id":1002,"equip_info":"[1010001,2010001,3020018]"}]}
```

En esta rama, `emotion_equip_info` es un array de objetos; cada objeto usa `hero_id` numérico y `equip_info` **cadena**, que se decodifica con el parser de números entre corchetes (`analysis-room-flow/decompiled-followup/14146a1b0.c`, rama `user_equip_not`). El vector está en `vectors/user_equip_not.json`.

El módulo valida que cada gesto sea global o pertenezca al héroe indicado y rechaza IDs duplicados. Los tres IDs del ejemplo sólo demuestran la codificación mixta global/animada/específica; no definen una selección inicial de cuenta.

Queda indeterminado el número máximo y la semántica posicional de los slots de gestos. El módulo transporta la lista solicitada sin imponer un máximo ni autoequipar las 58 entradas.

## 7. Clases de Pawn para skins derivadas

Las **186 skins no base válidas declaran una `HeroBP` distinta de la clase base de su héroe**. La columna `pawn_class` de `skins.tsv` es la evidencia exacta por ID. No se sustituyó ese campo por el nombre base ni se inventó una clase para las filas que carecen de él.

Consecuencia: incluir una skin en `skin_info` y aceptar `lobby_inven_change_equip` comunica posesión/selección de colección. No demuestra que el runtime independiente del servidor tenga registrada esa `HeroBP`, la cargue en el mapa de spawn o complete una partida con ella. Esa integración debe comprobarse por clase en el runtime de Pawn. Las cuatro filas con `HeroBP=None` están además marcadas `EditorOnly` y quedaron fuera del catálogo válido.

## 8. API entregada

`server/src/unlocked_catalog.rs` expone:

- `HEROES`, `SKINS`, `EMOTIONS` y `TRANSPORT_EXPIRY_UNIX_SECONDS`.
- `hero`, `skin`, `emotion` mediante búsqueda binaria.
- `skins_for_hero` y `emotions_for_hero`; esta última incluye globales y específicos compatibles.
- `validate_skin`, `resolve_skin_request`, `validate_emotion`, `validate_emotion_loadout` y `validate_catalog`.
- `hero_info_json`, `skin_info_json`, `emotion_info_json`.
- `lobby_inven_info_json` y `lobby_inven_change_equip_json`.
- `emotion_change_equip_request_json` y `user_equip_not_json`.

Los IDs editor-only y los de otros grupos no resuelven como skins válidas. Los constructores no contienen datos de cuenta, monedas, XP, recompensas ni contenido fuera de las tres tablas.

El archivo no fue registrado en `lib.rs`/`main.rs`, conforme al alcance. Tampoco se modificaron `rooms.rs`, `overprime.rs`, `hero_classes.rs`, respuestas de producción ni `patch_client`.

## 9. Verificación

Se usó `OverprimeParallel` con `-noanalysis -readOnly`; las siete decompilaciones nuevas terminaron `ok` y los cambios transientes se descartaron. No se lanzó cliente/UI ni se descargó contenido.

Comprobaciones ejecutadas:

```text
rustc --edition=2024 --crate-type lib -D warnings server/src/unlocked_catalog.rs
  OK
rustfmt --edition 2024 --check server/src/unlocked_catalog.rs
  OK
sonda temporal usando server/src/json.rs real
  catálogo, conteos, JSON, validaciones, equipamiento y ticks: OK
comparación PowerShell independiente contra las tablas
  skin_diff=0, emotion_diff=0, timestamps incorrectos=0
cargo test --manifest-path server/Cargo.toml
  OK; esta revisión define 0 pruebas
```

La sonda generó y volvió a parsear todos los vectores, comprobó `0->1002001` y `1002006->1002006`, rechazó correspondencias erróneas/editor-only, verificó las dos formas de gestos y comparó las listas compactas del módulo con los JSON exportados. Resultados en `verification.txt`.

No se ejecutó una partida ni se afirmó renderizado o spawn de las 186 clases derivadas. Las fuentes/ejecutables de sonda se retiraron de `server/target` después de verificar.

## 10. Artefactos

- `counts.tsv`: conteos y timestamp.
- `heroes.tsv`: 41 héroes y relación base.
- `skins.tsv`: 227 skins válidas y clases de Pawn.
- `emotions.tsv`: 58 gestos y relaciones completas.
- `all-skins.tsv`: las 441 filas clasificadas.
- `excluded-skins.tsv`: 214 exclusiones con motivo.
- `hero-info.json`, `skin-info.json`, `emotion-info.json`: listas exactas.
- `vectors/`: inventario completo, ACK base/no base y petición/notificación de gestos.
- `hero-skin-full/`: exportación completa y metadata de consumo exacto.
- `native-string-references.tsv`, `decompiled-wire/`, `decompiled-ownership/`, `decompiled-time/`: evidencia nativa nueva.
- `verification.txt`: resultados de ejecución.

Campos todavía indeterminados: semántica original de `hero_info[][1..3]`, fechas oficiales de cuenta, número/orden de slots de gestos y disponibilidad efectiva de cada `HeroBP` derivada en el runtime de partida.
