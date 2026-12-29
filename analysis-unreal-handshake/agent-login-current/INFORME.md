# Bloqueo de Login posterior a Oodle bit0

## Causa confirmada

El datagrama real de 164 bytes es **NMT_Login (ID 5)** y el codec actual lo decodifica completo. El bloqueo está en `GameConnection::handle_login`: la condición `|| packet.first_packet` de `server/src/game.rs:695` devuelve `Ok(None)` porque los dos Login reales llevan `firstPacket=true`.

Las demás condiciones solicitadas se cumplen: `challenge_reply` y `control_name` están presentes, `incoming.is_newer` es verdadero, el canal es 0, el bunch es fiable, el nombre es `Mapped(255)` e igual al guardado por Hello, `decode_unique_net_id` funciona y no hay trailing. `find_login` encuentra el mensaje; no se cae en otra NMT ni en `handle_post_welcome` por un error de decodificación.

Fix mínimo: eliminar únicamente esta línea de la guarda de `handle_login`:

```diff
-            || packet.first_packet
```

Parche listo para revisión: `fix-minimo.patch`. La copia temporal con esa única modificación produjo Welcome en ambos peers y conservó la identidad recibida.

## 1. Capturas y cookie del ACK

Se copiaron los datagramas originales a `captures/peer54165/` y `captures/peer61537/`; sus SHA-256 están en `SHA256SUMS`. El extracto del log está en `log-excerpt.txt`.

| Peer | Cookie de 20 bytes decodificada del ACK stateless | Verificación de secuencias |
|---|---|---|
| 54165 | `7b3bc94828c538e103cc44e967b1ef15af4dcd18` | cookie[0..2] -> servidor 15227; cookie[2..4] -> cliente 2249 |
| 61537 | `8730a6d71a4ba00983756bead43baa117c6fa5e0` | cookie[0..2] -> servidor 12423; cookie[2..4] -> cliente 6054 |

Esas semillas coinciden exactamente con los `packetSequence` de Challenge y Hello, confirmando que el replay usa la cookie y la orientación correctas.

## 2. Decodificación de Hello, Challenge y Login

Todos los paquetes son Oodle sin compresión (`bit0=0`), contienen un bunch de Control, canal 0, `reliable=true`, `control_name=Mapped(255)`, `dormant=false`, `hasExports=false`, `hasMustBeMappedGUIDs=false` y `partial=false`. Hello tiene `open=true`; Challenge y Login tienen `open=false`. Ninguno tiene `close`.

| Peer | Mensaje | packetSeq | ackSequence | history | ChSequence | firstPacket | timestamp | jitter |
|---|---|---:|---:|---|---:|---|---:|---|
| 54165 | Hello | 2249 | 15226 | `[0]` | 202 | true | 1023 | false |
| 54165 | Challenge | 15227 | 2249 | `[1]` | 892 | true | 1023 | false |
| 54165 | Login | 2250 | 15226 | `[0]` | 203 | true | 253 | false |
| 61537 | Hello | 6054 | 12422 | `[0]` | 935 | true | 1023 | false |
| 61537 | Challenge | 12423 | 6054 | `[1]` | 136 | true | 1023 | false |
| 61537 | Login | 6055 | 12422 | `[0]` | 936 | true | 847 | false |

Hello ocupa 27 bytes/215 bits de cable y su payload de 80 bits es:

- `NMT_Hello=0`, endian little 1;
- `networkVersion=1001000` (`0x000f4628`);
- `EncryptionToken=""`.

Challenge ocupa 31 bytes/245 bits y su payload de 112 bits se consume entero. El FString vale `A0331F78` en peer54165 y `C61AF411` en peer61537.

Login ocupa 164 bytes/1309 bits de cable. Su bunch tiene `payloadBitLength=1176`; `decode_login` consume exactamente 1176 bits y deja **0 trailing bits**. Todos los campos y flags de framing están en `decoded-packets.tsv`; las salidas completas de los codecs están en `probe-current-peer54165.txt` y `probe-current-peer61537.txt`.

## 3. Campos Login y UniqueNetId originales

Los dos peers contienen exactamente los mismos campos:

1. Primer FString: `"0"`; contador serializado 2.
2. Segundo FString, contador 73:

   ```text
   ?Name=DESKTOP-D3K0ALF-1508AD3CE2AF4C46B5F2E9F9584A489E?OPUserID=25874078
   ```

   - `Name=DESKTOP-D3K0ALF-1508AD3CE2AF4C46B5F2E9F9584A489E`
   - `OPUserID=25874078`
3. UniqueNetId:
   - flags originales `0x08`;
   - `flags >> 3 = 1`, tipo 1;
   - bits bajos `00`, representación textual;
   - `custom_type=None`;
   - FString con contador 49, incluida la terminación NUL;
   - valor de 48 caracteres:

     ```text
     DESKTOP-D3K0ALF-1508AD3CE2AF4C46B5F2E9F9584A489E
     ```
4. Cuarto FString: `"Null"`; contador serializado 5.

