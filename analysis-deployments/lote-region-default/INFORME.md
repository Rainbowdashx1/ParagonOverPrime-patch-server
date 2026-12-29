# Despliegue `region-default`

## Corte instalado

- Fecha: 2026-12-28.
- Fuente: `server/src/overprime.rs`, SHA-256 `30f91d4570872c2a85c716dd9d1ec091cbec8a1005dc534ca141e33a1152f378`.
- Debug anterior: `36890016170b68ac1dcbf01affee144092d04162e78e7067885f625b71ae5abc`.
- Debug instalado: `dcd71e3d507ae863acaf9a159b5332fb1f196e8e85374c9f10af63bfcd241822`.
- Release anterior: `f57bf0703ead52fc1afa0e2b5f4ada70b209a692618b6ec52eca2b8545e3d182`.
- Release instalado: `6fa50446c0219b68913698d1e4fb9521a7d8aff2e3c35d2c0c6ef7e4842adc00`.
- Cliente: `4dca7d970a8cdf446784beec2e6a8bc7e0722833310d460e45c267df1044bc27`, sin cambios.

Respaldos:

- `server/backups/overprime-local-server-before-region-default-debug.exe` = `36890016…`.
- `server/backups/overprime-local-server-before-region-default-release.exe` = `f57bf070…`.

## Cambio

En `user_region_setting_request` correlacionado, únicamente `region:""` se convierte en `Local`. Cualquier valor no vacío se conserva. Se mantienen `ack=pid`, `s_result:true`, silencio para la copia sin PID, lobby/inventario, party único y el resto de protocolos.

La política corresponde al catálogo Local-only actual. Ghidra cerró que el ACK escribe la región global y que `mm_request` exige una región deseada con longitud suficiente; el ACK no garantiza la propagación global→deseado en `MatchClientData+0xf8`. Este lote no declara habilitar el botón VS IA ni una partida.

## Validación previa

Desde `server/`:

```text
cargo fmt --all -- --check: PASS
cargo test --offline --target-dir target/deploy-region-default: PASS; 0 tests existentes, 0 fallos
cargo build --offline --target-dir target/deploy-region-default: PASS
cargo build --offline --release --target-dir target/deploy-region-default: PASS
```

La sonda aislada previa pasó welcome, enter_server, inventario41/227/58, lobby/party y todos los casos de región. Detalle: `analysis-lobby-data/agent-region-default/INFORME.md`.

## Servicios reiniciados

| Servicio | Tarea | PID de tarea | Configuración |
|---|---|---:|---|
| CDN | `bash-guv43fbo` | 12532 | `127.0.0.1:18080` |
| Login | `bash-s2imsmns` | 20420 | `127.0.0.1:19000`, anuncia19001 |
| Frontal | `bash-wvy02y9j` | 12996 | `127.0.0.1:19001`, `--skip-tutorial --custom-standalone` |
| UDP | `bash-aume30px` | 9104 | `127.0.0.1:7777`, equipos/seed/skip/rule0 |
| Ping | `bash-5w3l816j` | 716 | `127.0.0.1:27760` |

El cliente estaba cerrado antes del reemplazo. Se conservaron argumentos, plantillas y estado. No se editó `responses*`, `state`, el cliente ni lanzadores.

## Postdeploy

Sonda Rust/std temporal contra el frontal real `127.0.0.1:19001`, GUID sintético `000000000000000018F556DF569AA318`:

```text
PASS welcome Rijndael/session key+iv
PASS enter_server result0 + login_load_ok
PASS inventory41/227/58 + user_equip_not
PASS lobby Local completo; exactamente un party_info tras el primer lobby
PASS segundo lobby sin duplicar party
PASS request vacío sin pid: silencio750ms
PASS "" -> Local; Local -> Local; CONTROL -> CONTROL; ack=pid y s_result=true
POSTDEPLOY PROTOCOL PASS: all checks succeeded against 127.0.0.1:19001
```

Captura: `captures/front/1798439143436-0-127.0.0.1_54301-packets.jsonl`, SHA-256 `0634d947d323f8f7e7d1be4db71ea3085b867986a79e44c9f88e0a002388e9ff`.

No se enviaron mm_request, equipamiento, tutorial/checkpoint ni escrituras durables. Los hashes instalados se repitieron después de la sonda y coinciden. Los targets de sonda fueron eliminados.

## Límites y siguiente prueba

- **Desplegado/P:** región por defecto y compatibilidad de lobby/inventario/party.
- **Sin V nueva:** texto, enabled del botón, selector de región, mm_request y partida requieren sesión manual.
- Si un roomlist posterior usa `Local` pero el placeholder o el deseado siguen vacíos, investigar propagación `my_profile`/UI al setter `0x141500b00`, no repetir party.
- Custom conserva `--custom-standalone`, pero el popup previo a `custom_ls_create` sigue siendo otro bloqueo bajo `analysis-match-start/agent-custom-disabled-gate/`.
- No hay V de viaje, bots, spawn, IA, habilidades o daño.

Rollback: detener los cinco servicios, restaurar los dos respaldos `before-region-default` en debug/release y reiniciar con los argumentos anteriores. No restaurar binarios históricos b450/8c82 para este lote.
