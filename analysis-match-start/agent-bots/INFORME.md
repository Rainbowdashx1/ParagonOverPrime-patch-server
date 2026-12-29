# Batalla contra la IA: mapas, `mm_request`, héroe y arranque con bots

## Resultado

La captura frontal más reciente disponible tiene `matchmaking_setting.maps=[]` y no contiene `mm_request`. El binario demuestra que esta lista vacía es **causa suficiente para impedir el envío de `mm_request`**: el constructor busca una entrada con el mapa y `match_type` solicitados y, si no la encuentra, sale antes de serializar/enviar. Esto no demuestra que sea el único gate visual del botón.

Para el modo `VS_AI`, la ruta recuperada es:

```text
lobby_response con maps[key=LV_Agolith_P, match_type=3, use=true, lock=false, numplayers contiene 5]
  -> click VS_AI
  -> mm_request { matchingType:"3", map:"LV_Agolith_P", num_players:5, ... }
  -> mm_request_extend_region
  -> matchmaking / mm_matched / mm_accept en la secuencia original por determinar dinámicamente
  -> force_join {ip,port,match_type:3}
  -> ClientTravelInternal(ip:puerto)
```

`join_game_mode_noserver` no es esta ruta: `4` es Practice/Training local y `6` Tutorial local. La sala `custom_ls_*` tampoco es requisito para VS_AI.

Se aplicaron dos cambios mínimos a las plantillas activas para permitir una prueba real acotada:

- `server/responses-auto-join/lobby_request.json:15-22`: una sola entrada VS_AI, con datos extraídos del parser y del default nativo.
- `server/responses-auto-join/mm_request.json:8`: `force_join.match_type` cambia de `0` a `3`.

No se ejecutó UI, no se afirma que el botón se haya habilitado visualmente ni que una partida con bots funcione.

## 1. Capturas revisadas

La sesión más reciente disponible en `captures/front` es `1798360486385-0-127.0.0.1_63050-packets.jsonl`:

- líneas 6-7: `lobby_request` y `lobby_response` con `maps=[]`;
- líneas 10-11: `custom_ls_info`, error porque no hay sala;
- líneas 19-20: `custom_ls_roomlist`, lista vacía;
- resto: heartbeat.

No hay `mm_request`, `mm_matched`, selección de héroe VS_AI, bot, readiness, `custom_ls_create` ni `gamestart`. Por tanto, esta captura no aporta un request real de inicio contra bots que se pueda reproducir.

Las sesiones `1798359905238...62936` y `1798359651285...62879` tampoco contienen `mm_request`. La sesión anterior `1798358583036...62730` sí contiene:

- línea 19: `join_game_mode_noserver {matching_type:6}`, seguido de tutorial y `LV_Agolith_P`;
- línea 57: `join_game_mode_noserver {matching_type:4}`, seguido de la ruta local de entrenamiento.

Esto separa empíricamente tutorial/entrenamiento del modo VS_AI investigado aquí.

La tarea frontal indicada como `bash-wy1qfmkz` no existe en el registro de tareas accesible a este subagente; se usaron los JSONL preservados. No se recuperó ni se inventó su stdout.

## 2. `matching_type` real y mapa por defecto

### 2.1 VS_AI = 3

`analysis-quick/game-strings.tsv:12793-12808` conserva el enum `EMatchingType` en este orden:

```text
0 None; 1 Normal; 2 Single; 3 VS_AI; 4 Practice; 5 Custom; 6 Tutorial;
7 Ranked; 8 Ally_AI; 9 Newbie_AI; ...
```

La correspondencia operativa no depende sólo del orden del enum:

- `decompiled-mode-map/1414ef110.c:128-138` registra `Map_VS_AI` en `SelectedGameModeInfo+0x208`.
- `decompiled-mode-map/1414e3860.c:23-25` usa `+0x208` en `case 3`.
- `decompiled-ui-gates/1414ebb60.c:281-309` tiene una rama explícita para `param_5==3`, pone `is_rank=false` y llama a `mm_request` con tipo 3.

El cambio entregado cubre **VS_AI=3**. Ally_AI=8 y Newbie_AI=9 son modos distintos y no recibieron una configuración supuesta.

