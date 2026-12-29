# Karma: catálogo real y política local de desbloqueo

**Investigación + Fuente aislada + artefacto de prueba. Sin despliegue ni validación visual.** El trabajo usa el PAK instalado y Ghidra sobre el binario `8c82db7b…`. No se ejecutó Paragon/UI, no se descargó nada, no se reiniciaron servicios y no se modificaron `server/src`, plantillas, estado, `patch_client`, documentación compartida ni el cliente instalado.

## 1. Objetivo, alcance y cambio concurrente de base

Objetivo: determinar el catálogo Karma/Spell, su desbloqueo, posesión, selección de dos slots y protocolo; entregar evidencia y, según los guards encontrados, un candidato local sin fijar nivel/XP ni inventar IDs.

Todos los archivos creados están bajo `analysis-lobby-data/agent-karma-unlock/`. Las sondas Rust temporales se crearon bajo `server/target/agent-karma-unlock/` y se eliminaron después de ejecutarlas.

Base solicitada y usada para el candidato:

```text
server/target/agent-collection-unlock/ParagonClient-Win64-Shipping-collection-unlocked.exe
SHA-256 8c82db7bbe592ef4010619da9683b377eddd4bf4dd1c42ab2768ff6853d8c154
107014536 bytes
```

Al inicio, `client-patched/ParagonClient-Win64-Shipping.exe` tenía ese mismo hash. Durante la investigación otra tarea lo sustituyó; a las 00:45:47 -0300 su tamaño seguía siendo 107014536, pero el hash pasó a:

```text
0d278cba298d35bcf15aa8bb1443ce4111de995516d7296bff719a57b79cf18e
```

El constructor rechazó esa base distinta antes de escribir nada y se cambió a la copia inmutable `8c82db7b…`. El cambio de `client-patched` no pertenece a esta tarea. **El candidato entregado sigue siendo exclusivamente para `8c82db7b…`; no debe aplicarse sobre `0d278cba…` sin revalidar/rebasar.**

## 2. Resultado ejecutivo

1. Hay **15 filas reales** en `DT_Spell`, con `SpellID == SkillID`. Sus requisitos son `CommunityLv` 1–10. No existe una lista de héroes propietarios ni un campo de posesión en esas filas.
2. Colección y draft recorren el mismo `SpellDataMap`. El desbloqueo normal es **global por nivel comunitario de cuenta**, no compra ni posesión por héroe. Draft añade un filtro de posición, pero las 15 filas tienen `Positions=[]`.
3. `EHonorGradeType::Karma1/2/3` pertenece a `DT_HonorGrade`, que clasifica puntuación negativa de reputación. Esos valores no aparecen en los guards de disponibilidad de hechizos analizados.
4. El protocolo de selección es PC handle **159**, `SelectPlayerSpell(uint8 InSpellSlotIndex, FName InSpellID, bool IsEditorTool)`, seguido de la notificación PS handle **79**. No es un protocolo de inventario ni compra. El tercer parámetro se corrigió mediante la tabla de propiedades: es `IsEditorTool`, no `IsLockIn`.
5. Se entrega un candidato de **cuatro diferencias en tres sitios**: elimina sólo las comprobaciones de nivel en Colección, draft y la admisión nativa PC159. Conserva IDs válidos, filtro de posición, espectador, formato de red, nivel/XP y todos los demás bytes.
6. Se entrega además un módulo Rust aislado con las 15 filas, los defaults por posición, la política local y la actualización de dos slots. Sus tres pruebas pasaron. No está integrado en el servidor.
7. Cobertura esperada: seguir la ruta original de “nivel suficiente” para todos los iconos de Colección/draft y permitir la selección nativa local de cualquier ID real. Falta validación visual, draft real y efectos en partida. El servidor Rust dedicado sigue sin handler PC159.

## 3. Assets y relación con la pantalla Karma

PAK leído:

```text
E:/SteamLibrary/steamapps/common/Overprime/Overprime/Content/Paks/pakchunk0-WindowsClient.pak
pak_version=11, declared_file_count=135882
index_sha1_match=true
directory_sha1_match=true
```

