# Inventario de partida: BuyItem, CombineItem, Swap, Sell y Undo

## Resultado

Se reconstruyeron el estado y las reglas demostrables de los cinco RPC y se añadió `server/src/game_inventory.rs`, un módulo independiente y `std`-only. No está registrado ni conectado al dispatcher.

El módulo trabaja con oro, posesiones e historial suministrados explícitamente. No contiene saldo inicial, grants, objetos poseídos, precios inventados ni una semilla para IDs runtime. Devuelve eventos de inventario de alto nivel; no implementa el framing de bunches ni prueba aceptación por el cliente.

La evidencia nativa está en `native-addresses.tsv`; los catálogos derivados están en `item-catalog.tsv` e `item-combinations.tsv`; la validación está en `rust-validation.tsv`.

## 1. Corrección de direcciones

| RPC | Dirección cerrada | Función |
|---|---:|---|
| `BuyItem` 92 | `0x141757500` | Construye un bulk de una entrada y llama a `0x1417576f0` con silent=0, history=1, replicate=1 |
| `CombineItem` 103 | `0x14175f320` | Valida, descuenta componentes, consume, añade y sincroniza |
| `RequestSwapItem` 154 | `0x141770fb0` | Delega en `0x141714fb0` |
| `SellItem` 160 | **`0x1417722f0`** | Vende, repone oro y guarda undo |
| `ShopItemUndo` 187 | `0x141777730` | Extrae la última entrada y restaura el snapshot |

La dirección suministrada `Sell0x14176ba20` no es la venta: pertenece a la función `0x14176b9d0..0x14176ba54`, que sólo valida un objeto y llama a `0x143ba5f50`/`0x14338e970`. No accede al inventario, precio, oro ni historial. `rpc-summary.tsv` ya señalaba `0x1417722f0`, y la decompilación confirma que ésa es la venta.

Todas las funciones citadas se exportaron con `OverprimeParallel`, `-noanalysis -readOnly`; los cambios de disassembler/decompiler se descartaron al cerrar.

## 2. Activos y catálogo

Se revisaron primero los assets existentes. Sólo estaba `DT_Item_Outgame`, con `ItemOutgameTableRow` y campos que no corresponden a estas rutinas. El CDO ya extraído de `OPDataManagerBP` conecta `ItemDataTable` con `DT_Item` e `ItemCombinationDataTable` con `DT_ItemCombination`.

Se extrajeron únicamente esas dos tablas del `pakchunk0-WindowsClient.pak` local. El índice y directorio del pak verificaron SHA-1. Los hashes de los cuatro archivos están en `assets/pak-extraction.tsv`.

| Dato | Resultado |
|---|---:|
| Filas `DT_Item` | 134 |
| Filas `DT_ItemCombination` | 303 |
| Suma de `BuyCount` | 567 |
| Bytes sin consumir en cada export | 0 |
| `ItemPrice` | 50..3500 |
| `MaxItemAmount` | 1..6 |
| Apilables | 11 |
| `UseHiddenSlot=true` | 5 |
| `UnSellable=true` | 0 |
| `SellBlockTime!=0` | 0 |

`item-catalog.tsv` conserva IDs, grupo, grado, precio, cantidad máxima, refill, apilado, hidden, venta y flags asociados. `item-combinations.tsv` conserva las filas originales `ItemID/SourceItemID/BuyCount`.

Hay 12 IDs fuente y 13 IDs objetivo de recetas sin definición en `DT_Item`; se enumeran en `unresolved-item-references.tsv`. No se rellenaron sus precios o definiciones. Un objetivo sin definición devuelve `UnknownItem`; los nodos ausentes siguen las ramas nativas de datos nulos.

### Adaptador local de componentes

Las funciones nativas operan sobre un array interno de `FName` en el objeto de datos (`+0x190`, count en `+0x198`). No se aisló el loader que materializa ese array desde el DataTable.

