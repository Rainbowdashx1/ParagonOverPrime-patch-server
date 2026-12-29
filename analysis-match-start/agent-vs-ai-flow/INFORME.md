# VS_AI: habilitación, petición simulada y arranque posterior

## Resultado

1. **La captura real todavía se detiene antes de `mm_request`.** El lobby entrega los cinco datos que exige el selector nativo para `LV_Agolith_P`/VS_AI: `key`, `match_type`, `numplayers`, `use` y `lock`. También entrega región, inventario/héroe y los ACK correlacionados observados. Con el contrato nativo recuperado, no falta ningún campo del gate de mapas.
2. **Eso no demuestra que el guard visual UMG esté satisfecho.** En `captures/front/1798397762461-0-127.0.0.1_49255-packets.jsonl` no hay `mm_request`, `mm_matched`, `mm_accept` ni `force_join`. Por tanto, la habilitación visual sigue teniendo una causa anterior al intercambio de matchmaking; el guard UMG pertenece al otro agente.
3. **La negociación posterior sí funciona en el binario frontal desplegado.** Una sonda temporal envió el request VS_AI derivado por TCP cifrado y luego un `mm_accept` por wire. El servidor produjo exactamente `mm_matched(wait_time=20, matchingType=3)`, esperó la aceptación, persistió una directiva temporal para el GUID real y devolvió `force_join(127.0.0.1:7777, match_type=3)`. No fue necesario `mm_update`, `mm_is_extend_region` ni un ACK homónimo de `mm_request`/`mm_accept`.
4. **El problema siguiente está en la configuración UDP activa.** El proceso `unreal` no tiene `--round-teams-file`, `--spawn-random-seed` ni `--spawn-selection-rule`. Sin equipos no crea `RoundMatch`; si sólo se añaden equipos, el fallo de spawn se desplaza a la falta de semilla/regla tras `JoinBattle`.
5. Se entrega una **configuración candidata de un humano y cero bots**, validada en un proceso UDP aislado. No se activó en producción, no se añadieron bots y no se modificó ningún archivo de estado activo.

## 1. Alcance y fuentes

Se revisaron:

- `analysis-match-start/agent-bots/INFORME.md` y `agent-bots/matchmaking/INFORME.md`;
- `server/src/rooms.rs`, `overprime.rs`, `round_runtime.rs`, `round_teams.rs`, `round_match.rs`, `round_handler.rs`, `battle_runtime.rs` y `main.rs`;
- `server/responses-auto-join/lobby_request.json` y las demás plantillas activas;
- la captura frontal indicada y los argumentos de los procesos activos;
- la evidencia Ghidra readOnly ya recuperada en los informes anteriores.

La ruta sugerida `server/responses-auto-join/lobby_response.json` no existe. El archivo realmente cargado para `lobby_request` es **`server/responses-auto-join/lobby_request.json`**, porque `load_template_responses` construye `DIRECTORIO/PROTOCOLO.json` (`server/src/overprime.rs:450-470`). No se cambió esa plantilla.

No hicieron falta campos binarios nuevos ni una nueva pasada Ghidra. Las sondas no lanzaron ni controlaron Paragon/UI. Un proceso del cliente ya estaba conectado al frontal activo y continuó generando heartbeats durante el análisis.

## 2. Qué entrega actualmente el frontal

### 2.1 Captura real

`captures/front/1798397762461-0-127.0.0.1_49255-packets.jsonl` contiene:

- línea 1: `enter_server` con GUID `E8DFB0A34B4447428B6D8FF59B4F9147`;
- líneas 4-5: inventario con `ack=1494680704`, `s_result=true`, `hero_id=1002` y `equip_info="[1002001]"`;
- líneas 6-7: lobby con una entrada VS_AI seleccionable;
- líneas 14-18: dos `user_region_setting_request` con `pid` y sus ACK `s_result=true`, región `Local`;
- líneas 19-20: `checkpoint_set_ack` correlacionado, `error_code=0`;
- líneas 25-26: `profile_userrecord(pid=1862166272)` y `profile_recentmatch(pid=2008801536)` sin respuesta posterior;
- ninguna petición de matchmaking.

La matriz completa está en `captura-acks.tsv`. Los dos ACK de perfil ausentes son hechos de la captura, pero no hay evidencia que los conecte con el gate VS_AI; no se proponen respuestas inventadas para ellos.

