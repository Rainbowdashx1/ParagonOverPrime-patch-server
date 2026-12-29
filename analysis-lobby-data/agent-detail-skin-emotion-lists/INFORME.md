# Listas de Aspectos y Gesto después del hero guard

> Continuación posterior con seguridad de IDs y candidatos sobre `27429f3e…`: `visibility-unlock/INFORME.md`. La decisión de no entregar bytes de abajo corresponde a la fase anterior, antes de cerrar los filtros restantes y la nueva base.

**Investigación.** Se analizan únicamente los caminos posteriores a los guards de héroe ya superados: catálogo, visibilidad, creación de slots y ownership dentro del slot. No se reabre selección, compra general ni población de héroes. No hay candidato binario ni validación visual propia.

## Resultado

- La traza `decoded-runtime.tsv` demuestra HeroID real en pending y en los widgets al terminar ambas aperturas. Se aceptan como premisa las líneas 12–13/18–19 y 44–45/50–51; el vacío es posterior.
- **Aspectos: `HasSkin=false` no elimina entradas.** Se llama dentro de `FUN_141976680`, después de crear el widget, y escribe lock/equipado. `AddChild` se ejecuta inmediatamente después. Por tanto, los dos NOP de HasSkin que integrará el orquestador no explican ni reparan por sí solos una lista vacía.
- El primer filtro capaz de eliminar todas las skins ya catalogadas es `IsSkinDisabled` en `0x141980ce1`, cuyo `JNZ` de `0x141980ce8` salta cada ID antes de formar el array de candidatos. Antes de atribuirlo a ese filtro hay que medir si `FUN_14153c120` devolvió catálogo no vacío.
- **Gesto: `HasEmotion`/posesión tampoco elimina entradas.** El filtro anterior es `FUN_14153f010(IsDisabled)` en `0x14197eb7e`; `JNZ 0x14197ee23` en `0x14197eb85` descarta el candidato antes de `CreateWidget`.
- La posesión de emoción se calcula después, en `0x14197ecd1`, y sólo fija `slot+0x339`. Los caminos owned true/false convergen y continúan hasta `AddChild` en `0x14197ee12`.
- `emotion_info` escribe exactamente el array `InventoryClientData+0x70/+0x78`, stride `0x10`, ID+0/fecha+8. `HasEmotion` consulta ese mismo array o acepta una emoción base. No se asume pérdida de las 58 entradas; esa posesión no crea visibilidad.
- El builder de Gesto admite globales `HeroID=0` o específicos del héroe actual. Los 58 IDs de inventario no implican 58 slots por héroe; los específicos de otros héroes se excluyen legítimamente.
- No se entregan bytes de visibilidad todavía: falta distinguir catálogo/candidatos cero de disabled=100%, y el orquestador integrará primero HasSkin2NOP sobre su base exacta. Un bypass crudo de Aspectos podría admitir entradas fuera del catálogo válido; no se fuerza EditorOnly.

## 1. Alcance y evidencia de entrada

Archivos creados sólo bajo `analysis-lobby-data/agent-detail-skin-emotion-lists/`.

No se editó producción, `patch_client`, cliente instalado, documentación compartida, capturas ni servicios. No se ejecutó Paragon/UI ni una sonda nueva.

Base estática de referencia retenida:

```text
server/target/agent-hero-ownership-unlock/ParagonClient-Win64-Shipping-hero-ownership.exe
SHA-256 0d278cba298d35bcf15aa8bb1443ce4111de995516d7296bff719a57b79cf18e
```

Traza real:

```text
analysis-lobby-data/agent-hero-ownership-unlock/decoded-runtime.tsv
SHA-256 ed7096c55462ec99e84fbc7d7d93e2b43d5dd802e9077ee6cbf70221339d0355
```

Original analizado: SHA-256 `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4`.

`base-context.tsv` comprueba sobre `0d278cba…` el byte HasHero ya integrado, los bytes HasSkin todavía originales en esa copia y seis contextos exactos de filtros/AddChild. Esto no es una composición con el futuro HasSkin2NOP; cualquier candidato posterior exige la base que entregue el orquestador.

