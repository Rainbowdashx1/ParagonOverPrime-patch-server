# AddBot Custom: inicialización nativa de héroe/posición por defecto

**Etiquetas: Investigación, Fuente y artefacto de prueba no desplegado.** Se cerró el flujo UMG/native que dejaba `bot_hero_id:0`, se añadió `--init-custom-bot-defaults` al patcher y se generó un candidato posterior a availability.

## 1. Resultado y entregables

La captura demuestra que availability ya permite llegar al constructor, pero el botón vacío llama directamente `OnClickAddBot` sin ejecutar `SetBot`. `InitBotUI_BP` sólo cambia visibilidad/opacidad. Por eso los campos inicializados a cero llegan intactos al request.

El candidato reutiliza `SetBot (0x1419ad6b0)`, su ordenamiento y `rand()` nativos. Excluye el valor inválido añadido al inicio de la lista antes del sorteo, restaura puntero/count y deja que el `OnClickAddBot` anidado serialice una única vez.

| Elemento | Ruta | SHA-256 |
|---|---|---|
| Fuente modificada | `server/src/bin/patch_client.rs` | `967f39018f8dbb250916b3a0f668f967962e8c2a624d0ab51af06f6fbb7746f1` |
| Base exacta | `client-patched/ParagonClient-Win64-Shipping.exe` | `2340c242af49d6b0acd148c940ef8bef49ed96787efafdb78c89c2f89b5e7f11` |
| Candidato conservado | `server/target/agent-custom-addbot-defaults/ParagonClient-Win64-Shipping-custom-bot-defaults.exe` | `87f4b44d58381713a27f6f6ddaaaa634ed463cdb4ca4667a39bf4548a46e42d3` |
| Manifiesto conservado | `server/target/agent-custom-addbot-defaults/manifest.txt` | `80bba86b54b2cb0db54d457ecbcd0b2d7bd64f1f8b8e98072da8bfbb1b75c2db` |
| Informe | `analysis-match-start/agent-custom-addbot-defaults/INFORME.md` | Documentación de la tarea |

Base y candidato miden `107014536` bytes. El diff contiene 134 posiciones cambiadas dentro de tres hooks, el campo `.oplog.VirtualSize` y tres stubs. Todo lo demás se conserva, incluidos los dos NOP availability, `.oprev`, el blob original `.oplog` y los parches anteriores.

El `patch_client.exe` de validación tuvo SHA-256 `c9ceb79d28f45845ffc1c62e06d750aca6993acd15ae1dcd44a8896858e0b7a9`; se elimina con el target de build. No se instaló el candidato en Steam/`client-patched`, no se ejecutó juego/UI y no se modificaron servidores, lobby ni documentos compartidos.

## 2. Evidencia real posterior a availability

### `1798449756970-4-127.0.0.1_56019-packets.jsonl`

SHA-256 `4d2aab83a84886c9eca18b1331e8870aa15d2f2a05fd5143c498da7cda7f09e5`.

- Líneas 20–51: repetidos `custom_ls_slotchangebot` para `team0/slot1` y `team1/slot0`.
- Todos llevan `bot_hero_id:0`, `bot_position:0` y reciben `result:1`.
- Por tanto availability superó el guard previo y el servidor recibe ahora los requests; el fallo restante es el default del widget.
- Gamestart posterior no forma parte del alcance ni de la validación de este candidato.

### `1798449830180-5-127.0.0.1_56045-packets.jsonl`

SHA-256 `9c95f0d582c579826476db947e8188b07b571fbd1f625083dacfe8d85cf856bc`.

- Líneas 20–21 repiten `team0/slot1`, héroe/posición cero y `result:1`.

No se relajó `validated_bot_hero` ni se eligió Grux u otro ID en Rust.

## 3. Asset `Slot_Custom_Player`: bindings y escritores ausentes

Se extrajeron del PAK local con índice primario/directorio SHA-1 válidos:

| Asset | SHA-256 |
|---|---|
| `Slot_Custom_Player.uasset` | `7dda002bfa6fff72934652e1e6d6ff1facb04bcaf90d636dc25dbef62e247c3e` |
| `Slot_Custom_Player.uexp` | `a61d909dee80c42d97140e43d74e5fa2b4bd329ed0508f32ad32984f71f371a8` |

