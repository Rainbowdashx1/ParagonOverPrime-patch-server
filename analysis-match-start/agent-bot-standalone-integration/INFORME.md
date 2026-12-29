# Custom standalone con bots explícitos

Fecha de corte: 2026-12-27.

Estado: **Fuente** y **Protocolo**. La ruta está implementada y probada mediante el socket TCP cifrado real del frontal, con procesos y estado aislados. No se instaló ningún ejecutable, no se reiniciaron servicios y la validación visual queda pendiente.

## 1. Objetivo y alcance

Implementar una variante opcional de Custom con un único humano por sala, mapa `LV_Agolith_P`, bots creados explícitamente por los protocolos nativos de slot y notificación de inicio local. La variante se activa con `--custom-standalone` y está desactivada por defecto.

Archivos fuente modificados:

- `server/src/main.rs`: opción CLI, validación de modo, ayuda e inicialización de `RoomService`.
- `server/src/rooms.rs`: configuración standalone, handlers de bots, validaciones, ciclo de vida de la sala y gamestart local.

No se modificaron plantillas de `responses/` o `responses-auto-join/`, estado durable del entorno activo, cliente, `game.rs`, `round*`, `bot_replication`, `hero_skin_runtime`, `overprime.rs`, `match_directives.rs`, lanzadores ni documentos compartidos de `docs/`.

## 2. Contratos nativos empleados

La decompilación usada en esta tarea fija estos contratos:

- `0x141450770`, `custom_ls_slotchangebot`: `team_slot_type: byte`, `slot_index: byte`, `bot_hero_id: int32`, `bot_position: byte`.
- `0x141450a00`, `custom_ls_slotdeletebot`: `team_slot_type: byte`, `slot_index: byte`.
- `0x14143be00`: callback común de los dos protocolos. El ACK exitoso se mantiene mínimo y la actualización se envía como un segundo objeto con `gameWaitRoom`; no se incrusta una actualización `gameWaitRoom` dentro del ACK.
- Tabla de enum volcada alrededor de `0x144c462b0`: `ETeamSlotType::ETST_Team_1 = 0`, `ETeamSlotType::ETST_Team_2 = 1`, `ETeamSlotType::ETST_Spectators = 2`.

Evidencia nueva:

- `native/team-slot-enum-memory.tsv` contiene el volcado de memoria y los pares nombre/valor.
- `ghidra-team-slot-enum.log` registra la ejecución headless de solo lectura con `RosterMemory`.

Posiciones ya cerradas en la investigación previa: `None=0`, `Guardian=1`, `SpiritRange=2`, `SpiritSupport=3`, `Mid=4`, `Jungle=5`.

Para el ejemplo de protocolo, `server/src/unlocked_catalog.rs:86-89` relaciona héroe `1006` con `06Grux` y skin base `1006001`; la sonda comprueba esa relación mediante `unlocked_catalog::hero(1006)`.

## 3. Comportamiento implementado

### CLI e inicialización

`server/src/main.rs:65`, `server/src/main.rs:103-112`, `server/src/main.rs:1107`, `server/src/main.rs:1182-1186` y `server/src/main.rs:1256-1269`:

- `--custom-standalone` es booleano y vale `false` por omisión.
- Exige `--mode overprime`; con otro modo el proceso rechaza los argumentos con `--custom-standalone requires --mode overprime`.
- El frontal llama a `initialize_shared_with_custom_standalone` y transfiere el valor a `RoomService`.
- Los constructores anteriores delegan con `false`, conservando su comportamiento.
- La ayuda describe la notificación de gamestart local y no presenta el viaje del cliente como confirmado.

### Salas

`server/src/rooms.rs:379-381`, `server/src/rooms.rs:729-731`, `server/src/rooms.rs:812-814` y `server/src/rooms.rs:949-958`:

- Create exige `mapname=LV_Agolith_P` sólo cuando el modo está activo.
- Join rechaza un segundo humano en una sala standalone. La restricción es por sala: otro cliente puede crear y dirigir otra sala en el mismo proceso.
- Sólo el host humano de una sala con exactamente un humano puede añadir, actualizar o borrar bots e iniciar.
- Al desconectarse el único humano se elimina la sala que quedaría sólo con bots.
- No se añadió autocompletado: una sala puede conservar cero bots e iniciar con un humano y cero bots.

