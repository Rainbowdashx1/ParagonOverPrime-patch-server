# Población de `Collection_Hero_List`: catálogo, filtros y slots

**Etiqueta: Investigación.** No se modificó producción, plantillas activas, `patch_client`, cliente instalado, capturas, servicios ni documentación compartida. No se ejecutó Paragon/UI.

## Conclusión

La causa inmediata queda acotada: **los hooks se ejecutan, pero `FUN_14197f830` no deja un primer slot del que `FUN_14194ef00` pueda obtener un HeroID**. Esto explica por qué los posteriores guards de Vista/Aspectos/Gesto reciben cero sin necesidad de otra hipótesis de selección.

La causa raíz dentro de población todavía no es única. El runtime actual no distingue:

1. mapa de clases vacío;
2. entradas de catálogo presentes pero todas rechazadas por uno o varios filtros;
3. candidatos válidos que no llegan a convertirse en hijos;
4. hijo cero nulo, de clase inesperada o con `child+0x264==0`.

No se justifica añadir ningún campo de red ni otro hook. El próximo paso es **una única sonda de sólo lectura**, definida en la sección 7, que mide esos cuatro niveles y el primer fallo por héroe.

## 1. Objetivo, fuentes y alcance

Se siguió exclusivamente la cadena:

```text
FUN_14197f830
  -> func_1414dc730 / HeroClientData
  -> mapas de DataManager/metadatos
  -> filtros
  -> creación de slots
  -> panel list+0x298
  -> FUN_14194ef00 -> child0+0x264
```

Fuentes runtime:

- `../agent-selection-runtime-probe/direct-tabs/probe.bin`: 22 registros `OPRP0002` de 256 bytes, decodificados con el decodificador Rust existente.
- `captures/front/1798414786414-4-127.0.0.1_51202-packets.jsonl`.
- Cliente de la sesión documentado en `docs/AGENT_HANDOFF.md`: SHA-256 `52adeea141cee11a099ac10994e647dd34b0bd397fe4b72ec6e83bd6873782c4`.

Fuentes estáticas:

- `OverprimeParallel`, `ParagonClient-Win64-Shipping.exe`, `-noanalysis -readOnly`.
- `DT_HeroList`, `DT_HeroSkin`, `DT_HeroStatus`, `DT_Hero_Overview_Status` ya extraídos.
- Descriptores de reflexión de `OPDataManager` y de `HeroClientData`.

Archivos creados sólo en `analysis-lobby-data/agent-hero-list-population/`; el decodificador compilado temporalmente se retiró de `server/target`.

## 2. Hechos runtime de la sesión

### 2.1 Registros

Los 22 registros contienen:

- dos pares `lifecycle_pre/post`, con dos punteros de lista distintos;
- cuatro `vista_direct` y cuatro pares `selection_pre/post`;
- apertura+guard+post de Aspectos;
- apertura+guard+post de Gesto.

En ambos lifecycle y en todas las selecciones:

- `list != 0`, `panel=list+0x298 != 0` e `inventory != 0`;
- `widget+0x284`, `inventory+0x28`, `inventory+0x30` y `list+0x278` son cero;
- `settings != 0` y `settings+0x50=0`;
- owner y delegate existen; el contador del delegate es 1 en lifecycle y 2 en selección;
- **`first_hero=FUN_14194ef00(list)=0`**.

Aspectos llega a `0x141980b2e` con `pending_local=0` y `skin+0x264=0`. Gesto llega a `0x14197de7e` con `pending_local=0` y `emotion+0x260=0`.

Por tanto, los guards de pestañas ya estudiados sí se alcanzan. No son la explicación del primer cero. La transcripción completa está en `decoded-runtime.tsv`.

### 2.2 Captura de la misma configuración

La línea 5 de la captura contiene:

```text
hero_info=41, skin_info=227, emotion_info=58, ack=1388934016
```

La línea 6 es:

```text
Protocol=user_equip_not, s_result=true, hero_id=1002,
equip_info="[1002001]", sin ack
```

La línea 21 solicita `hero_mastery_detail_info` con `hero_id:0`.

La red de posesión/equipamiento llegó y el modelo de equipamiento recibió 1002. Ninguno de esos mensajes creó un primer slot útil en la lista.

