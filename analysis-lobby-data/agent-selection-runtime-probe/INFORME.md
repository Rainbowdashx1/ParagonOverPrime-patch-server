# Diagnóstico de ejecución de selección y sonda nativa

**Etiqueta: Investigación.** No es una corrección funcional, no está desplegada y no tiene validación visual ni runtime.

## 1. Objetivo y alcance

Se investigó por qué el cliente triple SHA-256 `1082d8438c04310c077ecd680bfc0b85f25cc0717d652b9604e7040df91b13d7` sigue mostrando Vista/Aspectos/Gesto sin héroe y emite `hero_mastery_detail_info` con `hero_id:0`.

Todo archivo creado pertenece a `analysis-lobby-data/agent-selection-runtime-probe/`. No se modificó `patch_client.rs`, producción, Steam, `client-patched`, servidor, servicios, capturas, assets ni documentación compartida. Las lecturas externas al directorio fueron evidencia de Ghidra, assets, capturas e informes existentes.

Se leyeron `AGENTS.md`, `docs/PROJECT_STATE.md`, `docs/ARCHITECTURE.md`, `docs/VALIDATION_MATRIX.md` y `docs/AGENT_HANDOFF.md`. Los cinco servicios existentes estaban activos; no se detuvieron, reiniciaron ni tocaron sus artefactos.

## 2. Hecho runtime que hay que explicar

En `captures/front/1798402346383-1-127.0.0.1_49881-packets.jsonl`:

- líneas 5–6: inventario 41/227/58 y `user_equip_not` con héroe/equipamiento;
- líneas 21 y 37: `hero_mastery_detail_info` con `hero_id:0`;
- líneas 22–23 y 38–39: el servidor responde con 1002.

Steam y `client-patched` se comprobaron de nuevo mediante `sha256sum`: ambos tienen SHA1082d843…. Esto confirma que el fallo visual ocurrió con selección218 + lifecycle188 + onboarding81 instalados. La validación estática anterior de esos bytes no demuestra que los hooks se ejecuten ni que publiquen selección.

### Precisión sobre el cero capturado

`0x141934fef–0x141935011` convierte `Collection_Hero+0x284` a cadena y después usa `_wtoi`. Por tanto, el request cero demuestra el resultado de esa conversión, pero **no distingue por sí solo un qword cero de un qword no cero inválido/no convertible**. La sonda guarda el qword crudo para resolver esta ambigüedad.

## 3. Verificación UMG/Ghidra del camino de apertura

### Collection_Hero y cambio de pestaña

Los assets `Collection_Hero.uasset/.uexp` contienen `ExecuteUbergraph_Collection_Hero`, `Custom_Open`, `Custom_Close`, `Construct` y `Bind_Collection_Hero_List`. `Custom_Open`, `Custom_Close` y `Construct` tienen exports de 58 bytes, consistentes con implementación nativa; el paquete no contiene un algoritmo Blueprint directo `SelectHeroSlot`.

`Collection_Hero_List.uasset/.uexp` contiene 50 exports, slots y `Bind_WrapBox_HeroIconSlots`, sin `ExecuteUbergraph`. La población de héroes es nativa.

La exportación nueva `OverprimeParallel -noanalysis -readOnly` confirmó:

1. `FUN_14192f120` carga `0x141934ea0` en `0x14192f13f` y lo registra en `owner+0x360`; también carga `0x141935780` en `0x14192f1ad` y lo enlaza a `owner+0x378`.
2. `FUN_141934ea0` procesa pestañas 1/2/3/4. El sitio `0x141934f25` pertenece a ese camino nativo, antes del dispatch Vista/Aspectos/Gesto/Maestría.
3. La guarda `0x141934ec8` sale si la pestaña actual ya es la solicitada; en ese caso no se alcanza el hook.
4. Maestría se construye en la misma función a partir de `Collection_Hero+0x284`.

Conclusión: el sitio de selección pertenece al camino nativo de cambio de pestaña del widget examinado. La captura no es una traza de ejecución del sitio; eso es precisamente lo que debe registrar la sonda.

### Collection_Hero_List y post-población

