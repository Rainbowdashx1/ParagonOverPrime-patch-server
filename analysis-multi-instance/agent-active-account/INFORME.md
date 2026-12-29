# Rechazo de actor duplicado por install GUID

## Decisión

La admisión debe hacerse en **NMT_Login**, antes de construir `NMT_Welcome`, usando el install GUID canónico derivado del propio `Login`. Un registry dentro del bucle UDP puede imponer «un actor/sesión admitida por GUID» sin IPC para todos los peers de **un proceso `--mode unreal`**.

Un peer distinto que presente un GUID ya reservado recibe **NMT_Failure, ID 6, con un único `FString` de razón**. La respuesta propuesta usa `duplicate_install_guid`. El timeout se emplea después para liberar estado; no sustituye al rechazo explícito.

`PlayerId` no participa en la clave. `OPUserID` tampoco: los dos peers reales 54165 y 61537 contienen `OPUserID=25874078`, y el servidor convierte ausencia en cadena vacía (`analysis-unreal-handshake/agent-login-current/login-fields.tsv:2-3`, `server/src/game.rs:860-866`).

## 1. Qué identidad existe en cada fase

| Fase | Datos disponibles | Consecuencia |
|---|---|---|
| Frontal TCP `login` | La captura contiene `machine_id`, pero `response_for` solo valida `pid` para responder | No hay reserva de máquina en esta rama (`server/src/overprime.rs:294-305`) |
| Frontal `enter_server` | `machine_id`; se guarda una `Identity` por `connection_id` | Es el primer punto frontal con la máquina registrada (`server/src/overprime.rs:266-269`, `server/src/rooms.rs:169-188`) |
| Lobby frontal | La membresía usa `connection_id`; `RoomPlayer` copia `machine_id` a `UserLoginID` e `idp_id` | `connection_id` identifica transporte, no una cuenta persistente (`server/src/rooms.rs:965-982`) |
| `custom_ls_gamestart` / `force_join` | IP, puerto y `match_type` | No viaja GUID, OPUserID, cookie, ticket ni `connection_id` al UDP (`server/src/rooms.rs:498-510`) |
| UDP stateless | `peer`, timestamp, flags y cookie HMAC de 20 bytes | La cookie liga el desafío a IP:puerto y tiempo; no contiene cuenta (`server/src/stateless.rs:102-155`) |
| Hello / Challenge | Versión, token de cifrado y challenge | Todavía no hay GUID ni PlayerId |
| **NMT_Login** | URL con `Name` y `OPUserID`, `UniqueNetId`, y las otras dos cadenas | Primera fase UDP con GUID recuperable; `PlayerId` aún es `None` (`server/src/game.rs:787-867`) |
| Welcome / Netspeed | La `GameConnection` ya conserva `Login` y OPUserID | Todavía no hay PlayerId |
| **NMT_Join** | ID 9 sin campos; reutiliza la identidad guardada | No puede aportar un GUID nuevo; aquí se asigna PlayerId y se construye el plan inicial de actores (`server/src/game.rs:974-1048`) |
| RPC `ClientHello` | `machine_id` directo y `login_id`, ambos opcionales | Llega por el PlayerController, después de Join y de abrir actores; es tarde para la admisión mínima (`server/src/game.rs:899-933`, `server/src/unreal.rs:1086-1089`) |

En las capturas reales, `machine_id=1508AD3CE2AF4C46B5F2E9F9584A489E` coincide con el sufijo de `Name` y del `UniqueNetId` textual `DESKTOP-D3K0ALF-1508AD3CE2AF4C46B5F2E9F9584A489E` (`captures/front/1798357721492-0-127.0.0.1_62596-packets.jsonl:1`, `analysis-unreal-handshake/agent-login-current/login-fields.tsv:2-3`). El `UniqueNetId` completo incluye hostname: no debe usarse entero como si fuese solo el install GUID.

El origen nativo de `ClientHello.MachineID` formatea 16 bytes y elimina guiones (`analysis-actor-bootstrap/client-hello-research/agent-native/INFORME.md:54-65`). Esto confirma el formato observado, pero no define por sí solo todas las reglas de extracción desde el `Login`.

