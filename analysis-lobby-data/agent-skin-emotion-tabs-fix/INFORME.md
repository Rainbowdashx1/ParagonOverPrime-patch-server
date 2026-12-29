# Aspectos y Gesto: guards y ciclo de vida directos

**Investigación.** Se analizaron las rutas nativas, widgets y assets; se prepararon dos candidatos binarios independientes, validados sólo en memoria. No hay despliegue ni confirmación visual.

## Resultado

- El inventario no es la entrada que decide poblar estas pestañas. `FUN_141980ae0` exige `InventoryClientData+0x28` o `Collection_Hero_Skin+0x264`; `FUN_14197dd30(...,0)` exige `InventoryClientData+0x28` o `Collection_Hero_Emotion+0x260`. Con ambos cero no construyen datos reales.
- Aspectos comprueba HeroID **antes** de limpiar su panel. Una salida por HeroID cero conserva los 16 slots de diseño, mecanismo compatible con tarjetas repetidas. Gesto limpia array y WrapBox **antes** del mismo guard; una salida posterior por HeroID cero deja la lista vacía y no llega al reemplazo de los textos coreanos.
- La extracción nueva del PAK corrige el informe anterior: `Collection_Hero_Skin` tiene **16** slots de diseño y `Collection_Hero_Emotion` tiene **17** (exports 15–31), no 16.
- El triple actual no cierra el ciclo tardío de estas listas. El receptor de selección ejecuta `FUN_1419368a0`; para Aspectos éste llama `FUN_141937240` y para Gesto `FUN_141936ac0`, no los constructores directos. Además, el opener genérico retorna si la pestaña ya está activa.
- Se entregan por separado Aspectos y Gesto. Cada candidato tiene: (1) selección original antes del guard de apertura y (2) reconstrucción tras selección tardía si la pestaña activa conserva widget HeroID cero y pending coincide con el héroe emitido. ABI, control de flujo, desensamblado, bytes raw, `rel32`, `.pdata`, referencias y solapes están cerrados estáticamente.
- **Conflicto de composición externo:** los stubs de apertura solapan con Vista directo `raw 0x575470..0x57556f`. Aspectos comparte 124 bytes y Gesto 128 bytes tomando el final como inclusivo. Los dos receptores no solapan. Estos candidatos no deben combinarse con Vista en sus ubicaciones actuales; no se cambiaron bytes en esta entrega.
- La rama runtime concreta todavía debe medirse. `SONDA_AGENT81.md` define una sonda mínima de sólo lectura; no se inventan valores runtime ni se declara arreglo visual.

## 1. Objetivo y alcance

Alcance exclusivo:

- `FUN_141980ae0` / Aspectos y `FUN_14197dd30(...,0)` / Gesto.
- Sus guards, owners, widgets, delegates y assets directos.
- Punto y estado necesarios para reutilizar la selección original con primer héroe real o conservar selección manual, sin IDs fijos.
- Candidatos sobre la base triple actual `1082d843…`, sin tocar `patch_client`, producción, plantillas, capturas ni documentos compartidos.

No se repitió la reconstrucción de inventario/red. La captura se usó únicamente como contexto: línea 5 contiene 41/227/58, línea 6 `user_equip_not` sin ACK, y las líneas 21 y 37 solicitan maestría con `hero_id=0`. Resultados en `capture-context.tsv`.

Todos los archivos creados o modificados por esta tarea están bajo `analysis-lobby-data/agent-skin-emotion-tabs-fix/`.

## 2. Base, herramientas y hashes

| Artefacto | SHA-256 / tamaño |
|---|---|
| Cliente triple actual, Steam y `client-patched` | `1082d8438c04310c077ecd680bfc0b85f25cc0717d652b9604e7040df91b13d7`; 107000712 bytes |
| Original `.exe.original` | `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4` |
| PAK local | `9e68b40fe3d76a3f59e80007ba8497cdca696840f034cc0209b6bd45630e63fb` |
| Captura real `1798402346383…49881` | `48ff0912b1391b48b60c495c523408c1755e13d044ac420725af2c26551417e2` |

Se usó `ghidra/parallel-project/OverprimeParallel.gpr`, `-process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly`, con JDK local. Las funciones sin `.pdata` se decompilaron por separado en `decompiled-accessors/`.

