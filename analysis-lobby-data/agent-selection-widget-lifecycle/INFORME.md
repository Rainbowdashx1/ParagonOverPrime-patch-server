# Lifecycle de selección y refresco de Collection_Hero

## Resultado

- **El evento común fiable es la terminación de `FUN_14197f830`, la rutina que realmente puebla `Collection_Hero_List`.** La ejecuta `NativeConstruct` de la lista y también los dos callbacks originales asociados a `OnUpdateCollectionInfo`/actualización. El punto elegido, `0x141980290`, está después de crear, configurar y agregar todos los slots y después de liberar los temporales de población.
- **La causa común estructural es que poblar la lista no establece el héroe visual.** Vista, Aspectos y Gesto no toman un héroe del primer slot por sí mismos: consumen `InventoryClientData+0x28` y/o el héroe conservado por su widget. `Collection_Hero+0x284` se establece por la selección original `delegate+0x378`, no por `OnUpdateCollectionInfo`.
- Se propone un hook independiente en `0x141980290` y un stub de **171 bytes** en `0x140557008`. Conserva el guard original `settings+0x50`, usa `list+0x278` o el `HeroID` real del primer slot, sincroniza `InventoryClientData+0x30/+0x28` **antes** de emitir `+0x378`, y deja que el receptor original escriba `Collection_Hero+0x284` y ejecute su refresco.
- No se registran delegates nuevos, no se fija ningún `HeroID`, no se traducen placeholders y no se propone protocolo adicional. El stub comparte la ruta original de selección; su diferencia es ejecutarse cuando la lista ya está poblada.
- Los bytes, destinos, ABI, stack y cueva raw fueron verificados estáticamente. **No se escribió producción ni ningún ejecutable y no se lanzó Paragon/UI.** La presentación final requiere validación runtime posterior.

## 1. Evento posterior a población

### `NativeConstruct` de la lista

`list-registration-disassembly.tsv` demuestra tres hechos en `FUN_141956660`:

1. `0x14195666e` carga `FUN_141965c90` y `0x1419566a2–0x1419566a9` la registra en el delegate original `+0x420`.
2. `0x1419566ae` carga `FUN_14197f830` y `0x1419566e2–0x1419566e9` la registra en `+0x348`.
3. `0x1419566ee–0x1419566f6` termina con un salto a `FUN_14197f830`; por tanto, la propia construcción nativa puebla la lista.

El thunk `OnUpdateCollectionInfo` es sólo:

```text
0x141965c90  TEST R8B,R8B
0x141965c93  JNZ  0x14197f830
0x141965c99  RET
```

Esto unifica los tres caminos de actualización en una sola implementación. No hay que volver a enlazar `+0x420`, `+0x348` ni `+0x378`.

### Qué garantiza el epílogo

En `FUN_14197f830`, `R13` recibe `RCX=Collection_Hero_List` en `0x14197f862`. Cada iteración válida:

- configura el slot mediante `FUN_14196eec0` en `0x141980161`;
- lo agrega al panel `list+0x298` mediante `FUN_143139500` en `0x141980170`;
- termina el bucle en `0x141980180–0x141980186`.

El hook definitivo está más tarde, en el `CALL` del stack cookie (`0x141980290`). Entre el último `AddChild` y ese call, el código libera arrays, mapas y temporales (`list-body-epilogue-disassembly.tsv:38-83`). `R13` sigue conservando la lista y todavía no se restaura el epílogo. Es un punto posterior a población más limpio que interceptar cada `AddChild` o el inicio del thunk.

## 2. Relación con Construct, Custom_Open y apertura original

### `Collection_Hero.Construct`

`FUN_14192f120` registra los delegates del padre. En particular:

- `0x14192f1ad` carga `FUN_141935780`;
- `0x14192f1d7–0x14192f1de` lo enlaza a `delegate+0x378`.

Después, `0x14192f46a–0x14192f4c1` consume pending: si `InventoryClientData+0x28` es no cero, copia héroe/skin a `Collection_Hero+0x284/+0x28c` y limpia `+0x28`. No elige un primer héroe.

Este orden ofrece además un fallback para el candidato: si la lista se construyera antes que el padre y todavía no existiera receptor `+0x378`, el pending fijado por el stub queda disponible para que este Construct lo consuma.

### `Custom_Open`

Los exports `Custom_Open`, `Custom_Close` y `Construct` del asset ocupan 58 bytes cada uno; sus bytes se conservan en `lifecycle-export-bytes.tsv`. Las tablas de names/imports/exports ya examinadas no contienen una llamada nombrada a `SelectHeroSlot` u `OnUpdateCollectionInfo`. No apareció una función nativa específica de `Custom_Open` con un ABI y una posición posterior a slots comparables a `FUN_14197f830`; no se propone parchear bytecode UMG.