Maestría sigue una ruta posterior distinta: su constructor convierte `Collection_Hero+0x284` en el `hero_id` de la petición (`../agent-selection-runtime-probe/decompiled/141934ea0.c`). El cero capturado es coherente con el primer slot ausente. Las respuestas `user_hero_mastery_record`/`hero_mastery_detail_info` con 1002 permiten poblar esa vista desde red, pero no escriben `HeroClientData+0x28`, no crean hijos en `list+0x298` y no retroalimentan el widget. Por eso Maestría puede tener datos mientras la lista de héroes sigue vacía.

## 3. Qué es `catalog` y de dónde sale

### 3.1 Puntero y mapa

`func_1414dc730` es un salto de cinco bytes a `FUN_1414dc740` (`catalog-getter-disassembly.tsv`). La función valida el owner y devuelve:

```text
catalog = owner + 0x278       // HeroClientData
```

El constructor recorre el TMap cuyo base es `catalog+0x28`:

```text
data                = *(void**)(catalog+0x28)
valid_count         = *(i32*)(catalog+0x30) - *(i32*)(catalog+0x5c)
iterator_bits       = catalog+0x38, o *(void**)(catalog+0x48) si no es inline
iterator_max        = *(i32*)(catalog+0x50)
element_stride      = 0x18
element.key         = data + index*0x18 + 0
element.hero_class  = *(void**)(data + index*0x18 + 8)
```

`+0x50` es el límite del iterador disperso, **no** el número de héroes. El count válido es `+0x30 - +0x5c`, confirmado también por el redimensionamiento de salida de `FUN_1414dc930/GetHeroList` (`../agent-hero-catalog/decompiled-ui-implementations/1414dc930.c:33-40`).

`GetHeroList` copia las claves del mapa; `FUN_14197f830` usa los valores/clases y obtiene su HeroID FName mediante `func_1415c90b0`.

### 3.2 Población desde asset

`FUN_1414ee750` carga la ruta nativa:

```text
DataTable'/Game/table/DT_HeroList.DT_HeroList'
```

y ejecuta inserciones en `param_1+0x28` para filas habilitadas (`../agent-hero-catalog/decompiled-pe-accessors/1414ee750.c:138-189`). El asset tiene 41 filas, todas `bEnabled=1` y `bDisableOnDraftMenu=0`; su decodificación consumió 4022/4022 bytes.

Por diseño nativo, este mapa es el **catálogo local de clases registradas**. No es el array `hero_info` recibido del servidor.

## 4. `hero_info` no alimenta ese mapa

El parser `FUN_141513ec0` procesa cada tupla y llama `FUN_1414d37e0` (`../agent-inventory/decompiled-parsers/141513ec0.c:412-458`). Este último:

- busca por HeroID en `InventoryClientData+0x40`;
- actualiza o añade un triplete de 12 bytes;
- añade el ID nuevo al conjunto `+0x160`;
- no escribe `HeroClientData+0x28` (`../agent-inventory/decompiled-envelope/1414d37e0.c:15-45`).

Después, el parser asegura skins base y emite actualizaciones de inventario. No llama al cargador `FUN_1414ee750`, a `GetHeroList`, a `FUN_1414dc730`, a `FUN_141536140` ni a los filtros de la lista.

La posesión se consulta mucho más tarde: una vez creado el slot, `FUN_14197f830` llama `HasHero` y escribe `slot+0x261` (`../agent-selection-runtime-probe/decompiled/14197f830.c:494-527`). Por tanto:

- `hero_info[[id,0,0,0],...]` alimenta posesión de cuenta;
- no rellena el catálogo de clases que el constructor recorre;
- sus posiciones opacas 1/2 y su posición temporal 3 no son flags de activación del catálogo;
- `user_equip_not` actualiza equipamiento, no este mapa;
- `rotation_hero` interviene en posesión/rotación, no en la creación del mapa de clases.

No hay base para añadir `owned`, `enabled`, `activated`, `banned` u otro flag a las tuplas.

## 5. Semántica exacta de los filtros

La tabla separa predicados demostrados de nombres que todavía no deben inventarse.