La captura original era un archivo vivo: durante el análisis, el frontal activo añadió únicamente mensajes `heartbeat` a partir de la línea 39. Para fijar la evidencia se conservó `captura-analizada.jsonl`, copia byte a byte de las 38 líneas leídas al inicio, con SHA256 `a8fb244bfaa1c10f6a597c50eef5e9e7c0d636bfe64a0e2835a7e360d17404ad`. El hash `0750f7af8c08d9749ea65062051585041d56045eb12b0af164289c744127a203` se había calculado más tarde y la validación demostró que identifica el prefijo de 47 líneas: las 38 originales más nueve heartbeats. Las conclusiones y números de línea se refieren al snapshot de 38 líneas.

`custom_ls_info result=1` indica que no hay sala custom. La ruta VS_AI reconstruida usa `mm_request`, por lo que ese resultado no es un error de inicio VS_AI.

### 2.2 Gate nativo de mapas: completo

La entrada real es:

```json
{
  "key": "LV_Agolith_P",
  "use": true,
  "lock": false,
  "numplayers": [5],
  "match_type": 3
}
```

La cadena probada en los trabajos previos es:

- `141507050.c:2484-2644`: parsea esos cinco campos;
- `1414e0510.c`: busca `key` y `match_type`;
- `1414dbac0.c`: exige `use=true`, `lock=false` y que `numplayers` contenga el tamaño;
- `1414fb5c0.c:45-46`: si el lookup devuelve cero, omite todo el envío.

La captura actual satisface todas esas condiciones para mapa `LV_Agolith_P`, tamaño 5 y tipo 3. `matchmaking_setting.type={normal:true,rank:false}`, `region_realms` y `region_ips.Local` también están presentes.

**Conclusión de habilitación:** a nivel de datos de red consumidos por el constructor nativo, el frontal ya entrega lo necesario. Como el cliente real aún no emite `mm_request`, añadir otra copia de esos campos o un ACK de matchmaking posterior no explica ni resuelve el botón deshabilitado.

## 3. Contrato de petición, aceptación y respuesta

### 3.1 Request simulado

Se usó la forma serializada por `0x1414fb5c0`:

```json
{
  "Protocol": "mm_request",
  "is_rank": false,
  "num_players": 5,
  "map": "LV_Agolith_P",
  "region": "Local",
  "extend": false,
  "matchingType": "3",
  "language_code": "es-419",
  "sound_language_code": "es-419"
}
```

Tipos importantes:

- `matchingType` es **string** decimal en el request;
- `num_players` es number;
- `is_rank` y `extend` son boolean;
- no hay `pid`, héroe, equipos, readiness ni bots;
- el constructor usa envío simple sin callback ACK y después envía `mm_request_extend_region`.

`language_code=es-419` coincide con el idioma observado al entrar. El valor de `sound_language_code` en un `mm_request` real no fue capturado; `es-419` es el valor de la sonda. El handler actual sólo exige que ambos idiomas sean strings (`server/src/rooms.rs:603-610`), por lo que la prueba no cierra el valor runtime original de sonido.

### 3.2 Secuencia verificada por red

Vista lógica del camino feliz:

```text
C->S mm_request                         sin pid
C->S mm_request_extend_region           sin pid, enviado inmediatamente
S->C mm_matched                         wait_time=20, matchingType=3
C->S mm_accept                          sin pid, enviado por la sonda
S->C custom_ls_gameStart_Not            UseDediServer=true
     force_join {ip,port,match_type:3}
```

`mm_matched` entregado:

```json
{
  "Protocol": "mm_matched",
  "mm_matched": {
    "num_players": 5,
    "wait_time": 20,
    "num_spectators": 0,
    "map": "LV_Agolith_P",
    "is_rank": false,
    "region": "Local",
    "matchingType": 3
  }
}
```

Aquí `matchingType` es **number**, como exige el parser de `mm_matched`. No incluye `ip`, `port` ni `is_spectator`.

`mm_accept` no tiene un ACK propio. El resultado observable tras correlacionarlo con la generación pendiente es la notificación de inicio:

```json
{
  "Protocol": "custom_ls_gameStart_Not",
  "custom_ls_gameStart_Not": true,
  "UseDediServer": true,
  "force_join": {
    "ip": "127.0.0.1",
    "port": 7777,
    "match_type": 3
  }
}
```