### Apertura `FUN_141938f80`

La apertura original sí contiene el algoritmo de selección: primer slot mediante `FUN_14194ef00`, selección conservada `list+0x278`, broadcast `+0x378` y setter `+0x30`. Su dispatch por `flow+0x1c8` es independiente de esta línea. El candidato reutiliza sus operaciones esenciales y conserva el guard `settings+0x50`, pero se ejecuta tras el evento de población en vez de suponer que la apertura ya encontró hijos.

El mapa completo está en `call-graph.tsv`; los eventos considerados y descartados están en `event-matrix.tsv`.

## 3. Candidato: estado común y refresco original

El stub implementa exactamente esta secuencia:

```text
repetir FUN_1443f1b00 (stack cookie desplazado)
si R13 == 0: salir
settings = FUN_1414df2a0(R13)
si settings+0x50 != 0: salir                 // guard original

hero = R13->list+0x278
si hero == 0:
    hero = FUN_14194ef00(R13)               // slot 0 real -> slot+0x264
si hero == 0: salir

inventory = FUN_1414ddc50(R13)
si inventory != 0:
    FUN_141500c20(inventory, hero)           // InventoryClientData+0x30
    FUN_141501e00(inventory, hero)           // InventoryClientData+0x28

collection = FUN_1414e1050(R13)
si collection != 0:
    FUN_1414d3b90(collection+0x378, hero)    // broadcast original

retornar a 0x141980295
```

Fijar pending **antes** del broadcast es deliberado: `FUN_1414d3b90` invoca los receptores sincrónicamente (`delegate-378-broadcast-disassembly.tsv:8-34`). El receptor `FUN_141935780` ejecuta `FUN_141939aa0`, escribe `Collection_Hero+0x284` y llama `FUN_1419368a0`. Cualquier consulta de héroe realizada por ese refresco ya encuentra un pending válido.

Si no hay receptor todavía, no se crea uno: pending queda para el Construct original del padre. Si ya existe, la selección se completa por el camino nativo. En reconstrucciones posteriores se respeta `list+0x278`, que es donde `SelectHeroSlot` conserva la elección manual.

## 4. Aplicación a Vista, Aspectos y Gesto

- **Vista:** `FUN_14197f7e0` deja de salir por `InventoryClientData+0x28` inválido. El refresco original posterior puede ejecutar `FUN_1419785d0/FUN_141980870` y escribir textos y stats reales.
- **Aspectos:** la siguiente entrada original a `FUN_141980ae0(Collection_Hero+0x2e8)` encuentra pending o héroe previo válido, fija `+0x264`, construye la lista y puede emitir el delegate de skin `+0x3f0`.
- **Gesto:** la siguiente entrada original a `FUN_14197dd30(Collection_Hero+0x2f0,0)` encuentra pending o héroe previo válido, construye sus slots y llega a la selección/actualización original de emoción.
- **Maestría:** conserva su ruta independiente record/detail y `delegate+0xb88`; el candidato no la sustituye.

**Caso de pestaña ya activa:** el receptor de selección llama `FUN_1419368a0`, pero esa función no invoca directamente `FUN_141980ae0` ni `FUN_14197dd30`. Si Aspectos o Gesto ya ejecutaron y fallaron su guard antes de este evento, el stub deja válido el estado común, pero su reconstrucción síncrona requiere volver a llamar el refresco original desde un contexto con `Collection_Hero*`: Vista `+0x2e0 → FUN_14197f7e0`, Aspectos `+0x2e8 → FUN_141980ae0`, Gesto `+0x2f0 → FUN_14197dd30(...,0)`. Esta distinción debe comprobarse en la prueba UI; no se afirma renderizado inmediato en ese orden concreto.

## 5. Hook, ABI y bytes

### Parche propuesto

```text
VA hook:       0x141980290
raw hook:      0x197f890
original:      E8 6B 18 A7 02    CALL 0x1443f1b00
propuesto:     E8 73 6D BD FE    CALL 0x140557008
continuación:  0x141980295
stub:          171 bytes
```

Los bytes completos están en `candidate-stub.hex`, el mapa instrucción por instrucción en `candidate-layout.tsv` y el desensamblado validado en `candidate-disassembly.tsv`.

### Stack y registros