La extracción y los hashes están en `pak-extract.tsv` y `spell-list-pak-extract.tsv`.

| Asset | Relación demostrada |
|---|---|
| `Overprime/Content/table/DT_Spell` | Catálogo de 15 Karma/Spell, niveles, modos, SkillID, películas e iconos. |
| `Overprime/Content/table/DT_SpellPosition` | Seis defaults de dos hechizos según posición. |
| `Overprime/Content/table/DT_HonorGrade` | Siete rangos de reputación Karma/Normal/Honor. |
| `Overprime/Content/UI/Lobby/Flow/Item/PlayCollection_Main` | Contiene `Bind_Sub_Karma` e importa `Spell_List_C`. |
| `Overprime/Content/UI/Lobby/Flow/Spell/Spell_List` | `Spell_List_C` hereda de `OPPlayCollectionSub_Karma`; implementa `OnClickKarma_BP`, detalles e iconos. |
| `Overprime/Content/UI/Lobby/Popup/Popup_Spell_Unlock` | Popup asociado a `MB2CommunityLevelUpWidget`, no evidencia de compra. |

`UOPPlayCollectionSub_Karma` está registrado como clase nativa en el EXE (`0x140698480`, cadena UTF-16 `0x144e25870`). El índice del PAK no contiene un asset llamado `PlayCollectionSub_Karma`; el widget de contenido correspondiente es `Spell_List`.

## 4. Catálogo real

`karma-catalog.json` contiene IDs, niveles, modos, películas, iconos 128/64, defaults y hashes de assets. Todas las filas son para Agolith y los modos `Normal`, `Training`, `Custom`, `Ranked`, `Normal_AI` y `Fake_AI_2`.

| RowName | SpellID = SkillID | CommunityLv |
|---:|---:|---:|
| 1 | 40101000 | 1 |
| 2 | 40101001 | 1 |
| 3 | 40101002 | 3 |
| 4 | 40101003 | 2 |
| 5 | 40101004 | 1 |
| 6 | 40101005 | 5 |
| 7 | 40101006 | 1 |
| 9 | 40101008 | 6 |
| 10 | 40101009 | 7 |
| 11 | 40101010 | 9 |
| 13 | 40101012 | 4 |
| 15 | 40101014 | 1 |
| 16 | 40101015 | 8 |
| 17 | 40101016 | 10 |
| 19 | 40101018 | 10 |

No hay filas 8, 12, 14 ni 18 y no se crean IDs `40101007`, `40101011`, `40101013` ni `40101017`.

Defaults de `DT_SpellPosition`:

| Posición | Slot 1 | Slot 2 |
|---|---:|---:|
| None | 40101006 | 40101001 |
| GuardianLane | 40101006 | 40101001 |
| MidLane | 40101006 | 40101001 |
| Jungle | 40101006 | 40101000 |
| SpiritLane_Range | 40101006 | 40101001 |
| SpiritLane_Support | 40101006 | 40101014 |

`DT_HonorGrade` es otro modelo: Karma3 `-1000..-801`, Karma2 `-800..-251`, Karma1 `-250..-51`, Normal `-50..50`, Honor3 `51..250`, Honor2 `251..800`, Honor1 `801..1000`. No se usan estos rangos como desbloqueo de hechizos.

## 5. Modelo de posesión y guards nativos

### Catálogo y nivel global

- `0x1414a9f70` obtiene los valores de `DataManager+0xed8`, el `SpellDataMap`.
- `0x1414a9fb0` busca por FName; la entrada tiene stride `0x78` y la fila derivada conserva `CommunityLv` en `+0x50`.
- `0x141996640` construye los iconos de Colección a partir de todas las entradas del mapa. No consulta héroe, inventario, `ProductClientData` ni una lista de poseídos.
- La disponibilidad se compara con el nivel comunitario global obtenido por `0x14153d070 -> 0x140b1c200`, campo `+0x80`. Si el nivel es insuficiente se llama a `0x1418cec60`.
- `0x1418cec60` escribe el estado de bloqueo del icono en `+0x268` y salta a `0x141bef240`. Saltarse esta ruta reproduce exactamente el camino original de nivel suficiente.
- `UI.Karma_UnlockLevel` se usa en `0x1418a3e30` y `0x1419a0020` para mostrar el `CommunityLv` de la fila; es presentación del requisito, no otro modelo de posesión.

