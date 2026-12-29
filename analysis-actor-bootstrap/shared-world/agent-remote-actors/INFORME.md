# Replicación inicial de PlayerController/PlayerState remotos

## Resultado

Se implementó la réplica inicial de PC/PS entre clientes del mismo proceso `--mode unreal` en tres archivos de producción:

- `server/src/game.rs`: snapshots, fanout, asignación de canales, planes remotos, deduplicación y colas.
- `server/src/main.rs`: integración con el `HashMap<peer, GameConnection>` en `Login`, primer `Join` y `tick_oodle`.
- `server/src/unreal.rs`: apertura dinámica con referencias mapeadas/sin exports y parametrización de canal conservando los wrappers anteriores.

El primer jugador conserva su plan propio original. Un cliente que entra después recibe primero su plan propio completo y después los jugadores remotos, en orden de `PlayerId`. Un `Join` posterior se comunica a las demás conexiones una sola vez. Las colas remotas esperan a que terminen todos los bunches propios pendientes.

## 1. Snapshot y fanout

### Snapshot en Login

Antes de procesar un datagrama que puede contener el primer `Login`, `main.rs` toma snapshots de las conexiones ya `joined`, excluye el propio peer y los ordena por `PlayerId`. El snapshot contiene:

- `PlayerIdentity` completa, incluidos `Login`, `UniqueNetId`, `PlayerId` y NetGUID;
- `HeroSelection`, si existe.

El snapshot se aplica únicamente si el `Login` tuvo éxito y la conexión adquirió su `install_id`. No se aplica en un `Failure`, en un retry de `Login` ni en un `Hello`. Un fanout recibido antes del `Login` o antes del `Join` queda en el mismo conjunto ordenado de remotos y se incorpora al plan inicial; la deduplicación evita que el snapshot lo añada otra vez.

### Fanout del primer Join

`main.rs` detecta exclusivamente la transición `joined=false -> true`. El snapshot del nuevo jugador se entrega a todas las demás conexiones:

- si el receptor todavía no creó su plan inicial, el remoto se añade después de su plan propio;
- si el plan inicial ya existe, se codifica una cola remota independiente;
- `tick_inner` da prioridad a `pending_initial_actor_bunches` y después drena `pending_remote_actor_bunches`, sin esperar el intervalo de keepalive.

Un retry exacto o con nueva packet sequence de `Join` no vuelve a hacer fanout. La retransmisión con secuencia nueva conserva el comportamiento anterior del plan inicial y no reconstruye ni duplica las colas remotas posteriores.

### Deduplicación e IDs

La deduplicación usa `PlayerId` y comprueba que los NetGUID coincidan con el remoto ya conocido. También rechaza colisiones de NetGUID o de identidad con el jugador local. No consulta ni modifica `PlayerIdAllocator`: snapshots, fanout y retries no consumen `PlayerId` ni NetGUID adicionales.

## 2. Canales, secuencias y contenido

Para cada conexión receptora, los canales remotos se asignan en pares desde 5:

```text
remoto 0: PC canal 5, PS canal 6
remoto 1: PC canal 7, PS canal 8
remoto 2: PC canal 9, PS canal 10
...
```

Los canales propios PC1/GameState2/WorldSettings3/PS4 no cambian. Sea `I = initial_out_sequence(cookie) & 0x3ff`; cada remoto genera, en este orden:

```text
PC open                  canal PC     fiable (I+1)&0x3ff   hasExports=0
PS open                  canal PS     fiable (I+1)&0x3ff   hasExports=0
PS.Owner = PC            canal PS     no fiable
PS.PlayerId + UniqueId   canal PS     no fiable
PC.PlayerState = PS      canal PC     no fiable
SetSelectedHero_S2AC     canal PS     fiable (I+2)&0x3ff   si hay selección
SetSelectedHeroSkin_S2AC canal PS     fiable (I+3)&0x3ff   si hay selección
```

