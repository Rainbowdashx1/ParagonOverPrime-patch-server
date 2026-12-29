# Plan de sonda runtime pasiva para VS IA post-perfil

Fecha: 2026-12-28.

**Investigación / diseño.** No se editó producción ni `patch_client.rs`, no se generó un candidato de parche, no se instalaron bytes y no se ejecutó juego/UI. El binario posterior al próximo lote AddBot debe revalidar todas las precondiciones antes de implementar esta sonda.

## 1. Objetivo y restricciones

Medir los datos que faltan para aceptar o rechazar el candidato `NativeConstruct → PartyUpdated` en `0x141a1cb41`:

1. Orden real entre `OnPartyClientDataEventFired` y construcción de la barra.
2. `OnResetButtonState`, `SetDisabled_LobbyPlayButton` y Show posteriores al punto candidato.
3. Campos concretos del botón y guards de flujo/penalty/cola.
4. Si un click manual llega a `0x141a019e0` y/o `0x1414ebb60`.

Diseño obligatorio:

- Reutilizar la instrumentación `.oplog` ya presente.
- No llamar getters nativos nuevos ni funciones de validación UObject.
- No repetir population-probe `cdfc9acd…`, `.oplist`, iteradores de catálogo ni sus llamadas a héroe/overview/role/row/disabled.
- No hacer E/S ni asignaciones nuevas fuera del writer `.oplog` existente.
- No forzar enabled, party, click, `mm_request` ni cambios de estado del juego.
- No seleccionar cave ni preparar bytes antes del próximo lote AddBot.

## 2. Bases verificadas

Se comprobaron directamente los hashes:

| Archivo | SHA-256 |
|---|---|
| `ParagonClient-Win64-Shipping.exe.original` | `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4` |
| Steam/client-patched actual | `2340c242af49d6b0acd148c940ef8bef49ed96787efafdb78c89c2f89b5e7f11` |

Ghidra se usó sobre el PE original, no sobre el cliente actual como fuente de offsets. Después, una sonda Rust/std comparó las ventanas RVAs/raw entre ambos PE.

El cambio AddBot actual también quedó verificado:

```text
VA 0x14145ca01 / raw 0x145c001
original 74 40
actual   90 90
```

Las trece ventanas de hook/muestreo de este plan tienen 16 bytes idénticos entre original6b1abb y actual2340c242. Esta comprobación debe repetirse sobre el próximo hash AddBot; no es una autorización para aplicar hooks ahora.

## 3. Reutilización exacta de `.oplog`

La instrumentación v2 instalada contiene:

| Elemento | Dirección |
|---|---|
| Base `.oplog` | `0x1468d3000` |
| Snapshot v2 | `0x1468d32f0` |
| Secuencia `LOCK XADD` | instrucción `0x1468d334e` |
| Writer | `0x1468d3730` |
| Contador qword | `0x1468d38e8` |
| Tamaño de registro | 256 bytes |
| Raw/virtual | `0xa00 / 0x8f0` |

La sonda nueva debe:

- conservar todo el código y datos v2;
- usar registros `OPRP0004` de 256 bytes;
- compartir el contador `0x1468d38e8` para ordenar también respecto a eventos v2;
- llamar el writer existente `0x1468d3730` con `RCX=registro`;
- no llamar el snapshot v2, porque ese snapshot sí invoca getters de colección;
- no modificar la ruta UTF-16 ni las IAT de archivo;
- aceptar en el decodificador tanto v2 como v4 y ordenar por secuencia, no por orden de finalización de `WriteFile`.

El writer abre con `FILE_APPEND_DATA`, escribe 256 bytes, cierra el handle y ignora errores de E/S. Un archivo ausente no prueba ausencia de eventos: primero se comprueban ruta/permisos y eventos de vida.

El espacio raw/virtual restante de `.oplog` no se considera un cave libre. Tampoco se extiende la sección en este plan.

## 4. Hooks mínimos de evento

Los ocho primeros registros responden al orden y a la distinción disabled/click. Los argumentos se copian antes de cualquier llamada o cambio de stack.

