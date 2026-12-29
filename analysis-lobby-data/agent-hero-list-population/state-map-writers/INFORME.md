# `ProductClientData+0x28`: estructura, escritores investigados y filtros de producto

**Etiqueta: Investigación.** Alcance limitado a este directorio y a lectura estática de Ghidra/assets/capturas ya existentes. No se modificó producción, plantillas, `patch_client`, cliente instalado, documentación compartida ni servicios. No se ejecutó Paragon/UI ni la sonda de población retirada por agent81.

## Resultado ejecutivo

1. `metadata` es **`OP_GameInstance+0x2f8 = ProductClientData`**, una instancia de `OP_ProductClientData` de tamaño `0x88`. Su TMap de estados tiene base `+0x28`, entradas de `0x1c` bytes, tipo en `entry+0x10` y activación en `entry+0x11`.
2. El constructor nativo `FUN_141bb3820` inicializa el TMap y el filtro de roles **vacíos**. No inserta ninguna entrada ni escribe Activated. La vtable sólo añade el destructor; no apareció un inicializador virtual de contenido.
3. **No quedó identificado el escritor que crea las entradas o cambia su activación.** Tampoco quedó demostrado un contrato `lobby_response`/inventario/SDK que pueda activar los 41 héroes. Por tanto, este informe no propone JSON ni atribuye la población a red o assets sin evidencia.
4. Se corrigió una identificación importante del informe padre: `DataManager+0x11f8` es **`ProductDataMap`**, no un mapa derivado de `HeroSkinTableRow`. La variable llamada `hero` por el decompilador es una fila derivada de `OPProductTableRow`.
5. En esa fila, `hero+0x10` es **`Category`** y `hero+0x30` es **`Sell_Type`**. La puerta de población admite `Category=Both(1)` o `Collection_Only(3)` y exige `Sell_Type==1`.
6. Los **41 productos ordinarios de héroe** tienen `Category=Both`, `Sell_Type=1` y su `ItemOutgame.ItemType=Hero`. Existe un duplicado adicional para Khaimera (`ProductID=990000003`, mismo `ItemOutgameID=20001023`) con `Category=None/Sell_Type=0`, que no pasa esas puertas. El orden de candidatos exportado desde assets no es una medición del orden runtime del TMap.
7. El siguiente paso útil es una medición segura y pasiva de counts/filtros, sin invocar funciones nativas ni CDF, o una inspección dirigida sólo si aparece nueva evidencia que vincule una función concreta con `ProductClientData+0x28`. No debe repetirse la sonda de agent81 ni otro lote amplio de Ghidra.

## 1. Identidad y layout demostrados

### 1.1 Owner y clase

- `func_141536050` salta a `FUN_141536060`; éste obtiene el GameInstance válido y devuelve `*(OP_GameInstance+0x2f8)` (`decompiled-product-lookup/141536060.c:5-28`).
- Los descriptores nativos sitúan:
  - `HeroClientData` en `OP_GameInstance+0x278`;
  - `InventoryClientData` en `+0x2a0`;
  - `SkinClientData` en `+0x2f0`;
  - `ProductClientData` en `+0x2f8`.
  Evidencia: `game-instance-fields.tsv` y `game-instance-fields-2.tsv`.
- `FUN_141bb1b10` registra `OP_ProductClientData`, tamaño `0x88`, alineación 8 y constructor `FUN_141bb3820` (`decompiled-product-class/141bb1b10.c:7-15`; `product-class-string.tsv`).
- `HeroSelectDataTable_UserLogin/NewUserPass` pertenecen a descriptores `+0x328/+0x330` de otro objeto de flujo. No son esta clase ni este TMap; no se reabrió esa identificación.

### 1.2 Constructor

`FUN_141bb3820` (`decompiled-product-class/141bb3820.c:10-24`) deja:

```text
ProductClientData+0x28/+0x30/+0x48/+0x50/+0x5c  TMap vacío
ProductClientData+0x54                         0x80
ProductClientData+0x58                         -1
ProductClientData+0x78/+0x80                   filtro de roles vacío
```

No hay llamada de inserción ni escritura de una entrada. `FUN_141bb3d00` destruye el filtro y llama `FUN_141520790(ProductClientData+0x28)` (`decompiled-remaining-state-routes/141bb3d00.c:7-18`). `FUN_141520790` resetea/libera el contenedor; no publica estados (`decompiled-product-map-lifetime-small/141520790.c:5-24`).

### 1.3 Entrada y predicados

Layout demostrado por los lectores:

```text
map base                 ProductClientData+0x28
valid_count              *(i32*)(map+0x08) - *(i32*)(map+0x34)
entries                  *(void**)(map+0x00)
entry_stride             0x1c
entry.key                FName en +0x00
entry.product_type       byte en +0x10
entry.activation         byte en +0x11
entry.next               i32 en +0x14
```

Los ocho bytes de `entry+0x08` no se nombran en este informe: los predicados examinados no bastan para cerrar su semántica.

Métodos nativos:

| Método | Implementación | Resultado demostrado |
|---|---:|---|
| `IsActivated` | `0x14153ed20` | `activation==1` |
| `IsBanned` | `0x14153ee00` | `activation==2` |
| `IsDisabled` | `0x14153f010` | clave ausente => true; presente => `activation==0` |
| `IsDisabledOrBanned` | `0x14153f0f0` | composición de los anteriores |
| `IsHeroItem` | `0x14153f270` | `product_type==2` |
| `IsHeroSkinItem` | `0x14153f380` | tipo de skin |
| `IsEmblemItem` | `0x14153f130` | tipo de emblema |
| `GetProductClientData` | `0x141536060` | devuelve `OP_GameInstance+0x2f8` |

Nombres/thunks: `product-native-registration.tsv`, `product-native-names.tsv`, `decompiled-product-thunks/` y `decompiled-product-accessors/`. La tabla nativa de `EOutgameItemActivationType` también codifica Disabled=0, Activated=1 y Banned=2 (`product-enum-values.tsv:10-15`).

Para pasar `IsHeroDisabled` se necesita una clave presente y `activation!=0`. Un mapa vacío deja todos los héroes disabled; el constructor por sí solo no puede activarlos. Banned=2 no rechaza por `IsHeroDisabled`, aunque el slot conserva ese estado mediante `IsHeroBanned`.

## 2. Escritores encontrados y límite exacto

### 2.1 Escritores del objeto investigado

| Función | Escritura demostrada | ¿Pobla/activa héroes? |
|---|---|---|
| `FUN_141bb3820` | Cabecera de TMap y filtro de roles vacíos | No |
| `FUN_141bb3d00` | Destructor de ProductClientData | No |
| `FUN_141520790` | Reset/liberación del TMap | No; destruye/limpia |

**No se encontró una inserción, copia de entrada, move-assignment ni actualización de `entry+0x11` atribuible a `ProductClientData+0x28`.** El origen de clave, ProductID/tipo y activación permanece abierto.

### 2.2 Cobertura de la búsqueda ya realizada

- `product-getter-callers.tsv` contiene las 206 llamadas directas a los getters `0x141536050/0x141536060`, más salto/thunk. Los llamadores de la capa `0x1414d…/0x1414e…` fueron resueltos con `data-layer-function-ranges.tsv` y revisados en `decompiled-data-layer/`: consultan producto, canonización, Activated/Banned/Disabled o construyen salidas; no insertan en este TMap.
- `FUN_1414d4c70` y `FUN_1414d5050`, inicialmente interesantes por conservar el puntero de producto, terminan consultando `FUN_14153ed20`; no escriben el mapa (`decompiled-data-layer/1414d4c70.c:96-137`, `decompiled-data-layer/1414d5050.c:280-290`). En `1414d4c70`, el puntero se reutiliza después para otro objeto UI; su escritura posterior no es ProductClientData.
- `FUN_14153ef40`, el último método del bloque nativo sin clasificar, también es lector: obtiene una fila, consulta `ItemOutgame` y comprueba tipo 3/grade 200 (`decompiled-product-missing-method/14153ef40.c:16-35`).
- `product-identity-helper-callers.tsv` recoge las referencias a `FUN_141535380` y `FUN_141533430`. Las rutas de datos ya decompiladas son lectores. Los lotes posteriores de funciones UI problemáticas no produjeron archivos y no se reintentaron en esta reanudación.
- Los escaneos raw de stores no encontraron `byte [base+0x11]=0/1/2` ni la variante con base desplazada `+9`. Produjeron muchos falsos positivos de stack y estructuras ajenas; no se conservan como prueba de ausencia.
- Las copias candidatas revisadas pertenecen a structs mayores, geometría/animación o tablas distintas. En particular, las escrituras `+0x10/+0x11` de `0x143943cfd/0x1439462b2` cuantizan componentes con `*127.0`; no son activación de producto.

Límite de cobertura: los escaneos de bytes no descartan un helper que reciba un puntero ya ajustado, copie el valor completo o reemplace el contenedor. La conclusión es **“escritor no identificado en las rutas examinadas”**, no “el ejecutable no contiene escritor”.

