# Custom draft: dependencia de héroe y población de aspectos/Karma

**Investigación.** Se separaron la selección de héroe, el catálogo de skins, los filtros que crean tarjetas, la posesión y el constructor de Karma. No se modificó producción, patcher, cliente, plantillas ni documentación compartida; no se prepararon bytes, no se ejecutó UI y no se reiniciaron servicios.

## Resultado ejecutivo

1. **Skins:** el selector recibe el HeroID del `PlayerState` y busca ese ID como clave de `SkinClientData`. Con `SelectedHeroID=0`, la tabla instalada no tiene `HeroGroupID=0`; la búsqueda devuelve array vacío, skin predeterminada 0 y cero tarjetas. El vacío de skins con héroe cero es, por tanto, una consecuencia esperada de esa clave.
2. **La población de skins tiene filtros propios:** aun con un héroe válido y un array inicial no vacío, `0x14189ab90` exige una fila de `HeroSkinData` y `IsSkinDisabled==0`; `0x1418745e0` vuelve a comprobar `IsSkinDisabled` antes de crear cada tarjeta. No se inserta una skin base aparte ni se garantiza una tarjeta visible.
3. **Posesión no es población:** `HasSkin (0x1414eccc0)` se evalúa después de superar esos filtros. Determina el estado de posesión/bloqueo de una tarjeta ya admitida y la navegación con flechas. `HasSkin=false` no elimina la tarjeta del panel.
4. **Karma:** `0x141877a80` no lee `SelectedHeroID` ni el campo `SkinList+0x2b8`. Sus dos callers localizados tampoco comprueban HeroID antes de llamarlo. HeroID0 no es un guard directo del constructor Karma.
5. **Nivel de Karma no explica cero iconos:** el icono se crea antes de aplicar los estados de posición/nivel. Con las 15 filas reales de `DT_Spell`, todas con `Positions=[]`, y el salto de nivel ya integrado, alcanzar el bucle con PC/PlayerState válidos produce 15 iconos desbloqueados incluso con community level 0. PC/PS inválido o `SpellDataMap` vacío son controles separados que sí producen cero.
6. **Sin parche nuevo:** la única candidata condicional es investigar `HeroSkinData`/`IsSkinDisabled` en `0x14189ab90` y `0x1418745e0`, únicamente si una prueba con héroe real obtiene catálogo inicial positivo y cero tarjetas por esos filtros. No procede tocar de nuevo `HasSkin` ni añadir otro bypass de nivel Karma sin esa medición.

## 1. Alcance y estado de entrada

Trabajo limitado a:

```text
analysis-match-start/agent-custom-draft-cosmetics/
server/target/agent-custom-draft-cosmetics/   (sonda temporal, eliminada)
```

El otro frente de población del grid de héroes, timer y bots pertenece a otro agente; aquí sólo se conserva como contexto y no se duplicó su análisis.

Binarios comprobados directamente:

```text
C:/Users/Pablo/overprime-revival/client-patched/ParagonClient-Win64-Shipping.exe
E:/SteamLibrary/steamapps/common/Overprime/Overprime/Binaries/Win64/ParagonClient-Win64-Shipping.exe
SHA-256 ambos: 87f4b44d58381713a27f6f6ddaaaa634ed463cdb4ca4667a39bf4548a46e42d3
Tamaño conocido: 107014536 bytes
```

Base original importada en Ghidra:

```text
SHA-256 6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4
```

**Visual, dato aportado por el usuario:** con cliente `87f4…`, el grid de héroes apareció vacío; después se mostró «Selección de aspecto y karma» 15 completamente vacía, con timer 0 y bots `None`. Esta tarea no ejecutó el cliente ni automatizó UI. Esas observaciones son el punto de partida, no una nueva validación visual.

Fuentes previas utilizadas:

- `analysis-lobby-data/agent-karma-unlock/INFORME.md` y `current-integration/INFORME.md`.
- `analysis-lobby-data/agent-skin-ownership-unlock/INFORME.md` y `current-integration/INFORME.md`.
- `analysis-lobby-data/agent-profile-integration/INFORME.md`.
- `analysis-match-start/agent-bots/matchmaking/hero-selection-flow/INFORME.md`.
- Catálogo real ya extraído en `analysis-lobby-data/agent-unlocked-catalog/`.

