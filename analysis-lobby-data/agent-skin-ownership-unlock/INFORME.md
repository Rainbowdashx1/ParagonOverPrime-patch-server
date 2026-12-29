# Posesión local de skins en Aspectos

**Investigación.** Se cerró el predicado de posesión, su relación con activación de producto, tarjeta, compra y equipamiento. Se entrega un candidato in-place de dos bytes, validado estáticamente y compuesto sólo en memoria. No hay despliegue ni validación visual del candidato.

## Resultado

- `skin_info` sí escribe el array que `HasSkin` consulta: `InventoryClientData+0x50`, contador `+0x58`, entradas de `0x10` bytes con ID en `+0x00` y fecha en `+0x08`. El timestamp no se compara en `HasSkin`.
- Antes de ese array, `HasSkin` llama `IsSkinDisabled`. Si la clave falta en `ProductClientData+0x28` o su activación es cero, el `JNZ` de `0x1414eccee` retorna false **sin consultar inventario**. Por eso 227 tuplas con fecha válida pueden seguir mostrándose como no poseídas.
- El chequeo original completo para una skin no base es: `IsSkinDisabled==0` (clave presente y activation distinta de cero), `param2==1` y presencia exacta del ID en `+0x50`. `IsSkinActivated` es un predicado separado y más estricto: tipo de producto 3 + activation exactamente 1.
- La tarjeta usa `!HasSkin` como lock; el panel de Aspectos usa `HasSkin` para elegir compra frente a posesión; el botón de equipar vuelve a exigir `HasSkin` antes de construir `lobby_inven_change_equip`. Un único punto coherente cubre las tres rutas.
- Candidato mínimo: `0x1414eccee: 75 60 -> 90 90`, raw `0x14ec2ee–0x14ec2f0`. La llamada de activación se conserva, pero su resultado ya no impide la búsqueda del ID. IDs ausentes y `param2!=1` siguen devolviendo false.
- SHA-256 de la composición en memoria sobre `8c82db7b…`: **`97c3345e9438dc58b39ff304e3e2b7c708063174086f18b81ac389bbe7de7f26`**. Dos posiciones cambiadas, tamaño sin cambios, sin cueva ni extensión de sección.
- Gestos no comparten este mecanismo. `HasEmotion` comprueba base o presencia en `InventoryClientData+0x70`, sin el guard de ProductClientData. No se entregan bytes de gestos ni se atribuye al parche un efecto sobre ellos.

## 1. Objetivo y alcance

Se examinaron:

- `HasSkin`, `IsSkinDisabled`, `IsSkinActivated` y `ProductClientData`.
- Parser de `skin_info` y estructura de posesión.
- Estado visual de `Collection_Skins_Slot`, precio/botón de compra y guard de equipamiento.
- Gestos únicamente para comprobar si comparten el mismo punto.

No se propusieron compras, saldo, `product_list`, grants, activación oficial ni writers de ProductClientData. No se editó producción, `patch_client`, cliente instalado, documentos compartidos ni servicios. No se ejecutó UI.

La entrada visual nueva del usuario es que con `8c82db7b…` ya ve héroes. Este trabajo no convierte esa observación en validación de skins ni del nuevo candidato `97c3345e…`.

Todos los archivos creados están bajo `analysis-lobby-data/agent-skin-ownership-unlock/`; la instantánea Ghidra temporal se creó bajo `server/target/agent-skin-ownership-unlock-ghidra/` y se elimina al cerrar.

## 2. Base y fuentes

| Artefacto | SHA-256 |
|---|---|
| Base solicitada, copia retenida `server/target/agent-collection-unlock/` | `8c82db7bbe592ef4010619da9683b377eddd4bf4dd1c42ab2768ff6853d8c154` |
| Tamaño | 107014536 bytes; `.oprev` y `.oplog`, sin `.oplist` |
| Original analizado | `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4` |
| `skin-info.json` de 227 IDs | `e93cedd906b7a9173ecbd8070143cf579da60c1cf306db70a4e508887e721fc2` |
| `emotion-info.json` de 58 IDs | `fe89efaf144c4feef27f672dbda38592272f6afa95b41a7a06720de7509c1861` |
| `DT_Product.uasset` | `63f49a7848812a4d13949f14cd385b133f805a68f2738e5386f656e0d3a75db1` |
| `DT_Product.uexp` | `1fe3f2b034db5c63ac400649c536cf435e8f24569b09ea73e14e3e91f1ef439f` |

Se reutilizaron los catálogos/assets cerrados en `agent-unlocked-catalog` y `agent-hero-list-population/state-map-writers`. Las funciones concretas se volcaron de nuevo con Ghidra `-noanalysis -readOnly` en `decompiled-core/`, `decompiled-actions/` y `decompiled-activation-wrappers/`.