Por ello, la conversión de `Catalog::from_tsv` que repite `SourceItemID` `BuyCount` veces es una política del adaptador TSV, no una rutina nativa verificada. Las filas crudas se conservan y `Catalog::set_components` permite sustituir la lista derivada por la lista observada en runtime. Las reglas nativas de valuación, consumo y grupo descritas abajo sí están cerradas sobre esa lista.

## 3. Estado nativo

### Oro e historial

- El oro usado por estas rutinas está en `UnitBase+0x42c`, como `float`.
- `0x141781cf0` redondea el delta y lo suma a ese campo.
- El historial está en `UnitBase+0x638`, count en `+0x640`.
- Cada entrada ocupa 24 bytes: un `TArray` de registros de 20 bytes y un ajuste de oro float.
- Cada compra, combinación o venta crea un snapshot de ocho slots, en el orden `9,10,11,12,13,14,15,16`.
- `0x1417a8090` copia y elimina sólo la última entrada: undo es LIFO. Swap no crea una entrada.

El módulo representa los deltas de tienda como `i32`, ya que los precios y deltas aplicados en estas rutas son enteros. El saldo inicial se exige como `i32`; desbordamientos devuelven error local. Esta representación y sus comprobaciones son una salvaguarda local frente al `float` nativo.

### Instancias e IDs

La instancia runtime conserva:

```text
+0x00  FName del objeto
+0x08  amount:int32
+0x0c  runtime instance ID:int32
+0x10  datos del objeto
+0x20  SlotData compartido
```

`SlotData` recibe el índice estático de tabla en sus primeros cuatro bytes, slot en `+4` y `ESDT_Item=1` en `+5`. Son IDs distintos:

1. `0x1414460e0` busca el índice estático por `FName` en un mapa global. No se demostró que sea el orden de `DT_Item`; `table_unique_index` queda como entrada opcional y nunca se deduce del row index.
2. `0x1416b1d80` obtiene el ID runtime de un contador compartido en el estado de juego (`+0x558`), devuelve el valor anterior y lo incrementa. Si falta la dependencia devuelve `-1`.

`InstanceIdSource` obliga al integrador a proporcionar ese allocator. No existe una implementación por defecto ni una semilla supuesta.

## 4. Slots válidos y ausencia de guardas

`slots.tsv` contiene la tabla completa.

- Selección automática Starter: `9..10`.
- Selección automática de otros grados: `11..16`.
- Snapshot de undo y `SyncInventoryAll`: `9..16`.
- El helper de capacidad regular cuenta `11..17`; por eso una posesión en slot17 puede influir en la guarda de combinación aunque slot17 no se seleccione automáticamente ni se sincronice en el array de ocho.
- El conversor nativo puede mapear un séptimo índice regular a17, pero los bucles de tienda/undo se detienen en16.

No hay una validación general de rango en los cinco handlers:

- Swap exige que exista el origen; acepta el target como clave del mapa.
- Buy acepta un slot explícito no cero si está libre.
- Combine usa un slot explícito libre; si está ocupado busca otro de la categoría.
- Sell usa el origen si existe.

El módulo conserva esas claves como `Slot(u8)`. Restringir todos los comandos a `9..16` añadiría una regla que las rutinas no tienen.

## 5. Reglas por transacción

### BuyItem 92

`0x141787ad0` y `0x1417576f0` demuestran:

1. El objeto debe existir y no estar bloqueado por el filtro del modo de juego. Ese filtro es la entrada `item_blocked`.
2. `ItemPrice <= oro`.
3. Si `MaxItemAmount!=0`, el total actual debe ser menor que el máximo. No se comprueba `actual+amount<=máximo`.
4. El número de entradas del `TMap` debe ser menor que seis.
5. Se usa el slot explícito libre o el primero libre de la categoría.
6. `amount=max(1,Refillable)`.
7. Se cobra `ItemPrice` una vez; no se multiplica por `amount`.
8. Undo guarda el estado anterior y `gold_delta=+ItemPrice`; la compra aplica `-ItemPrice`.
9. Se suprime el sync individual y se emite `SyncInventoryAll` al final.

### CombineItem 103