### PlayerId no es persistente

`PlayerIdAllocator` empieza en `0x100` y se incrementa por proceso (`server/src/game.rs:106-119`). El ID se asigna en Join, no procede del payload y no se libera como cuenta. Un retry de la misma `GameConnection` conserva el ID; reset, cookie nueva o reconexión tras expiración produce una sesión nueva y el siguiente ID. Reiniciar el proceso reinicia el contador. La reutilización de PlayerState entre conexiones no está implementada.

## 2. Frontal y UDP no comparten actualmente la cuenta activa

`start-local.cmd:21-23` y `start-network.cmd:27-29` lanzan ejecutables separados para HTTP, frontal y UDP. `RoomService.shared()` es un `OnceLock` dentro de cada proceso; `run_udp` sale por su propia rama y no recibe ese servicio (`server/src/main.rs:73-84`, `server/src/rooms.rs:123-137`).

Por tanto:

- Dos conexiones frontales pueden registrar el mismo `machine_id`; `identities` está indexado por `connection_id` y no hay adquisición exclusiva.
- UDP no puede consultar la identidad frontal ni saber qué conexión solicitó `force_join`.
- El registry UDP propuesto cubre únicamente su socket/proceso. No cubre otro proceso UDP, otro shard ni el frontal.
- El progreso de perfil por `machine_id` y un lease activo son datos distintos: liberar un lease no debe borrar el progreso persistente.

## 3. Control de rechazo demostrado

La tabla Pending ya recuperada asigna ID **6** al caso `0x143820a40`: el dispatcher decrementa el ID y su índice 5 corresponde a Failure (`analysis-unreal-handshake/pending-challenge-welcome-disassembly.tsv:28-36`, `analysis-unreal-handshake/pending-control-direct-table.tsv:7`). La nueva exportación readOnly confirma en `ghidra/failure-receiver.tsv`:

- `0x143820a40-0x143820a4f`: inicializa un FString vacío.
- `0x143820a54`: llama a `0x141c418e0`, el serializador FString, para leer **una** cadena.
- `0x143820a59-0x143820a61`: comprueba error de lectura.
- `0x143820ad8-0x143820ae5`: entrega la cadena a `0x140804c60`.
- `0x143820aed`: continúa por `0x143742340`.

No hay un byte adicional de tipo de fallo ni un entero de código en el payload. El formato lógico es:

```text
uint8  id = 6
FString reason
```

`ClientHello` no puede mejorar esta decisión: el sender nativo de Join escribe `09` (`ghidra/join-sender.tsv:19`) y el callback posterior limpia el NetDriver pendiente (`ghidra/join-transition.tsv:25-29`). La investigación previa también documenta la retirada de `PendingNetGame` tras esa transición (`analysis-join-protocol/INFORME.md:129-142`). Por ello, la ruta garantizada para este receptor es **Login, en lugar de Welcome**. Esperar a Join deja al cliente sin ese receptor Pending demostrado y además obliga al servidor a crear PlayerId/actores antes de rechazar.

Vector propuesto y validado con los codecs Rust reales (`failure-vector.txt`):

```text
reason       = duplicate_install_guid
payload hex  = 06170000006475706c69636174655f696e7374616c6c5f6775696400
bytes        = 28
bits         = 224
consumido    = 224/224
```

`06` es el ID; `17 00 00 00` es el contador FString 23, que incluye el NUL. La razón es una cadena local estable propuesta, no un literal nativo recuperado ni un código oficial. Debe viajar en canal Control 0 fiable, con el `control_name` aprendido de Hello y framing Oodle/identity normal, ocupando el puesto de Welcome. Se cachean bytes y secuencia fiable para retransmitir el mismo resultado.

## 4. Registry concreto

```rust
type LeaseId = u64;

struct Owner {
    peer: SocketAddr,
    cookie: [u8; 20],
}

struct Lease {
    id: LeaseId,
    owner: Owner,
    last_seen: f64,
}

struct ActiveAccountRegistry {
    by_guid: HashMap<InstallGuid, Lease>,
    next_id: LeaseId,
}
```