Offsets encoded PAK: `3965840` y `3965868`. El paquete tiene `header=37341`, 401 nombres, 128 imports y 177 exports.

### 3.1 Botón AddBot

El export 1 es:

```text
BndEvt__Slot_Custom_Player_CustomSlotEmptyButton_...Delegate_OnOPButtonClicked
serial 40721, size 58
```

Su bytecode se consumió completo (`14/14` almacenado, `18/18` lógico) y ejecuta el Ubergraph con `EntryPoint=1781`.

El Ubergraph export 0 se decodificó completo:

```text
script_start=1227
stored=2141/2141
logical=1789/1789
jump_if_not targets=9/9 válidos
jump/push targets=28/28 válidos
entrypoints=2/2 válidos
```

La ruta del click es:

```text
EntryPoint 1781
  -> Jump 1075
  -> FinalFunction import51 OnClickAddBot
  -> PlayAnimation(Add_List)
  -> Return
```

No hay `SetBot` en names/imports ni una llamada previa a `InitBotUI_BP`. Esto explica por qué el availability NOP permite serializar, pero no cambia los campos.

### 3.2 `InitBotUI_BP`

El export 6 (`serial 41266`, `size 145`) guarda `InIsReaderUI` en el persistent frame y entra al Ubergraph lógico `1152`. Su wrapper se consumió `48/48` almacenado y `36/36` lógico.

La rama `1152` sólo ejecuta, según `InIsReaderUI`:

```text
Bind_BotHeroDropDown.SetVisibility(...)
Bind_BotLaneDropDown.SetVisibility(...)
Bind_BotHeroDropDown.SetRenderOpacity(1.0 o 0.4)
Bind_BotLaneDropDown.SetRenderOpacity(1.0 o 0.4)
```

No contiene escrituras `widget+0x2d0/+0x2d4`, `SetBot`, selección de HeroID ni posición. `InitBotUI_BP` no es el inicializador de valores.

Hashes de evidencia decodificada antes de limpiar:

```text
ubergraph-instructions.tsv   720ed43da5b75cfc9686133eeb1c7d9054bf28b2199747599641627cd9796bf6
init-bot-instructions.tsv    894b21ed0d4d678d18542b12b1b79af67de7f033eb57534f091fe126570640e6
empty-click-instructions.tsv b41e2f319d31fb3a1b4096888940dc28fb153c5b1b71e0605ecbb7f06c70f4c3
```

## 4. `SetBot`: ABI, algoritmo original y recursión

### 4.1 Llamadores y ABI

Las únicas llamadas directas encontradas a `0x1419ad6b0` son:

1. `0x141989e75` en el constructor de slots, sólo para un `RoomPlayer` existente con `IsBot=true`. Recibe equipo `entry+0x41`, slot `entry+0x8`, héroe `entry+0x48` y posición `entry+0x4c`.
2. `0x141b223d0` dentro del wrapper UFunction `0x141b22290`.

El asset `Slot_Custom_Player` no importa ni invoca ese wrapper. Por eso `SetBot` actualiza bots existentes, pero no se ejecuta en el click de un hueco vacío.

Prólogo y wrapper confirman ABI Windows x64:

```text
RCX  = widget
DL   = team_slot_type       widget+0x278
R8B  = slot_index           widget+0x279
R9D  = bot_hero_id          widget+0x2d0
stack quinto argumento = bot_position, widget+0x2d4
caller [RSP+0x20] / callee entry [RSP+0x28]
```

### 4.2 Algoritmo nativo antes del parche defaults

1. Llama `0x1419abfe0` y copia la lista disponible del equipo.
2. Añade `param_4` al final, incluso si es cero.
3. `0x140819de0` ordena los enteros ascendentemente. Sus argumentos efectivos son puntero/count; R8/R9 preparados por el llamador no participan. No elimina cero.
4. Si el usuario es líder y `heroId<=1000`:

```text
index = min(trunc((rand() & 0x7fff) * count * native_float_scale), count-1)
hero  = sorted[index]
```

Con seis héroes y cero añadido, la lista es:

```text
[0, 1002, 1005, 1006, 1009, 1010, 1019]
```

El cero es seleccionable. Por ello un hook que sólo llamara `SetBot(0,0)` no sería una corrección fiable.

5. Si es líder y `position==0`, el algoritmo nativo produce `1..5`, sustituye `3` por `4`; salidas posibles `1,2,4,5`.
6. Escribe `widget+0x2d0/+0x2d4`, puebla dropdowns y marca `changed` si aplicó algún fallback.
7. En `0x1419ae128..0x1419ae134`, si `changed!=0`, llama `OnClickAddBot(widget)`. Ese click vuelve a ejecutar el guard availability antes de serializar.
8. Sin liderazgo no ejecuta los fallbacks ni ese click anidado.

Decompilados temporales: `140819de0.c` SHA-256 `0ee7c85e5fcc46c4fc335d92773253e94e2b776c0c82f8f07acad68595e63d5c`; wrapper `141b22290.c` SHA-256 `e5a89d8bf1a6d6bd66a09bafb69214a5bdd6f88285aa90910fafc72fffad11fa`.

## 5. Parche preparado

### 5.1 Flujo resultante

El hook está en la rama de éxito de `OnClickAddBot`, después de `0x1419abfe0`:

```text
si heroId>1000 o position!=0:
    continuar OnClickAddBot original
si está vacío (heroId<=1000 y position==0):
    SetBot(widget, team, slot, heroId, position)
        -> lista ordenada sin la primera entrada inválida para el sorteo
        -> rand() nativo elige uno de los seis IDs reales
        -> posición nativa 1/2/4/5
        -> escritura widget y UI nativa
        -> OnClickAddBot anidado
             -> availability/overlap guards
             -> campos ya inicializados: flujo original
             -> un solo custom_ls_slotchangebot
    return del OnClick exterior sin serializar otra vez
```

El guard exterior evita recursión infinita incluso ante valores inesperados. El guard availability anterior asegura que el click vacío tenga candidatos reales. El caso `count<=1` conserva el comportamiento nativo y no modifica el puntero.

### 5.2 Exclusión del cero y restauración

En la rama de fallback con héroe inválido, si `count>1`:

```text
data += 4       // omite el menor valor, el heroId inválido añadido
count -= 1      // conserva count original en [RSP+0x38]
```

Se reutilizan sin cambios las instrucciones nativas de índice/`rand()` sobre ese subarray. Después de elegir y antes de UI/liberación:

```text
si count != original_count:
    data -= 4
    count += 1
restaurar changed=1 original
```

Así el puntero liberado es el original, la lista de UI conserva su contenido previo y el RNG nunca selecciona el cero cuando hay candidatos reales.

### 5.3 Cave `.oplog` reutilizado

Layout base verificado:

```text
.oplog RVA=0x68d3000 raw=0x660b600
VirtualSize=0x8f0 RawSize=0xa00 characteristics=0xe0000020
blob existente=0x8f0 bytes, preservado
tail=raw 0x660bef0 / VA 0x1468d38f0 / tamaño 0x110, todo cero
certificado copiado comienza raw 0x660c000
```

No hay ramas directas `.text` ni punteros absolutos al tail. `.oplog.VirtualSize` cambia `0x8f0→0xa00`; permanece dentro de la misma página y `SizeOfImage=0x68d4000`, sin mover RawSize, certificado ni otras secciones.

| Stub | Raw | VA | Tamaño |
|---|---:|---:|---:|
| OnClick/init | `0x660bef0` | `0x1468d38f0` | `0x56` |
| Random/subarray | `0x660bf50` | `0x1468d3950` | `0x17` |
| Restore/changed | `0x660bfb0` | `0x1468d39b0` | `0x1c` |

Los huecos no usados del tail permanecen a cero. El cave completo final tiene SHA-256 `f730c0871e060cdec193e729c078badd912eb495aebc6d6ef023cef6a18a71ff`.

### 5.4 Hooks y diff

| Hook | Raw / VA | Bytes originales | Destino |
|---|---|---|---|
| OnClick success | `0x199f202 / 0x14199fc02` | `48 8B 03 48 8B CB` | `0x1468d38f0` |
| Random fallback | `0x19acdcc / 0x1419ad7cc` | `8D 73 FF 85 DB` | `0x1468d3950` |
| Changed flag | `0x19ace12 / 0x1419ad812` | `C6 85 18 03 00 00 01` | `0x1468d39b0` |

