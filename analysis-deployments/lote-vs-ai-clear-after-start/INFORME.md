# VSIA: limpieza posterior al inicio de sala

Fecha: 2026-12-31. **Fuente + Protocolo + Desplegado; pendiente V del aviso de sala al volver al lobby.**

## Causa y corrección

`custom_ls_gameStart_Not` marca `manager+0x1f1=1` (`0x141468b50:743-745`). `mm_server_full` lo limpia (`0x141468b50:936-938`) y también cancela el temporizador de espera (`0x141507050:3307-3340`).

Cuando ambos campos iban en la misma notificación, el despachador procesaba primero matchmaking y después la sala, por lo que el inicio volvía a marcar el estado después de limpiarlo. La limpieza ahora viaja como **segundo mensaje independiente**, `{"mm_server_full":true}`, inmediatamente después del inicio. La secuencia final es:

1. `custom_ls_gameStart_Not` con la sala preparada y `UseDediServer:false`.
2. `mm_server_full:true`, sin `Protocol`, para limpiar el estado después del inicio.

No hay `force_join`, cambios de roster ni cambios de gameplay/dedicado OFF.

## Validación y despliegue

- Cargo fmt/test offline y builds debug/release: PASS.
- TCP aislada y postdeploy: **3/3**. Tipos3/9 reciben inicio y limpieza posterior en ese orden; OFF conserva `force_join` sin el marcador.
- `matches.json`: `0c491cc162ef9b190a0a6a8bda05fdc38ac049af3c10b0123e6e2fbd346eb713`, sin cambios.

| Elemento | SHA-256 |
|---|---|
| `server/src/rooms.rs` | `187c3dd990d1f1995b70ea336faf81f7bb3f7df4542f0220e81a6d8bc55f3337` |
| Debug desplegado | `8a730fc0f2e498918b7324a02ffe5a166512451c1aef771fba335687d96522e6` |
| Release desplegado | `5fcf688589e1cf030b1c000d034675b248b2f5c9b6f80b237f84be87a33e70e3` |
| Respaldo debug anterior | `762b045563c4fc185581cd60846e060a5b48e03fdc2aba99b00985291d76827c` |
| Respaldo release anterior | `391fbc9b71b04972a31638283571339b3b3dd501e8ba2a5f3d4b1a4b816efa13` |

Respaldos: `server/backups/overprime-local-server-before-vs-ai-clear-after-start-{debug,release}.exe`.

Servicios: CDN `bash-6o31y28r`, login `bash-ibhzkb5w`, frontal `bash-swuufk4d`, UDP `bash-24x2wxrq`, ping `bash-94z2pshu`.

## Prueba y rollback

Jugar una sesión VSIA, salir al lobby y comprobar que «ya estás participando en una partida personalizada» no reaparece. La ausencia de «Conexión en espera» y el combate ya tienen V positiva; conservar ambos.

Rollback: restaurar `before-vs-ai-clear-after-start`; para retirar toda la adaptación usar `before-vs-ai-native-local`. Temporales bajo `server/target/vs-ai-clear-after-start` se eliminan tras conservar `postdeploy.log`.