### 2.2 `LV_Agolith_P,5` se divide en dos datos

`1414e3860.c:52-70` deja como fallback `LV_Agolith_P,5`. Después:

- `decompiled-map-key/1414e3d50.c:14-46` separa por coma y devuelve el primer token: `LV_Agolith_P`.
- `decompiled-map-key/1414e3fa0.c:15-46` convierte el segundo token a entero; si falta, devuelve 5.

Por eso la entrada del lobby usa `key:"LV_Agolith_P"`, no `"LV_Agolith_P,5"`, y el request esperado usa `num_players:5`. El `5` no se copió de un ID de bot ni de `MaxPlayer`: procede de esta configuración nativa.

La configuración guardada confirma que el fallback está activo: `C:/Users/Pablo/AppData/Local/Overprime/Saved/Config/WindowsClient/Game.ini:290-301` contiene `[SelectedGameModeInfo]`, `Map_Normal=LV_Agolith_P,5`, `Map_Ranked=LV_Agolith_P,5` y **`Map_VS_AI=` vacío** (`runtime-map-config.tsv`). Al cargar `Map_VS_AI` vacío en `+0x208`, `case 3` llega al fallback compilado. No se modificó ese archivo.

## 3. Esquema de `matchmaking_setting.maps` y prueba del bloqueo

El parser `analysis-match-start/decompiled-core/141507050.c:2484-2644` limpia la lista anterior y procesa cada elemento con este esquema:

| Campo | Tipo JSON | Uso demostrado |
|---|---|---|
| `key` | string | Nombre de mapa comparado con el request |
| `use` | boolean | El selector exige `true` |
| `lock` | boolean | El selector exige `false` |
| `numplayers` | array de number | Debe contener el tamaño solicitado |
| `match_type` | number | Debe coincidir con el modo |

`decompiled-map-key/1414dbac0.c:31-47` combina esas cuatro condiciones. `decompiled-initial/1414e0510.c:18-56` realiza la búsqueda por `key` y `match_type` en structs de `0x38` bytes y devuelve cero al agotar una lista sin coincidencias.

La prueba decisiva está en `analysis-scan/decompiled-outgoing/1414fb5c0.c`:

- línea 45: llama a `1414e0510` antes de construir el paquete;
- línea 46: si el resultado es cero, salta toda la rama de envío;
- líneas 95-228: serialización y envío sólo cuando existe la entrada.

Con `maps=[]`, el bucle de búsqueda termina en su primera comprobación y devuelve cero. Se pobló la plantilla sólo después de establecer esta cadena y de añadir un control negativo a la sonda offline.

Entrada mínima aplicada:

```json
{
  "key": "LV_Agolith_P",
  "use": true,
  "lock": false,
  "numplayers": [5],
  "match_type": 3
}
```

No se añadieron flags de botón desconocidos ni campos `hero_id`, `IsReady`, `IsHost` o `Team*List` a esta respuesta.

## 4. Request VS_AI y selección de héroe

El constructor recuperado serializa esta forma; `region`, `extend` e idiomas deben confirmarse en el próximo request real:

```json
{
  "Protocol": "mm_request",
  "is_rank": false,
  "num_players": 5,
  "map": "LV_Agolith_P",
  "region": "Local",
  "extend": false,
  "matchingType": "3",
  "language_code": "RUNTIME",
  "sound_language_code": "RUNTIME"
}
```

Hechos de tipos/correlación:

- `matchingType` es **string decimal** en el request (`1414fb5c0.c:163-176`).
- `num_players` es number; `map`, `region` e idiomas son string; `is_rank` y `extend` son boolean.
- No contiene `pid`; usa el envío simple `141a71cf0`, sin callback ACK (`1414fb5c0.c:227-229`).
- Después envía `mm_request_extend_region {extend:boolean}` (`1414fb5c0.c:229`).
- `region:"Local"` es la región configurada en la captura. Los idiomas deben tomarse del cliente; no hay un `mm_request` real capturado del que copiar `sound_language_code`.

### Héroe

No hay un `hero_id` en `mm_request`. Tampoco hay un ACK de héroe en esta cadena:

- `user_options` lee `tutorial_state` en `analysis-lobby-data/agent-tutorial-noserver/decompiled-pe/141465e60.c:238-275`; no se demostró ahí una clave de héroe seleccionado.
- `RoomPlayer` tiene `BotHeroId/BotPosition`, pero no un campo `HeroId` humano (`analysis-room-flow/room-schema.tsv:34-48`).
- La selección/equipo de héroe de Colección usa mensajes propios tratados por `analysis-lobby-data/agent-hero-selection`; no se duplicó ni se modificó ese trabajo.
- La captura VS_AI posterior al cambio todavía no existe, así que no se puede afirmar si la UI emitirá un mensaje de equipo al seleccionar héroe ni si otro gate visual exige esa interacción.

No se debe añadir `user_options.hero_id`, un `RoomPlayer.HeroId` ni un ACK ficticio para habilitar VS_AI. Si aparece `lobby_inven_change_equip` en la nueva captura, debe correlacionarse con el trabajo de selección ya existente, no con `mm_request`.

## 5. Respuesta de matchmaking, inicio y travel

### Secuencia con estado por reconstruir dinámicamente

`mm_matched` es un push con un objeto raíz homónimo. `141507050.c:2750-3077`:

- activa la espera de servidor dedicado;
- lee `num_players:number`, `wait_time:number` (default 20), `num_spectators:number`, `map:string`, `is_rank:boolean`, `region:string`, presencia de `is_spectator` y `matchingType:number`;
- no contiene `ip` ni `port`.

Nótese la diferencia: request `matchingType:"3"` (string), `mm_matched.matchingType:3` (number).

`analysis-scan/decompiled-outgoing/1414fb450.c:13-16` demuestra `{"Protocol":"mm_accept"}` sin campos propios ni `pid`. `mm_decline` tiene la misma forma simple.

`candidatos-vs-ai.json` contiene un `mm_matched` mínimo y los mensajes `mm_accept`/`force_join` como **candidatos de protocolo**, no como una secuencia original ya verificada. El fanout, tiempos y transición exacta `mm_request -> mm_matched -> mm_accept -> force_join` requieren captura real o código servidor.

### Sonda auto-join activa

La plantilla activa conserva el mecanismo local ya existente: al recibir `mm_request`, devuelve inmediatamente `custom_ls_gameStart_Not`, `UseDediServer:true` y `force_join`. Se corrigió únicamente `match_type` a 3.

Esto es una sonda de viaje compatible con los parsers dirigidos, no una reproducción demostrada de la negociación original. No se insertó un `mm_matched` sintético ni se simuló `mm_accept` en producción.

`analysis-match-start/INFORME.md:142-156` demuestra que `force_join.ip:string` y `force_join.port:number` forman `ip:puerto` y terminan en `ClientTravelInternal`; `match_type` se conserva para loading/rejoin. `mm_matched` por sí solo no sustituye ese endpoint.

## 6. Salas custom, equipos, readiness y bots

El catálogo saliente separa claramente:

- `custom_ls_ready`, sin campos propios;
- `custom_ls_teamchange {target_id,change_slotType}`;
- `custom_ls_slotchangebot {team_slot_type,slot_index,bot_hero_id,bot_position}`;
- `custom_ls_slotdeletebot {team_slot_type,slot_index}`;
- `custom_ls_gamestart`.

`gameWaitRoom` contiene `HostUser`, `Team1List`, `Team2List`, `Spectators`; cada `RoomPlayer` contiene `IsHost`, `IsReady`, `IsPlaying`, `IsBot`, `BotHeroId` y `BotPosition`. Son necesarios para representar una sala custom con ese roster, pero no hay evidencia de que el botón VS_AI los consuma.

`server/src/rooms.rs` sólo implementa create/list/info/join/gamestart y serializa esos campos; no implementa ready/team/slot bots. No se modificó, porque VS_AI entra por `mm_request` y una ampliación custom no resolvería ese gate.

### IDs reales de bots

Se extrajo `Overprime/Content/table/DT_AIPlayer` del pak instalado. El parse consumió exactamente 4645/4645 bytes y produjo 25 filas. `bot-catalog.tsv` conserva:

- 25 `HeroID` reales;
- `MainPosition`/`SubPosition` resueltos mediante la tabla de nombres;
- dos skins reales por fila.

