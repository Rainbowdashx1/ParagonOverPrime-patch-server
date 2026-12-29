# Héroe visual inicial y reemplazo de placeholders

## Conclusiones

- **`lobby_inven_info` con `hero_id/equip_info` no basta para establecer el héroe visual inicial.** Ese parser actualiza un mapa de equipamiento, pero no escribe `InventoryClientData+0x28/+0x30/+0x38` ni emite el delegate de selección de colección.
- **No hay un llamador de apertura de `Collection_Hero_List` que ejecute `SelectHeroSlot`/`0x141b7b570`.** Las referencias directas sólo muestran su registro `UFUNCTION`. `OnUpdateCollectionInfo` crea los slots, pero no selecciona ninguno; el asset de la lista no tiene `ExecuteUbergraph` y el slot no contiene `SelectHeroSlot` en su name table.
- La selección local demostrada es `SelectHeroSlot -> delegate +0x378 -> FUN_141935780 -> Collection_Hero+0x284`. Al cambiar de pestaña, un `+0x284` válido puede sembrar `InventoryClientData+0x28` y habilitar Vista/Gesto.
- `Collection_Hero_View` ya fue extraído. `Bloque de texto` procede del default UMG `TextBlockDefaultValue`/`Text Block` de `Bind_TXT_HeroSubTitle`; el coreano procede del default `텍스트 블록` repetido de `Bind_TXT_Hero_Desc`. Ambos tienen bindings reales de héroe.
- El candidato de maestría record+detail sí alcanza los setters reales de texto con un `hero_id` no cero. Gesto y Vista siguen condicionados a la selección visual; las respuestas de inventario no sustituyen esa acción local.
- No se crearon estados JSON ni parches. No se modificó producción ni el informe principal, y no se ejecutó cliente/UI.

## 1. Hechos: inicialización de `+0x28/+0x30/+0x38`

### Pending hero al construir `Collection_Hero`

`FUN_14192f120` registra los delegates del widget y después ejecuta (`decompiled-open/14192f120.c:75-86`):

1. Lee `InventoryClientData+0x28`.
2. Si es distinto de cero, lo copia a `Collection_Hero+0x284`, copia `InventoryClientData+0x38` a `Collection_Hero+0x28c` y limpia `InventoryClientData+0x28`.
3. Si es cero, no escribe `+0x284`: conserva el valor previo del widget.

Por tanto, `+0x28` funciona como **pending hero de una apertura**, no como campo que el parser de inventario mantenga automáticamente. El barrido dirigido de escrituras a `+0x284/+0x28c` está en `widget-selected-hero-stores.tsv`; no apareció una inicialización nativa de `+0x284` a un héroe concreto. Esto es consistente con el `hero_id:0` capturado, sin convertir esa ausencia en una afirmación sobre todas las variantes de CDO.

### Selección del slot

`SelectHeroSlot` (`../decompiled-discovered/141b7b570.c`):

- usa el `HeroID` del slot en `slot+0x264`;
- emite el delegate global `+0x378` si cambia el héroe (`:56-62`);
- escribe `InventoryClientData+0x30 = slot+0x264` (`:63-64`).

`FUN_14192f120` enlaza `+0x378` a `FUN_141935780` (`decompiled-open/14192f120.c:24-27`). Ese receptor actualiza el modelo 3D y escribe `Collection_Hero+0x284 = param_2` (`decompiled-delegates/141935780.c:35-40`).

La cadena completa demostrada es:

```text
UFUNCTION SelectHeroSlot (slot local)
  -> delegate +0x378(HeroID)
  -> FUN_141935780
  -> Collection_Hero+0x284
  -> InventoryClientData+0x28 al entrar/cambiar de pestaña si estaba vacío
```

El último paso está en `FUN_141934ea0` (`../decompiled-initial/141934ea0.c:34-39`).

### Skin inicial

