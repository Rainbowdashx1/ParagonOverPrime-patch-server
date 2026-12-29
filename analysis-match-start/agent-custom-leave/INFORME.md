# `custom_ls_leave`: ACK y lifecycle de membresía

Fecha: 2026-12-28.

Estado: **Fuente** y **Protocolo**. La implementación está en fuente y pasó TCP cifrado real aislado en modos standalone ON y multi-humano OFF. No se desplegó, no se reiniciaron servicios y no se ejecutó UI.

## 1. Fallo real y alcance

Captura: `captures/front/1798439460895-1-127.0.0.1_54389-packets.jsonl`.

- Líneas 23–24: `custom_ls_create pid=2061931264` crea `room-1` con `result:0`.
- Línea 26: `request_userprofile` queda sin respuesta; pertenece a otro agente y no se modificó.
- Línea 27: `custom_ls_leave pid=1174813056` no recibe respuesta.
- Líneas 28–44: la sala sigue listada con `PlayerCount:1`; join y create devuelven `result:1` porque la conexión conserva su membresía.

Causa en fuente: `RoomService::handle` no reconocía `custom_ls_leave`. El lifecycle de desconexión sí eliminaba jugador/membresía, pero también retiraba identidad y sink, por lo que no podía invocarse directamente para un leave que mantiene la conexión.

Archivo fuente modificado exclusivamente:

- `server/src/rooms.rs`.

No se cambiaron `overprime.rs`, create/join, plantillas, estado, binarios activos, lanzadores ni documentos compartidos.

## 2. Contrato nativo

Se reutilizó evidencia Ghidra dirigida ya extraída con `-noanalysis -readOnly`; no fue necesario reabrir el proyecto.

| Elemento | Dirección | Hecho |
|---|---:|---|
| Constructor leave, variante con limpieza previa | `0x14144a170` | Escribe `custom_ls_leave`, sin campos propios; registra callback |
| Constructor leave | `0x1414503b0` | Mismo protocolo y callback, sin campos propios |
| Callback | `0x14143bd90` | Compartido con create; procesa `gameWaitRoom` opcional y errores |
| Parser de sala/result | `0x14146b030` | Sólo actualiza sala si `gameWaitRoom` está presente; también reconoce `result` |
| Correlación común | `0x141a61cf0` | `ack:number` localiza el callback registrado con `pid` |

Request nativo:

```json
{"Protocol":"custom_ls_leave","pid":1174813056}
```

ACK mínimo de éxito implementado:

```json
{"Protocol":"custom_ls_leave","ack":1174813056,"result":0}
```

Error sin membresía:

```json
{"Protocol":"custom_ls_leave","ack":1174813056,"result":1}
```

No se añadieron `s_result`, `gameWaitRoom` ni otros campos al ACK. Las notificaciones a los restantes usan los contratos ya existentes `custom_ls_leave_Not` y `custom_ls_changeHost_Not`.

## 3. Cambios en `rooms.rs`

### Despacho

`server/src/rooms.rs:423-443` incluye `custom_ls_leave` en los protocolos de sala y lo dirige a `State::leave`.

### Handler

`server/src/rooms.rs:804-818`:

- Sin membresía/sala asociada: `result:1`, sin mutación ni pushes.
- Con membresía: ejecuta el lifecycle común y devuelve ACK `result:0` al solicitante.
- Conserva `identities`, `sinks` y el resto del estado de conexión. Por eso el mismo `connection_id` puede volver a crear o unirse sin otro `enter_server`.

### Lifecycle compartido

`server/src/rooms.rs:820-887`, `leave_current_room`:

1. Localiza membresía y sala antes de mutar.
2. Elimina la membresía y el jugador de Team1/Team2/Spectators.
3. En standalone, si no queda ningún humano elimina la sala incluso con bots y no genera pushes.
4. Si la sala queda vacía en cualquier modo, la elimina sin pushes.
5. Si sale el host y quedan jugadores, promueve al siguiente host.
6. Construye `gameWaitRoom` actualizado y envía a los restantes `leave_Not`; si hubo promoción, también `changeHost_Not`.
7. Los destinatarios se calculan de los jugadores restantes: el que sale no recibe su propio push y una sala eliminada no recibe nada.

`disconnect`, ahora en `server/src/rooms.rs:362-368`, conserva su comportamiento previo de retirar sink, identidad y matchmaking; después llama al mismo helper y devuelve sus pushes. Un disconnect posterior a un leave explícito no tiene membresía y no duplica notificaciones.

No se duplicó la lógica de borrado/promoción/notificación entre ambos caminos.

## 4. Validación real aislada

### Build y tests finales

Desde `server/`:

```bash
cargo fmt --all -- --check
cargo check --offline --target-dir target/agent-custom-leave/final-check
cargo test --offline --target-dir target/agent-custom-leave/test
cargo build --offline --target-dir target/agent-custom-leave/final-build
```

Resultados:

- Formato final: correcto. La primera comprobación señaló únicamente una línea de formato en `disconnect`; se aplicó esa corrección y la validación final pasó.
- Check: `Finished dev profile`, correcto.
- Tests: `lib.rs`, `main.rs`, `patch_client.rs` y doc-tests terminaron `ok`; el proyecto contiene cero tests en cada target.
- Build final: correcto.
- La verificación funcional procede de la sonda TCP, no de los targets sin tests unitarios.