| ID propuesto | Hook | Registros/datos en entrada | Finalidad |
|---:|---|---|---|
| `0x20` | `0x141a1c220` NativeConstruct entry | `RCX=this` | Marca inicio de construcción; sin desreferencias |
| `0x21` | `0x141a1cb41` NativeConstruct final CALL | `RCX=this`, argumento original de `0x141a3e830` | Marca posición del candidato y permite snapshot del botón |
| `0x22` | `0x141a25e20` OnParty entry | `RCX=this`, `DL=event` | Orden party/construct; evento0=PartyUpdated |
| `0x23` | `0x141a26890` OnReset entry | `RCX=this`, `RDX=objeto` | Detecta reset posterior; objeto sólo se registra como valor |
| `0x24` | `0x141a2fae0` SetDisabled entry | `RCX=this`, `DL=disabled` | Detecta escritura `button+0x7df` |
| `0x25` | `0x141a3b130` Show_LobbyPlayButton entry | `RCX=this`, `DL=InIsShow`, `R8B=InIsEnabled` | Últimos argumentos Show antes de UMG |
| `0x26` | `0x141a019e0` click precheck entry | `RCX=contexto opaco` | Prueba que el click alcanzó el precheck; no se desreferencia |
| `0x27` | `0x1414ebb60` click body entry | `RCX=MatchClientData`, `RDX`, `R8`, `R9`, byte `[entry_RSP+0x28]` | Prueba click real y registra matchingType sin leer cadenas |

Notas:

- `R9` del click es sólo una etiqueta de puntero; no se lee el FString ni su contenido.
- El quinto argumento se copia de la pila de entrada antes de reservar el frame del stub.
- No se añade un hook al CheatTerminal ni a `CanRequestMatchmaking`.

## 5. Puntos de muestreo sin llamar getters

Estos hooks se colocan **después de llamadas originales**. El juego ya obtuvo `RAX`; la sonda no ejecuta el getter. Cada punto emite sólo si el flujo original lo alcanza.

| ID | Hook posterior al CALL | Puntero/registros disponibles | Lecturas permitidas |
|---:|---|---|---|
| `0x30` | `0x141a06367`, tras call `0x141a06362` a `0x1419f9b10` | `RAX=MainLobbyFlow`, `RDI=this` | Si `RAX!=0`, byte `+0x301`; si es cero, marca null |
| `0x31` | `0x141a0639a`, tras call `0x141a06395` a `0x14153d070` | `RAX=MasterServerClientData` | Entero `+0x268`, mismo acceso que hará el original |
| `0x32` | `0x141a06493`, tras call `0x141a0648e` a `0x1414e1470` | `RAX=PartyInfo`, `RDI=this`, `RBX=enabled*`, `R15=out*` | `PartyInfo+0x28`, `*RBX`, `*R15`, botón mediante `this+0x2c0` |
| `0x33` | `0x141a3b1d2`, tras call `0x141a3b1cd` a `0x1414df2a0` | `RAX=LobbyBrowser` | Bytes `+0x4a/+0x4b/+0x4e` |
| `0x34` | `0x1414ee2e9`, tras call `0x1414ee2e4` a `0x1414e04a0` | `RAX=MatchClientData` | `+0x140`; si queue!=0, bytes `queue+0x28/+0x29/+0x2a` |

La correspondencia de registros de `0x141a06493` procede del prólogo original:

```text
RDI = RCX = this
RBX = RDX = puntero enabled
R15 = R8  = puntero out
RAX = retorno PartyInfo ya obtenido por el juego
```

En ese punto el original ya utilizó `Bind_BTN_Start` antes de pedir PartyInfo. Aun así, el emitter comprueba punteros y marca null; no convierte un puntero no nulo en una garantía UObject.

### Campos copiados

| Objeto | Campo | Tamaño | Regla de seguridad |
|---|---|---:|---|
| BottomBar `this` | `+0x2c0` → `Bind_BTN_Start` | 8 | Sólo en construct-final, party-button sample o después del load original de SetDisabled |
| PartyInfo | `+0x28` | 8 | Inmediatamente después del getter original; valor `-1` se conserva como centinela |
| MainLobbyFlow | `+0x301` | 1 | Tras comprobar puntero no nulo |
| MasterServerClientData | `+0x268` | 4 | Mismo sitio de lectura original de penalty |
| LobbyBrowser | `+0x4a/+0x4b/+0x4e` | 1 cada uno | Mismo objeto devuelto por el getter original |
| MatchClientData | `+0x140` → queue | 8 | Sin llamar `0x1414ee2e0` desde la sonda |
| Queue | `+0x28/+0x29/+0x2a` | 1 cada uno | Sólo si queue no es nulo; no hay más desreferencias |
| Bind_BTN_Start | `+0x260` ButtonState | 1 | Copia sincrónica, nunca desde el decodificador |
| Bind_BTN_Start | `+0x261` | 1 | Distingue reset/estado de interacción |
| Bind_BTN_Start | `+0x301` | 1 | Flag escrito por party/readiness |
| Bind_BTN_Start | `+0x7df` | 1 | Flag escrito por SetDisabled |