La base actual conserva los seis NOP de héroes, direct-tabs y sonda `.oplog`; el cambio propuesto está dentro de `HasSkin`, cuya función completa de `0xb4` bytes coincide con el original analizado.

Al inicio de la tarea, Steam y `client-patched` también tenían SHA `8c82db7b…`. Durante la verificación final cambiaron a `0d278cba298d35bcf15aa8bb1443ce4111de995516d7296bff719a57b79cf18e`, fuera del alcance de esta tarea. La copia retenida `agent-collection-unlock` conserva `8c82db7b…` y es la usada para el diff/hash entregado. Este candidato no debe aplicarse a `0d278cba…` sin una nueva validación de base.

## 3. Qué escribe `skin_info`

`FUN_141514760` ejecuta primero `FUN_1414d9ef0`, que asegura las skins base de los héroes presentes. Después recorre `skin_info` y actualiza o agrega entradas en:

```text
InventoryClientData+0x50   puntero del array
InventoryClientData+0x58   número de entradas
entry stride               0x10
entry+0x00                 SkinID entero
entry+0x08                 FDateTime
```

`HasSkin` recorre el mismo array sumando `0x10` y compara `entry+0x00` con el entero convertido desde el FName de la skin. No lee `entry+0x08`.

Por tanto, el timestamp `253402300799` es aceptado y conservado, pero no decide el resultado de `HasSkin`. Tampoco crea entradas en `ProductClientData`.

## 4. ProductClientData: Disabled frente a Activated

Layout cerrado previamente y verificado en los lectores:

```text
OP_GameInstance+0x2f8      ProductClientData
ProductClientData+0x28     TMap
entry stride               0x1c
entry+0x10                 product_type
entry+0x11                 activation
```

### `IsSkinDisabled` — `FUN_14153fe20`

- Canoniza SkinID mediante `FUN_141535380`.
- Clave ausente: true.
- Clave presente: `activation==0`.
- Activation 1 o 2 hace false para este predicado.

### `IsSkinActivated` — `FUN_14153fc90`

- Canoniza SkinID.
- Busca la misma entrada.
- Exige `product_type==3`.
- Llama `FUN_14153ed20`, que exige `activation==1`.
- Clave ausente: false.

El wrapper Blueprint `0x141be2e40` llama `FUN_14153fc90`; `0x141be2f80` llama `FUN_14153fe20`. Las tablas de registro y nombres están en `native-registration-pointers.tsv` y `native-name-references.tsv`.

El writer que crea estas entradas sigue sin identificarse. Este informe no propone JSON ni escribe el mapa. El candidato tampoco hace que `IsSkinActivated` devuelva true.

## 5. El guard exacto de `HasSkin`

Desensamblado original en `has-skin-disassembly.tsv`:

```asm
0x1414ecce7  E8 34 31 05 00  CALL 0x14153fe20       ; IsSkinDisabled
0x1414eccec  84 C0           TEST AL,AL
0x1414eccee  75 60           JNZ  0x1414ecd50       ; return false
...
0x1414ecd29  40 80 FE 01     CMP SIL,1
0x1414ecd2d  75 21           JNZ  0x1414ecd50       ; return false
0x1414ecd2f  ...             array = inventory+0x50
0x1414ecd33  ...             count = inventory+0x58
...
0x1414ecd43  39 18           CMP [RAX],EBX           ; exact SkinID
0x1414ecd45  74 1B           JZ  0x1414ecd62         ; return true
0x1414ecd47  48 83 C0 10     ADD RAX,0x10
...
0x1414ecd50  32 C0           XOR AL,AL
0x1414ecd62  B0 01           MOV AL,1
```

El primer `JNZ` explica la desconexión entre inventario y posesión visual. Una fecha válida no lo atraviesa.

Sin parche, la posesión de una no base exige las dos mitades: producto no disabled y ID presente. Con el candidato, la política local deliberada es que el ID ya entregado en inventario basta para `HasSkin`; el resto de predicados globales no cambia.

## 6. Tarjeta, precio, compra y equipamiento

### Tarjeta — `FUN_141976680`

- `slot+0x291`: resultado de `FUN_1414edc40`, equipamiento actual.
- `slot+0x292`: `!HasSkin`, estado de lock.
- Skin base: conserva una rama especial basada en posesión del héroe.
- `FUN_141b7df20` entrega selected/locked/estado al Blueprint; `FUN_141b7dc50` actualiza el panel.
- El asset `Collection_Skins_Slot` contiene `CanvasPanel_Lock`, `CanvasPanel_Equip`, `CanvasPanel_Apply` e `InIsLocked`.
- `ProductData+0x24` se entrega a `FUN_141b7dd20` como **Grade**, no como precio.

