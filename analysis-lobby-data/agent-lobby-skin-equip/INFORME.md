# Lobby: equipar Aspectos como predeterminados

**Fuente + artefacto final aislado. Sin despliegue ni validación visual.** Se añadió `--unlock-lobby-skin-equip` sobre la base exacta `d88b86a9…`. El candidato conserva los ocho bytes de Custom draft skins y añade un fallback condicional de HeroID para que el botón Equipment llegue al constructor nativo `lobby_inven_change_equip` cuando el preview tiene un héroe real pero `InventoryClientData+0x28` es cero.

## Resultado

1. Se identificó la tarjeta `Collection_Skins_Slot`, su clase nativa `OPLobbyCollection_Hero_Skin_Icon`, el preview y el delegate Equipment. El click de tarjeta cambia preview/pending SkinID; no es el constructor del request. Doble click tampoco constituye una llamada de red demostrada.
2. El botón Equipment usa `0x141937b6c -> thunk 0x141919020 -> 0x1419173a0 -> 0x1414f9260`. El constructor escribe `hero_id`, `equip_skin_id` y `pid` para `lobby_inven_change_equip`.
3. La ruta de preview admite pending HeroID cero usando el HeroID real del widget. El handler Equipment no tenía ese fallback: para una no base poseída puede pasar `HasSkin` y después salir por `0x1419174a2` al encontrar cero en la segunda lectura de `InventoryClientData+0x28`, sin emitir request.
4. Corrección: si pending HeroID es cero, usar `Collection_Hero+0x284`, publicarlo en el local y en `InventoryClientData+0x28`. Pending no cero conserva exactamente su valor; si ambos HeroIDs son cero sigue sin emitirse request.
5. No se modifican preview, SkinID, HasSkin/inventario, vendibilidad, delegates, constructor JSON ni validación servidor. No se simuló compra ni request de red.
6. Candidato final: `server/target/agent-lobby-skin-equip/ParagonClient-Win64-Shipping-lobby-skin-equip.exe`, SHA-256 **`131b0bd11a755248339c14ac31c2f80ef28679fb67d36293027d228cfc56972e`**. Contiene d88 y los nuevos 32 cambios; el orquestador puede instalar este final sin instalar d88 por separado.
7. Manifiesto: `server/target/agent-lobby-skin-equip/manifest.txt`.
8. Ghidra/PE/assets, diff completo, determinismo, no solapes, idempotencia, bases/flags, desensamblado final y modelos preview→equip pasaron. `cargo fmt`, test y build offline pasaron.

## 1. Alcance y estado activo

Archivos modificados/creados:

- **Fuente:** `server/src/bin/patch_client.rs`.
- **Candidato aislado:** `server/target/agent-lobby-skin-equip/ParagonClient-Win64-Shipping-lobby-skin-equip.exe`.
- **Manifiesto:** `server/target/agent-lobby-skin-equip/manifest.txt`.
- **Informe:** `analysis-lobby-data/agent-lobby-skin-equip/INFORME.md`.
- Investigación, sondas, assets, targets y Ghidra temporal bajo `server/target/agent-lobby-skin-equip/work/`; se eliminan al cerrar.

No se instaló ningún candidato, no se editó producción salvo `patch_client`, no se tocó rooms/Overprime/lobby/estado/docs compartidos, no se ejecutó UI, no se reiniciaron servicios y no hubo descargas. El juego estaba abierto; los binarios activos se leyeron sin escribirlos.

Hashes comprobados al inicio y al final:

```text
Steam activo          980f29f04224becb24c7903e7b3e179d97e8db75a5e48313bb6a6d018dac2caf
client-patched activo 980f29f04224becb24c7903e7b3e179d97e8db75a5e48313bb6a6d018dac2caf
base retenida d88     d88b86a9d6b7a4da9b668ab054b7bf2fa1fdebed2900d0cb2e854f1478721a10
virgin .exe.original 6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4
```

El candidato d88 y su manifiesto conservan sus hashes originales; no fueron alterados.