Regiones completas permitidas por el patcher:

```text
0x199f202 len 0x06
0x19acdcc len 0x05
0x19ace12 len 0x07
0x478     len 0x04   .oplog.VirtualSize
0x660bef0 len 0x56
0x660bf50 len 0x17
0x660bfb0 len 0x1c
```

## 6. Integración en `patch_client.rs`

- Base/offsets: `server/src/bin/patch_client.rs:292`.
- Parser: `patch_client.rs:633`; usage inline: `:691`, `:713`.
- Compatibilidad de flags: `:2433-2461`.
- Construcción de stubs/ABI: `custom_bot_defaults_stubs`, `:2472`.
- Verificación de destinos: `:2604`.
- Modo selectivo: `run_selective_custom_bot_defaults`, `:2675`.
- PE con tamaño `.oplog` parametrizado: `:2928`.

Uso:

```text
patch_client --input BOT_AVAILABILITY.exe --output BOT_DEFAULTS.exe --init-custom-bot-defaults [--overwrite]
```

Sólo acepta input/output/overwrite y exige base `2340c242…`, los dos NOP previos, los tres contextos originales, el blob `.oplog` intacto y tail a cero. Detecta el modo ya aplicado y rechaza flags incompatibles. Toda escritura de salida ocurre después de verificar PE, stubs, destinos, precondiciones y diff completo.

## 7. Validación ejecutada

### 7.1 Cargo

Desde `server/`, con `CARGO_TARGET_DIR=server/target/agent-custom-addbot-defaults/cargo-target`:

```bash
cargo fmt --all -- --check
cargo test --offline
cargo build --offline
```

Los tres terminaron con código 0. Lib, main, patch_client y doc-tests reportaron `ok`; el crate conserva 0 tests unitarios y no se añadieron archivos de tests al proyecto.

### 7.2 Generación

```bash
patch_client.exe \
  --input client-patched/ParagonClient-Win64-Shipping.exe \
  --output server/target/agent-custom-addbot-defaults/ParagonClient-Win64-Shipping-custom-bot-defaults.exe \
  --init-custom-bot-defaults --overwrite
```

Resultado final:

```text
mode=init_custom_bot_defaults
original_sha256=2340c242af49d6b0acd148c940ef8bef49ed96787efafdb78c89c2f89b5e7f11
patched_sha256=87f4b44d58381713a27f6f6ddaaaa634ed463cdb4ca4667a39bf4548a46e42d3
changed_positions=134
```

Otra generación `deterministic.exe` produjo el mismo hash y `cmp -s` con el candidato terminó con código 0.

### 7.3 Sonda independiente y ABI

Una sonda Rust `std` temporal leyó base/candidato, parseó PE, verificó diff y modeló el código desensamblado:

```text
PASS full-file diff: 134 changed positions, all inside allowed regions
PASS PE preservation: other headers identical; .oprev and original .oplog blob unchanged
PASS availability NOPs preserved; unused .oplog tail remains zero
PASS ABI: RCX widget, DL team, R8B slot, R9D hero, stack+0x20 position
PASS nested initialized click resumes original; outer returns without duplicate
PASS temporary data+4/count-1 and restoration before cleanup
PASS exhaustive rand 0..32767: six real heroes only; positions exactly 1/2/4/5
PASS request model: one nested original OnClick request, no duplicate
ALL INDEPENDENT DEFAULTS CANDIDATE CHECKS PASSED
```

Los 272 bytes del cave se importaron como raw x86-64 en un proyecto Ghidra temporal. El desensamblado final confirmó entre otros:

```asm
0x1468d38f0 CMP dword ptr [RBX+0x2d0],0x3e8
0x1468d3900 CMP byte ptr [RBX+0x2d4],0
0x1468d390d MOV RCX,RBX
0x1468d3931 CALL 0x1419ad6b0
0x1468d3936 JMP 0x14199fc3f
0x1468d3941 JMP 0x14199fc08

0x1468d3955 ADD qword ptr [RSP+0x30],4
0x1468d395b DEC EBX
0x1468d3962 JMP 0x1419ad7d1

0x1468d39b8 SUB qword ptr [RSP+0x30],4
0x1468d39be INC EBX
0x1468d39c7 JMP 0x1419ad819
```

