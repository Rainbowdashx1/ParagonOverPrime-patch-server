# Despliegue `custom-standalone`

## Corte

- Servidor debug anterior: `4e54578e7b93e5c5e8f9e5c00d3355431eba7a9e51e31c4703eb9dfb470d874a`.
- Servidor debug instalado: `b4506c1462536e57a8b7ab1de7c66bb23bf9806c8a142a4944080d6cf9b54bb0`.
- Servidor release instalado: `0493c1c2715bf3ff6b0a7c81a9f4d673c2ca7dc6989d606f7306a00f8f4bd1e5`.
- Cliente: `52adeea1…`, sin cambios en este despliegue.
- Respaldo servidor anterior: `server/backups/overprime-local-server-before-custom-standalone.exe`, SHA `4e54578e…`.

## Alcance

El frontal se reinició con `--custom-standalone`. La opción también está disponible en los lanzadores mediante `OVERPRIME_CUSTOM_STANDALONE=1`.

En una sala Custom Agolith de un humano:

- `custom_ls_slotchangebot` añade/actualiza un bot explícito.
- `custom_ls_slotdeletebot` lo elimina.
- Se validan host, equipos, slots, posiciones, héroe y capacidad.
- `custom_ls_gamestart` conserva el `gameWaitRoom` y bots, responde `UseDediServer:false` y no emite `force_join` ni directiva dedicada.
- No se añade `?listen`; esta fase es standalone de un humano.
- El modo dedicado existente permanece como comportamiento por defecto cuando la opción está desactivada.

El binario también incluye las integraciones offline previamente validadas de bots dedicados y Pawn de 227 selecciones. La configuración dedicada activa sigue con un humano y cero bots; no se instaló la configuración de cinco enemigos.

## Validación

- `cargo fmt --check`, `cargo test --offline`, builds debug/release aislados y estándar: correctos.
- La batería aislada del agente terminó con `ALL CUSTOM STANDALONE PROBES PASSED`.
- Sonda TCP cifrada contra el frontal desplegado 19001:
  - inventario 41/227/58 y `user_equip_not`;
  - creación de sala `LV_Agolith_P`;
  - bot enemigo Grux 1006, skin base 1006001, Jungle5;
  - ACK de gamestart y push `UseDediServer:false`;
  - `gameWaitRoom` conserva el bot;
  - ausencia de `force_join` y de cambios en `matches.json`.

Resultado exacto:

```text
PASS deployed Custom standalone: inventory41/227/58; room+bot Grux/Jungle; start UseDediServer=false; no force_join/directive
```

La primera versión de la sonda esperaba el room dentro del ACK; el servidor lo envía como push separado. Se corrigió el harness y se repitió la prueba completa. Fuentes/EXE/PDB de sondas eliminados.

## Servicios

- CDN: `bash-u9svi2h1`, PID 10396.
- Login: `bash-psl7a67q`, PID 10672.
- Frontal: `bash-muwhfbew`, PID 5248, con `--custom-standalone`.
- UDP: `bash-vfm3q6r5`, PID 4040, con equipos/seed/skip/rule 0.
- Ping: `bash-px260mrj`, PID 17992.

## Prueba visual pendiente

1. Entrar en Partida personalizada y crear una sala en `LV_Agolith_P`.
2. Añadir al menos un bot al equipo enemigo; para el primer control, Grux/Jungle si la UI lo permite.
3. Iniciar y separar visualmente: viaje/carga, draft, Activated90, spawn, movimiento, habilidades y daño.

La evidencia estática conecta Custom standalone con `SpawnUnit -> Possess -> ReceivePossess -> BehaviorTree`, pero el usuario aún no ha confirmado viaje, bots ni combate. No etiquetar esta prueba como VSIA ni como partida rápida.

## Rollback

Detener los servicios, restaurar `server/backups/overprime-local-server-before-custom-standalone.exe` en `server/target/debug/overprime-local-server.exe` y reiniciar sin `--custom-standalone`. Conservar las plantillas compatibles del mismo corte. El cliente no necesita cambios para este rollback.
