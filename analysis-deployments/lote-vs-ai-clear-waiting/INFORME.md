# VSIA: limpieza del aviso de espera

Fecha: 2026-12-31. **Fuente + Protocolo + Desplegado; pendiente sólo V del aviso.**

## Evidencia y cambio

La partida local ya fue validada visualmente por el usuario, pero «Conexión en espera» seguía apareciendo durante draft y juego.

La revisión nativa existente demuestra que `mm_server_full`, en `0x141507050:3307-3340`, cancela el temporizador y limpia los estados de búsqueda. El aviso `UI.Connection_Check_Waiting` procede del temporizador `0x1415035a0 → 0x141503040`.

`native_vs_ai_game_start` añade `"mm_server_full":true` a la aceptación local. No se incluye `force_join`, no cambia la sala preparada ni el gameplay y no se toca `gamestart_standalone` ni el camino dedicado OFF.

## Validación y despliegue

- Cargo fmt/test offline y builds debug/release: PASS.
- TCP real aislada y postdeploy: **3/3**. Tipos3/9 llevan `mm_server_full:true`, sala preparada idéntica a la aceptada y roster5v5. OFF conserva `force_join` y no lleva el marcador.
- `matches.json` permanece `0c491cc162ef9b190a0a6a8bda05fdc38ac049af3c10b0123e6e2fbd346eb713`.

| Elemento | SHA-256 |
|---|---|
| `server/src/rooms.rs` | `17af4304a3269ff433de9c763798a916ef09264628af16e932f92132c2294d4c` |
| Debug desplegado | `762b045563c4fc185581cd60846e060a5b48e03fdc2aba99b00985291d76827c` |
| Release desplegado | `391fbc9b71b04972a31638283571339b3b3dd501e8ba2a5f3d4b1a4b816efa13` |
| Respaldo debug anterior | `b5903a0131d069db9f6ee873e7a8daf4d10b8e15b33112d5a6b2328c2d9c8a2a` |
| Respaldo release anterior | `9f22f4708188dd8913b1cce6e28cc5310e92ba80605a03d0ed01aff461194b37` |

Respaldos: `server/backups/overprime-local-server-before-vs-ai-clear-waiting-{debug,release}.exe`.

Servicios: CDN `bash-uznufdk1`, login `bash-uz8g5ukm`, frontal `bash-4f831fpm`, UDP `bash-x22uf3a4`, ping `bash-7bkoi3lk`.

## Prueba final y rollback

Repetir una sesión VSIA y comprobar que el aviso ya no aparece durante draft ni partida, conservando inicio/draft/combate. Sólo después de esa confirmación se publica en GitHub.

Rollback: restaurar `before-vs-ai-clear-waiting` con servicios detenidos. Temporales bajo `server/target/vs-ai-clear-waiting` se eliminan tras conservar `postdeploy.log`.
