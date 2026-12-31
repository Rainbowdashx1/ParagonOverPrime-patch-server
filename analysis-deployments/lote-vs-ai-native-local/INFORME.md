# Despliegue VSIA mediante host nativo local

Fecha: 2026-12-31.

**Fuente + Protocolo + Desplegado.** La validación visual completa queda pendiente del usuario. Esta entrega es una adaptación explícita: el botón VS_AI usa el host Custom5 nativo que ejecuta el mundo, la posesión y los BehaviorTree originales. No declara recuperado el servidor Unreal dedicado.

## Cambio

`server/src/rooms.rs` añade `native_vs_ai_game_start`. Con `custom_standalone=true`, `mm_accept` devuelve una única `custom_ls_gameStart_Not` con `UseDediServer:false` y `gameWaitRoom`, sin `force_join` ni escritura de directivas.

La sala contiene:

- Un humano real como host en Team1, con la identidad de `enter_server`.
- Team2: Sevarog1010/carril1, Sparrow1009/carril2, Steel1007/carril3, TheFey1013/carril4 y Grux1006/carril5.
- `LV_Agolith_P`, región Local, `GamePickType=6`, `MaxPlayer=10`, sin espectadores.

No se añaden bots aliados ni una composición supuesta del VS_AI oficial. La selección usa IDs válidos ya presentes en `analysis-match-start/agent-explicit-bot-replication/integration/local-vs-ai-five-enemies.json`. `standalone_config_valid()` debe aceptar la sala antes de responder.

Con `custom_standalone=false` se conserva el camino dedicado anterior: persistencia y `force_join` con tipo3/9. No se cambiaron cliente, plantillas, UDP ni `matches.json`.

## Validación

- `cargo fmt --all -- --check`: inicialmente detectó sólo formato en el bloque nuevo; se ejecutó `cargo fmt --all` y la comprobación posterior quedó integrada en la secuencia exitosa.
- `cargo test --offline --target-dir target/vs-ai-native-local/cargo-target`: PASS; crate sin tests unitarios, cero fallos.
- Builds debug y release offline sobre el mismo target aislado: PASS.
- Revisión independiente de fuente y contrato: **PASS**, `analysis-match-start/agent-vs-ai-native-local/review.md`.
- TCP real con welcome, framing y AES del cliente de protocolo: tipos3 y9, ruta local y control dedicado, **4/4 PASS** en procesos aislados.
- La misma batería se repitió contra el frontal desplegado19001 y un control aislado: **4/4 PASS**, `VS_AI_NATIVE_AND_DEDICATED_TCP_PASS cases=4`.
- `matches.json` antes/después: `0c491cc162ef9b190a0a6a8bda05fdc38ac049af3c10b0123e6e2fbd346eb713`, sin cambios.

Log íntegro: `postdeploy.log`, SHA `4bc9e43a00d23eeccb83f87ab1636ececa17f48997f02f48b43ca7ba9abbd2a6`. Capturas desplegadas: conexiones0/1 del frontal reiniciado, `captures/front/0-*` y `captures/front/1-*`.

## Binarios y respaldos

| Elemento | SHA-256 |
|---|---|
| `server/src/rooms.rs` | `5dec13d9fb3cf952959511ea51c6461be9d5c171abb717282fff4e36e4da571f` |
| Debug desplegado | `fdfa8095c8e55eb4606dfb491e67c02c47e9d8bb3413353f76dbb58aa1790ba5` |
| Release desplegado | `e6d2d5eb78383d2ae230db2c6f927f6473b5c379c3c63b571851cce12cea7632` |
| Respaldo debug anterior | `f640a482ba9f79d2a8394874d5c5f66dbcd88b42b2167441b50c103005342734` |
| Respaldo release anterior | `d30d4ef41e5558f7b49a2ecfe163fd9243c3b2cb80dd3b4118dabd68b04f7453` |
| Lobby conservado | `77224115cc5a6ccec09abc7ad119095033f0bb6ada48116c12df876b02b1c831` |
| Cliente conservado | `a4f258a50a1ce8d39f52196cff01a7f803eed97b28a87fa276bde79964e17795` |

Respaldos: `server/backups/overprime-local-server-before-vs-ai-native-local-{debug,release}.exe`.

## Servicios desplegados

| Servicio | Tarea | PID | Resultado |
|---|---|---:|---|
| CDN18080 | `bash-ujm6ed4j` | 3492 | listening |
| Login19000 | `bash-7m7g5kko` | 4220 | listening |
| Frontal19001 | `bash-aql46n0n` | 8048 | listening, `--custom-standalone` |
| UDP7777 | `bash-pqwv6v8h` | 19976 | listening |
| Ping27760 | `bash-ipywlc00` | 19852 | listening |

Los procesos aislados19101/19102 se detuvieron al terminar las pruebas. No se reinició ni ejecutó el cliente del usuario.

## Prueba manual pendiente

1. Iniciar Overprime → Jugar → Batalla contra la IA.
2. Pulsar Jugar una vez y Aceptar una vez.
3. Confirmar carga del mapa y draft; elegir héroe y bloquear selección.
4. Reportar por separado mapa, draft, spawn humano, cinco enemigos, movimiento, una habilidad y daño.

La V histórica de Custom con bots no se transfiere automáticamente a esta nueva llamada desde `mm_accept`. GitHub se actualizará sólo después de una validación visual satisfactoria de esta adaptación.

## Rollback y limpieza

Con servicios detenidos, restaurar los dos respaldos `before-vs-ai-native-local` y reiniciar con los argumentos anteriores. El cliente no necesita rollback para este lote.

La sonda TCP, su código/EXE/PDB, RLib, targets de build y capturas temporales bajo `server/target/vs-ai-native-local` se eliminan tras conservar `postdeploy.log`; los cinco servicios desplegados permanecen activos.