| Orden | Predicado nativo | Efecto |
|---:|---|---|
| 0 | `ClearChildren(panel)` al inicio | Elimina los hijos anteriores; panel es `list+0x298` |
| 1 | Entrada/clase del mapa válida y UObject no inválido/pendiente de eliminación | Si no, salta esa entrada |
| 2 | `FUN_141444c90(dataManager+0xd98,&out,HeroFName)` devuelve índice distinto de `-1` | Exige una entrada de overview para ese HeroID |
| 3 | Si `metadata+0x80 > 0`, rol de `FUN_1414dcdc0(catalog,HeroFName)` debe aparecer en el array de bytes `metadata+0x78` | Filtro de roles; count cero lo desactiva |
| 4 | `hero=FUN_141536140(metadata,HeroFName,0)` debe ser no nulo | Exige una fila de metadatos compatible con el HeroID |
| 5 | `FUN_1414ede60(catalog,hero+0x28)==0` | Exige que `IsHeroDisabled` sea falso |
| 6 | `((hero->byte[+0x10]-1) & 0xfd)==0` | Admite los valores crudos 1 o 3; `EActorMainType::EAMT_Hero` es 1 |
| 7 | `hero->i32[+0x30]==1` | Puerta entera exacta; su nombre semántico original no queda cerrado |
| 8 | `FUN_1414ede10(catalog,hero+0x28)` | Calcula `IsHeroBanned` para el slot; **no rechaza** al héroe |
| 9 | Ordenación y creación/configuración de slot | Otras guardas de clase/owner pueden impedir `AddChild` |

### 5.1 Overview y datos locales

La reflexión del DataManager fija estos offsets (`data-manager-reflection.tsv` y `data-manager-map-reflection.tsv`):

```text
HeroStatusDataMap    +0xca8
HeroSkinDataMap      +0xcf8
UnitSkinBindDataMap  +0xd48
HeroOverviewDataMap  +0xd98
```

Por tanto, la comprobación `+0xd98` del constructor es de **overview local**, no de héroes poseídos. `DT_Hero_Overview_Status` contiene las filas reales 1001…1044, con tres placeholders excluidos del catálogo de héroes.

`FUN_1414dcdc0` devuelve `registro+0x29`; `DT_HeroStatus` contiene `MainRole` y los demás roles. Un filtro de roles no vacío puede excluir todo si el lookup devuelve cero o ningún rol coincide. El runtime actual no ha leído `metadata+0x78/+0x80`.

### 5.2 `FUN_141536140`

La función recorre un mapa interno en `dataManager+0x11f8`, con entradas de `0xc0` bytes. Convierte el HeroID de entrada a entero, relaciona `hero+0x14` con el registro devuelto por `FUN_141533430` y acepta el tipo cuando `param_3==0`. Devuelve la fila compatible o cero (`decompiled/141536140.c`).

El nombre de reflexión de ese mapa concreto no se afirma. El predicado, sus offsets y su resultado sí están demostrados.

### 5.3 Disabled y banned

Los thunks registrados identifican:

```text
FUN_1414ede60 = IsHeroDisabled   // thunk 0x141b619b0
FUN_1414ede10 = IsHeroBanned     // thunk 0x141b61910
```

`IsHeroDisabled`:

1. canoniza el HeroID mediante `FUN_141535380`, que recorre otro mapa en `dataManager+0x1848`;
2. busca la clave en el TMap base `metadata+0x28`, elementos de `0x1c` bytes;
3. si la clave falta, devuelve **true**;
4. si existe, devuelve `entry->byte[+0x11]==0`.

En consecuencia, para pasar el filtro se exige **clave presente y byte de estado distinto de cero**. Un mapa vacío o una canonización fallida puede excluir a todos los héroes. La fuente que inicializa este mapa de estados no quedó cerrada; no se afirma que sea una respuesta de red ni que baste con un campo local inventado.

`IsHeroBanned` usa el mismo mapa: clave ausente devuelve falso y clave presente devuelve `entry->byte[+0x11]==2`. El constructor lo almacena como estado del slot, no como condición de inclusión.

`IsHeroActivated` no forma parte de esta cadena de inclusión y no debe sustituir al predicado anterior.

## 6. ¿Count cero o hijos inválidos?

### Hechos

- El panel existe y se limpia al comenzar.
- Cada `AddChild` ocurre después de crear un widget y validar su clase con `FUN_141b78dc0` en el propio constructor.
- `FUN_14194ef00` vuelve a medir hijos y exige la misma clase antes de devolver `child+0x264`.
- Dos listas diferentes terminaron con `first_hero=0`.

### Hipótesis ordenada

La hipótesis más económica es **cero hijos añadidos**, bien porque el mapa está vacío o porque todos los candidatos fallan antes de `AddChild`. Es una hipótesis: la sonda actual no llamó `GetChildrenCount`.

Siguen siendo posibles:

- `child_count>0`, `child0==0`;
- `child0` de clase inesperada por mutación/contenido posterior;
- `child0` válido pero `child+0x264==0`;
- candidatos válidos que fallan las guardas de creación/clase/owner antes de `AddChild`.

Leer sólo otro guard de selección no distingue estos casos.