PAK: `E:/SteamLibrary/steamapps/common/Overprime/Overprime/Content/Paks/pakchunk0-WindowsClient.pak`. Se descifró el índice AES-256-ECB existente y se verificaron SHA-1 de índice primario y directorio antes de extraer. Las cuatro entradas nuevas tienen hashes idénticos a la extracción anterior (`asset-hashes.tsv`).

No se ejecutó Paragon, UI, ningún servicio ni instalación. Los cinco servicios existentes se inspeccionaron sólo por lectura y no se reiniciaron.

## 3. Aspectos: guard y construcción real

Evidencia: `skin-entry-disassembly.tsv` y `decompiled-core/141980ae0.c`.

1. `0x141980b1d–0x141980b43`: lee pending `InventoryClientData+0x28`. Si es cero, usa `Collection_Hero_Skin+0x264`; si ambos son cero salta a `0x1419811da`.
2. Con héroe válido, obtiene la skin `InventoryClientData+0x38`. Si cambió el héroe y no hay skin pendiente, consulta equipamiento y emite `delegate+0x3f0`; `FUN_141982df0` actualiza el título.
3. `0x141980bc7–0x141980bd1`: limpia `Collection_Hero_Skin+0x278`. Esto ocurre después del guard de HeroID.
4. `0x141980bd7–0x141980c5f`: exige clase de slot `+0x270`, jerarquía de `FUN_1431c7f80` y UObject vivo. Un fallo aquí deja panel vacío, no los slots de diseño intactos.
5. `FUN_14153c120` obtiene el catálogo local para `widget+0x264`; los filtros de posesión y tipo se aplican después. `FUN_141976680` configura cada slot con HeroID/SkinID y `FUN_143139500` lo agrega al WrapBox.

Por tanto, las 227 entradas de inventario no recorren ni pueblan directamente este panel. La entrada del constructor es el HeroID visual y el catálogo local asociado.

El PAK contiene 16 `Collection_Skins_Slot` (exports 8–23). Si la función no se llama o sale en el primer guard, esos objetos de diseño pueden permanecer. Esta es la explicación estructural de tarjetas repetidas; la sonda debe distinguir `no_call` de `hero_zero` en la sesión concreta.

## 4. Gesto: limpieza previa y textos sin actualizar

Evidencia: `emotion-entry-disassembly.tsv`, `decompiled-core/14197dd30.c` y `decompiled-lifecycle/141964280.c`.

1. `0x14197dd84–0x14197de35`: exige metadata de `FUN_141536050` e inventario de `FUN_1414ddc50`, ambos UObjects válidos.
2. `0x14197de3b–0x14197de5d`: limpia el array `widget+0x268` y el WrapBox `widget+0x288`.
3. `0x14197de63–0x14197de92`: copia pending a `widget+0x260`; si pending es cero restaura el héroe previo. Si ambos son cero salta a `0x14197eeb7`, después de la limpieza.
4. `0x14197de98–0x14197def0`: exige el owner de catálogo `FUN_1414a7540` y UObject válido.
5. La construcción recorre datos locales, filtra por HeroID y posesión. Para `param_2=0`, `FUN_14194a590` selecciona el primer slot visible y `FUN_141964280` escribe los textos `+0x2a0/+0x2a8`.

Los defaults extraídos son:

- `Collection_Hero_Emotion.uexp+0x6d10`: `영웅 이모트 이름`.
- `Collection_Hero_Emotion.uexp+0x6e86`: `벨리카 전용 모션`.
- `Collection_Hero_Skin.uexp+0x35e8`: `영웅 스킨 제목`.

Sin slots o sin HeroID no se ejecuta el reemplazo. Lista vacía + coreano es compatible con la secuencia limpieza → HeroID cero; un guard owner anterior o ausencia de llamada debe descartarse con la sonda antes de afirmar esa rama runtime.

## 5. Owner y widgets exigidos

Los tres accessors comparten `widget vtable+0x160 → World+0x180 → owner validado por clase`:

| Accessor | Campo devuelto | Uso directo |
|---|---|---|
| `FUN_1414a7540` | owner `+0x1d8` | Catálogo/mapas para Gesto |
| `FUN_1414ddc50` | owner `+0x2a0` | InventoryClientData |
| `FUN_141536050` | owner `+0x2f8` | Metadata héroe/skin/gesto |
| `FUN_1414e1050` | owner `+0x1f0` | Delegate hub, incluida selección `+0x378` |

