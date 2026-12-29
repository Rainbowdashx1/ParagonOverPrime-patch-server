# Skip local del autoarranque de onboarding con `tutorial_state=4`

## Resultado

Se propone un hook cliente en la entrada del guard común `0x141527730`, implementación detrás de `CheckToStartUserCheckPointWhenLogin`:

```text
si player_state != null && player_state->tutorial_state (+0x930) == 4:
    retornar sin iniciar checkpoints automáticos
en cualquier otro caso:
    ejecutar el guard original completo
```

El hook y el stub son una propuesta estática; no se escribió ningún ejecutable ni se editó `patch_client.rs`.

| Elemento | VA | Raw | Original | Candidato |
|---|---:|---:|---|---|
| Hook de entrada | `0x141527730` | `0x1526d30` | `48 89 5C 24 08` | `E9 5B E6 04 FF` |
| Stub | `0x140575d90–0x140575de0` | `0x575390–0x5753e0` | 81 bytes `CC` verificados | `candidate-stub.hex` |

El salto llega a `0x140575d90`. El camino no.skip ejecuta el `MOV [RSP+8],RBX` original y salta a `0x141527735`, por lo que conserva el cuerpo original. El stub completo y cada instrucción están en `candidate-patch.tsv`, `candidate-layout.tsv` y `candidate-stub.hex`.

## 1. Evidencia runtime

La cuenta `E8DFB0A34B4447428B6D8FF59B4F9147` recibe:

```json
{"Protocol":"lobby_response","user_options":{"tutorial_state":4}}
```

sin `user_checkpoint`, y después emite `join_game_mode_noserver(matching_type=6)`, `ff_round_state`, `tutorial_state_set(stage=1,false)` y `ls_add`. Al volver al lobby repite el arranque. Fuente: `captures/front/1798396374144-0-127.0.0.1_65404-packets.jsonl:6-23,25-35`.

El perfil antiguo `1508AD3CE2AF4C46B5F2E9F9584A489E` recibe `tutorial_state:4` con `user_checkpoint:{"1":3,"6":1}` y no muestra ese arranque en la captura examinada. El archivo durable actual conserva los dos perfiles sin sintetizar checkpoints para E8DF. La matriz es `runtime-evidence.tsv`.

Esto separa los dos mecanismos:

- `tutorial_state=4` ya evita el autostart `0x1419cfea0`, que exige `player+0x930 == -1`.
- El gestor de checkpoints puede iniciar el grupo 1 y su escena `Play_Tutorial` con independencia de ese valor.

## 2. Guard y handlers

La tabla de nombres nativos enlaza `CheckToStartUserCheckPointWhenLogin` (`0x144e9ae58`) con el wrapper `0x141c04360`; `0x141c04375` salta a `0x141527730`. Los punteros están localizados en `function-name-references.tsv`.

Hay dos llamadas directas relevantes al guard:

- `0x1419cb818`: handler de primer inicio; obtiene el checkpoint manager y llama al guard (`decompiled-callers/1419cb7e0.c:11-20`).
- `0x1419d19f2`: handler de respuesta de checkpoints; entra al mismo guard con su control de reentrada (`decompiled-callers/1419d19c0.c:11-19`).

En `0x141527730`, la ruta inicial hace:

```asm
0x14152776e  MOV EDX,1
0x141527773  MOV R8D,EDX
0x141527776  MOV RCX,R13
0x141527779  CALL 0x14153e550   ; manager, group=1, step=1
0x14152777e  TEST AL,AL
0x141527780  JZ 0x141527f72
0x141527797  CALL 0x141554500   ; procesa la secuencia cargada
```

Fuente exacta: `guard-141527730.tsv:23-33`; C: `decompiled/141527730.c:28-37`. No hay lectura de `player+0x930` en este guard.

`FUN_141554500` reconoce el texto `Play_Tutorial` en `0x14155493a` y selecciona la escena de lobby correspondiente (`decompiled-helpers/141554500.c:256-370`). El wrapper `0x141a23040` llega mediante `0x141a230fe` a `FUN_141a19a20`, la ruta noserver conocida que emite `matching_type=6`. La captura reciente confirma el resultado de esa secuencia. La relación de direcciones es `guard-evidence.tsv`.

## 3. Replay manual

El wrapper `0x141839400` termina en `0x141839440 -> 0x141853e50`. Esta ruta escribe la fase seleccionada en `player+0x934` y viaja en modo 6 (`decompiled/141853e50.c:22-27,56-80`). No pasa por `0x141527730`.

El hook condiciona el arranque automático de checkpoints; no modifica:

- el selector ni las cuatro entradas de tutorial;
- `0x141853e50` o su wrapper manual;
- el runner compartido `0x14153e550` para otros llamantes;
- `checkpoint_set`, sus ACK ni el progreso durable;
- recompensas, saldo o inventario.

Con estado 4 se omiten las escenas que este guard habría iniciado automáticamente. Esto incluye cualquier otro arranque automático perteneciente al mismo guard bajo skip-all; no es un parche global del runner. Con estados distintos de 4 se conserva todo el comportamiento original.

