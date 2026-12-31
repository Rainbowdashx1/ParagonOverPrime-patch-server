# VSIA: sala preparada antes de `mm_matched`

Fecha: 2026-12-31. **Fuente + Protocolo + Desplegado; pendiente V.**

## Problema y ajuste

La primera adaptación llegó a `ls_add`, pero no avanzó a `state 10`. Completar los equipos no corrigió ese corte. La secuencia Custom jugable preparaba y actualizaba la sala antes del Start; esta adaptación entrega ahora `gameWaitRoom` al validar `mm_request`, antes de `mm_matched`, y conserva esa misma instancia dentro de `PendingMatch` hasta `mm_accept`.

No se simulan ACK de `custom_ls_gamestart`, membresías ni salas persistentes. La ruta Custom normal y la dedicada OFF permanecen intactas. La sala preparada contiene humano+cuatro aliados contra cinco enemigos, con los IDs/carril ya documentados en `lote-vs-ai-full-roster`.

## Validación

- Cargo fmt/test offline y build debug/release: PASS.
- TCP aislada y postdeploy, tipos3 y9 más control dedicado3: **3/3 PASS**.
- Se comprobó presencia y contenido de `gameWaitRoom` antes de `mm_matched`, roster5v5 y que la sala de `mm_accept` sea exactamente igual a la preparada.
- OFF no recibe actualización temprana y conserva `force_join` con el tipo correcto.
- `matches.json`: `0c491cc162ef9b190a0a6a8bda05fdc38ac049af3c10b0123e6e2fbd346eb713`, sin cambios.

| Elemento | SHA-256 |
|---|---|
| `server/src/rooms.rs` | `bbd2d800f8beb6ed0bf90e7b9cf68794dd3b6149fbea2be10e15c5f48f9b95bd` |
| Debug desplegado | `b5903a0131d069db9f6ee873e7a8daf4d10b8e15b33112d5a6b2328c2d9c8a2a` |
| Release desplegado | `9f22f4708188dd8913b1cce6e28cc5310e92ba80605a03d0ed01aff461194b37` |
| Respaldo debug anterior | `ad8de540f788d88fd9b2557cf014f05e72178bc7ff09bbf3b7097f440180219b` |
| Respaldo release anterior | `253bde66cadc558ad3d5a10be28ee876d4756bab569df9b2d09a9d9c7a9e90ac` |

Respaldos: `server/backups/overprime-local-server-before-vs-ai-prepared-room-{debug,release}.exe`.

Servicios: CDN `bash-v7j1c0ci`, login `bash-02q4bp3j`, frontal `bash-yt0cebk3`, UDP `bash-tovzapuc`, ping `bash-5y6kbrcj`. Controles aislados detenidos.

## Prueba y rollback

Cerrar la sesión anterior y repetir Jugar → Batalla contra la IA → Jugar/Aceptar una vez. Reportar mapa, `state`/draft, spawn, bots, movimiento, habilidad y daño. GitHub queda pendiente de V completa.

Rollback: restaurar `before-vs-ai-prepared-room` con servicios detenidos; para retirar toda la adaptación usar `before-vs-ai-native-local`. Temporales bajo `server/target/vs-ai-prepared-room` se eliminan tras conservar `postdeploy.log`.

## Primera validación visual parcial

El usuario confirmó posteriormente: «ya entré y se inició la partida». La captura de esa misma sesión registra `ls_add` seguido de `ls_update_state` **10, 20, 25, 50, 70, 80 y 90**, además del héroe1038. Es V positiva de entrada/inicio y C de draft/Activated. El usuario también reporta «Conexión en espera» intermitente durante draft y partida; se conserva como incidencia visual pendiente. Quedan pendientes confirmación de control, presencia y comportamiento de bots, movimiento, habilidades y daño; GitHub permanece pendiente de esa validación completa.

`server/target/vs-ai-prepared-room` fue eliminado después de conservar el log; los cinco servicios permanecen activos durante la prueba del usuario.
