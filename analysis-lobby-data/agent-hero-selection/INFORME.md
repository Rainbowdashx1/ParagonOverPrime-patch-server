# Selección de héroe, skins, gestos y maestría

## Resultado

- La captura relevante más reciente envía `hero_mastery_detail_info` con `hero_id:0` y no recibe respuesta (`../../captures/front/1798359905238-2-127.0.0.1_62936-packets.jsonl:17`). Una captura posterior, `63050`, no abre estas pestañas ni añade protocolos de selección.
- El contrato compatible para comunicar equipamiento es **`hero_id` numérico en la raíz + `equip_info` como cadena** con forma `"[1002001]"`, en una respuesta con `s_result:true`. La candidata lo incorpora a `lobby_inven_info`. No existe evidencia de una clave JSON `selected_hero`, `current_hero` ni de selección dentro de `user_options`.
- La selección visual de colección también tiene estado local: `InventoryClientData+0x28` (héroe actual), `+0x30` (héroe elegido en colección) y `+0x38` (skin elegida). `SelectHeroSlot` escribe el segundo. Por tanto, la respuesta candidata es necesaria para equipamiento, pero su efecto visual inicial no queda demostrado offline.
- Las 16 tarjetas no son 16 entradas duplicadas del servidor: `Collection_Hero_Skin` declara exactamente 16 `Collection_Skins_Slot` en el asset. `UpdateHeroSkinList` recorre el catálogo local y puede salir sin actualizar cuando héroe actual y héroe del widget son cero.
- Se entrega una candidata de una sola skin base por cada uno de los 41 héroes poseídos: `HeroID*1000+1`, sin añadir las demás filas de `DT_HeroSkin`. La posesión se representa por presencia; el equipado se comunica con `hero_id`/`equip_info`, no con booleans en `skin_info`.
- La maestría mínima no necesita XP: `user_hero_mastery_record` ya inicializa `level=1`, `point=0`; `hero_mastery_detail_info` inicializa sus estadísticas a cero. Basta `Protocol` y un `hero_id` real en cada mensaje.
- Los textos coreanos comprobados son valores predeterminados serializados en widgets, no respuestas del servidor ni evidencia de un fallback de localización. Las tablas reales contienen claves de localización.
- La investigación original no ejecutó cliente/UI ni afirmó renderizado. La integración durable posterior en `server/` y los scripts de arranque se documenta en la sección 10 y en `DURABLE.md`.

## 1. Capturas y héroe predeterminado

Solicitudes relevantes en las capturas frontales:

| Captura | Hecho |
|---|---|
| `1798359905238...62936:4-7` | Inventario con 41 `hero_info`; lobby sólo añade tutorial/opciones ya conocidas. |
| `1798359905238...62936:17` | `{"Protocol":"hero_mastery_detail_info","hero_id":0}` sin respuesta. |
| `1798360486385...63050:1-32` | Captura posterior sin apertura de Héroes ni selección/equipado. |
| `1798358583036...62730:34,64` | `ff_round_state` usa `hero_name:"1002"` para esta cuenta durante el tutorial. |

En las 30 capturas `captures/front` no aparece una solicitud `user_hero_mastery_record`, `user_equip_not`, `lobby_inven_change_equip`, `skin_info`, `emotion_info` ni `emblem_info`. Los contratos de respuesta siguientes proceden del parser nativo, no de una captura oficial.

Se usa **1002 Twinblast** como héroe inicial de la política local porque es el héroe observado para esta cuenta en el tutorial. Su skin base `1002001` está verificada en `../agent-hero-catalog/hero-catalog.tsv:3`. Esto no convierte a Belica en la selección real: los literales de Belica están incrustados en el widget de gestos.

## 2. Héroe actual/seleccionado

### 2.1 Contrato JSON compatible

`FUN_14146a1b0` comprueba `s_result`, lee `hero_id`, obtiene `equip_info` como cadena y actualiza los datos de equipamiento (`../../analysis-room-flow/decompiled-followup/14146a1b0.c:67-96,184-198,258-310`). `FUN_141449050` demuestra que la cadena se parsea como números separados por comas entre corchetes (`decompiled-initial/141449050.c:27-71`).

Forma mínima incorporada a la respuesta de inventario:

```json
{
  "hero_id": 1002,
  "equip_info": "[1002001]"
}
```

La primera rama de `FUN_14146a1b0` no compara `Protocol`; por eso `lobby_inven_info` con `s_result:true` es una vía compatible. Sin una respuesta oficial capturada no se puede afirmar que ése fuera el nombre de mensaje usado por el servidor original.

`user_equip_not` tiene una rama separada para `emotion_equip_info`; no demuestra otro campo de héroe seleccionado. `user_options.tutorial_state` es independiente y no debe sustituirse por selección (`../agent-tutorial-noserver/completion/INFORME.md:95-103`).