`Collection_Hero*` no se obtiene por esos accessors. En los call sites genéricos sí está disponible en `RDI`; `RBX` contiene inventario y `RCX` el widget hijo. Por eso los hooks de apertura se colocan en `0x141934fbe` y `0x141934fd9`, sin inventar una relación Outer nueva.

Mapa completo en `owner-layout.tsv` y `guard-lifecycle-matrix.tsv`.

## 6. Por qué el triple no cierra estas pestañas

Hay dos órdenes distintos:

- **Apertura antes de selección:** el constructor directo puede ver pending/widget HeroID cero. Aspectos sale antes de limpiar; Gesto puede salir después de limpiar.
- **Selección después de abrir:** `FUN_141935780` escribe `Collection_Hero+0x284` y llama `FUN_1419368a0`. En pestaña 2 ese refresco ejecuta `FUN_141937240`; en pestaña 3, `FUN_141936ac0`. Ninguno es `FUN_141980ae0`/`FUN_14197dd30`.

Además, `FUN_141934ea0` retorna en `0x141934ec6–0x141934ec8` cuando la pestaña solicitada ya es la activa. Repetir click en ese estado no vuelve al call site directo.

Por tanto, publicar selección común o reparar Vista no demuestra reconstrucción de Aspectos/Gesto. La captura con dos solicitudes de maestría `hero_id=0` es consistente con que el estado visual común aún no estaba publicado en esas aperturas, pero no identifica por sí sola el guard de cada pestaña.

## 7. Selección original y conservación manual

`FUN_141938f80` es la apertura original reutilizada:

- conserva `Collection_Hero_List+0x278` si ya hay selección;
- si no, usa `FUN_14194ef00`, que toma el `slot+0x264` del primer hijo real de `list+0x298`;
- mantiene su guard `settings+0x50`;
- escribe `InventoryClientData+0x30` y emite selección original.

El stub de apertura aplica esta prioridad:

1. pending o `Collection_Hero+0x284` ya válido: no reselecciona;
2. `InventoryClientData+0x30` válido: lo publica en `+0x28`, sin sustituirlo por el primero;
3. selección manual de lista: deja que `FUN_141938f80` la conserve;
4. sin estados: exige primer slot real antes de llamar a la apertura original.

Después de `FUN_141938f80`, el stub copia `+0x30` a `+0x28` mediante `FUN_141501e00`. Este paso es necesario porque los dos constructores consumen pending, no el campo selected. Si no hay lista o primer slot, omite el reset de apertura y conserva el comportamiento original hasta un evento posterior.

No se fijan HeroIDs, no se añaden delegates y no se modifica localización.

## 8. Candidato independiente: Aspectos

Archivos: `candidates/aspectos/candidate-patch.tsv`, layouts, stubs hex, desensamblado y validaciones.

| Pieza | Hook VA / bytes propuestos | Stub VA / raw | Longitud |
|---|---|---|---:|
| Apertura | `0x141934fbe`: `E8 A5 0E C4 FE`; continúa en `0x141934fc3` por tail call al original | `0x140575e68` / `0x575468` | 132 |
| Receptor tardío | `0x1419357bd`: `E8 D8 A0 C6 FE`; vuelve a `0x1419357c2` | `0x14059f89a` / `0x59ee9a` | 101 |

El receptor está después del refresco original. Repite el `MOV RBX,[oldRSP+0x48]` desplazado como `MOV RBX,[RSP+0x50]`, comprueba pestaña 2, `skin+0x264==0`, pending no cero y `pending==Collection_Hero+0x284`, y llama `FUN_141980ae0`.

SHA-256 de stubs: apertura `101a03dff4a1ebefa4652e9cf5b0dfc55e53172b7804891e0d29fbea49174ccd`; receptor `ab5c18212d2f8698d8a2f70e22cff71a05f98b00cac9fd481434e9248ffc008e`.

Composición en memoria sobre `1082d843…`: **242 posiciones**, SHA-256 `4c34538449000ebc54431431edee336d9a930697090a9714008817a6de8e4201`.

## 9. Candidato independiente: Gesto

Archivos: `candidates/gesto/candidate-patch.tsv`, layouts, stubs hex, desensamblado y validaciones.

| Pieza | Hook VA / bytes propuestos | Stub VA / raw | Longitud |
|---|---|---|---:|
| Apertura | `0x141934fd9`: `E8 12 0F C4 FE`; continúa en `0x141934fde` por tail call al original | `0x140575ef0` / `0x5754f0` | 134 |
| Receptor tardío | `0x1419357b5`: `E8 BE 07 C4 FE`; vuelve a `0x1419357ba` | `0x140575f78` / `0x575578` | 103 |