- La inicialización copia `InventoryClientData+0x38` a `Collection_Hero+0x28c` sólo cuando existe pending `+0x28` (`decompiled-open/14192f120.c:77-85`).
- La actualización de Overview `FUN_141937880` obtiene la skin base de `Collection_Hero+0x284`, la guarda en `+0x28c` y escribe `InventoryClientData+0x38` (`decompiled-selection/141937880.c:63-69`).
- El delegate de selección de skin `+0x3f0` llega a `FUN_1419357d0`, que actualiza `Collection_Hero+0x28c` (`decompiled-delegates/1419357d0.c:4-14`).

`SelectHeroSlot` por sí solo no escribe `+0x38`; la skin visual depende de estas actualizaciones posteriores.

### Quién llama `SelectHeroSlot` al abrir la lista

No se encontró ese llamador:

- `selection-references.tsv:51-56` sólo conserva los descriptores del nombre y el thunk.
- `FUN_141965c90` (`OnUpdateCollectionInfo`) recorre el catálogo, crea slots y llama `FUN_14196eec0` para configurarlos; no invoca `0x141b7b570`.
- `../../agent-hero-catalog/collection-hero-list/exports.tsv` no contiene `ExecuteUbergraph_Collection_Hero_List`.
- `../../agent-hero-catalog/collection-hero-slot/names.tsv` no contiene `SelectHeroSlot`.

La invocación restante pertenece al dispatch Unreal de la acción del widget; el llamador exacto de input no queda determinado por referencias directas. Lo que sí queda descartado es una selección automática durante la construcción de la lista examinada.

Existe un helper de fallback, `FUN_14194ef00`, que devuelve el `HeroID` del slot índice 0 (`decompiled-selection/14194ef00.c:11-26`). `FUN_1419297a0` lo usa cuando sus datos no traen héroe y entonces fija `+0x28/+0x38` (`../decompiled-equip-callers/1419297a0.c:23-44`). Esa función está registrada en el delegate `+0x4b0`, no en `OnUpdateCollectionInfo` ni en la apertura de la lista (`decompiled-open/14192f120.c:55-58`).

## 2. Hechos: por qué `hero_id/equip_info` no selecciona el héroe

La rama de `FUN_14146a1b0` lee `s_result`, `hero_id` y `equip_info`, convierte la cadena a enteros y actualiza una entrada de `HeroEquipClientData`.

Las dos funciones finales son:

- `FUN_140bf15f0`: reserva una entrada de contenedor (`decompiled-delegates/140bf15f0.c:14-41`).
- `FUN_14143ddf0`: inserta o reemplaza el valor en el mapa (`decompiled-delegates/14143ddf0.c:21-112`).

No hay escritura a `InventoryClientData+0x28/+0x30/+0x38`, llamada a `SelectHeroSlot` ni emisión de `+0x378`. En consecuencia:

- la candidata de `lobby_inven_info` sigue siendo válida para el modelo de equipamiento;
- no se le puede atribuir la selección visual inicial;
- enviar otra respuesta existente con los mismos campos y el mismo parser no añade la acción local que falta;
- no se identificó otra respuesta existente que ejecute esa acción en lugar del slot.

Esto delimita el problema a la secuencia local de selección. No se propone un mensaje JSON nuevo.

## 3. Hechos: `Collection_Hero_View` y `Bloque de texto`

### Assets verificados

Se extrajeron con Ghidra `-noanalysis -readOnly`:

- `assets/Collection_Hero_View.uasset/.uexp`, offsets de pak `3963868/3963896`.
- `assets/Collection_Hero_Stats.uasset/.uexp`, offsets `3964896/3964924`, porque Vista instancia seis de estos hijos.

Los hashes de índice primario y directorio completo coinciden en `extract-Collection_Hero_View-*.tsv` y `extract-Collection_Hero_Stats-*.tsv`.

### Defaults y bindings reales