### Bots y validaciones

`server/src/rooms.rs:960-1039` y `server/src/rooms.rs:1795-1861`:

- Equipo: `0=Team1`, `1=Team2`; `2` y el resto se rechazan.
- Slot: enteros `0..4`; como máximo cinco registros por equipo.
- Posición: enteros `0..=5`.
- Héroe: debe existir en `unlocked_catalog`; se valida el catálogo estático, no un desbloqueo por cuenta.
- Capacidad: humanos y bots cuentan contra `maxplayer`.
- Un slot ya ocupado por un bot actualiza héroe/posición en el mismo registro y conserva el orden de inserción. No duplica el bot ni vuelve a comprobar capacidad como si fuera un alta.
- Un slot humano, un segundo humano, un cliente que no es host, héroe desconocido, posición/equipo/slot inválido, exceso de capacidad o borrado inexistente devuelve `result:1` sin mutar la sala.
- Los bots usan `IsBot=true`, `IsHost=false`, `Level=0`, `IsReady=false`, `IsPlaying=false`, `TeamSlotType`, `SlotIndex`, `BotHeroId` y `BotPosition` explícitos.
- `UserLoginID`, `Nickname`, `ProfileImg`, `Idp`, `IdpId` e `IdpNickname` quedan vacíos para permitir los fallbacks nativos. Su presentación en el cliente requiere validación visual.

### Gamestart standalone

`server/src/rooms.rs:872-874`, `server/src/rooms.rs:1041-1077` y `server/src/rooms.rs:1667-1674`:

- Revalida host, único humano, mapa, capacidad, ausencia de espectadores, slots únicos y registros de bots.
- Devuelve ACK `result:0` y después `custom_ls_gameStart_Not=true`, `UseDediServer:false` y el `gameWaitRoom` completo.
- `gameWaitRoom.MapName` permanece `LV_Agolith_P` y contiene los bots configurados.
- No contiene `force_join` ni una URL `?listen`.
- No escribe una directiva dedicada ni elimina los registros de la sala después del inicio.
- Permite cero bots sin autocompletar.

No se añadieron `custom_ls_ready` ni `teamchange`: no son necesarios para los handlers y el gamestart implementados; su necesidad para la presentación del cliente sigue abierta.

## 4. Contrato de protocolo

Los cuerpos siguientes van dentro del framing y cifrado de sesión Overprime ya existentes. `PID` es el entero recibido en `pid`; el campo de respuesta se llama `ack`, igual que en la ruta dedicada anterior.

### Alta o actualización

Request:

```json
{"Protocol":"custom_ls_slotchangebot","pid":1002,"team_slot_type":1,"slot_index":0,"bot_hero_id":1006,"bot_position":5}
```

Primer frame exitoso:

```json
{"Protocol":"custom_ls_slotchangebot","ack":1002,"result":0}
```

Segundo frame exitoso:

```json
{"gameWaitRoom":{"MapName":"LV_Agolith_P","Team1List":["..."],"Team2List":["..."]}}
```

El `gameWaitRoom` real incluye todos sus metadatos, `HostUser`, `Spectators` y jugadores completos; los arrays abreviados anteriores sólo resumen este esquema.

Error, sin segundo frame de actualización:

```json
{"Protocol":"custom_ls_slotchangebot","ack":1002,"result":1}
```

Registro bot incluido en `Team2List` para ese ejemplo:

```json
{
  "SlotIndex": 0,
  "UserLoginID": "",
  "Nickname": "",
  "ProfileImg": "",
  "IsHost": false,
  "TeamSlotType": 1,
  "Level": 0,
  "IsReady": false,
  "IsPlaying": false,
  "IsBot": true,
  "BotHeroId": 1006,
  "BotPosition": 5,
  "Idp": "",
  "IdpId": "",
  "IdpNickname": ""
}
```

### Borrado

Request:

```json
{"Protocol":"custom_ls_slotdeletebot","pid":1013,"team_slot_type":1,"slot_index":0}
```

Éxito:

```json
{"Protocol":"custom_ls_slotdeletebot","ack":1013,"result":0}
{"gameWaitRoom":{"MapName":"LV_Agolith_P","Team1List":["..."],"Team2List":[]}}
```

Error, sin actualización:

```json
{"Protocol":"custom_ls_slotdeletebot","ack":1013,"result":1}
```