## 2. Por qué el detalle puede funcionar con listas vacías

El detalle/doble click demuestra que un héroe seleccionado puede alimentar nombre/modelo y la vista de detalle. Los listados de Aspectos/Gesto tienen trabajo adicional exclusivo:

```text
obtener catálogo/candidatos
→ filtros de visibilidad/producto
→ CreateWidget + validación de clase
→ estado owned/banned
→ AddChild
```

Un `aspectos_open_post` o `gesto_open_post` prueba retorno del builder, no que recorriera candidatos ni que ejecutara `AddChild`. Por tanto, el modelo Sevarog y las listas vacías son compatibles sin invocar otro fallo de HeroID.

## 3. Aspectos después de `0x141980b2e`

Evidencia: `skin-post-hero-disassembly.tsv` y `decompiled/141980ae0.c`.

### 3.1 Fuente de catálogo

Antes del catálogo todavía existen guards de clase/UObject en `0x141980bd7–0x141980c64`; su fallo retorna sin slots.

`FUN_14153c120`, llamada en `0x141980c78`:

1. Obtiene GameInstance válido.
2. Exige `GameInstance+0x2f0` (`SkinClientData`).
3. Llama `FUN_1415329b0` para el HeroID del widget.
4. `FUN_1415329b0` busca en el mapa `SkinClientData+0xc8`, entradas de `0x20`, y devuelve el array asociado.
5. Owner/clave/array ausente produce un TArray vacío.

El conteo se puede leer después del call en `[RBP-0x31]`; el puntero está en `[RBP-0x39]`. Es un catálogo local por héroe, no las 227 entradas de inventario ni una lista que deba incluir EditorOnly.

### 3.2 Filtros que sí eliminan entradas

Para cada SkinFName del catálogo:

1. **Disabled:** `0x141980ce1 CALL FUN_14153fe20`; `0x141980ce8 JNZ 0x141980e8d`. Si la clave de producto falta, `IsSkinDisabled` devuelve true y salta la entrada.
2. **Producto/Category:** `0x141980cff` obtiene la fila; null salta en `0x141980d0a`. `0x141980d10–0x141980d20` exige `(Category&0xfc)==0` y `Category!=2`.
3. Después del primer bucle, `ESI` es el número de candidatos aceptados. `0x141980eba–0x141980ebc`: `ESI<=0` evita todo el bucle de creación.
4. **Display/Sell_Type:** `0x141980f56` llama `FUN_14153fb40`; si devuelve false, `0x141980f5f–0x141980f63` sólo permite continuar cuando el campo entero correspondiente es 2. En caso contrario salta a `0x14198105d`.
5. **Creación/clase:** `CreateWidget` en `0x141980f81`; null o jerarquía incorrecta en `0x141980f89–0x141980fb4` salta la entrada.

### 3.3 HasSkin ocurre demasiado tarde para vaciar la lista

Cuando el widget ya existe:

```text
0x141981049 CALL FUN_141976680
  └─ 0x1419766e1 CALL HasSkin
     ├─ slot+0x291 = equipped
     └─ slot+0x292 = !HasSkin
0x14198104e MOV RDX,RSI
0x141981058 CALL FUN_143139500  ; AddChild
```

`FUN_141976680` retorna void y no contiene una rama que elimine el widget del panel. HasSkin=false deja lock, pero el flujo llega igualmente a `AddChild`.

**Conclusión Aspectos:** HasSkin2NOP es necesario para posesión/equipamiento de tarjetas que existan, pero no es una causa ni una solución de `catalog_count=0`, disabled/display filters o fallos de creación. La primera medición debe ser catálogo y luego disabled/eligible, no otro cambio de ownership.

## 4. Gesto después de `0x14197de7e`

Evidencia: `emotion-slot-loop-disassembly.tsv` y `decompiled/14197dd30.c`.

### 4.1 Construcción de candidatos

Tras el hero guard todavía se exige DataManager owner válido en `0x14197de98–0x14197def0`.

El builder combina datos de `DataManager+0x1b18` y `ProductDataMap+0x11f8`. Los filtros de compatibilidad aceptan:

- `HeroID=0`: gesto global;
- `HeroID==hero actual`: específico compatible;
- otros HeroID: excluido.

Las relaciones Product/ItemOutgame y demás campos de fila también intervienen al formar el array temporal. Por ello, incluso con 58 IDs poseídos, el conjunto visual esperado es global + específicos compatibles, no siempre 58.

Antes del bucle de slots, `0x14197eb41–0x14197eb44` compara inicio/fin. El conteo del array ordenado está en `[R14+8]`. Si es cero salta a `0x14197ee3c` y no ejecuta `AddChild`.

### 4.2 Disabled elimina antes de crear el widget

Para cada candidato:

```asm
0x14197eb50  ... current EmotionFName
0x14197eb71  CALL FUN_141535380       ; canonización
0x14197eb7e  CALL FUN_14153f010       ; IsDisabled
0x14197eb83  TEST AL,AL
0x14197eb85  JNZ  0x14197ee23          ; siguiente candidato
0x14197eba6  CALL FUN_14314c2a0        ; CreateWidget sólo si !disabled
```

`FUN_14153f010` devuelve true si falta la clave en ProductClientData o activation es cero. Si todos los candidatos están disabled, el array puede ser no vacío y aun así no crearse ningún slot.

Si disabled es false, todavía se requiere CreateWidget no nulo y `FUN_141946dc0`/clase válida en `0x14197eba6–0x14197ebc1`.

### 4.3 Ownership es posterior y no salta AddChild

Después de crear el widget:

```text
0x14197ec00  comprueba la rama automática de la fila
0x14197ecd1  CALL FUN_1414ec870(type=5) para posesión en caso necesario
0x14197ecdf  R15B=0 si no poseído
0x14197ece4  R15B=1 si poseído/base
...
0x14197edd9  slot+0x339 = owned
0x14197ede7  slot+0x33b = banned
0x14197edf1  FUN_141981220 actualiza estado visual
0x14197ee12  AddChild
```

Los dos resultados de ownership continúan. `HasEmotion=false` no elimina el candidato. Banned puede afectar visibilidad/selección posterior y debe medirse si existen AddChild pero la imagen sigue vacía.

## 5. `emotion_info` y HasEmotion

`FUN_1415129b0` actualiza/inserta:

```text
InventoryClientData+0x70  array
InventoryClientData+0x78  count
entry stride              0x10
entry+0x00                EmotionID entero
entry+0x08                FDateTime
```

`FUN_1414ec240` (`HasEmotion`):

- devuelve true en su rama de emoción base;
- para el resto recorre `+0x70/+0x78` con stride `0x10` y compara el ID entero;
- no compara timestamp;
- no crea candidatos ni slots.

Las ocho base globales tienen posesión automática en esa ruta, pero eso no evita `IsDisabled` antes de CreateWidget. Las restantes globales/específicas ya entregadas por `emotion_info` tienen la misma limitación: ser poseídas no equivale a ser visibles.

## 6. Filtros restantes y medición mínima segura

La causa estructural primaria compartida es ProductClientData disabled antes de crear slots, pero la traza actual no contiene conteos para distinguirla de catálogo/candidatos cero. La medición mínima está especificada en `measurement-plan.tsv`.

### Aspectos

1. `0x141980c7d`: `catalog_count`.
   - No evento tras hero guard: clase/owner pre-catálogo.
   - Cero: SkinClientData map/key/array.
2. `0x141980ce6`: AL disabled por SkinFName y agregados seen/disabled.
3. `0x141980ea0`: `ESI=eligible_count`.
   - `seen>0`, `disabled==seen`, `eligible=0`: disabled explica el vacío.
   - `disabled<seen`, `eligible=0`: producto/Category.
4. Sólo si eligible>0: `0x141980f5b` para display/Sell_Type y `0x141981058` para contar AddChild.

### Gesto

1. `0x14197eb41`: `candidate_count=[R14+8]`.
   - Cero: mapas/relaciones/global-HeroID, no ownership.