1. `FUN_141956660` carga `FUN_14197f830` en `0x1419566ae` y termina con tail jump en `0x1419566f6`: `NativeConstruct` entra directamente en población.
2. `FUN_141965c90`, thunk de actualización, salta a población sólo si `R8B != 0`; puede retornar antes si es cero.
3. Cada slot válido se configura en `0x141980161` y se añade al panel en `0x141980170`.
4. `0x141980290` es el call del stack cookie en el epílogo normal, después del bucle y liberaciones. `R13` conserva la lista.

Conclusión: el lifecycle pertenece al epílogo normal de población, no directamente a `Custom_Open`. Puede no ejecutarse si no se llama a población o si el thunk sale por `R8B==0`; `NativeConstruct` sí tiene el tail call directo.

Evidencias: `umg-path-evidence.tsv`, `opening-references.tsv`, `disassembly/tab-open.tsv`, `disassembly/list-population-epilogue.tsv`, `decompiled/` y hashes de assets en `base-hashes.tsv`.

## 4. Guards que pueden impedir publicación

La matriz completa está en `guard-matrix.tsv`. Los casos relevantes son:

### Selección `0x141934f25`

- salida previa por pestaña ya activa;
- `InventoryClientData == 0`;
- `Collection_Hero+0x284 != 0`: conserva el valor aunque sea inválido;
- `Collection_Hero+0x2d8 == 0`: sale antes de usar pending/selección;
- prioridad pending `+0x28`, lista `+0x278`, selected `+0x30`: usa el primer valor no cero sin validar su HeroID;
- primer HeroID del helper igual a cero;
- owner/delegate sin receptor: pending/selected pueden cambiar sin que el receptor escriba el widget.

### Lifecycle `0x141980290`

- `R13 == 0`;
- `settings+0x50 != 0`: sale antes de seleccionar;
- `list+0x278 != 0`: dedupe, incluso si el valor crudo es inválido;
- inventario nulo;
- pending `+0x28 != 0` o selected `+0x30 != 0`: dedupe, también para valores inválidos;
- primer HeroID cero;
- owner nulo: los setters ya se ejecutaron, pero no hay broadcast;
- delegate con contador cero: broadcast sin receptor que escriba `Collection_Hero+0x284`.

No hay evidencia runtime todavía para afirmar cuál de estas ramas ocurrió. En particular, un pending/selected no cero inválido puede inhibir lifecycle y, al mismo tiempo, producir cero en la conversión de Maestría.

## 5. Sonda nativa propuesta

### Comportamiento

Se cambian únicamente los destinos de los dos hooks ya existentes para entrar en wrappers de observación. Cada wrapper:

1. registra estado pre;
2. llama al stub original instalado de selección/lifecycle;
3. conserva el resultado;
4. registra estado post;
5. restaura stack/registros y retorna a la continuación original.

No se llaman setters ni broadcasts desde la sonda. El helper de primer slot sólo escribe su resultado en un local de stack. Los getters usados son rutinas originales de lectura. Los stubs218/188 y onboarding81 permanecen intactos.

Eventos del archivo:

```text
1 selection_pre   2 selection_post
3 lifecycle_pre   4 lifecycle_post
```

Cada evento escribe un registro binario de 160 bytes con magic `OPRP0001`, hook, contexto, widget, inventario, lista, valores crudos `+0x284/+0x28/+0x30/+0x278`, settings y `+0x50`, owner, tres qwords del delegate, primer HeroID real del helper y panel. `record-layout.tsv` define todos los offsets.

`Collection_Hero+0x284` se muestrea en eventos de selección, donde `RDI` es el widget. En lifecycle `R13` es la lista y no se ha demostrado un back-pointer al padre; los campos widget de esos registros permanecen cero por diseño, no como afirmación sobre el widget real.

### Archivo e imports existentes

La ruta UTF-16 absoluta es:

```text
C:\Users\Pablo\overprime-revival\analysis-lobby-data\agent-selection-runtime-probe\probe.bin
```

Se abre con `CreateFileW(FILE_APPEND_DATA, OPEN_ALWAYS)`, se escribe con `WriteFile` y se cierra con `CloseHandle` en cada registro. Los fallos de archivo se ignoran y el juego continúa por el stub original.

Imports verificados en el ejecutable:

```text
CreateFileW  IAT 0x1444b8978
WriteFile    IAT 0x1444b8460
CloseHandle  IAT 0x1444b8908
```