Cada `GameConnection` guarda `active_lease: Option<(InstallGuid, LeaseId)>`. El GUID es el tipo canónico suministrado por el trabajo de formato/parche ID del otro agente; este diseño no introduce otro parser.

Operaciones:

```text
acquire(guid, owner, now) -> Granted(lease) | AlreadyOwned(lease) | Conflict(owner_peer)
release(guid, lease_id)   -> bool
touch(guid, lease_id, now)-> bool
```

Reglas:

1. `AlreadyOwned` exige coincidencia de **peer y cookie**. Es el retry idempotente de la misma sesión.
2. `Conflict` no altera el lease existente ni su `last_seen`; un peer rechazado no prolonga la sesión ajena.
3. `release` compara GUID e ID. Un cleanup atrasado de una generación anterior no puede liberar un lease nuevo.
4. Los IDs son monotónicos dentro del proceso/autoridad. El agotamiento de `u64` debe ser error, no reutilizar un ID.
5. La adquisición y el estado de `GameConnection` se actualizan en el mismo bucle UDP. Si codificar Welcome falla tras adquirir, se hace rollback del lease recién creado.
6. `peer` y cookie identifican posesión del lease; nunca sustituyen al GUID como identidad de instalación.

## 5. Ciclo de vida y reconexión

```text
sin identidad
  --Login válido + acquire--> admitido/reservado
  --Login duplicado-------> rechazado, Failure cacheado, sin lease
admitido --Welcome/Join----> activo con actores
admitido/activo --reset----> sin identidad + release
admitido/activo --idle 30s-> eliminado + release
rechazado --retry---------> mismo Failure
rechazado --Hello reset---> puede volver a intentar admisión
```

### Adquisición

- Reservar en Login, no en Join ni ClientHello. Así una sesión válida que todavía no terminó Join ya impide una segunda admisión con el mismo GUID.
- No asignar PlayerId ni crear actores en la rama duplicada.
- `identity`, `joined` y el plan de actores permanecen sin activar en el rechazo. Solo se guarda el estado de Failure necesario para retries.
- Un GUID ausente, inválido o no soportado recibe `invalid_install_guid` y tampoco se admite. Permitirlo convertiría la ausencia de identidad en una exención del límite.

### Retry

- Retry del mismo peer+cookie tras Welcome: conserva lease, Welcome y PlayerId; no ejecuta otra adquisición.
- Retry tras Failure: devuelve el Failure cacheado, sin consultar repetidamente ni cambiar el dueño.
- Un Hello normal de reset limpia primero el lease y después identidad, Join, PlayerId y caches. Después puede presentar el mismo GUID u otro.
- El mismo peer con una cookie nueva solo se admite inmediatamente porque la rama stateless reemplaza y elimina primero la sesión anterior (`server/src/main.rs:258-267`). Peer igual sin cookie igual no se considera por sí solo un retry.

### Expiración y borrado

Reutilizar `SESSION_IDLE_TIMEOUT_SECONDS = 30.0` y el reloj monotónico actual. La condición es `now - last_incoming >= 30.0`; a 29,999 s no expira y a 30,000 s sí.

- La expiración debe abarcar también una sesión con lease que aún no hizo Join y una sesión rechazada con Failure cacheado. `should_expire` actual solo cubre `joined` (`server/src/game.rs:258-260`), por lo que debe ampliarse para estos estados.
- Todo borrado de `games` llama `release` con el token guardado: expiración (`main.rs:156-163`), reemplazo de cookie (`main.rs:258-267`) y cualquier futura eliminación explícita.
- Un datagrama válido del dueño actualiza actividad. Un conflicto de otro peer no lo hace.
- Los `ConnectionReset` de socket conservan el comportamiento actual y terminan de liberar por idle expiry; no se interpreta ese error como prueba inmediata de cierre.
- Reiniciar el proceso elimina registry, sesiones y leases. No hay leases durables.

### Reconexión mínima definida

