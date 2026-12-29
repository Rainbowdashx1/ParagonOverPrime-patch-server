# Draft Custom standalone: grid vacío, `UpdateHeroList`, bots `None` y llegada a `Activated90`

**Investigación. Sin implementación, despliegue ni validación visual propia.** El alcance es el draft standalone de `LV_Agolith_P` iniciado desde Custom. No se modificaron producción, `patch_client.rs`, plantillas, estado, cliente activo, servidor ni documentación compartida; no se ejecutó Paragon/UI, no se reiniciaron servicios y no se descargó contenido. La pantalla posterior de aspecto/Karma pertenece a otra tarea.

## Resultado

1. El grid es `/Game/UI/Battle/DraftMenu/DraftMenu` → `DraftHexLister`/`DraftHexLister_Invert` → `OPBattleDraftMenuHeroListComponent`. Cada lister contiene 21 `DraftHexIcon`: 42 marcos estáticos para las 41 filas reales de `DT_HeroList`. La población es nativa mediante `OPBattleDraftMenuComponent.UpdateHeroList`; no es una lista que Rust deba rellenar mediante RPC.
2. El primer descarte que puede dejar cero candidatos está en `0x14189ccdb`: después de llamar directamente a `IsHeroDisabled`, un `JNZ` sale del procesamiento del héroe antes de añadirlo a la lista principal. Es un callsite propio del draft. El NOP de Collection y el parche de `HasHero` no lo modifican.
3. Candidato binario aislado para ese único filtro: **VA `0x14189ccdb`, RVA `0x189ccdb`, raw `0x189c2db`, `0f 85 96 00 00 00 -> 90 90 90 90 90 90`**. Original y cliente actual tienen una ventana de 64 bytes idéntica alrededor del callsite. El rango no solapa Collection, AddBot availability/defaults, `HasHero` ni `.oplog`. No se generó un EXE candidato.
4. El gamestart contiene nueve `BotHeroId` válidos. El creador Custom vuelve a validar cada ID mediante `IsHeroActivated` en `0x141616870`; si la validación devuelve false, sustituye el `FName` por cero antes de crear AI/PlayerState. `SetSelectedHero` retorna sin escribir héroe/lock ni emitir el delegate cuando recibe cero. Esta es una puerta separada del grid humano y explica la ruta estática a bots `None` pese a requests válidos.
5. La captura no está detenida en `Picking50`: llega a 70, 80 y 90 con el humano todavía en `hero_name="None"`. El timeout de 50 intenta auto-selección para Owners del tipo `AOP_PlayerController`; los `AOPPlayerAIController` de bots no entran en esa rama. Después el temporizador cambia de fase aunque no exista una selección humana útil.
6. La visibilidad normal de JoinBattle exige `RoundStatus==90` **y** `IsHeroLockIn`, además de casts válidos. El asset sólo demuestra esa evaluación en `Construct -> Delay(0.2)`; `OnRoundStateChanged_BPNE` no tiene caso 90 ni refresca el handle. Con la V actual falta lock humano. La contribución independiente del refresco sólo podrá medirse después de conseguir selección/lock.
7. El candidato de seis NOP trata únicamente el primer fallo. No concede activación a los bots, no inventa auto-selección, no rellena `None`, no fuerza lock y no modifica temporizadores o JoinBattle.

## 1. Base, captura y V

### Binarios

```text
PE original Ghidra / .exe.original
SHA-256 6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4
Tamaño   107000712 bytes
ImageBase 0x140000000

Cliente actual Steam y copia custom-bot-defaults
SHA-256 87f4b44d58381713a27f6f6ddaaaa634ed463cdb4ca4667a39bf4548a46e42d3
Tamaño   107014536 bytes
ImageBase 0x140000000

Servidor desplegado con latch, contexto de la captura
SHA-256 7b3166da5b820ea4c0b901294c8b3817ff1968b05a08446541b4d4b4bb6d2b3c
```

Las rutas comprobadas fueron:

- `E:/SteamLibrary/steamapps/common/Overprime/Overprime/Binaries/Win64/ParagonClient-Win64-Shipping.exe.original`;
- `E:/SteamLibrary/steamapps/common/Overprime/Overprime/Binaries/Win64/ParagonClient-Win64-Shipping.exe`;
- `server/target/agent-custom-addbot-defaults/ParagonClient-Win64-Shipping-custom-bot-defaults.exe`.