2. `0x14197eb83`: AL disabled por EmotionFName y agregados.
   - `seen>0`, `disabled==seen`: disabled explica el vacío.
3. `0x14197ee03`: conteo AddChild, `slot+0x339` owned y `slot+0x33b` banned.
   - Cero con disabled false: CreateWidget/clase.
   - Positivo con imagen vacía: UMG/banned, no añadir otro parche de posesión.

Reglas de seguridad: conservar registros/flags e instrucciones desplazadas; sólo leer registros/stack ya válidos y escribir contadores/log; no llamar getters/helpers; no desreferenciar UObjects no comprobados. Esto evita repetir la sonda anterior con llamadas nativas. La instrumentación debe construirse sobre la base exacta posterior a HasSkin2NOP y eliminarse después.

## 7. Decisión sobre bytes

No se entrega candidato en esta fase por dos motivos concretos:

1. Falta el conteo que decide entre catálogo/candidatos vacíos y disabled. Los sitios `0x141980ce8` y `0x14197eb85` son filtros demostrados, pero su resultado runtime aún no está medido.
2. La base con HasSkin2NOP será entregada por el orquestador. No se reutiliza el hash `0d278cba…` como si ya la contuviera.

Además, un NOP aislado del filtro de Aspectos no incorpora una whitelist: antes de proponerlo hay que garantizar que sólo admita IDs del catálogo válido ya servido y no EditorOnly. En Gesto, cualquier política futura debe limitarse al array ya filtrado por global/HeroID actual, no fabricar entradas.

## 8. Próximos pasos acotados

### Aspectos

1. Integrar HasSkin2NOP por separado, como ya planeado; no esperar que pueble por sí solo.
2. Medir `catalog_count` y `eligible_count`.
3. Si catálogo no vacío queda cero por disabled, diseñar sobre la nueva base una política de visibilidad limitada a IDs válidos, preservando Category/Sell_Type y sin EditorOnly.
4. Si eligible>0, no tocar disabled: revisar display/Sell_Type y CreateWidget/clase.
5. Si AddChild ocurre, revisar UMG/visibilidad; no seguir añadiendo ownership.

### Gesto

1. Medir `candidate_count` antes de modificar nada.
2. Si candidatos existen y todos disabled, evaluar sobre la nueva base un cambio local en `0x14197eb85`, manteniendo los filtros global/HeroID y creación/clase.
3. Si candidate_count=0, investigar DataManager/ProductDataMap y compatibilidad global/héroe; HasEmotion no es el punto.
4. Si AddChild>0, revisar banned/UMG; la posesión `slot+0x339` ya no es el bloqueo.

## 9. Validación y limpieza

- Once funciones decompiladas `ok` con `OverprimeParallel -noanalysis -readOnly`.
- Desensamblados completos de los rangos citados y referencias directas de calls conservados en este directorio.
- `node scripts/validate_base.js`: ocho contextos exactos sobre `0d278cba…`, incluidos filtros y AddChild; los filtros coinciden con el original analizado.
- Una primera expectativa de longitud en el validador raw era dos bytes corta; se corrigió y la pasada final terminó `PASS`.
- No se ejecutó Cargo, UI, servicios ni sondas. No se crearon EXE/PDB/DLL, proyectos temporales, estados ni archivos fuera de este directorio. No quedan tareas background ni temporales que limpiar.

## 10. Artefactos y handoff

- `INFORME.md`: conclusión y próximos pasos separados.
- `filter-map.tsv`: todos los filtros posteriores y su relación con ownership.
- `measurement-plan.tsv`: sonda mínima, registros y decisiones.
- `base-context.tsv`: bytes exactos de base/filtros.
- `decompiled/`, `*-disassembly.tsv`, `filter-call-references.tsv`, `ghidra-core.log`.
- `scripts/validate_base.js`: comprobación reproducible de contextos.

El siguiente agente debe implementar sólo la medición necesaria sobre la base que entregue el orquestador. No reabrir HeroID/selección y no presentar HasSkin2NOP como solución de visibilidad. Cualquier candidato posterior debe documentar base, diff y política de catálogo por separado para Aspectos y Gesto.