Esto demuestra datos disponibles para bots, no que el servidor original llene una partida con las 25 filas ni que todas sean elegibles en VS_AI. No se creó un roster supuesto. La creación de bots en la partida dedicada/listen sigue perteneciendo al GameMode/Unreal, no a `lobby_response`.

## 7. Mapas instalados y límite importante

El directorio `Paks` contiene únicamente `pakchunk0-WindowsClient.pak` y su `.sig`. El índice descifrado vuelve a validar 135882 archivos y ambos hashes.

- `LV_Agolith_P.umap` y sus datos existen (`analysis-game-transition/pak-map-files.tsv:73-75`).
- `Training_P`, `Tutorial01` y `Tutorial02` existen.
- No existe un `.umap` llamado `NewAltarOfPower_2` o `Legacy_NewAgora` en el índice completo.

La extracción de `DT_Map` consumió 44703/44703 bytes y 22 filas. `map-catalog.tsv` resume las filas relevantes. Hay una discrepancia que limita cualquier afirmación de partida funcional:

- Las filas `ESGMT_VS_AI` de `DT_Map` apuntan a `NewAltarOfPower_2` y `Legacy_NewAgora` (`inspect/DT_Map-rows.tsv:117-123,345-351`, resueltos con `DT_Map-names.tsv:122`).
- Las filas instaladas de `LV_Agolith_P` son Normal, Ranked y Custom, no VS_AI.
- El default de matchmaking `Map_VS_AI` del ejecutable es `LV_Agolith_P,5`, y el `Game.ini` real deja esa clave vacía, activando el fallback.

La entrada entregada reproduce el default de matchmaking y usa un nivel presente. No resuelve la discrepancia de GameMode/nivel que aparecerá después del travel. No se sustituyó por un mapa inventado ni se añadió `NewAltarOfPower_2` a `maps` sólo porque aparece en la tabla.

## 8. Cambios entregados

Producción, dos plantillas:

1. `server/responses-auto-join/lobby_request.json:15-22`
   - `maps:[]` -> una entrada `LV_Agolith_P`, `use:true`, `lock:false`, `numplayers:[5]`, `match_type:3`.
2. `server/responses-auto-join/mm_request.json:8`
   - `force_join.match_type:0` -> `3`.

El servidor lee las plantillas en cada request (`server/src/overprime.rs:288-295,399-452`), por lo que no hace falta recompilar para el siguiente `lobby_request`. No se reiniciaron servicios.

`server/src/rooms.rs`, `server/src/overprime.rs`, el cliente y `analysis-match-start/INFORME.md` no fueron modificados por este trabajo.

Evidencias nuevas en `analysis-match-start/agent-bots/`:

- `protocol-evidence.tsv`: mapa de hechos y direcciones.
- `candidatos-vs-ai.json`: lobby, request, `mm_matched`, `mm_accept` y `force_join` candidatos con alcance.
- `map-catalog.tsv`, `bot-catalog.tsv`: datos extraídos.
- `runtime-map-config.tsv`: `[SelectedGameModeInfo]` real y activación del fallback VS_AI.
- `assets/`, `inspect/`: paquetes y tablas con validación de consumo/hashes.
- `decompiled-*`, `ghidra-*.log`, `*-references.tsv`: pasadas dirigidas readOnly.
- `offline_frontend_probe.rs`, `probe-results.tsv`: sonda offline y resultados.
- `verification.tsv`, `source-sha256.txt`, logs Cargo: verificación y procedencia.

## 9. Pruebas ejecutadas

### Parser/frontal cifrado offline

`offline_frontend_probe.rs` incluye los módulos reales `json.rs`, `crypto.rs`, `rooms.rs` y `overprime.rs`; expone `response_for` dentro del módulo para llamar al dispatcher privado. No abre sockets.

Resultados en `probe-results.tsv`, todos `pass`:

1. JSON candidato parseado con `json.rs`.
2. Control negativo: `maps=[]` produce lookup nulo y gate de envío falso en el modelo fiel de las funciones nativas.
3. Control negativo: `use=false` es rechazado por el selector modelado.
4. Plantilla activa: entrada VS_AI exacta y seleccionable para 5.
5. Request: `matchingType` string 3, `num_players=5`, mapa correcto, sin `pid`; roundtrip cifrado.
6. Respuesta activa: `force_join=127.0.0.1:7777`, `match_type=3`; roundtrip cifrado de lobby y arranque.
7. `mm_request_extend_region`, Practice 4 y Tutorial 6 permanecen sin respuesta en el dispatcher actual.

