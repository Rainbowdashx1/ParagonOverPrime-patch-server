# Valor Local para `user_region_setting_request` con región vacía

## Objetivo y resultado

Corregir en fuente el defecto independiente por el que un request correlacionado con `region:""` recibía otro `region:""`. La política local autorizada es responder `region:"Local"` únicamente cuando la cadena solicitada está vacía y conservar exactamente cualquier cadena no vacía.

- **Fuente:** cambio mínimo preparado en `server/src/overprime.rs:405`.
- **Protocolo:** superado contra el binario candidato mediante TCP real cifrado en loopback, incluidos welcome, enter_server, inventario, lobby, party y los casos de región solicitados.
- Producción fuente modificada exclusivamente en `server/src/overprime.rs`; este informe es el único archivo documental creado.
- Corte de validación y limpieza: `2026-12-28T03:13:46-03:00`.
- Corte inicial: el cambio quedó preparado para integración coordinada y el frontal activo continuaba con el binario anterior. La sección final **Desplegado/postdeploy** registra la instalación y validación posterior realizadas sobre ese corte.

## Evidencia

### Captura real

`captures/front/1798435621850-1-127.0.0.1_53959-packets.jsonl` demuestra:

- Línea 8: lobby íntegro con `region_realms:[[1,"Local"]]`, `region_ips` sólo con `Local` y mapa Agolith.
- Línea 9: `party_info:[]`, `party_guid:-1` y `party_region:"Local"` inmediatamente después del lobby.
- Líneas 15–16: llegan primero `user_region_setting_request` sin `pid` y después la variante con `pid:267763296`, ambas con `region:""`.
- Línea 17: el servidor anterior responde `ack:267763296`, `s_result:true` y el defecto `region:""`.

La plantilla viva `server/responses-auto-join/lobby_request.json:9-14` ofrece únicamente `Local` en `region_realms` y `region_ips`. No se modificó.

### Recepción nativa

La investigación previa `analysis-lobby-data/agent-region/INFORME.md` respalda el sobre utilizado:

- `FUN_141522360` (`0x141522360`) comprueba la presencia de `s_result`, lo lee como booleano, lee `region` como cadena y copia esa cadena al estado interno.
- El thunk `0x141526c10` salta a `0x141522360`.
- `FUN_141a61cf0` correlaciona el callback por `ack`; por ello la respuesta usa exactamente `ack=pid`.
- La copia sin `pid` es fire-and-forget y no necesita respuesta propia.

`Local` para cadena vacía es la política local explícitamente autorizada en esta tarea. La evidencia nativa no determina una política oficial de selección de región ni un catálogo adicional.

## Diff y comportamiento

Se añadió una sola línea después de validar que `region` sea una cadena:

```diff
             let region = value
                 .get("region")
                 .and_then(|value| value.as_str())
                 .ok_or_else(|| "user_region_setting_request has no string region".to_string())?;
+            let region = if region.is_empty() { "Local" } else { region };
             Ok(RoomOutcome::new(vec![format!(
                 "{{\"Protocol\":\"user_region_setting_request\",\"ack\":{pid},\"s_result\":true,\"region\":{}}}",
                 json::quote(region)
```

Comportamiento resultante:

- Sin `pid`: retorno sin respuesta, igual que antes.
- Con `pid` y `region:""`: una respuesta con el mismo `ack=pid`, `s_result:true` y `region:"Local"`.
- Con `pid` y `region:"Local"`: se conserva `Local`.
- Con `pid` y cualquier cadena no vacía: se conserva exactamente esa cadena; el control de protocolo usó `CONTROL`.
- `party_info`, su inserción inmediata y única tras el primer lobby, las plantillas de lobby y los demás handlers no fueron modificados.

## Hashes

SHA-256 obtenidos con `sha256sum`:

| Artefacto | SHA-256 |
|---|---|
| `server/src/overprime.rs` antes del cambio | `27015e5a025edc5e934d44ec1cbafdce45ffdcff113742bf4b4baa3a78d249f2` |
| `server/src/overprime.rs` candidato | `30f91d4570872c2a85c716dd9d1ec091cbec8a1005dc534ca141e33a1152f378` |
| `server/target/agent-region-default/cargo/debug/overprime-local-server.exe` candidato | `3b1a964cad1107128995b08aafd8be412887b37607f28dd9f9e3a5d55c9c433f` |
| `server/target/debug/overprime-local-server.exe` activo, comprobado después de la prueba | `36890016170b68ac1dcbf01affee144092d04162e78e7067885f625b71ae5abc` |