### Draft

`0x141877a80` recorre el mismo mapa. Además del nivel:

- lee la posición seleccionada del PlayerState en `+0x5ed`;
- si `Positions` no está vacío y no contiene esa posición, bloquea el icono;
- las 15 filas actuales tienen `Positions=[]`, por lo que el guard efectivo para estas filas es el nivel.

El candidato cambia sólo el salto posterior a la comparación de nivel. La rama de posición y todas las inicializaciones quedan intactas.

Conclusión de posesión: **desbloqueo global por cuenta/nivel; selección de dos hechizos en el PlayerState del draft**. No se encontró posesión por héroe ni relación con gestos/emotes o `ProductClientData`.

## 6. Protocolo de selección y respuesta

Esquema semántico nativo, sin convertirlo en un JSON inventado:

```text
AOP_PlayerController.SelectPlayerSpell
handle: 159
flags: 0x80220cc0
parameter size: 0x10
reliable, validated, client-to-game-server

uint8  InSpellSlotIndex
FName  InSpellID
bool   IsEditorTool
```

Fuentes: descriptor `0x145d92110`, propiedades en `analysis-gameplay-rpc/native-tables/native-function-properties.tsv:275-277`, thunk `0x141aeadd0` y `decompiled-select-player-spell/141772210.c`.

- Validador: vtable PC `+0x1118` -> `0x140802f70`, devuelve true.
- Implementación: vtable PC `+0x1120` -> `0x141772210`.
- Con `IsEditorTool=false`, exige PlayerState válido/no espectador, que `InSpellID` exista en `SpellDataMap` y que `PlayerState+0x344` alcance `CommunityLv`.
- Con `IsEditorTool=true`, el binario original omite esa validación de catálogo/nivel; este comportamiento se conserva.
- La serialización de red usa FName/NetworkName; el módulo Rust aislado usa el `u32` del catálogo como valor semántico y no pretende ser una codec de wire.

Respuesta/notificación:

```text
AOP_PlayerState.SelectPlayerSpell
handle: 79
flags: 0x24cc0
writer: 0x141af17e0
thunk: 0x141af4930
receiver: 0x1417a95e0
parámetros: los mismos tres valores
```

El receptor permite la escritura en RoundStatus 50/60/70 o con `IsEditorTool`. Usa:

```text
PlayerState+0x618  TArray data
PlayerState+0x620  count
other = 1 - InSpellSlotIndex
```

Si el otro slot contiene el mismo SpellID, recibe el valor anterior del slot destino; después el destino recibe el nuevo SpellID. Es el swap nativo del par. El slot es `uint8`, pero la actualización exige que destino y `other` estén dentro del array; la UI/defaults usan el par 0/1.

Otros datos:

- `ResponseClientHello.previous_player_infos[].spell_ids` existe en `server/src/unreal.rs:1833,1979-1982,2016-2020`: es estado de rejoin, no posesión.
- `server/src` no registra PC159 ni `SelectPlayerSpell`; no hay respuesta dedicada Rust actual.
- `spell_id_1/2` y `spell_count_1/2` en `0x1414409b0/0x141442480` pertenecen a `addmatch_player_stat`, junto a MVP/inventario/estadísticas. No son equipamiento ni desbloqueo.
- No se identificó una respuesta de inventario/compra Karma. No se propone JSON de posesión.

## 7. Candidato binario aislado

Ruta:

```text
analysis-lobby-data/agent-karma-unlock/artifacts/ParagonClient-Win64-Shipping-karma-unlocked.exe
SHA-256 b3b1ef20b5159cd3ec29d6aaac90e92c4a9690451ea6383370ee71572a729de0
107014536 bytes
```