## 3. `ProductDataMap`: corrección de `hero+0x10/+0x30`

### 3.1 Descriptores y cargador

Los descriptores nativos fijan (`product-data-manager-descriptors.tsv`):

```text
DataManager+0x548   ProductDataTable
DataManager+0x11f8  ProductDataMap
```

`FUN_1414b3bb0` recorre `ProductDataTable`, valida `OPProductTableRow` y ejecuta `FUN_141470c30(DataManager+0x11f8, key, row+8)` (`decompiled-product-map-loader/1414b3bb0.c:21-59`).

`FUN_141470c30` inserta entradas de `0xc0` bytes y copia la fila con `FUN_14147b7a0` (`decompiled-product-row-builder/141470c30.c:17-54`). El copiador demuestra estos campos (`decompiled-product-row-builder/14147b7a0.c:12-23`):

```text
derived+0x08  ProductID
derived+0x10  Category
derived+0x11  Shop_Display
derived+0x12  IsCashProduct
derived+0x14  ItemID
derived+0x18  ItemAmount
derived+0x1c  Price_Gold
derived+0x20  Price_Diamond
derived+0x24  Grade
derived+0x28  HeroID
derived+0x30  Sell_Type
```

`FUN_141536140` recorre ese mapa, toma `derived+0x14` como ItemID, consulta `ItemOutgameTable` con `FUN_141533430` y compara `ItemOutgame+0x0c` con el HeroID entero (`../decompiled/141536140.c:148-186`). Por eso la variable `hero` es una fila de producto compatible con el héroe, no `HeroSkinTableRow`.

### 3.2 `ItemOutgameTableMap`

`DataManager+0x1848` es `ItemOutgameTableMap` (`item-outgame-map-descriptors.tsv`). Su cargador `FUN_1414b1eb0` toma filas de `DataManager+0x670` e inserta con `FUN_14146ec60` (`decompiled-item-outgame-map-loader/1414b1eb0.c:22-66`). Las entradas son de `0x38` bytes y conservan ItemType, ItemTypeID, MaxAmount e icono (`decompiled-data-manager-init/14146ec60.c:44-69`).

`FUN_141535380` busca por `ItemTypeID` y devuelve la clave FName de ese mapa (`decompiled-product-lookup/141535380.c:143-164`). Esto explica la canonización HeroID -> ItemOutgameID usada antes de consultar el TMap de activación.

### 3.3 Significado real de los filtros

La tabla nativa de `EProductCategory` codifica (`product-enum-values.tsv:2-9`):

```text
None=0, Both=1, Shop_Only=2, Collection_Only=3
```

Por tanto, el filtro `((hero[+0x10]-1)&0xfd)==0` admite **Both o Collection_Only**. La puerta `hero[+0x30]==1` es **Sell_Type==1**. No es `bEnabled` de `DT_HeroList` ni `UnitType` de `HeroSkinTableRow`.

Los hechos anteriores siguen siendo válidos en sus propias tablas: las 41 skins base tienen `UnitType=Hero/EditorOnly=0`, y las 41 filas de `DT_HeroList` tienen `bEnabled=1/bDisableOnDraftMenu=0`. Esos datos no deben usarse para nombrar los bytes de `ProductDataMap`.

## 4. Auditoría de assets de producto

Se extrajeron del PAK local ya instalado, verificando SHA-1 del índice primario/directorio (`product-assets-extract.tsv`):

- `DT_Product`: 347 filas, 22 propiedades por fila; `316307/316307` bytes serializados consumidos y cero restantes (`product-table/rows-metadata.tsv`).
- `DT_Product_SDK`: 44 filas, dos propiedades por fila; `4346/4346` bytes consumidos y cero restantes (`product-sdk-table/rows-metadata.tsv`).
- Ninguna de las dos contiene ActivationType/Disabled/Banned. `DT_Product_SDK` contiene `NetmarbleSDKID` y `ProductNameKey`.

El script `scripts/AuditProductHeroRows.js` aplica la misma relación que el código:

```text
Product.ItemID = ItemOutgame.rowName
ItemOutgame.ItemType = Hero
ItemOutgame.ItemTypeID = HeroID del catálogo de 41
```

Resultado final (`product-hero-filters.tsv`, `product-hero-filters-summary.tsv`):

```text
hero_rows=41
product_matches=42
unique_hero_ids=41
unique_item_outgame_ids=41
Category=Both y Sell_Type=1: 41 productos ordinarios
ItemOutgame.ItemType=Hero: 42 coincidencias
duplicado adicional: hero 1023 / ProductID 990000003
  ItemOutgameID=20001023, Category=None(0), Sell_Type=0 => reject
```