El ejecutable candidato se eliminó durante la limpieza obligatoria; su hash queda registrado aquí. La fuente candidata permanece en `server/src/overprime.rs`.

## Validación estándar

Comandos ejecutados desde `server/`:

```bash
cargo fmt --check
CARGO_TARGET_DIR=./target/agent-region-default/cargo cargo test --offline
CARGO_TARGET_DIR=./target/agent-region-default/cargo cargo build --offline
```

Resultados reales:

- `cargo fmt --check`: éxito, sin diferencias.
- `cargo test --offline`: éxito; lib, main, `patch_client` y doc-tests terminaron con `0 passed; 0 failed`. El crate no tiene tests permanentes y no se añadieron.
- `cargo build --offline`: éxito; perfil dev terminado en 1,36 s tras la compilación de tests.
- No se descargaron dependencias ni contenido.

## Sonda TCP real aislada

### Construcción y aislamiento

Se creó temporalmente `server/target/agent-region-default/region_probe.rs`, usando únicamente Rust `std` y el crate local mediante su `rlib`. Se compiló y ejecutó con la forma:

```bash
rustc --edition=2024 target/agent-region-default/region_probe.rs \
  --extern overprime_local_server=target/agent-region-default/cargo/debug/liboverprime_local_server.rlib \
  -L dependency=target/agent-region-default/cargo/debug \
  -o target/agent-region-default/region_probe.exe

target/agent-region-default/region_probe.exe \
  target/agent-region-default/cargo/debug/overprime-local-server.exe \
  responses-auto-join \
  target/agent-region-default/probe-work
```

La primera compilación de la sonda falló con `E0529` porque un patrón de slice se aplicó directamente a `Vec<JsonValue>`. Se corrigió sólo la sonda temporal usando `realms.as_slice()` y se eliminó un import no usado. Ese intento no lanzó el candidato. La compilación y ejecución posteriores completaron todo el protocolo.

La sonda:

- Lanzó el ejecutable candidato como hijo aislado en `127.0.0.1:54251`, puerto libre obtenido mediante bind efímero.
- Configuró `127.0.0.1:54252` como endpoint de juego anunciado y no usado; no se abrió UDP ni otro servicio.
- Excluyó explícitamente `18080`, `19000`, `19001`, `7777` y `27760` al elegir ambos puertos.
- Usó las plantillas existentes en modo lectura, sin argumentos de archivos durables de tutorial, héroes o partidas.
- Limitó capturas y logs del hijo a `server/target/agent-region-default/probe-work`.
- Decodificó welcome inicial, descifró su `param`, validó `type:"Rijndael"` y comprobó que la clave/IV anunciadas fueran las de sesión.
- Envió y recibió los siguientes mensajes por TCP cifrado AES-256-CBC usando las funciones del crate local.
- Comprobó inventario, dos lobbies completos, un único party inmediatamente después del primer lobby, silencio tras el segundo lobby y silencio tras el request sin `pid`.
- Cerró el socket y detuvo/re-cogió el hijo; un guard de limpieza cubría también los errores.

### Salida completa exitosa

```text
PASS welcome: Rijndael handshake and advertised session key/iv
PASS enter_server: result=0 and login_load_ok over encrypted TCP
PASS inventory: ACK plus user_equip_not, heroes=41 skins=227 emotes=58
PASS lobby: complete Local-only response twice; exactly one party_info, immediately after first lobby
PASS no-pid empty region: no response during 750 ms
PASS empty region with pid: {"Protocol":"user_region_setting_request","ack":267763296,"s_result":true,"region":"Local"}
PASS explicit Local with pid: {"Protocol":"user_region_setting_request","ack":525528736,"s_result":true,"region":"Local"}
PASS nonempty control with pid: {"Protocol":"user_region_setting_request","ack":1491476224,"s_result":true,"region":"CONTROL"}
PASS isolation and cleanup: candidate stopped; bind=127.0.0.1:54251; advertised unused game endpoint=127.0.0.1:54252; captures=target/agent-region-default/probe-work\captures
PROTOCOL PASS: all agent-region-default checks succeeded
```

Esto valida **Protocolo** del candidato aislado. No es una prueba del frontal desplegado ni una validación visual.

## Archivos y limpieza

Archivos persistentes de esta tarea:

- `server/src/overprime.rs`: **Fuente**, una línea añadida.
- `analysis-lobby-data/agent-region-default/INFORME.md`: documentación de investigación, validación y handoff.

