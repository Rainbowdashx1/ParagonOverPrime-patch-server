# Ajuste VSIA: equipos completos tras `ls_add`

Fecha: 2026-12-31. **Fuente + Protocolo + Desplegado; pendiente V.**

## Evidencia de la regresión anterior

La primera adaptación VSIA con un humano y cinco enemigos llegó a `ls_add`, demostrando viaje al mapa local, pero no avanzó a `ls_update_state`. La captura real es `captures/front/1798709774923-2-127.0.0.1_60128-packets.jsonl`: tras `mm_accept` y el inicio local sólo llegan `ff_sync` y `ls_add`.

Las sesiones Custom jugables sí continuaron `ls_add → state10 → state20…90`. En particular, `captures/front/1798498103289-5-127.0.0.1_58664-packets.jsonl:69-84` contiene un inicio con Team1 completo. Otra sesión avanzó con siete participantes, por lo que el total no era una causa suficiente por sí solo; el ajuste reproduce el equipo Team1 completo usado en esas sesiones en vez de cambiar el servidor Unreal.

## Cambio aplicado

`native_vs_ai_game_start` ahora añade al host humano los cuatro aliados observados en la sesión jugable:

- Slot1 Sevarog1010/carril3.
- Slot2 Khaimera1005/carril2.
- Slot3 Sparrow1009/carril4.
- Slot4 Grux1006/carril5.

Team2 conserva Sevarog1010/1, Sparrow1009/2, Steel1007/3, TheFey1013/4 y Grux1006/5. La sala queda 5v5, con `SpectatorsAllow=true` y cuatro plazas de espectador como en la sesión de referencia. `standalone_config_valid()` valida héroes, posiciones, slots, equipos y capacidad antes de responder. No se cambia el cliente, UDP ni la ruta dedicada OFF.

## Validación y despliegue

- Cargo fmt/test offline y builds debug/release: PASS.
- TCP real aislada: tipos3 y9 con roster5v5 completo, más control dedicado3, **3/3 PASS**. Log `isolated.log`.
- La misma batería contra el frontal desplegado19001 y control19102: **3/3 PASS**. Log `postdeploy.log`.
- `matches.json` permanece en `0c491cc162ef9b190a0a6a8bda05fdc38ac049af3c10b0123e6e2fbd346eb713`.

| Elemento | SHA-256 |
|---|---|
| `server/src/rooms.rs` | `9c22436d6d3c2eefeffa5138a4dbe6c9f15dbc4680f06160cee42f7abe2bec82` |
| Debug desplegado | `ad8de540f788d88fd9b2557cf014f05e72178bc7ff09bbf3b7097f440180219b` |
| Release desplegado | `253bde66cadc558ad3d5a10be28ee876d4756bab569df9b2d09a9d9c7a9e90ac` |
| Respaldo debug anterior | `fdfa8095c8e55eb4606dfb491e67c02c47e9d8bb3413353f76dbb58aa1790ba5` |
| Respaldo release anterior | `e6d2d5eb78383d2ae230db2c6f927f6473b5c379c3c63b571851cce12cea7632` |

Respaldos: `server/backups/overprime-local-server-before-vs-ai-full-roster-{debug,release}.exe`.

Servicios: CDN `bash-s6fbju58`, login `bash-9l33xl6r`, frontal `bash-09afnn4b`, UDP `bash-gmox5pla`, ping `bash-fp0mf5wq`. Procesos aislados detenidos.

## Prueba pendiente y rollback

Repetir Jugar → Batalla contra la IA → Jugar una vez → Aceptar una vez; elegir/bloquear héroe y reportar mapa, `state`/draft, spawn, aliados/enemigos, movimiento, habilidad y daño. La función no se publica en GitHub antes de esa validación.

Rollback: restaurar `before-vs-ai-full-roster` para volver a la primera adaptación, o `before-vs-ai-native-local` para retirarla, con servicios detenidos y reinicio coordinado. Temporales de build/sonda bajo `server/target/vs-ai-full-roster` se eliminan tras conservar los logs.
