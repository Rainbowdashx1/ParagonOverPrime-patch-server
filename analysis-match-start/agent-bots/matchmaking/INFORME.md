# VS_AI: máquina de estados `mm_request -> mm_matched/mm_accept -> force_join`

## Resultado

La secuencia mínima compatible con la aceptación real del usuario es:

```text
C->S mm_request (sin pid)
C->S mm_request_extend_region (opcional para el estado mínimo, sin pid)
S->C mm_matched {..., wait_time:20, matchingType:3}
     [cliente: EMMSE_JustMatched / OnMatched_BP; se habilita aceptar/rechazar]
C->S mm_accept (sin pid; acción del usuario)
S->C mm_update {accepted,declined} (opcional, sólo progreso)
     [coordinador externo: MATCH_READY]
S->C force_join {ip,port,match_type:3}
     [travel al endpoint]
C->game server RPC SelectHero / SelectHeroSkin
```

`mm_matched` es la respuesta que habilita la fase de aceptación. `mm_update` no habilita inicio ni sustituye aceptación. El servidor debe recibir `mm_accept` en la generación de partida pendiente y dentro de su plazo antes de permitir `force_join`; además debe cumplirse la condición externa `MATCH_READY`.

El `force_join` inmediato actual es aceptado por el parser y puede viajar sin `mm_matched/mm_accept`, pero **salta la aceptación real**. No se encontró una dependencia directa del estado matchmaking en el RPC posterior de héroe; el draft depende de PlayerState y reglas del round. Por tanto, el problema de saltarse aceptación y el problema de disponibilidad del draft son distintos.

No se implementó producción, partida compartida, bots ni serialización nueva de RPC.

## 1. Artefactos entregados

- `secuencia-vs-ai.json`: mensajes mínimos, estados, camino feliz, ramas de salida y RPC posterior al travel.
- `message-schema.tsv`: campos, tipos, defaults y efectos.
- `transitions.tsv`: autómata listo para traducir a un handler con estado.
- `hero-rpc.tsv`: nombres exactos, flags, handles, parámetros y estado de PlayerState.
- `evidence-map.tsv`: direcciones, último callback comprobado y límites.
- `decompiled-*`, `ghidra-*.log`, `*-references.tsv`, descriptores: evidencia Ghidra readOnly.
- `probe-results.tsv`: validación offline de JSON/TSV y orden de transiciones.

## 2. Recepción y estructura de estado

El manejador central es `0x141507050`. La estructura reflejada `MatchMakingQueueInfo` explica los flags y contadores que escribe:

| Offset desde match data | Propiedad/efecto |
|---|---|
| `+0x28` | `IsSearchingMatch` |
| `+0x29` | `IsWaitingOthers` |
| `+0x2a` | `IsStarting` |
| `+0x2b` | `DonotCloseUI_WhenTimeout` |
| `+0x2c` | `TotalPlayers` |
| `+0x30` | `TotalSpectators` |
| `+0x34` | `AcceptedPlayers` |
| `+0x38` | `DeclinedPlayers` |
| `+0x3c` | `PlayersInQueue` |
| `+0x40` | `WaitingTimeSecond` |
| `+0x44` | `PlayersInSpectator` |
| `+0x60` | mapa |
| `+0x70` | `IsRankMatch` |
| `+0x78` | región |
| `+0x88` | `MatchingType` |

Los nombres reflejados están en `analysis-quick/game-strings.tsv:24986-25004`; las escrituras se comprueban en `141507050.c:3059-3077,3165-3168,3289-3292`.

El delegado usa los eventos descritos por `EMatchMakerServerEvent`:

- código 1: `EMMSE_JustMatched`;
- código 2: `EMMSE_NumAcceptedChanged`;
- código 3: `EMMSE_MatchMakerServerFull`;
- código 5: progreso de cola;
- código 7: `EMMSE_WaitingTimeOut`.

La correspondencia se apoya en los valores emitidos por cada rama y en `analysis-quick/game-strings.tsv:25064-25074`.

## 3. `mm_request` y extensión de región

El constructor `0x1414fb5c0` serializa:

- `is_rank:boolean`;
- `num_players:number`;
- `map:string`;
- `region:string`;
- `extend:boolean`;
- `matchingType:string` decimal;
- `language_code:string`;
- `sound_language_code:string`.

No genera `pid` ni registra callback. Para VS_AI, `0x1414ebb60` fuerza `is_rank=false` y tipo 3. Al final del request llama a `0x1414fb4e0`, que envía:

```json
{"Protocol":"mm_request_extend_region","extend":false}
```

El valor booleano debe ser el runtime; `false` es el candidato local actual.

### Push de extensión

El cliente reconoce:

```json
{"Protocol":"mm_is_extend_region","mm_is_extend_region":{"extend":false}}
```

`141507050.c:3677-3735` lee el objeto y `extend:boolean`. Actualiza preferencia/UI según el estado y party. No es necesario para abrir aceptación ni para el camino mínimo.

`0x141500c60` implementa el cambio local con cooldown leído de `Outgame_Matching_RegionChange_Time_Check`, timestamp `+0x2e8` y posible reenvío de `mm_request_extend_region`. El valor numérico configurado del cooldown no se cerró; último cuerpo comprobado: `0x141500c60-0x141500d9e`.

## 4. `mm_matched`: respuesta que habilita aceptación

Candidato operativo:

```json
{
  "Protocol":"mm_matched",
  "mm_matched":{
    "num_players":5,
    "wait_time":20,
    "num_spectators":0,
    "map":"LV_Agolith_P",
    "is_rank":false,
    "region":"Local",
    "matchingType":3
  }
}
```

Al procesarlo, `0x141507050`:

1. pone `IsSearchingMatch=false` e `IsWaitingOthers=true`;
2. reinicia aceptados/rechazados a cero;
3. guarda totales, mapa, región, rango, tipo y tiempo;
4. inicia el temporizador de espera de conexión mediante `0x1415035a0`;
5. emite el evento `JustMatched`, que llega al widget con `OnMatched_BP`, `AcceptMatchMakingQueue` y `DenyMatchMakingQueue`.

`Protocol` es una etiqueta lógica; esta rama se activa por presencia de la clave `mm_matched` y espera un objeto.

### Campos y defaults

- `num_players:number`: getter ausente devuelve 0; incluirlo para una UI útil.
- `wait_time:number`: si falta, el cliente usa **20**.
- `num_spectators:number`: opcional, default 0.
- `map:string`: opcional, default vacío.
- `is_rank:boolean`: opcional, default false.
- `region:string`: opcional, default vacío.
- `matchingType:number`: opcional, default 0; usar 3.
- `is_spectator`: marcador por presencia; el valor no se lee. Omitir para un jugador VS_AI normal.

No hay `ip` ni `port` en esta rama. `mm_matched` no puede producir endpoint travel por sí solo.

## 5. Aceptación y rechazo reales

### Aceptar

`AcceptMatchMakingQueue` termina en el cuerpo nativo `0x141a04910-0x141a04949`:

```text
cierra animaciones de dos vistas
obtiene manager de sesión
construye Protocol=mm_accept
envío simple 0x141a71cf0
```

El mensaje completo es:

```json
{"Protocol":"mm_accept"}
```

No contiene `pid`, match ID ni héroe. El handler no llama a `force_join`, loading ni travel. La correlación debe hacerla el servidor mediante conexión + generación pendiente.

### Rechazar

`DenyMatchMakingQueue` termina en `0x141a083a0-0x141a084b9`; cierra animaciones y emite:

```json
{"Protocol":"mm_decline"}
```

Tampoco tiene `pid` ni callback. El último callback comprobado es este handler. La notificación original que el servidor enviaba después para cerrar toda la partida/fanout no quedó determinada. `mm_timeout` es un candidato de limpieza local, no un ACK de rechazo recuperado.

### Regla de integración

- No generar `mm_accept` desde el servidor.
- Aceptarlo sólo en `WAIT_ACCEPT`, para la misma conexión y generación, antes del deadline.
- Ignorar aceptaciones tardías o duplicadas.
- No usar `mm_update.accepted` como sustituto: es un push del servidor, no una acción del cliente.

## 6. Progreso `mm_update` y cola

Después de una aceptación real, el servidor puede informar:

```json
{"Protocol":"mm_update","mm_update":{"accepted":1,"declined":0}}
```

`accepted:number` se almacena en `AcceptedPlayers`; `declined:number` es opcional/default 0 y actualiza `DeclinedPlayers`. Se emite `NumAcceptedChanged`. No hay travel en esta rama.

El valor `1` del candidato representa una aceptación contabilizada, no que la partida de cinco jugadores esté completa. `MATCH_READY` debe venir del coordinador; no se infiere `accepted==num_players` sin roster/fanout.

Progreso opcional durante búsqueda:

```json
{"Protocol":"mm_num_in_queue","mm_num_in_queue":{"num":0,"num_spectator":0}}
```

Actualiza `PlayersInQueue` y `PlayersInSpectator`. No cambia la necesidad de aceptación.

## 7. Cancelación y timeouts

### Cancelar

`0x1414ec180` y `0x1414e8c40` emiten:

```json
{"Protocol":"mm_remove"}
```

Sin campos propios ni `pid`. El handler de integración debe invalidar la generación pendiente y no enviar `force_join`. No se encontró un ACK homónimo requerido.

Existen notificaciones adicionales `mm_canceled_by`, `mm_declined_by` y `mm_refused_by` para mensajes/flujo de party; no son necesarias para el candidato mínimo de una conexión y su composición original queda fuera.

### Timeout de aceptación

El valor nativo disponible es `mm_matched.wait_time`, default 20 y propiedad `WaitingTimeSecond`. La integración debe armar el deadline al enviar `mm_matched`:

```text
deadline = tiempo_de_envio + wait_time
si expira en WAIT_ACCEPT:
    invalidar generación
    enviar mm_timeout
    ignorar accept posterior
```

Candidato:

```json
{"Protocol":"mm_timeout","mm_timeout":true}
```

`141507050.c:2694-2740` comprueba presencia, llama a `0x1414d6170`, emite `WaitingTimeOut` y muestra `SYS.Common_Matching_Cancel`. El tipo original del valor del marcador no se recuperó; `true` es una elección de implementación.

El cuerpo Blueprint que dibuja la cuenta atrás (`OnMatched_BP`, `InWaitingTime`) no se decompiló. El último callback nativo cerrado es el delegado `JustMatched` en `141507050.c:3076-3077`; el almacenamiento/default del tiempo y la rama de timeout sí están cerrados.

### Temporizador de espera de endpoint

`0x1415035a0` programa `0x1414d3e70 -> 0x141503040`; cada tick incrementa `+0x2dc` y actualiza `UI.Connection_Check_Waiting`. Este temporizador no es el deadline de aceptación. La fuente del rate en `+0x2d8` no se determinó; últimos cuerpos comprobados: `0x1415035a0`, `0x1414d3e70`, `0x141503040`.

`mm_server_full` es otra rama por presencia que limpia el estado y emite `MatchMakerServerFull`; se incluye como candidato de error opcional.

## 8. `force_join` inmediato frente a secuencia válida

Cuando `0x141507050` ve la clave raíz `force_join`, llama a `0x1414d6170`: cierra el popup, limpia searching/waiting/starting y marca no-cierre por timeout. Después el manejador general de lobby compone endpoint y viaja.

`0x14155c1b0` no comprueba `IsWaitingOthers`, `mm_matched` ni la recepción de `mm_accept`. Por eso el force_join inmediato actual funciona como sonda de transporte y, al mismo tiempo, elude la aceptación.

Para integrar la secuencia válida hay una precondición obligatoria:

```text
el handler con estado debe interceptar mm_request antes de
responses-auto-join/mm_request.json
```

Si la plantilla actual responde primero, envía `custom_ls_gameStart_Not/force_join` y el autómata nunca permanece en `WAIT_ACCEPT`.

El candidato post-aceptación no necesita marcador custom:

```json
{"force_join":{"ip":"GAME_SERVER_IP","port":7777,"match_type":3}}
```

## 9. Héroe humano y lock-in después del travel

La selección humana no usa otro JSON frontal. Usa RPC fiables `NetServer` de `AOP_PlayerController`:

| RPC | Handle | Parámetros | Flags |
|---|---:|---|---|
| `SelectHero` | 157 | `HeroID:FName`, `IsLockIn:bool` | `0x220cc0`, incluye NetServer/NetReliable |
| `SelectHeroSkin` | 158 | `HeroSkinID:FName` | `0x220cc0` |

La tabla `pc-native-static-functions.tsv:130-131` da tamaños de parámetros `0xc` y `0x8`. Los nuevos thunks `0x141aeac70` y `0x141aead40` deserializan exactamente esos tipos. Los descriptores leídos confirman:

```text
0x144cc70c0 -> 0x144c1eea8 HeroID
0x144cc7140 -> 0x144cc71b8 IsLockIn
0x144cc71c8 -> 0x144c1cd58 HeroSkinID
```

Ejemplo lógico con IDs instalados:

```text
SelectHero(HeroID="1002", IsLockIn=false)  // preview
SelectHero(HeroID="1002", IsLockIn=true)   // lock-in
SelectHeroSkin(HeroSkinID="1002001")       // skin explícita opcional
```

`SelectHero` llama al virtual `PC+0x1100 -> 0x141771fe0`. El handler exige héroe no cero, PlayerState válido, no espectador, no lock-in previo y reglas del round/draft. Después escribe:

- `PS+0x5cc SelectedHeroID`;
- `PS+0x5dc bIsHeroLockIn`;
- si lock-in=true, calcula una skin default en `PS+0x5d4`.

`SelectHeroSkin` usa `PC+0x10f8 -> 0x141771f30` y escribe la skin explícita. Enviarla después de lock-in evita que el cálculo de default sobrescriba la elección; el orden también aparece en la cadena nativa tutorial `0x141ae14d0 -> 0x141ae1520`.

Finalmente, `0x14176a600` exige `bIsHeroLockIn` y skin válida para spawn no espectador. Sin ellos emite `SYS.HeroNotChoosedOrSpawned` y no crea el héroe.

Por tanto:

- force_join inmediato no impide por sí mismo el RPC si el servidor ya tiene draft/PS válidos;
- puede llegar demasiado pronto y hacer que esas guardas ignoren selección;
- viajar sin posterior `SelectHero(...,true)` impide spawn humano;
- el frontal no puede resolver esto añadiendo `hero_id` a `mm_matched` o `force_join`.

No se generaron bits de wire RPC ni una implementación de game server.

## 10. Secuencia lista para integración

La versión ejecutable como especificación está en `secuencia-vs-ai.json` y `transitions.tsv`. Resumen de estados:

```text
IDLE
  --valid mm_request--> SEARCHING
  --local match found / send mm_matched--> WAIT_ACCEPT
  --real mm_accept before deadline--> ACCEPTED
  --MATCH_READY + accepted_current_connection / send force_join--> TRAVEL_SENT

WAIT_ACCEPT --mm_decline--> CLOSED
WAIT_ACCEPT --deadline / send mm_timeout--> CLOSED
SEARCHING|WAIT_ACCEPT|ACCEPTED --mm_remove--> IDLE
WAIT_ACCEPT --late mm_accept--> CLOSED (sin reinicio)
```

Requisitos del handler futuro:

1. estado por `connection_id` y generación monotónica;
2. validación de `matchingType="3"`, mapa y request actual;
3. deadline basado en `wait_time`;
4. recepción real de `mm_accept`, sin PID, correlacionada por estado;
5. `MATCH_READY` externo, sin política inventada de bots/shared match;
6. `force_join` sólo con ambas condiciones;
7. cancel/rechazo/timeout invalidan la generación;
8. interceptación antes de la plantilla auto-join actual.

## 11. Verificación y límites

Ghidra se ejecutó con `-noanalysis -readOnly`. Los `summary.tsv` nuevos tienen estado `ok` y los logs de decompilación terminan con `Discarding changes`. Quick estuvo bloqueado en una llamada; se conservó el log y se repitió esa pasada en Parallel correctamente.

La sonda Rust std se compiló desde `server/target` y usó únicamente `json.rs` del servidor más `std`. Validó:

- tipos/default de `mm_matched` y ausencia de endpoint;
- `mm_accept` sin PID y `mm_update` como progreso;
- `force_join.port` number y tipo 3;
- orden `matched < real_accept < MATCH_READY < force_join`;
- `HeroID/FName`, `IsLockIn/bool`, `HeroSkinID/FName`;
- formas de los cuatro TSV.

Resultado: 6/6 líneas `pass` en `probe-results.tsv`. El ejecutable, PDB y fuente temporal se retiraron de `server/target`.

No se modificó producción, el informe principal ni el informe previo `agent-bots/INFORME.md`. No se lanzó UI ni se descargó contenido.

Límites concretos restantes:

1. cuerpo Blueprint del countdown después de `OnMatched_BP`; último callback nativo: delegado `JustMatched` en `0x141507050`;
2. respuesta/fanout original tras `mm_decline`; último callback: `0x141a083a0`;
3. rate `+0x2d8` del toast de espera y cooldown numérico de extensión; últimos cuerpos: `0x1415035a0/0x141503040` y `0x141500c60`;
4. política `MATCH_READY` de múltiples humanos/bots; deliberadamente no implementada;
5. disponibilidad del draft y wire RPC en el game server local; últimos handlers comprobados: `0x141771fe0`, `0x141771f30` y gate `0x14176a600`.
