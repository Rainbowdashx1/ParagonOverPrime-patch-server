# Despliegue `session-profile` + `custom-leave`

## Corte

- Debug anterior/respaldo: `dcd71e3d507ae863acaf9a159b5332fb1f196e8e85374c9f10af63bfcd241822` (`server/backups/overprime-local-server-before-custom-leave-debug.exe`).
- Release anterior/respaldo: `6fa50446c0219b68913698d1e4fb9521a7d8aff2e3c35d2c0c6ef7e4842adc00` (`server/backups/overprime-local-server-before-custom-leave-release.exe`).
- Debug instalado: `bc4aa069995d4b602471e1f340767e56603d43f0d00dab7fe02fab15a0055f20`.
- Release instalado: `ccdf87eb3a667a22c12cd0f9c1cf85c106776ac67b6c048fe44af020e82b687d`.
- `rooms.rs`: `3343588f16316ac76b536405a280765dda3700e7d33ac7d8719f951120e266e8`.
- `overprime.rs`: `56768ab8802b775a5419504c3eb4580250d854eebae59b9ac243d504cef3e38c`.
- Lobby: `71af4cfa…`, mapas3/5; cliente `4dca7d97…`, sin cambios.

## Cambios

1. `custom_ls_leave` reconocido con ACK `result:0`, eliminación real de membresía y lifecycle compartido con disconnect. Standalone borra sala sin humanos, incluso con bots; multi-humano conserva leave/changeHost. Misma conexión puede crear/reingresar.
2. `oneway.my_profile` una vez tras el primer lobby con identidad de sesión: orden `lobby → party → my_profile`, `account_id=GUID`, nickname existente y `region=Local`.
3. `request_userprofile` self responde con `ack=pid`, `user_profile` y `my_profile`, sin estadísticas/monedas/historial/avatar. ID ajeno queda silencioso sin cerrar conexión.
4. Se conservan región vacía→Local, party único, inventario, mapas3/5, AddBot/Start standalone y el resto de protocolos.

Evidencia nativa: `agent-custom-room-slots` demuestra que host/AddBot/Start comparan `my_profile.account_id` con `RoomPlayer.UserLoginID`; tipo6 no exige diez participantes. `agent-request-userprofile` demuestra que `my_profile.region` ejecuta el setter de región deseada. Esto sustenta el candidato, no una V de controles.

## Builds y servicios

`cargo fmt --check`, `cargo test --offline` (0 tests existentes, 0 fallos), build debug y release pasaron. El juego estaba cerrado durante el reemplazo.

| Servicio | Tarea | PID de tarea |
|---|---|---:|
| CDN | `bash-1qhzmtke` | 4628 |
| Login | `bash-nv8r31k5` | 13976 |
| Frontal `--custom-standalone` | `bash-5biu63t4` | 10476 |
| UDP | `bash-yjif0isy` | 10992 |
| Ping | `bash-6o9mfpdj` | 15384 |

## Postdeploy

Dos GUIDs sintéticos contra19001 pasaron:

- welcome/enter/inventario41/227/58 y lobby mapas3/5;
- una secuencia lobby→party→my_profile por sesión, sin duplicados;
- región vacía→Local;
- self ACK dinámico y ambas ramas; ajeno silencioso/conectado;
- create con host alineado;
- AddBot Grux1006/Jungle5 y Start `UseDediServer:false`, sin force_join/directiva;
- leave result0 y roomlist vacío en ambas sesiones.

```text
ALL POSTDEPLOY PROFILE TCP PROBES PASSED against 127.0.0.1:19001
```

Capturas: `captures/front/1798445097585-0-127.0.0.1_55351-packets.jsonl` y `1798445098411-1-127.0.0.1_55352-packets.jsonl` (más sus binarios). Hashes instalados y estado durable se verificaron antes/después; `heroes.json`/`matches.json` siguen ausentes.

## Prueba visual pendiente

En sesión nueva:

1. Custom → crear Agolith: cinco slots por equipo, primer AddBot por equipo, identidad host y botón Start.
2. Añadir bot enemigo e iniciar; reportar carga, draft, spawn, IA/movimiento, habilidad y daño.
3. VS IA: texto de región, enabled/click y eventual `mm_request region=Local`.

No se midió `own+0x30` runtime ni se validó AddBot/Start visual, mm_request, viaje o combate. P postdeploy no es V.

Rollback: detener servicios, restaurar los respaldos `before-custom-leave` en debug/release y reiniciar con argumentos previos. No tocar cliente ni lobby para este rollback.