No se muestrea un offset desconocido de `UWidget.Visibility`, `bIsEnabledState` de Blueprint ni el FString del click. Los argumentos Show y los cuatro bytes del botón acotan el estado sin inventar layouts.

## 6. Registro v4 y orden temporal

Layout propuesto, siempre 256 bytes:

| Offset | Campo |
|---:|---|
| `0x00` | magic `OPRP0004` |
| `0x08` | event ID u32 |
| `0x0c` | tamaño u32 = 256 |
| `0x10` | secuencia compartida u64 |
| `0x18` | hook VA u64 |
| `0x20` | contexto/this u64 |
| `0x28` | objeto/argumento opaco u64 |
| `0x30` | TSC u64 |
| `0x38` | thread ID u32, sólo si hay IAT existente verificada; cero=`not_sampled` |
| `0x3c` | máscara de validez u32 |
| `0x40` | party_guid i64 |
| `0x48` | penalty i32 |
| `0x4c-0x4f` | main flow, browser top/sub/`+0x4e` |
| `0x50-0x52` | queue `+0x28/+0x29/+0x2a` |
| `0x53-0x57` | `DL`, `R8B`, matchingType, requested enabled y out flag |
| `0x58` | puntero botón |
| `0x60-0x63` | botón `+0x260/+0x261/+0x301/+0x7df` |
| `0x64-0xff` | cero/reservado |

La máscara distingue `not_sampled`, puntero nulo y valor cero real. El decodificador no interpreta campos no muestreados como cero ni `-1`.

### Secuencia y timestamp

- La secuencia se obtiene con el mismo `LOCK XADD` qword de `.oplog`; es la única ordenación global.
- `RDTSC` se ejecuta en el wrapper tras guardar `RAX/RDX`, antes de E/S. TSC es información de intervalo, no prueba de orden entre cores.
- No se añade `RDTSCP`, `QueryPerformanceCounter` ni una importación nueva.
- El thread ID es opcional y sólo se usa si `GetCurrentThreadId` ya existe en IAT y se revalida. No se lee TEB como sustituto en el diseño mínimo.
- El decodificador ordena por secuencia. Los timestamps de paquetes JSONL y TSC no se convierten a una misma escala de reloj.
- Un gap de secuencia puede corresponder a otro evento v2/v4 o a E/S fallida; se marca y no se rellena con inferencias.

## 7. ABI, stack y conservación del flujo original

### Contexto

Cada wrapper guarda antes del emitter:

- `RAX,RCX,RDX,R8,R9,R10,R11` y cualquier no volátil que utilice;
- `RFLAGS` cuando el punto continúa en una condición;
- `XMM0-XMM5` si el camino puede tener valores flotantes vivos; los sitios listados son enteros, pero el guardado genérico evita depender de esa observación;
- argumentos originales en locales separados del registro.

El emitter conserva los no volátiles que usa (`RBX,RBP,RDI,RSI,R12-R15` según implementación), no alloca, no usa TLS y no llama funciones nativas del juego.

### Stack

- Entrada de función Win64: `RSP mod16=8`.
- El frame del wrapper/emitter se dimensiona de forma que `RSP mod16=0` antes de cada `CALL`.
- Se reservan 32 bytes de shadow space, registro de256 bytes y locales sin solapes.
- `RDTSC`, `LOCK XADD` y `REP STOSQ`/inicialización sólo ocurren después de guardar registros afectados.
- Antes de llamar el writer existente se cumple su ABI ya auditada; el writer conserva `RBX` y balancea `PUSH RBX + SUB/ADD RSP,0x50`.
- El byte de quinto argumento del click se toma de `[entry_RSP+0x28]`, nunca de la pista ya desplazada del stub.

### Replay y continuación

