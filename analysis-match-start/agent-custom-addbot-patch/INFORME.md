# Integración selectiva de disponibilidad AddBot Custom

**Etiquetas: Fuente y artefacto de prueba no desplegado.** Se integró `--unlock-custom-bot-availability` en el patcher y se generó un cliente candidato. El orquestador debe realizar la instalación y la validación posterior.

## 1. Entregables

| Elemento | Ruta | SHA-256 |
|---|---|---|
| Fuente modificada | `server/src/bin/patch_client.rs` | `fd35f4ab1fab65ffcc6743533880d59b8b4be93a259c924d3924540d27de2a70` |
| Cliente base leído | `client-patched/ParagonClient-Win64-Shipping.exe` | `4dca7d970a8cdf446784beec2e6a8bc7e0722833310d460e45c267df1044bc27` |
| Candidato conservado | `server/target/agent-custom-addbot-patch/ParagonClient-Win64-Shipping-custom-bot-availability.exe` | `2340c242af49d6b0acd148c940ef8bef49ed96787efafdb78c89c2f89b5e7f11` |
| Manifiesto conservado | `server/target/agent-custom-addbot-patch/manifest.txt` | `9562f98c4a928b36b278c5a53783dfb30fe124d5cea565e3ffeb8391dcc09734` |
| Este informe | `analysis-match-start/agent-custom-addbot-patch/INFORME.md` | Documentación de la tarea |

Base y candidato miden ambos **107014536 bytes**. El binario `patch_client.exe` usado para generarlo tuvo SHA-256 `d4cbd50256bb80db174597127e248eec27a814bd77c6c07f6ecefdab81175267`; pertenece al target temporal y no forma parte del despliegue.

No se modificó `client-patched`, Steam, `server/src/rooms.rs`, `server/src/overprime.rs`, binarios de servidor, plantillas ni documentación compartida. No se ejecutó juego/UI ni se instaló software.

## 2. Implementación en `patch_client.rs`

Puntos principales:

- Constantes de base, ventana y parche: `server/src/bin/patch_client.rs:277-299`.
- Flag en configuración, parser y dispatch: `patch_client.rs:326`, `:349`, `:574`, `:603`, `:633`.
- Usage inline en `print_help()`: `patch_client.rs:659` y `:680`.
- Rechazo de flags incompatibles: `patch_client.rs:2404-2427`.
- Validación PE32+/VA/RVA/raw y `.text/.oprev/.oplog`: `patch_client.rs:2429-2549`.
- Aplicación y verificación del modo: `patch_client.rs:2551-2633`.

Uso añadido:

```text
patch_client --input CONTENT_UNLOCKED.exe --output CUSTOM_BOT_AVAILABILITY.exe --unlock-custom-bot-availability [--overwrite]
```

El modo admite únicamente `--input`, `--output` y `--overwrite` además de su flag. Rechaza las demás opciones de CDN, login, instalación, colección, probes, ownership, Karma y visibilidad.

### Precondiciones obligatorias

1. Ventana completa de 38 bytes en `VA 0x14145c9e1..0x14145ca06`, raw `0x145bfe1..0x145c006`:

```text
E8 CA 14 09 00 84 C0 0F 94 C3 41 83 E6 FE 48 8B
4C 24 28 48 85 C9 74 06 E8 22 7D 84 00 90 84 DB
74 40 48 63 5F 08
```

2. SHA-256 de entrada exactamente:

```text
4dca7d970a8cdf446784beec2e6a8bc7e0722833310d460e45c267df1044bc27
```

No se acepta ningún otro hash como base. El PE original `6b1abb00…` se usa en las pruebas como control rechazado, no como base alternativa.

3. PE32+ con `ImageBase=0x140000000`, diez secciones y layout esperado de `.text`, `.oprev` y `.oplog`. Se comprueba desde las cabeceras:

```text
VA  0x14145ca01
RVA 0x145ca01
raw 0x145c001
```

4. Si la ventana ya contiene los dos NOP, devuelve `custom bot availability is already unlocked; refusing idempotent update`.

### Escritura y verificación

La única mutación es:

```text
raw 0x145c001 / VA 0x14145ca01 / RVA 0x145ca01: 74 -> 90
raw 0x145c002 / VA 0x14145ca02 / RVA 0x145ca02: 40 -> 90
```