### Compra y precio — `FUN_141937240` / `FUN_14193f460`

- `FUN_141937240` llama `HasSkin` en `0x1419372e4`.
- Si es false, habilita los controles de compra `+0x310/+0x318` y configura sus acciones.
- Si es true, toma la rama de posesión.
- `FUN_14193f460` lee `ProductData+0x1c` (`Price_Gold`) y `+0x20` (`Price_Diamond`), actualiza textos y compara balances para affordability.

El parche no toca precio, saldo, affordability ni callbacks de compra. Al usar la rama `HasSkin=true`, la UI existente deja de plantear la compra para ese ID.

### Equipamiento — `FUN_1419173a0`

- Base: usa posesión del héroe.
- No base: llama `HasSkin` en `0x141917454`.
- Sólo si el predicado es true y pending HeroID es válido, llama `FUN_1414f9260` en `0x1419174b7`.
- El constructor conserva `hero_id`; envía `equip_skin_id=0` para base o el ID no base solicitado.

Así, el mismo NOP permite llegar al request original para IDs presentes. La selección manual, el ACK y la validación servidor héroe/skin quedan intactos.

### Visibilidad y rutas genéricas

`FUN_141980ae0` todavía filtra el catálogo con `IsSkinDisabled` en `0x141980ce1`. El candidato no fuerza la aparición de skins ocultas: su objetivo son las válidas ya mostradas.

`FUN_1414ec9e0/FUN_1414eca30` tienen sus propios guards de disabled y no se modifican. Rutas genéricas de tienda/producto pueden conservar un resultado distinto.

## 7. Candidato local mínimo

Archivo normativo: `candidate/skin-ownership-patch.tsv`.

| Campo | Valor |
|---|---|
| Función | `HasSkin` `0x1414eccc0` |
| VA | `0x1414eccee–0x1414eccf0` |
| Raw | `0x14ec2ee–0x14ec2f0` |
| Original | `75 60` — `JNZ 0x1414ecd50` |
| Propuesto | `90 90` — dos NOP, fallthrough a `0x1414eccf0` |
| Posiciones | 2 |
| Cueva | Ninguna |
| Sección | Ninguna añadida/extendida |
| Tamaño | 107014536 bytes |
| SHA-256 | `97c3345e9438dc58b39ff304e3e2b7c708063174086f18b81ac389bbe7de7f26` |

Diff completo:

| Raw | VA | Antes | Después |
|---|---|---|---|
| `0x14ec2ee` | `0x1414eccee` | `0x75` | `0x90` |
| `0x14ec2ef` | `0x1414eccef` | `0x60` | `0x90` |

No se escribió un EXE candidato. El hash se calculó sobre un buffer en memoria.

### Semántica conservada

- `CALL IsSkinDisabled` y `TEST AL,AL` permanecen.
- Para AL=0 o AL!=0 se llega a `0x1414eccf0`.
- `param2!=1`: retorno false original conservado.
- ID ausente: retorno false original conservado.
- ID exacto presente: retorno true en `0x1414ecd62`.
- Timestamp: sigue sin intervenir.
- No se escriben productos, activaciones, IDs, balances ni selección.

La tabla de casos está en `semantics-matrix.tsv`.

### ABI y alcance

Es un reemplazo in-place de una instrucción de dos bytes por dos NOP. No cambia stack, registros, argumentos, retorno, callees, imports, relocaciones ni cabeceras. `.oprev`, `.oplog`, los seis NOP de héroes y todos los bytes fuera del rango se conservan.

El alcance es la función `HasSkin`, por lo que todos sus callers reciben el nuevo resultado, incluidos algunos fuera de Colección. No es un hook exclusivo de `Collection_Hero`; se eligió este punto porque tarjeta, compra y equipar comparten ese predicado y una versión multi-hook sería mayor. No se cambió `IsSkinDisabled` global ni `IsSkinActivated`.

## 8. Gestos: conclusión separada

`FUN_1414ec240` (`HasEmotion`):

1. Consulta la tabla local de emociones.
2. Devuelve true para la emoción base en su rama correspondiente.
3. Para el resto, busca el ID exacto en `InventoryClientData+0x70`, contador `+0x78`, con entradas de `0x10` bytes.
4. No llama `HasSkin`, `IsSkinDisabled` ni `IsSkinActivated` y no compara timestamp.

La ruta genérica tipo 5 de `FUN_1414ec870/FUN_1414eca30` también usa base o `+0x70`.

Por tanto, el NOP de skins no cubre gestos y no hace falta relajar un guard equivalente en esta ruta. No se entregan bytes de emociones. Si la UI de gestos sigue mostrando compra, sería una investigación distinta; no se mezcla con este resultado.

## 9. Validación ejecutada

### Raw/diff

