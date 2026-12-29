# Selección automática del primer héroe: ruta original y hook candidato

## Resultado

- **El cliente original ya contiene la selección automática buscada.** `FUN_141938f80` obtiene el primer héroe real de `Collection_Hero_List`, conserva `list+0x278` si ya existe selección y, si no existe, emite `+0x378(firstHero)` y fija `InventoryClientData+0x30`.
- Esa rutina se alcanza desde `FUN_14199ecc0` cuando su evento de flujo recibe `(param_2=3,param_3=0x1e)`. El delegate se registra en `FUN_1419957c0`; el thunk público es `0x141b7ec10`.
- Ninguno de los 21 widgets raíz/slot de Collection examinados contiene `SelectHeroSlot` en names, imports o exports. No hay un `Invoke/CallFunction` directo a ese nombre en sus grafos. La apertura original usa la rutina nativa anterior, no una llamada Blueprint a `SelectHeroSlot`.
- La causa runtime de que la ruta original dejara `hero_id:0` no queda determinada estáticamente: puede que el evento no se emitiera, que la lista estuviera vacía al ejecutarse o que el guard `settings+0x50` estuviera activo.
- Se propone un hook mínimo en `0x141934f4f` que ejecuta el setter original y, sólo si no hay selección actual ni pending visual, valida que exista un héroe real y reutiliza `FUN_141938f80`. Son 5 bytes en el hook y un stub de 85 bytes en relleno ejecutable verificado.
- No se modificó el ejecutable, `patch_client`, producción ni el INFORME principal. No se lanzó cliente/UI.

## 1. Demostrado: agotamiento de llamadas Blueprint y lifecycle

`widget-call-matrix.tsv` cubre los 12 widgets raíz y 9 slots de Collection:

- `SelectHeroSlot` no aparece en ninguna name table, import table ni export table.
- Por tanto, sus grafos no contienen una llamada directa codificada a ese `FName`/`UFunction`.
- Los lifecycle/open encontrados son `Collection_Hero.Construct`, `Collection_Hero.Custom_Open/Custom_Close`, `Collection_EmotionWheelSlot.OnInitialized` y `Collection_Skins_Slot.Construct`.
- `Collection_Hero_Slot` y `Collection_Skins_Slot` contienen `OnSelectedImpl`/`Select`, pero no `SelectHeroSlot`.

Esto no se apoya sólo en ausencia de una cadena suelta: la matriz comprueba names, imports y exports de cada paquete. Una llamada `Invoke/CallFunction` directa requeriría el nombre en el paquete o un import de la función.

La ruta nativa encontrada es más específica que esos grafos:

1. `FUN_1419957c0` registra `FUN_14199ecc0` en el delegate global `+0x1c8` (`decompiled-lifecycle-registration/1419957c0.c:14-19`).
2. `0x141b7ec10` es un thunk de dos argumentos byte que llama `FUN_14199ecc0` (`decompiled-lifecycle-registration/141b7ec10.c:7-31`).
3. `FUN_14199ecc0` retorna para `param_2!=3`; para `param_2==3,param_3==0x1e` obtiene `Collection_Hero` desde `param_1+0x288` y ejecuta el bloque de apertura. Una rama termina en salto a `FUN_141938f80` (`decompiled-original-caller/14199ecc0.c:41-46,67-113`; `original-auto-open-references.tsv:4`).

No se encontró un `OnVisibilityChanged` Blueprint que seleccione héroe. El lifecycle efectivo aquí es el delegate de flujo `+0x1c8` y su UFUNCTION nativa.

## 2. Demostrado: algoritmo original de selección

`FUN_141938f80` (`decompiled-delegate-emitters/141938f80.c`) realiza la apertura de colección. En su bloque de selección:

```text
firstHero = FUN_14194ef00(Collection_Hero+0x2d8)
selected  = (Collection_Hero+0x2d8)->list+0x278
FUN_141500c20(InventoryClientData, selected)
if selected == 0 and firstHero != 0:
    broadcast delegate +0x378(firstHero)
    FUN_141500c20(InventoryClientData, firstHero)
else:
    broadcast delegate +0x378(selected)
```

Evidencias exactas: `decompiled-delegate-emitters/141938f80.c:66-81`.

El guard previo exige `FUN_1414df2a0(...)+0x50 == 0` y que `Collection_Hero+0x2d8` exista (`:47-59`). Si la lista no tiene widgets, `FUN_14194ef00` devuelve cero y no hay selección.

### HeroID real, no hardcodeado

`FUN_14194ef00` (`first-slot-helper-disassembly.tsv`):

- obtiene el número de hijos de `list+0x298` mediante `0x143157de0`;
- recupera el índice 0 mediante `0x143157d30`;
- valida la clase contra `FUN_141b78dc0`;
- devuelve `slot+0x264`, el HeroID real de ese widget.

El algoritmo original no contiene un ID fijo ni depende del orden de `DT_HeroList`; usa un héroe que ya está instanciado en la colección.