Por tanto, un remoto sin selección tiene cinco bunches y uno con selección tiene siete. Owner, PlayerId/UniqueId, el enlace PC→PS y las RPC reutilizan los codecs existentes.

### Mappings y aperturas sin exports

El plan propio sigue exportando una sola vez:

```text
nivel 5
PC clase 15 / package 17
PS clase 19 / package 21
```

Las aperturas remotas posteriores contienen solamente las referencias mapeadas `ActorNetGUID`, nivel 5 y clase 15/19, seguidas de los cuatro flags de transformación a cero. No repiten paths, clases, packages ni cadenas de nivel en `hasExports`.

`unreal.rs` añade:

- `encode_mapped_dynamic_actor_open_payload`, basado en el spawn de `encode_dynamic_actor_open_payload` sin el prefijo de exports;
- `encode_unmapped_reliable_actor_open_bunch_on_channel`, variante del open existente con `hasExports=0`;
- `encode_player_state_fields_bunch_on_channel`;
- `encode_set_selected_hero_bunch_on_channel` y `encode_set_selected_hero_skin_bunch_on_channel`.

Los wrappers antiguos `encode_player_state_fields_bunch`, `encode_set_selected_hero_bunch` y `encode_set_selected_hero_skin_bunch` delegan en canal 4 y conservan su firma y bytes.

### Evidencia del formato

No se introdujo una variante wire no demostrada. El envelope `hasExports=0`, las referencias mapeadas y el spawn dinámico sin transformaciones ya están fijados en `analysis-actor-bootstrap/INFORME.md`, secciones 3 y 4, con las decompilaciones de `final-validation/`. Esa evidencia se obtuvo con Ghidra `analyzeHeadless -noanalysis -readOnly`. Los nuevos codecs componen esos writers demostrados; no fue necesaria una nueva variante ni una nueva sesión Ghidra.

## 3. Regresión del plan real

La sonda repasó el handler real con los datagramas archivados de `peer56901`: Hello, Login, ACK, Netspeed y Join. Sin selección ni remotos:

- el plan mide exactamente **635 bytes**;
- contiene exactamente siete bunches;
- coincide byte por byte con `analysis-actor-bootstrap/post-join-research/nack-cause/exports-error/corrected-plan-peer56901.hex`;
- un duplicado exacto de Join devuelve el mismo vector.

Esto cubre el plan real sin selección/remotos y comprueba que la parametrización no cambió sus exports, mappings, secuencias ni contenido.

## 4. Pruebas funcionales de handler

Se utilizó el `GameConnection` público y los encoders/decoders reales, con identidad y/Oodle sin compresión según el caso. Los tres jugadores principales tienen `UniqueId` textual de 600 caracteres, cuentas/GUID diferentes y selecciones 1002/1002001, 1003/1003001 y 1004/1004001.

La matriz verificada fue:

```text
receptor A: propio PlayerId256 PC4/PS6;  B PC22/PS24 canales5/6; C PC26/PS28 canales7/8
receptor B: propio PlayerId257 PC22/PS24; A PC4/PS6 canales5/6;  C PC26/PS28 canales7/8
receptor C: propio PlayerId258 PC26/PS28; A PC4/PS6 canales5/6;  B PC22/PS24 canales7/8
```

Se comprobó:

1. Snapshot de A en B/C y fanout A→B, B→A/C y C→A/B, en ambas direcciones.
2. C conectado mediante `Login` antes del `Join` de B: recibe B tardíamente y su plan final contiene una sola copia de A y B.
3. Los cuatro opens propios con exports y todos los opens remotos sin exports, con actor/nivel/clase exactos.
4. Canales, fiabilidad y secuencias de cada bunch. La cookie de C fuerza wrap: opens 0, héroe 1 y skin 2.
5. Owner, PC→PS, PlayerId, UniqueId completo, héroe, skin y lock-in decodificados en todos los planes.
6. Duplicados directos de snapshot/fanout descartados sin nuevo canal ni salida extra.
7. Retry exacto de B byte por byte y retry con packet sequence nueva con el plan correspondiente. Después de ambos, C sigue recibiendo PlayerId258 y PC26/PS28; no se consumió un ID adicional.
8. Caso de dos clientes sin selección con framing identidad: siete bunches propios y cinco por remoto.
9. Fanout mientras el receptor todavía tiene un plan propio fragmentado: se drenan primero todos sus bunches propios y sólo después los siete remotos.
10. Packetización real de cada salida: todos los datagramas quedaron por debajo de 1024 bytes; máximo del handler **763 bytes** y del caso sin selección **762 bytes**.