- Los hooks de entrada sustituyen únicamente instrucciones completas que sumen al menos cinco bytes. La selección exacta se pospone al binario posterior a AddBot.
- El stub guarda contexto, emite, restaura y ejecuta las instrucciones originales; después salta a `hook+tamaño_replay`.
- Si una instrucción reubicada usa RIP-relative, CALL o salto, se recalcula o se elige otra ventana; no se copia ciegamente.
- `OnReset`: ventana conocida de seis bytes `MOV R8,RDX; TEST RDX,RDX`, continuación `0x141a26896`. Se preservan los flags del `TEST` para el `JZ` original.
- `SetDisabled`: ventana conocida de siete bytes `MOV RAX,[RCX+0x2c0]`, continuación `0x141a2fae7`. El load original se ejecuta antes del snapshot; `RAX` se restaura al puntero botón para la escritura original siguiente.
- `0x141a1cb41` es un CALL original sin argumentos de pila. El wrapper puede conservar contexto, ejecutar ese CALL y saltar a `0x141a1cb46` con el mismo balance de stack. No se convierte en un `RET` genérico.
- Los hooks posteriores a getters (`0x30-0x34`) reanudan en la instrucción original siguiente; no repiten el getter.

## 8. Cave: criterio, sin selección actual

No se elige cave en esta tarea. Los rangos históricos de `selected-cave-audit.tsv` contienen stubs de selección/direct-tabs/onboarding y no son espacio libre por antigüedad.

Después del próximo lote AddBot:

1. Fijar hash y diff completo del nuevo cliente.
2. Repetir la comparación original6b1abb ↔ nuevo PE para los trece sitios y `.oplog`.
3. Buscar una región ejecutable contigua suficiente para wrappers+emitter, con margen; no se fija tamaño hasta ensamblar el diseño definitivo.
4. Exigir padding `CC` completo, cero solape `.pdata`, cero referencias y ausencia de datos/unwind.
5. Excluir todo byte usado por `.oprev`, `.oplog`, triple/direct-tabs, ownership, collection, AddBot availability y el próximo AddBot defaults.
6. Verificar alcance rel32 desde cave a hooks, writer y continuaciones.
7. Si ningún cave cumple, detener el diseño; no usar `.oplist`, no sobrescribir stubs y no extender `.oplog` como atajo.

## 9. Criterio para justificar o rechazar `0x141a1cb41`

### Premisa de orden favorable

El candidato sólo se evalúa si:

- existe PartyUpdated con `party_guid=-1` y secuencia anterior a `construct_final` (idealmente anterior a `construct_entry`);
- no hay otro PartyUpdated posterior que ya hubiera producido el refresco;
- el log tiene eventos de vida y no presenta una falla de E/S que impida interpretar ausencias.

Si PartyUpdated llega después de construcción y el botón sigue apagado, la premisa “evento perdido antes de construct” queda rechazada.

### Estado favorable

En FakeAI16 se requiere además:

- main flow2 y browser top2/sub16;
- penalty0 y queue inactiva;
- un estado que el evento PartyUpdated realmente pueda corregir: por ejemplo `ButtonState!=0` o `button+0x301!=1`, sin una causa posterior;
- ausencia de Reset/SetDisabled(true)/Show(false) con secuencia posterior a `construct_final`.

### Rechazo como explicación suficiente

No instalar el candidato si ocurre cualquiera de estos casos:

1. `OnResetButtonState` posterior al punto candidato o `button+0x261==0` persistente.
2. `SetDisabled(true)` posterior o `button+0x7df!=0` atribuible a otra transición.
3. Show(false) posterior al candidato; el replay sería sobrescrito.
4. `CanShowPlayButton=false` por main flow distinto de2 o penalty activo.
5. Todos los campos que PartyUpdated escribe ya tienen sus valores esperados y persiste el aspecto apagado; hace falta investigar visibilidad/otro escritor.
6. El click alcanza `0x1414ebb60`: el problema pertenece a guards posteriores, no al refresco de construcción.
7. El click llega a `0x141a019e0` pero no al cuerpo: investigar `widget+0x261`/admisión de mapa antes del candidato.

El candidato nunca se justifica por la sola ausencia de `mm_request`.

### Resultado favorable al candidato

Sólo con el orden y estados anteriores se prepararía una tarea separada que reutilice `OnPartyClientDataEventFired(this,0)` en `0x141a1cb41`, conservando el `0x141a3e830` incluido al final del evento. La validación posterior debe demostrar enabled visual y, en click manual, la aparición de `mm_request`; ambos hitos se reportan por separado.