**V aceptada del usuario:** con 980f, Aurora lobby→Aspectos muestra seis tarjetas reales. Click cambia el preview de Helada a El corazón helado y el modelo, y aparece “Objeto en posesión”, pero no queda como Aspecto predeterminado. Doble click tampoco. Todas las capturas `front` carecen de `lobby_inven_change_equip`; por tanto, el handler servidor no es el primer fallo observado.

## 2. Asset y separación preview/default

Se extrajeron del PAK instalado las entradas `3965052/3965080`, verificando SHA-1 de índice y directorio:

| Asset | Bytes | SHA-256 |
|---|---:|---|
| `Collection_Skins_Slot.uasset` | 47385 | `c901e0667c3358cecf67415a7670d5f207a5354f4a390b3d55ac0f260a71d3cd` |
| `Collection_Skins_Slot.uexp` | 111378 | `e96c6e579ca1df537ffd850ff6c3bcfa43ff3a8ef4d1a48271046bfe98e40f10` |

La tarjeta deriva de `OPLobbyCollection_Hero_Skin_Icon`. Sus exports Blueprint contienen `ExecuteUbergraph`, `OnMouseEnter/Leave`, Construct, animaciones y estados `CanvasPanel_Lock/Equip/Apply/Selected`; no contienen un export click/double-click que construya equipamiento. El texto/estado visual no es una escritura default.

En `Collection_Hero`, `Bind_BTN_Equipment` es el botón separado. La ruta nativa encontrada es:

```text
click tarjeta
  -> delegate nativo HeroSkin
  -> 0x1419368a0 (tab 2)
  -> 0x141937240
  -> actualiza detalle, HasSkin, equipped y visibilidad

click Equipment
  -> callback registrado en 0x141937880, referencia 0x141937b6c
  -> thunk 0x141919020
  -> 0x1419173a0
  -> 0x1414f9260
  -> lobby_inven_change_equip
```

Por tanto, cambiar el preview con click/doble click no debe confundirse con pulsar Equipment ni con recibir ACK/default persistente.

## 3. Guards descartados para la skin exacta de la V

`0x141937240` consulta:

- `HasSkin(...,1,SkinID)` para posesión;
- `0x1414edc40` para equipamiento actual del héroe, no pending preview;
- `0x14153ef40` para el caso especial tipo3/grade200;
- `0x14153fb40(...,1,0,0)` para Category/Display/Sell_Type.

La etiqueta `UI.Giftbox_Result_Duplicate` corresponde a la rama poseída y explica “Objeto en posesión”. `0x1414edc40` compara contra los datos equipados del héroe; no concluye que una skin sea default sólo porque `InventoryClientData+0x38` cambió.

Para Aurora `1016 / 1016003`, los datos reales son:

```text
HeroSkin             CHAR.Skin_Aurora_0102 / Hero_Aurora_0102
Product              87 / 30000054 / 31016003
ItemType             Hero_Skin
Category             Both
Grade                201
Sell_Type            1
first/display/final  1/1/1
```

Por tanto, vendibilidad/display no explica el fallo de esta skin. HasSkin ya contiene sus dos NOP y el inventario universal incluye el ID. No se añadieron cambios en esos predicados.

## 4. Primer guard de request cerrado

### 4.1 Por qué el preview funciona con pending HeroID cero

`0x141980ae0`, constructor del panel Aspectos, hace:

```c
pending = InventoryClientData+0x28;
if (pending == 0)
    pending = Collection_Hero_Skin+0x264;
if (pending == 0)
    return;
```

Después escribe ese héroe en `Collection_Hero_Skin+0x264` y usa su catálogo real. El stub direct-tabs de apertura puede conservar `Collection_Hero+0x284` válido sin republicar `InventoryClientData+0x28`; aun así, el widget hijo tiene héroe suficiente para mostrar las seis tarjetas y el preview.

El click de tarjeta actualiza pending SkinID `InventoryClientData+0x38` y el SkinID del detalle `Collection_Hero+0x294`. Esto cambia el modelo sin demostrar que el HeroID pending haya dejado de ser cero.