```text
node scripts/validate_candidate.js
PASS candidate base=8c82db7b raw=0x14ec2ee diff=2 sha256=97c3345e9438dc58b39ff304e3e2b7c708063174086f18b81ac389bbe7de7f26
```

El validador comprobó:

- hash/tamaño y diez secciones de la base actual;
- `.oprev`/`.oplog` presentes y `.oplist` ausente;
- función `HasSkin` completa idéntica al original analizado;
- contexto exacto `E8 34 31 05 00 84 C0 75 60 48 8D 54 24 20`;
- mapping VA `0x1414eccee` → raw `0x14ec2ee` en `.text`;
- exactamente dos diferencias;
- hashes de prefijo/sufijo preservados y tamaño idéntico.

Resultados: `candidate/raw-validation.tsv`, `candidate/candidate-diff.tsv`, `candidate/candidate-hashes.tsv` y `candidate/candidate-manifest.json`.

### Ghidra

`ValidateSkinOwnershipPatch` aplicó los NOP sólo en memoria `readOnly` y verificó:

- dos NOP y fallthrough;
- CALL de disabled preservado;
- guard `param2==1` y su destino false;
- comparación exacta de ID y stride `0x10`;
- retornos false/true originales;
- ABI sin cambios.

Resultado: `candidate/ghidra-validation.tsv`, `status=ok`. Desensamblado en `candidate/ghidra-disassembly.tsv`.

Los lotes de decompilación terminaron `ok`: 15 funciones core, 9 actions y 7 activation wrappers. No se ejecutó Cargo porque no se modificó Rust.

Incidencias cerradas:

- Locks del proyecto principal mientras otro agente investigaba héroes: se usó una instantánea propia, sin detener su proceso.
- En la última repetición, Steam/`client-patched` cambiaron externamente de `8c82db7b…` a `0d278cba…`. Se descartó esa pasada y se validó contra la copia retenida `agent-collection-unlock` que conserva exactamente la base solicitada; no se modificó el activo ni se reetiquetó el hash candidato.
- El validador Java tuvo errores iniciales de conversión de address, listing no creado y escritura sobre instrucción existente; se corrigieron. La pasada final terminó limpia y descartó los cambios `readOnly`.

## 10. Límites

1. No hay ejecución ni confirmación visual de `97c3345e…`. Deben comprobarse lock, botón compra/equipar, selección manual, ACK y persistencia.
2. El parche no hace visibles skins que `IsSkinDisabled` excluye antes de crear tarjetas. Se limita a las ya mostradas.
3. No activa oficialmente productos ni identifica el writer de ProductClientData. `IsSkinActivated` puede seguir false.
4. Otros predicados genéricos de tienda conservan sus guards; el resultado fuera de los callers de `HasSkin` no se afirma.
5. La validación de IDs de catálogo permanece en el servidor y en los filtros originales. `HasSkin` por sí mismo sólo prueba presencia; el parche no añade IDs ni convierte ausentes en poseídos.
6. No se implementa compra, saldo, grant ni `product_list`. Equipar sigue dependiendo del request y aceptación del servidor.
7. No se afirma efecto sobre gestos ni sobre Pawn derivado en partida.

## 11. Archivos y limpieza

**Investigación:** todos los artefactos de este directorio. No hay archivos **Desplegado** ni validación **Visual** del candidato.

- `INFORME.md`, `ownership-flow.tsv`, `semantics-matrix.tsv`.
- `decompiled-core/`, `decompiled-actions/`, `decompiled-activation-wrappers/`.
- Desensamblados, callers, punteros de registro y logs Ghidra.
- `candidate/`: parche, diff, hashes, manifiesto y validaciones.
- `scripts/ValidateSkinOwnershipPatch.java` y `scripts/validate_candidate.js`.

La instantánea `server/target/agent-skin-ownership-unlock-ghidra/` es temporal y se elimina al terminar. No se crearon sondas runtime, EXE, PDB, DLL, estados, capturas ni servicios.

## 12. Handoff

1. Coordinación puede integrar el único rango de `candidate/skin-ownership-patch.tsv` en una transacción separada, exigiendo base exacta `8c82db7b…`; no aplicarlo sobre otra versión. Al cierre, la copia activa ya era `0d278cba…`, por lo que integrar sobre ese corte exige revalidar primero.
2. La prueba manual debe elegir una skin no base ya visible: comprobar que no aparece como compra, pulsar equipar, verificar request/ACK con ese ID, cambiar héroe/pestaña y reconectar.
3. Incluir controles negativos: una ID ausente no debe volverse poseída; una skin oculta no debe atribuirse a este parche; compra/saldo no deben cambiar.
4. Gestos se evalúan aparte. No reutilizar estos dos NOP como supuesto unlock de emociones.