Cambios completos base `8c82db7b…` -> candidato:

| Sitio | VA | Raw | Antes | Después | Efecto |
|---|---|---:|---|---|---|
| PC159, nivel tras validar ID | `0x1417722c0` | `0x17718c0` | `7f 12` | `90 90` | Una fila válida continúa aunque `CommunityLv > PlayerState+0x344`. |
| Draft, nivel | `0x141877eda` | `0x18774da` | `7e 08` | `eb 08` | Salta siempre a la ruta de nivel suficiente, después del filtro de posición. |
| Colección, nivel | `0x1419968fc` | `0x1995efc` | `7d 08` | `eb 08` | Sigue siempre la ruta original de icono desbloqueado. |

Se conservan el lookup de ID y su `JZ` en `0x1417722b4`, espectador, `IsEditorTool`, posición, CALLs, UI, flags, tamaño y formato de red. No se fija nivel/XP, no se modifica `DT_Spell`, HonorGrade, héroes, skins o emotes.

### Cobertura y límites

- **Estático:** Colección y draft toman la ruta de desbloqueado para las 15 filas; la selección nativa local PC159 admite cualquier SpellID real sin exigir nivel.
- **Visual:** pendiente. No se afirma que los iconos estén iluminados ni que los detalles/clic funcionen hasta la prueba del usuario.
- **Standalone/local:** el parche PC159 puede actuar cuando este mismo binario tiene autoridad nativa. Falta probar selección, PS79 y llegada al Pawn.
- **Dedicado Rust:** no queda habilitado por este EXE; falta handler PC159/notificación PS79 y prueba de protocolo.
- **Partida:** `SpellID == SkillID` está demostrado en assets, pero spawn, InventoryManager, activación, cooldown y efectos no fueron ejecutados ni validados.

Manifiesto: `artifacts/candidate-karma-unlock-manifest.json`, SHA-256 `a4bf4e819853793081d3596e3f4e0d1ca0de6546ce6feb4194a9af9f5793b9e4`.

## 8. Módulo Rust aislado

`rust/karma_catalog.rs` contiene:

- 15 filas reales y seis defaults;
- handles 159/79, flags y tamaño de parámetros;
- `SelectPlayerSpellParams` semántico;
- `local_unlocked_selection_admitted`, que exige ID real fuera de la ruta original de editor y no recibe nivel/XP;
- `apply_player_state_spell_update`, con RoundStatus 50/60/70 y swap del par.

No abre sockets, no serializa NetworkName, no simula compras/progresión y no está registrado en `server/src`.

Validación: rustfmt, compilación con `rustc --test` y **3/3 pruebas OK** para catálogo/IDs, política sin nivel y swap/límites de slots. Una comprobación independiente confirmó que las 15 entradas Rust coinciden exactamente con `karma-catalog.json`.

SHA-256 del módulo: `d1dadb3748dd56fdcb88311bd18f53db98711f99529f5f80dbc1c7c996923154`.

## 9. Validación ejecutada

### Assets/catálogo

```text
RosterPakExtract.java: índice y directorio PAK SHA-1 OK; magic y tamaños de packages OK.
DT_HonorGrade:   7 filas, 1788/1788 bytes, remaining=0.
DT_Spell:       15 filas, 6247/6247 bytes, remaining=0.
DT_SpellPosition:6 filas,  783/783 bytes, remaining=0.
node scripts/BuildKarmaCatalog.js
PASS wrote karma-catalog.json: 15 spells, 6 position defaults
```

`karma-catalog.json` SHA-256: `1aa028e5a7592f160063da7764c213b6cb9e0ff65814cc25fa7c201f26da4fc9`.

### Binario/Ghidra

