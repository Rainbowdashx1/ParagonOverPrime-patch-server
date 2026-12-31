# Activación limpia del popup de aceptación VSIA

Fecha de validación: 2026-12-31 08:37 -0300.

**Fuente validada offline; sin despliegue.** Se añadió `--enable-mm-accept-popup` al modo original/default de `patch_client`. La ruta no incorpora OPRP, writer, registros, dispatcher, tablas de eventos ni secciones `.oplog`, `.oprev` o `.oplist`. No se instaló ni ejecutó el cliente, no se automatizó UI, no se reiniciaron servicios y no se hizo commit/push.

## 1. Objetivo y alcance

Objetivo: trasladar la activación nativa ya validada en la versión instrumentada a una ruta limpia del patcher de este repositorio, conservando los parches existentes y sin copiar la cadena de sondas de `overprime-revival`.

Archivos de esta entrega:

- **Fuente:** `server/src/bin/patch_client.rs`.
- **Investigación/validación:** `analysis-deployments/lote-openpopup-clean/INFORME.md`, `manifest.txt` y `validation.log`.
- **Artefactos temporales de prueba:** únicamente `server/target/openpopup-clean/`; su limpieza se registra al final de este informe y en el manifiesto.

No se editaron `rooms.rs`, documentos compartidos, README, plantillas, clientes activos ni otros archivos como parte de esta tarea.

## 2. Evidencia nativa utilizada

Se leyeron las instrucciones del repositorio y `overprime-revival/analysis-deployments/lote-main-lobby-openpopup/INFORME.md`, junto con el informe técnico y el desensamblado de `analysis-match-start/agent-main-lobby-openpopup/`.

La evidencia Ghidra previa fija estos hechos para el cliente SHA-256 `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4`:

- `MainLobbyComponent::OnMatchClientDataEvent` comienza en VA `0x1419e6a60`; su receptor recibe el `this` real en RCX y el evento en DL.
- El hook está en VA `0x1419e6a65`, raw `0x19e6065`, sobre `MOV [RSP+0x10],RSI`; la continuación nativa es `0x1419e6a6a`.
- `MainLobbyComponent.OpenPopup` está en VA `0x1419e9df0`, raw `0x19e93f0`; el popup de aceptación corresponde al argumento 2.
- La activación debe ejecutarse sólo para `EMMSE_JustMatched=1`, antes de `OnMatchClientDataEvent_BP`. La aceptación permanece manual.
- La cueva raw `0x56c7cd`, VA `0x14056d1cd`, capacidad `0x33`, no tenía referencias ni funciones originales en la auditoría Ghidra citada.

Se comprobó directamente sobre el `.exe.original`, sin modificarlo:

```text
SHA-256 6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4
Tamaño 107000712
raw 0x19e6060: 48 89 5c 24 08 48 89 74 24 10 57 48 83 ec 20 0f
raw 0x19e93f0: 48 89 5c 24 08 48 89 6c 24 10 56 57 41 54 41 56
raw 0x56c7cd..0x56c7ff: 51 bytes 90
```

## 3. Implementación limpia

El nuevo flag se integra en el flujo original/default y puede combinarse con sus opciones existentes. Los modos selectivos, unlock y probe lo rechazan expresamente; no se añadió una etapa basada en clientes instrumentados.

El parche incremental consta de:

| Elemento | Raw | VA | Longitud |
|---|---:|---:|---:|
| Hook `OnMatchClientDataEvent+5` | `0x19e6065` | `0x1419e6a65` | 5 |
| Stub autónomo | `0x56c7cd` | `0x14056d1cd` | 45 |
| Relleno NOP conservado al final de la cueva | `0x56c7fa` | `0x14056d1fa` | 6 |

Flujo del stub:

1. `CMP DL,1`; cualquier otro evento salta directamente al replay y nunca ejecuta `OpenPopup`.
2. Para DL=1 guarda RCX, RDX, R8 y R9, reserva `0x28` bytes (32 de shadow space y 8 de alineación) y fija EDX=2.
3. Ejecuta un `CALL rel32` a `OpenPopup` en `0x1419e9df0`.
4. Restaura pila y los cuatro registros de argumento, reejecuta `MOV [RSP+0x10],RSI` y vuelve con `JMP rel32` a `0x1419e6a6a`.
5. La continuación nativa ejecuta `MOVZX ESI,DL` y `MOV RBX,RCX`, conservando el evento y el componente antes del callback BP original.

Con RSP≡8 (mod 16) a la entrada, cuatro pushes y `SUB RSP,0x28` dejan RSP≡0 antes del CALL, como exige Win64. Al volver se recupera exactamente el RSP original. La comparación no introduce una dependencia de flags: la continuación ejecuta `SUB RSP,0x20` antes de cualquier instrucción que los consuma. Los destinos relativos se recalculan al reubicar la imagen y funcionan con ASLR.

No se añadió aceptación automática, `force_join`, `mm_update`, cambio de protocolo ni escritura PE. La salida conserva longitud, cabeceras, certificado, `.pdata` y todas las regiones ajenas a los dos rangos anteriores.

## 4. Uso

Ejemplo con las opciones originales/default ya existentes:

```bat
patch_client --input ORIGINAL.exe --output PATCHED.exe --cdn-url http://127.0.0.1:18080/ --guest --direct-login --local-token --multi-instance --auto-start --install-id --install-id-hex E8DFB0A34B4447428B6D8FF59B4F9147 --collection-auto-select --collection-lifecycle-select --skip-onboarding --enable-mm-accept-popup
```