### Captura

`captures/front/1798490378597-2-127.0.0.1_57740-packets.jsonl`

SHA-256 `06b44b597c787cd0ea1d6ce071cffd2c9d24037f9125caed0324d545f6efb31d`.

Hay un único `custom_ls_gamestart` y un único `custom_ls_gameStart_Not` (`UseDediServer:false`). Después:

```text
línea 57  ls_add
línea 59  ls_update_state state=10
línea 60  ls_update_state state=20
línea 61  ff_round_state humano hero_name="None"
línea 62  state=25
línea 63  state=50
línea 65  state=70
línea 66  state=80
línea 67  state=90
línea 68  ff_round_state humano hero_name="None"
```

La V del usuario describe “Selección de héroe”, temporizador, humano y bots con carriles, marcos sin héroes y “Todo listo” deshabilitado. Al expirar, el draft continúa visible y los bots muestran `None`. La captura y la V obligan a separar población, selección/lock y salida visual; no respaldan un diagnóstico de ronda congelada en 50.

`ff_round_state` sólo incluye al humano. No se usa como si serializara el `SelectedHeroID` autoritativo de los bots.

## 2. Asset y cadena nativa del grid

### Widgets

- Asset principal conservado previamente: `analysis-match-start/agent-bots/matchmaking/round-handler/DraftMenu.uasset/.uexp`.
- `Bind_Panel_HeroList_Left`: `DraftHexLister_C`.
- `Bind_Panel_HeroList_Right`: `DraftHexLister_Invert_C`.
- Ambos derivan de `OPBattleDraftMenuHeroListComponent`.
- `Bind_View_HeroSelection` es un `CanvasPanel`; `DraftHeroRotatorWidget` no es el grid investigado.
- Cada lister exporta 21 instancias `DraftHexIcon` (`inspect-lister/exports.tsv` e `inspect-invert/exports.tsv` durante el análisis).
- `DraftHexIcon_C` deriva de `OPHeroHexagonButton`, usa `EHeroIconType::EHIT_PortraitDraftHeroSlot` y tiene handlers `OnChangeState_Normal`, `CantPick`, `Selected_*`, `Banned`, `ServerBanned` y `Empty`.

El orden del enum recuperado de `analysis-quick/game-strings.tsv` es:

```text
0 Normal
1 Selected_Me
2 Selected_Ally
3 Selected_Enemy
4 CantPick
5 BanPick_Me
6 BanPick_Ally
7 Banned
8 ServerBanned
9 Empty
```

### `UpdateHeroList`

`DraftMenu` importa `UpdateHeroList` desde `OPBattleDraftMenuComponent` y lo llama en logical 7834. La cadena nativa es:

```text
0x144ce8840  entrada de registro: nombre 0x144ce4ab8 "UpdateHeroList"
0x141b01170  thunk
0x141b01185  JMP 0x14189c8d0
0x14189c8d0..0x14189d77b  cuerpo completo, decompilación ok
```

El cuerpo valida GameState, PlayerController y PlayerState; copia `ServerBannedHeroList` mediante `0x1416747a0(GameState+0x280,...)`; después recorre el catálogo local `HeroClientData+0x28`. `hero_info` alimenta `InventoryClientData`, no ese mapa de clases.

`DT_HeroList` tiene 41 filas, todas `bEnabled=1` y `bDisableOnDraftMenu=0` (`analysis-lobby-data/agent-hero-catalog/hero-list/rows.tsv`). Esos flags no explican el cero actual. Las referencias encontradas a `DraftHeroListTable` y `bDisableOnDraftMenu` son descriptores de reflexión (`0x144d91ca8`, `0x144d90f98`, `0x144d910b0`), no una lectura directa en el callsite del filtro.

## 3. Primer filtro que deja cero candidatos

Desensamblado original:

```asm
0x14189ccb3  CALL 0x1415c90b0             ; obtener HeroFName de la clase
0x14189ccb8  CMP qword ptr [RSP+0x40],0
0x14189ccbe  JZ   0x14189cd77             ; omitir FName cero
...
0x14189ccd4  CALL 0x1414ede60             ; IsHeroDisabled directo
0x14189ccd9  TEST AL,AL
0x14189ccdb  JNZ  0x14189cd77             ; descarte antes de append
...
0x14189cd1c  MOV qword ptr [RDX+RBX*8],RAX ; append a lista principal
...
0x14189cd2f  MOV R8B,1
0x14189cd37  CALL 0x1414ec750             ; HasHero(includeRotation=true)
0x14189cd3c  TEST AL,AL
0x14189cd3e  JNZ  0x14189cd70
0x14189cd6c  ...                            ; append a lista secundaria si no poseído
```

`ProductClientData` está en `OP_GameInstance+0x2f8`, mapa base `+0x28`; una clave ausente produce disabled. `hero_info` no es writer de activación de ese mapa. Por ello el parche de posesión basado en inventario no repara esta llamada directa.

`HasHero` sí quedó identificado: canoniza el HeroID, consulta su propia puerta disabled, recorre tripletes de `InventoryClientData+0x40/+0x48` y opcionalmente la rotación `+0x150/+0x158`. El cliente actual cambia su `JZ` por `JMP` en `0x1414ec7a4`, conservando la búsqueda de inventario/rotación. Esto afecta la lista secundaria y el estado `CantPick`, pero el primer `JNZ` del draft ya ha descartado al candidato antes de llegar a `HasHero`.

Después del primer bucle, `UpdateHeroList` conserva bans, selecciones de jugadores, equipo/modo y posesión como clasificación de estados. Por cada candidato con índice válido obtiene un icono del array del componente y llama:

```text
0x141896380(icon, HeroFName)
0x1418967f0(icon, estado)
```

El desensamblado del primer setter muestra `MOV RBX,RDX` en `0x141896391` y `MOV [RDI+0x288],RBX` en `0x1418963c3`: publica el HeroFName en `icon+0x288` y continúa con las consultas nativas de datos. Los iconos sobrantes reciben estado 9 en `0x14189d717`. Con cero candidatos no se ejecuta esa publicación y los marcos quedan vacíos. El candidato no elimina estos estados posteriores.

## 4. Comparación con los parches existentes

| Consumidor | VA | Raw | Original | Actual/candidato | Alcance |
|---|---:|---:|---|---|---|
| Collection `FUN_14197f830` | `0x14197fb9b` | `0x197f19b` | `0f 85 8a 01 00 00` | seis NOP actuales | Descarte disabled al poblar Collection |
| AddBot availability | `0x14145ca01` | `0x145c001` | `74 40` | `90 90` actuales | Guard de disponibilidad del botón AddBot; siguen `48 63 5f 08` intactos |
| `HasHero` | `0x1414ec7a4` | `0x14ebda4` | `74 0f` | `eb 0f` actual | Omite retorno false por disabled; conserva inventario/rotación |
| **Draft `UpdateHeroList`** | **`0x14189ccdb`** | **`0x189c2db`** | `0f 85 96 00 00 00` | **candidato seis NOP** | Omite sólo el descarte disabled antes del append |
| Creación de bots | `0x141616870` | no propuesto | validación presente | sin cambio propuesto | `IsHeroActivated`; puerta independiente |

El cave de defaults ocupa VA `0x1468d38f0`, raw `0x660bef0`, tamaño `0x110`; `.oplog` tiene RVA `0x68d3000`, raw `0x660b600`, `VirtualSize=0xa00`, `RawSize=0xa00`. El candidato ocupa raw `0x189c2db..0x189c2e1` en `.text` y no necesita cueva ni extensión de sección.

## 5. Ventana binaria y candidato mínimo

Una sonda Rust `std`, temporal y de sólo lectura, parseó DOS, PE32+, ImageBase y tabla de secciones. Calculó RVA/raw desde cada cabecera. `.text` tiene RVA `0x1000`, raw `0x600`; para esta región el mapping calculado es `raw=RVA-0xa00`.

Ventana completa `0x14189ccc4`, 64 bytes, **idéntica en original y actual**:

```text
48 8b cb e8 64 fa c3 ff 48 8b c8 48 8b 54 24 40
e8 87 11 c5 ff 84 c0 0f 85 96 00 00 00 49 63 de
44 8d 73 01 44 89 74 24 78 45 3b f4 7e 20 8b d3
48 8d 4c 24 70 e8 f2 66 f7 fe 44 8b 64 24 7c 44
```

Cambio propuesto, todavía no aplicado:

```text
VA  0x14189ccdb
RVA 0x189ccdb
Raw 0x189c2db
0f 85 96 00 00 00 -> 90 90 90 90 90 90
```

Se conservan CALL, `TEST AL,AL`, el append, `HasHero`, bans, roles, estados de selección y asignación de iconos. El salto descartado es el único cambio de control; el primer salto condicional posterior depende del `CMP` en `0x14189cced`, que reemplaza los flags antes de `JLE`, por lo que no queda ningún consumidor de los flags del `TEST` omitido.

Resultado literal de la sonda:

```text
PASS update full window is byte-identical in original/current
PASS bot activation guard and full wrapper are byte-identical in original/current
PASS existing collection/HasHero patches confirmed
PASS candidate disjoint from collection
PASS candidate disjoint from AddBot availability
PASS candidate disjoint from HasHero
PASS candidate disjoint from AddBot defaults cave
ALL_PE_WINDOW_CHECKS_PASSED
```

Esto es validación estática del destino. No hay hash de un nuevo cliente porque deliberadamente no se generó ninguno.

## 6. Bots con IDs válidos que terminan en `None`

### Entrada real

Las líneas 52 y 55 de la captura conservan en `gameWaitRoom`:

```text
Team1 bots: 1002/pos2, 1010/pos3, 1006/pos5, 1005/pos4
Team2 bots: 1010/pos1, 1019/pos4, 1006/pos2, 1002/pos4, 1009/pos4
Humano: BotHeroId=0, IsBot=false
```

Por tanto los requests de esta sesión no son el caso histórico `bot_hero_id:0` corregido por AddBot defaults.

### Puerta de activación antes del PlayerState

`0x14145da20` llama al wrapper `0x141616870` para Team1 y Team2 (callsites `0x14145ec01` y `0x14145ed55`). El desensamblado del wrapper cierra la puerta:

```asm
0x1416168ec  CALL 0x1414dc730
0x1416168f4  MOV RDX,qword ptr [RBP-0x38] ; HeroFName
0x1416168f8  CALL 0x1414edd90             ; IsHeroActivated
0x1416168fd  TEST AL,AL
0x1416168ff  JNZ  0x14161690c
0x141616901  MOV qword ptr [RBP-0x38],RBX ; RBX=0
0x141616905  MOV RAX,RBX
0x141616908  MOV qword ptr [RBP-0x38],RBX ; HeroFName=0
...
0x1416169c3  MOV R8,qword ptr [RBP-0x38]
0x1416169cd  CALL 0x1416162f0             ; crear AI + PlayerState
```

En C, la misma secuencia es:

```c
catalog = func_0x0001414dc730(param_1);
activated = FUN_1414edd90(catalog, hero_fname); // IsHeroActivated
if (activated == 0) {
    hero_fname = 0;
}
FUN_1416162f0(..., hero_fname, lane, ...);
```

`FUN_1414edd90` exige el producto de héroe y activación mediante `0x14153f270` y `0x14153ed20`. No es `HasHero`, no consulta el inventario de `hero_info` como sustituto y no es alcanzada por los seis NOP propuestos para el grid. La sonda PE comprobó que los 16 bytes del guard (`VA 0x1416168f8`, RVA `0x16168f8`, raw `0x1615ef8`) y el wrapper completo `0x141616870..0x141616a14` son idénticos en original y cliente actual.

El creador `0x1416162f0` sí asigna AIController, PlayerState, equipo y carriles. Después ejecuta `FUN_1417aa070(PS,HeroFName,true,0)`. Ese setter empieza con `if (param_2 != 0)`; con cero retorna sin `SetSelectedHero_S2AC`, sin escritura de `SelectedHeroID`/`bIsHeroLockIn` y sin el delegate posterior. Así pueden coexistir bots con equipo/carril y nombre de héroe `None`.

Las referencias de `UOPDraftUserSlotBaseWidget` completan la relación visual:

- `0x1418800ba` carga `&UOPDraftUserSlotBaseWidget::OnPlayerSelectHero` (`0x144bd4fa0`) y la rama asociada usa el manager en `+0x270`, delegate `+0x170`;
- `0x141880157` carga `OnPlayerSelectHeroSkin` (`0x144bd5000`) y usa delegate `+0x180`;
- `0x141884dfb/0x141884edb` vuelven a referenciar ambos nombres y esos mismos offsets durante otra fase de gestión de bindings;
- el receptor de selección `0x1417aa360` escribe `PS+0x5cc`, `PS+0x5dc`, calcula la skin si hay lock y emite por `manager+0x170` en `0x140be68a0`.

Por tanto, el texto `None` no necesita ser escrito como una cadena por Rust: si el HeroFName llegó a cero, el setter sale antes del evento que actualizaría el slot. No se atribuye un comportamiento adicional a los cuerpos Blueprint de esos callbacks.

El límite de evidencia es preciso: la captura frontal no abre los PlayerState y no contiene una lectura runtime de `PS+0x5cc/+0x5dc`. La cadena anterior es el primer punto de pérdida nativo localizado y concuerda con la V; la inspección runtime de esos campos sigue pendiente. No se afirma que todos los bots tengan lock sólo porque aparezcan en `SyncDraftState`.

### Timeout y Activated90

En la expiración de Picking, `0x141668e7b` llama a `0x141676820`. Para Custom, la rama recorre PlayerArray, exige PS válido, sin lock, no espectador y Owner del tipo identificado por `0x141adcbd0` (`AOP_PlayerController`). Obtiene selección previa/recomendada y solicita `SelectHero(...,true)`. Los bots creados con `AOPPlayerAIController` no pasan ese filtro de Owner.

Después la misma función fija `SelectSkin70` y consulta countdown en `0x141674550`. El cuerpo del timer `0x1416689f0` dirige 70→80 y 80/85→90; `0x1416883e0(false)` fija 90 antes de llamar a `0x1416161b0` para el alta colectiva de AI. Por tanto:

- estado 90 no prueba HeroID, lock, skin o Pawn válido;
- el timeout no repara bots `None`;
- la V humana `None` demuestra que el auto-pick no produjo el resultado necesario en esta sesión, pero sin runtime no se elige entre candidato recomendado cero y rechazo posterior como subcausa;
- no corresponde avanzar timers ni copiar la selección de modos 8/9 a Custom.

## 7. JoinBattle y salida visual

El trabajo `draft-menu-graph` cerró:

```text
GameState válido
+ PlayerState válido
+ RoundHandler.RoundStatus == 90
+ PlayerState.IsHeroLockIn()
= button_joinbattlehandle Visible
```

En otro caso lo colapsa. La evaluación demostrada pertenece a `Construct -> Delay(0.2)`, no a un case 90 de `OnRoundStateChanged_BPNE`. El click normal, si el widget se invoca, sólo exige el cast de PC y llama `JoinBattle(false,false)`; el handler servidor vuelve a exigir lock y skin válida.

Con la captura actual, 90 está presente pero el humano sigue `None` y no hay evidencia de lock. Esto basta para no atribuir el estancamiento a un timer detenido. Quedan dos guardas visualmente indistinguibles en esa V: lock ausente y ausencia de reevaluación tras llegar a 90. La segunda sólo debe investigarse si, tras obtener selección/lock real, el handle sigue sin refrescarse.

## 8. Validación ejecutada

### Ghidra

Todas las pasadas nuevas usaron el proyecto `OverprimeQuick`, programa `ParagonClient-Win64-Shipping.exe`, con `-noanalysis -readOnly`; los cambios temporales de funciones se descartaron al cerrar.

El prefijo exacto representado por `analyzeHeadless ...` en los bloques siguientes es:

```bash
JAVA_HOME='C:\Program Files\Android\Android Studio\jbr' \
C:/Users/Pablo/ghidra_12.2_PUBLIC/support/analyzeHeadless \
C:/Users/Pablo/overprime-revival/ghidra/quick-project OverprimeQuick \
-process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly
```