## 2. Identificación de los widgets

Se extrajeron del PAK instalado `DraftMenu` y `DraftSkinSelectWidget`, verificando índice y directorio SHA-1 del PAK (`pak-extract.tsv`).

| Archivo | Bytes | SHA-256 |
|---|---:|---|
| `assets/DraftMenu.uasset` | 203886 | `366cbe18a1a914e170858164e064693e13dc086f8df51940a8dbc6039208bfbc` |
| `assets/DraftMenu.uexp` | 623159 | `024ac7bdb767774d703a9c884be161d9a64e45d055a5ebc2519a5c07898a26a9` |
| `assets/DraftSkinSelectWidget.uasset` | 7165 | `e14e605822bedaa2156f16c809a823f62e6965fdc2ba9998d35d669054102759` |
| `assets/DraftSkinSelectWidget.uexp` | 4677 | `63668cd5918904ec475481e94aa063005ed4dca232c508a9b039ae546ee3274f` |

Hallazgos UMG:

- `DraftMenu` usa `OPBattleDraftMenuComponent` (`inspect/DraftMenu/imports.tsv:39`).
- Contiene `Bind_View_SkinSelector`, `Bind_SpellList`, `Bind_Spell_01/02`, eventos de fase y `DraftSkinSelectWidget_C` (`inspect/DraftMenu/exports.tsv`, `names.tsv`).
- `DraftSkinSelectWidget_C` deriva de `OPDraftSkinSelectWidget` (`inspect/DraftSkinSelectWidget/imports.tsv:21`).
- Su contenedor de tarjetas es `Bind_HB_SkinList` (`inspect/DraftSkinSelectWidget/exports.tsv:4`). La población relevante está en código nativo.

## 3. Cadena demostrada de SelectedHeroID al selector de skins

Campos ya identificados en `OP_PlayerState`:

```text
SelectedHeroID       PS+0x5cc
SelectedHeroSkinID   PS+0x5d4
bIsHeroLockIn        PS+0x5dc
```

La ruta concreta del selector es:

```text
0x14188fa40
  -> 0x14178f2a0(PlayerState)       ; getter del HeroID seleccionado
  -> 0x1418995e0(selector, HeroID)
       selector+0x2b8 = HeroID
       -> 0x1418745e0(selector)     ; reconstruye catálogo/tarjetas
```

Evidencia:

- `decompiled-skin-setter-callers/14188fa40.c:148-161`: en la ruta válida obtiene `*func_0x00014178f2a0(lVar12)` y lo pasa a `FUN_1418995e0`.
- `decompiled-skin-populator-callers/1418995e0.c:10-17`: escribe el argumento en `+0x2b8`, llama al poblador y usa el primer ID si el array final tiene entradas.
- `decompiled-hero-callbacks/1418745e0.c:47-63`: el poblador pasa `*(param_1+0x2b8)` tanto a `0x14153c120` como al getter de skin predeterminada `0x14152fe20`.
- `decompiled-hero-callbacks/14178f2c0.c`: si `SelectedHeroSkinID` es cero calcula la skin predeterminada desde `PS+0x5cc`; no la inventa.
- `decompiled-hero-callbacks/14178db30.c`: convierte el HeroID desde `PS+0x5cc` mediante `0x141532780`.

`selected-hero-reads.tsv` no encontró lecturas directas `[reg+0x5cc]` en el rango draft examinado; los accesos se hacen mediante getters. Esto no debilita la cadena anterior, donde el getter y el setter están unidos por una llamada directa.

## 4. Catálogo para HeroID0 y skin base

### 4.1 Lookup

`0x14153c120`, registrado previamente como `GetSkinIDsFromHeroGroupID`, hace:

1. Obtiene `SkinClientData` y su mapa `+0x2f0`.
2. Llama `0x1415329b0(mapa, out, HeroID)`.
3. Si encuentra la clave, copia su array; si no, deja puntero 0/count 0.

Véase `decompiled-skin-catalog/14153c120.c:17-68`. El lookup compara la clave completa de 64 bits en `decompiled-skin-populator-callers/1415329b0.c:14-43`.