## 5. Pruebas reales de sockets

La misma sonda inició un servidor temporal con el binario final y argumentos `--mode unreal`, `LV_Agolith_P` y un loadout aislado. Tres sockets UDP independientes completaron el stateless Challenge/ACK real, Hello, Login y Join mediante Oodle sin compresión. No se usó el atajo `--direct-stateless`.

Se repitió el escenario de tres clientes, snapshot, llegada tardía, fanout bidireccional, retries, selección y contenido. El servidor principal —no una reimplementación de su bucle en la sonda— produjo todos los datagramas. Los tres peers conservaron cuentas, GUID, UniqueId, cookies, canales y PlayerId independientes.

Con `UniqueId` de 600 caracteres se observaron planes packetizados de, por ejemplo, `[561,711]`, `[561,763,711]` y `[561,763,763,711]` bytes. El máximo fue **763 bytes** en handler y sockets; ningún datagrama superó 1024. Después del drenaje sólo aparecieron keepalives vacíos, sin duplicados de actores.

Resultado de la ejecución final contra la build aislada entregada:

```text
handler peer56901 plan=635 exact=true bunches=7 retry=true
handler clients=3 snapshot=true late_join=true fanout=AB,AC,BC retries=true max_datagram=763
handler no_selection clients=2 own_bunches=7 remote_bunches=5 max_datagram=762
handler pending_priority own_before_remote=true max_datagram=763
socket clients=3 snapshot=true late_join=true fanout=AB,AC,BC retries=true max_datagram=763
ALL REMOTE ACTOR CHECKS PASSED handler_max=763 no_selection_max=762 priority_max=763 socket_max=763
```

## 6. Validación estándar

Ejecutado en `server`, sin dependencias ni descargas:

```text
cargo fmt --check
    PASS
cargo test --offline --target-dir target/agent-remote-actors-standard-test
    PASS: lib, main, patch_client y doc-tests; 0 tests permanentes
cargo build --offline --target-dir target/agent-remote-actors-standard-build
    PASS
```

La sonda final se recompiló contra `agent-remote-actors-standard-build` y volvió a pasar todos los casos anteriores.

## 7. Límites

- **No se implementó desconexión remota.** Expiración por inactividad, cierre de socket, reemplazo de cookie o nuevo Hello no envían close/destrucción de los PC/PS a las demás conexiones. Esos peers pueden conservar actores remotos obsoletos hasta que sus propias sesiones se reinicien.
- No se añadió serialización ni lógica nueva de `PlayerArray`, ni movimiento, bots, cierre de actores o posesión/spawn de Pawn. La semántica de cuenta/GUID y el spawn de Pawn quedan fuera de este incremento.
- Las pruebas validan handler, wire y sockets, no la aceptación por clientes Paragon reales. La réplica PC/PS sin trabajo adicional de actores/Pawn no demuestra visibilidad real; tampoco se ha demostrado con clientes del juego que este incremento sin cambios de `PlayerArray` baste para esa visibilidad. **No se afirma multijugador visual.**
- No se ejecutó UI ni Paragon, no se reiniciaron servicios activos y no se desplegó el binario. El servidor UDP temporal de loopback se terminó al finalizar la sonda.

## 8. Limpieza

La sonda temporal bajo `server/target`, sus ejecutables/PDB, loadouts, logs, capturas y todos los `target/agent-remote-actors-*` usados para comprobar y compilar fueron eliminados. No se añadieron tests permanentes, dependencias ni archivos de producción auxiliares.