### 2.2 Estado local que la respuesta no renombra

Los accesores nativos identifican tres valores diferentes:

- `+0x28`: lectura/escritura en `decompiled-inventory-selection/140e934f0.c` y `141501e00.c`.
- `+0x30`: lectura en `140e65810.c`; `SelectHeroSlot` lo escribe en `decompiled-discovered/141b7b570.c:38-65`.
- `+0x38`: lectura/escritura en `1414e3d40.c` y `141501e80.c`.

`FUN_141934ea0` lee el héroe del widget en `+0x284`; al abrir maestría lo convierte directamente en el `hero_id` de la solicitud (`decompiled-initial/141934ea0.c:60-90`). El cero capturado es, por tanto, el estado concreto que hay que corregir, no una traducción fallida.

`InIsUpdateHeroList` es un argumento booleano nativo de `OnUpdateCollectionInfo`, no un campo JSON. La lista desplegada de 41 héroes ya demuestra que esa ruta de actualización se ejecutó. Añadir `"InIsUpdateHeroList":true` al JSON no tiene soporte en el parser.

## 3. ACK de selección de héroe/skin

El único constructor nativo localizado para ambas acciones es:

```json
{
  "Protocol": "lobby_inven_change_equip",
  "hero_id": 1002,
  "equip_skin_id": 0,
  "pid": 4242
}
```

`FUN_1414f9260` escribe `hero_id`, `equip_skin_id` y registra callback por PID (`decompiled-initial/1414f9260.c:32-55,74-91`). Si la skin solicitada coincide con la base obtenida por `FUN_14152fe20`, envía `equip_skin_id:0` (`:60-83`).

ACK candidato:

```json
{
  "Protocol": "lobby_inven_change_equip",
  "ack": 4242,
  "s_result": true,
  "hero_id": 1002,
  "equip_info": "[1002001]"
}
```

- `ack` numérico igual a `pid` es obligatorio para el callback.
- `s_result:true`, `hero_id` y `equip_info` permiten la actualización genérica de equipamiento.
- Para `equip_skin_id:0`, la candidata resuelve `HeroID*1000+1`; para una skin distinta conserva el ID solicitado.
- No se encontró evidencia que exija un segundo ACK para la ruta mínima. El nombre original y una posible notificación adicional requieren una captura oficial.

La plantilla y el handler candidato originales probaron también `1019/1019002`. Ese ejemplo validó el formato, no la posesión. La integración actual de `server/` sólo acepta la skin base `HeroID*1000+1` para los héroes poseídos y conserva esa restricción al cargar y guardar la selección durable.

## 4. `skin_info` sin duplicados

`responses/lobby_inven_info.json` contiene 41 tuplas únicas:

```text
[1001001,0] ... [1043001,0]
```

Los IDs proceden del join `DT_HeroList`/`DT_HeroSkin` ya validado en `../agent-hero-catalog/hero-catalog.tsv`. No se incluyen skins `0101`, `0102`, superiores ni las 441 filas del catálogo.

### Timestamp

El valor `0` es sólo de transporte. Tras procesar `hero_info`, `FUN_1414d9ef0` busca cada skin base, actualiza su tiempo si ya existe o la inserta si falta (`../agent-hero-catalog/decompiled-initial/1414d9ef0.c:60-78`). El valor efectivo es:

```text
FDateTime(GetLocalTime) + FTimespan(9999 días)
```

Evidencias: `decompiled-discovered/141d609c0.c:9-12`, `decompiled-time/141d52820.c:16-20` y `decompiled-time/141d9bc60.c:22-30`. Por ello:

- no se presenta `0` como fecha oficial de cuenta;
- no se usa una fecha Unix fija ni una fórmula UTC que diferiría de `GetLocalTime`;
- se puede omitir `skin_info` completa y el alta nativa sigue produciéndose; la lista explícita sirve para dejar el contrato autocontenido.

El parser almacena/actualiza por ID, y la candidata además evita duplicados por construcción. `owned` equivale a presencia en la lista; `equipped` pertenece a `equip_info`. No hay campos `owned`/`equipped` que deban inventarse dentro de cada tupla.

### Por qué hay 16 caras iguales

`collection-hero-skin/exports.tsv:9-24` contiene 16 slots. `UpdateHeroSkinList` (`decompiled-list-updates/141b7f340.c:64-85`) sale si tanto el héroe actual como `param_1+0x264` son cero. Después recorre una copia del catálogo local obtenida por `FUN_14153c120`, no `skin_info` (`:102-195`). Poblar más skins no es una corrección de esos 16 slots; hay que establecer selección y ejecutar la actualización.

## 5. Gestos y emblemas mínimos

`DT_Hero_Emotion` tiene 58 filas. Sólo ocho son base y `EEGT_Default`:

```text
1010001 Hello       1010002 Good
1010003 Sorry       1010004 Provoke
1010005 Love_it     1010006 Angry
1010007 Question    1010008 Exclamation
```

Fuente: `hero-emotion/rows.tsv:3-92` y `hero-emotion/names.tsv:198-199`. Sus `NameKey` reales empiezan por `UI.Ingame_Emotion_Select_Btn_`. La emoción específica de Belica `3020029` usa `UI.Emotion_Belica_Emote_Salute` y no es base; no se añade.

`DT_ProfileEmblem` tiene 157 filas. La fila global predeterminada es `1100001`, `NameKey=UI.Common_Paragon`, `DescriptionKey=UI.Emb_Default_Desc`, `GainedType=EEGT_Default` (`profile-emblem/rows.tsv:3-7`).

Las listas de cuenta mínimas entregadas son:

```json
"emotion_info": [],
"emblem_info": []
```

Son formas válidas del parser y no conceden gestos/emblemas de compra. Los IDs base quedan catalogados en `default-content-candidate.json`. No se convierten en pares `[id,timestamp]` porque no se obtuvo un timestamp de cuenta demostrado para esas entradas. Afirmar que las listas vacías bastan para el renderizado de propiedad requiere la prueba de runtime pendiente.

## 6. Maestría nivel 1 sin XP inventada

Ante `hero_mastery_detail_info`, la plantilla devuelve dos mensajes:

```json
{"Protocol":"user_hero_mastery_record","hero_id":1002}
{"Protocol":"hero_mastery_detail_info","hero_id":1002}
```

- En `FUN_141516590`, la rama `user_hero_mastery_record` inicializa nivel 1 y punto 0 antes de las lecturas opcionales (`../agent-inventory/decompiled-parsers/141516590.c:71-86`). No hacen falta `level`, `point`, `levelup`, `reward_item_id` ni `mastery_info`.
- En `FUN_141514f30`, `hero_mastery_detail_info` exige `hero_id`; sus estadísticas comienzan en cero y se leen sólo si existen (`../agent-inventory/decompiled-parsers/141514f30.c:54-120,186-212`).
- `DT_Mastery` contiene 205 filas, cinco niveles por cada uno de los 41 héroes; las filas de nivel 1 existen y sus recompensas iniciales son cero (`mastery/rows-metadata.tsv`, `mastery/rows.tsv:3-44`).

El handler candidato convierte únicamente el `hero_id:0` inicial al 1002 de la política local. Cuando llega un ID real, como 1019, lo conserva. No añade XP, partidas, kills, recompensas ni historiales.

## 7. Coreano/placeholders y localización

Los literales se localizaron dentro de exports concretos:

| Widget/export | Literal serializado |
|---|---|
| `Collection_Hero_Emotion / Bind_TXT_EmotionName` | `영웅 이모트 이름` |
| `Collection_Hero_Emotion / Bind_TXT_IsHeroEmotion` | `벨리카 전용 모션` |
| `Collection_Hero_Skin / Bind_TXT_SkinName` | `영웅 스킨 제목` |
| `Collection_Hero_Proficiency_Stats / Bind_Txt_Desc` | `누적 평점` |

Offsets y cálculo `serial_offset-total_header_size` están en `placeholder-properties.tsv`; los hits originales en `hangul-scan.tsv` y `placeholder-hits.tsv`.

Esto demuestra que esos textos son valores de diseño que permanecen cuando no llega una actualización. No son claves enviadas por el servidor. Las filas reales contienen claves como `UI.Ingame_Emotion_Select_Btn_Hello` y `UI.Emotion_Belica_Emote_Salute`.

`FUN_141982df0` obtiene el texto de una skin válida y lo entrega al widget (`decompiled-skin-logic/141982df0.c:20-41`), por lo que existe la ruta de reemplazo al seleccionar datos reales. No se ha ejecutado esa ruta en runtime. No hay evidencia de que estos placeholders exijan una modificación de localización; si una clave real apareciera sin traducción `es-419`, sería un problema separado que requeriría revisar el archivo de localización correspondiente.

`Bloque de texto` no apareció en los assets extraídos hasta ahora. La siguiente tabla concreta para cerrarlo es `Overprime/Content/UI/Lobby/Flow/Collection/Collection_Hero_View` (offsets de pak `3963868/3963896`) y, si no aparece allí, los widgets de stats importados por esa vista.

## 8. Cambios entregados y verificación

Archivos aplicables:

- `responses/lobby_inven_info.json`: héroe/equipado inicial local, 41 héroes, 41 skins base y listas mínimas.
- `responses/hero_mastery_detail_info.json`: registro nivel 1 + detalle cero, con `{hero_id}`.
- `responses/lobby_inven_change_equip.json`: ACK correlado con `{pid}`, `{hero_id}` y `{equip_info}`.
- `proposed-overprime.patch`: añade `LOCAL_DEFAULT_HERO_ID=1002`, sustitución de `hero_id` y construcción de `equip_info`; resuelve la skin base cuando el request vale cero.
- `default-content-candidate.json`: IDs base, fuentes y alcance del timestamp de transporte.

Verificación offline ejecutada sobre una copia aislada que usa los módulos reales `json`, `crypto`, `rooms` y `overprime`:

```bash
cargo test \
  --manifest-path analysis-lobby-data/agent-hero-selection/verification/server/Cargo.toml \
  --target-dir analysis-lobby-data/agent-hero-selection/target
```

Resultado final en `verification/cargo-test-focused.txt`:

```text
4 passed; 0 failed
```

Las pruebas cubren:

1. 41 héroes/skins contra `hero-catalog.tsv`, IDs únicos, timestamps de transporte y listas mínimas.
2. `hero_id:0` -> 1002 sin introducir campos de progreso.
3. Conservación de un héroe real 1019.
4. ACK por PID, resolución de skin base y skin solicitada; cada respuesta pasa por `encode_session_frame` -> `next_frame` -> `decode_session_frame` -> parser JSON.

`rustfmt --check` y `patch --dry-run -p1 < proposed-overprime.patch` se usaron como comprobaciones finales. La primera compilación de la copia completa se detuvo en el módulo ajeno `accounts.rs:128` (`Option::is_none_and`); el log se conserva en `verification/cargo-test.txt`. La verificación enfocada compila el cargador y transporte reales sin modificar ese módulo.

## 9. Límites y siguiente evidencia

1. No hay respuesta oficial capturada que revele el mensaje original ni la selección inicial de cuenta. `lobby_inven_info` con `hero_id`/`equip_info` es una candidata compatible demostrada por el parser.
2. No se ejecutó UI. No se afirma que la selección inicial, las 16 tarjetas o los textos queden visualmente corregidos al aplicar las candidatas.
3. Si la selección visual sigue en cero, la siguiente función concreta es `SelectHeroSlot`/`FUN_141b7b570` y su llamador desde `Collection_Hero_List`; hay que comprobar qué evento debe invocarlo al abrir la colección. El siguiente punto de red es una captura oficial de `lobby_inven_info`/`user_equip_not`.
4. La candidata original no implementaba persistencia de cuenta ni propiedad de skins no base. La integración posterior añade persistencia durable por GUID y restringe los cambios a la skin base de cada héroe poseído; no habilita skins no base.
5. Los timestamps efectivos de gestos/emblemas y la procedencia exacta de `Bloque de texto` quedan pendientes; no se rellenaron con suposiciones.
6. No se ejecutó el cliente, no se descargó contenido y los proyectos Ghidra se usaron con `-noanalysis -readOnly`; los cambios transientes se descartaron.

## 10. Integración durable por GUID

La selección en memoria se completó con persistencia opcional en `server/src/rooms.rs`, activada por `--hero-loadout-file PATH` desde `server/src/main.rs`. `RoomService::new()` y `with_tutorial_progress_file` conservan su comportamiento; `with_hero_loadout_file` permite construir una instancia durable. El frontal guarda `[1,[[machine_id,hero_id,skin_id],...]]` con GUID canónico de 32 hexadecimales mayúsculos, duplicados canónicos rechazados, 16 MiB y 65.536 cuentas como límites.

El archivo es independiente del tutorial. La ausencia equivale a un mapa vacío y no crea el archivo hasta el primer cambio. Cada actualización guarda una copia completa mediante temporal `create_new`, `write_all`/`flush`/`sync_all` y `MoveFileExW` con reemplazo y write-through en Windows. El mapa candidato se publica y el ACK se habilita sólo después del guardado correcto. Sólo se cargan y aceptan los héroes poseídos y su skin base exacta `HeroID*1000+1`.

`server/src/overprime.rs` comparte la validación de héroe/skin con la persistencia. `server/start-local.cmd` y `server/start-network.cmd` usan `state/front-19001/heroes.json`; no se ejecutaron ni reiniciaron servicios existentes.

La verificación directa y por TCP cifrado incluyó cambios de dos cuentas, tres reinicios del proceso con el mismo archivo, canonicalización, entradas corruptas/duplicadas/inválidas, límites, independencia respecto al tutorial y un fallo real de reemplazo en Windows sin ACK ni alteración del estado o archivo previo. `cargo test` y `cargo build` aislados pasaron, al igual que `rustfmt --check` sobre los tres archivos Rust modificados. El `cargo fmt -- --check` global quedó bloqueado por formato ajeno pendiente en `src/game.rs:7-20`, que no se modificó. El detalle del formato, garantías y cobertura está en `DURABLE.md`.