- Importaciones temporales sin autoanálisis; todas las consultas usaron `-noanalysis -readOnly`.
- Base real `8c82db7b…`: decompilados `summary.tsv` con estado `ok` para Colección, draft, PC159, writer y receptor PS79.
- Candidato real importado de nuevo y consultado con `-noanalysis -readOnly`: `candidate-ghidra-disassembly.tsv` muestra NOP NOP, JMP/JMP y conservación de CALL/guards adyacentes.
- PE validado por el constructor: PE32+, image base `0x140000000`, los tres VAs mapean a `.text` y a los raw esperados.
- `cmp -l base candidato | wc -l` -> **4**; tamaños idénticos y readback OK.
- Posiciones one-based/valores octales de `cmp`: `24582337 177->220`, `24582338 22->220`, `25654491 176->353`, `26828541 175->353`.
- Reejecución del constructor produjo el mismo candidato `b3b1ef20…`.

### Rust

```text
rustfmt --edition 2024 --check rust/karma_catalog.rs: OK
rustc --edition=2024 --test rust/karma_catalog.rs: OK
running 3 tests ... test result: ok. 3 passed; 0 failed
Rust catalog matches JSON: 15 rows
```

No se ejecutó Cargo porque no se modificó el árbol vivo del servidor.

### Fallos corregidos durante el trabajo

- Dos lotes Ghidra amplios quedaron detenidos en funciones no esenciales; se cancelaron, se terminaron sus procesos Java propios y se repitió sólo el alcance necesario. Sus salidas incompletas no se usan como evidencia.
- La primera generación del JSON tenía un desplazamiento de índices FName en enums; se corrigió y se añadieron aserciones de enums antes de aceptar el catálogo.
- El primer intento del candidato rechazó correctamente la nueva base `0d278cba…` y no escribió salida.
- La primera invocación de pruebas usó un nombre EXE distinto del producido por rustc; se ejecutó el nombre real y pasaron las tres pruebas.

## 10. Archivos y limpieza

Entregables:

- `INFORME.md`: este informe.
- `karma-catalog.json`: catálogo real y hashes.
- `rust/karma_catalog.rs`: fuente aislada, sin integración.
- `artifacts/ParagonClient-Win64-Shipping-karma-unlocked.exe`: candidato, no desplegado.
- `artifacts/candidate-karma-unlock-manifest.json`: base, bytes, hash y límites.
- `scripts/BuildKarmaCatalog.js`, `scripts/BuildKarmaCandidate.js`, `scripts/LinearDisassemble.java`: generación/validación reproducible.
- `assets/`, `pak-extract.tsv`, `spell-list-pak-extract.tsv`, directorios de tablas/imports/exports, decompilados y TSV de referencias/desensamblado: evidencia de investigación.

Se eliminaron `ghidra-temp/`, el directorio vacío del lote cancelado y `server/target/agent-karma-unlock/` con EXE/PDB de pruebas. No quedan procesos Java propios ni tareas background de esta investigación. No se borraron archivos de otros agentes.

## 11. Handoff concreto

1. **Resolver primero la base:** el activo observado es ahora `0d278cba…`; este candidato es para `8c82db7b…`. El orquestador debe decidir la base en una transacción. Para aplicarlo sobre otra base hay que revalidar hash, VAs/raw y bytes, no copiar el diff ciegamente.
2. **Prueba manual tras una instalación coordinada:** con una cuenta de nivel bajo, abrir Colección -> Karma con The Fey; comprobar las 15 entradas y los detalles de `40101016`/`40101018`. En draft nativo local, elegir dos Karma no iniciales, cambiar slots y duplicados para comprobar el swap. Registrar por separado iconos, selección, PS79/draft y efectos en partida.
3. **Dedicado:** integrar el catálogo/módulo con el codec NetworkName existente y añadir PC159/PS79 con validación de ID, espectador, RoundStatus y slots 0/1. Esto requiere fuente integrada y pruebas de protocolo; no está desplegado aquí.
4. **Efectos:** verificar en mundo que los dos SpellID llegan al Pawn/InventoryManager y que activación, cooldown y efectos funcionan. El catálogo y los guards de lobby no prueban esa última etapa.
