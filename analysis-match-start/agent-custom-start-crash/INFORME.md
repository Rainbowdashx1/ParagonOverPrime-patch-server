# Crash Custom standalone al iniciar: vtable inválida en el viaje diferido

**Etiqueta: Investigación.** No se modificó producción, patcher, plantillas, cliente, servidor ni documentación compartida. No se ejecutó juego/UI, no se instalaron herramientas y no se reiniciaron servicios.

## 1. Resultado ejecutivo

1. Los dos minidumps fijan el mismo RIP: **`0x1414e1489: CALL qword ptr [RAX+0x160]`**, dentro del getter `PartyInfo (0x1414e1480)`. La instrucción anterior carga `RAX=[RCX]`.
2. El objeto `RCX` es el `PlayerController` capturado por la ruta `UseDediServer:false`; no es un bot ni `CustomMatchClientData`.
3. En un crash `RAX=0`, por lo que la lectura de vtable es exactamente `0x160`. En el otro `RAX=0x01000c000000686a`; la dirección efectiva `0x01000c00000068ca` no es canónica y Windows reporta lectura `-1`.
4. El fallo está al inicio de `0x14175bfb0`, antes de `ClientTravelInternal`, GameMode, spawn o IA. No se leen nombres, IDs, Level, readiness ni posiciones de bots en la instrucción que falla.
5. Cada `custom_ls_gameStart_Not` programa un timer nativo independiente de 1 s con el controlador capturado. La captura contiene cuatro pushes idénticos porque el servidor no tiene latch de inicio. Esto proporciona un mecanismo concreto para callbacks tardíos con un controlador destruido/reutilizado.
6. **No se puede afirmar todavía si falló el primer timer o uno posterior.** El heap del controlador no está incluido en los dumps y no hay un contador de timer en el contexto. Los clicks repetidos son un factor diferenciado, no una causa raíz ya demostrada.
7. Primer cambio candidato mínimo: **latch interno por sala en el gamestart standalone para emitir una sola notificación de viaje**. Repetir el request puede recibir ACK sin un segundo push. No requiere nuevos campos JSON ni cambios de bots.
8. La prueba discriminante es una sala nueva, nueve bots, **un solo click** y una sola notificación. Si el mismo RIP aparece con un único gamestart/push, el latch no basta y debe investigarse la vida del controlador en el primer callback.

## 2. Evidencia real y alcance

### Cliente y captura

- Cliente actual medido: `87f4b44d58381713a27f6f6ddaaaa634ed463cdb4ca4667a39bf4548a46e42d3`.
- PE original Ghidra: `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4`.
- Captura: `captures/front/1798484492587-6-127.0.0.1_57049-packets.jsonl`.
- SHA-256 captura: `12d62c2a42723e4951c160ac43b0e19a248a400dc4a69abc864d7f510bd2ad1d`.

La sonda de captura confirmó:

```text
PASS slots: 10 successful requests/ACKs, nine distinct bots, one later position update; all heroes/positions valid
PASS first start: request line50 ACK0 line51 push line52 UseDediServer=false human+9 bots
PASS repetition: request lines 50/55/59/63; four ACK0 and four byte-identical gameStart_Not payloads
PASS state: all pushes retain GameRoomState=0 and identical roster; ACK alone is not the travel trigger
ALL START CAPTURE MODEL CHECKS PASSED
```

Hay diez mutaciones de slot porque una actualiza la posición de un bot ya creado; el roster final contiene nueve bots distintos más el humano. Los cuatro gamestarts son requests repetidos, no nuevas salas ni rosters distintos.

`custom_ls_gameStart_Not` incluye `UseDediServer:false` y el `gameWaitRoom` completo. Los bots tienen héroe/posición válidos y también `UserLoginID`, `Nickname`, `Idp` vacíos, `Level=0`, `IsReady=false`, `IsPlaying=false`. Esos campos se registran como datos observados, sin atribuirles el crash.

No se encontró un handshake Unreal UDP asociado. Existe `captures/game/1798484488390-4…`, pero contiene únicamente el login TCP `Protocol:"login"` y la respuesta hacia el frontal; no demuestra viaje ni tráfico de mundo.

## 3. CrashContext y minidumps

| Archivo | SHA-256 |
|---|---|
| Crash 85 s XML | `41a49bb0c8fe8dd136fd380fc571475345a0dd009d8fa6a5d221179ae82ea52e` |
| Crash 85 s `UE4Minidump.dmp` | `0530c650caef9ae28e109b2a5f264524dcfcfd581bdf91aa8e590a40db49421b` |
| Crash 51 s XML | `87675e09117382d35cccd0483a52a16c1aa0726e11214c0faff62e48a52a1407` |
| Crash 51 s `UE4Minidump.dmp` | `d8a890fa70207d6ee4bd3cd4f51b015a77589d15fa0759dab83f0418bec13700` |

