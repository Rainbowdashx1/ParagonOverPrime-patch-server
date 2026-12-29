# Sonda pasiva de lobby Equipment: OPRP0006

**Fuente + artefacto de observación aislado. Sin despliegue, ejecución UI ni validación runtime.** Se añadió `--probe-lobby-skin-equip` sobre la base exacta `131b0bd1…`. El candidato registra tab2, binding, click y marcadores del handler usando el writer `.oplog` existente. No fuerza Equipment, no cambia valores del juego y no añade una corrección funcional.

## Resultado

1. Nuevo modo selectivo en `server/src/bin/patch_client.rs`, con base SHA-256 `131b0bd11a755248339c14ac31c2f80ef28679fb67d36293027d228cfc56972e`.
2. Seis eventos nuevos con magic **`OPRP0006`**, registros de 256 bytes y secuencia atómica compartida con la sonda v2.
3. Tab2 registra HeroID, SkinID, Equipment, ButtonState, Enabled, delegate code y contexto crudo asociado. Los punteros padre/Equipment tienen guard nula; no se recorren objetos ni se llaman getters.
4. Binding y thunk tienen contadores. Los tres marcadores handler registran AL, segundo HeroID y RDX/R8 antes del constructor.
5. Se reutiliza exactamente `LOCK XADD` en `0x1468d38e8` y writer `0x1468d3730`. No hay imports, heap, TLS ni E/S nueva.
6. `.oplog` completo y el tail AddBot de `0x110` permanecen byte por byte iguales. También se conservan d88, fallback 131b, draft-access, HasSkin, Karma y `.pdata`.
7. Candidato: `server/target/agent-lobby-equip-probe/ParagonClient-Win64-Shipping-lobby-equip-probe.exe`, SHA-256 **`499e69846cbc283532312ecc157805fd4913ac037189d78b7c045c51ebfbecd0`**.
8. Manifiesto: `server/target/agent-lobby-equip-probe/manifest.txt`.
9. Diff de 575 posiciones, determinismo, idempotencia, bases/flags, replay, ABI, cuevas, modelos, Cargo y desensamblado Ghidra del entregable final pasaron.

## 1. Alcance y estado activo

Archivos modificados/creados:

- **Fuente:** `server/src/bin/patch_client.rs`.
- **Candidato aislado:** `server/target/agent-lobby-equip-probe/ParagonClient-Win64-Shipping-lobby-equip-probe.exe`.
- **Manifiesto:** `server/target/agent-lobby-equip-probe/manifest.txt`.
- **Informe:** `analysis-lobby-data/agent-lobby-skin-equip/runtime-probe/INFORME.md`.
- Trabajo temporal bajo `server/target/agent-lobby-equip-probe/work/`, eliminado al cerrar.

No se instaló Steam/`client-patched`, no se ejecutó UI, no se reiniciaron servicios, no hubo descargas y no se editó producción aparte de `patch_client`. Tampoco se generó `probe.bin` ni se modificó estado de cuenta.

Hashes activos al cierre:

```text
Steam activo          131b0bd11a755248339c14ac31c2f80ef28679fb67d36293027d228cfc56972e
client-patched activo 131b0bd11a755248339c14ac31c2f80ef28679fb67d36293027d228cfc56972e
base retenida         131b0bd11a755248339c14ac31c2f80ef28679fb67d36293027d228cfc56972e
candidato sonda       499e69846cbc283532312ecc157805fd4913ac037189d78b7c045c51ebfbecd0
tamaño candidato      107014536
```

La V positiva de draft skins y gameplay es contexto conservado. Esta entrega no ejecuta ni declara una nueva V de lobby o draft.

## 2. Writer y ruta de log reutilizados

La instrumentación v2 ya instalada contiene:

```text
Snapshot v2 (no usado)     0x1468d32f0
Writer                     0x1468d3730
Secuencia qword            0x1468d38e8
Ruta UTF-16                0x1468d37a8
Registro writer            256 bytes
```