### Lecturas mínimas que sí los distinguen

```text
catalog_count = *(i32*)(catalog+0x30) - *(i32*)(catalog+0x5c)
child_count   = func_143157de0(panel)
child0        = child_count>0 ? func_143157d30(panel,0) : 0
child0_class  = child0 ? *(void**)(child0+0x10) : 0
child0_hero   = child0 ? *(u64*)(child0+0x264) : 0
slot_class    = *(void**)(list+0x288)
```

La clase esperada se obtiene con `FUN_141b78dc0()` y se comprueba con la misma validación de `FUN_14194ef00`.

## 7. Próximo paso: una sola sonda dirigida para agent81

Extender el evento **lifecycle_pre** ya existente en `0x141980290`, con `R13=list`. No añadir hooks de selección, setters, broadcasts, `ClearChildren`, `AddChild` ni cambios de flags. Todas las llamadas siguientes son getters/comprobaciones nativas ya usadas por el constructor.

### 7.1 Punteros y counts globales

Registrar en un resumen por lista. Si cualquier puntero es cero, guardar un sentinel y no desreferenciarlo ni iniciar la iteración; aplicar la misma guarda a cada hijo/row antes de leer sus campos:

```text
list, panel=list+0x298
catalog   = func_1414dc730(list)
data      = func_1414a7540(list)       // owner+0x1d8
metadata  = func_141536050(list)       // owner+0x2f8

catalog_count:   map base catalog+0x28
overview_count:  map base data+0xd98
hero_rows_count: map base data+0x11f8
state_count:     map base metadata+0x28
overview_alias_count: map base data+0x1848

role_filter_data  = *(void**)(metadata+0x78)
role_filter_count = *(i32*)(metadata+0x80)
role_filter_bytes = min(count,32) bytes, sólo si data!=0 y count>0
slot_class        = list+0x288
```

Para cualquier TMap con base `M` de este layout:

```text
valid_count = *(i32*)(M+0x08) - *(i32*)(M+0x34)
iterator_max = *(i32*)(M+0x28)
```

Conservar también ambos sumandos crudos para detectar una interpretación incorrecta.

### 7.2 Un registro por entrada del catálogo

Recorrer el mismo bitset disperso de `catalog+0x38/+0x48/+0x50`; stride `0x18`, clase en `+8`. Como máximo 64 entradas; el asset esperado tiene 41.

Para cada clase:

1. `hero_fname=func_1415c90b0(class,&out)`.
2. Ejecutar `FUN_141444c90(data+0xd98,&overview_index,hero_fname)` y registrar el índice.
3. Leer `role=FUN_1414dcdc0(catalog,hero_fname)` y `role_allowed` según el filtro.
4. `hero=FUN_141536140(metadata,hero_fname,0)`.
5. Si `hero!=0`, leer:
   - `hero_id_fname=*(u64*)(hero+0x28)`;
   - `unit=*(u8*)(hero+0x10)`;
   - `gate30=*(i32*)(hero+0x30)`;
   - `disabled=FUN_1414ede60(catalog,hero_id_fname)`;
   - `banned=FUN_1414ede10(catalog,hero_id_fname)`, sólo informativo.
6. Guardar `first_fail` en el orden nativo y un `fail_mask` acumulado:

```text
1 overview_missing
2 role_rejected
4 hero_row_missing
8 disabled_or_state_missing
16 unit_rejected
32 gate30_rejected
```

Incrementar `candidate_count` únicamente cuando pasan todos los filtros de inclusión. Registrar agregados por etapa y los HeroIDs crudos; no escribir en los mapas.

### 7.3 Estado final del panel

En el mismo registro lifecycle, después de las lecturas anteriores:

```text
child_count, child0, child0_class, expected_slot_class,
child0_hero, first_hero_existing_helper
```

Esto añade sólo lectura a la sonda actual. El archivo sigue siendo el efecto de escritura permitido del diagnóstico.

### 7.4 Interpretación sin ambigüedad

| Resultado | Conclusión siguiente |
|---|---|
| `catalog_count=0` | Fallo de registro/carga de `DT_HeroList`; filtros y red quedan fuera de esa rama |
| `catalog_count=41`, `candidate_count=0` | `first_fail/fail_mask` identifica el filtro que excluye todos |
| Todos fallan en `disabled_or_state_missing` | Trazar el escritor de `metadata+0x28`; sólo entonces buscar un contrato de respuesta |
| `candidate_count>0`, `child_count=0` | Revisar creación/clase/owner de slot y `list+0x288` |
| `child_count>0`, `child0=0` o clase distinta | Fallo de hijo/clase, no de catálogo |
| `child0` válido y `child0_hero=0` | Fallo al publicar HeroID en el slot/configuración |
| `child0_hero!=0` pero helper devuelve 0 | Discrepancia de clase/timing entre la lectura y el helper |