Ambos XML declaran GameThread y `PCallStackHash=DAFD0036F867E19E74DC8E51DF0375FBC059899B`.

Se escribió un parser Rust `std` de los streams `Exception`, `ThreadList`, `ModuleList`, `MemoryList/Memory64List` y del contexto AMD64. No se usó otro depurador.

### Registros relevantes

| Dato | Crash 85 s | Crash 51 s |
|---|---|---|
| Base módulo | `0x7ff7d25a0000` | `0x7ff748b60000` |
| RIP | `0x7ff7d3a81489` | `0x7ff74a041489` |
| RVA | `0x14e1489` | `0x14e1489` |
| Código | `0xc0000005` | `0xc0000005` |
| Dirección reportada | `0xffffffffffffffff` | `0x160` |
| `RCX` / objeto | `0x1a9ad666b40` | `0x1f2d903a060` |
| `RDI` | igual a `RCX` | igual a `RCX` |
| `RAX` / vtable | `0x01000c000000686a` | `0` |
| `RSP` | `0x22df57eab0` | `0xeb3217e630` |

En ambos, `[RSP+0x28]` contiene la dirección del módulo `base+0x175bff0`, confirmando el retorno al llamador del stack XML.

### Instrucción y valor inválido exactos

```asm
0x1414e1480  PUSH RBX
0x1414e1482  SUB RSP,0x20
0x1414e1486  MOV RAX,qword ptr [RCX]
0x1414e1489  CALL qword ptr [RAX+0x160]   ; RIP del dump
```

No hay instrucciones entre la carga y el uso de `RAX`. Por tanto:

- Crash 51 s: `[RCX]=0`; se intenta leer el puntero de función en `0+0x160`.
- Crash 85 s: `[RCX]=0x01000c000000686a`; la vtable es basura/no canónica. Sumar `0x160` produce `0x01000c00000068ca`; el reporte `-1` es coherente con el acceso no canónico.

El puntero `RCX` en sí no es cero. El estado inválido inmediato es la **vtable del objeto**, compatible con un UObject destruido o memoria reutilizada. El minidump no incluye las páginas heap de `RCX` ni `R15`; `read_virtual` devolvió `MEMORY_UNAVAILABLE`. No se pudieron recuperar ObjectFlags, ClassPrivate ni el nombre de clase, y no se rellenaron por hipótesis.

## 4. Cadena nativa y fase del viaje

### Stack superior

| Frame | Identificación demostrada |
|---|---|
| `0x1414e1489` | Getter `PartyInfo`, llamada virtual `GetWorld` en vtable `+0x160` |
| `0x14175bff0` | Retorno inmediatamente posterior a `CALL 0x1414e1470` en `0x14175bfeb` |
| `0x141436b4d` | Callback Custom que copia `MapName` y llama `0x14175bfb0` en `0x141436b48` |
| `0x1439fa98b` | Tick del gestor de timers, ejecución del callback |
| `0x1436ed034`, `0x14360378c` | Continuación del tick/motor en GameThread |
| `0x140804294…0x1443f255e` | Frames genéricos del motor/hilo; no necesarios para identificar el valor inválido |

El getter completo:

1. Invoca el virtual `+0x160` sobre el contexto.
2. Lee `world+0x180`.
3. Valida clase/validez del objeto obtenido.
4. Devuelve `objeto+0x288`, identificado previamente como `PartyInfo`.

El llamador `0x14175bfb0` guarda `RCX` como contexto de viaje y, antes de procesar URL o programar el siguiente loading, ejecuta:

```asm
0x14175bfe4  MOV RDI,RCX
0x14175bfeb  CALL 0x1414e1470
0x14175bff0  MOV RCX,RAX
0x14175bff3  CALL 0x1414f8ff0
```

El crash ocurre en el primer getter. Todavía no se ha ejecutado `FUN_1414f8ff0`, la continuación `0x1417591c0`, `0x14386a010` ni `ClientTravelInternal`.

### Cómo se llega al callback

La ruta conocida es:

```text
custom_ls_gameStart_Not UseDediServer=false
  -> 0x141468b50
  -> 0x14144e6e0
       prepara registros/modo5
       obtiene PlayerController con 0x14361e4a0(manager,0)
       captura PlayerController + manager
       programa timer de 1.0 s
  -> timer tick
  -> 0x14143bf00 / 0x141436a90
       copia gameWaitRoom.MapName
  -> 0x14175bfb0
       getter PartyInfo sobre el PlayerController capturado  [crash]
```