El writer existente acepta `RCX=registro` y ejecuta `CreateFileW(FILE_APPEND_DATA, OPEN_ALWAYS)`, `WriteFile(...,256,...)`, `CloseHandle`. Ignora errores de E/S para que el juego continúe. La sonda nueva no llama el snapshot v2 ni ningún getter.

Ruta conservada:

```text
C:\Users\Pablo\overprime-revival\analysis-lobby-data\agent-selection-runtime-probe\direct-tabs\probe.bin
```

El archivo se abre en append. Puede contener registros `OPRP0002` y `OPRP0006`; el decodificador debe filtrar por magic y ordenar por la secuencia compartida. Un gap de secuencia puede ser otro evento v2 o E/S fallida, no debe rellenarse por inferencia.

## 3. Eventos y datos

| ID | Hook | Registro |
|---:|---:|---|
| `0x40` | `0x141937240` tab2 | HeroID, SkinID, Equipment, estado, Enabled, delegate y contexto |
| `0x41` | `0x141937b6c` binding | Contador de ejecución del writer Equipment |
| `0x42` | `0x141919020` thunk | Contador de click que llega al thunk |
| `0x43` | `0x14191745b` predicado | Payload = RAX original; AL es el resultado HasSkin/HasHero |
| `0x44` | `0x14191749c` segundo HeroID | Payload = qword original `S+0x58` |
| `0x45` | `0x1419174b7` preconstructor | RDX=HeroID y R8=SkinID originales; después se reejecuta el CALL |

`0x45` se escribe inmediatamente antes del CALL original a `0x1414f9260`. Demuestra llegada al preconstructor, no finalización del constructor ni éxito de transporte.

### Layout OPRP0006

Todos los valores son little-endian. Campos no aplicables y reservados quedan a cero.

| Offset | Campo |
|---:|---|
| `0x00` | 8 bytes `OPRP0006` |
| `0x08` | event ID u32 |
| `0x0c` | tamaño u32 = 256 |
| `0x10` | secuencia compartida u64 |
| `0x18` | hook VA u64 |
| `0x20` | Collection_Hero para tab2; cero en otros eventos |
| `0x28` | Equipment para tab2 |
| `0x30` | HeroID leído de `Collection_Hero+0x284` |
| `0x38` | SkinID leído de `Collection_Hero+0x294` |
| `0x40` | ButtonState, byte de `Equipment+0x260` |
| `0x41` | Enabled, byte de `Equipment+0x261` |
| `0x48` | delegate code de `Equipment+0x2a0` |
| `0x50` | contexto crudo de `Equipment+0x2c8`; nunca se desreferencia |
| `0x58` | payload de predicate/second HeroID |
| `0x60` | RDX original; HeroID en preconstructor |
| `0x68` | R8 original; SkinID en preconstructor |
| `0x70..0xff` | cero/reservado |

Para tab2, si Collection_Hero es nulo no se leen sus campos. Si Equipment es nulo, se registra el puntero cero y no se leen estado/delegate. Un Equipment no nulo no se presenta como validación UObject adicional; la sonda sólo repite lecturas directas acotadas en el flujo que ya usa ese widget.

## 4. Hooks, stubs y replay

| Evento | Stub VA / capacidad | Continuación original |
|---|---|---|
| Tab2 | `0x140548fbe`, 48/66 | Replay `MOV [RSP+0x10],RBX`; salto `0x141937245` |
| Binding | `0x14059fe00`, 53/64 | `MOV RCX,0x141919020`; salto `0x141937b73` |
| Thunk | `0x140537c50`, 43/48 | Tail-jump `0x1419173a0` |
| Predicate | `0x14053ad49`, 50/55 | Replay `TEST AL,AL`; destinos true/false originales |
| Second HeroID | `0x14053fb05`, 51/59 | Replay CMP; salto al JZ original `0x1419174a2` |
| Preconstructor | `0x14054048d`, 48/51 | CALL `0x1414f9260`; retorno `0x1419174bc` |

El emisor común ocupa 233/256 bytes en `0x1468d2100`. El finalizador ocupa 52/60 en `0x1405570c4` y realiza secuencia, writer y restauración.