Las columnas `serial_candidate_index/count` sólo describen el orden de los candidatos en el asset. No afirman qué entrada devuelve el TMap en runtime. Queda como límite medir la fila efectivamente devuelta para 1023 si ese héroe falla Category/Sell_Type en la sesión.

## 5. Protocolos y rutas SDK examinados

| Ruta | Escritura demostrada | Relación con activación de héroes |
|---|---|---|
| `hero_info` en `FUN_141513ec0` -> `FUN_1414d37e0` | Tripletes de `InventoryClientData+0x40` y conjunto de IDs | Posesión; no escribe ProductClientData |
| Compra `product_list/product_id`, `FUN_141513010` | Consulta ProductClientData/ProductDataMap y actualiza inventario | No se demostró inserción ni cambio de activación |
| `shop_featured_activation/product_info`, `FUN_141518dd0` | TMap de destacados en `param_1+0x1b8`, entradas `0x14`, bool en `+8` | Estructura distinta; no puede atribuirse a este TMap |
| `smart_shop_product_list`, `FUN_1415193d0` | Comprueba presencia y emite notificación | No lee elementos ni estados |
| SDK `HandleGetProductList/ReceiveSDKProductList` | `FUN_1419d0030/FUN_1419ea480` construyen/actualizan UI de tienda | No escriben el TMap investigado |
| `banned_heroes`, `FUN_141446b10` | Array en otro objeto de emparejamiento (`lVar10+0x60`) | No escribe ProductClientData |

Evidencias existentes: `product-protocol-references.tsv`, `../../agent-hero-catalog/decompiled-pe-accessors/141513010.c:528-564`, `../../agent-inventory/decompiled-parsers/141518dd0.c:211-258`, `decompiled-product-sdk-real/` y `decompiled-remaining-state-routes/141446b10.c:229-286`.

Estas rutas no justifican añadir campos de activación a `hero_info`, `user_equip_not`, `product_info` ni `lobby_response`. La ausencia de un contrato en esta cobertura tampoco demuestra que no exista otro parser todavía no identificado.

## 6. Validación ejecutada

### 6.1 Ghidra

Forma común de los comandos satisfactorios:

```bash
JAVA_HOME='C:\Program Files\Android\Android Studio\jbr' \
  C:/Users/Pablo/ghidra_12.2_PUBLIC/support/analyzeHeadless \
  C:/Users/Pablo/overprime-revival/ghidra/parallel-project OverprimeParallel \
  -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly \
  -scriptPath C:/Users/Pablo/overprime-revival/ghidra/scripts \
  -postScript DecompilePeFunctionsAt.java <salida> <direcciones .pdata>
```

Los `summary.tsv` de los directorios conservados registran `ok` para las funciones citadas. Ghidra informó `Discarding changes ... read-only`; no se guardaron cambios en el proyecto.

Extracción/decodificación:

- `RosterPakExtract.java`: índice primario y directorio con SHA-1 válido; cuatro assets extraídos con tamaños/hash registrados.
- `InspectHeroListPackage.java`: metadatos/names/imports/exports de ambas tablas.
- `ExportDataTableProperties.java`: consumo exacto indicado en la sección 4.
- Auditoría final:

```bash
node analysis-lobby-data/agent-hero-list-population/state-map-writers/scripts/AuditProductHeroRows.js
```

Terminó con código 0 y produjo los conteos 41/42/41 más el duplicado documentado. Las primeras suposiciones del script —una coincidencia por héroe y todos los candidatos con gates válidos— resultaron falsas; se corrigieron para conservar los 42 candidatos y validar explícitamente 41 productos ordinarios más el evento rechazado.

### 6.2 Fallos y trabajos no completados

- El lote `bash-quyojna5` quedó sin progreso al crear `0x14153d220`; se canceló tras 617 s.
- `bash-oq2cw11q` quedó en la función grande `0x14166f640`; se canceló tras 612 s. Las dos funciones pequeñas necesarias se exportaron después por separado.
- `bash-3sy03eoj` quedó en el lote de cinco sitios UI; se canceló tras 449 s sin archivos.
- El intento con `AutoAnalysisManager.setIgnoreChanges(true)` informó que no tenía efecto fuera del hilo de análisis; `bash-x7y398ib` se canceló tras 317 s. El último intento acotado tampoco dejó decompilados completos. No se reintentaron esas cinco funciones en esta reanudación.
- Hubo `LockException` intermitentes. Se comprobó la lista de procesos y sólo se detuvieron hijos Java asociados a estas tareas. Al cierre no quedan tareas background ni procesos Java de esta investigación.
- No se ejecutó Cargo porque no se modificó fuente Rust. No se ejecutó UI ni protocolo nuevo.