`0x14152fe20` consulta exactamente la misma clave. Devuelve el primer elemento sólo si existe y el count es positivo; en cualquier otro caso devuelve 0 (`decompiled-skin-catalog/14152fe20.c:15-55`).

El catálogo instalado no contiene `HeroGroupID=0`: las 441 filas exportadas están en `analysis-lobby-data/agent-unlocked-catalog/all-skins.tsv`; los 41 héroes válidos son 1001–1007, 1009–1038 y 1040–1043. Por tanto, para el ID 0 no hay mapping real que el lookup pueda devolver.

### 4.2 No hay tarjeta base garantizada

El orden de `0x1418745e0` es:

```text
array_inicial = GetSkinIDsFromHeroGroupID(HeroID)  // 0x14153c120
selector+0x2c0/+0x2c8 = array_inicial
0x14189ab90(selector, &array)                     // filtra y reemplaza el array
default = primer ID del mapping inicial, o 0       // 0x14152fe20
para cada ID del array final:
    if IsSkinDisabled(ID): continuar
    crear tarjeta
    calcular posesión/bloqueo
    AddChild
```

`0x14189ab90` realiza dos descartes antes del bucle principal:

- busca cada SkinID en `DataManager+0xcf8` (`HeroSkinDataMap`) y sólo conserva filas encontradas (`decompiled-skin-populator-callers/14189ab90.c:31-58`);
- reconstruye el array únicamente con entradas cuyo `IsSkinDisabled` sea falso (`:60-84`).

Después, `0x1418745e0` repite el chequeo `IsSkinDisabled` en `:69-76`. En consecuencia:

- array inicial 0 -> default 0 -> cero tarjetas;
- array inicial positivo pero sin filas `HeroSkinData` -> array final 0;
- filas existentes pero todas disabled -> array final 0;
- una base disabled o sin fila no es reinsertada por una ruta especial.

Los offsets distinguen las etapas:

```text
selector+0x2b8          HeroID usado por el selector
selector+0x2c0/+0x2c8   array de SkinIDs y count
selector+0x2f8/+0x300   tarjetas creadas y count
selector+0x2b0          contenedor limpiado/al que se añaden tarjetas
```

## 5. HasSkin e inventario: efecto real

`HasSkin` original (`analysis-lobby-data/agent-skin-ownership-unlock/decompiled-core/1414eccc0.c`) exige:

- `IsSkinDisabled==0`;
- `param_2==1`;
- un SkinID exacto en `InventoryClientData+0x50`, count `+0x58`, stride `0x10`.

El cambio ya presente en `87f4…` es:

```text
VA   0x1414eccee
Raw  0x14ec2ee
75 60 -> 90 90
```

Elimina el retorno false por `ProductDisabled`; conserva `param_2==1` y la presencia del ID. No añade SkinIDs al inventario ni modifica el catálogo del héroe (`analysis-lobby-data/agent-skin-ownership-unlock/current-integration/INFORME.md`).

En el poblador (`decompiled-hero-callbacks/1418745e0.c:105-136`):

- la skin predeterminada toma la ruta poseída;
- para otra tarjeta se llama `HasSkin`;
- el resultado se guarda como estado de la tarjeta y configura sus controles;
- la tarjeta ya fue creada y después se añade al panel (`:188-206`).

Las flechas `0x14188ad20` y `0x14188ae40` sí consultan `HasSkin` para saltar entradas no poseídas (`decompiled-skin-entrypoints/`). No son el constructor de la lista. `0x1418946e0` emite el SkinID mediante `0x141ae1520` y notifica el delegado (`decompiled-hero-callbacks/1418946e0.c`).

## 6. Karma: población independiente de HeroID

### 6.1 Constructor

`0x141877a80` (`analysis-lobby-data/agent-karma-unlock/decompiled-draft-lock/141877a80.c`):

1. Limpia el contenedor (`:56`).
2. Obtiene PC local y `PlayerState`, validando clases y objetos (`:59-100`).
3. Obtiene `SpellDataMap` mediante `0x1414a9f70` (`:103-107`).
4. Recorre sus filas y crea/configura el icono (`:110-203`).
5. Evalúa posición y nivel para **bloquear** el icono (`:151-165,204-212`).
6. Añade el icono al contenedor (`:269-272`).

