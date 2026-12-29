# Integración de perfil de sesión y candidato de slots

Fecha: 2026-12-28.

**Fuente (fase inicial):** contrato implementado en `rooms.rs` y `overprime.rs`. El despliegue posterior y su validación se documentan en la sección final **Desplegado / postdeploy**.

**Protocolo:** candidato compilado y probado mediante TCP real aislado con dos GUIDs. No hay validación visual ni ejecución del cliente nativo.

## Objetivo y alcance

Integrar los contratos cerrados en:

- `analysis-lobby-data/agent-request-userprofile/INFORME.md`.
- `analysis-match-start/agent-custom-room-slots/INFORME.md`.

Cambios entregados:

1. Exponer desde `RoomService` la identidad ya registrada por `enter_server`, usando el `machine_id` canonical y el nickname existente en `identities`.
2. Emitir una sola vez por conexión, cuando haya identidad y un `lobby_response`, `oneway.my_profile` con `account_id`, `nickname` y `region:"Local"`, sin `ack`.
3. Conservar el party existente exactamente una vez y el orden normal `lobby_response → party_info → my_profile`.
4. Responder `request_userprofile` self con `ack=pid`, `user_profile` y `my_profile`, sin estadísticas ni datos durables.
5. Ignorar explícitamente un `user_id` ajeno válido, sin respuesta y sin cerrar la conexión.
6. Conservar región vacía→Local, lobby mapas3/5, create/gamestart y `custom_ls_leave`.

Archivos de fuente modificados:

- `server/src/rooms.rs`.
- `server/src/overprime.rs`.

No fue necesario crear `user_profile.rs` ni modificar `lib.rs`.

## Implementación

### Identidad de sesión

`server/src/rooms.rs:140` añade:

```rust
pub struct SessionProfile {
    pub account_id: String,
    pub nickname: String,
}
```

`RoomService::session_profile` en `server/src/rooms.rs:329` toma una copia de la entrada `identities[connection_id]` existente:

- `account_id = identity.machine_id.clone()`;
- `nickname = identity.nickname.clone()`.

No se cambió `register_identity`: la canonicalización mediante `InstallGuid::parse(...).canonical()`, el fallback previo, el contador `next_player_number` y la conservación de nickname en registros repetidos permanecen intactos. El getter no consulta ni escribe durable, cuentas, leases o perfiles de catálogo.

### Push temprano y orden lobby/party/perfil

`serve_connection` mantiene dos flags independientes por conexión:

- `party_info_initialized`, ya existente;
- `my_profile_initialized`, añadido en `server/src/overprime.rs:215`.

Después de `response_for`, se ejecuta primero la función party original y después `append_my_profile_once`: `server/src/overprime.rs:263-266`.

`append_my_profile_once` (`server/src/overprime.rs:312`):

1. Sale si el perfil ya fue inicializado.
2. Exige un `lobby_response` en el outcome actual.
3. Consulta `session_profile`; si todavía no existe identidad, sale sin marcar el flag.
4. Añade al final del outcome:

```json
{"Protocol":"oneway","my_profile":{"account_id":"GUID","nickname":"NICK","region":"Local"}}
```

5. Marca el flag sólo después de construir el push con identidad.

La inserción party original sigue ocurriendo inmediatamente después del lobby. Como el perfil se añade después de esa función, el flujo normal tiene exactamente tres respuestas en orden: lobby, party y perfil.

Caso sin identidad inicial comprobado: el primer lobby entrega lobby+party; tras `enter_server`, el siguiente lobby entrega lobby+perfil, sin repetir party; otro lobby posterior no repite ninguno de los dos pushes.

### Respuesta self

`response_for` intercepta `request_userprofile` antes de cargar plantillas: `server/src/overprime.rs:396`.

`request_userprofile_response` (`server/src/overprime.rs:351`):

- exige `pid` convertible a `i64`;
- exige `user_id` de tipo string;
- obtiene la identidad de esa conexión;
- si no hay identidad o `user_id` no coincide exactamente con `SessionProfile.account_id`, devuelve `RoomOutcome::new(Vec::new())`;
- para self construye:

```json
{
  "Protocol": "request_userprofile",
  "ack": "pid numérico dinámico",
  "user_profile": {
    "account_id": "user_id solicitado",
    "nickname": "nickname de sesión"
  },
  "my_profile": {
    "account_id": "user_id solicitado",
    "nickname": "nickname de sesión",
    "region": "Local"
  }
}
```

En el JSON real `ack` es un número, no una cadena. Los objetos contienen exactamente dos y tres campos respectivamente. No se añaden `result`, `s_result`, estadísticas, monedas, historial, avatar, MMR ni `region` dentro de `user_profile`.

El comportamiento de ID ajeno es deliberadamente silencioso, equivalente a un handler sin respuesta. La sonda comprobó que la misma conexión acepta después un request self y completa create/leave.

## Conservación de comportamiento previo

### `custom_ls_leave`

El SHA-256 inicial de `rooms.rs` fue comprobado antes de editar:

```text
c17149f31c62ab2030da530b97680ae7de5aca8e1333899b14f0782bde62f468
```

Se guardó una copia temporal previa y se comparó con `diff -u`. El diff de `rooms.rs` contiene únicamente:

- la declaración `SessionProfile`;
- el método `session_profile`.

Las funciones `leave` y `leave_current_room`, actualmente en `server/src/rooms.rs:821-899`, no aparecen en el diff y conservan su código. La validación TCP ejecutó leave en ambas sesiones y obtuvo `result:0` seguido de `gameWaitRoomList:[]`.

### Región, lobby, create y gamestart

- El diff de `overprime.rs` no toca `user_region_setting_request`; vacío→Local y valores explícitos conservados siguen en la rama previa.
- La plantilla activa no fue modificada. Su copia temporal entregó Agolith tipos3 y5 y la sonda comprobó ambos en cada lobby.
- El diff de `rooms.rs` no toca create, bots, gamestart ni asignación de nickname.
- Create conservó `HostUser.UserLoginID`, `HostUser.Nickname`, `IdpNickname` y `Team1List[0]` alineados con cada identidad.
- La cobertura P adicional obtuvo AddBot Grux1006/Jungle5 y Start standalone `UseDediServer:false`, sin `force_join`, conservando el bot explícito.

## Validación de fuente y build

Todos los artefactos de compilación usaron un target propio temporal:

```text
server/target/agent-profile-integration/cargo-target
```

Comandos ejecutados desde `server/`:

```bash
cargo fmt --all -- --check
CARGO_TARGET_DIR='C:/Users/Pablo/overprime-revival/server/target/agent-profile-integration/cargo-target' cargo check --offline
CARGO_TARGET_DIR='C:/Users/Pablo/overprime-revival/server/target/agent-profile-integration/cargo-target' cargo test --offline
CARGO_TARGET_DIR='C:/Users/Pablo/overprime-revival/server/target/agent-profile-integration/cargo-target' cargo build --offline
```

Resultados reales:

- `cargo fmt --all -- --check`: pasó.
- `cargo check --offline`: pasó en 4,05 s.
- `cargo test --offline`: pasó; lib, main, patch_client y doc-tests conservan `0 tests`, `0 failed`.
- `cargo build --offline`: pasó en 1,34 s después de la compilación de pruebas.

No se añadieron tests permanentes porque el crate no tiene tests existentes. La cobertura funcional se realizó con la sonda TCP temporal.

## Sonda TCP real aislada

### Transporte y aislamiento

Se creó temporalmente `server/target/agent-profile-integration/tcp_probe.rs`. Usó `std` y la biblioteca Rust real del candidato para:

- Snappy/XOR inicial y welcome;
- AES de sesión y delimitador real;
- parseo JSON del servidor;
- sockets TCP y proceso hijo.

Se compiló contra `liboverprime_local_server.rlib` del target temporal y ejecutó el binario candidato. La sonda compiló con tres warnings propios de limpieza (`unused import self`, `unused import Path`, `unused mut`); el build de producción no emitió esos warnings. Después de compilar, todas las aserciones pasaron.

El proceso candidato se lanzó con:

```text
--mode overprime
--bind 127.0.0.1:55265
--game-endpoint 127.0.0.1:55266
--response-dir <temporal>/responses
--capture-dir <temporal>/captures
--skip-tutorial
--custom-standalone
```