- Mismo canal/cookie: retransmisión idempotente, mismo PlayerId.
- Mismo peer con cookie nueva: reemplazo de sesión, release anterior y admisión nueva inmediata.
- Peer distinto mientras el lease sigue vivo: Failure; no hay takeover ni «último login expulsa al anterior».
- Peer distinto después de expiración/reset: admisión nueva.
- Una sesión nueva recibe un PlayerId nuevo y estado `FirstJoined`; no se promete restauración de actor, partida o PlayerState. Conservar PlayerId entre sesiones requeriría un registro de jugador separado y duradero, no una extensión del lease activo.

## 6. Implementación mínima futura

No se aplicó código. El cambio acotado queda así:

1. **`server/src/unreal.rs`**: añadir `encode_failure(reason)` con ID 6 y el `write_net_string` existente. Mantener el vector anterior como prueba lógica.
2. **`server/src/game.rs`**:
   - incorporar `InstallGuid` mediante el helper compartido del otro agente;
   - añadir registry/lease y cache `failure_reply`, razón y secuencia;
   - pasar `peer` y `&mut ActiveAccountRegistry` al procesamiento conectado;
   - adquirir en `handle_login` antes de Welcome;
   - emitir/cachear Failure en conflicto;
   - liberar en `reset_for_normal_hello` y limpiar ambos caches;
   - ampliar expiración a lease pendiente y rechazo.
3. **`server/src/main.rs`**: crear un registry junto a `games`/`player_ids`, pasarlo al handler y liberar antes de cada `games.remove`/expiración.
4. No cambiar `PlayerIdAllocator`: sigue asignando en Join. El orden de pruebas debe comprobar que Failure no consume IDs.

Un callback `LoginAdmission` puede aislar `GameConnection` del registry si se prefiere no acoplar sus tipos. La condición importante es decidir antes de fijar `welcome_reply` e `identity`; decodificar Login una segunda vez en `main` después de aceptar Welcome no es una admisión fiable.

## 7. Qué hace falta para coherencia frontal + UDP

Para la política mínima de **un actor por GUID**, una autoridad compartida debe mantener leases por rol `front` y `actor`. El lease frontal nace de `enter_server.machine_id`; el actor nace del GUID de Login. Un front y un actor con el mismo GUID pueden coexistir porque son fases de la misma instalación; dos leases `actor` distintos compiten atómicamente. Ambos procesos deben usar la misma canonicalización y operaciones acquire/touch/release.

Hay dos formas válidas:

- unir frontal y UDP en un proceso y compartir un `Arc<Mutex<...>>`; requiere cambiar la orquestación actual;
- conservar procesos y usar un servicio IPC/local con compare-and-set atómico, TTL, heartbeat y tokens de generación. Un `OnceLock` o un `Arc` por ejecutable no resuelve esta variante.

Si además se exige **una única sesión combinada frontal+UDP por GUID**, hace falta un grant de transición que vincule el lease frontal con el actor. El `force_join` actual no lleva ese grant y el Login tampoco recibe uno del servidor. Habría que demostrar un campo compatible para entregarlo y devolverlo; inventar un campo no cerraría la coherencia.

El rechazo frontal requiere además su propio control/protocolo. Actualmente solo está implementada la respuesta de éxito `enter_server_response result=0`; este trabajo no determinó un código de error frontal y no propone reutilizar NMT_Failure por TCP.

## 8. Pruebas y límites

La matriz ejecutable futura está en `casos-de-prueba.tsv`. Debe recorrer el handler real con datagramas de prueba y verificar tanto el registry como el datagrama Failure decodificado; no basta con probar un `HashMap` aislado.

Alcance exacto:

- La garantía local es una admisión por GUID dentro de un solo proceso UDP. La garantía distribuida exige la autoridad anterior.
- `ClientHello.machine_id` es opcional y posterior. La implementación mínima toma como identidad de admisión el GUID de Login; una discrepancia Login/ClientHello requiere una validación posterior y una ruta de desconexión post-Join que no se investigó aquí.
- No se determinó rechazo frontal ni reanudación persistente de PlayerState.
- GUID, OPUserID y UniqueNetId son valores afirmados por el cliente. La política detecta valores duplicados; no autentica instalaciones ni impide que alguien copie o cambie bytes para presentar otra identidad.