No hay lectura de `PS+0x5cc`, `PS+0x5d4` ni `selector+0x2b8`. La posición se lee de `PS+0x5ed`; el nivel propio se obtiene mediante `0x14153d070 -> 0x140b1c200`, campo `+0x80`.

Las 15 filas reales tienen `SpellID==SkillID`, `CommunityLv` 1–10 y `Positions=[]`. Los IDs y niveles exactos están en `analysis-lobby-data/agent-karma-unlock/INFORME.md:61-83` y `karma-catalog.json`. Con `Positions=[]` no hay bloqueo de posición para esas filas.

El salto de nivel integrado en `0x141877eda` lleva a `0x141877ee4`, después de crear el icono. Por eso LV0 puede cambiar cuántos iconos están bloqueados, pero no convertir un mapa de 15 filas en cero iconos cuando se alcanza el bucle.

### 6.2 Callers

- `0x14188fe40`, case `0x3c`/RoundStatus 60, llama `0x141877a80(param_1[0x92])` cuando `0x141a66420==0` (`decompiled-draft-ui/14188fe40.c:353-393`).
- `0x1418f1df0`, durante inicialización del widget, lo llama si el widget y su contenedor son válidos (`decompiled-draft-ui/1418f1df0.c:108-133`).

Los callers tienen otras guardas de fase/widget/clase, pero ninguna compara HeroID antes de estas llamadas. Así, el héroe cero no explica directamente el vacío Karma; deben medirse llamada, PC/PS y mapa.

El perfil mínimo omite `community_level` y deja LV0 según el análisis de perfil. Eso no basta para explicar iconos ausentes con el salto de draft presente.

### 6.3 Selección es otra etapa

Los cambios ya integrados son:

| Flujo | VA | Raw | Bytes actuales |
|---|---:|---:|---|
| PC159, nivel tras validar SpellID | `0x1417722c0` | `0x17718c0` | `90 90` |
| Draft, nivel | `0x141877eda` | `0x18774da` | `EB 08` |
| Colección, nivel | `0x1419968fc` | `0x1995efc` | `EB 08` |

PC159 conserva SpellID real, espectador y demás guards. PS79/PS80 actualizan slots; eso no es población ni posesión por héroe. Si aparecen 15 iconos pero falla la selección, el siguiente frente es PC159/PS79/PS80, no el constructor.

## 7. Verificación std sobre los EXE y modelo de las ramas

Se creó una sonda Rust `std` temporal en `server/target/agent-custom-draft-cosmetics/main.rs`. Leyó ambos PE, resolvió VA -> RVA -> offset de archivo mediante cabeceras PE32+ y comprobó los cuatro sitios. Después ejecutó assertions sobre las ramas decompiladas.

Comando real:

```bash
rustfmt --edition 2024 server/target/agent-custom-draft-cosmetics/main.rs
rustc --edition 2024 server/target/agent-custom-draft-cosmetics/main.rs \
  -o server/target/agent-custom-draft-cosmetics/probe.exe
server/target/agent-custom-draft-cosmetics/probe.exe \
  client-patched/ParagonClient-Win64-Shipping.exe \
  E:/SteamLibrary/steamapps/common/Overprime/Overprime/Binaries/Win64/ParagonClient-Win64-Shipping.exe
```

Resultado completo: `std-validation.txt`. Resumen literal:

```text
PASS HasSkin_ProductDisabled  bytes=[90, 90]       (ambos EXE)
PASS Karma_PC159_level        bytes=[90, 90]       (ambos EXE)
PASS Karma_draft_level        bytes=[EB, 08]       (ambos EXE)
PASS Karma_collection_level   bytes=[EB, 08]       (ambos EXE)
MODEL PASS HeroGroupID=0 absent: catalog=0 default=0 cards=0
MODEL PASS HasSkin=false keeps non-default card 1002004: catalog=3 cards=3
MODEL PASS valid hero with every skin disabled: catalog=3 cards=0
MODEL PASS valid hero with no HeroSkinData rows: catalog=3 cards=0; no base inserted
MODEL PASS Karma PS valid + 15 rows/Positions=[] + level bypass at LV0: icons=15 locked=0
MODEL PASS Karma same rows without level bypass at LV0: icons=15 locked=15
MODEL PASS Karma controls: invalid_PC/PS=0 icons; empty_SpellDataMap=0 icons
MODEL PASS Karma position mismatch locks an already-created icon: icons=1 locked=1
CUSTOM_DRAFT_COSMETICS_STD_PROBE=PASS
```