El decoder UniqueNetId actual no necesita extensión para este caso. La variante corregida guarda `PlayerIdentity.login.unique_id` con esos flags y ese mismo texto, y `client_login_id="25874078"`; no sustituye ningún identificador. Datos tabulares en `login-fields.tsv`.

El primer FString `"0"` no coincide con los textos Challenge aleatorios, pero `handle_login` no compara ese campo con `challenge_value`: su guarda `challenge_reply` comprueba que exista la respuesta Challenge cacheada, y existe tras procesar Hello.

## 4. Reproducción con GameConnection real

Para cada peer se construyó `GameConnection::new(cookie_del_ACK, Some("LV_Agolith_P"))` y se llamó a `handle_oodle_datagram` primero con Hello y después con el Login capturado.

- Hello actual: devuelve un Challenge de 31 bytes. El texto QPC y el timestamp del Challenge regenerado varían; `packetSequence`, ACK, history, canal, nombre y ChSequence coinciden con el Challenge capturado.
- Login actual: devuelve `None` y `identity=None` en ambos peers.
- Evaluación de guardas: `2249 -> 2250` y `6054 -> 6055` tienen delta modular 1, por lo que `incoming.is_newer=true`.
- Copia temporal con sólo `|| packet.first_packet` eliminado: devuelve Welcome, decodifica ese Welcome de vuelta y almacena la identidad original en ambos peers.

La matriz completa está en `guard-evaluation.tsv`; las salidas de la variante están en `probe-fixed-peer54165.txt` y `probe-fixed-peer61537.txt`.

## 5. Discrepancia concreta con el receptor nativo

Se ejecutó Ghidra `OverprimeParallel`, `-process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly`, sólo sobre `0x143752e00` y `0x143752830`. Resultado: 2/2 decompilaciones `ok`; el log confirma `Discarding changes ... read-only`.

- `ghidra-native-receiver/143752e00.c:395-434`: lee el bit posterior al PacketHeader en `bVar24`; si vale 1, lee el timestamp con máximo `0x400` y actualiza jitter.
- `.../143752e00.c:438-442` y `:566-575`: las condiciones de aceptación posteriores comprueban secuencias y ACK. No comprueban que `bVar24` sea cero; después lo pasan a `FUN_143752830`.
- `ghidra-native-receiver/143752830.c:25-58`: ese parámetro controla la lectura de jitter/lag y el procesamiento continúa.

Por tanto, el receptor nativo no interpreta `firstPacket=true` como motivo para rechazar un paquete Login posterior. La guarda local `|| packet.first_packet` es la discrepancia.

## 6. Fix mínimo y Welcome esperado

El proceso UDP analizado está configurado con `--game-map LV_Agolith_P` (`process-unreal-command.txt`). Con ese mapa, la variante de una línea genera:

- NMT_Welcome con `options=""`, `map_name="LV_Agolith_P"`, `game_name=""`;
- payload de 208 bits, consumido por completo al decodificar;
- datagrama completo de 42 bytes/330 bits, Oodle sin compresión;
- `firstPacket=false`, canal 0, fiable, `Mapped(255)`, sin open/close.

| Peer | packetSeq | ackSequence | history | ChSequence | SHA-256 |
|---|---:|---:|---|---:|---|
| 54165 | 15228 | 2250 | `[3]` | 893 | `da537ac7f52feaa6ed9d0cc1c3c92a84f7f72b10805234cbf6d089440fc9cd4f` |
| 61537 | 12424 | 6055 | `[3]` | 137 | `cb7875c80a80c66bce607bd24cee4c1e36e2d5efa9ecaabd613960d013cda1b9` |

Welcome completo esperado para peer54165:

```text
4019e1db0700000010007dff17800601000000000d0000004c565f41676f6c6974685f50000000000003
```

Welcome completo esperado para peer61537:

```text
e0f4428407000000100089fc17800601000000000d0000004c565f41676f6c6974685f50000000000003
```

Binarios: `expected-welcome-peer54165.bin` y `expected-welcome-peer61537.bin`. Tabla: `welcome-vectors.tsv`.

## 7. Verificación y alcance

- Replay actual: dos ejecuciones, Login decodificado y `game.login_result=None` en ambas.
- Variante mínima: dos ejecuciones, `game.login_result=Welcome`, Welcome de 42 bytes decodificado con 208/208 bits y `game.identity=Some(...)` con los valores originales.
- `cargo test --offline` sobre `server`: todos los targets terminaron correctamente; el proyecto contiene 0 tests unitarios.
- Ghidra: 2/2 funciones `ok`, proyecto readOnly.
- Sonda Rust, copia corregida y artefactos `target` específicos: eliminados. Se repitió `cargo test --offline` después de borrar la sonda y terminó correctamente.
- El parche no se aplicó al servidor activo; los Welcome son vectores de replay sobre las capturas reales, listos para validar tras integrar la línea recomendada.

El análisis quedó limitado al handshake Login/Welcome y al receptor nativo de la discrepancia `firstPacket`. No se modificó producción Rust ni `analysis-unreal-handshake/INFORME.md`, y no se trabajó sobre dispatcher/respuesta RPC, cliente, UI o descargas.