Puertos asignados por el sistema, distintos de 18080, 19000, 19001, 7777 y 27760. No se lanzó UDP en `game_endpoint`.

Sólo se copiaron a la carpeta temporal `lobby_request.json` y `lobby_inven_info.json`. No se pasaron `--tutorial-progress-file`, `--hero-loadout-file`, `--match-directive-file` ni otro estado activo. Capturas, plantillas copiadas y logs quedaron bajo el directorio temporal.

### Casos ejecutados

| Caso | GUID canonical / nickname | Cobertura |
|---|---|---|
| Sesión 1 | `E8DFB0A34B4447428B6D8FF59B4F9147` / `Player1` | Entrada lowercase canonicalizada; welcome, enter, inventario41; lobby→party→perfil; segundo lobby sin duplicados; ID ajeno silencioso; self ACK1000004; create; AddBot/Start; leave; roomlist vacío |
| Sesión 2 | `0123456789ABCDEF0123456789ABCDEF` / `Player2` | Entrada lowercase canonicalizada; lobby previo sin identidad; party único; perfil diferido tras enter; lobby posterior sin duplicados; ID ajeno silencioso; self ACK2000004; create; leave directo; roomlist vacío |

En ambas sesiones se comprobó:

- exactamente un party vacío `party_guid=-1`, `party_region=Local`;
- exactamente un `oneway.my_profile` temprano sin `ack` ni `user_profile`;
- GUID y nickname correctos, `region=Local`;
- mapas3/5;
- respuesta self con ambas ramas y campos exactos;
- ID ajeno sin bytes de respuesta durante 250 ms y conexión posterior funcional;
- host de create alineado con la identidad de sesión;
- leave `result:0` y roomlist vacío.

Salida real:

```text
isolated candidate pid=17396 front=127.0.0.1:55265 game_endpoint=127.0.0.1:55266
PASS session 1: GUID E8DFB0A34B4447428B6D8FF59B4F9147, nickname Player1, late_identity=false, party=1, early_my_profile=1, self_ack=1000004, foreign=no-response/connected
PASS session 1: create host aligned; AddBot Grux/Jungle; Start standalone; leave result=0; roomlist empty
PASS session 2: GUID 0123456789ABCDEF0123456789ABCDEF, nickname Player2, late_identity=true, party=1, early_my_profile=1, self_ack=2000004, foreign=no-response/connected
PASS session 2: create host aligned; direct leave result=0; roomlist empty
ALL PROFILE INTEGRATION TCP PROBES PASSED: two GUIDs, isolated transport, no durable state
```

También se revisaron los `*-packets.jsonl` temporales. Confirmaron en el cable:

- sesión1, líneas8-10: lobby→party→perfil;
- sesión1, líneas13-15: request ajeno sin `out`, seguido de self y ACK1000004;
- sesión2, líneas2-3: lobby+party sin identidad;
- sesión2, líneas11-12: lobby+perfil tras enter, sin party repetido;
- sesión2, líneas15-17: request ajeno sin `out`, seguido de self y ACK2000004;
- ambas sesiones: leave `result:0` y roomlist vacío.

## Hashes SHA-256

| Artefacto | Antes | Después / candidato |
|---|---|---|
| `server/src/rooms.rs` | `c17149f31c62ab2030da530b97680ae7de5aca8e1333899b14f0782bde62f468` | `3343588f16316ac76b536405a280765dda3700e7d33ac7d8719f951120e266e8` |
| `server/src/overprime.rs` | `30f91d4570872c2a85c716dd9d1ec091cbec8a1005dc534ca141e33a1152f378` | `56768ab8802b775a5419504c3eb4580250d854eebae59b9ac243d504cef3e38c` |
| Binario debug candidato temporal | — | `e072c896e025a705319393dc96b21eeca379706f408037a21031f2e744744168` |

Controles activos comprobados después de la prueba:

| Artefacto activo | SHA-256 | Resultado |
|---|---|---|
| `server/target/debug/overprime-local-server.exe` | `dcd71e3d507ae863acaf9a159b5332fb1f196e8e85374c9f10af63bfcd241822` | Conservado; no sobrescrito |
| `server/responses-auto-join/lobby_request.json` | `71af4cfade841e04050e2e717e2effe980ac3fcea278504924afc53eaba74b86` | Conservado; mapas3/5 |

El hash `e072c896…` pertenece al candidato temporal ya eliminado; no identifica un binario desplegado.

## Archivos creados o modificados

- **Fuente:** `server/src/rooms.rs` — getter/tipo de identidad de sesión.
- **Fuente:** `server/src/overprime.rs` — push único, orden posterior a party y handler self.
- **Investigación/informe:** `analysis-lobby-data/agent-profile-integration/INFORME.md`.
- **Temporales eliminados:** `server/target/agent-profile-integration/` con baseline, `cargo-target`, sonda Rust/EXE/PDB, respuestas copiadas, logs y capturas.

No se editaron plantillas activas, estado, binarios activos, cliente, lanzadores, documentos compartidos ni otros archivos de fuente. No se desplegó ni se reinició ningún servicio; no se ejecutó Paragon/UI ni se descargó contenido.

## Limpieza

El hijo candidato PID17396 fue terminado por el guard de la sonda al concluir. Una consulta posterior confirmó `candidate pid 17396 not running`.

Se ejecutó:

```bash
rm -rf -- "C:/Users/Pablo/overprime-revival/server/target/agent-profile-integration"
test ! -e "C:/Users/Pablo/overprime-revival/server/target/agent-profile-integration"
```

La limpieza terminó correctamente. La comprobación final de procesos devolvió `no candidate processes remain`. Los servicios activos existentes no fueron detenidos ni reiniciados.

## Límites y handoff

1. **Fase inicial:** fuente y P aislado. El orquestador realizó posteriormente el despliegue; los hashes y el P postdeploy están en la sección final.
2. El push y la respuesta contienen el `account_id` correcto en el cable. **P no mide `own+0x30` runtime** ni demuestra que el cliente haya ejecutado `FUN_14155ee30`; la alineación de host/local-user sigue siendo candidata hasta V/runtime.
3. La sonda sí ejercitó los handlers Rust de AddBot/Start y validó sus JSON. **No prueba visibilidad nativa de AddBot, guards de Start, click UI, viaje, carga, draft, spawn, IA o combate.**
4. `mm_request` no fue modificado ni ejercitado. Este resultado no cierra VS IA ni matchmaking.
5. Para perfiles ajenos el comportamiento entregado es explícitamente silencioso; no se inventó un catálogo ni se respondió con datos de otra sesión.
6. Falta **V** del usuario tras despliegue: cinco huecos por equipo, primer AddBot por equipo, Start, nickname/host, región deseada y permanencia en sala. La permanencia tampoco se deduce del P.
7. Región default, mapas3/5 y custom leave tienen controles P favorables; la V previa o futura debe registrarse por separado.

---

## Desplegado / postdeploy

Fecha: 2026-12-28. Esta sección actualiza el estado inicial de fuente/P aislado con el despliegue realizado por el orquestador.

**Desplegado:** frontal real `127.0.0.1:19001`, tarea del orquestador `bash-5biu63t4`, `--custom-standalone`.

**Protocolo postdeploy:** dos sesiones TCP reales contra ese frontal pasaron todos los controles. No se ejecutó Paragon/UI, no se editó producción y no se reinició ningún servicio durante esta validación.

### Servicio y binarios verificados

Antes de la sonda se confirmó el proceso real PID6832 con estos argumentos:

```text
overprime-local-server.exe --mode overprime --bind 127.0.0.1:19001
  --game-endpoint 127.0.0.1:7777
  --response-dir ./responses-auto-join
  --capture-dir ../captures/front
  --tutorial-progress-file ./state/front-19001/tutorial.json
  --hero-loadout-file ./state/front-19001/heroes.json
  --match-directive-file ./state/front-19001/matches.json
  --skip-tutorial --custom-standalone
```

Después de la sonda, el mismo PID6832 continuó activo con los mismos argumentos.

Hashes comprobados antes y después:

| Artefacto | Antes | Después | Resultado |
|---|---|---|---|
| Debug `server/target/debug/overprime-local-server.exe` | `bc4aa069995d4b602471e1f340767e56603d43f0d00dab7fe02fab15a0055f20` | igual | Coincide con el despliegue indicado |
| Release `server/target/release/overprime-local-server.exe` | `ccdf87eb3a667a22c12cd0f9c1cf85c106776ac67b6c048fe44af020e82b687d` | igual | Coincide con el despliegue indicado |
| `responses-auto-join/lobby_request.json` | `71af4cfade841e04050e2e717e2effe980ac3fcea278504924afc53eaba74b86` | igual | Mapas3/5 conservados |
| `responses-auto-join/lobby_inven_info.json` | `83922040868248d2eb3d799c2b627ffc4f87ca60c818cd25f3d4e4e954ee0f2e` | igual | Plantilla conservada |
| `state/front-19001/tutorial.json` | `92ddf9bd9a81644a3a414f3b75f626f80020de1e85b4fc5f451a46f570b33a20` | igual | Sin cambio durable |
| `state/front-19001/round-teams.json` | `ecd208b14bfa1dd4fd8acf909ed058f86f7b40fb053c536f4fb94d8c5c171f0e` | igual | Sin cambio durable |
| `state/front-19001/heroes.json` | ausente | ausente | No se escribió equipamiento |
| `state/front-19001/matches.json` | ausente | ausente | Start no creó directiva |

La primera llamada `sha256sum` agrupada devolvió código1 porque `heroes.json` y `matches.json` no existían; los hashes disponibles se obtuvieron correctamente. Después se comprobó explícitamente con `test ! -e` que ambos seguían ausentes. No hubo ningún mismatch antes/después.

### Sonda temporal

Se creó `server/target/agent-profile-postdeploy/probe.rs`, usando Rust `std` y las funciones reales de transporte/JSON de la biblioteca ya compilada. No se ejecutó Cargo ni se reconstruyó ni reemplazó el servidor activo.

Compilación temporal:

```bash
rustc --edition=2024 probe.rs \
  -L dependency="C:/Users/Pablo/overprime-revival/server/target/debug/deps" \
  --extern overprime_local_server="C:/Users/Pablo/overprime-revival/server/target/debug/liboverprime_local_server.rlib" \
  -o probe.exe
```

Ejecución:

```bash
./probe.exe 127.0.0.1:19001
```

La sonda generó dos GUIDs sintéticos nuevos a partir de tiempo/proceso y envió los `machine_id` en lowercase para comprobar canonicalización:

- sesión1: `000000000000203818F55C49A5816F10`, nickname asignado `Player1`, puerto local55351;
- sesión2: `D15C7E574A11B38A74FDAD4702C84EC3`, nickname asignado `Player2`, puerto local55352.

### Salida real

```text
synthetic GUIDs: 000000000000203818F55C49A5816F10 D15C7E574A11B38A74FDAD4702C84EC3
session 1 local=127.0.0.1:55351 guid=000000000000203818F55C49A5816F10
PASS session 1: nickname=Player1; inventory=41/227/58; lobby-party-profile=1; second_lobby=no-duplicates; region=Local; self_ack=10000005; foreign=silent/connected; leave=0; roomlist=empty
PASS session 1: create host aligned; AddBot Grux1006/Jungle5; Start UseDediServer=false without force_join
session 2 local=127.0.0.1:55352 guid=D15C7E574A11B38A74FDAD4702C84EC3
PASS session 2: nickname=Player2; inventory=41/227/58; lobby-party-profile=1; second_lobby=no-duplicates; region=Local; self_ack=20000005; foreign=silent/connected; leave=0; roomlist=empty
PASS session 2: different profile; create host aligned; direct leave control
ALL POSTDEPLOY PROFILE TCP PROBES PASSED against 127.0.0.1:19001
```

### Cobertura postdeploy

En ambas sesiones se verificó:

1. Welcome y `enter_server`/`login_load_ok` correctos.
2. Inventario exactamente 41 héroes, 227 skins y 58 gestos, más `user_equip_not`.
3. Lobby Agolith tipos3 y5.
4. Exactamente una secuencia `lobby_response → party_info → oneway.my_profile`.
5. `my_profile` sin `ack`, con GUID canonical, nickname asignado y `region:"Local"`.
6. Segundo lobby sin party ni perfil duplicados y sin mensajes adicionales.
7. `user_region_setting_request` con región vacía y ACK dinámico `s_result:true`, `region:"Local"`.
8. `request_userprofile` ajeno sin bytes de respuesta durante300 ms; la conexión continuó operativa.
9. Request self con ACK10000005/20000005 y exactamente `user_profile` + `my_profile`, sin estadísticas.
10. Create Agolith con `HostUser.UserLoginID`, `HostUser.Nickname`, `IdpNickname` y `Team1List[0]` alineados.
11. Leave ACK `result:0` y `gameWaitRoomList:[]`.

La sesión1 además verificó:

- AddBot `Grux1006`, `BotPosition:5` (Jungle), Team2/slot0, ACK `result:0` y una entrada `IsBot:true`;
- Start ACK `result:0`;
- `custom_ls_gameStart_Not.UseDediServer:false`;
- ausencia de `force_join` en el push;
- bot conservado en `gameWaitRoom`;
- `matches.json` ausente después, por lo que no se creó directiva durable.

La sesión2 fue el control de perfil distinto y leave directo, sin AddBot/Start.

### Capturas reales conservadas

El frontal activo generó y conserva los tres archivos de cada conexión en `captures/front/`:

| Captura | SHA-256 |
|---|---|
| `1798445097585-0-127.0.0.1_55351-packets.jsonl` | `ff238f011fbd1742ec81e7a2d8461ca027e46019640160dc73649cffa280abd9` |
| `1798445097585-0-127.0.0.1_55351-sent.bin` | `3c584436687e6633685d00cc4c053fc1ad5352931ac735293e19ca82dde4e2c8` |
| `1798445097585-0-127.0.0.1_55351-received.bin` | `3b4751a8b443d4d6a4827920bbaf10e62a72a7bc3dbdd331badc610ff15cc343` |
| `1798445098411-1-127.0.0.1_55352-packets.jsonl` | `e58bf2ff53c7050788532466a73d8e4cab16c653e46ad384a18bb9db5fd6e462` |
| `1798445098411-1-127.0.0.1_55352-sent.bin` | `2cd2047ebdbf1831bc258b96a569fbc63aac4781c0374cfd3b38fae824f6457c` |
| `1798445098411-1-127.0.0.1_55352-received.bin` | `d8d1e646777dff57f203c81fb784a40f7d71f882bb08967eda04be47ec8c18b7` |

Referencias visibles en los JSONL:

- sesión1 `:8-10`: lobby→party→perfil con Player1;
- sesión1 `:13-17`: región vacía→Local, request ajeno sin `out`, self ACK10000005;
- sesión1 `:20-25`: AddBot Grux/Jungle y Start standalone sin `force_join`;
- sesión1 `:26-29`: leave `result:0` y roomlist vacío;
- sesión2 `:8-10`: lobby→party→perfil con Player2;
- sesión2 `:13-17`: región Local, request ajeno sin `out`, self ACK20000005;
- sesión2 `:20-23`: leave directo `result:0` y roomlist vacío.

### Limpieza postdeploy

Se eliminó únicamente:

```text
server/target/agent-profile-postdeploy/
```

incluidos fuente, EXE/PDB y archivos temporales de la sonda. `test ! -e` confirmó la eliminación. Los seis archivos de captura anteriores se comprobaron después de la limpieza y permanecen en `captures/front`. No se creó ningún proceso servidor desde la sonda y no quedan procesos propios.

### Límites visuales y funcionales

- Este resultado es **P postdeploy**, no V.
- No se midió `own+0x30` runtime ni se ejecutó el parser nativo del cliente.
- Los handlers Rust AddBot/Start respondieron correctamente, pero siguen pendientes la visibilidad/click nativo de AddBot, habilitación/click de Start, permanencia visual en sala, viaje, draft, spawn, IA y combate.
- `mm_request` no se envió ni modificó; VS IA/matchmaking no quedan validados por esta prueba.
- El cliente permaneció cerrado. El usuario debe realizar la validación visual separada sobre este build desplegado.