### 4.2 Diferencia del handler Equipment

`0x1419173a0` comienza con:

```asm
0x1419173a7  MOV RDI,[RCX]       ; Collection_Hero real
0x1419173ad  CALL 0x1414ddc50   ; InventoryClientData
0x1419173b2  MOV RBX,RAX
0x1419173c6  CALL 0x140e934f0   ; lee InventoryClientData+0x28
0x1419173cb  MOV R8,[RSP+0x68]  ; HeroID pending
```

Después obtiene default y SkinID pending, y exige HasHero para base o HasSkin para no base. Si ese predicado pasa, vuelve a leer HeroID:

```asm
0x141917497  CALL 0x140e934f0
0x14191749c  CMP qword ptr [RSP+0x58],0
0x1419174a2  JZ 0x1419174e6     ; retorno sin request
...
0x1419174b7  CALL 0x1414f9260  ; lobby_inven_change_equip
```

Para la no base poseída `1016003`, HasSkin puede ser true y aun así el segundo HeroID cero produce exactamente “preview/Objeto en posesión, ningún request”. En base, un HeroID cero también impide la rama HasHero anterior. El fallback se coloca en la primera lectura para corregir ambos casos y hacer que la segunda lectura vea el mismo HeroID real.

## 5. Corrección implementada

Nuevo modo posterior y exclusivo:

```text
--unlock-lobby-skin-equip
base SHA-256 d88b86a9d6b7a4da9b668ab054b7bf2fa1fdebed2900d0cb2e854f1478721a10
```

### 5.1 Hook

```text
VA         0x1419173cb
RVA        0x19173cb
Raw        0x19169cb
Original   4c 8b 44 24 68       MOV R8,[RSP+0x68]
Candidato  e9 11 ec c5 fe       JMP 0x140575fe1
Continúa   0x1419173d0           48 8d 4c 24 60
```

### 5.2 Stub de 27 bytes

Cueva real:

```text
VA       0x140575fe1
Raw      0x5755e1
Longitud 31 bytes CC en virgen y d88
Usados   27; quedan cuatro CC en raw 0x5755fc
Referencias Ghidra al rango: 0
```

El receptor Gesto anterior termina con `RET` en `0x140575fe0`; ese byte no se toca. La ubicación catalogada anteriormente como inicio `0x140575fdf` se descartó porque d88 contiene dos bytes adicionales del receptor.

Desensamblado final:

```asm
0x140575fe1  MOV R8,[RAX]          ; RAX es el puntero devuelto por el getter
0x140575fe4  TEST R8,R8
0x140575fe7  JNZ 0x140575ff7      ; pending no cero: ninguna escritura
0x140575fe9  MOV R8,[RDI+0x284]   ; HeroID real Collection_Hero
0x140575ff0  MOV [RAX],R8          ; actualiza local HeroID
0x140575ff3  MOV [RBX+0x28],R8     ; publica pending para la segunda lectura
0x140575ff7  JMP 0x1419173d0      ; flujo original
```

Si ambos HeroIDs son cero, escribe cero y las guardas originales siguen rechazando. No fabrica IDs. Pending no cero no ejecuta escrituras ni sustituye una apertura dirigida.

### 5.3 Alcance conservado

- Preview y pending SkinID no cambian.
- `Collection_Hero+0x284` no se sobrescribe.
- HasHero/HasSkin e inventario no cambian.
- Delegates y botón Equipment no cambian.
- `0x1414f9260` conserva `hero_id`, `equip_skin_id` y PID; base sigue convirtiéndose a `equip_skin_id=0`.
- Servidor, ACK, persistencia y validación HeroID/SkinID no cambian.
- Los ocho bytes d88 y toda la cadena Collection/HasSkin/Karma/AddBot/defaults/draft-access/cave se exigen antes y después.

## 6. Implementación y hashes

Puntos principales de `server/src/bin/patch_client.rs`:

- constantes/base: `:392`;
- Config/dispatch: `:457`, `:480`;
- parser/help: `:725`, `:758`, `:822`, `:847`;
- flags: `:2567`;
- construcción hook/stub: `:2600`;
- precondiciones: `:2637`;
- generación/verificación: `:2662`.

Desde `server/`:

```bash
cargo build --offline --bin patch_client \
  --target-dir target/agent-lobby-skin-equip/work/cargo-target

target/agent-lobby-skin-equip/work/cargo-target/debug/patch_client.exe \
  --input target/agent-custom-draft-skins/ParagonClient-Win64-Shipping-custom-draft-skins.exe \
  --output target/agent-lobby-skin-equip/ParagonClient-Win64-Shipping-lobby-skin-equip.exe \
  --unlock-lobby-skin-equip
```

Resultado final:

```text
original_sha256=d88b86a9d6b7a4da9b668ab054b7bf2fa1fdebed2900d0cb2e854f1478721a10
patched_sha256=131b0bd11a755248339c14ac31c2f80ef28679fb67d36293027d228cfc56972e
changed_positions=32
```

Hashes:

```text
patch_client.rs             a2e2437f961cd5e6c9c8250a3f45d76b8dcd4e09c8d90dfa0e86db90622f3112
patch_client.exe validación 63cbdce3da94ed8d7027e70b6f2f808de5881b6b8027c6e1ad69ee139f77c8bf
candidato final             131b0bd11a755248339c14ac31c2f80ef28679fb67d36293027d228cfc56972e
tamaño                      107014536
```

## 7. Diff completo d88→final

Dos rangos disjuntos, mismo tamaño:

1. Raw `0x5755e1..0x5755fc`, 27 posiciones `CC -> stub_bytes` indicados en la sección 5.2.
2. Hook:

| Raw | VA | Antes | Después |
|---:|---:|---:|---:|
| `0x19169cb` | `0x1419173cb` | `4c` | `e9` |
| `0x19169cc` | `0x1419173cc` | `8b` | `11` |
| `0x19169cd` | `0x1419173cd` | `44` | `ec` |
| `0x19169ce` | `0x1419173ce` | `24` | `c5` |
| `0x19169cf` | `0x1419173cf` | `68` | `fe` |

La sonda comparó los `107014536` bytes y encontró exactamente estas 32 diferencias. Los cuatro CC restantes y todos los bytes d88 quedaron preservados.

## 8. Validación independiente

Una sonda Rust `std` temporal parseó PE32+ y leyó virgen, activo 980f, base d88 y final. No escribió PE ni estado.

```text
PASS PE32+ VA/RVA/raw mappings on virgin, active980f, base d88 and candidate
PASS original equip handler identical; base/virgin cave CC; 27-byte stub stores R8 and leaves four CC bytes
PASS full d88->candidate diff exactly 32 positions; hook/stub disjoint; size unchanged
PASS hook->stub, internal JNZ, stub->continuation, both getters and request constructor targets
PASS complete previous chain, d88 eight bytes, preview/card/delegate state and request constructor preserved
MODEL PASS Aurora preview 1016003 sends no request by itself; original pending0 blocks; Equipment click emits hero_id=1016 equip_skin_id=1016003
MODEL PASS base 1016001 keeps native constructor equip_skin_id=0
MODEL PASS nonzero directed pending HeroID=1002 is preserved; fallback does not overwrite it
MODEL PASS HeroID0 and absent HasSkin/inventory still emit no request; server validation remains unchanged
ALL_INDEPENDENT_LOBBY_SKIN_EQUIP_CHECKS_PASSED
```

El modelo usa Aurora `1016`, no base `1016003`, base `1016001` y el control real Twinblast `1002/1002004`. No produce tráfico ni modifica cuentas.

## 9. Determinismo, rechazos y regresión