El modelo no sustituye una prueba runtime: valida que la interpretación de las ramas usada en este informe es coherente y que los bytes heredados están en el archivo recibido por el usuario.

## 8. Prueba discriminante cuando funcione el grid

Usar el mismo `87f4…`; si cambia el binario, hay que revalidar hash, direcciones y bytes antes de interpretar resultados. Elegir manualmente un héroe real en Custom y registrar en una misma muestra:

```text
HeroID del getter 0x14178f2a0
PS+0x5cc / PS+0x5d4 / PS+0x5dc
PC local y PlayerState válidos
RoundStatus/fase y timer
count inicial devuelto por 0x14153c120
count tras 0x14189ab90 y count de tarjetas selector+0x300
entrada a 0x141877a80 y count devuelto por 0x1414a9f70
número de iconos Karma y cuántos están bloqueados
```

Interpretación:

1. **Aparecen skins y 15 Karma:** el vacío cosmético pertenecía al estado previo; no cambiar cosméticos.
2. **Aparecen tarjetas pero bloqueadas:** seguir inventario/`HasSkin`, conservando población. Comprobar IDs exactos realmente recibidos y `param_2==1`.
3. **HeroID válido y skins vacías:**
   - count inicial 0: investigar HeroID/mapping de `SkinClientData`;
   - inicial positivo pero count posterior 0 por falta de `HeroSkinData`: investigar `DataManager+0xcf8`;
   - filas presentes y todas descartadas por `IsSkinDisabled`: investigar la candidata condicional de la sección 9;
   - array final positivo pero tarjetas 0: medir la segunda llamada `IsSkinDisabled`, `CreateWidget`, clases y `AddChild`.
4. **Karma vacío con héroe y PS válidos:** medir si se llamó `0x141877a80` desde cada caller, qué guard temprano salió, validez del contenedor y count de `SpellDataMap`. No tocar nivel/PC159 para resolver población.
5. **Karma muestra 15 pero están bloqueados:** comprobar bytes efectivos, posición y ruta especial del builder; las filas actuales no tienen restricción de posición.
6. **Karma muestra 15 pero no admite selección:** investigar PC159 y PS79/PS80 por separado.

Timer 0 y bots `None` permanecen en el frente de grid/draft; no se atribuyen a skins o Karma.

## 9. Candidato condicional y límites

**Candidato de investigación, no parche:** si con héroe real el catálogo inicial es positivo, las filas `HeroSkinData` existen y `IsSkinDisabled` descarta todas las entradas, examinar los dos descartes de `0x14189ab90`/`0x1418745e0` y el estado consultado por `0x14153fe20`. Cualquier cambio debe conservar HeroGroupID, IDs reales, creación de widgets y ownership. No se calcularon offsets de modificación ni bytes en esta tarea.

Queda sin determinar runtime:

- qué valores tenían `SelectedHeroID`, `SkinClientData`, `HeroSkinDataMap` y `SpellDataMap` durante la pantalla vacía;
- si `0x1418995e0` y `0x141877a80` fueron llamados en esa sesión;
- si el héroe válido mostrará tarjetas y 15 iconos después de arreglar el grid;
- selección real de skin/Karma y replicación posterior;
- timer 0 y bots `None`, asignados al otro frente.

Los callers adicionales `0x14189a67c` y `0x14189a728` de `0x1418995e0` aparecieron en referencias, pero no tienen función creada en OverprimeParallel ni OverprimeScan. `DecompileAtAddresses` devolvió `function_not_found`; no se crearon funciones ni se usó esa pasada como evidencia. La ruta principal `0x14188fa40 -> getter -> setter` sí quedó decompilada y basta para la conclusión de HeroID.

