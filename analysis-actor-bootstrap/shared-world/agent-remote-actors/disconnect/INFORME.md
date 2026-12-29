# Ciclo de vida de actores remotos: desconexión y cierre PC/PS

## Resultado

Se implementó la baja de PC/PS remotos para las cuatro salidas del servidor:

- expiración por inactividad;
- reemplazo de cookie stateless;
- reset por un nuevo Hello normal;
- desconexión explícita mediante close fiable de Control.

Cada baja genera dos `ActorChannel` close fiables, con `closeReason=0` y payload vacío, en orden **PS → PC**. La recepción del close del PS lleva al ciclo de vida que ejecuta `EndPlay → GameState.RemovePlayerState`; el close del PC elimina también el controller remoto. No se añadió tráfico de `PlayerArray` a GameState.

Las bajas se deduplican por la generación exacta `PlayerId + controller NetGUID + player_state NetGUID`. Los canales y NetGUID de una generación cerrada no se reutilizan en esa conexión/plan. Una limpieza antigua no encuentra ni cierra una generación posterior de la misma cuenta.

## 1. Evidencia Ghidra del close

Todos los análisis nuevos citados usaron `analyzeHeadless -noanalysis -readOnly` sobre `OverprimeQuick` y `OverprimeParallel`. Las funciones creadas temporalmente desde `.pdata` se descartaron al cerrar. Los archivos quedan bajo este directorio.

### 1.1 Constructor y flags

`FOutBunch` en `0x14356e6c0` recibe `channel` y un tercer argumento `close`:

```c
*(byte *)(bunch + 0xf6) = 0;                 // CloseReason default
*(byte *)(bunch + 0xf4) = (close & 1) << 2; // bClose
```

El emisor específico de ActorChannel comienza en `0x143578d50`. El desensamblado completo `actor-close-full.instructions.tsv` demuestra:

```text
0x143578d70  MOVZX R12D,DL                 conserva CloseReason
0x143578e0b  MOV R8B,1                     FOutBunch(..., close=1)
0x143578e16  CALL 0x14356e6c0
0x143578e32  OR bunch.flags,0x10            reliable=1
0x143578e40  MOV bunch.CloseReason,R12B     copia la razón
0x143578e48  CALL Channel+0x2c8             SendBunch
```

El funclet aislado `0x143578d5d` no mostraba las dos escrituras anteriores; por eso se usó la entrada completa y no se concluyó que el close fuese no fiable.

`0x143756670` serializa:

```text
openOrClosePresent = 1
open               = 0
close              = 1
closeReason        = SerializeInt(reason, 0xf)
dormant            = 0
reliable           = 1
channelIndex       = packed(channel)
hasExports         = 0
hasMustBeMapped    = 0
partial            = 0
ChSequence         = SerializeInt(next_channel_sequence, 0x400)
ChType             = Actor
payloadBitLength   = 0
```

Al ser fiable, `SendBunch`/`0x14358f280` incrementa y asigna el `OutReliable` del canal. No comparte un contador global con otros canales. El close no contiene ActorNetGUID ni exports: el ActorChannel ya identifica al actor.

Con FName Actor literal y payload vacío, el bunch mide **156 bits**. Los cinco vectores independientes generados por `scripts/ExportActorCloseVectors.java` están en `actor-close-vectors.tsv`. Ejemplos:

```text
PC5, Destroyed(0), seq2: 0515200003000080a031ba373900000000000000
PS6, Destroyed(0), seq2: 0519200003000080a031ba373900000000000000
PS6, Destroyed(0), seq4: 0519400003000080a031ba373900000000000000
PS6, Dormancy(1),  seq2: 0d19200003000080a031ba373900000000000000
```

Rust reprodujo los cinco vectores byte por byte y por longitud, y rechazó razón 15.

### 1.2 Razón de destrucción y orden PS → PC

La limpieza nativa de conexión `0x143741ae0` recorre la lista de canales abiertos desde el último hasta el primero y llama:

```c
Close(channel, 1, 0);
```

La razón 0 es la usada en esta limpieza general; la ruta de dormancia `0x1438e4ae0` pasa explícitamente razón 1, y la ruta `0x1435b1b7b` pasa razón 2. Para desconexión se usa exclusivamente **0 (destrucción)**, no dormancia, descarga de nivel, relevancy ni tear-off.

La lista en `Connection+0x70` es la lista de canales abiertos: `0x1435786b0` también elimina el canal de esa lista durante su cierre. Como el plan abre PC antes que PS, el recorrido inverso cierra **PS antes que PC**. Se cierran ambos canales porque ambos actores permanecen abiertos en la conexión; cerrar sólo PC no ejecuta el `EndPlay` del PS.

### 1.3 Recepción y destrucción