## 10. Alternativa de protocolo sin instrumentación

No hay una alternativa demostrada que cierre el orden:

- La captura contiene party/perfil antes de la navegación VS IA.
- Ningún paquete actual identifica `EntryMenuBottomBar::NativeConstruct`.
- `ff_request_list`, `custom_ls_info`, roomlist, heartbeat o ping no tienen evidencia de ser barreras de construcción del widget.
- Antes del click no existe un request de selección FakeAI16 que el servidor pueda usar como señal fiable.

Retrasar o repetir party sobre uno de esos mensajes seguiría siendo una prueba a ciegas. Podría servir como experimento sólo después de demostrar estáticamente/runtime que el trigger ocurre después de `NativeConstruct`; no se recomienda como sustituto de esta medición.

## 11. Despliegue futuro, rollback y evidencias

Cuando exista un binario posterior a AddBot y el plan se implemente en otra tarea:

1. Juego cerrado, respaldo completo del PE exacto y candidato separado.
2. Verificar hash/tamaño/diff: sólo redirecciones de hooks y cave/blob aprobado; `.oprev`, `.oplog` v2 y AddBot conservados.
3. Renombrar `probe.bin` anterior antes de la sesión para no mezclar evidencias.
4. El usuario abre manualmente VS IA, observa el botón y realiza como máximo un click manual; cerrar cliente después.
5. Conservar `probe.bin`, captura JSONL, hashes y decodificación ordenada.
6. Si no hay archivo, comprobar ruta/permisos y eventos de vida antes de interpretar.

Rollback:

- Restaurar el respaldo completo del PE posterior a AddBot sobre Steam/client-patched con el juego cerrado.
- No revertir servidor, perfil, región ni AddBot.
- No aplicar “desparches” individuales sobre un binario que pueda tener otro lote.
- Conservar logs/capturas como evidencia y retirar el candidato de diagnóstico.

En esta tarea no hay nada instalado que revertir.

## 12. Validación realizada para el plan

### Ghidra

- Base original `6b1abb…de4`, `-noanalysis -readOnly`.
- `RosterReferences` localizó los callsites originales usados para los cinco snapshots.
- Se evitó cualquier importación del cliente actual como original Ghidra.

Incidencias:

- Una pasada `LinearDisassemble` activó `DecompilerSwitchAnalyzer` y superó siete minutos sin salida; se detuvo esa tarea propia. No se usó su salida.
- `OverprimeScan` no tenía listing de instrucciones en los rangos; las exportaciones vacías se eliminaron.
- `OverprimeParallel` estaba bloqueado por otro trabajo; no se tocó lock ni proceso.
- El plan usa decompilaciones/referencias ya válidas y bytes PE, sin forzar otro desensamblado amplio.

### Sonda Rust/std

Se creó temporalmente `server/target/agent-vsa-runtime-plan/pe_check.rs`. Parseó cabeceras/secciones PE y comparó VA→raw sin escribir ningún ejecutable.

Resultado final:

```text
13/13 ventanas original/current: MATCH
.oplog presente raw=0x660b600 raw_size=0xa00 virtual_size=0x8f0
writer 0x1468d3730: MATCH
LOCK XADD/secuencia 0x1468d334e -> 0x1468d38e8: MATCH
AddBot availability original7440/current9090: EXPECTED_CURRENT_PATCH
ALL ORIGINAL/CURRENT PE PRECONDITIONS PASSED; no patch generated
```

La primera ejecución falló únicamente porque el comparador exigió diez bytes para un `LOCK XADD` de nueve; se corrigió la sonda temporal y la repetición pasó. No fue un mismatch del cliente.

## 13. Archivos y limpieza

Entrega:

- `analysis-match-start/agent-vs-ai-button/post-profile-gate/runtime-probe-plan/INFORME.md`.
- `original-getter-callsites.tsv` y `ghidra-getter-callsites.log`.
- Logs de las comprobaciones/incidencias Ghidra de este directorio.

Se eliminaron las exportaciones de instrucciones vacías y completo `server/target/agent-vsa-runtime-plan/`, incluidos fuente, EXE/PDB y estados temporales. `test ! -e` terminó correctamente. La pasada Ghidra desbordada fue cancelada; no quedan procesos propios.

No se preparó ningún parche que pueda quedar desactualizado por AddBot defaults.