`analysis-match-start/INFORME.md:142-156` demuestra que `ip`/`port` llegan a `ClientTravelInternal`; `match_type` usa default 0 si se omite, por lo que conservar 3 es necesario para esta ruta.

### 3.3 Mensajes que no hacen falta en este camino

- `mm_request_extend_region`: silencioso; no requiere ACK.
- `mm_is_extend_region`: actualización opcional de preferencia/UI.
- `mm_update`: progreso de aceptados/rechazados; no sustituye `mm_accept` ni `force_join`.
- `mm_num_in_queue`: progreso de cola, opcional.
- `hero_id`, `Team1List`, `Team2List`, `IsReady` o `BotHeroId`: no pertenecen a `mm_request`, `mm_matched` ni `mm_accept`.

El informe previo describe un `MATCH_READY` externo para una integración multiparty original. La implementación local actual no tiene ese coordinador separado: `rooms.rs:632-645` trata un `mm_accept` vigente de la conexión como condición suficiente y envía `force_join` inmediatamente. La sonda verifica esa política local, no el fanout ni la política original de una partida con varios participantes.

## 4. Sonda cifrada sobre el ejecutable desplegado

Se ejecutó `server/target/debug/overprime-local-server.exe` con:

- puerto TCP temporal, sin tocar 19000/19001;
- `responses-auto-join` en lectura;
- captura y `matches.json` bajo `server/target/agent-vs-ai-flow-probe/runtime`;
- `--game-endpoint 127.0.0.1:7777` y `--skip-tutorial`.

El cliente temporal usó los mismos `encode_session_frame`, `decode_session_frame`, claves y delimitador del servidor. Se comprobó:

1. welcome y login de entrada;
2. lobby con todos los campos VS_AI y `tutorial_state=4`;
3. ausencia de directiva y de `force_join` antes de aceptar;
4. un único `mm_matched` tras request/extensión;
5. silencio de extensión;
6. directiva temporal correcta tras `mm_accept`:

```json
{"directives":[{"machine_id":"E8DFB0A34B4447428B6D8FF59B4F9147","map":"LV_Agolith_P","match_type":3}],"version":1}
```

7. `force_join=127.0.0.1:7777`, `match_type=3`;
8. ausencia de `mm_update` u otra respuesta posterior;
9. un segundo `mm_accept` silencioso porque la generación pendiente ya fue consumida;
10. los logs del cliente y servidor contienen los mismos mensajes lógicos. En la vista cliente, el envío inmediato de extensión se registra antes de leer `mm_matched`; en la vista servidor, `mm_matched` se registra antes de leer extensión. Se conservaron ambas vistas.

Resultado final: **8/8 checks `pass`** en `sonda-resultados.tsv`. Ejecutable sondado: SHA256 `cbbc7342749c333fbf8280fa713e5e82ee8cc8ef96cc77958e27e0b265354c53`.

Esto prueba framing, cifrado, dispatcher, estado de matchmaking, persistencia temporal y respuesta del binario actual. El `mm_accept` fue generado por la sonda con la forma real de wire; no hubo click humano ni aceptación visual.

## 5. Qué ocurre después del `force_join` con los servicios actuales

El proceso activo es:

```text
overprime-local-server.exe --mode unreal --bind 127.0.0.1:7777 --game-map LV_Agolith_P --hero-loadout-file ./state/front-19001/heroes.json --match-directive-file ./state/front-19001/matches.json --capture-dir ../captures/game-udp
```

El frontal 19001 ya comparte `./state/front-19001/matches.json` con ese proceso. Durante este análisis el archivo activo no existía, coherente con la ausencia de una aceptación real. Un `mm_accept` real válido lo creará mediante `persist_connection_match_directive`; no hay que escribirlo manualmente.

### 5.1 Sin `round-teams-file`

- `main.rs:524-583` aplica la directiva después de Login/InstallGUID.
- `round_runtime.rs:9-12` reconoce VS_AI sólo con `match_type=3`.
- `main.rs:239-259` crea `RoundMatch` únicamente si existe configuración de equipos.
- `round_runtime.rs:14-35` exige para cada humano joined: PlayerId, InstallGUID y equipo explícito; `vs_ai_roster` también exige NetGUID de PlayerState.