Artefactos temporales eliminados:

```bash
rm -rf -- target/agent-region-default
test ! -e target/agent-region-default
```

La comprobación posterior no encontró `server/target/agent-region-default/**`. Quedaron eliminados la fuente de la sonda, su EXE/PDB, el target Cargo, `rlib`, binarios candidatos, capturas, logs y estados temporales. Los resultados textuales se conservan en este informe.

La consulta final de procesos no encontró `region_probe`, `rustc` ni `cargo`. Los únicos procesos `overprime-local-server.exe` restantes fueron los cinco servicios originales (PID 19360, 7796, 3112, 6800 y 3772) ejecutando `server/target/debug/overprime-local-server.exe`. El frontal activo conservó PID 7796 y sus argumentos; no se desplegó, reinició ni detuvo ningún servicio activo.

No se modificaron plantillas, estado durable, cliente, lanzadores, documentos compartidos ni otros protocolos. No se ejecutó Paragon/UI ni se descargó contenido.

## Límites y handoff

- La corrección de región vacía está probada por protocolo en el candidato, pero todavía no está desplegada. El siguiente agente/orquestador debe integrar la fuente, reconstruir en una transacción coordinada y repetir la sonda postdeploy si instala el cambio.
- El binario candidato no se conserva; debe regenerarse desde la fuente cuyo hash figura arriba.
- Otra prueba visual mostró el botón VS IA bloqueado también con `Local`. Esta entrega corrige el defecto independiente de región vacía y no demuestra que habilite VS IA, matchmaking, viaje, bots o partida.
- No se ejecutó validación visual. Cualquier comprobación de UI corresponde a una prueba manual posterior y debe registrarse por separado.
- La política para cadena vacía es local y autorizada para esta tarea; la política del servidor original y otras regiones oficiales permanecen indeterminadas.

## Desplegado/postdeploy

### Despliegue verificado

El orquestador instaló posteriormente la corrección y reinició los servicios. Esta sección registra la validación posterior contra el frontal real, no contra un proceso lanzado por la sonda.

- Inicio de comprobación: `2026-12-28T03:23:47-03:00`.
- Limpieza y segundo hash: `2026-12-28T03:26:20-03:00`.
- Frontal identificado por el orquestador como task `bash-wvy02y9j`; proceso observado: PID `19976`.
- Ejecutable del proceso: `C:\Users\Pablo\overprime-revival\server\target\debug\overprime-local-server.exe`.
- Endpoint real: `127.0.0.1:19001`.
- Argumentos comprobados directamente: `--response-dir ./responses-auto-join`, `--capture-dir ../captures/front`, `--tutorial-progress-file ./state/front-19001/tutorial.json`, `--hero-loadout-file ./state/front-19001/heroes.json`, `--match-directive-file ./state/front-19001/matches.json`, `--skip-tutorial` y `--custom-standalone`.

SHA-256 comprobados directamente antes y después de la sonda:

| Artefacto desplegado | SHA-256 |
|---|---|
| `server/target/debug/overprime-local-server.exe` | `dcd71e3d507ae863acaf9a159b5332fb1f196e8e85374c9f10af63bfcd241822` |
| `server/target/release/overprime-local-server.exe` | `6fa50446c0219b68913698d1e4fb9521a7d8aff2e3c35d2c0c6ef7e4842adc00` |
| `server/src/overprime.rs` | `30f91d4570872c2a85c716dd9d1ec091cbec8a1005dc534ca141e33a1152f378` |

Los hashes debug y release coinciden exactamente con los comunicados por el orquestador y permanecieron iguales después de la prueba.

### Sonda temporal contra 19001

Se creó `server/target/agent-region-default-postdeploy/region_postdeploy_probe.rs` usando Rust `std` y el crate local. El crate se compiló offline en un target staged sólo para obtener el `rlib` de transporte; la sonda no lanzó ese ejecutable.

```bash
CARGO_TARGET_DIR=./target/agent-region-default-postdeploy/cargo cargo build --offline
rustc --edition=2024 target/agent-region-default-postdeploy/region_postdeploy_probe.rs \
  --extern overprime_local_server=target/agent-region-default-postdeploy/cargo/debug/liboverprime_local_server.rlib \
  -L dependency=target/agent-region-default-postdeploy/cargo/debug \
  -o target/agent-region-default-postdeploy/region_postdeploy_probe.exe

target/agent-region-default-postdeploy/region_postdeploy_probe.exe
```