En el call original, el prologo de `FUN_14197f830` deja `RSP mod 16 = 0`. Al entrar al stub, `RSP mod 16 = 8`; `SUB RSP,0x38` deja alineación 16 antes de todas las llamadas.

- `RSP+0x00..0x1f`: shadow space Windows x64.
- `RSP+0x20`: local de 8 bytes para `HeroID`.
- `RSP+0x28`: local para `InventoryClientData`.
- `R13`: lista, registro no volátil conservado por todos los callees.
- `RCX/RDX`: contexto/`HeroID` o puntero al local, según cada función.
- `ADD RSP,0x38; RET`: restaura el stack y vuelve a `0x141980295`.

El stub repite primero el stack-cookie check desplazado. La continuación sólo ejecuta el epílogo y no depende de flags ni registros volátiles anteriores. Detalles en `abi-stack.tsv`.

### Cueva real independiente

Se usa `0x140557008–0x1405570ff`, distinta de la cueva `0x140575d31` del stub anterior.

- Raw: `0x556608`, **248 bytes `CC` con respaldo en disco** (`raw-cave-validation.tsv`).
- Los 32 bytes anteriores terminan en `F3 C3`.
- Ninguna función `.pdata` contiene el relleno: la anterior termina en `0x140556e9c` y la siguiente empieza en `0x14055710d`.
- Referencias al rango: **0** (`cave-references.tsv`).
- Stub de 171 bytes: quedan 77 bytes del relleno sin usar.

## 6. Contexto de captura

En `captures/front/1798397762461-0-127.0.0.1_49255-packets.jsonl`:

- líneas 4–5: inventario con `hero_id=1002` y 41 entradas `hero_info`;
- líneas 21 y 34: dos solicitudes `hero_mastery_detail_info` con `hero_id=0`;
- líneas 22–23 y 35–36: respuestas de maestría con `hero_id=1002`.

Esto es coherente con la separación entre datos de cuenta/maestría y selección visual local. La captura no contiene timestamps UMG ni demuestra el orden entre apertura, Construct y población; no se ha rehecho una auditoría de red ni se propone otra respuesta.

## 7. Verificación y límites

Verificación final con `OverprimeParallel`, `-noanalysis -readOnly`:

- `ghidra-final-verification.log`: generación y validaciones completadas sin errores.
- `candidate-validation.tsv`: `status=ok`, hook/stub y ocho destinos de llamada decodificados.
- `raw-cave-validation.tsv`: hook y cueva coinciden con el raw del ejecutable fuente de `OverprimeParallel` (107000712 bytes).
- `cave-function-ranges.tsv` y `cave-references.tsv`: relleno fuera de funciones y sin referencias.

Límites pendientes:

1. No se ejecutó el stub ni la UI; la selección/renderización real queda pendiente de prueba.
2. Se conserva `settings+0x50`: si ese guard está activo, el stub sale sin seleccionar. Esta línea resuelve el orden lista/selección/pending, no fuerza un estado que la apertura original deshabilita.
3. El orden runtime padre/lista y el caso de pestaña ya activa deben comprobarse en UI. Pending cubre la construcción temprana; el refresco síncrono tardío puede requerir las llamadas originales indicadas en la sección 4.
4. El broadcast ocurre una vez por cada población/reconstrucción que llega al epílogo; no se añadió un deduplicador nuevo. Se prioriza `list+0x278` para no sustituir una selección manual conservada.
5. La validación de parche fue transiente en memoria del proyecto `readOnly`; no se modificó ningún archivo ejecutable.

## Artefactos principales

- `call-graph.tsv`: Construct, delegates, población, selección y refrescos.
- `event-matrix.tsv`: evento elegido y alternativas descartadas.
- `candidate-patch.tsv`, `candidate-stub.hex`, `candidate-layout.tsv`: propuesta exacta no aplicada.
- `candidate-disassembly.tsv`, `candidate-validation.tsv`, `abi-stack.tsv`: ABI y validación.
- `raw-cave-validation.tsv`, `cave-function-ranges.tsv`, `cave-references.tsv`: cueva real.
- `list-registration-disassembly.tsv`, `list-update-entry-disassembly.tsv`, `list-update-tail-disassembly.tsv`, `list-body-epilogue-disassembly.tsv`: lifecycle nativo.
- `parent-construct-disassembly.tsv`, `original-open-disassembly.tsv`: bindings, pending y algoritmo original.
- `lifecycle-export-bytes.tsv`: exports UMG examinados.
- `capture-context.tsv`: contexto acotado de captura.
- `scripts/`: sondas/generadores reproducibles; no hay tests permanentes.