No se añaden DLLs, dependencias ni APIs externas al ejecutable.

### Hooks candidatos

```text
Selección VA 0x141934f25:
  actual triple E8 07 0E C4 FE
  sonda         E8 94 40 C1 FE  -> 0x140548fbe

Lifecycle VA 0x141980290:
  actual triple E8 73 6D BD FE
  sonda         E8 2F 6E BD FE  -> 0x1405570c4
```

### Cuevas y datos

| Segmento | Raw | VA | Uso/capacidad |
|---|---:|---:|---:|
| Wrapper selección | `0x5485be` | `0x140548fbe` | 53/66 |
| Wrapper lifecycle | `0x5566c4` | `0x1405570c4` | 60/60 |
| Snapshot | `0x575461` | `0x140575e61` | 414/415 |
| Writer principal | `0x59ee9a` | `0x14059f89a` | 70/102 |
| Writer cola | `0x59f400` | `0x14059fe00` | 52/64 |
| Ruta UTF-16 | `0x5d26b42` | `0x145d27f42` | 186/190 |

Los cinco rellenos de código no tienen solape `.pdata` ni referencias externas (`selected-cave-audit.tsv`). La ruta ocupa padding raw de fin de `.rdata`, con cero referencias (`path-padding-references.tsv`). Se descartó el relleno interno `0x144f070dd`: el contexto mostró una tabla de ceros y no se podía garantizar que fuera inerte.

No se solapan con selección raw `0x575331+218`, onboarding `0x575410+81` ni lifecycle raw `0x556608+188`.

### ABI y stack

- Wrapper selección: `SUB/ADD RSP,0x28`; conserva `RAX` del stub antes del registro post.
- Wrapper lifecycle: `SUB/ADD RSP,0x48`; conserva `RCX` del stack cookie antes del stub y `RAX` después.
- Snapshot: siete registros no volátiles guardados y `SUB/ADD RSP,0x110`; shadow space y argumentos de llamada están separados del registro.
- Writer: guarda `RBX`, usa `SUB/ADD RSP,0x50`; handle y bytes escritos tienen locales propios.
- `RSP mod 16 = 0` antes de cada call. `RDI/R13` y los demás no volátiles usados se restauran.

## 6. Hash candidato, sin escribir ejecutable

Base obligatoria:

```text
1082d8438c04310c077ecd680bfc0b85f25cc0717d652b9604e7040df91b13d7
```

Aplicando `probe-patches.tsv` sólo en memoria:

```text
Candidato sonda: 49a9fc9eb32a675898b421f1012b7be0760c84e18f1f916dc53edbd0b94dbef0
Posiciones modificadas: 742
Ejecutable escrito: no
```

`candidate-sha256.tsv`, `candidate-diff.tsv` y `probe-patches.tsv` contienen hash, diff y bytes exactos. No existe un EXE candidato en el directorio.

## 7. Validación ejecutada

1. `sha256sum` sobre Steam y `client-patched`: ambos SHA1082d843….
2. `build_runtime_probe.py`: precondiciones de bytes/hash, mappings PE, capacidad y solapes; resultado final:
   - snapshot 414/415;
   - wrappers 53/66 y 60/60;
   - writer 70/102 + 52/64;
   - ruta 186/190;
   - candidato SHA49a9fc9e…ef0.
3. Ghidra `OverprimeParallel -noanalysis -readOnly`: decompilaciones, referencias, imports, cuevas y padding de ruta.
4. Ghidra `OverprimeQuick -noanalysis -readOnly`: aplicación transient original+triple+sonda, desensamblado completo, hooks y **19 relocaciones** verificadas; cambios descartados. Se usó Quick para la última pasada porque Parallel quedó bloqueado por otro proceso en dos intentos.
5. Decodificador probado con un registro sintético de 160 bytes: evento, contador/capacidad del delegate correctos.

Durante la revisión independiente, Ghidra detectó que una iteración intermedia escribía el campo del registro `+0x80` como desplazamiento `-0x80`. Se corrigió a `48 89 83 80 00 00 00`; se regeneraron bytes/hash y se repitió la validación. El hash final entregado es exclusivamente el de esa versión corregida.

Resultados: `probe-validation.tsv`, `ghidra-probe-summary.tsv`, `ghidra-probe-disassembly.tsv`, `probe-relocations.tsv`.