## 10. Archivos y comandos de investigación

Todo el material generado es **Investigación**:

- `INFORME.md`: este informe.
- `assets/`, `inspect/`, `pak-extract.tsv`: assets extraídos e inventario UMG.
- `decompiled-draft-ui/`, `decompiled-skin-selector/`, `decompiled-skin-entrypoints/`, `decompiled-hero-callbacks/`: widgets, fases, getters, flechas y selección.
- `decompiled-skin-catalog/`: lookup, default y `SkinClientData` (`summary.tsv`: 3/3 `ok`).
- `decompiled-skin-populator-callers/`: setter, prefiltrado, lookup interno e `IsSkinDisabled` (`summary.tsv`: 4/4 `ok`).
- `decompiled-skin-setter-callers/`: `0x14188fa40` `ok`; los otros dos `function_not_found`.
- `decompiled-skin-setter-callers-scan/`: confirmación de los dos `function_not_found` en Scan.
- `selected-hero-reads.tsv`, `selected-hero-getter-callers.tsv`, `draft-method-refs.tsv`, `draft-skin-callers.tsv`, `draft-skin-function-ranges.tsv`, `draft-skin-property-pointers.tsv`, `skin-selection-reflection-refs.tsv`, `skin-list-population-callers.tsv`, `skin-populator-setter-callers.tsv`: referencias y offsets.
- `RosterOffsetReads.java`: sonda de lectura de offsets para Ghidra.
- `ghidra-*.log`: comandos y resultados de las pasadas headless.
- `std-validation.txt`: salida íntegra de la verificación std.

Patrón de las pasadas Ghidra, sin análisis ni escritura del proyecto:

```bash
JAVA_HOME='C:\Users\Pablo\Downloads\TestSITEFINITY\tools\jdk-25.0.5.1+2' \
  C:/Users/Pablo/ghidra_12.2_PUBLIC/support/analyzeHeadless.bat \
  C:/Users/Pablo/overprime-revival/ghidra/parallel-project OverprimeParallel \
  -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly \
  -scriptPath C:/Users/Pablo/overprime-revival/ghidra/scripts \
  -postScript DecompileAtAddresses <directorio-de-salida> <VA...>
```

Resultados recientes comprobados:

- catálogo `14153c120 14152fe20 14153bcd0`: 3/3 `ok`;
- poblador `1418995e0 14189ab90 1415329b0 14153fe20`: 4/4 `ok`;
- `RosterReferences 1418995e0`: tres callsites, incluido `0x14188fd3c` dentro de `0x14188fa40`;
- `0x14188fa40`: `ok`; dos callers adicionales no definidos, tal como se documenta arriba.

La extracción de assets usó `RosterPakExtract` sobre `pakchunk0-WindowsClient.pak` y `RosterAssetInspect` para cada par `.uasset/.uexp`; los argumentos completos y resultados están en `ghidra-assets.log:41-48`.

## 11. Limpieza e incidencias

- Se eliminó completo `server/target/agent-custom-draft-cosmetics`, incluidos fuente y `probe.exe`; `test ! -e` y una comprobación de ruta confirmaron su ausencia.
- No quedan procesos propios de sonda ni tareas de investigación que conservar.
- Una pasada antigua con `DecompilePeFunctionsAt` activó análisis de switch durante más de seis minutos sin producir C y fue detenida; las lecturas posteriores usaron `DecompileAtAddresses` sobre funciones existentes.
- Hubo locks temporales de proyectos Ghidra; no se borraron locks ni se tocaron procesos ajenos.
- El directorio no es un repositorio Git, por lo que `git status` devolvió `fatal: not a git repository`; el alcance y la limpieza se comprobaron por rutas.

## Handoff

El siguiente agente debe esperar a que el grid permita elegir un héroe real y ejecutar la matriz de la sección 8. La decisión clave es medir **count inicial -> count tras HeroSkinData/IsSkinDisabled -> tarjetas**, y por separado **llamada Karma -> PC/PS -> SpellDataMap -> iconos**. Con los datos actuales no está justificado ningún byte nuevo de Karma ni otro cambio de `HasSkin`.