### Inicio

Request existente:

```json
{"Protocol":"custom_ls_gamestart","pid":1016}
```

Frames standalone exitosos:

```json
{"Protocol":"custom_ls_gamestart","ack":1016,"result":0}
{"Protocol":"custom_ls_gameStart_Not","UseDediServer":false,"custom_ls_gameStart_Not":true,"gameWaitRoom":{"MapName":"LV_Agolith_P","Team1List":["..."],"Team2List":["..."]}}
```

Con el modo desactivado, los dos protocolos de bots vuelven a la ruta de protocolo desconocido (`Ok(None)`): no generan respuesta ni cambian la sala. Gamestart conserva el ACK dedicado exacto y el push anterior:

```json
{"Protocol":"custom_ls_gamestart","ack":4005,"result":0}
{"Protocol":"custom_ls_gameStart_Not","UseDediServer":true,"custom_ls_gameStart_Not":true,"force_join":{"ip":"127.0.0.1","match_type":0,"port":37777}}
```

En ese control OFF, la directiva temporal escrita contiene `match_type=0` y `map=LV_Agolith_P`, y el push no contiene `gameWaitRoom`.

## 5. Verificación real

### Compilación y tests

Ejecutados desde `server/` después del último cambio fuente:

```bash
cargo fmt --all -- --check
cargo check --offline --target-dir target/agent-bot-standalone-integration/final-check
cargo test --offline --target-dir target/agent-bot-standalone-integration/test
cargo build --offline --target-dir target/agent-bot-standalone-integration/final-build
```

Resultados:

- Formato: correcto.
- Check: `Finished dev profile`, correcto.
- Test: `lib.rs`, `main.rs`, `patch_client.rs` y doc-tests terminaron `ok`; el proyecto tiene `0` tests en cada uno, sin fallos.
- Build final: `Finished dev profile`, correcto.
- La verificación funcional procede de la sonda TCP, no de los crates sin tests unitarios.

### Sonda TCP cifrada aislada

Se creó temporalmente `target/agent-bot-standalone-integration/probe`, dependiente del crate local y sin dependencias nuevas. Ejecutó el binario real en procesos hijos, puertos libres de loopback, welcome real, `enter_server`, framing y cifrado de sesión reales. Capturas, tutorial, loadouts y directivas usaron rutas propias bajo el target temporal. Cada proceso hijo se cerró mediante el guard `Drop` de la sonda.

Comando definitivo:

```bash
cargo run --offline \
  --manifest-path target/agent-bot-standalone-integration/probe/Cargo.toml \
  --target-dir target/agent-bot-standalone-integration/probe-build -- \
  target/agent-bot-standalone-integration/final-build/debug/overprime-local-server.exe \
  "C:/Users/Pablo/overprime-revival/server" \
  "C:/Users/Pablo/overprime-revival/server/target/agent-bot-standalone-integration/runtime-verified"
```

Resultado final, conservado en `probe-results.log:72-90`:

- CLI incompatible rechazada.
- Create standalone con un humano y Agolith.
- Grux `1006`, Jungle `5`, skin base `1006001` y campos de identidad vacíos.
- Actualización duplicada sin duplicar registro.
- Rechazo sin mutación de slot, héroe, posición, equipo y slot humano inválidos.
- Rechazo de segundo humano y mutación por no host.
- Orden de inserción de bots.
- Borrado existente/inexistente y cero bots sin autocompletado.
- Gamestart standalone sin `force_join`, `?listen` ni directiva; mapa y bots persisten.
- Gamestart independiente con un humano y cero bots.
- Rechazo de mapa distinto sin ocupar membresía.
- `maxplayer`: rechaza altas por encima de capacidad y permite actualizar un bot existente.
- Eliminación de sala sólo con bots al desconectar el humano.
- Cinco slots distintos `0..4` aceptados en Team2.
- OFF: ambos protocolos de bots sin respuesta y sin cambios en la sala.
- OFF: ACK dedicado exacto, `force_join`, `match_type=0` y directiva conservados.

Marca final obtenida contra el ejecutable cuyo hash figura abajo:

```text
ALL CUSTOM STANDALONE PROBES PASSED
```