### Sonda TCP

Sonda Rust con `std` y crate local para codec/JSON, creada bajo `server/target/agent-custom-leave/`. Ejecutó el binario final en procesos hijos con puertos loopback libres, welcome, framing y cifrado reales. Capturas y archivos tutorial/heroes/matches usaron sólo rutas temporales. Las plantillas activas se leyeron sin modificar.

Comando final:

```bash
cargo run --offline \
  --manifest-path target/agent-custom-leave/probe/Cargo.toml \
  --target-dir target/agent-custom-leave/probe-build -- \
  target/agent-custom-leave/final-build/debug/overprime-local-server.exe \
  "C:/Users/Pablo/overprime-revival/server" \
  "C:/Users/Pablo/overprime-revival/server/target/agent-custom-leave/runtime-direct-disconnect"
```

Cobertura standalone ON:

- Leave sin membresía: `result:1`.
- Create → leave con ACK textual exacto → roomlist vacío → info `result:1`.
- Recreate en la misma conexión, conservando identidad/nickname.
- Create con bot Grux → leave: borra la sala sólo-bot, no emite push y permite volver a crear.
- Leave repetido sin membresía: `result:1`.
- Ningún archivo matches/durable temporal creado.

Cobertura multi-humano OFF, con salas de capacidad dos:

- Host + guest; leave del host: ACK al host, `leave_Not + gameWaitRoom` y `changeHost_Not` al guest, que queda promovido.
- El host crea otra sala con la misma conexión; un tercer cliente se une y el host recibe `Join_Not`, demostrando conservación de identidad y sink.
- Leave libera cupo y la misma conexión puede reingresar a la primera sala.
- Leave de no host envía sólo `leave_Not`; no cambia host.
- Disconnect posterior a ese leave no genera un segundo push.
- Disconnect directo de un host con membresía conserva `leave_Not + changeHost_Not` y promoción.
- Leave del último humano elimina salas vacías; roomlist final vacío.

Salida real final:

```text
PASS standalone create -> leave ACK -> empty roomlist/info error
PASS standalone bot-only room deleted on leave; identity retained for recreate
PASS standalone repeated leave has result1 and no durable writes
PASS multi host leave ACK; remaining guest gets leave+changeHost and promotion
PASS explicit leave preserves identity/sink for recreate and later join push
PASS multi leave frees capacity and same connection can rejoin
PASS non-host leave has no host change; later disconnect emits no duplicate push
PASS direct host disconnect keeps leave+changeHost lifecycle
PASS multi final human leave deletes empty rooms; final roomlist empty
ALL CUSTOM LEAVE PROBES PASSED
```

Todos los procesos servidor de prueba fueron hijos de la sonda y terminaron mediante su guard. La comprobación posterior encontró cero procesos de sonda y sólo los cinco servicios existentes de `server/target/debug`.

## 5. Hashes SHA-256

| Archivo | SHA-256 |
|---|---|
| `server/src/rooms.rs` final | `c17149f31c62ab2030da530b97680ae7de5aca8e1333899b14f0782bde62f468` |
| Ejecutable final validado, temporal | `ab41d52f3e8f5f77dec0eae824e3c3e12f5d0c8e263a538e0875f3a8c9715bd7` |
| Sonda `probe/src/main.rs` | `74ba3e3088fcfe4530f9b04005af4b9396e19c999e7d54b4a8045e766cd01c45` |
| `probe-results.log` completo | `c720c7154a4d9a26026fb2d32d452a2fc4c86201e47bae69e315cf6fb3d6384d` |
| Captura real del fallo | `446a560c818295fc44d0bd11174f380112921c61b8d7206a6767736eaabc114b` |
| Evidencia nativa `1414503b0.c` | `22e93a32286df1af5b31abc7852e2fd55ad8f572975805afcf3d04f9c47d5755` |
| Evidencia nativa `14144a170.c` | `455e7610a6c8b242e400a6e6261cecba5e073947f9220683768ef8967bd7138e` |
| `callback-thunks.tsv` | `169d2000cb703803916fc7b48cd10dc8ad1105fdc9a4a3b9182be457a5d3246a` |

El ejecutable y las fuentes de sonda son temporales; sus hashes identifican los artefactos efectivamente probados.

## 6. Límites y handoff

- No hay despliegue ni confirmación visual del botón Salir. El siguiente agente/orquestador debe integrar `rooms.rs`, ejecutar su transacción y repetir postdeploy: create → leave ACK → roomlist sin sala → info `result:1` → create nuevo.
- `request_userprofile` permanece sin respuesta en la captura y fuera de este cambio; otro agente lo investiga.
- Esta tarea no altera gamestart, viaje, bots, spawn, IA ni combate.
- El comportamiento OFF multi-humano quedó probado por protocolo aislado; una prueba visual con varios clientes reales sigue siendo independiente.

## 7. Limpieza

Se eliminó `server/target/agent-custom-leave/` completo, incluidos fuentes de sonda, ejecutables, PDB, Cargo.lock, capturas, estados y targets. `test ! -e target/agent-custom-leave` terminó correctamente. No quedaron procesos temporales y no se tocó ningún servicio activo.