Binding no reejecuta el `LEA RCX,[RIP]` original en otra ubicación: eso cambiaría su destino. El stub escribe el mismo valor `RCX=0x141919020` con `MOV imm64` y conserva flags.

Second HeroID usa `PUSH [RSP+0x60]` después del `PUSH RAX` inicial, equivalente al original `[S+0x58]`. Después restaura RAX y reejecuta `CMP [RSP+0x58],0`.

## 5. ABI y conservación de registros

Cada stub:

1. Guarda RAX original y empuja payload, evento, hook VA y continuación.
2. Salta al emisor común.
3. El emisor guarda `RAX,RCX,RDX,RDI,R8,R9,R10,R11` y `RFLAGS`.
4. Alinea RSP dinámicamente a 16, reserva shadow space y registro de 256 bytes en stack.
5. Guarda el puntero de pila anterior, inicializa el registro y toma sólo los campos permitidos.
6. El finalizador obtiene secuencia con `LOCK XADD`, llama al writer conocido y restaura todos los registros/flags/RSP.
7. La continuación usa `LEA RSP+0x18` y `POP RAX`, sin alterar flags, antes del replay original.

RBX, RBP, RSI, R12–R15 no son modificados por el emisor; RDI se guarda/restaura porque se usa para inicializar el registro. El writer conserva sus no volátiles según ABI. Las rutas instrumentadas son enteras y no tienen dependencias XMM vivas; binding carga sus XMM después de la continuación.

No hay llamadas nativas nuevas salvo el writer. El CALL del constructor es original y se conserva en el stub preconstructor. No hay asignaciones, TLS, escrituras de ProductClientData/inventario, broadcasts ni solicitudes forzadas.

## 6. Cuevas y no solapes

| Segmento | Raw / VA | Uso/capacidad | Fill restante |
|---|---|---:|---|
| Universal `.oprev` | `0x660b500 / 0x1468d2100` | 233/256 | 23 bytes 00 |
| Finish | `0x5566c4 / 0x1405570c4` | 52/60 | 8 bytes CC |
| Tab2 | `0x5485be / 0x140548fbe` | 48/66 | 18 bytes CC |
| Binding | `0x59f400 / 0x14059fe00` | 53/64 | 11 bytes 00 |
| Thunk | `0x537250 / 0x140537c50` | 43/48 | 5 bytes CC |
| Predicate | `0x53a349 / 0x14053ad49` | 50/55 | 5 bytes CC |
| Second | `0x53f105 / 0x14053fb05` | 51/59 | 8 bytes CC |
| Preconstructor | `0x53fa8d / 0x14054048d` | 48/51 | 3 bytes CC |

Todas las cuevas `.text` tienen cero referencias y ninguna solapa `.pdata`. Finish empieza exactamente después del stub lifecycle existente. La segunda página `.oprev` es file-backed, Ghidra la mapea y desensambla; la primera página direct-tabs de `0x100` bytes no cambia.

Se descartaron `0x143cc33c0`, `0x143cc3a84`, `0x143cc5ce0` y `0x143cc6238`: aunque contenían ceros y no tenían referencias, `.pdata` demuestra que están dentro de funciones.

`.oplog` raw `0x660b600..0x660c000` no se usa como cave: blob y AddBot ya ocupan todo. El tail AddBot `0x660bef0..0x660c000` de `0x110` se comparó completo.

## 7. Implementación y hashes

Puntos principales:

- constantes/base: `server/src/bin/patch_client.rs:419`;
- generador emisor/stubs: `:2723`;
- precondiciones: `:2987`;
- aplicación/verificación: `:3007`.

Desde `server/`:

```bash
cargo build --offline --bin patch_client \
  --target-dir target/agent-lobby-equip-probe/work/cargo-target

target/agent-lobby-equip-probe/work/cargo-target/debug/patch_client.exe \
  --input target/agent-lobby-skin-equip/ParagonClient-Win64-Shipping-lobby-skin-equip.exe \
  --output target/agent-lobby-equip-probe/ParagonClient-Win64-Shipping-lobby-equip-probe.exe \
  --probe-lobby-skin-equip
```

Resultado:

```text
original_sha256=131b0bd11a755248339c14ac31c2f80ef28679fb67d36293027d228cfc56972e
patched_sha256=499e69846cbc283532312ecc157805fd4913ac037189d78b7c045c51ebfbecd0
changed_positions=575
universal_length=233
finish_length=52
```

Hashes finales:

```text
patch_client.rs             242f7c6171f09ce3c5acf9b4089a7ac3c3d060d5d7bda871cfb488f5087fe028
patch_client.exe validación b107f537336f96b97ae693d8785d73f7018279f36e43f13f919428ac806b0a76
candidato                   499e69846cbc283532312ecc157805fd4913ac037189d78b7c045c51ebfbecd0
```

## 8. Validación

### Independiente PE/diff/modelos

Una sonda Rust `std` temporal comparó base y candidato completos:

```text
PASS eight caves pristine in base, used lengths bounded and trailing fill preserved; no overlaps
PASS full-file diff exactly575 effective positions and every change is inside six hooks/eight approved caves
PASS all hook/stub/universal/finish branches, continuation imm64, shared sequence and existing writer targets
PASS every displaced instruction is replayed; second payload reads original S+0x58; predicate branches and request CALL/return preserved
PASS complete .oplog/blob/AddBot0x110/.pdata and d88/fallback/draft-access/Karma/HasSkin preservation; no imports or sections added
MODEL PASS OPRP0006 tab2 layout: HeroID1016 Skin1016003 state0 enabled1 delegate141919020 context preserved; reserved bytes zero
MODEL PASS null parent/Equipment leaves payload zero and never dereferences unknown context objects
MODEL PASS delegate absent+thunk0=binding; present+thunk0=input; thunk1+preconstructor0=handler; preconstructor1+capture0=transport
ALL_INDEPENDENT_LOBBY_EQUIP_PROBE_CHECKS_PASSED
```

### Ghidra del entregable final

`PseudoDisassembler` lineal desensambló universal, finish y los seis stubs sobre el propio `499e…`. Verificó:

- `MOV RCX,0x141919020` en binding;
- `PUSH [RSP+0x60]` y replay CMP en second;
- CALL `0x1414f9260` y retorno original en preconstructor;
- secuencia `LOCK XADD [0x1468d38e8]`;
- CALL writer `0x1468d3730`;
- POPs/POPFQ/RET y todas las continuaciones.

La cueva `.oprev` final tiene `total_references=0`. El proyecto de importación se elimina.

### Determinismo, rechazos y regresión

- Segunda generación: mismo SHA `499e…` y `cmp -s` completo PASS.
- Idempotencia: candidato rechazado sin salida.
- Bases d88 y 980f: rechazadas sin salida.
- Flags unlock-lobby-skin-equip, Karma y CDN: rechazados sin salida.
- Modo anterior `--unlock-lobby-skin-equip`: regeneró exactamente 131b.

### Cargo

Desde `server/`, con target temporal:

```bash
cargo fmt --all -- --check
cargo test --offline
cargo build --offline
```

Todos terminaron con código 0. Lib/main/patch_client/doc-tests `ok`; el crate conserva 0 tests unitarios.

## 9. Prueba manual mínima

Esta tarea no ejecutó la sonda. Para obtener una sesión limpia:

1. Con el juego cerrado, el orquestador hace respaldo de 131b e instala **499e** de forma coordinada. Verificar SHA antes de iniciar.
2. Renombrar cualquier `probe.bin` anterior en `direct-tabs/` para conservarlo y evitar mezclar sesiones.
3. Iniciar manualmente y abrir **lobby → Aurora → Aspectos directamente**. No visitar Overview/tab 0/1 antes de Aspectos, porque podría instalar el binding que se quiere medir.
4. Elegir El corazón helado `1016003`; comprobar preview/modelo como antes.
5. Pulsar **Equipment una sola vez**. No pulsar repetidamente ni usar doble click de tarjeta como sustituto.
6. Cerrar el cliente normalmente y conservar:
   - `analysis-lobby-data/agent-selection-runtime-probe/direct-tabs/probe.bin`;
   - el JSONL frontal de esa misma sesión;
   - hashes del cliente instalado.
