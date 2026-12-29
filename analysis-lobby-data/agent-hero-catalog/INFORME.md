# `hero_info`: posesión, esquema y catálogo local de héroes

## Resultado

- La posesión de un héroe se representa por la **presencia de una entrada cuyo primer entero es su `HeroID`**. No hay un flag `owned` en las posiciones 1 o 2 que deba ponerse a 1.
- `hero_info` exige al menos cuatro posiciones. El cliente conserva un struct `CollectionHeroInfo` de **12 bytes: tres enteros de 32 bits**. La cuarta posición de JSON se lee, pero esta ruta no guarda ni utiliza el valor temporal resultante.
- Las posiciones 1 y 2 quedan como **enteros opacos de cuenta**: se almacenan y actualizan, pero `HasHero`, la lista de colección y los demás usos dirigidos examinados no las leen. No hay evidencia para llamarlas nivel, XP, victorias o fechas. La compra nativa de un héroe crea exactamente `[HeroID,0,0]`.
- La instalación contiene **41 clases de héroe registradas y habilitadas en `DT_HeroList`**, vinculadas de forma explícita a IDs mediante `DT_HeroSkin.HeroGroupID`. La lista completa está en `hero-catalog.tsv`; la candidata exacta está en `hero-info-candidate.json`.
- Se entrega una respuesta local de “todos desbloqueados con datos opacos a cero”: 41 tuplas `[HeroID,0,0,0]`. Es una **elección de política local**, no una respuesta oficial ni datos recuperados de una cuenta.
- La construcción nativa de la lista de colección recorre el mapa local cargado desde `DT_HeroList` y crea slots sin consultar los tripletes de inventario. Por código, la lista puede construirse con assets locales aunque `hero_info` falte. Debe invocarse `OnUpdateCollectionInfo` con `InIsUpdateHeroList=true`; no se ejecutó la UI ni se afirma renderizado.

## 1. Esquema de `hero_info`

Cada entrada es una lista numérica de al menos cuatro posiciones:

| Pos. | Tipo conservado | Semántica demostrada | Valor para alta local nueva |
|---|---|---|---|
| 0 | `int32` | `HeroID`; clave del triplete y único campo usado por `HasHero` | ID real de `hero-catalog.tsv` |
| 1 | `int32` | Entero opaco almacenado en `CollectionHeroInfo+4`; sin consumidor semántico localizado | `0`, respaldado por la compra nativa |
| 2 | `int32` | Entero opaco almacenado en `CollectionHeroInfo+8`; sin consumidor semántico localizado | `0`, respaldado por la compra nativa |
| 3 | No se conserva en `CollectionHeroInfo` | Número leído por exigencia de longitud; la fecha temporal no tiene consumidor en esta ruta | `0` local; no representa una fecha oficial |

Evidencias:

1. El parser exige `iStack_98 >= 4` antes de seguir la ruta principal (`../agent-inventory/decompiled-parsers/141513ec0.c:164-223`). Lee las posiciones 0, 1 y 2 como números y las convierte a enteros (`:250-279`, `:305-334`, `:360-389`).
2. `FUN_1414d37e0` busca por `param_2[0]`, actualiza `param_2[1]` y `param_2[2]`, y añade structs de 12 bytes (`../agent-inventory/decompiled-envelope/1414d37e0.c:15-45`).
3. El descriptor de reflexión fija tamaño `0xc` y alineación `4` (`registration-pointers.tsv:39-41`). Su constructor confirma los mismos valores (`decompiled-pe-accessors/141a91c60.c:10-16`).
4. En la cuarta posición, el ensamblador llama al getter numérico y después construye la base 1970 (`hero-parser-full-disassembly.tsv:483-493`). Inmediatamente destruye el array temporal y llama al almacenador con el triplete situado en otra dirección de pila (`:495-499`). No hay multiplicación por 10.000.000, suma de ticks, escritura en el struct ni lectura posterior del resultado. Esto corrige la interpretación de que la fecha participara en el estado del héroe.

### 1.1 Posesión y rotación

`HasHero` está registrado en `0x141b6d540` (`helper-function-pairs.tsv:18-19`) y su cuerpo es `FUN_1414ec750`:

- Convierte el ID a entero y recorre los tripletes de `InventoryClientData+0x40`; compara únicamente `*piVar9` con el ID (`decompiled-ownership-and-ids/1414ec750.c:32-50`).
- Si `InIncludeRotateHero` es falso, el resultado depende de encontrar esa clave. Si es verdadero, también acepta el ID en la lista de rotación de `+0x150` (`:51-64`).
- Antes de esa comprobación hay una validación previa en los datos del héroe que puede devolver falso (`:23-30`); su predicado concreto no se ha nombrado en este análisis. La posesión no elimina otros filtros de disponibilidad.

`rotation_hero` mantiene una lista separada: limpia `+0x150`, añade cada ID positivo allí y lo incorpora también al conjunto `+0x160`, que recibe las altas nuevas de `hero_info` (`../agent-tutorial-noserver/decompiled/1414d3ea0.c:1180-1227`). Por tanto, rotación y posesión permanecen diferenciadas.

### 1.2 Origen de los dos ceros

El callback de compra procesa `product_list`/`product_id`. Cuando el producto corresponde al tipo de héroe (`2`), obtiene el ID y ejecuta:

```text
uStack_168 = HeroID;
uStack_164 = 0;
iStack_160 = 0;
FUN_1414d37e0(..., &uStack_168);
```

Evidencia: `decompiled-pe-accessors/141513010.c:534-554`, en particular `:546-553`. Esto demuestra que los valores `0,0` son los que el propio cliente usa para un alta nueva. No demuestra el nombre original de esos campos.

Tras poblar héroes, el cliente usa la primera posición para localizar y asegurar skins por defecto (`decompiled-initial/1414d9ef0.c:29-47`, `:60-80`); tampoco lee las posiciones 1 o 2.

### 1.3 Nivel, XP y fechas

La maestría tiene mensajes y almacenamiento propios. `user_hero_mastery_record` lee `hero_id`, `level`, `point`, `levelup`, `reward_item_id` y `mastery_info`; no forma parte del triplete (`../agent-inventory/INFORME.md:102-112`). En concreto, `level` y `point` se guardan en offsets `+0x138` y `+0x13c`, no en `CollectionHeroInfo` (`../agent-inventory/decompiled-parsers/141516590.c:256-270`, `:344-358`).

Con la evidencia disponible no se debe trasladar esa terminología a `hero_info[][1..2]`, ni llamar “fecha de adquisición” a `hero_info[][3]`.

## 2. Catálogo e IDs reales instalados

### 2.1 Fuentes y validación

Se extrajeron del pak local ya instalado, con `analysis-game-transition/scripts/DecryptPakIndex.java`:

- `Overprime/Content/table/DT_HeroList`: 41 filas, cada una con `HeroClass`, `bEnabled` y `bDisableOnDraftMenu`. Las 41 tienen `bEnabled=1` y `bDisableOnDraftMenu=0` (`hero-list/rows.tsv`). El decoder consumió exactamente 4022/4022 bytes serializados (`hero-list/rows-metadata.tsv`).
- `Overprime/Content/table/DT_Hero_Overview_Status`: 44 claves numéricas `1001`…`1044` y claves de localización `HeroName` (`hero-overview/rows.tsv`). Consumo exacto: 31716/31716 (`hero-overview/rows-metadata.tsv`).
- `Overprime/Content/table/DT_HeroSkin`: 441 filas; las columnas exportadas incluyen `SkinID`, `HeroGroupID`, `HeroBP` y `SkinName`. Consumo exacto: 614849/614849 (`hero-skin/rows-metadata.tsv`, `hero-skin/selected-rows.tsv`).

Los hashes de índice primario y directorio completo coinciden en cada extracción; véase, por ejemplo, `extract-DT_HeroList-uasset.tsv:10-12` y `:22-29`. Los SHA-256 de los doce assets usados están en `source-sha256.txt`.

El join no usa nombres de carpetas ni supone que el prefijo de una fila sea el ID. Para cada fila base con `SkinID = HeroGroupID*1000 + 1`, vincula `HeroGroupID` con `HeroBP`; después exige una coincidencia única y exacta entre ese `HeroBP` y la clase registrada en `DT_HeroList`. Las 41 clases obtuvieron una única coincidencia (`catalog-validation.tsv`). Esto resuelve también casos que un join por prefijo habría asignado mal, como Dekker=`1031` y Wraith=`1033`.

