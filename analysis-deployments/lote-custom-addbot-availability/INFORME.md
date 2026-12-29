# Despliegue `custom-bot-availability`

## Cliente

- Base/respaldo: `4dca7d970a8cdf446784beec2e6a8bc7e0722833310d460e45c267df1044bc27`.
- Instalado en Steam y `client-patched`: `2340c242af49d6b0acd148c940ef8bef49ed96787efafdb78c89c2f89b5e7f11`.
- Respaldo: `client-patched/ParagonClient-Win64-Shipping-before-custom-bot-availability.exe`.
- Servidor: `bc4aa069…`, sin cambios ni reinicios.

Cambio exacto:

```text
VA 0x14145ca01 / RVA 0x145ca01 / raw 0x145c001
74 40 -> 90 90
```

El modo reproducible es `patch_client --unlock-custom-bot-availability`, exige base4dca y ventana completa de38 bytes. Se preservaron tamaño107014536, `.oprev`, `.oplog`, cabeceras y todos los demás bytes. `cmp -l` mostró únicamente las posiciones21348354/21348355 (1-based), valores octales164/100→220.

## Alcance

AddBot consultaba directamente ProductClientData y descartaba los seis héroes nativos antes de enviar `slotchangebot`. Este NOP permite evaluar esos seis en el cliente local; conserva la eliminación posterior por solapes. También omite Product Banned únicamente en este callsite. No añade otros héroes, no acepta `bot_hero_id:0` ni cambia servidor.

## Validación

- `cargo fmt --all -- --check`: PASS.
- `cargo test --offline`: PASS; 0 tests existentes, 0 fallos.
- `cargo build --offline --bin patch_client`: PASS.
- Base incorrecta, idempotencia, flags incompatibles y ventana alterada rechazados por la integración.
- Diff exacto2, dos generaciones idénticas, hashes instalados repetidos.

Candidato/manifiesto: `server/target/agent-custom-addbot-patch/`. Informe técnico: `analysis-match-start/agent-custom-addbot-patch/INFORME.md`.

## Prueba pendiente

Crear sala Custom → Agregar bots. Capturar `custom_ls_slotchangebot` y verificar team/slot/hero/position. Si llega `bot_hero_id:0`, investigar `InitBotUI_BP`; no aceptar cero ni sustituirlo en servidor. Si llega ID válido, comprobar ACK/push, bot visible y luego gamestart/viaje/IA por separado.

Rollback: con el juego cerrado, restaurar el respaldo4dca sobre Steam y `client-patched`. No revertir servidor ni lobby.