El receptor reejecuta primero el `FUN_1419368a0` desplazado con RCX/EDX/R8 originales. Después comprueba pestaña 3, `emotion+0x260==0`, pending no cero y coincidente, restaura `DL=0` y llama `FUN_14197dd30`.

SHA-256 de stubs: apertura `ee40378ba3183451430e02dcebacec3c19397e5d634a304df62242e3041bcde1`; receptor `953d35942caa3580ad1c2c04efb2a549078764175d618e3d4c86ce4e879d461b`.

Composición en memoria sobre `1082d843…`: **245 posiciones**, SHA-256 `3735aa70a50dfa8751f94b6641463706745760a0b62135b9bb948e61780af425`.

## 10. ABI, control de flujo y composición

- Apertura: entrada `RSP mod 16 = 8`; `SUB RSP,0x38` deja alineación 16. Shadow space `0x00..0x1f`, widget hijo en `+0x20`, primer HeroID en `+0x28`. Al restaurar RSP, tail `JMP` entrega al constructor el return address original.
- Receptores: `SUB RSP,0x28`, shadow space y local de hijo `+0x20`. RDI/RBX se tratan como no volátiles. No hay dependencia de flags en las continuaciones.
- Los hooks del receptor no se solapan: Gesto ocupa `0x1419357b5..0x1419357ba`; se conserva `MOV RCX,RDI` en `0x1419357ba..0x1419357bd`; Aspectos ocupa `0x1419357bd..0x1419357c2`.
- La apertura original emite selección con pending todavía cero, por lo que el receptor no duplica esa construcción; el stub publica pending al regresar y ejecuta el constructor por tail call.
- Lifecycle/selección común fijan pending antes del broadcast. El receptor sólo reconstruye si coincide con el héroe emitido, evitando pending obsoleto.
- Los constructores no emiten selección `+0x378`; no se encontró recursión de vuelta al receptor.

Detalle en `abi-stack.tsv` y `control-flow-audit.tsv`.

Límite conocido: un caller especial de Aspectos que ya tenga pending igual al héroe emitido y child HeroID cero puede producir una segunda construcción original acotada. Cada construcción limpia el panel antes de agregar hijos; no acumula duplicados, pero sus animaciones/efectos visuales requieren la prueba del usuario.

Composición conjunta en memoria: **487 posiciones**, SHA-256 `db08aa1f1bbc24ca7d6efbe03a2eb5c809faeb842f0f9c4cf715ebbb6b91af8b`. Ninguna variante se escribió como ejecutable.

## 11. Cuevas y preservación del triple

### Mapa exacto para composición

Todos los intervalos de esta tabla son half-open `[inicio,fin)`. `candidates/composition-map.tsv` es el mapa normativo e incluye también los siete rangos del triple instalado, cada hueco `CC`, bytes/artefacto, continuación y la cueva externa de Vista.

| Candidato/pieza | VA inicio–fin exclusivo | Raw inicio–fin exclusivo | Longitud |
|---|---|---|---:|
| Aspectos open hook | `0x141934fbe–0x141934fc3` | `0x19345be–0x19345c3` | 5 |
| Aspectos open stub | `0x140575e68–0x140575eec` | `0x575468–0x5754ec` | 132 |
| Aspectos receiver hook | `0x1419357bd–0x1419357c2` | `0x1934dbd–0x1934dc2` | 5 |
| Aspectos receiver stub | `0x14059f89a–0x14059f8ff` | `0x59ee9a–0x59eeff` | 101 |
| Gesto open hook | `0x141934fd9–0x141934fde` | `0x19345d9–0x19345de` | 5 |
| Gesto open stub | `0x140575ef0–0x140575f76` | `0x5754f0–0x575576` | 134 |
| Gesto receiver hook | `0x1419357b5–0x1419357ba` | `0x1934db5–0x1934dba` | 5 |
| Gesto receiver stub | `0x140575f78–0x140575fdf` | `0x575578–0x5755df` | 103 |

El mapa conserva estos huecos: `raw 0x575461–0x575468` (7), `0x5754ec–0x5754f0` (4), `0x575576–0x575578` (2), cola principal `0x5755df–0x575600` (33) y cola auxiliar `0x59eeff–0x59ef00` (1). También registra los 60 bytes libres de lifecycle que esta tarea no usa.