## 4. Por qué no se propone un codec de servidor

El parser demostrado acepta `user_options.tutorial_state` y el mapa completo `user_checkpoint`, pero no se localizó un campo de respuesta que desactive este guard cuando el mapa está vacío. La cuenta antigua demuestra que un perfil con checkpoints existentes cambia el resultado, no que `1:3` o `1:4` sea un sentinel oficial de “onboarding completo”.

Por ello no se propone fabricar `user_checkpoint`, elevar pasos ni enviar progreso/saldo. Si existía una respuesta oficial que evitaba el arranque, queda indeterminada: la evidencia disponible sólo cierra el comportamiento del perfil y del cliente.

## 5. Stub candidato

Archivos:

- `candidate-patch.tsv`: VA/raw, bytes originales y sustitución.
- `candidate-stub.hex`: 81 bytes listos para integración.
- `candidate-layout.tsv`: dirección, offset, bytes y significado de cada instrucción.
- `raw-validation.tsv`: SHA-256, secciones PE, correspondencia VA/raw y cave.

Pseudocódigo exacto:

```text
sub rsp,0x28
save RCX at [rsp+0x20]
rax = RCX->vtable->func_0x160(RCX)
if rax != null:
    player = FUN_14183ec60(rax)
    if player != null && dword[player+0x930] == 4:
        add rsp,0x28
        ret
continue:
restore RCX
add rsp,0x28
mov [rsp+8],rbx              ; instrucción original sobrescrita
jmp 0x141527735
```

`FUN_14183ec60` es la ruta nativa ya usada por `0x1419cfea0` y `FUN_141554500` para obtener el objeto cuyo campo `+0x930` contiene `tutorial_state`. La comparación es de igualdad con 4; null u otro valor sigue el cuerpo original.

### ABI Windows x64

- Entrada con una parte en `RCX`; no se esperan otros argumentos.
- `SUB RSP,0x28` deja 32 bytes de shadow space y 8 bytes para conservar `RCX`.
- Antes de cada `CALL`, `RSP` está alineado a 16 bytes.
- El slot `[RSP+0x20]` no solapa el shadow space ni la dirección de retorno, situada en `[RSP+0x28]` tras reservar el frame.
- Sólo se modifican registros volátiles (`RAX`, `RCX`) y `RSP`, que se restaura en ambos caminos.
- Los helpers nativos deben conservar los no volátiles según la ABI; `RBX` se escribe en el home space mediante la instrucción original antes de reanudar.
- El camino skip hace `RET` al llamante original. El camino original hace `JMP 0x141527735`, sin añadir otra dirección de retorno.
- Los `rel32` fueron recalculados para helper `0x14183ec60`, reanudación `0x141527735`, ramas internas y hook.

### Cave y composición

El backup `ParagonClient-Win64-Shipping.exe.original` tiene SHA-256 `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4`, idéntico al binario analizado. `.text` tiene `VirtualAddress=0x1000` y `PointerToRawData=0x600`, de donde resultan los raw anteriores.

La cueva elegida pertenece a la zona `0x140575d31–0x140575fff` ya catalogada como `CC`. Se comprobaron 128 bytes `CC` desde el nuevo inicio. Ghidra encontró `total_references=0` en `0x140575d90–0x140575de0` (`cave-references.tsv`) y ninguna entrada de función en `.pdata` (`cave-functions.tsv`). El stub de colección existente ocupa `0x140575d31–0x140575d85`; el nuevo rango empieza en `0x140575d90`, deja diez bytes de separación y no se solapa.

## 6. Verificación ejecutada

### Ghidra

Todas las pasadas usaron `OverprimeParallel`, `-process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly` y:

```bash
JAVA_HOME='C:\Program Files\Android\openjdk\jdk-21.0.13.1' \
C:/Users/Pablo/ghidra_12.2_PUBLIC/support/analyzeHeadless.bat \
C:/Users/Pablo/overprime-revival/ghidra/parallel-project OverprimeParallel ...
```

Exportación principal:

```bash
-postScript DecompilePeFunctionsAt \
  C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-onboarding-skip/decompiled \
  141a225ea 141a22603 141c04add 141c04d51 \
  141527779 141527b24 141527dc7 141527f41 \
  14153e550 141534a40 1419cfea0 141853e50
```

Resultado: nueve entradas `ok` en `decompiled/summary.tsv`; log `ghidra/decompile.log`.

Guard y helpers:

```bash
-postScript DisassembleExactRange \
  C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-onboarding-skip/guard-141527730.tsv \
  141527730 1415277d0
-postScript DecompilePeFunctionsAt \
  C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-onboarding-skip/decompiled-helpers \
  14183ec60 14153d080 14153d070 141554500
-postScript ScanAddressReferences \
  C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-onboarding-skip/guard-callers.tsv \
  141527730 14183ec60 141554500 141a19a20 141853e50
```

Resultado: guard desensamblado, `FUN_14153d080` y `FUN_141554500` `ok`, referencias directas exportadas. El helper `0x14183ec60`, sin `.pdata`, quedó como desensamblado dirigido.