7. Decodificar registros de 256 bytes con magic `OPRP0006`, ordenar por secuencia y tomar el último evento tab2 con HeroID `1016`/SkinID `1016003`.

El writer cierra el archivo por registro, pero el cierre ordenado conserva la sesión y evita mezclar otro arranque. Si no existe `probe.bin`, comprobar ruta/permisos y si tampoco hay eventos v2: ausencia de archivo no identifica un guard.

## 10. Interpretación

1. **Delegate ausente/distinto de `0x141919020`, binding 0 y thunk 0:** falta binding en tab2. El siguiente candidato funcional debe reutilizar el delegate nativo, no otro fallback HeroID.
2. **Delegate `0x141919020`, thunk 0:** gate de input/ButtonState/Enabled/hitability. `ButtonState=3` es Disabled y Enabled 0 es false. El texto “Objeto en posesión” no altera esta interpretación.
3. **Thunk 1 y preconstructor 0:** revisar predicate/second:
   - predicate AL0: predicado HasSkin/HasHero false;
   - predicate AL1 y segundo HeroID0: salida por segundo HeroID;
   - preconstructor0 sin esos casos: comparar secuencia con salidas previas del handler.
4. **Preconstructor 1 con RDX=1016/R8=1016003 y captura sin request:** separar constructor/transporte. El evento no prueba que el constructor retornó ni que WriteFile de red ocurrió.
5. **Constructor/request presente en JSONL:** investigar ACK/persistencia como etapa posterior, no binding/input.

Si el delegate es distinto aunque el contador binding sea positivo, conservar Equipment/contexto y la secuencia: pudo existir otra actualización o puntero distinto; no forzar un segundo binding a ciegas.

## 11. Rollback

Con el juego cerrado, restaurar el respaldo activo `131b0bd1…`. Conservar `probe.bin` y el JSONL antes de cualquier reintento. No hay cambios servidor que revertir. La sonda no modifica durable/Account/ProductClientData, por lo que el rollback es sólo del ejecutable y archivo de diagnóstico.

Si draft/gameplay mostrara una regresión inesperada, restaurar 131b inmediatamente y conservar log/captura; los bytes d88/fallback/draft-access se verificaron estáticamente, pero esta entrega no declara V runtime.

## 12. Incidencias corregidas

- La primera generación rechazó `PUSH imm32` para VAs superiores a 4 GiB. Se cambió el protocolo a `MOV RAX,imm64; PUSH RAX`, guardando/restaurando RAX original.
- El candidato `29c…` leía el segundo HeroID con desplazamiento incorrecto tras el push inicial. Fue descartado y corregido a `PUSH [RSP+0x60]`.
- El candidato `d057…` reejecutaba el LEA RIP-relative de binding en otra ubicación. Ghidra mostró el destino incorrecto; fue descartado y sustituido por `MOV RCX,imm64`.
- Dos pasadas `DisassembleCommand` siguieron flujos externos y fueron canceladas. La pasada final usó `PseudoDisassembler` lineal y terminó en aproximadamente 70 segundos.
- Una prueba negativa usó inicialmente una ruta 980f inexistente; se repitió con el artefacto correcto. Una regresión temporal pidió `--overwrite` por salida preexistente; se borró ese temporal y se repitió correctamente.

El único candidato conservado es `499e…`; los hashes intermedios no deben instalarse.

## 13. Limpieza y handoff

Se conservan únicamente:

```text
server/target/agent-lobby-equip-probe/ParagonClient-Win64-Shipping-lobby-equip-probe.exe
server/target/agent-lobby-equip-probe/manifest.txt
```

además de la fuente y este informe. Se eliminan `work/`, sondas Rust/Java, EXE/PDB, Cargo target, proyectos Ghidra, deterministic/regression EXE y logs auxiliares.

Handoff: ejecutar la sesión manual limpia y decodificar OPRP0006. La decisión binding/input/handler/transporte debe basarse en delegate, contadores y marcadores reales antes de preparar cualquier fix posterior.