La compilación final de la sonda terminó sin advertencias. La sonda se conectó a `127.0.0.1:19001` desde `127.0.0.1:54301` y usó el GUID sintético único `000000000000000018F556DF569AA318`, derivado del timestamp de la ejecución. No utilizó el GUID real del cliente.

Sólo envió `enter_server`, `lobby_inven_info`, dos `lobby_request` y las cuatro variantes requeridas de `user_region_setting_request`. No envió `mm_request`, cambios de equipamiento, escrituras de tutorial/checkpoint, operaciones Custom ni otros comandos de mutación durable. La lectura de inventario no alteró héroes persistentes. Al terminar ejecutó `shutdown` en el socket y lo cerró.

### Salida real postdeploy

```text
POSTDEPLOY target=127.0.0.1:19001 local=127.0.0.1:54301 synthetic_machine_id=000000000000000018F556DF569AA318
PASS welcome: Rijndael handshake and advertised session key/iv
PASS enter_server: result=0 and login_load_ok over encrypted TCP
PASS inventory: ACK plus user_equip_not, heroes=41 skins=227 emotes=58
PASS lobby: complete Local-only response twice; exactly one party_info, immediately after first lobby
PASS no-pid empty region: no response during 750 ms
PASS empty region with pid: {"Protocol":"user_region_setting_request","ack":267763297,"s_result":true,"region":"Local"}
PASS explicit Local with pid: {"Protocol":"user_region_setting_request","ack":525528737,"s_result":true,"region":"Local"}
PASS nonempty control with pid: {"Protocol":"user_region_setting_request","ack":1491476225,"s_result":true,"region":"CONTROL"}
PASS socket closed; no mm_request, equipment mutation or durable-state request sent
POSTDEPLOY PROTOCOL PASS: all checks succeeded against 127.0.0.1:19001
```

Resultado: **Desplegado** y **Protocolo postdeploy superado** para el alcance de región/lobby indicado. No hubo fallo que requiera rollback.

### Captura del frontal real

El servicio generó durante la conexión la captura normal con stem `captures/front/1798439143436-0-127.0.0.1_54301`. El log `captures/front/1798439143436-0-127.0.0.1_54301-packets.jsonl` tiene SHA-256:

```text
0634d947d323f8f7e7d1be4db71ea3085b867986a79e44c9f88e0a002388e9ff
```

La captura confirma:

- GUID sintético y `enter_server_response` con resultado 0 en líneas 1–2.
- Dos `lobby_request` en líneas 7 y 10.
- Un único `party_info` vacío con `party_region:"Local"` en línea 9, inmediatamente después del primer lobby.
- Request vacío sin `pid` en línea 12, sin respuesta propia antes del request correlacionado de línea 13.
- `""→Local` con `ack:267763297` y `s_result:true` en línea 14.
- `Local→Local` en líneas 15–16 y `CONTROL→CONTROL` en líneas 17–18.
- Ninguna aparición de `mm_request`, `lobby_inven_change_equip`, `tutorial_state_set` o `checkpoint_set`.

### Limpieza postdeploy

```bash
rm -rf -- target/agent-region-default-postdeploy
test ! -e target/agent-region-default-postdeploy
```

No quedó ninguna coincidencia bajo `server/target/agent-region-default-postdeploy/**`: se eliminaron la fuente de sonda, EXE/PDB, target Cargo y `rlib` staged. La consulta posterior no encontró procesos `region_postdeploy_probe`, `rustc` o `cargo`. El frontal PID 19976 permaneció activo con los mismos argumentos y ejecutable.

Esta validación no editó producción, plantillas ni documentos compartidos; sólo actualizó este informe y produjo la captura normal del servicio. No reinició ni detuvo servicios, no ejecutó Paragon/UI y no descargó contenido.

### Límites visuales y handoff con agent85

- El resultado postdeploy confirma el sobre de región en el servidor instalado. No constituye validación visual del botón VS IA, viaje, bots o partida.
- Para agent85, el estado deseado sigue siendo que la acción VS IA produzca `mm_request` en una prueba separada. Esta sonda no lo generó deliberadamente.
- El ACK global de `user_region_setting_request` no garantiza que se ejecute el setter de `MatchClientData+f8`. La corrección de región vacía no cierra ese punto nativo ni los guards posteriores.
- La evidencia visual previa con `Local` y botón bloqueado sigue limitando cualquier conclusión sobre VS IA. Hace falta validación visual/manual específica para determinar el efecto en UI.