### Conflicto con Vista y sondas

Vista directo usa el span comunicado `raw 0x575470..0x57556f`. Tratándolo como ambos extremos inclusivos equivale a `[0x575470,0x575570)` / `[0x140575e70,0x140575f70)`:

- Aspectos open stub comparte `[0x575470,0x5754ec)`: **124 bytes**.
- Gesto open stub comparte `[0x5754f0,0x575570)`: **128 bytes**. Si el final de Vista era exclusivo, serían 127; el conflicto sigue bloqueando la composición.
- Aspectos receiver (`0x59ee9a…`) y Gesto receiver (`0x575578…`) tienen **cero solape** con Vista.
- Ningún rango del triple instalado solapa con ese span de Vista; el conflicto lo introducen únicamente las dos nuevas aperturas.

`composition-conflicts.tsv` conserva las intersecciones exactas. No se reubicaron stubs ni se recalcularon hashes al documentar este conflicto.

No se asignó ninguna cueva a una sonda. `SONDA_AGENT81.md` contiene puntos de instrumentación de sólo lectura, no un stub. Las ocho regiones candidatas y las colas libres de 33/1 bytes deben tratarse como reservadas: una sonda futura necesita su propio mapa y no puede reutilizar estos huecos sin coordinación.

- Los stubs principales usan únicamente la cola libre posterior a selección218/onboarding81. Se conservan 7 bytes entre onboarding y Aspectos, huecos de alineación y 33 bytes `CC` después de ambos candidatos.
- Aspectos receptor usa 101 de los 102 bytes de la cueva `0x14059f89a`; queda 1 byte `CC`.
- Lifecycle188 en `0x140557008` no se toca.
- `region-overlaps.tsv`: cero solapes con stubs/hooks de selección, lifecycle y onboarding, y cero solapes entre los ocho rangos nuevos.
- `pdata-validation.tsv`: cero funciones `.pdata` conteniendo o solapando cualquier stub.
- `tail-cave-references.tsv` y `aux-cave-references.tsv`: cero referencias.
- Los cuatro `rel32` de hook y todos los calls/saltos internos fueron recalculados y desensamblados por Ghidra.

`candidate-manifest.json` contiene VA, raw, bytes, continuación y SHA-256 de cada vector. `candidate-hashes.tsv` registra los rangos exactos de las tres composiciones.

## 12. Validación ejecutada

Comandos principales, todos sobre archivos locales:

```text
sha256sum client-patched/ParagonClient-Win64-Shipping.exe ... pakchunk0-WindowsClient.pak
analyzeHeadless ... OverprimeParallel -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly ...
node scripts/validate_candidates.js
node scripts/validate_assets.js
node scripts/validate_capture.js
```

Resultados finales:

```text
PASS raw 1082d843: 8 ranges; rel32/CC/overlaps ok
PASS composition map: 8 exact VA/raw ranges; Vista overlap skin_open=124 emotion_open=128; receivers=0
aspectos sha256=4c34538449000ebc54431431edee336d9a930697090a9714008817a6de8e4201 changed=242
gesto sha256=3735aa70a50dfa8751f94b6641463706745760a0b62135b9bb948e61780af425 changed=245
aspectos+gesto sha256=db08aa1f1bbc24ca7d6efbe03a2eb5c809faeb842f0f9c4cf715ebbb6b91af8b changed=487
PASS assets: 4 PAK entries hash-verified; 16 skin + 17 emotion design slots; 3 serialized defaults; hashes identical to prior extraction
PASS capture: 41/227/58 context; user_equip_not; hero_mastery hero_id=0 at lines 21 and 37
```

`ValidateTabCandidate`: `status=ok` para cada candidato; stubs completos, targets exactos y ramas internas dentro de rango. `ValidateRawCave`: bytes originales de cada hook y `CC` de longitud completa sobre el ejecutable triple real. Los logs `ghidra-*.log` finales documentan ejecuciones `readOnly` y descarte de cambios.

Incidencias durante el desarrollo, cerradas antes del resultado final:

- La primera generación Java tuvo errores de conversión `long→int`; se corrigieron y la generación final pasó.
- Python no estaba instalado; se usó Node ya presente, sin instalar nada.
- La primera validación de assets esperaba 16 slots de Gesto y falló con 17; la extracción demostró que el informe anterior era incorrecto y se corrigió la validación.
- Hubo locks transitorios del proyecto Ghidra; se comprobó que no quedara proceso Java y se repitió la ejecución final con éxito.
- La auditoría de control de flujo obligó a añadir la publicación `selected→pending` después de `FUN_141938f80` y las guardas de pending del receptor; todas las validaciones y hashes se repitieron después de esos cambios.