El roundtrip usa `encode_session_frame -> next_frame -> decode_session_frame` con las claves de sesión del frontal. Es una prueba de framing/cifrado/parser/dispatcher, no de aceptación por el cliente gráfico.

### Rust

- `cargo fmt --check`: pasa.
- `cargo test --offline`: pasa; el proyecto declara 0 tests, todos los targets y doc-tests terminan OK.
- `cargo build --offline`: no pudo reemplazar `server/target/debug/overprime-local-server.exe` porque estaba en uso (`Acceso denegado`), conservado en `cargo-build.log`.
- `cargo build --offline --target-dir analysis-match-start/agent-bots/target/cargo-build`: pasa en 3.89 s, `cargo-build-isolated.log`.

Los ejecutables y directorios `target/` de las sondas se eliminaron. También se retiraron los índices temporales completos generados durante las cuatro extracciones.

### Ghidra

Todas las funciones usadas en los nuevos `summary.tsv` terminaron `ok`, con `-noanalysis -readOnly`; los logs de decompilación usados terminan descartando cambios. Un lote amplio adicional agotó 900 s sin producir decompilaciones (`ghidra-matchmaking-guards.log`); no se repitió. Las funciones necesarias se recuperaron en lotes pequeños terminados.

No se descargó software, assets ni contenido externo.

## 10. Pruebas reales necesarias y dirección si falta una función

1. **Nueva captura de lobby y click.** Entrar de nuevo a Batalla contra la IA, seleccionar héroe y pulsar inicio. Capturar `lobby_response`, el click y cualquier request de héroe. La primera condición observable es:
   ```text
   mm_request matchingType="3" map="LV_Agolith_P" num_players=5
   mm_request_extend_region
   ```
   Si no aparece, `maps=[]` era un gate suficiente pero no el único gate visual. Revisar entonces los guards de `1414ebb60` (versión, restricciones, party/estado) y el `CanRequestMatchmaking` reflejado; no añadir más flags a ciegas.

2. **Separar request, viaje y juego.** Con la plantilla actual, si llega `mm_request`, comprobar en captura que sale `force_join` con `match_type:3` y después observar el endpoint UDP. Confirmar visualmente loading, mapa y modo por separado. Un request o un travel no prueba bots funcionales.

3. **Resolver mapa/GameMode VS_AI.** Si el viaje exige `NewAltarOfPower_2` o `Legacy_NewAgora`, la instalación actual no contiene esos niveles. Hace falta determinar el mapa/modo que espera el GameMode real; no se debe anunciar ese nivel ausente ni afirmar que Agolith ejecuta VS_AI por haber superado matchmaking.

4. **Negociación original con estado.** Para implementar la secuencia `mm_matched/mm_accept`, falta una máquina de estados por conexión. La ubicación concreta es `response_for` en `server/src/overprime.rs:260-346`, o un servicio separado invocado antes de las plantillas: validar `matchingType/map/num_players`, recordar el VS_AI pendiente por `connection_id`, enviar `mm_matched`, correlacionar el posterior `mm_accept` sin `pid` mediante ese estado y sólo entonces emitir `force_join(match_type=3)`. Primero hay que capturar esa secuencia real; el fanout/party/match ID sigue indeterminado.

5. **Bots en partida.** Verificar en el servidor de juego qué GameMode se carga y cómo selecciona filas de `DT_AIPlayer`, equipos, posiciones y skins. Los 25 IDs ya están extraídos, pero no se reconstruyó el algoritmo de selección/spawn ni se demostró que `BotHeroId/BotPosition` de salas custom participe en VS_AI.

Hasta completar esas pruebas, el resultado verificado es: esquema y gate de mapas identificados, plantilla mínima entregada, request VS_AI derivado, respuesta de sonda con tipo corregido y transporte frontal validado offline. La habilitación visual y la partida contra bots permanecen por confirmar.