Antes de escribir la salida, el modo vuelve a validar la ventana parcheada y las cabeceras, exige tamaño constante y recorre el archivo completo comprobando que haya exactamente dos diferencias dentro de ese rango. La salida imprime `mode`, `original_sha256`, `patched_sha256`, offsets/VA/RVA, `changed_positions=2` y `output`.

## 3. Generación del candidato

Comando ejecutado desde la raíz del proyecto:

```bash
server/target/agent-custom-addbot-patch/cargo-target/debug/patch_client.exe \
  --input client-patched/ParagonClient-Win64-Shipping.exe \
  --output server/target/agent-custom-addbot-patch/ParagonClient-Win64-Shipping-custom-bot-availability.exe \
  --unlock-custom-bot-availability
```

Resultado, código 0:

```text
mode=unlock_custom_bot_availability
original_sha256=4dca7d970a8cdf446784beec2e6a8bc7e0722833310d460e45c267df1044bc27
patched_sha256=2340c242af49d6b0acd148c940ef8bef49ed96787efafdb78c89c2f89b5e7f11
filter_window_raw_offset=0x145bfe1
filter_window_va=0x14145c9e1
custom_bot_branch_raw_offset=0x145c001
custom_bot_branch_va=0x14145ca01
custom_bot_branch_rva=0x145ca01
changed_positions=2
```

`manifest.txt` registra rutas, hashes de fuente/base/candidato, tamaños, ventana original y parcheada, las dos diferencias individuales y preservación de secciones.

## 4. Build y pruebas offline

Desde `server/`:

```bash
rustfmt --edition 2024 src/bin/patch_client.rs
cargo fmt --all -- --check
CARGO_TARGET_DIR='C:/Users/Pablo/overprime-revival/server/target/agent-custom-addbot-patch/cargo-target' \
  cargo test --offline
CARGO_TARGET_DIR='C:/Users/Pablo/overprime-revival/server/target/agent-custom-addbot-patch/cargo-target' \
  cargo build --offline
```

Resultados finales:

- `cargo fmt --all -- --check`: código 0.
- `cargo test --offline`: código 0; lib, main, `patch_client` y doc-tests, todos `ok`. El crate contiene 0 pruebas unitarias; no se añadieron archivos de tests al proyecto.
- `cargo build --offline`: código 0.
- Un `cargo check --offline --bin patch_client` preliminar también terminó con código 0.
- El primer `cargo fmt --check` mostró únicamente formato pendiente en las líneas nuevas. Se aplicó `rustfmt` sólo al archivo asignado; la comprobación final anterior ya incluye el resultado formateado.

## 5. Verificación independiente del candidato

Se compiló una sonda Rust `std` temporal dentro del target de la tarea. Leyó base y candidato, parseó DOS/PE32+, secciones e ImageBase, y creó una copia con un byte alterado de la ventana para el caso negativo.

```bash
rustc --edition=2021 verify_candidate.rs -o verify_candidate.exe
./verify_candidate.exe BASE.exe CANDIDATE.exe unexpected-window.exe
```

Salida real, código 0:

```text
PASS exact diff: raw 0x145c001 74->90, raw 0x145c002 40->90; count=2; size=107014536
PASS full 38-byte window: VA 0x14145c9e1..0x14145ca06; only JZ bytes changed
PASS PE32+: ImageBase=0x140000000; VA=0x14145ca01 RVA=0x145ca01 raw=0x145c001
PASS headers: 10 section headers identical; .oprev=1 .oplog=1 preserved
PASS unexpected-window fixture created under task target
ALL INDEPENDENT CANDIDATE CHECKS PASSED
```

Esto verifica tamaño, diff completo, ventana y cabeceras sobre los archivos entregados. Las diez cabeceras de sección son idénticas y todos los bytes fuera de `0x145c001..0x145c002` son iguales.

## 6. Rechazos y controles de CLI

Cada caso negativo se ejecutó con el patcher compilado, se exigió código distinto de cero y se comprobó que no apareciera el archivo de salida.