El hash de salida depende del CDN, GUID y flags elegidos. El hash `054a761c…` documentado aquí corresponde exactamente al comando anterior y al original indicado; no es una base selectiva ni un cliente para publicar.

## 5. Hashes y artefactos

| Elemento | SHA-256 |
|---|---|
| Fuente antes de la tarea | `12edaeca85809e438ffebfad0ec8cd1cc16e84209791e382dd4e46cd0e091d3f` |
| `server/src/bin/patch_client.rs` final | `51f758d825af6c12e11883b1a0387c6fc865c4fe275ddaca4e2842f3317b03ed` |
| Original leído, sin modificar | `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4` |
| Base sin popup, comando completo | `edd9c8da6bbd4f20a1778e71978531373020064afcf8d54f0f451f91dcff1c6c` |
| Candidato limpio A y repetición B | `054a761c299dfc9ce8cb5f1656bc8de559157b35647c958bd58831ceb29dd9c6` |
| Patcher release de validación | `e4ce83976f0d41e99d13ea1516e1cc025b84893ba93540a97ca083e99d297ae6` |
| Servidor release compilado como control | `e982ca1f4ceedb544d8ef1f2504b7ad9c9c009d3d172114aeb170e1711ca7793` |
| Patcher previo usado para regresión | `e90507dd53f996f11ee616cfeab74f9079ba129e81b521c7dc76d64abae4818d` |

La base y los dos candidatos tenían 107000712 bytes. El diff popup/base fue de exactamente 50 posiciones: cinco en el hook y 45 en el stub. Los PE, targets Cargo y validadores fueron artefactos temporales, no entregables de despliegue.

## 6. Validación realizada

Comandos y resultados completos están en `validation.log`.

- `cargo fmt --manifest-path server/Cargo.toml --all -- --check`: PASS sobre la fuente final.
- `cargo test --offline --locked --manifest-path server/Cargo.toml --target-dir server/target/openpopup-clean/cargo-target`: PASS en lib, main, patcher y doc-tests; el proyecto ejecuta cero tests unitarios.
- `cargo build --release --offline --locked --manifest-path server/Cargo.toml --bin overprime-local-server --bin patch_client --target-dir server/target/openpopup-clean/cargo-target`: PASS.
- Generación A/B desde el original: `cmp` PASS y SHA `054a761c…` idéntico.
- Regresión sin popup: la salida nueva fue byte por byte idéntica a la generada por el patcher previo; SHA `edd9c8da…`.
- Validador temporal Rust/std: bytes, raw→RVA, PE32+, ocho secciones, ausencia de secciones de sonda, dos vistas ASLR (`0x7ff692b20000` y `0x2a81e6d0000`), ramas, replay, pila y argumentos: PASS.
- `OPRP0004` y `OPRP0006`: cero apariciones en base y candidato limpio.
- CLI: 23 rechazos correctos. Incluye las 15 combinaciones con modos selectivos/probe, base incorrecta, entrada ya parcheada, CDN ausente, flag desconocida, dependencias de login/ID, salida existente e input=output. Ninguno creó una salida nueva; los archivos usados para los dos últimos controles conservaron su hash.
- Regresión de la cadena documentada: los 14 hashes desde `64f97625…` hasta `131b0bd1…` coincidieron, incluidos ownership, Karma, Custom, draft y Equipment. Esos PE históricos se generaron sólo como control temporal y no forman parte de la ruta limpia.

Durante el desarrollo, la primera generación del stub falló con `MM accept popup OpenPopup call is outside the buffer` porque el constructor intentaba escribir el `rel32` antes de reservarlo. No creó el candidato. Se añadió la reserva de los cinco bytes de cada rama y se repitieron formato, build, generación y todas las validaciones posteriores con éxito.

## 7. Servicios y límites

Antes de trabajar se observaron los cinco procesos activos del otro árbol, `overprime-revival`: CDN PID 18064, frontal PID 3700, UDP PID 11916, ping PID 10652 y login PID 8760. Sus argumentos corresponden a los puertos documentados 18080, 19001, 7777, 27760 y 19000. No se detuvieron ni reiniciaron. No había proceso Paragon activo en esa comprobación.

La apertura y aceptación visual confirmadas por el usuario pertenecen a la versión instrumentada previa. Esta ruta limpia reproduce la llamada nativa sin esa instrumentación, pero su candidato no fue instalado ni ejecutado: la confirmación visual de esta variante queda para el orquestador/usuario. No se afirma aquí una partida completa ni se modifica el bloqueo posterior de snapshot/NACK documentado en el informe original.

## 8. Limpieza y handoff

Limpieza final: `server/target/openpopup-clean/` fue eliminado completo, incluidos PE, regresiones, fuentes/ejecutables de validación y targets Cargo. Se comprobó que la ruta ya no existe y que el original conserva SHA-256 `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4`. Sólo permanecen este informe, `manifest.txt`, `validation.log` y la modificación fuente asignada.

Handoff: revisar `server/src/bin/patch_client.rs`, `manifest.txt` y `validation.log`. Para una prueba visual, el orquestador debe generar una copia nueva desde el original con `--enable-mm-accept-popup`, revisar el hash correspondiente a sus flags y coordinar la instalación/prueba manual. No hay commit ni push que publicar desde esta tarea.