Esta única pasada evita una sonda separada por cada hipótesis.

## 8. Contrato de respuesta nativa: qué falta y qué no

**No se identifica todavía un contrato de respuesta concreto que deba añadirse.** En particular:

- `hero_info` ya tiene el formato esperado y alimenta posesión;
- `user_equip_not` ya llega con héroe/skin;
- `game_setting` no es un activador de héroes: `FUN_141465e60` lee `max_cp`, `user_options`, tutorial, recomendación y datos asociados (`../agent-tutorial-noserver/completion/decompiled-completion/141465e60.c`);
- `rotation_hero` no construye el catálogo de clases;
- no se encontró un campo wire nativo de activación de héroe en las cadenas de protocolo examinadas.

La inicialización del TMap de estados `metadata+0x28` permanece sin trazar. Si la sonda muestra que todas las entradas fallan por ausencia/estado cero allí, el siguiente trabajo será localizar su escritor y entonces decidir si es asset, estado local o respuesta nativa. Antes de esa medición, cualquier JSON nuevo sería inventado.

## 9. Validación, hashes y limpieza

Comandos/resultados:

- Decodificador Rust existente compilado con `rustc --edition=2021`: **22 registros válidos**, sin bytes finales sobrantes.
- Ghidra `OverprimeParallel -noanalysis -readOnly`: 25 funciones decompiladas con estado `ok` durante la investigación; se conservan las 19 usadas en el informe y se retiraron seis exploratorias no relacionadas. `func_1414dc730` no tenía rango `.pdata` propio y se cerró mediante desensamblado exacto.
- Descriptores de reflexión leídos en modo `readOnly`; cambios transientes descartados.
- Node validó la captura: primera tentativa falló porque JSONL contiene una cadena JSON dentro de otra cadena; se corrigió la doble decodificación. Resultado final: `41/227/58`, notificación sin ACK y `hero_id:0` en Maestría.
- No se ejecutó Cargo: no se modificó Rust de producción.

Hashes relevantes:

```text
probe.bin
  760e7dc5ced793ef7f6fecfdf26c1e764850d67f71f4b048daa26f8cbaa5374f
captura 1798414786414...51202-packets.jsonl
  11d71b606df51ed1f8530e41a01bbd7827af185355f4b2d5ed02c8e4a6fa2196
decoded-runtime.tsv
  166e1c9eadaaffcc85fada19bf59a2bd91fe453c4c5b91671ce5575126511805
DT_HeroList.uexp
  9b3e9727ca76613e324a2f85ac7e16c8e10e293855a2b54ad1427933a9f0c4e5
DT_HeroSkin.uexp
  3d1334e19224cb1c180dd0ec6b032dab689238d6e2c58c56aace64a110c27c7a
DT_HeroStatus.uexp
  7dbe660d54dafbe0cdd3020d21f53e896c0b75c1640aae716b3e35ee1b171712
DT_Hero_Overview_Status.uexp
  f6019f6edb22beecf94e0a2a862e6fdd85a862f6a5e104f0d99b655f713e9eb2
```

Artefactos conservados:

- `INFORME.md` y `decoded-runtime.tsv`.
- `decompiled/`, `decompiled-filters/`, `decompiled-loader/`: evidencia usada.
- `catalog-getter-disassembly.tsv`.
- `data-manager-reflection.tsv`, `data-manager-map-reflection.tsv`.
- `protocol-string-references.tsv`, `table-loader-references.tsv`.

Se eliminan el EXE/PDB temporal del decodificador y los decompilados exploratorios que no sustentan conclusiones. No se crearon servicios, procesos de juego, targets temporales ni cambios activos que limpiar.

## 10. Handoff

Agent81 debe implementar **sólo la sonda de la sección 7** y devolver el resumen global más los 41 registros de filtros y el estado del panel. No debe añadir selección, forzar HeroID, poblar mapas ni alterar respuestas.

Hasta esa lectura, el hecho cerrado es `población -> firstHero=0`; la causa raíz sigue abierta entre count de catálogo, filtros y creación/validez del primer hijo. La evidencia visual continúa siendo el fallo reportado por el usuario; este análisis no lo eleva a resuelto.
