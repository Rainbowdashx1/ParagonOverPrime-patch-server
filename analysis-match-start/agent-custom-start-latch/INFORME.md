# Latch interno de gamestart Custom standalone

**Etiquetas: Fuente, Protocolo y Desplegado.** Se implementó el candidato mínimo de `agent-custom-start-crash`: una sola notificación de viaje por sala standalone, conservando el primer ACK/push y devolviendo sólo ACK en repeticiones. El orquestador desplegó posteriormente debug `7b3166da…`/release `07330979…`; la sonda postdeploy contra el frontal real pasó y queda documentada en la sección 7.

## 1. Entregables

| Elemento | Ruta | SHA-256 |
|---|---|---|
| Fuente modificada | `server/src/rooms.rs` | `b3c6f09d02d93bdf4d15ae9fd4e756a593d8642591f6a41240e09760f408c1b0` |
| Candidato debug conservado | `server/target/agent-custom-start-latch/overprime-local-server-custom-start-latch.exe` | `cd3205e84067b3406b2a81b41fab44124e0a71ccb89a2b43d38eb49b0d188fc1` |
| Informe | `analysis-match-start/agent-custom-start-latch/INFORME.md` | Documentación de la tarea |

El candidato se copió del build final y `cmp -s` confirmó que es byte por byte idéntico a `build/debug/overprime-local-server.exe`. La entrega inicial no instaló ni reinició servicios; el despliegue posterior del orquestador y sus nuevos hashes se documentan en la sección 7.

Archivos fuente fuera del alcance conservados:

```text
server/src/overprime.rs          56768ab8802b775a5419504c3eb4580250d854eebae59b9ac243d504cef3e38c
server/src/bin/patch_client.rs   967f39018f8dbb250916b3a0f668f967962e8c2a624d0ab51af06f6fbb7746f1
```

No se modificaron plantillas, cliente, estado activo, documentos compartidos, `overprime.rs`, patcher ni otras fuentes.

## 2. Implementación

### Estado por sala

`GameWaitRoom` añade (`server/src/rooms.rs:163`):

```rust
standalone_start_notified: bool,
```

Es privado, no participa en `to_json()` ni `list_json()`. `create` lo inicializa en `false` (`rooms.rs:722`). Cada sala tiene su propio valor; eliminar la sala elimina el estado y crear otra lo reinicia.

No se añadió ningún campo JSON, no se cambia `GameRoomState`, readiness, Level, bots, identidades, mapa, región ni tiempos.

### Primera petición y repeticiones

`gamestart_standalone` (`rooms.rs:1078-1119`) mantiene las validaciones existentes y construye el mismo ACK:

```json
{"Protocol":"custom_ls_gamestart","ack":PID,"result":0}
```

Después:

```rust
if room.standalone_start_notified {
    return RoomOutcome::new(vec![response]);
}
room.standalone_start_notified = true;
```

La primera petición válida continúa por el código original y construye el mismo push:

```text
Protocol=custom_ls_gameStart_Not
custom_ls_gameStart_Not=true
UseDediServer=false
gameWaitRoom=room.to_json()
```

Las peticiones segunda y posteriores devuelven `RoomOutcome::new(vec![response])`: ACK result0 normal, sin `RoomPush`. No ejecutan escritura de directivas ni una ruta nueva.

La rama dedicada OFF sigue entrando en `State::gamestart` y no consulta este booleano.

## 3. Build y formato

Desde `server/`, con target bajo la tarea:

```bash
cargo fmt --all -- --check
CARGO_TARGET_DIR='.../server/target/agent-custom-start-latch/build' cargo check --offline
CARGO_TARGET_DIR='.../server/target/agent-custom-start-latch/build' cargo test --offline
CARGO_TARGET_DIR='.../server/target/agent-custom-start-latch/build' cargo build --offline
```

Resultados finales:

- `cargo fmt --all -- --check`: código 0.
- `cargo check --offline`: código 0.
- `cargo test --offline`: código 0; lib, main, patch_client y doc-tests `ok`. El crate conserva 0 tests unitarios.
- `cargo build --offline`: código 0.
- `cmp -s` entre build final y candidato conservado: código 0.

## 4. Sonda TCP real aislada

Se creó una sonda temporal Rust con dependencia únicamente al crate local. Implementó welcome real, transporte inicial Snappy/XOR, framing con delimitador y sesión AES-256-CBC mediante las funciones públicas del proyecto.

Hashes antes de limpiar:

```text
probe/src/main.rs   5ff133f0c54e21aecb0df40149d74b77a133dde515277226f093e915ed232478
probe/Cargo.toml    272a3f80510af5170b79f75672d5680ce08a713e1fd3b4f227a3cb10ba760f52
```

Comando:

```bash
CARGO_TARGET_DIR='.../server/target/agent-custom-start-latch/probe-build' \
  cargo run --offline \
  --manifest-path server/target/agent-custom-start-latch/probe/Cargo.toml -- \
  server/target/agent-custom-start-latch/overprime-local-server-custom-start-latch.exe \
  server \
  server/target/agent-custom-start-latch/runtime
```

Cada proceso candidato usó puertos loopback libres y su propio runtime. Capturas, logs, `tutorial.json`, `heroes.json` y `matches.json` se dirigieron al runtime ON/OFF correspondiente. `--response-dir` leyó las plantillas actuales sin escribirlas. Un guard de proceso ejecutó kill/wait sólo sobre los hijos aislados al terminar, también en caso de error.

### Salida real completa

```text
PASS common: welcome/enter, inventory41/227/58, lobby, party, my_profile and request_userprofile self
PASS standalone create+nine bots: every ACK0 and gameWaitRoom update preserved
PASS latch: first start exactly ACK+push; second/third exactly ACK result0 with 350ms push silence
PASS independent room: its first start emits ACK+push
PASS leave/recreate: old room removed; new room emits first push and latches repeats
PASS leave and ON isolation: ACK0 normal; no standalone match directive file
PASS OFF: bot protocol unhandled; first and repeated starts keep dedicated ACK+force_join push; directive only in isolated runtime
ALL CUSTOM START LATCH TCP PROBES PASSED
```

### Cobertura exacta

1. Inventario: 41 héroes, 227 skins, 58 gestos y `user_equip_not`.
2. Lobby/party, `my_profile` con GUID/Local y `request_userprofile` self.
3. Create standalone y nueve bots; cada alta conserva ACK0 + actualización `gameWaitRoom`.
4. Primer start: exactamente dos mensajes, ACK literal result0 + push. El push contiene nueve bots, `UseDediServer:false`, `GameRoomState:0`, carece de `force_join` y no contiene `standalone_start_notified`.
5. Segundo/tercer start: exactamente un ACK literal result0 y silencio de push durante 350 ms.
6. Segunda conexión/sala independiente: su primer start sí recibe push.
7. Leave de la primera sala: ACK0, sala eliminada; recreate obtiene otra sala y vuelve a recibir el primer push; su repetición queda bloqueada.
8. Leave final en ambas conexiones: comportamiento normal.
9. ON: ningún `matches.json` en el runtime aislado.
10. OFF: `custom_ls_slotchangebot` sigue sin respuesta; primer y segundo gamestart conservan ACK + push dedicado `UseDediServer:true`/`force_join.match_type:0`; su directiva se escribe únicamente en el runtime OFF aislado.

## 5. Comprobación de ausencia de efectos activos en la sonda aislada previa al despliegue

Hashes idénticos antes/después:

```text
server/target/debug/overprime-local-server.exe
  bc4aa069995d4b602471e1f340767e56603d43f0d00dab7fe02fab15a0055f20
server/target/release/overprime-local-server.exe
  ccdf87eb3a667a22c12cd0f9c1cf85c106776ac67b6c048fe44af020e82b687d
server/state/front-19001/round-teams.json
  ecd208b14bfa1dd4fd8acf909ed058f86f7b40fb053c536f4fb94d8c5c171f0e
server/state/front-19001/tutorial.json
  92ddf9bd9a81644a3a414f3b75f626f80020de1e85b4fc5f451a46f570b33a20
server/responses-auto-join/lobby_request.json
  71af4cfade841e04050e2e717e2effe980ac3fcea278504924afc53eaba74b86
server/responses-auto-join/lobby_inven_info.json
  83922040868248d2eb3d799c2b627ffc4f87ca60c818cd25f3d4e4e954ee0f2e
server/responses-auto-join/lobby_inven_change_equip.json
  2c636db20e58acc09b60662604dc533359436109b9130197dd5ce674e48fb377
server/responses-auto-join/hero_mastery_detail_info.json
  fd459be67562a4613f474f452f59b93004d457af4911b030ebae72ff16e85f8b
server/responses-auto-join/ff_request_list.json
  eb1a35e38b0fc60cc729af14d20079fe684101d677558d468e6f87a0c531d487
```

`server/state/front-19001/matches.json` y `heroes.json` siguen ausentes. La comprobación de procesos no encontró ejecutables del candidato tras la sonda. No se conectó a los puertos de los servicios desplegados.

## 6. Límites y handoff

- La sonda demuestra el contrato TCP y el estado interno por sala; no ejecuta Unreal ni prueba el viaje visual.
- El latch evita timers adicionales por pushes repetidos. **No demuestra que el primer timer funcione.**
- Si aparece el mismo RIP `0x1414e1489`/`PCallStackHash DAFD0036…` con una única notificación, debe investigarse la vida del `PlayerController` durante el primer timer, según `agent-custom-start-crash`.
- No se afirma carga del mapa, spawn, IA ni partida completada.
- El candidato debug inicial no fue desplegado por esta tarea. El orquestador instaló después los builds `7b3166da…`/`07330979…`; estado actual y postdeploy en la sección 7.

Handoff de validación visual: sala nueva, nueve bots y un solo click Iniciar. Capturar un request/ACK/push, comprobar que no aparece el mismo crash y repetir clicks sólo como control de que no salen más pushes. Mantener separada cualquier evaluación de viaje/spawn/IA.

**Limpieza completada:** se eliminaron `build/`, `probe/`, `probe-build/` y `runtime/`, incluidos ejecutables/PDB, Cargo.lock de la sonda, capturas, logs y estados ON/OFF. `server/target/agent-custom-start-latch/` conserva únicamente `overprime-local-server-custom-start-latch.exe` (`cd3205e8…`). Los hijos aislados terminaron mediante kill/wait y no quedan tareas background. Los binarios y servicios desplegados no fueron reiniciados.


## 7. Desplegado y postdeploy contra el frontal real

El orquestador desplegó el latch y mantuvo el frontal `127.0.0.1:19001` con `--custom-standalone` (task informada `bash-zbhh9p4m`). Esta revisión no editó producción, no reinició procesos y no ejecutó Paragon/UI.

Hashes medidos antes y después del postdeploy, sin cambios:

```text
debug    7b3166da5b820ea4c0b901294c8b3817ff1968b05a08446541b4d4b4bb6d2b3c
release  073309799a975193d24bf90c9d0dd43ba4f5ac3d5318a03beb70207f4ed0c9c3
rooms.rs b3c6f09d02d93bdf4d15ae9fd4e756a593d8642591f6a41240e09760f408c1b0
cliente  87f4b44d58381713a27f6f6ddaaaa634ed463cdb4ca4667a39bf4548a46e42d3
```

También permanecieron idénticos `overprime.rs`, `patch_client.rs`, las cinco plantillas `responses-auto-join`, `round-teams.json` y `tutorial.json`, con los hashes ya enumerados en la sección 5. `server/state/front-19001/matches.json` y `heroes.json` siguen ausentes. No se escribió estado durable ni directiva.

### Sonda Rust/std temporal