Con la configuración activa, el viaje UDP puede progresar en login/join, pero **no se inicia el RoundMatch VS_AI**. Añadir un archivo sin agregar `--round-teams-file` no tiene efecto; el proceso debe recibir la opción.

### 5.2 Con equipos, todavía sin semilla/regla

El RoundMatch puede iniciar con roster humano explícito. `round_handler.rs:609-632` comienza en `Waiting(60)`; después avanza por `AllConnected`, sincronización de draft, posiciones, picking, skin/ready y `Activated`. La selección humana necesita lock-in: `round_runtime.rs:79-95` exige al menos un humano y que todos estén bloqueados.

`main.rs:264` pasa `bots_all_locked=true`. El runtime no crea un roster de bots ni autocompleta 5v5.

En `JoinBattle`, `main.rs:290-349` exige además:

- `--spawn-random-seed`;
- `--spawn-selection-rule`;
- que el PlayerState esté en el roster y tenga equipo 1 o 2 (`battle_runtime.rs:66-85`).

Con el proceso activo, el error de semilla sería `JoinBattle spawn requires --spawn-random-seed`. Si se agrega sólo la semilla, la regla sigue siendo obligatoria.

## 6. Configuración mínima candidata para el orquestador

### 6.1 Archivo de equipos

Artefacto listo: `analysis-match-start/agent-vs-ai-flow/round-teams.json`.

Destino propuesto para una prueba real: `server/state/front-19001/round-teams.json`.

```json
{
  "version": 1,
  "teams": [
    {
      "machine_id": "E8DFB0A34B4447428B6D8FF59B4F9147",
      "team": 1
    }
  ]
}
```

Equipo 1 es una asignación local explícita porque el servidor no tiene autoasignación. No representa una alineación original recuperada ni agrega bots.

### 6.2 Argumentos que faltan al proceso UDP actual

```text
--round-teams-file ./state/front-19001/round-teams.json --spawn-random-seed 0 --spawn-random-skip 0 --spawn-selection-rule 0
```

La especificación completa, incluyendo todos los argumentos actuales y el working directory, está en `configuracion-minima.json`.

Base de los valores:

- semilla 0: coincide con la semilla CRT inicial de la ruta nativa `Deterministic`/`FixedSeed` (`agent-pawn-spawn-plan/rng/INFORME.md:23-49`);
- skip 0: baseline local explícito; el consumo previo de RNG en una sesión viva no está determinado;
- regla 0: `TeamFiltered`, regla inicial recuperada `HeroSpawnZoneSelectionRule=0` (`agent-pawn-spawn-plan/transform/INFORME.md:123-153`);
- un humano/equipo 1: satisface el parser y evita inventar otros participantes;
- cero bots: coincide con el runtime actual y su log `zero_bots=true`.

La configuración es válida para llegar a probar RoundMatch/draft y suministrar los inputs del primer spawn. No se afirma que reproduzca el RNG histórico de una sesión oficial ni una composición VS_AI oficial.

### 6.3 Validación de la candidata

Una segunda sonda temporal:

- cargó `round-teams.json` mediante `load_round_teams` y verificó GUID/equipo 1;
- verificó UCRT seed 0/skip 0, primer `rand()=38`;
- inició el ejecutable UDP real en `127.0.0.1:0` con todos los argumentos añadidos;
- recibió:

```text
UDP round teams configured=1 zero_bots=true
listening mode=unreal address=127.0.0.1:0
```

Resultado: **4/4 checks `pass`** en `configuracion-resultados.tsv`. No se conectó un cliente UDP, no se creó una partida y no se ejecutó spawn; la prueba cubre parseo y arranque de configuración.

## 7. Entrega al orquestador

- **Frontal/lobby:** no hay cambio de producción candidato. La plantilla real `responses-auto-join/lobby_request.json` ya contiene los campos necesarios y el ejecutable desplegado completa la negociación cuando recibe el request.
- **Módulo de matchmaking:** `server/src/rooms.rs:586-654` ya implementa la ruta local. La sonda no encontró un campo o ACK adicional que debiera insertarse en `overprime.rs`.
- **Botón deshabilitado:** la captura sitúa el bloqueo antes de `mm_request`; corresponde continuar con el guard UMG/nativo del otro agente. Los ACK de perfil ausentes quedan documentados como hechos separados, sin relación VS_AI demostrada.
- **UDP posterior:** aplicar, si se desea probar después de resolver el botón, `round-teams.json` y los cuatro argumentos de `configuracion-minima.json`. Mantener el mismo `matches.json` entre frontal y UDP.
- **Bots:** no activar autocompletado. La política oficial de bots y `MATCH_READY` multiparty sigue sin determinarse.