Una pasada posterior disparó analizadores amplios pese a `-noanalysis` y fue cancelada tras 803 s; trabajaba en modo read-only y no guardó cambios. `ghidra/callers.log` conserva esa limitación. No se usó su análisis incompleto para las conclusiones.

Exportación corta de callers:

```bash
-postScript DecompilePeFunctionsAt \
  C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-onboarding-skip/decompiled-callers \
  1419cb818 1419d19f2 141839440 141a230fe
```

Resultado: cuatro funciones `ok` en `decompiled-callers/summary.tsv`; log `ghidra/callers-small.log`.

Validación in-memory del candidato, sin guardar el programa:

```bash
-scriptPath C:/Users/Pablo/overprime-revival/server/target/onboarding-skip-probe \
-postScript ValidateOnboardingSkipCandidate \
  C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-onboarding-skip/validated \
  C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-onboarding-skip/candidate-stub.hex
```

Ghidra comprobó los bytes originales y la cueva antes de escribir en memoria, los 81 bytes, destinos directos, tres ramas al camino original, comparación `+0x930==4`, epílogo skip y prologue preservado. Después desensambló el hook y las 19 instrucciones del stub: `validated/summary.tsv` termina `ok` y `validated/validated-layout.tsv` contiene el resultado. El log `ghidra/candidate-validation.log` termina con `Discarding changes ... read-only file`.

Validación posterior del generador de producción: `patch_client.rs` incorporó `--skip-onboarding`. Dos salidas temporales desde el mismo original y con las mismas opciones conocidas, una sin esta opción y otra con ella, conservaron idéntica longitud y tuvieron exactamente 86 diferencias: primero `0x575390..0x5753e0` (81 bytes del stub) y después `0x1526d30..0x1526d34` (cinco del hook). La sonda comprobó el stub completo, `CMP [RAX+0x930],4` y reanudación rel32 en `0x141527735`. Resultado en `validated/production-patch-check.tsv`. Se eliminaron ambas copias, la sonda y sus binarios temporales; esta opción no se desplegó en Steam.

Cierre de nombres y cave:

```bash
-postScript ReadPointersAt \
  C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-onboarding-skip/function-name-pointers.tsv \
  144df7c78 10 144dfbe40 10 144e9fd60 8
-postScript CheckReferencesInRange \
  C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-onboarding-skip/cave-references.tsv \
  140575d90 140575de0
-postScript ReadPeFunctionRanges \
  C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-onboarding-skip/cave-functions.tsv \
  140575d90 140575de1
```

Los scripts se ejecutaron con sus rutas individuales porque el `.bat` dividió una lista combinada de `scriptPath`. Resultados: punteros exportados, cero referencias y cero funciones `.pdata`; logs `ghidra/name-pointers.log` y `ghidra/cave.log`.

### Bytes y generador temporal

El generador temporal bajo `server/target/onboarding-skip-probe` comprobó hash, secciones PE, raw, bytes originales, 128 bytes de cave, longitud 81, destinos `rel32`, ramas y no solape con colección. Resultado:

```text
OK: 81-byte stub, hook raw 0x1526d30, cave raw 0x575390
```

Detalles en `probe-results.txt`. No generó un ejecutable parcheado. Tras la validación de Ghidra y la comprobación de integridad de los TSV se eliminó completo `server/target/onboarding-skip-probe`; no quedan fuentes ni ejecutables de sonda.

## 7. Límites

1. El candidato tiene validación estática de bytes, control de flujo, ABI y cave; no se ejecutó Paragon ni UI. La aceptación visual del skip y del replay manual debe probarla el usuario.
2. Bajo estado 4 se suprimen las escenas automáticas iniciadas por este guard, además del tutorial si el guard las hubiera iniciado. Otras rutas y cualquier estado distinto de 4 conservan el código original.
3. No se demostró una respuesta oficial de onboarding completo ni un sentinel de checkpoint.
4. El enlace nativo cierra el guard y `Play_Tutorial`; el wrapper noserver y la captura cierran el resultado `matching_type=6`. No se afirma una llamada directa inexistente entre `FUN_141554500` y `FUN_141a19a20`.
5. La cueva y el stub no tienen una entrada `.pdata` propia propuesta; como el stub de colección existente, cualquier excepción nativa dentro de los helpers debe conservar las reglas de unwinding del cliente. No se ejecutó ese caso.

## 8. Artefactos

- `runtime-evidence.tsv`, `guard-evidence.tsv`.
- `decompiled/`, `decompiled-helpers/`, `decompiled-callers/`, `guard-141527730.tsv`, `guard-callers.tsv`.
- `function-name-references.tsv`, `function-name-pointers.tsv`, `player-helper-14183ec60.tsv`.
- `candidate-patch.tsv`, `candidate-stub.hex`, `candidate-layout.tsv`.
- `validated/summary.tsv`, `validated/validated-layout.tsv`.
- `cave-references.tsv`, `cave-functions.tsv`, `raw-validation.tsv`, `probe-results.txt`.
- `ghidra/`: logs de reproducción.

No se modificó producción ni se creó un estado oficial de onboarding completo.