La sonda se compiló directamente con `rustc`, usando `std` y los módulos locales `crypto.rs`/`json.rs`; no tuvo Cargo ni dependencias externas. Implementó welcome, Snappy/XOR inicial, AES-256-CBC de sesión y framing real.

```bash
rustc --edition=2021 postdeploy.rs -O -o postdeploy.exe
./postdeploy.exe 127.0.0.1:19001
```

SHA-256 de `postdeploy.rs` antes de limpiar: `204c74e059566d79f57052f2ca6254e575adfe3db10608da1fcc7635b8f575e2`.

Salida real:

```text
PROBE_NAMES=PostdeployLatchA24472,PostdeployLatchB24472,PostdeployLatchRecreated24472
PASS common: welcome/enter, inventory41/227/58, maps3+5, party+my_profile exactly once across repeated lobby
PASS deployed create+nine bots on room-1
PASS deployed latch: first ACK+one push; second/third ACK0 only with 350ms silence
PASS deployed independent room room-2: first push present
PASS deployed leave/recreate: room-1 removed, room-3 first push and repeat latch
PASS cleanup: all three created rooms left/absent from final roomlist
ALL DEPLOYED CUSTOM START LATCH TCP PROBES PASSED
```

El segundo lobby no repitió party ni `my_profile`. No se repitió el control OFF postdeploy porque su comportamiento dedicado ya pasó en la sonda aislada.

### Capturas reales conservadas

| Conexión | Archivos | SHA-256 |
|---|---|---|
| A, puerto 57533 | `captures/front/1798487382728-0-127.0.0.1_57533-packets.jsonl` | `371d8fdd32b545af4ffd68e758f48bdd237c6ac85bde3b2c7ca41d31e61da83b` |
| A | `…57533-sent.bin` | `e4c7a201a95f0a2151a9a805238d084547186a30afa1e662e60f17fe3d5e5e8d` |
| A | `…57533-received.bin` | `2dcfda9f39b6cd07d4b04cbad9f62fb33a8c4361660f3aef0bf51039f497a8f4` |
| B, puerto 57534 | `captures/front/1798487386364-1-127.0.0.1_57534-packets.jsonl` | `a4921361c48c9cdcec21ba515ee7886af9b29632b06e3743f9b956c88729eef7` |
| B | `…57534-sent.bin` | `1b64629f534c84bd59c34395dcca2e22df676ab2b6667bf15d3a3f288aec2317` |
| B | `…57534-received.bin` | `d335e1a4fbfd7bf5c30ae989ec0d73b09bf72cfaa03c0a134bbd4011c848e820` |

Evidencia directa en A:

- Líneas 42–44: primer gamestart, ACK0 y único push con humano+nueve bots.
- Líneas 45–48: segundo/tercer gamestart y sus ACK0, sin pushes intermedios.
- Líneas 49–50: leave.
- Líneas 53–55: primer start recreado con push para `room-3`.
- Líneas 56–57: repetición recreada sólo ACK.
- Líneas 58–61: leave final y roomlist vacío.

En B, líneas 6–8 contienen el primer ACK+push independiente y 9–10 leave. Los seis archivos permanecen en `captures/front/`.

### Estado y límites actuales

**Desplegado/Protocolo postdeploy: PASS.** No fue necesario rollback a `before-custom-start-latch` (`bc4aa069…`/`ccdf87eb…`).

La validación visual de **un click/único timer sigue pendiente**. Este postdeploy no ejecuta Unreal y no prueba viaje, mapa, spawn o IA. Si aparece el mismo RIP `0x1414e1489`/hash `DAFD0036…` con un único push, corresponde investigar el primer timer y la vida del `PlayerController`, según `agent-custom-start-crash`.

**Limpieza postdeploy completada:** se eliminó `server/target/agent-custom-start-latch-postdeploy/` completo (fuente, EXE/PDB). `test ! -e` terminó con código 0. Las capturas reales conservan sus hashes, no quedan procesos de sonda ni tareas temporales y el frontal desplegado no fue reiniciado.