### Selección manual posterior

`list+0x278` es la selección conservada por `SelectHeroSlot`. La rutina de apertura la prioriza sobre el primer héroe. El receptor `FUN_141935780` enlazado a `+0x378` actualiza `Collection_Hero+0x284`; el setter `0x141500c20` actualiza `InventoryClientData+0x30`.

## 3. Demostrado: pending hero y delegates

- `FUN_14192f120` copia pending `InventoryClientData+0x28/+0x38` al widget si `+0x28` es no cero y después limpia `+0x28`. No proporciona un primer héroe cuando ese pending es cero.
- Los demás escritores de `+0x28` revisados pertenecen a flujos de producto/recompensa o vistas con un héroe ya elegido. `FUN_1419e6f50` fija héroe/skin/emotion según el producto (`decompiled-pending/1419e6f50.c:181-223`); `FUN_1419e6d70` fija el héroe de una vista existente. Ninguno es una opción local de primer héroe por defecto.
- `delegate-378-broadcasts.tsv` cataloga los broadcasts con el inmediato `0x378`. Además del select de slots, aparecen acciones de colección/lobby que propagan un héroe ya elegido.
- La apertura original `FUN_141938f80` es la única ruta examinada que combina explícitamente `list+0x278 == 0` con `FUN_14194ef00` para elegir el primer héroe.

Por tanto, no hace falta inventar protocolo ni un setting nuevo. Lo que falta en el escenario observado es que esa apertura se ejecute con una lista poblada y el guard habilitado.

## 4. Candidato: reintento mínimo desde la apertura de pestaña

### Punto de hook

`tab-open-disassembly.tsv:33-46` muestra el estado en `0x141934f4f`:

```text
RDI = Collection_Hero
RBX = InventoryClientData
RCX = InventoryClientData
RDX = Collection_Hero+0x284
CALL 0x141501e00
```

Bytes originales verificados:

```text
0x141934f4f  E8 AC CE BC FF
```

Este call se ejecuta sólo cuando pending `InventoryClientData+0x28` era cero. Está antes de las ramas de Overview/Aspectos/Gesto/Maestría, por lo que el stub puede retornar a `0x141934f54` y dejar continuar el refresco original.

### Operaciones del stub

El stub propuesto (`original-open-hook-layout.tsv`):

1. Ejecuta `0x141501e00` original con RCX/RDX intactos.
2. Sale si `InventoryClientData+0x30 != 0`.
3. Sale si `Collection_Hero+0x284 != 0`.
4. Obtiene `Collection_Hero+0x2d8`; sale si no existe.
5. Llama `FUN_14194ef00(list,&localHero)` y sale si `localHero==0`.
6. Llama `FUN_141938f80(RDI)`, la apertura original que conserva `list+0x278` o elige `firstHero`.
7. Restaura RSP y retorna a `0x141934f54`.

Las dos guardas iniciales impiden sobrescribir selección manual posterior. La validación previa evita ejecutar el reset completo de apertura cuando todavía no hay slots. La apertura dirigida queda preservada porque un pending `+0x28` no cero omite este call site y un `+0x284` ya cargado hace salir al stub.

### ABI y stack

Windows x64:

- Al entrar al stub, `RSP mod 16 = 8`, como en cualquier función llamada con `CALL`.
- `SUB RSP,0x28` deja `RSP mod 16 = 0` antes de cada llamada.
- `[RSP+0x00..0x1f]` queda como shadow space de 32 bytes.
- `[RSP+0x20]` es el local de 8 bytes para el HeroID devuelto por `FUN_14194ef00`.
- RDI y RBX son no volátiles; las funciones originales los preservan. El stub no cambia sus valores.
- `ADD RSP,0x28; RET` restaura exactamente el stack y devuelve a `0x141934f54`.
- RAX/RCX/RDX/R8/R9 son volátiles y el código de continuación no depende de sus valores anteriores al call original.

### Bytes del hook

`original-open-hook-patch.tsv`:

```text
original:  E8 AC CE BC FF
propuesto: E8 88 26 B8 02
```

El `rel32` propuesto apunta a `0x1444b75dc`; el stub retorna al call site siguiente sin un salto adicional.

### Cueva y stub

- Relleno `.text`: `0x1444b75dc–0x1444b7fff`, 2596 bytes a cero (`code-caves.tsv`).
- Última función `.pdata`: `0x1444b7570–0x1444b75cb` (`end-cave-function-ranges.tsv`).
- Referencias dentro del relleno: 0 (`end-cave-references.tsv`).
- Stub propuesto: 85 bytes, `original-open-stub.hex`; cabe con holgura.
- Todas las llamadas usan `rel32` y sus destinos son las funciones originales verificadas.

Estos bytes son una **propuesta no escrita**. No se ha parcheado el ejecutable ni `patch_client`.

## 5. Refresco: SelectHeroSlot, FUN_141937880 y FUN_14192f120

### ¿Basta llamar `SelectHeroSlot`?