`0x1414e41c0` devuelve un float en `XMM0`: suma `ItemPrice` de cada componente válido encontrado y de las recursiones. `0x1414db450` calcula por separado qué componentes consumir.

```text
owned_value = valuación recursiva de componentes poseídos
cost        = ItemPrice(target) - owned_value
charged     = max(cost,0)
```

Reglas cerradas:

- No exige tener el árbol completo; lo que falta se paga dentro del coste restante.
- Si un componente directo está poseído, la valuación lo retira una vez de la lista y suma su precio. Si no tiene definición aporta cero y no lo retira de esa lista.
- El plan de consumo usa el componente directo si está presente; si falta, baja recursivamente a sus fuentes. La lista tiene una entrada por instancia, no una por unidad de carga.
- Guardas: oro suficiente, grupo incompatible, máximo y espacio. Los códigos nativos son `Success=1`, `MaxItemAmount=2`, `NotEnoughGold=3`, `NoEmptySlot=4`, `AlreadyHasGroupItem=5`.
- La regla de grupo permite el mismo objeto y los componentes que participan en la combinación.
- La guarda de espacio cuando `owned_value==0` cuenta dos activos o seis regulares. Un apilable ya poseído la evita. El estado hidden externo se requiere cuando corresponde.
- Para grados distintos de Starter elimina los componentes planeados y puede colocar el resultado en el menor slot liberado, con tope16.
- Undo guarda `charged`; la combinación aplica `-charged`.
- Al terminar emite `SyncInventoryAll`.

Cuando varias instancias del mismo `FName` compiten por la selección del `TMap`, el módulo devuelve `AmbiguousItemSelection` en vez de inventar su orden de hash.

### RequestSwapItem 154

- Requiere origen existente.
- Si target existe intercambia ambas instancias; si no, mueve la instancia.
- Conserva amount y runtime IDs; actualiza el slot dentro de cada instancia.
- No altera oro ni historial.
- Emite `SyncInventoryAll` si tiene éxito.

### SellItem 160

- Requiere origen, definición y que no sea `UnSellable`.
- Si `SellBlockTime>0`, consulta el bloqueo restante; `>0.1` impide la venta. Los 134 objetos actuales tienen tiempo cero, por lo que no necesitan ese dato.
- Lee `ingame_shop_sell_rate` mediante `0x1414a1c00`. El fallback nativo de la llamada es `1.0`; el valor efectivo de configuración no está cerrado y es un argumento obligatorio en la API.
- El ensamblador calcula, antes de `AddGold`:

```text
x       = float(ItemPrice) * sell_rate
refund  = round_ties_even(2*x + 0.5) >> 1
```

- No apilable: elimina el slot completo y devuelve un único `refund`.
- Apilable: si el total es al menos dos, resta una unidad; si no, elimina la instancia. El reembolso no se multiplica por la cantidad eliminada.
- Undo guarda `-refund`; la venta aplica `+refund` y emite `SyncItem` individual.

### ShopItemUndo 187

1. Si el historial está vacío no hace nada nativamente; la API devuelve `EmptyUndo`.
2. Extrae la última entrada.
3. Recorre `9..16`. `0x14144b2c0` compara únicamente `FName` y amount, no runtime ID ni el campo slot almacenado.
4. Los slots iguales se conservan, incluido su runtime ID actual.
5. Para los demás elimina lo actual y restaura FName/amount del snapshot con un runtime ID nuevo.
6. No vuelve a validar precio, grupo, máximo ni capacidad.
7. Aplica el ajuste guardado; no recalcula con los precios actuales.
8. Suprime los borrados individuales, emite altas `SyncItem(IsRemoving=false)` para restauraciones y termina con `SyncInventoryAll`.

## 6. Respuestas InventoryManager

Metadata de `PSInventoryManager`: class-info `0x144ec9150`, cuatro propiedades replicadas, base dos y `SerializeIntMax=10`.