Para `DisassembleExactRange`, `ScanAddressReferences` y `DecompilePeFunctionsAt` se añadió `-scriptPath C:/Users/Pablo/overprime-revival/ghidra/scripts`. Para `RosterPakExtract`/`RosterAssetInspect` se usó `-scriptPath C:/Users/Pablo/overprime-revival/analysis-match-start/agent-bots/matchmaking/bot-roster`.

```bash
analyzeHeadless ... -noanalysis -readOnly \
  -postScript DisassembleExactRange.java \
    .../native/update-body-disassembly.tsv 14189c8d0 14189d77b \
  -postScript DecompilePeFunctionsAt.java \
    .../decompiled-filter-leaves 1414ec750 1414ede60
```

Resultado: desensamblado completo y funciones `1414ec750-1414ec866`, `1414ede60-1414edea4`, estado `ok`.

```bash
analyzeHeadless ... -noanalysis -readOnly \
  -postScript DisassembleExactRange.java \
    .../native/slot-hero-delegate-disassembly.tsv 141880080 1418801cf \
  -postScript DisassembleExactRange.java \
    .../native/slot-delegate-cleanup-disassembly.tsv 141884d80 141884fba \
  -postScript DisassembleExactRange.java \
    .../native/bot-creator-wrapper-disassembly.tsv 141616870 141616a14
```

Resultado: código 0 y los tres rangos escritos; los cambios se descartaron por `-readOnly`.

Un lote previo que intentaba decompilar seis funciones, incluidos dos cuerpos grandes de slots, quedó más de 12 minutos sin escribir `summary.tsv` ni decompilados. Se canceló y se cerró selectivamente su Java hijo PID 12952; el escaneo de referencias ya completado se conservó. El reintento inicial devolvió `LockException` hasta eliminar ese proceso, y la sustitución anterior por rangos pequeños terminó correctamente. Este fallo no se usa como evidencia funcional.

Un segundo intento limitado a decompilar `0x141896380/0x1418967f0` tampoco escribió resultados tras más de seis minutos; se canceló y se cerró únicamente su Java hijo PID 6820. Se sustituyó por `DisassembleExactRange` sobre `141896380..14189665f` y `1418967f0..141896c2f`. El primer rango se escribió y demuestra `icon+0x288`; el segundo permaneció sin archivo después de cinco minutos y se canceló cerrando su Java hijo PID 3400. La conclusión de publicación usa la escritura desensamblada en `icon+0x288` y los nombres del asset, no un decompilado inexistente ni el segundo rango incompleto.

```bash
analyzeHeadless ... -noanalysis -readOnly \
  -postScript RosterPakExtract.java pakchunk0-WindowsClient.pak \
    .../assets/pak-icon-extract.tsv \
    3938840 .../DraftHexIcon.uasset \
    3938868 .../DraftHexIcon.uexp

analyzeHeadless ... -noanalysis -readOnly \
  -postScript RosterAssetInspect.java \
    .../DraftHexIcon.uasset .../DraftHexIcon.uexp .../inspect-icon
```

Resultado: PAK v11, índice primario y directorio SHA-1 válidos; paquete icono con header 67618, 546 nombres, 185 imports y 360 exports.

Hashes de assets extraídos en esta tarea:

| Asset | SHA-256 |
|---|---|
| `DraftHexLister.uasset` | `bb51348c187da34a06387c5d5577956645a9f20f5fd853f5ec738bf44f0de111` |
| `DraftHexLister.uexp` | `49f98fc835859fe5c51b980f5363efdc6b217d0e5adfbd637fc4475aae54addf` |
| `DraftHexLister_Invert.uasset` | `0cc340fcc2751df0c3132d5d17f0559cf58157bfe59d03662b3e93f5721c69dc` |
| `DraftHexLister_Invert.uexp` | `d4798ee15d64eb6de29794c75ddd7aed7c35dd53f1605446be94a7426bd51ad2` |
| `DraftHexIcon.uasset` | `29dc537f59d88562cca77b7b254472d6da08f04ae5705a3f6c43ea8047e4b9c6` |
| `DraftHexIcon.uexp` | `d831b2e7a10b937f182a935eb0c8207145fd26497e3555d4cd79da82e4d97ec2` |

### PE

