# Custom draft: Aspectos visibles y selección de skin

**Fuente + artefacto de prueba aislado. Sin despliegue ni validación visual.** Se añadió `--unlock-custom-draft-skins` sobre la base exacta `980f29f0…`. El candidato omite únicamente dos descartes `IsSkinDisabled` de población en draft; la traza completa de click/RPC/PlayerState no contiene otra puerta disabled/activation y no recibió bytes. Karma no cambió.

## Resultado

1. Nuevo modo selectivo en `server/src/bin/patch_client.rs`, con base SHA-256 `980f29f04224becb24c7903e7b3e179d97e8db75a5e48313bb6a6d018dac2caf` y tamaño `107014536`.
2. Dos sitios selectivos: prefiltrado `0x14189ace5` y creación de tarjeta `0x141874716`. Se conservan ambos CALL/TEST a `IsSkinDisabled`; sólo se NOPe-an las ramas que descartan la entrada.
3. Se conservan HeroGroupID, `GetSkinIDsFromHeroGroupID`, `HeroSkinDataMap`, IDs del catálogo, `HasSkin`/inventario, estados owned/banned de tarjetas, creación de widgets y AddChild.
4. Click cerrado estáticamente: `0x141891420 -> 0x1418946e0 -> 0x141ae1520 -> RPC158 0x141771f30 -> PS91 -> 0x1417aa2c0`. La única puerta Product del click es `IsSkinBanned`, que se conserva. El setter escribe `PS+0x5d4` sin consultar disabled, activación, posesión ni HeroGroupID. No se añadieron bytes de selección.
5. Candidato: `server/target/agent-custom-draft-skins/ParagonClient-Win64-Shipping-custom-draft-skins.exe`, SHA-256 **`d88b86a9d6b7a4da9b668ab054b7bf2fa1fdebed2900d0cb2e854f1478721a10`**, exactamente ocho posiciones efectivas modificadas.
6. Manifiesto: `server/target/agent-custom-draft-skins/manifest.txt`.
7. Determinismo, idempotencia, base incorrecta, flags, diff, no solapes, precondiciones, desensamblado del candidato y modelos población/posesión/click pasaron. `cargo fmt --all -- --check`, `cargo test --offline` y `cargo build --offline` pasaron.

## 1. Alcance y estado de entrada

Archivos modificados/creados:

- **Fuente:** `server/src/bin/patch_client.rs`.
- **Artefacto aislado:** `server/target/agent-custom-draft-skins/ParagonClient-Win64-Shipping-custom-draft-skins.exe`.
- **Manifiesto:** `server/target/agent-custom-draft-skins/manifest.txt`.
- **Informe:** `analysis-match-start/agent-custom-draft-skins/INFORME.md`.
- Sondas, proyectos Ghidra, targets y salidas auxiliares sólo bajo `server/target/agent-custom-draft-skins/work/`; se eliminan al terminar.

No se instaló en Steam/`client-patched`, no se editó rooms/Overprime/lobby/estado/docs compartidos, no se ejecutó UI, no se reiniciaron servicios y no hubo descargas.

Contexto visual aceptado del usuario: servidor `7b3166da…` con latch y cliente `980f…`; Custom nativo carga, humano Aurora y bots tienen héroes y la partida se juega bien. El fallo restante es seleccionar Aspecto durante «Selección de aspecto y karma». Lobby Héroes→Aspectos sí equipa/persiste. Loading ya muestra Karma y no se investigó ni cambió ese flujo.

Comprobación directa inicial:

```text
server/target/agent-custom-draft-access/...exe  980f29f04224becb24c7903e7b3e179d97e8db75a5e48313bb6a6d018dac2caf
client-patched/...exe                            980f29f04224becb24c7903e7b3e179d97e8db75a5e48313bb6a6d018dac2caf
Steam .../ParagonClient-Win64-Shipping.exe        980f29f04224becb24c7903e7b3e179d97e8db75a5e48313bb6a6d018dac2caf
Steam .../ParagonClient-Win64-Shipping.exe.original
                                                  6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4
```