`0x14358b030` despacha primero el bunch mediante `Channel+0x290`. Si `close=1`, propaga `CloseReason` y entra en `0x143579300`; éste llama al virtual de cierre `Channel+0x2f0`. La implementación de ActorChannel `0x1435782f0` contiene la limpieza/destrucción del actor y del canal, distinguiendo dormancia del resto de razones.

No se inventó un update de propiedades para simular destrucción: se utiliza el close nativo del propio ActorChannel.

## 2. Baja de PlayerArray e inactividad

La investigación `shared-world/agent-player-array/RESULTADO.md` y sus decompilaciones Ghidra cierran este comportamiento:

- `APlayerState::BeginPlay`, `0x1438ae540`, llama `GameState+0x688` y ejecuta `AddUnique` si el PS no está inactivo.
- `APlayerState::EndPlay`, `0x14389e570`, llama `GameState+0x690` antes del resto de su limpieza.
- `RemovePlayerState`, `0x14362eb10`, busca el puntero, compacta el TArray con `memmove` y decrementa `ArrayNum`.
- El callback de inactividad `0x1438ae340` ejecuta Remove seguido de Add. Mientras `bIsInactive` está activo, el Add queda suprimido; al volver a activo, `AddUnique` añade el PS al final, no en su posición anterior.

Por tanto, la baja remota correcta es el cierre/destrucción del PS. No existe un comando RepLayout de `PlayerArray`, no se envía una lista corregida por canal 2 y no se fabricó una actualización vacía de GameState.

Ejemplos lógicos verificados:

```text
[6,24,28] --PS24 EndPlay--> [6,28]
[6,28]    --PS32 BeginPlay-> [6,28,32]
[6,28,32] --PS28 EndPlay--> [6,32]

[32,6,28] --PS28 EndPlay--> [32,6]
```

## 3. Integración Rust

### 3.1 Codec

`server/src/unreal.rs` añade `encode_unmapped_reliable_actor_close_bunch_on_channel`. El writer Actor existente se parametrizó internamente con `open`, `close` y `closeReason`; opens y updates anteriores pasan por los mismos bits que antes.

El codec valida canal 1..1023, secuencia de diez bits, razón menor que `0xf`, límites de paquete y payload. Para desconexión se invoca con razón 0 y payload de cero bits.

### 3.2 Estado y secuencias

`RemoteActor` conserva `active`. Al retirar un jugador:

1. se localiza una entrada activa con igual `PlayerId` y ambos NetGUID;
2. se codifican los closes antes de mutar el estado;
3. se marca `active=false`;
4. se encolan PS close y PC close.

Las entradas cerradas permanecen en `remote_actors`, de modo que `remote_actors.len()` sigue reservando su par de canales. Un retry de la misma baja devuelve `false`. El mismo `PlayerId` con otros NetGUID tampoco coincide, y una nueva generación recibe nuevos canales.

Sea `O = (initial_out_sequence(cookie)+1) & 0x3ff`, la secuencia del open en ambos canales:

```text
PS close con selección:    (O+3)&0x3ff  // open, héroe, skin, close
PS close sin selección:    (O+1)&0x3ff  // open, close
PC close:                  (O+1)&0x3ff  // open, close
```

La nueva cola `pending_remote_close_bunches` se drena con esta prioridad:

```text
plan propio pendiente
→ aperturas remotas pendientes
→ cierres remotos pendientes
→ Had pendiente / keepalive
```

Si la baja llega antes de crear el plan inicial del receptor, no se envía un close de un actor nunca abierto: el remoto queda inactivo y se omite del plan.

### 3.3 Had compartido

Los Had nuevos construyen `PreviousPlayerInfos` sólo con remotos activos más el propio, ordenados por `PlayerId`, y esperan a que la cola de closes se haya drenado.

No se invalida ni reescribe `HadServerRevisionCheckState.bunch` ya cacheado. Las pruebas comprobaron ambos comportamientos:

```text
Had nuevo inicial de A: [6,24,28]
Had cacheado de A tras bajas/reingresos: [6,24,28]
Had nuevo de B2: [6,28,32]  // no contiene PS24 obsoleto
```

### 3.4 Eventos en main

`remove_game_connection` concentra remoción del `HashMap` y liberación de cuenta. `fanout_remote_player_exit` distribuye la baja a las demás conexiones.

- **Expiry:** se sustituyó `retain` por una lista de peers expirados; cada remoción se sigue de fanout antes del tick de los receptores.
- **Cookie replacement:** la sesión anterior se retira y su generación se cierra antes de instalar la nueva cookie.
- **Hello reset:** se conserva el snapshot anterior al handler; si la transición fue `joined -> !joined`, se cierra esa generación sin eliminar la nueva sesión Challenge.
- **Close explícito:** `GameConnection` reconoce Control fiable `close=1` después de Welcome; `main` retira la sesión y hace fanout. La respuesta ACK existente se conserva.