## 7. Hashes

Binario analizado:

```text
E:/SteamLibrary/steamapps/common/Overprime/Overprime/Binaries/Win64/ParagonClient-Win64-Shipping.exe.original
SHA-256 6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4
```

Assets extraídos:

```text
DT_Product.uasset       63f49a7848812a4d13949f14cd385b133f805a68f2738e5386f656e0d3a75db1
DT_Product.uexp         1fe3f2b034db5c63ac400649c536cf435e8f24569b09ea73e14e3e91f1ef439f
DT_Product_SDK.uasset   bde3930dbe245acc61050c1eb40c448a928009091644ce09964f5bf39e4c8079
DT_Product_SDK.uexp     548d15131ed8f93a90a1819996c3609e9e25cfd4c7f8ea7b7b637aaba04f1ed5
```

Resultados de auditoría:

```text
product-hero-filters.tsv          611501020ad329fe7422dafedba3861c8fb675040d2087c623637a6dbab9aac5
product-hero-filters-summary.tsv  518ec45e0d486ca0302d421984798109d3ccee54ef02d73c131564a95a098e92
```

## 8. Archivos y limpieza

Archivos creados/modificados sólo bajo `state-map-writers/`:

- `INFORME.md`: informe de investigación.
- `assets/`, `product-assets-extract.tsv`, `product-table/`, `product-sdk-table/`: assets y decodificación.
- `product-hero-filters.tsv`, `product-hero-filters-summary.tsv`, `scripts/AuditProductHeroRows.js`: auditoría reproducible.
- Descriptores/referencias y decompilados conservados en los directorios citados: constructor/clase, getters/thunks, capa de datos, loaders de ProductDataMap/ItemOutgameTableMap, destructor y rutas SDK/protocolo.
- Se retiraron escaneos raw masivos, copias candidatas ajenas, scripts exploratorios y lotes sin resultados. `hero-select-field-accesses.tsv` se eliminó por sus falsos positivos de stack. No se borraron assets ni evidencia citada.

No se crearon servicios, clientes, sondas, targets Rust ni artefactos de despliegue que limpiar.

## 9. Handoff

### Hechos que no deben reabrirse

- `metadata=ProductClientData`, offsets de GameInstance, constructor vacío y layout `0x1c/+0x10/+0x11`.
- `HeroSelectDataTable_UserLogin/NewUserPass` no son metadata.
- `DataManager+0x11f8=ProductDataMap`; `hero+0x10=Category`, `hero+0x30=Sell_Type`.
- Los 41 productos ordinarios pasan Category/Sell_Type; el duplicado 990000003 de Khaimera no.
- Las rutas `product_list`, `product_info`, SDK Product List, `banned_heroes` y `hero_info` descritas arriba no son escritores demostrados del TMap.

### Límite que permanece

No se conoce quién crea las claves ni quién escribe Activated/Banned en `ProductClientData+0x28`. En consecuencia, tampoco se conoce un contrato de red capaz de activar a todos. No debe proponerse JSON ni otro hook de selección a partir de este informe.

### Siguiente paso recomendado

1. **Prioridad: medición pasiva y segura de counts/filtros**, diseñada desde cero tras el crash de agent81; no reutilizar esa sonda, no invocar funciones nativas/CDF y no ejecutar UI desde esta tarea. Los valores útiles son `state_count`, filtro de roles, fila de producto efectivamente seleccionada, Category/Sell_Type, canonización HeroID -> ItemOutgameID y primer fallo por héroe.
2. Para interpretar esa medición, el orden de funciones ya identificadas es:
   - `FUN_14153f010`: ausencia/estado cero => disabled;
   - `FUN_141535380`: canonización por ItemOutgameTableMap;
   - `FUN_141536140`: selección de fila ProductDataMap, incluida la ambigüedad 1023;
   - `FUN_14197f830`: orden de filtros y creación del panel.
3. Si se continúa en estático, exigir primero una referencia nueva que vincule una función concreta con `ProductClientData+0x28`. No repetir escaneos amplios, los cinco sitios UI problemáticos ni las funciones lectoras ya cerradas. La escritura indirecta con puntero ajustado o copia completa del contenedor sigue siendo el hueco técnico concreto de la cobertura actual.