No se ejecutó Cargo porque no se modificó código Rust ni producción. Las pruebas visuales no se ejecutaron.

## 13. Límites y sonda runtime

1. La evidencia estática cierra mecanismos y candidatos, pero no determina qué guard ocurrió en cada imagen del usuario. Ejecutar primero la sonda de `SONDA_AGENT81.md` sobre la base triple.
2. Si `settings+0x50!=0`, la apertura original puede seguir sin seleccionar. Si `FUN_14194ef00` devuelve cero, no hay primer héroe real que seleccionar en ese orden.
3. Si Aspectos ya tiene pending real, los guards posteriores de clase/owner/catálogo requieren otra investigación. Si Gesto no llega a `0x14197de7e`, corresponde revisar owner/metadata/inventario temprano.
4. Los candidatos no se integraron en `patch_client`, no se escribió ningún EXE candidato y no se desplegó nada. Los hashes de composición son de buffers en memoria.
5. No hay validación visual. Tarjetas, textos, selección manual, cambios de pestaña y persistencia deben confirmarlos el usuario en una sesión A/B con captura nueva.
6. Los efectos de animación del caso acotado de doble construcción especial de Aspectos quedan dentro de esa validación visual.
7. Los stubs de apertura no son componibles con Vista directo en las cuevas actuales. Coordinación debe reubicar o elegir candidatos antes de cualquier composición con Vista; los hashes entregados describen únicamente triple + Aspectos/Gesto.

## 14. Archivos, clasificación y limpieza

**Investigación:** `INFORME.md`, `SONDA_AGENT81.md`, matrices TSV, decompilados, desensamblados, assets, logs, scripts y candidatos de este directorio. No hay archivos **Fuente**, **Desplegado** ni resultado **Visual**.

Artefactos principales:

- `guard-lifecycle-matrix.tsv`, `owner-layout.tsv`, `control-flow-audit.tsv`, `abi-stack.tsv`.
- `decompiled-*/`, `*-disassembly.tsv`, `direct-function-references.tsv`, `selection-cycle-references.tsv`.
- `assets/`, `widget-skin/`, `widget-emotion/`, `asset-validation.tsv`, `asset-hashes.tsv`.
- `candidates/aspectos/`, `candidates/gesto/`, `candidate-manifest.json`, hashes y validaciones de cuevas.
- `candidates/composition-map.tsv`: mapa exacto VA/raw de triple, candidatos, huecos y Vista; `composition-conflicts.tsv`: intersecciones y reserva de sondas.
- `scripts/`: generadores/validadores reproducibles Ghidra y Node.

Se eliminaron los índices PAK completos temporales regenerados y el script Python no utilizable. No se crearon sondas runtime, DLL, EXE, PDB, estados ni targets temporales. No se detuvo ningún proceso ni se modificó ningún archivo activo. No quedan tareas en segundo plano ni archivos `temp*` en el directorio. La raíz `overprime-revival` no contiene metadatos Git (`git status` devolvió `fatal: not a git repository`); el alcance final se comprobó por rutas, manifiestos y hashes.

## 15. Handoff

1. **agent81:** ejecutar la sonda mínima y devolver el TSV con clasificación por pestaña. Esto decide si el síntoma actual corresponde a `hero_zero`, `no_call`, owner temprano o guard posterior.
2. **Coordinación:** si el resultado es el guard objetivo, integrar por separado `candidates/aspectos` y/o `candidates/gesto` sobre SHA `1082d843…`; rechazar cualquier otra base. Validar bytes contra `candidate-manifest.json` antes de una transacción de despliegue. Antes de añadir Vista directo, resolver expresamente el conflicto documentado en `composition-conflicts.tsv`; no instalar la superposición actual.
3. **Prueba manual:** abrir Aspectos y Gesto antes/después de selección, cambiar héroe manualmente, repetir click en pestaña activa, cambiar de pestaña y reconectar. Registrar captura JSONL y pantallas por separado. Sólo ese resultado puede elevar la validación a Visual.
4. Si la sonda muestra owner/clase/catálogo posterior, no ampliar estos stubs: investigar esa rama concreta sin convertir estos candidatos en un bypass de guards originales.