## 2. Población: sitios exactos

La cadena conocida se mantiene:

```text
SelectedHeroID / getter 0x14178f2a0
  -> 0x1418995e0(selector, HeroID)
  -> 0x14153c120 GetSkinIDsFromHeroGroupID
  -> 0x14189ab90 HeroSkinData + IsSkinDisabled prefilter
  -> 0x1418745e0 IsSkinDisabled + CreateWidget + HasSkin/state + AddChild
```

Las ventanas de 36 y 28 bytes son idénticas en el virgen `6b1abb…` y la base `980f…`. Los mappings se verificaron desde cabeceras PE32+ en virgen/base/candidato.

### 2.1 Prefiltro `0x14189ab90`

```text
Window VA  0x14189acd0
Window raw 0x189a2d0, 36 bytes
CALL       0x14189acde -> 0x14153fe20 IsSkinDisabled
Branch VA  0x14189ace5
RVA        0x189ace5
Raw        0x189a2e5
Original   75 2b             JNZ 0x14189ad12
Candidato  90 90             NOP NOP
Fallthrough 0x14189ace7     48 63 6e 08
```

La rama original saltaba el append del SkinID al array reconstruido. El candidato llega al append para ambos resultados de disabled. La comprobación `HeroSkinData` anterior y el orden nativo permanecen.

### 2.2 Antes de crear tarjeta `0x1418745e0`

```text
Window VA  0x141874700
Window raw 0x1873d00, 28 bytes
CALL       0x14187470f -> 0x14153fe20 IsSkinDisabled
Branch VA  0x141874716
RVA        0x1874716
Raw        0x1873d16
Original   0f 85 9c 03 00 00  JNZ 0x141874ab8
Candidato  90 90 90 90 90 90  NOP x6
Fallthrough 0x14187471c       ff c6  INC ESI
```

La rama original saltaba la creación/configuración de la tarjeta. El candidato conserva el CALL y TEST, pero continúa al índice y a CreateWidget para ambos resultados. CreateWidget, clases, owned/banned y AddChild siguen pudiendo rechazar o presentar la entrada según su lógica original.

### 2.3 Alcance de la política

El parche no modifica el cuerpo global `0x14153fe20`, no escribe `ProductClientData` y no añade una base. Una entrada sin fila `HeroSkinData`, un HeroID sin mapping o un fallo nativo de widget siguen produciendo cero tarjetas. Tampoco se copian IDs de otros héroes: la clave HeroGroupID y los arrays reales no cambian.

## 3. Click y escritura de PlayerState cerrados

### 3.1 Callback de tarjeta

`0x1418745e0` enlaza el delegate de cada tarjeta a `0x141891420`. La callback:

- exige `card+0x2a6 == 0`;
- conserva validez UObject, ausencia de otra animación de tarjeta y cambio respecto a la selección actual;
- localiza el SkinID real en el array del selector;
- llama `0x1418946e0(selector, card+0x29c SkinID)`.

`card+0x2a6` se inicializa mediante `0x14153fdd0`. Ese lector devuelve `activation==2`; las tablas nativas lo identifican como `IsSkinBanned` y `EOutgameItemActivationType::Banned=2`. No es el filtro disabled que se está omitiendo.

Precondición protegida en base y candidato:

```text
VA  0x14189142a
Raw 0x1890a2a
80 ba a6 02 00 00 00  CMP byte ptr [RDX+0x2a6],0
48 8b da
48 8b f9
0f 85 4d 01 00 00     JNZ 0x14189158a
```

Por tanto, una skin baneada puede conservar su tarjeta/estado nativo, pero su click sigue rechazado.

### 3.2 Emisión y RPC158