Una pérdida silenciosa de socket sigue cubierta por expiry; un close Control permite la baja inmediata.

## 4. Pruebas de handler

La sonda temporal usó los handlers y codecs reales, sin reimplementar el bucle de producción.

### Regresiones

- Los cinco vectores Ghidra de close coincidieron exactamente: 156 bits.
- El plan real `peer56901`, sin selección ni remotos, siguió midiendo **635 bytes** y coincidió byte por byte con el vector corregido.
- El close Control real archivado de `peer56901` activó `disconnect_requested`.

### Dos/tres clientes y generaciones

Se abrieron A256/PC4/PS6, B257/PC22/PS24 y C258/PC26/PS28, con réplica completa y Had compartido.

1. Baja de B en A y C: closes PS→PC, razón 0, secuencias exactas, sin exports ni payload.
2. Retry de la baja de B: cero bunches adicionales.
3. Hello reset de B y nueva generación B2 de la misma cuenta: PlayerId259, PC30/PS32.
4. B2 usa canales 9/10 en A y C; los canales antiguos no se reutilizaron.
5. Cleanup viejo de B después de abrir B2: `false`, sin close ni alteración de B2.
6. El plan de B2 contiene A y C, pero no su generación anterior B.
7. Had nuevo de B2 `[6,28,32]`; Had cacheado de A permanece `[6,24,28]`.
8. Expiry de C: baja bidireccional en A y B2; retry sin duplicados.
9. PlayerArray lógico: AddUnique sin duplicados, bajas y realta al final; estados finales A `[6,32]` y B2 `[32,6]`.
10. Ausencia de actores obsoletos en ticks posteriores; todos los datagramas ≤1024, máximo **1023 bytes**.

## 5. Pruebas reales de sockets

Se inició el binario final temporal con `--mode unreal`, stateless Challenge/ACK completo y Oodle sin compresión. Tres sockets independientes realizaron esta secuencia:

```text
A=256, B=257, C=258
B --cookie replacement--> B2=259, PC30/PS32
C --Hello reset---------> C2=260, PC34/PS36
B2 --Control close------> desconexión explícita
A  --30 s sin entrantes--> expiry; C2 se mantuvo activo con ACKs
```

Verificaciones wire:

- cookie de B: cierre de B en A/C, apertura B2 en canales 9/10;
- reset de C: cierre de C en A/B2, apertura C2 en canales 11/12 para A y 9/10 para B2;
- close explícito de B2: cierre en A canal 9/10 y C2 canal 7/8;
- expiry de A: C2 recibió PS6→PC4 en sus canales remotos 6/5;
- cada close fue PS→PC, fiable, razón 0 y con la secuencia siguiente del canal;
- no aparecieron aperturas antiguas en los nuevos planes ni actores duplicados tras drenar;
- los logs contienen fanout `reason=cookie_replacement`, `hello_reset`, `explicit_disconnect` y `expiry`;
- máximo wire **1023 bytes**, ningún datagrama por encima de 1024.

Resultado final contra `agent-remote-disconnect-standard-build`:

```text
codec close_vectors=5 exact=true bits=156
handler peer56901 plan=635 exact=true explicit_close=true
handler clients=3 close=B,C reset=B2 had_shared=true stale_cleanup=false channels=B2:9/10 player_array=A[6,32],B2[32,6]
socket clients=3 cookie=B2 reset=C2 explicit=B2 expiry=A all_closes=true max_datagram=1023
ALL DISCONNECT CHECKS PASSED handler_max=1023 socket_max=1023
```

## 6. Validación estándar

```text
cargo fmt --check
    PASS
cargo test --offline --target-dir target/agent-remote-disconnect-standard-test
    PASS: lib, main, patch_client y doc-tests; 0 tests permanentes
cargo build --offline --target-dir target/agent-remote-disconnect-standard-build
    PASS
```

## 7. Alcance y limpieza

No se editó Pawn, movimiento, UI ni otros directorios de investigación. No se añadieron dependencias, descargas ni tests permanentes, y no se reiniciaron servicios activos. El servidor UDP temporal se terminó al concluir la sonda.

Las pruebas validan protocolo, estado del servidor y el modelo lógico de `PlayerArray`; no ejecutaron un cliente Paragon ni inspeccionaron su memoria. La aceptación visual del close en el juego real queda fuera de esta verificación.

Después de la validación se eliminaron la sonda, sus ejecutables/PDB, capturas, loadouts, logs, proyectos Ghidra temporales y todos los targets `agent-remote-disconnect-*`. Los archivos conservados en este directorio son evidencia y documentación estática.