```bash
rustc --edition=2021 pe_window_probe.rs -O -o pe_window_probe.exe
pe_window_probe.exe original.exe actual.exe > native/pe-window-validation.txt
```

Código 0 y `ALL_PE_WINDOW_CHECKS_PASSED`. La sonda no escribió los PE.

```bash
sha256sum ParagonClient-Win64-Shipping.exe.original \
          ParagonClient-Win64-Shipping.exe \
          ParagonClient-Win64-Shipping-custom-bot-defaults.exe
```

Produjo exactamente `6b1abb…`, `87f4b44d…`, `87f4b44d…`. No se ejecutaron builds Cargo porque no se cambió código del crate.

## 9. Archivos, límites y handoff

Entregable permanente: únicamente `analysis-match-start/agent-custom-draft-heroes/INFORME.md`.

Los auxiliares se crearon bajo `server/target/agent-custom-draft-heroes/` y fueron **eliminados todos al terminar**:

- `assets/`: `DraftHexLister{,_Invert}.{uasset,uexp}`, `DraftHexIcon.{uasset,uexp}`, `pak-extract.tsv`, `pak-icon-extract.tsv`;
- `inspect-lister/`, `inspect-invert/`: `metadata.tsv`, `names.tsv`, `imports.tsv`, `exports.tsv`;
- `inspect-icon/`: esos cuatro TSV y `Default__DraftHexIcon_C-properties.tsv`;
- `native/`: `class-and-field-references.tsv`, `update-hero-pointers.tsv`, `update-thunks.tsv`, `update-body-disassembly.tsv`, `draft-widget-and-field-refs.tsv`, `select-hero-name-refs.tsv`, `slot-hero-delegate-disassembly.tsv`, `slot-delegate-cleanup-disassembly.tsv`, `bot-creator-wrapper-disassembly.tsv`, `icon-set-hero-disassembly.tsv`, `pe-window-validation.txt`;
- `decompiled-discovery/`: `14067e5c0.c`, `14187a360.c`, `14187e7e8.c`, `14187efb0.c`, `summary.tsv`;
- `decompiled-update-wrappers/`: `141afb280.c`, `summary.tsv`;
- `decompiled-update-body/`: `14189c8d0.c`, `summary.tsv`;
- `decompiled-filter-leaves/`: `1414ec750.c`, `1414ede60.c`, `summary.tsv`;
- sonda `pe_window_probe.rs`, `pe_window_probe.exe`, `pe_window_probe.pdb`;
- directorios vacíos de los lotes cancelados `decompiled-selection-and-icons/` y `decompiled-icon-leaves/`.

`rm -rf -- server/target/agent-custom-draft-heroes && test ! -e ...` terminó con código 0. `TaskList` quedó con cero tareas y la consulta WMI no encontró procesos Java con `agent-custom-draft-heroes` en su línea de comandos. Ninguno de estos auxiliares estaba desplegado; las ventanas y resultados citados quedan incorporados en este informe.

Límites pendientes:

1. No hay V del candidato: deben comprobarse iconos reales, selección humana y “Todo listo” antes de evaluar JoinBattle.
2. No se midió `AL` en el callsite durante la sesión del usuario; la causa se apoya en el flujo estático, el estado conocido de ProductClientData y la correspondencia exacta con la V.
3. La activación de bots es una corrección futura separada. El candidato del grid no debe presentarse como reparación de bots/Pawn/IA.
4. Si humano y bots quedan lockeados pero el draft sigue visible en 90, investigar entonces el refresco de `button_joinbattlehandle` y los guards de skin/spawn.
5. Aspecto/Karma posterior queda fuera de este informe.

Prueba manual futura, después de una integración autorizada:

- **Fase 1, población:** una sesión nueva, Custom Agolith, un solo Start; comprobar que los marcos muestran héroes reales, seleccionar humano, confirmar respuesta de “Todo listo” y lock. Capturar frontal y conservar hash del nuevo cliente.
- **Fase 2, bots/salida:** comprobar `HeroName != None`, lock humano/bots, 70/80/90, refresco de JoinBattle, spawn y sólo después Pawn/IA. Si la lista funciona pero otro guard falla, documentarlo por separado en vez de atribuirlo al parche de población.
