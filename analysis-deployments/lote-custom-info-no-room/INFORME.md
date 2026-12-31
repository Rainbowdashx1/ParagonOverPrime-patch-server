# `custom_ls_info`: ausencia de sala sin error

Fecha: 2026-12-31. **Fuente + Protocolo + Desplegado; pendiente V del aviso al entrar/volver al lobby.**

## Causa y corrección

El usuario veía «Ya está participando en una partida personalizada» al iniciar el juego y al volver de cualquier modo. Las capturas mostraban `custom_ls_info result:1` sin membresía activa. La función nativa `0x141436ee0` procesa cualquier `result>0` mediante `0x1414605b0`, constructor del error, mientras que `result:0` sigue la ruta normal.

`RoomService::info` ahora responde, únicamente cuando no hay sala actual:

```json
{"Protocol":"custom_ls_info","ack":PID,"result":0}
```

No crea una sala ficticia ni añade `gameWaitRoom`. Si existe una sala real, conserva exactamente la respuesta completa anterior. VSIA mantiene la sala preparada y la limpieza posterior `mm_server_full`.

## Validación y despliegue

- Cargo fmt/test offline y builds debug/release: PASS.
- TCP aislada y postdeploy: `custom_ls_info` inicial `result:0` sin `gameWaitRoom`; create `result:0`; info de sala existente conserva su ID; leave `result:0`; info posterior vuelve a `result:0` sin sala.
- `matches.json`: `0c491cc162ef9b190a0a6a8bda05fdc38ac049af3c10b0123e6e2fbd346eb713`, sin cambios.

| Elemento | SHA-256 |
|---|---|
| `server/src/rooms.rs` | `30c3a96cce9c893ba8fc4f40f6421b2605650f1d9cd320ffda2a0e8af71024b6` |
| Debug desplegado | `16463d8b614011e8f6bd368178649afb2ede014d1485dc5bc5f94c983095d3a0` |
| Release desplegado | `e45947612b615f24b500960e971f866cf3ef4151d74628eeed805141d5a9acd9` |
| Respaldo debug anterior | `8a730fc0f2e498918b7324a02ffe5a166512451c1aef771fba335687d96522e6` |
| Respaldo release anterior | `5fcf688589e1cf030b1c000d034675b248b2f5c9b6f80b237f84be87a33e70e3` |

Respaldos: `server/backups/overprime-local-server-before-custom-info-no-room-{debug,release}.exe`.

Servicios: CDN `bash-3cq12180`, login `bash-xksp9jae`, frontal `bash-hbplv5mv`, UDP `bash-zuwbxuyj`, ping `bash-pbbpkqcj`.

## Prueba y rollback

Entrar al juego/lobby y volver de una partida: el aviso de partida personalizada no debe aparecer. VSIA y el aviso «Conexión en espera» ya tienen V positiva y deben conservarse. Publicar en GitHub después de esta comprobación visual.

Rollback: restaurar `before-custom-info-no-room`; para retirar la adaptación VSIA usar `before-vs-ai-native-local`. Temporales bajo `server/target/custom-info-no-room` eliminados tras conservar `postdeploy.log`.