### Dependencia del otro agente

La implementación necesita su contrato para `InstallGuid`: decodificación de los 16 bytes, aceptación de 32 hex/36 con guiones, mayúsculas, hostname compuesto, precedencia entre `Name` y `UniqueNetId`, valores `Invalid`/binarios y mismatch. El registry debe recibir ese tipo ya normalizado. No se hizo aquí ningún parche de ID ni un segundo extractor basado en suposiciones.

## 9. Verificación realizada

- Ghidra `OverprimeQuick`, `-process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly`: tres rangos finales exportados; el log confirma `Discarding changes ... read-only` (`ghidra/headless-final.stdout.log:43-50`).
- Sonda Rust temporal bajo `server/target`: usó `BitWriter`, `BitReader` y codec FString reales de `unreal.rs`; ID, contador, bytes y consumo del vector pasaron. Sonda, EXE y PDB eliminados.
- No se ejecutó cliente/UI, no hubo descargas y no se modificó producción ni el INFORME principal.

## 10. Implementación y despliegue

Se implementó el registry en `server/src/accounts.rs` y se integró en `game.rs`/`main.rs`. `InstallGuid` conserva 16 bytes y exige 32 dígitos hex; normaliza a mayúsculas. En NMT_Login extrae el sufijo tras el último `-` de `Name` y `UniqueNetId` textual y exige que ambos coincidan. `OPUserID` no participa.

La adquisición ocurre antes de Welcome/PlayerId. Un peer distinto con el GUID ocupado recibe NMT_Failure ID6 y `duplicate_install_guid`; entradas inválidas o discrepantes reciben `invalid_install_guid`. Ambos controles usan canal0 fiable y framing Oodle bit0. Un Login sin GUID admitido no crea actores ni consume PlayerId. El vector Failure conserva los 28 bytes y 224 bits documentados.

Los leases se liberan al reemplazar la cookie, al expirar una sesión admitida/rechazada y al recibir un Hello nuevo con una secuencia fiable distinta. Una retransmisión del Hello original conserva el challenge y la sesión. Welcome, Failure y Join duplicados mantienen respuestas cacheadas y PlayerId estable.

### Verificación ejecutada

La sonda de handler reprodujo el Hello/Login real de peer54165 y el Welcome de42 bytes exactamente. Pasaron acquire/retry/conflict/touch/generación/release, GUID con mayúsculas, mismatch Name/UniqueNetId, Failure exacto y retry, dos GUID distintos con Join PlayerId256/257, retry Join, expiración pre/post Join, reconexión y Hello nuevo con release.

Una segunda sonda ejerció el bucle UDP real por sockets en un puerto temporal, incluyendo stateless challenge/cookie, Oodle y los handlers de `main`: A Welcome+Join, B mismo GUID rechazado, C GUID distinto aceptado, reemplazo de cookie y expiración. Resultado: `ALL WIRE ACCOUNT CHECKS PASSED`. El log de producción temporal confirma PlayerId256/257, rechazo antes de Welcome, release al reemplazar cookie y admisión del mismo GUID tras expirar. El servicio temporal fue detenido y las sondas/capturas eliminadas.

`patch_client --install-id` generó el ID UUIDv4 `E8DFB0A34B4447428B6D8FF59B4F9147`. Ghidra validó el ejecutable final con `status=ok` en `agent-install-id/deployed-validation/summary.tsv`; SHA256 `bf11e1ac97da55caf91f774e13d9ffa89e9fe3988f6a069c825ceaeee81e4bd6`. Se instaló en el cliente de trabajo y en el Shipping de Steam, conservando `.exe.original` y una copia pre-GUID. No se ejecutó el cliente.

El alcance distribuido, la autenticación contra copia del ejecutable, el grant frontal+UDP y la validación posterior de ClientHello permanecen como se documenta arriba.
