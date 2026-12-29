# Despliegue `custom-map-type5`

## Causa y cambio

`ERR.Service_102` se producía porque `UOPCustomMatch_CreateRoomPage::CreateRoomByData` (`0x14198c5d0`) encontraba `Bind_MapSelector.Maps.Num==0`. El selector nativo (`0x14198ec40`) sólo admite entradas `matchmaking_setting.maps` con `use=true`, `lock=false` y `match_type=5` (Custom). El lobby anterior sólo entregaba Agolith tipo3 (VS IA).

Se añadió una segunda entrada Agolith tipo5 a `server/responses-auto-join/lobby_request.json`, conservando exactamente la tipo3, `use:true`, `lock:false` y `numplayers:[5]`. No se cambió cliente, Rust, party, región, `game_setting`, CDN ni `custom_ls_info`.

- Plantilla anterior/respaldo: `server/backups/lobby_request-before-custom-map.json`, SHA-256 `726c7f9125bcd140c085e8cce5075599a1d0874afa8438b9bd1ca881302b6e0b`.
- Plantilla instalada: `server/responses-auto-join/lobby_request.json`, SHA-256 `71af4cfade841e04050e2e717e2effe980ac3fcea278504924afc53eaba74b86`.
- Servidor debug activo: `dcd71e3d507ae863acaf9a159b5332fb1f196e8e85374c9f10af63bfcd241822`.
- Cliente: `4dca7d97…`, sin cambios.

La plantilla se relee por petición; no requirió reinicio. El frontal activo `bash-wvy02y9j` conserva `--custom-standalone`.

## Postdeploy

Sonda Rust/std temporal contra `127.0.0.1:19001`, sin Paragon/UI:

- Lobby: exactamente dos mapas Agolith, tipos3 y5, ambos desbloqueados/en uso y `numplayers:[5]`.
- Party: exactamente un `party_info`, sin duplicarlo en segundo lobby.
- Create Agolith: ACK y sala válidos.
- Addbot Team2/slot0/Grux1006/Jungle5: ACK y `gameWaitRoom`; skin base1006001.
- Gamestart: ACK `result:0` y push `UseDediServer:false`, humano+bot conservados.
- Ausencia de `force_join`, `?listen` y nueva directiva.
- La sala sólo-bot desapareció al cerrar el socket.
- `matches.json` y `heroes.json` permanecieron ausentes; `tutorial.json` conservó hash.

Capturas:

- `captures/front/1798439622978-2-127.0.0.1_54434-packets.jsonl`.
- `captures/front/1798439623400-3-127.0.0.1_54435-packets.jsonl`.

Resultado: **P postdeploy PASS**. Target temporal eliminado; servicios activos.

## Límites y prueba visual

La corrección del guard está desplegada, pero el usuario debe confirmar en una sesión nueva:

1. Partida personalizada → crear sala: no aparece `ERR.Service_102` y se abre la sala.
2. Añadir un bot enemigo e iniciar.
3. Reportar por separado create/sala, viaje/carga, draft, spawn humano/bot, IA/movimiento, habilidad y daño.

No se afirma `custom_ls_create` desde UI, viaje, spawn, BehaviorTree ni combate por esta sonda. VS IA conserva su entrada tipo3; su botón y propagación de región deseada son trabajo separado.

Rollback: restaurar `server/backups/lobby_request-before-custom-map.json` sobre `responses-auto-join/lobby_request.json` en coordinación. No requiere cambiar binarios ni cliente.

Investigación completa y salida del agente: `analysis-match-start/agent-custom-disabled-gate/INFORME.md`.