La primera compilación de la sonda falló con Rust `E0106` porque el helper temporal `text` no declaraba la lifetime del JSON de entrada (`probe-results.log:4-17`). Se corrigió únicamente esa firma de la sonda; no hubo un fallo de protocolo del servidor. Las ejecuciones posteriores, incluida la ampliada final, están añadidas al mismo log.

No se ejecutó Paragon, no se automatizó UI y no se usaron los puertos de los servicios desplegados.

## 6. Hashes SHA-256

| Archivo validado | SHA-256 |
|---|---|
| `server/src/main.rs` | `d2933d87066f655f2bc0edf676cf0686f15995088e945051355eb209700032b5` |
| `server/src/rooms.rs` | `1e0a7331010e414a4d4ab60e47986728fccc21cd1165a8d7ddbb495bcd9ec886` |
| `server/target/agent-bot-standalone-integration/final-build/debug/overprime-local-server.exe` | `cc48a84488aff1b776dbe6a05d0e7928362fc6e3a11bebeaab8722d8106724a7` |
| sonda temporal `probe/src/main.rs` | `70cbc625ca86df83427f6988450a66a51e38177291a6950733b67ddd6531f034` |
| sonda temporal `probe/Cargo.toml` | `2d6061aa8ba95ea9ec596d840a9930a96b7f90f91fd718841eef7fbadd6d945e` |
| `native/team-slot-enum-memory.tsv` | `d8db99e169d18b35742d44974f465a641432b2ab6a2c8499b705e2baf00149a8` |
| `ghidra-team-slot-enum.log` | `0bd754db74db4c392d2d66127778da0370bc0bd64d2d88fe9a8786f42d702077` |
| `probe-results.log` | `995555935bf587a5fab8971595e002b2e5151d0f3a12f25cd59167f4270d8002` |

El ejecutable y las fuentes temporales de la sonda se eliminan en la limpieza; sus hashes identifican exactamente los artefactos usados en la verificación.

## 7. Archivos y clasificación

- Fuente: `server/src/main.rs`, `server/src/rooms.rs`.
- Investigación: `native/team-slot-enum-memory.tsv`, `ghidra-team-slot-enum.log`.
- Artefacto de prueba persistente: `probe-results.log`.
- Documentación de esta tarea: `INFORME.md`.
- Artefactos temporales: sonda, targets, ejecutables, PDB, locks, capturas y estados bajo `server/target/agent-bot-standalone-integration/`.

## 8. Límites y trabajo visual pendiente

- La prueba demuestra respuestas y estado del frontal. No demuestra que el cliente viaje al mapa, haga spawn de los bots ni ejecute su IA.
- La presentación de nombres mediante fallback nativo, los valores `Level=0`, `IsReady=false`, `IsPlaying=false` y la actualización separada `gameWaitRoom` requieren confirmación en el cliente.
- La selección visual de héroe/skin, los slots y las posiciones deben comprobarse en una partida manual; la sonda sólo comprueba el contrato serializado y el catálogo.
- No se implementó comportamiento de bots en Unreal ni lógica de IA. Esta tarea termina en la integración del frontal.

## 9. Limpieza y handoff

Se eliminó `server/target/agent-bot-standalone-integration/` completo después de guardar resultados y hashes. `test ! -e target/agent-bot-standalone-integration` terminó correctamente y una búsqueda bajo `server/target` no encontró restos. La comprobación posterior de procesos no encontró `custom-standalone-probe.exe` ni servidores de los targets aislados; sólo listó los cinco procesos existentes de `server/target/debug/overprime-local-server.exe`. No se detuvo ni reinició ninguno.

Handoff para el orquestador:

1. Revisar los hashes fuente anteriores y volver a validar si el árbol cambia antes de integrar.
2. Construir el binario de despliegue con el toolchain estándar del proyecto y añadir `--custom-standalone` al comando existente del frontal `--mode overprime` dentro de una transacción de despliegue. No añadirlo al proceso de juego UDP/Unreal.
3. No hacen falta plantillas nuevas ni cambios en `match_directives` para esta ruta.
4. Tras el despliegue coordinado, comprobar el control OFF y la variante ON por protocolo; después el usuario debe validar manualmente actualización de sala, nombres, readiness, inicio, viaje, spawn, héroe/posición e IA.
5. Si el cliente exige otro callback o readiness, derivarlo de evidencia nativa y de la captura de esa prueba antes de modificar el contrato.