### 2.2 Lista local de héroes registrados

Los nombres siguientes son **identificadores de clase recuperados**, no traducciones añadidas. `hero-catalog.tsv` incluye además fila de tabla, flags, clave `HeroName`, skin base y fuentes cruzadas.

```text
1001  Hero_Murdock       1018  Hero_Adele         1031  Hero_Dekker
1002  Hero_Twinblast     1019  Hero_Belica        1032  Hero_Drongo
1003  Hero_Muriel        1020  Hero_FengMao       1033  Hero_Wraith
1004  Hero_Rampage       1021  Hero_Grim          1034  Hero_Riktor
1005  Hero_Kallari       1022  Hero_Howitzer      1035  Hero_Morigesh
1006  Hero_Grux          1023  Hero_Khaimera      1036  Hero_Wukong
1007  Hero_Steel         1024  Hero_Boris         1037  Hero_Iggy
1009  Hero_Sparrow       1025  Hero_Narbash       1038  Hero_Yin
1010  Hero_Sevarog       1026  Hero_Gadget        1040  Hero_Crunch
1011  Hero_Kwang         1027  Hero_Countess      1041  Hero_Terra
1012  Hero_Gideon        1028  Hero_Serath        1042  Hero_Maco
1013  Hero_TheFey        1029  Hero_Greystone     1043  Hero_Marty
1014  Hero_Shinbi        1030  Hero_Zena
1015  Hero_Revenant
1016  Hero_Aurora
1017  Hero_Phase
```

Forma compacta de los IDs: `1001–1007`, `1009–1038`, `1040–1043`; 41 IDs únicos.

Tres filas base quedan fuera de la candidata:

- `1008`: existe en overview, pero `HeroBP=None` y no tiene clase registrada en `DT_HeroList`.
- `1039`: overview vacío, `HeroBP=None` y sin clase en `DT_HeroList`.
- `1044`: `HeroBP=Hero_Ikra` en skins, pero overview vacío y sin clase en `DT_HeroList`.

Estas exclusiones evitan convertir restos de assets o placeholders en héroes desbloqueados. La lista entregada significa “registrados y habilitados en las tablas de esta instalación”; no afirma que no existan otros meshes o recursos sueltos sin registro.

## 3. Respuesta candidata justificada

`hero-info-candidate.json` contiene el array exacto de 41 tuplas, ordenado por ID. Para aplicar la política local de todos desbloqueados con altas nuevas, se insertaría como `hero_info` en la plantilla actual:

```text
{
  "Protocol": "lobby_inven_info",
  "ack": {pid},
  "s_result": true,
  "hero_info": <contenido exacto de hero-info-candidate.json>
}
```

Cada tupla es `[HeroID,0,0,0]`:

- El ID está verificado por el join de tablas.
- Los dos ceros reproducen el alta de héroe del callback de compra nativo.
- El cuarto cero satisface la longitud mínima y no altera el struct conservado en esta ruta.
- La mera presencia de cada entrada hace que `HasHero` reconozca la posesión, sin inventar un flag `1`.

La selección de los 41 IDs es una **política local “todos desbloqueados”**. Los ceros representan una elección de alta local nueva; no son nivel, XP, estadísticas ni fechas recuperados del servidor oficial. No se añaden `user_hero_mastery_record`, skins adicionales ni otros contenidos a esta candidata.

Validación independiente con `ConvertFrom-Json` y comparación contra `hero-catalog.tsv` (resultados conservados en `verification.txt`):

```text
candidate_count=41
unique_ids=41
catalog_id_diff=0
invalid_tuples=0
```

## 4. Puede la UI construir héroes sin `hero_info`

La ruta de código demuestra independencia entre **catálogo local** y **posesión de cuenta**:

1. `FUN_1414ee750` carga `DataTable'/Game/table/DT_HeroList.DT_HeroList'` (`decompiled-pe-accessors/1414ee750.c:39-48`). Recorre sus filas, comprueba el flag de habilitación y registra las clases en el mapa local de `HeroClientData` (`:138-189`).
2. `GetHeroList` está registrado en `0x141b612e0` (`hero-client-registration-pointers.tsv:66-67`). Su implementación `FUN_1414dc930` recorre el mapa `HeroClientData+0x28` y copia sus valores al array de salida (`decompiled-ui-implementations/1414dc930.c:33-40`, `:85-100`). No accede a `InventoryClientData` ni a `hero_info`.
3. El widget registra `OnUpdateCollectionInfo` en `0x141bfb1c0` (`collection-event-pointers.tsv:8-9`). El thunk invoca `FUN_141853930` con `InIsUpdateHeroList` (`decompiled-collection-widget/141bfb1c0.c:20-32`).
4. `FUN_141853930` retorna si ese flag es falso (`decompiled-collection-update-discovered/141853930.c:67-69`). Cuando es verdadero, obtiene el mismo mapa local y lo recorre (`:109-116`, `:194-203`). Tras los filtros presentes en la función, crea y configura slots con IDs y recursos de héroe/skin, y añade los IDs a la lista (`:227-296`, `:308-314`). Esta función no llama a `HasHero` ni recorre los tripletes de `hero_info`.
5. El slot tiene estados separados `bIsOwned`, `bIsRotateHero`, `InIsOwned` e `InIsRotateHero` (`collection-hero-slot/names.tsv:53-56`, `:175-176`). Esos estados pueden cambiar la presentación de posesión sin ser la fuente del catálogo.

Conclusión acotada: **el código de construcción de la lista no necesita `hero_info`; los héroes proceden de assets/tablas locales**. La posesión y la rotación modifican el estado de los slots. Falta probar en runtime el disparador de navegación, los filtros restantes y el renderizado final; este informe no afirma que una pantalla se haya mostrado.

## 5. Límites y siguiente evidencia necesaria

1. Los nombres semánticos originales de las posiciones 1 y 2 permanecen indeterminados. El descriptor de `CollectionHeroInfo` sólo aporta tamaño/alineación, y los usos cliente examinados no las nombran. Para nombrarlas hace falta el serializer/descriptor del servidor oficial o una respuesta original capturada; `FUN_1414d37e0` y `FUN_1414ec750` ya agotan la información cliente relevante para almacenamiento y posesión.
2. La semántica original de la posición 3 también queda indeterminada. Lo demostrado es que esta ruta no conserva el resultado temporal.
3. No hay respuesta oficial capturada ni valores reales de cuenta. La candidata es deliberadamente local y no debe presentarse como réplica de progresión, fechas o desbloqueos oficiales.
4. No se lanzó cliente/UI, no se afirmó renderizado y no se probaron compras, maestría ni selección de partida.
5. La candidata cubre héroes registrados/habilitados en esta instalación. Otros IDs de overview o recursos sin `HeroClass` registrado quedaron identificados y excluidos.

## 6. Reproducción y artefactos

Se usó `OverprimeParallel` con `-noanalysis -readOnly`; las funciones no predefinidas se resolvieron desde `.pdata` y los cambios transientes se descartaron al cerrar. Las decompilaciones finales citadas tienen estado `ok`. No se modificaron Rust, plantillas, ejecutables, proyectos Ghidra ni el INFORME principal.

Artefactos principales:

- `hero-catalog.tsv`: 44 filas de contexto; 41 clases registradas y tres IDs excluidos, con fuentes cruzadas.
- `hero-info-candidate.json`: array local exacto de 41 tuplas.
- `catalog-validation.tsv`: conteos y validación del join.
- `hero-list/`, `hero-overview/`, `hero-skin/`: metadatos, imports, nombres y filas decodificadas.
- `assets/`, `extract-*.tsv`, `source-sha256.txt`: contenido local extraído y procedencia.
- `hero-parser-full-disassembly.tsv`, `decompiled-ownership-and-ids/`, `decompiled-pe-accessors/`: esquema, cuarta posición, compra y posesión.
- `decompiled-ui-functions/`, `decompiled-ui-implementations/`, `decompiled-collection-widget/`, `decompiled-collection-update-discovered/`: catálogo local y construcción de la lista UI.
- `scripts/InspectHeroListPackage.java`: inspector con stride 104 validado para exports únicos.
- `scripts/ExportDataTableProperties.java`: decoder genérico de las filas serializadas, con comprobación de consumo exacto.
- `scripts/BuildHeroCatalog.java`: join y generación reproducible de catálogo/candidata.