| RPC | Handle | Descriptor | Parámetros | Dirección |
|---|---:|---:|---|---|
| `INV_SyncItem_S2C` | 6 | `0x145de5a20` | `ItemInfo`, `IsRemoving` | Multicast fiable |
| `SyncInventoryAll_S2C_Internal` | 7 | `0x145de5cf0` | `ItemsList` | Multicast fiable |

`ItemInfo` ocupa 20 bytes en las rutas nativas:

```text
+0x00  FName item
+0x08  amount:int32
+0x0c  runtime instance ID:int32
+0x10  slot:byte
```

`0x1416fb440` construye exactamente ocho registros para `9..16`; los vacíos son registros cero. El lookup del descriptor UStruct mediante su ops getter no quedó resuelto, pero los parámetros UFunction y el layout anterior sí están cerrados por `metadata/response-properties.tsv` y `0x141432b90`.

Antes de emitir estas respuestas hace falta exportar/mapear el `PSInventoryManager` real con su owner y usar su NetGUID. El PC C2S no lleva esa referencia. El módulo devuelve `InventoryResponse::{SyncItem,SyncInventoryAll}`; la serialización y asignación de secuencia fiable pertenecen a la integración.

Ninguna de las cinco rutinas conecta `gold_point`, diamantes o posesiones `DT_Item_Outgame` con este estado de partida. Esos campos de lobby no se usaron para inicializar oro o inventario.

## 7. API añadida

`server/src/game_inventory.rs` expone:

- `Catalog::from_tsv`, `set_components`, `set_table_unique_index` y acceso a filas crudas.
- `InventoryState::new(gold)` para un estado vacío explícito y `from_parts(gold,items,undo)` para restaurar estado real.
- `buy_item`, `combine_item`, `request_swap_item`, `sell_item`, `shop_item_undo`.
- `InstanceIdSource`, `TransactionResult`, `InventoryResponse`, `ItemInfo`, `UndoEntry`.
- `CatalogError` e `InventoryError` para datos ausentes, ambigüedad y condiciones rechazadas.

Las operaciones validan sobre un clon y publican el estado al terminar. La atomicidad, los errores de overflow, la detección de ciclos y los errores de ambigüedad son salvaguardas locales; los handlers nativos normalmente fallan en silencio y no ofrecen esos errores.

## 8. Campos indeterminados y límites

1. Saldo inicial, posesiones iniciales, historial previo y grants: no hay valores por defecto.
2. Valor efectivo de `ingame_shop_sell_rate`: entrada obligatoria; sólo se cerró el fallback nativo 1.0.
3. Semilla del contador runtime e índices globales de tabla: entradas externas, nunca row index ni cero supuesto.
4. Orden del `TMap` con duplicados: selección ambigua explícita.
5. Filtro de modo, hidden-slot y timers de venta: contexto externo cuando el catálogo lo requiere.
6. Loader `BuyCount -> array +0x190`: no aislado; expansión TSV etiquetada como adaptador local y lista reemplazable.
7. Nombres reflejados internos de cada campo UStruct: no exportados; offsets y significado binario sí cerrados.
8. No se ejecutó Paragon/UI ni se afirma compra, inventario o undo funcionando en cliente.

## 9. Verificación y artefactos

- `rustfmt --edition 2024 --check server/src/game_inventory.rs`: correcto.
- `rustc --edition=2024 --crate-type=lib --emit=metadata server/src/game_inventory.rs`: correcto.
- Sonda temporal con los TSV reales: 134 objetos, 303 recetas, compra/swap/undo, compra/venta/dos undos, combinación/undo, preservación de IDs, ambigüedad y errores sin mutación. Resultado: `catalog=134 combinations=303 transactions=ok ambiguity=ok undo_identity=ok errors=ok`.
- Detalle en `rust-validation.tsv`.
- No se añadieron tests permanentes ni dependencias. La sonda y sus binarios se eliminaron; no se ejecutó el cliente.

Directorios de evidencia: `decompiled-seed/`, `decompiled-core/`, `decompiled-rules/`, `decompiled-leaves/`, `decompiled-full/`, `decompiled-replication/`, `instructions/`, `metadata/`, `assets/` e `inspect/`.