`0x14144e6e0` guarda el controlador como puntero crudo en la captura del callback. No vuelve a obtenerlo al comenzar `0x141436a90`.

### Timer y repetición

`0x1439f21d0` es el programador: administra handle, duración, tiempo de expiración y cola. `0x1439fa6bf` recorre la cola temporal y ejecuta los delegados expirados.

En `0x14144e6e0`:

```text
uStack_d8 = 0                         handle local nuevo
uStack_d0 = lVar1                     PlayerController capturado
uStack_c8 = param_1                   manager capturado
puStack_58 = 0x14143bf00              callback
FUN_1439f21d0(...,&uStack_d8,...,1.0)
```

Cada invocación comienza con handle local cero. No reutiliza un handle persistente ni cancela el timer de una invocación anterior. El handler `0x141468b50` llama `0x14144e6e0` cuando `UseDediServer=false`, sin un guard de viaje ya iniciado en esa rama.

El ACK de `custom_ls_gamestart` no ejecuta esta ruta. Son los cuatro pushes los que pueden crear cuatro timers independientes.

## 5. Qué explica y qué no explica la evidencia

| Hipótesis | Resultado |
|---|---|
| Stubs AddBot sobrescribieron el sitio de crash | Descartado para las regiones examinadas: bytes original=actual |
| `bot_hero_id`/posición inválidos | No: la captura tiene IDs/posiciones válidos y el fault no los lee |
| IDs/nombres vacíos, Level0/readiness | Presentes, sin relación demostrada con esta vtable |
| `UseDediServer:false`/transición | Sí es la ruta del stack; el fallo ocurre en su callback previo al viaje |
| `ClientTravelInternal`, GameMode, spawn o IA | No alcanzados en este stack |
| `CustomMatchClientData` ausente | No es el objeto dereferenciado en el fault |
| Repetición gamestart | Mecanismo real de timers múltiples; falta probar que produjo este crash |
| Falta UDP dedicado | No explica este RIP; standalone no ha ejecutado todavía ClientTravel |

## 6. Comparación original/actual

Sonda `std` sobre el PE original `6b1abb…` y el actual `87f4b44d…`:

```text
PASS getter_full: VA 0x1414e1480 len 0x61 original=current
PASS travel_wrapper_full: VA 0x14175bfb0 len 0x4c6 original=current
PASS custom_callback: VA 0x141436a90 len 0xc0 original=current
PASS timer_scheduler_full: VA 0x1439f21d0 len 0x29e original=current
PASS timer_tick_full: VA 0x1439fa6bf len 0x4e7 original=current
PASS frames 6–13: ventanas de 0x40 bytes original=current
PASS fault instruction bytes unchanged
ALL ORIGINAL/CURRENT STACK WINDOW CHECKS PASSED
```

Los cambios availability/defaults están en otras direcciones. Esto no prueba que nunca puedan afectar el estado de la sala, pero descarta una corrupción directa de estas instrucciones de viaje.

## 7. Primer cambio candidato mínimo

### Candidato: transición única por sala en servidor

En `RoomService::gamestart_standalone` (`server/src/rooms.rs:1076-1112`) actualmente cada request válido construye ACK0 y un push; no hay estado de notificación enviada. `GameRoomState` permanece cero en los cuatro pushes.

Candidato a evaluar en una tarea de implementación posterior:

- Estado booleano **interno** por sala, inicializado al crearla: `standalone_start_notified=false`.
- Tras validar host/sala, el primer gamestart lo marca y conserva exactamente el ACK0 + push actuales.
- Requests repetidos pueden recibir ACK0 con `pushes=[]`, haciendo la operación idempotente sin añadir un error visual ni un nuevo campo de protocolo.
- No cambiar `gameWaitRoom`, bots, identidades, Level, readiness, héroes, posiciones ni `UseDediServer`.
- No usar valores nuevos de `GameRoomState`: su contrato no es necesario para este latch.

Esto evita múltiples timers nativos y múltiples viajes sin ocultar el null con un guard en el getter. No se implementó en esta tarea.

### Prueba de una partida/un click

1. Cliente `87f4b44d…`, sala nueva y los mismos nueve bots válidos.
2. Un único click Iniciar.
3. Captura debe contener un request, ACK0 y **un solo** `custom_ls_gameStart_Not`.
4. Resultado que valida el candidato: no aparece `DAFD0036…`, se completa el viaje local y no hay un segundo request/push espontáneo.
5. Como control separado de repetición, varios clicks deben seguir produciendo una sola notificación y una sola transición.