Hashes de los desensamblados finales:

```text
onclick-stub-final  a0cf69eb458a4df8d3659a238d55e9d0b538fbe8d5d394f2ddb3258e77a2d8a2
random-stub-final   9bf26382dc3349cce15d075dba3c3d92cdf956d8e9948905a8c952a5c7ffe5fb
changed-stub-final  8a62a2172d62e2cc4e6a74824d4d5268493df987e820a7b2463d6b2cd61a4097
```

**Corrección durante validación:** el primer candidato temporal `cadc76ea…` usó ModRM `BF`, que Ghidra identificó como `[RDI+0x2d4]`. Se corrigió a `BB` (`[RBX+0x2d4]`), se sobrescribió ese candidato y se repitieron build, sonda y desensamblado. El único candidato conservado es `87f4b44d…`; el artefacto defectuoso no forma parte de la entrega.

### 7.4 Rechazos y regresión

| Prueba | Resultado |
|---|---|
| Candidato como entrada | `custom bot defaults are already initialized; refusing idempotent update` |
| Base anterior `4dca7d97…` | Rechazo; exige `2340c242…` |
| Byte alterado en hook, hash `5022a987…` | Rechazo de entrada, sin salida |
| `--init-custom-bot-defaults --unlock-custom-bot-availability` | Flags incompatibles |
| `--init-custom-bot-defaults --unlock-karma` | Flags incompatibles |
| Salida existente sin overwrite | Rechazo |
| Usage del binario | Contiene nueva línea y precondiciones |

Todos los rechazos terminaron con código distinto de cero y sin crear el output correspondiente.

Como regresión del helper PE compartido, se ejecutó el modo anterior desde el respaldo `4dca…`; produjo `2340c242…` y `cmp -s` contra el cliente base actual terminó con código 0.

Un lote inicial de Ghidra en `OverprimeParallel` agotó 900 s durante desensamblados adicionales. Se usó `OverprimeScan` en sólo lectura para obtener las mismas evidencias necesarias; no se reutilizó ese lote atascado para la conclusión.

## 8. Alcance y handoff

- El parche usa exclusivamente héroes ya presentes en la lista nativa availability: `1002,1005,1006,1009,1010,1019`.
- No añade Countess ni otros héroes, no crea IDs ni contiene RNG Rust.
- Mantiene availability, overlap, Product Banned limitado al callsite anterior y todos los parches previos.
- El comportamiento nativo de posición se conserva; no se fuerza una posición concreta.
- El request real posterior, ACK/push y el bot en sala siguen pendientes de instalación y prueba. Tampoco se afirma gamestart, spawn o IA.

Handoff al orquestador:

1. Verificar que Steam/`client-patched` instalados siguen en `2340c242…` y crear respaldo antes de instalar.
2. Recoger candidato `87f4b44d…` y `manifest.txt`; repetir hash, tamaño y diff contra `2340c242…`.
3. Instalar en transacción coordinada, sin aplicar availability otra vez.
4. Pulsar una vez AddBot y capturar: deben llegar un solo request con HeroID real y posición `1/2/4/5`, ACK `result:0` y actualización `gameWaitRoom` con el bot correcto.
5. Repetir en ambos equipos/slots y varias veces para comprobar ausencia de duplicados y selección nativa; después separar cualquier prueba de gamestart/viaje/spawn/IA.

**Limpieza completada:** se eliminaron `cargo-target`, assets/decompilados, proyectos Ghidra raw, sondas Rust/EXE/PDB, `defaults-cave.bin`, `deterministic.exe`, `availability-regression.exe`, `unexpected-defaults.exe` y fixtures asociados. `server/target/agent-custom-addbot-defaults/` contiene únicamente el candidato y `manifest.txt`. El lote Ghidra que agotó tiempo no quedó activo; no hay tareas background. Steam y `client-patched` conservan `2340c242…`; el candidato no fue instalado.