`0x1418946e0` valida el PC y llama `0x141ae1520(PC,SkinID)`, writer ProcessEvent de `SelectHeroSkin`. La cadena nativa ya identificada es:

```text
0x141ae1520
  -> thunk SelectHeroSkin 0x141aead40, handle 158
  -> PC virtual+0x10f8 = 0x141771f30
  -> 0x1417aa2b0(PS,SkinID)
  -> SetSelectedHeroSkin_S2AC handle 91
  -> receptor 0x141af52a0
  -> PS virtual+0x7e8 = 0x1417aa2c0
```

Guardas del handler/writer:

- SkinID no cero, en ambos niveles;
- `PC+0x228` PlayerState válido y clase correcta;
- no espectador (`PS+0x459==0`).

No hay `IsSkinDisabled`, `IsSkinActivated`, `HasSkin`, inventario, RoundStatus, lock previo ni comprobación HeroID↔SkinID en esta cadena. `0x1417aa2c0` escribe directamente:

```c
*(undefined8 *)(PS + 0x5d4) = SkinID;
```

y después emite `OnPlayerSelectHeroSkin`. El writer cliente no escribe PS de forma optimista; la escritura demostrada ocurre al recibir PS91 o replicación. Esta ruta estática no justifica un tercer sitio de parche.

## 4. Precondiciones heredadas

`require_custom_draft_skins_preconditions` reutiliza las comprobaciones draft-access y añade las que faltaban para este modo. Antes y después de escribir exige:

- PE32+/layout `.oplog` y tamaño exactos;
- Collection héroes: seis NOP en raw `0x197f19b`;
- HasHero: `EB 0F` en raw `0x14ebda4`;
- HasSkin: `90 90` en raw `0x14ec2ee`, sin tocar `param_2` ni inventario;
- Karma PC159/draft/collection: `90 90`, `EB 08`, `EB 08`;
- Collection Aspectos/Gesto: contextos parcheados completos de 16 bytes;
- AddBot availability: ventana parcheada de 38 bytes;
- AddBot defaults: hooks onclick/random/changed, stubs y destinos, blob `.oplog`, `VirtualSize=0xa00` y cave `0x660bef0..0x660c000`;
- draft-access: ventana grid64 con seis NOP y wrapper bot16 con `EB 0B`, además de su destino;
- ventanas originales de población, CALLs a `0x14153fe20`, continuaciones y guarda `IsSkinBanned` del click.

El diff permitido contiene sólo las dos ramas de población. Todo lo demás se conserva por comparación completa base→candidato.

## 5. Implementación y generación

Puntos principales tras formato:

- constantes/base: `server/src/bin/patch_client.rs:346`;
- Config/dispatch: `:429`, `:452`;
- parser/help: `:692`, `:724`, `:786`, `:810`;
- validación de flags: `:2530`;
- ventanas/precondiciones: `:2562`, `:2605`;
- generación/verificación/escritura: `:2656`.

Desde `server/`:

```bash
cargo build --offline --bin patch_client \
  --target-dir target/agent-custom-draft-skins/work/cargo-target

target/agent-custom-draft-skins/work/cargo-target/debug/patch_client.exe \
  --input target/agent-custom-draft-access/ParagonClient-Win64-Shipping-custom-draft-access.exe \
  --output target/agent-custom-draft-skins/ParagonClient-Win64-Shipping-custom-draft-skins.exe \
  --unlock-custom-draft-skins
```

Resultado:

```text
mode=unlock_custom_draft_skins
original_sha256=980f29f04224becb24c7903e7b3e179d97e8db75a5e48313bb6a6d018dac2caf
patched_sha256=d88b86a9d6b7a4da9b668ab054b7bf2fa1fdebed2900d0cb2e854f1478721a10
changed_positions=8
```

Hashes finales:

```text
patch_client.rs              a825ecdad1e01c9e02bd1bd24b2faf30ad72cd9e4ade5c4436e2fcc997dceda0
patch_client.exe validación  c53e09f7be3e9076c7519a5fa0a8eaa8b6cb259f8017c26c7f47c6e8426a0048
candidato                    d88b86a9d6b7a4da9b668ab054b7bf2fa1fdebed2900d0cb2e854f1478721a10
```

## 6. Diff completo

| Raw | VA | Antes | Después |
|---:|---:|---:|---:|
| `0x1873d16` | `0x141874716` | `0f` | `90` |
| `0x1873d17` | `0x141874717` | `85` | `90` |
| `0x1873d18` | `0x141874718` | `9c` | `90` |
| `0x1873d19` | `0x141874719` | `03` | `90` |
| `0x1873d1a` | `0x14187471a` | `00` | `90` |
| `0x1873d1b` | `0x14187471b` | `00` | `90` |
| `0x189a2e5` | `0x14189ace5` | `75` | `90` |
| `0x189a2e6` | `0x14189ace6` | `2b` | `90` |

Los rangos no se solapan. Base y candidato miden `107014536`; la sonda comparó los `107014536` bytes y encontró exactamente estas ocho diferencias.

## 7. Desensamblado del entregable

El candidato real se importó en un proyecto Ghidra temporal con `-noanalysis -readOnly`; `DisassembleExactRange` produjo:

```asm
0x14189acde  CALL 0x14153fe20
0x14189ace3  TEST AL,AL
0x14189ace5  NOP
0x14189ace6  NOP
0x14189ace7  MOVSXD RBP,dword ptr [RSI+0x8]
...
0x14187470f  CALL 0x14153fe20
0x141874714  TEST AL,AL
0x141874716  NOP
0x141874717  NOP
0x141874718  NOP
0x141874719  NOP
0x14187471a  NOP
0x14187471b  NOP
0x14187471c  INC ESI
```

El rango del click del mismo candidato conserva `CMP [RDX+0x2a6],0` y `JNZ 0x14189158a`. El proyecto de importación se descarta con los demás temporales.

## 8. Sonda independiente y modelos

Una sonda Rust `std` temporal parseó DOS/PE32+/secciones y leyó virgen, base y candidato. No escribió PE. Resultado literal:

```text
PASS PE32+ VA/RVA/raw mappings for virgin, base 980f and candidate
PASS original 6b1abb/base 980f windows identical; candidate changes only the two disabled branches
PASS full-file diff exactly eight positions; same size; ranges do not overlap
PASS both CALL targets, original JNZ destinations and candidate fallthrough continuations
PASS Collection/HasHero/HasSkin/Karma/Aspectos/Gesto/AddBot/defaults/draft-access/cave/oplog preserved
PASS click callback, SelectHeroSkin emitter/RPC158, PS91 receiver and PlayerState setter unchanged
MODEL PASS Aurora 1016: original disabled cards=0; candidate base+nonbase cards=3; HeroGroupID/catalog IDs preserved
MODEL PASS HasSkin/inventory state retained: default owned=true; nonbase owned=false card remains visible
MODEL PASS HeroSkinData and empty real catalog still produce zero cards; no base fabricated
MODEL PASS click -> SelectHeroSkin158 -> PS+0x5d4: nonbase writes 1016003; banned/spectator/invalid PS/duplicate/animation reject
ALL_INDEPENDENT_CUSTOM_DRAFT_SKINS_CHECKS_PASSED
```

Los IDs del modelo proceden del catálogo real: Aurora `1016`, base `1016001` y no base `1016003` (`Skin_Aurora_0102`). El estado disabled se varía como entrada abstracta para ejercitar ambas ramas; no se afirma un estado runtime nuevo ni se añaden IDs.

## 9. Determinismo, rechazos y regresión

Segunda generación independiente:

```text
SHA-256 idéntico d88b86a9…
cmp -s candidato deterministic.exe: PASS
```

Rechazos con status 1 y sin archivo de salida:

- candidato como input: `custom draft skins are already unlocked; refusing idempotent update`;
- virgen `6b1abb…`: exige base `980f…`;
- combinación con `--unlock-karma`: rechazada;
- combinación con `--unlock-custom-draft-heroes`: rechazada;
- combinación con `--init-custom-bot-defaults`: rechazada;
- combinación con `--cdn-url`: rechazada.

Como regresión, el modo anterior `--unlock-custom-draft-heroes` se ejecutó desde su base `87f4…`; su salida volvió a ser exactamente `980f…` y `cmp -s` pasó.

## 10. Cargo

Desde `server/`, con `CARGO_TARGET_DIR=target/agent-custom-draft-skins/work/cargo-target`:

```bash
cargo fmt --all -- --check
cargo test --offline
cargo build --offline
```

Los tres comandos terminaron con código 0. Lib, main, patch_client y doc-tests reportaron `ok`; el crate conserva 0 tests unitarios. La validación funcional específica está en la sonda y los rechazos CLI anteriores.

## 11. Incidencias de validación

- La primera ejecución de la sonda ordenó la expectativa por etapa y el diff real por offset. Falló tras comprobar las ventanas, aunque las ocho tuplas ya coincidían. Se ordenó la expectativa por raw y se repitió toda la sonda; el resultado completo posterior fue PASS. El candidato no cambió.
- Una recolección de hashes usó `client-patched/...` desde `server/` y devolvió “No such file”; se repitió con `../client-patched/...` y confirmó `980f…`. No afectó generación ni validación.
- La primera consulta WMI para comprobar Java propio usó un filtro con comillas inválidas. Se repitió filtrando en PowerShell; terminó con código 0 y sin procesos `agent-custom-draft-skins`.

## 12. Límites y prueba visual

Estado: **Fuente + candidato/manifiesto aislados**. No hay etiqueta Desplegado o Visual. Steam y `client-patched` siguen en `980f…`; el candidato `d88b…` no fue instalado.

La traza click/RPC/setter está cerrada estáticamente y sus bytes están preservados. La validación pendiente es runtime/visual, no una puerta Product adicional conocida. Tras una instalación coordinada futura:

1. Entrar en Custom nativo con bots y elegir Aurora (`HeroID=1016`); comprobar que la partida base sigue funcionando.
2. En «Selección de aspecto y karma», registrar tarjetas base y no base visibles. La base real es `1016001`; una no base útil para la prueba es `1016003` (`CHAR.Skin_Aurora_0102`).
3. Seleccionar `1016003` y comprobar el estado visual de tarjeta/selección; no usar las flechas como sustituto del click directo.
4. Confirmar, si la captura/estado está disponible, `SelectedHeroSkinID` en `PS+0x5d4 = 1016003` tras PS91/replicación.
5. En loading, comprobar el Aspecto elegido para Aurora; en partida, confirmar que el modelo corresponde a la variante no base y que humano/bots siguen jugando bien.
6. Repetir con otra no base real si la primera no se distingue visualmente, manteniendo separados población, click, PS91/estado y apariencia loading/mundo.

Si las tarjetas aparecen pero el click no cambia la selección, la siguiente medida debe acotar banned, animación/duplicado, PC/PS/espectador y recepción PS91; los sitios disabled de selección no existen en la cadena analizada.

## 13. Limpieza y handoff

Se conservan únicamente:

```text
server/target/agent-custom-draft-skins/ParagonClient-Win64-Shipping-custom-draft-skins.exe
server/target/agent-custom-draft-skins/manifest.txt
```

además de la fuente y este informe. Se eliminan `work/`, sonda Rust/EXE/PDB, `cargo-target`, proyecto Ghidra, deterministic/regression EXE y salidas auxiliares.

El orquestador puede instalar `d88b…` en una transacción con respaldo de `980f…`, sin cambiar servidor ni Karma. La prueba manual de la sección 12 es el criterio de aceptación visual.