## 8. Límites de la partida posterior

1. **No hay batalla contra IA demostrada.** La candidata contiene un humano y cero bots; el código actual marca bots como bloqueados sin crearlos.
2. **Mapa/modo original sin cerrar.** `LV_Agolith_P` existe y es el fallback nativo de matchmaking, pero las filas `ESGMT_VS_AI` de `DT_Map` apuntan a `NewAltarOfPower_2` y `Legacy_NewAgora`, ausentes del pak instalado (`agent-bots/INFORME.md:199-213`). Superar matchmaking no resuelve esa discrepancia.
3. **Draft y lock-in son posteriores al frontal.** Hacen falta PlayerState/NetGUID, roster, `SyncDraftState`, selección y lock-in; `force_join` no los suministra.
4. **Spawn posterior acotado.** El primer spawn ya tiene implementación con semilla/regla explícitas; respawn/reconnect exigen ciclo de Pawn y los segundos spawns/ajustes pueden requerir `CharacterData` y trazas reales (`analysis-actor-bootstrap/INFORME.md:1018-1034`). No se validó visualmente en esta tarea.
5. **Movimiento/visual no verificados.** No se lanzó Paragon/UI ni se afirmó travel, loading, posesión o juego funcional de extremo a extremo.
6. **Request real pendiente de captura.** Cuando el botón se habilite, la primera condición observable debe ser `mm_request matchingType="3" map="LV_Agolith_P" num_players=5`, seguido de extensión. Después debe capturarse el `mm_accept` originado por el usuario para cerrar la validación visual.

## 9. Verificación y limpieza

Comandos ejecutados desde `server`, con fuentes temporales bajo `server/target` y sin dependencias externas:

```text
cargo run --offline --manifest-path target/agent-vs-ai-flow-probe/Cargo.toml --target-dir target/agent-vs-ai-flow-probe/build
cargo run --offline --manifest-path target/agent-vs-ai-flow-probe/Cargo.toml --target-dir target/agent-vs-ai-flow-probe/build --bin config_probe
```

Resultados finales: `ALL VS_AI FRONT PROBES PASSED` y `ALL VS_AI CONFIG PROBES PASSED`.

Las primeras ejecuciones de desarrollo de la sonda detectaron dos errores del propio arnés de verificación: el nombre timestamp del log y el orden distinto al registrar un envío en pipeline. Se corrigieron antes del resultado final; los checks de protocolo ya habían pasado y no exigieron cambios de producción.

Los estados/capturas temporales se eliminaron dentro de cada sonda. El directorio de compilación y las fuentes temporales se retiran al final del trabajo. Los procesos activos originales conservaron sus argumentos; no quedó ningún proceso temporal adicional.

No se descargó ni instaló software, paquetes ni contenido externo. Las sondas no escribieron en `server/src`, `server/responses-auto-join`, `server/state`, capturas originales, cliente ni documentación de producción. La captura frontal original siguió creciendo por heartbeats del servicio activo, fuera de las sondas; por eso se preservó el prefijo analizado como artefacto independiente.

## 10. Artefactos

- `INFORME.md`: conclusiones y handoff.
- `captura-analizada.jsonl`: prefijo inmutable de 38 líneas, con su propio hash verificado.
- `peticiones-respuestas.json`: lobby real y camino feliz simulado con sus alcances.
- `captura-acks.tsv`: correlación de peticiones/ACK de la captura real.
- `campos-faltantes.tsv`: faltantes reales, opcionales y configuración posterior, con disposición.
- `sonda-transcript.jsonl`: vista temporal del cliente cifrado.
- `sonda-servidor-transcript.jsonl`: vista de procesamiento del servidor desplegado.
- `sonda-resultados.tsv`: checks de la negociación.
- `round-teams.json`: archivo de equipos listo para el orquestador.
- `configuracion-minima.json`: ejecutable, working directory y argumentos completos.
- `configuracion-resultados.tsv` y `configuracion-unreal-startup.log`: validación de la candidata.
- `source-sha256.tsv`: procedencia del ejecutable, fuentes y captura.
- `verificacion.tsv`: validación estructural final y limpieza.