| Export | Default recuperado | Binding y reemplazo real |
|---|---|---|
| `Bind_TXT_Hero_Desc` | `텍스트 블록` repetido (`view-hero-desc-strings.tsv:3`) | `param_1+0x270`; recibe `HeroSubName`, clave `CHAR.Hero_Modi_<id>`. |
| `Bind_TXT_HeroSubTitle` | namespace `UMG`, clave `TextBlockDefaultValue`, fuente `Text Block` (`view-subtitle-strings.tsv:2-4`) | `param_1+0x278`; recibe `HeroDescription`, clave `UI.Collection_Hero_Overview_Description_<id>`. |
| `Bind_TXT_Skill_Stat_Name` | `Stats name` (`stats-name-strings.tsv:3`) | `param_1+0x268` del hijo; recibe las claves `UI.Stat_*` y `FUN_141976570` fija también la barra. |

El literal español `Bloque de texto` no estaba serializado: el asset contiene el default localizable UMG en inglés. El offset `33776` del `.uexp` pertenece al export `Bind_TXT_HeroSubTitle`, que comienza en `60596-26888=33708` (`collection-hero-view/exports.tsv:94`).

### Cadena de actualización

`FUN_14197f7e0` lee `InventoryClientData+0x28`; si el `FName` es válido, guarda el héroe y llama `FUN_1419785d0` y `FUN_141980870` (`decompiled-view/14197f7e0.c:12-19`). Con héroe cero retorna y conserva los defaults.

`FUN_1419785d0`:

- escribe los dos textos superiores en `+0x270/+0x278` (`decompiled-view/1419785d0.c:95-118`);
- construye `UI.Stat_PhysicalPower`, `UI.Stat_MagicalPower`, `UI.Stat_AttackSpeed`, `UI.Stat_Health`, `UI.Stat_PhysicalProtection`, `UI.Stat_MagicalProtection` (`:119-184`);
- entrega cada texto y valor a `FUN_141976570` (`:185-244`).

El descriptor `HeroOverviewTableRow` tiene tamaño `0xb0` (`overview-row-pointers.tsv:90-94`). Sus propiedades exactas están encadenadas en `overview-exact-row-pointers.tsv:2-16`: `HeroName`, `HeroSubName`, `HeroDescription` y stats. Aplicando el desplazamiento de la entrada usado por el código, los campos leídos son `HeroName +0x10`, `HeroSubName +0x20`, `HeroDescription +0x30`, `Health +0x40`, coherente con `FUN_141850510` y `FUN_1419785d0`. Esto evita asignar los textos por el nombre aproximado del binding.

## 4. Hechos: actualización de Gesto

`emotion_info:[]` llega al final del parser y emite `+0x5d0`, pero el receptor `FUN_141936ac0` actualiza controles de equipamiento de la pestaña activa; no reconstruye la lista ni escribe los dos placeholders (`decompiled-view/141936ac0.c`).

Al abrir Gesto, `FUN_14197dd30`:

1. Lee `InventoryClientData+0x28` y conserva como fallback el héroe previo del widget.
2. Si ambos son cero, no entra en la construcción (`../decompiled-skin-logic/14197dd30.c:172-185`).
3. Con héroe válido, construye los slots desde los datos locales.
4. `FUN_14194a590` selecciona el primer slot que cumple su predicado nativo y llama `FUN_141964280` (`decompiled-placeholder-updates/14194a590.c:38-79`).

`FUN_141964280` es el reemplazo exacto de textos:

- copia el `NameKey` del slot a `param_1+0x2a0`, `Bind_TXT_EmotionName` (`decompiled-placeholder-updates/141964280.c:135-149`);
- compone `UI.Common_OnlyHero_` con el héroe y lo escribe en `param_1+0x2a8`, `Bind_TXT_IsHeroEmotion` (`:150-163`).

Por tanto, el candidato de `emotion_info` no actualiza los placeholders por sí mismo. Primero hace falta el héroe visual válido y la construcción de la lista; después el cliente dispone de claves reales para sustituir el coreano.