- Segunda generación: SHA-256 `131b0bd1…` idéntico y `cmp -s` completo PASS.
- Candidato como input: idempotencia rechazada, sin salida.
- Activo `980f…`: rechazado por exigir d88, sin salida.
- Virgen `6b1abb…`: rechazado, sin salida.
- Combinaciones con `--unlock-custom-draft-skins`, `--unlock-karma` y `--cdn-url`: rechazadas, sin salida.
- Regresión: `--unlock-custom-draft-skins` desde 980f regeneró d88 con igualdad binaria completa.

El d88 retenido sigue `d88b86a9…` y su manifiesto `79e83b32…`.

## 10. Cargo

Desde `server/`, con `CARGO_TARGET_DIR=target/agent-lobby-skin-equip/work/cargo-target`:

```bash
cargo fmt --all -- --check
cargo test --offline
cargo build --offline
```

Los tres comandos terminaron con código 0. Lib, main, patch_client y doc-tests reportaron `ok`; el crate conserva 0 tests unitarios. La validación específica está en la sonda y los casos CLI.

## 11. Incidencia corregida antes de aceptar el candidato

La primera generación produjo `e72b33b0…`. El desensamblado mostró:

```asm
MOV [RAX],R12
```

porque `4c 89 20` tenía el ModRM equivocado. Ese candidato fue descartado antes de cualquier instalación. Se corrigió a `4c 89 00` (`MOV [RAX],R8`), se regeneró desde d88 y se repitieron build, diff, sonda y desensamblado. El único candidato conservado es `131b0bd1…`, cuyo Ghidra final muestra R8 en ambas escrituras.

## 12. Límites y prueba visual

Estado: **Fuente + candidato/manifiesto aislados**. No hay Desplegado ni Visual. El activo continúa en 980f; d88 y final no fueron instalados. No se produjo request sintético ni se cambió estado de cuenta.

El candidato cierra el guard HeroID dentro del callback Equipment y conserva el delegate original. La prueba debe distinguir entrada al callback, emisión y persistencia:

1. Con el juego cerrado, el orquestador instala **131b final** con respaldo de 980f. Este archivo ya contiene d88.
2. Abrir lobby→Héroes→Aurora→Aspectos; pulsar El corazón helado `1016003` y comprobar preview/modelo.
3. Pulsar una vez el botón Equipment/predeterminado, separado del click de tarjeta. La captura debe mostrar:

   ```json
   {"Protocol":"lobby_inven_change_equip","hero_id":1016,"equip_skin_id":1016003,"pid":...}
   ```

4. Comprobar ACK correlado y `user_equip_not`/estado equipado; el servidor existente no necesita cambios para este primer fallo.
5. Cambiar de héroe/pestaña y reconectar: Aurora debe seguir mostrando `1016003` como predeterminado tras recargar inventario/equip_info, no sólo conservar el preview local.
6. Control base: elegir `1016001`; el constructor nativo debe enviar `equip_skin_id:0` y persistir la base.
7. Draft: con el mismo final, elegir héroe, comprobar tarjetas base/no base, seleccionar una no base y validar `SelectedHeroSkinID`, loading y modelo en partida. Confirmar también que la V positiva de Custom/bots sigue intacta.

Si después del candidato no aparece request, la siguiente medición acotada es la entrada efectiva a `0x1419173a0` y el delegate del botón; no corresponde modificar el servidor sin un request real. Si aparece request y falla el ACK/persistencia, esa segunda etapa se investiga por separado.

## 13. Limpieza y handoff

Se conservan únicamente:

```text
server/target/agent-lobby-skin-equip/ParagonClient-Win64-Shipping-lobby-skin-equip.exe
server/target/agent-lobby-skin-equip/manifest.txt
```

además de la fuente y este informe. Se eliminan `work/`, assets/exports temporales, sonda Rust/EXE/PDB, Cargo target, proyectos Ghidra, deterministic/regression EXE y logs auxiliares.

Handoff: instalar `131b…` en una transacción posterior al cierre del juego. El criterio de aceptación es request real `1016/1016003`, ACK, default tras reconexión y selección draft; la compilación y los modelos no sustituyen esa V.