| Caso | Resultado real |
|---|---|
| Entrada = candidato ya parcheado | `custom bot availability is already unlocked; refusing idempotent update` |
| Entrada = PE original `6b1abb00…` | `unexpected custom-bot-availability input SHA-256: 6b1abb…; expected 4dca7d97…` |
| Byte alterado dentro de la ventana | `custom bot availability 38-byte filter window bytes do not match the required value` |
| `--unlock-custom-bot-availability --unlock-karma` | Rechazo: el modo no acepta otra opción de parche |
| `--unlock-custom-bot-availability --cdn-url …` | Mismo rechazo de flags incompatibles |
| Salida existente sin `--overwrite` | `output already exists; pass --overwrite to replace it` |

Controles positivos adicionales:

- Se generó dos veces `overwrite.exe` usando `--overwrite`, la segunda vez con salida ya existente. Ambas ejecuciones devolvieron el hash `2340c242…` y `changed_positions=2`.
- `cmp -s` entre esa salida y el candidato conservado terminó con código 0.
- El `--help` del binario compilado contiene tanto la nueva línea de uso como la exigencia de la ventana de 38 bytes; dos comprobaciones de cadena terminaron con código 0.

## 7. Alcance funcional y límites

- El NOP permite que entren los seis candidatos nativos ya identificados: **Sparrow 1009, Sevarog 1010, Belica 1019, Grux 1006, Twinblast 1002 y Kallari 1005**.
- Countess 1027 sigue fuera del bucle; el candidato no habilita los otros 35 héroes ni amplía arrays/capacidades.
- `0x1419abfe0` conserva la eliminación de héroes ya presentes en los `RoomPlayer` del equipo y el rechazo por lista agotada.
- El rechazo **Product Banned queda omitido sólo en este callsite** del inicializador. No se cambia globalmente `IsHeroDisabledOrBanned`, `IsDisabled`, `IsBanned`, `HasHero`, ProductClientData o colección.
- `.oprev`, `.oplog`, los parches de ownership/Karma/visibilidad y todos los demás bytes se conservan.
- **`bot_hero_id:0` sigue pendiente de captura.** El slot vacío inicializa héroe/posición a cero y el click no crea un default propio. Si tras instalar aparece cero, debe investigarse `Slot_Custom_Player.InitBotUI_BP` o el escritor UI correspondiente; no se debe aceptar cero en el servidor ni sustituirlo por un héroe impuesto.
- No hay validación visual, request real, ACK/roster, gamestart, spawn ni IA posterior al candidato. Compilar y verificar bytes no demuestra esos pasos.

La evidencia y la cadena nativa están en `analysis-match-start/agent-custom-addbot-availability/INFORME.md`.

## 8. Handoff al orquestador

1. Conservar y recoger:
   - `server/target/agent-custom-addbot-patch/ParagonClient-Win64-Shipping-custom-bot-availability.exe`.
   - `server/target/agent-custom-addbot-patch/manifest.txt`.
2. Antes de instalar, exigir que el cliente desplegado de partida siga siendo `4dca7d97…`, crear su respaldo y repetir la comparación completa con el candidato: hash `2340c242…`, tamaño `107014536` y exactamente dos diferencias en `0x145c001/0x145c002`.
3. Instalar el candidato en una transacción coordinada. El modo vuelve a rechazar una segunda aplicación sobre el candidato.
4. En la V manual, crear sala Custom y pulsar AddBot; capturar primero `custom_ls_slotchangebot` y revisar `bot_hero_id`/`bot_position` antes de cualquier cambio adicional.
5. Si el request contiene un HeroID real, validar ACK `result:0`, push `gameWaitRoom`, equipo/slot y después, por separado, gamestart/viaje/spawn/IA.

## 9. Limpieza

Se eliminaron `cargo-target/`, `overwrite.exe`, `unexpected-window.exe`, la sonda Rust y sus EXE/PDB. Las comprobaciones `test ! -e` de esos seis artefactos terminaron con código 0. `server/target/agent-custom-addbot-patch/` contiene únicamente el candidato y `manifest.txt`; sus hashes finales vuelven a ser `2340c242…` y `9562f98c…`, respectivamente.

El cliente base `client-patched/ParagonClient-Win64-Shipping.exe` conserva al cierre el SHA-256 `4dca7d97…` y tamaño `107014536`. Cargo, rustc, patcher y sondas terminaron en primer plano; no se crearon tareas background persistentes ni se detuvieron servicios. El árbol no contiene `.git`, por lo que no se usó `git status` para la revisión de archivos.