`0x141b7b570` incrementa el frame Unreal y salta a `0x14196e400`. La implementación directa exige `RCX=slot`, comprueba `slot+0x262`, marca el slot, emite `+0x378` si cambia el héroe y termina en el setter de `InventoryClientData+0x30` (`select-impl-disassembly.tsv`).

Llamarla sobre el primer slot sería una alternativa para producir la misma selección, pero **no es necesaria para reproducir la apertura original**: `FUN_141938f80` ya implementa su propia selección con `FUN_14194ef00 + broadcast +0x378 + setter`. El candidato reutiliza esa ruta y evita construir un frame Unreal o localizar manualmente el slot.

### ¿Hay que llamar `FUN_141937880`?

No como llamada adicional del stub. La emisión `+0x378` actualiza `Collection_Hero+0x284` mediante `FUN_141935780`; después, el código continúa en `0x141934f54` y ejecuta el refresco propio de la pestaña. `FUN_141937880` participa en el refresco de Overview y fija la skin base en `InventoryClientData+0x38` cuando corresponde. Añadir otra llamada duplicaría trabajo y no formaría parte del algoritmo de apertura original.

### ¿Hay que llamar `FUN_14192f120`?

No. Es la inicialización que registra delegates y consume pending hero. Debe haberse ejecutado para que `+0x378` tenga receptor, pero reejecutarla volvería a registrar callbacks y limpiaría estado. El candidato presupone esa inicialización existente y no la repite.

## 6. Sin resolver exactamente

1. **Causa runtime original:** no se puede elegir entre evento `+0x1c8` no recibido, lista vacía durante `FUN_14194ef00` o guard `settings+0x50!=0` sin una ejecución UI.
2. **Lista vacía también en el hook:** el stub sale sin reset. Si no vuelve a llamarse `FUN_141934ea0` después de poblar la lista, la selección espera una apertura/cambio de pestaña posterior; no se añadió un callback nuevo a `OnUpdateCollectionInfo`.
3. **Efectos del reset original:** `FUN_141938f80` también restablece partes de la vista. El hook está en apertura de pestaña para que esos efectos sean los de una apertura, pero una doble transición visual no queda verificada sin UI.
4. **Validación runtime de bytes:** ABI, destinos, relativos, stack y relleno están verificados estáticamente; el stub no se ha ejecutado.
5. No se afirma selección/renderizado ni refresco final de skins/gestos hasta la prueba posterior.

## 7. Artefactos

- `widget-call-matrix.tsv`: agotamiento de names/imports/exports en 21 widgets.
- `delegate-378-broadcasts.tsv`, `decompiled-delegate-emitters/`, `decompiled-original-caller/`, `decompiled-lifecycle-registration/`: ruta original y dispatch.
- `tab-open-disassembly.tsv`, `first-slot-helper-disassembly.tsv`, `select-impl-disassembly.tsv`: ABI y puntos originales.
- `end-cave-function-ranges.tsv`, `end-cave-references.tsv`: seguridad estática del relleno elegido.
- `original-open-hook-layout.tsv`: instrucciones y bytes del stub.
- `original-open-hook-patch.tsv`, `original-open-stub.hex`: propuesta exacta no aplicada.
- `scripts/`: generadores y escáneres Ghidra usados; todos con `-noanalysis -readOnly`.

## 8. Corrección de integración: cueva real y validación del ejecutable

La cueva final original `0x1444b75dc` resultó tener sólo 36 bytes contiguos en el raw de `.text`; los 2596 bytes incluían padding virtual sin respaldo en disco y no eran aptos para el stub de85 bytes. Esa ubicación fue descartada antes de escribir cualquier ejecutable.

La ubicación aplicada es `0x140575d31`, dentro de una cueva `CC` de719 bytes reales (`raw=0x575331`). Ghidra comprobó cero referencias y los bytes anteriores terminan en `F3 C3` (RET). El generador recalculó hook y relativos; evidencias en `raw-cave-validation/`.

- Hook VA `0x141934f4f`, raw `0x193454f`: `E8 DD 0D C4 FE`.
- Stub VA `0x140575d31`,85 bytes: `raw-cave-validation/stub.hex`.
- `patch_client --collection-auto-select` exige hook original y cueva `CC` antes de escribir.
- Sin la opción, la salida reprodujo byte por byte el baseline GUID anterior.
- El ejecutable aplicado tuvo89 diferencias respecto de ese baseline, todas dentro de hook/stub.
- Ghidra validó stub y destinos `0x141501e00`, `0x14194ef00`, `0x141938f80`, y también el GUID conservado `E8DFB0A34B4447428B6D8FF59B4F9147`.
- SHA256 aplicado: `64f97625534afccb79e562823eb8404f6951f43128dd5b8c38589123ede1d641`.

El ejecutable de Steam y `client-patched` contienen esa variante; `.exe.original` y el ejecutable GUID anterior se conservan. No se lanzó el cliente. La selección/renderizado real y los efectos visuales del reintento siguen pendientes de validación runtime.