No se ejecutó Cargo porque no se modificó Rust ni se creó una sonda Rust. No se ejecutó cliente/UI ni servicios.

## 8. Límites

1. La sonda no se ha ejecutado. Su comportamiento real, permisos de archivo y ausencia de efectos de timing requieren la prueba del usuario.
2. Añade llamadas originales de lectura y E/S de archivo; aunque conserva ABI y stubs, puede cambiar el tiempo de ejecución.
3. No tiene timestamps ni identificador de thread; los pares pre/post se interpretan por orden de append en el flujo UI.
4. Un `pre` sin `post` indicaría que el stub no retornó o que el proceso terminó, pero no identifica por sí solo la causa.
5. Si no aparece `probe.bin`, puede significar que ningún hook se alcanzó o que `CreateFileW` falló. Hay que comprobar existencia/permisos del directorio antes de interpretar.
6. Lifecycle no muestrea directamente el widget padre; el primer slot se registra como HeroID del helper y panel, no como puntero al slot.
7. La sonda no repara selección ni fuerza HeroID. No debe describirse como candidato funcional de selección.

## 9. Prueba concreta que debe hacer el usuario/orquestador

1. El orquestador aplica `probe-patches.tsv` únicamente sobre SHA1082d843…, verifica SHA49a9fc9e…ef0 y las 742 posiciones de `candidate-diff.tsv`. Este trabajo no se aplicó aquí.
2. Conservar respaldo del triple y retirar/renombrar cualquier `probe.bin` anterior.
3. El usuario inicia manualmente el cliente sonda, abre Colección y visita Vista, Aspectos, Gesto y Maestría. Si puede seleccionar un héroe manualmente, hacerlo una vez y cambiar de pestaña.
4. Cerrar el cliente y conservar `probe.bin` más el JSONL de esa misma sesión.
5. Decodificar:

```bash
python analysis-lobby-data/agent-selection-runtime-probe/scripts/decode_probe_log.py \
  analysis-lobby-data/agent-selection-runtime-probe/probe.bin
```

Interpretación para el siguiente agente:

- sin eventos de selección pero requests de Maestría: revisar si se usa otro constructor/camino de apertura;
- selección con lista cero y lifecycle posterior con lista válida: orden cubierto, examinar guards lifecycle;
- `settings_50 != 0`: guard original activo;
- `inventory_28`, `inventory_30` o `list_278` no cero: comparar el valor crudo con HeroIDs reales antes de aceptar el dedupe;
- `first_slot_hero=0`: lista/panel/helper sin HeroID útil;
- `owner=0` o `delegate_count=0`: publicación sin receptor;
- post con pending/selected no cero y widget crudo cero: fallo de publicación/receptor;
- post con widget no cero pero request cero: investigar conversión o un reset posterior, no añadir otro setter a ciegas.

## 10. Artefactos y limpieza

- `INFORME.md`: investigación y handoff.
- `umg-path-evidence.tsv`, `guard-matrix.tsv`: camino y guards.
- `decompiled/`, `disassembly/`, `opening-references.tsv`: evidencia Ghidra nueva.
- `code-caves.tsv`, `selected-cave-audit.tsv`, `data-caves.tsv`, `path-padding-references.tsv`: cuevas.
- `create-file-calls.tsv`, `write-file-calls.tsv`, `close-handle-calls.tsv`, `flush-file-calls.tsv`: imports.
- `probe-patches.tsv`, `probe-layout.tsv`, `probe-relocations.tsv`: bytes y destinos.
- `candidate-sha256.tsv`, `candidate-diff.tsv`, `base-hashes.tsv`: hashes/diff.
- `record-layout.tsv`, `log-path.txt`, `scripts/decode_probe_log.py`: formato y decodificación.
- `ghidra-probe-disassembly.tsv`, `ghidra-probe-summary.tsv`, `probe-validation.tsv`: validación.
- `scripts/`: generadores y validadores reproducibles de investigación.

Se eliminó `__pycache__`; no se generaron EXE, PDB, targets Rust, logs binarios ni procesos temporales. No hay tareas de fondo de este trabajo. El siguiente paso es aplicar la sonda bajo coordinación y decodificar una sesión real antes de proponer otro hook.