Si con exactamente un request/push aparece el mismo RIP, el crash pertenece al primer timer y la repetición queda descartada como explicación suficiente. El siguiente paso sería revalidar/reponer el `PlayerController` al ejecutar `0x141436a90` (por ejemplo, estudiar una obtención fresca mediante el manager) en vez de capturarlo durante 1 s. Eso requiere otra investigación; no se propone simplemente saltar el fault.

## 8. Comandos, evidencia y fallos de análisis

### Sondas temporales

```bash
rustc --edition=2021 minidump.rs -O -o minidump.exe
./minidump.exe CRASH85.dmp CRASH51.dmp

rustc --edition=2021 minidump_memory.rs -O -o minidump_memory.exe
./minidump_memory.exe CRASH85.dmp CRASH51.dmp

rustc --edition=2021 compare_stack.rs -O -o compare_stack.exe
./compare_stack.exe ORIGINAL.exe CURRENT.exe

rustc --edition=2021 capture_model.rs -O -o capture_model.exe
./capture_model.exe 1798484492587-6-...-packets.jsonl
```

Hashes antes de limpiar:

```text
minidump.rs        5e69b270a68a45a4f3d533ef76b8192bc5605aef8ac74f1d7a98a1b219e9c4df
minidump_memory.rs 5627c0ed9f08fd8ecc80d5262a31cc50440e6defb31a84652f1e85b03790f3ba
compare_stack.rs   fcdc247e3db0b3cafef6d088a6ea12e056442880b19a2103d45965be4685626b
capture_model.rs   7ec2a949492c7a3f2698eb4ab9dd90bd1f7f7b86cd67f3472c63a8d58813cc0f
```

### Ghidra

Se usó `-noanalysis -readOnly`, primero sobre el PE original y con lotes pequeños en `OverprimeQuick`:

- Getter `0x1414e1480-0x1414e14e0`: decompilado/desensamblado `ok`.
- Wrapper `0x14175bfb0`: decompilado previo contrastado con desensamblado de entrada.
- Callback `0x141436a90`: decompilado previo `ok`.
- Scheduler `0x1439f21d0`: decompilado `ok`.
- Timer tick `0x1439fa6bf`: decompilado `ok`.

Hashes:

```text
getter 1414e1480.c       d420e57955f5919e35c3fb767f68d9e8734d213521a7c129291578cd84a68d28
scheduler 1439f21d0.c    0a6f08637ac7e5e490a844e8f01e98d659cfe34a6664afbd1accf0acda63d687
timer tick 1439fa6bf.c   981b4d48cc01fc8f7cad8a5ae53d3dd5bb7c56ae54491eed6b6bd8b3bae817ce
getter disassembly       a7ebb2d0fdbe78defd722e18e4869fcc0e9f6821b6bd0c230df2ab462770e2b3
caller disassembly       12891f0e5f4e24a865f14eff2e36531a4d91d33bfeebfd1b4485b67678932b16
14144e6e0.c existente    ffd3b6b0f4c70234d93026692d412ff7691763a2358450ea7c92e661889b9f47
14175bfb0.c existente    b0dc94103f301f1d95535c01b1aac7b62c995180c7c95a52e16a7228061e90b4
```

Dos lotes grandes quedaron bloqueados en funciones del motor: uno agotó 900 s y el otro fue detenido tras 666 s cuando los getters/timers necesarios ya estaban cerrados individualmente. No se usó su ausencia de salida como evidencia.

No se ejecutó Cargo porque no se modificó ninguna fuente del crate.

## 9. Límites y handoff

- La instrucción, registros y fase previa al viaje están cerrados.
- No se pudo inspeccionar la memoria heap del controlador: los dumps no la contienen.
- No se puede ordenar primer/cuarto timer con el contexto conservado.
- No hay prueba A/B de un click todavía; el latch es candidato de corrección/diagnóstico, no resultado desplegado.
- No se justifican cambios en IDs, nombres, Level o readiness de bots a partir de este crash.

Handoff: implementar primero la transición única por sala en una tarea aislada, probar una partida/un click con captura frontal, y conservar los dos CrashContext como controles. Si el mismo stack persiste con una sola notificación, redirigir la investigación a la vida del `PlayerController` durante el primer timer.

**Limpieza completada:** se eliminó `server/target/agent-custom-start-crash/` completo, incluidos parsers Rust, EXE/PDB, decompilados, desensamblados y logs. `test ! -e server/target/agent-custom-start-crash` terminó con código 0. No quedan tareas background. Al cierre el cliente conserva `87f4b44d…`, `patch_client.rs` conserva `967f3901…` y `rooms.rs` conserva `3343588f…`.