## 5. Hechos: actualización de Maestría

### El record solo no dispara la vista

`user_hero_mastery_record` termina en `FUN_1414d39a0`, que inserta/actualiza el mapa de nivel y puntos (`decompiled-placeholder-updates/1414d39a0.c:12-33`). Esa función no emite `+0xb88`.

### El detail sí dispara la vista

`hero_mastery_detail_info` almacena el detalle y termina emitiendo `+0xb88` con el héroe (`../../agent-inventory/decompiled-parsers/141514f30.c:927-969`). `FUN_14192f120` enlaza ese delegate a `FUN_141936050` (`decompiled-open/14192f120.c:71-74`).

`FUN_141936050` retorna con héroe cero. Con héroe válido (`decompiled-delegates/141936050.c`):

- lee nivel/puntos del record;
- llama `FUN_141966f80` para el nivel (`UI.MasteryLevel`, `UI.MasteryPP`);
- actualiza los tres detalles mediante `FUN_141965ca0`;
- escribe `UI.MasteryHiddenStory` y, para nivel 1/punto 0, `UI.MasteryStatDesc`;
- cambia a `Mastery_Page`.

`FUN_141965ca0` escribe (`decompiled-placeholder-updates/141965ca0.c:629-644`):

- `+0x260`: `Bind_Txt_Desc`;
- `+0x268`: `Bind_Txt_Percent`;
- `+0x270`: `Bind_Txt_Point`.

Según el detalle, las descripciones reales son `UI.MasteryHeroAvg`, `UI.MasteryHeroDamage` o `UI.MasteryTotalgold`; también usa `UI.MasteryPercent`. Estas rutas sustituyen el default `누적 평점` del widget de estadísticas.

## 6. Candidatos ya entregados: alcance corregido

- **Inventario/equipamiento:** los campos `hero_id/equip_info` alimentan el mapa. No son una corrección demostrada del héroe visual inicial y no sustituyen `SelectHeroSlot`.
- **Vista/Aspectos/Gesto:** sus actualizaciones de texto dependen de ese héroe visual válido. Conseguir datos de cuenta no elimina la condición local.
- **Maestría:** el orden record -> detail del candidato deja primero nivel/puntos y después dispara `+0xb88`. Por código es la vía que actualiza nivel, detalles y descripciones con un ID real no cero. No hace falta otra respuesta para esa actualización.
- **Respuesta existente adicional:** no se encontró una que sustituya la selección local inicial. Las respuestas de equipamiento comparten el parser de mapa; `hero_mastery_detail_info` actualiza maestría, no `Collection_Hero+0x284`.

## 7. Límites

1. No se lanzó cliente/UI y no se afirma que los setters produzcan un renderizado concreto.
2. El llamador genérico de input Unreal que pueda invocar el `UFUNCTION SelectHeroSlot` durante una acción del usuario no quedó identificado; sí se descartó una llamada directa en la apertura/actualización de lista examinada.
3. No se afirma que ningún CDO posible tenga un héroe no cero: se afirma que la inicialización examinada no elige uno y que no se encontró una escritura nativa concreta de ese tipo. El `hero_id:0` observado es la evidencia runtime disponible.
4. La suficiencia de maestría es una conclusión de flujo de código con widgets construidos y delegates enlazados; su presentación final requiere la prueba UI posterior.
5. Todos los resultados proceden de Ghidra `-noanalysis -readOnly` y assets locales. Las 38 decompilaciones conservadas tienen `Status: ok`, los logs finales no contienen errores y los cuatro assets extraídos tienen verificados los hashes primario y de directorio. Los cambios transientes de Ghidra se descartaron; no se descargó contenido ni se usó otro programa de reversing.

El mapa compacto de evidencias está en `binding-map.tsv` y el desplazamiento exacto de los campos de overview en `overview-layout.tsv`; las decompilaciones y assets citados permanecen en este directorio.
