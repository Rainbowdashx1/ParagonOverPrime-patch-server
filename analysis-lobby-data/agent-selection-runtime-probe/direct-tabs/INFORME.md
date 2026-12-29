# Sonda nativa de runtime para direct-tabs

**Fuente + artefacto de prueba. Sin despliegue, ejecución UI ni validación visual.** Esta entrega observa; no añade setters ni otra corrección de selección.

## 1. Objetivo y alcance

La sesión del usuario con direct-tabs SHA-256 `585d9ccb699e772d67b49871a87f4f8ec9bc5820520df7964b6bdf7c434a8cee` abre y llega al lobby, pero Vista/Aspectos/Gesto siguen con placeholders/coreano. En `captures/front/1798411358290-3-127.0.0.1_50834-packets.jsonl`, líneas 5–6 contienen catálogo 41/227/58 y `user_equip_not`; línea 21 contiene `hero_mastery_detail_info` con `hero_id:0`.

Archivos modificados/creados:

- **Fuente:** `server/src/bin/patch_client.rs`, modo selectivo `--update-collection-runtime-probe`.
- **Artefacto de prueba:** `server/target/agent-runtime-probe-integration/ParagonClient-Win64-Shipping-runtime-probe.exe`.
- **Manifiesto:** `server/target/agent-runtime-probe-integration/candidate-runtime-probe-manifest.json`.
- **Investigación y decodificador:** `analysis-lobby-data/agent-selection-runtime-probe/direct-tabs/`.

No se editaron otros Rust, docs compartidas, plantillas, Steam, `client-patched` ni configuración de servicios. Los servicios activos se inspeccionaron y no se tocaron.

## 2. Decisión de sección

Se añadió `.oplog` en vez de extender `.oprev`. Esto conserva `.oprev`, Vista256 y todas las secciones anteriores byte por byte, y permite un contador escribible sin hacer escribible `.oprev`.

| Campo | Valor |
|---|---:|
| Nueva sección | `.oplog` |
| Header | raw `0x470`, antes 40 bytes cero |
| NumberOfSections | 9 → 10 |
| RVA | `0x68d3000` |
| VA | `0x1468d3000` |
| VirtualSize | `0x8f0` / 2288 |
| PointerToRawData | `0x660b600` |
| SizeOfRawData | `0xa00` / 2560 |
| Characteristics | `0xe0000020`: código, lectura, escritura, ejecución |
| SizeOfImage | `0x68d4000` |
| SizeOfCode | 72053248 |
| Copia certificado | `0x660c000` |
| Tamaño certificado | 10632, sin cambios |
| EOF | 107014536 |
| Checksum | `0x6618f20`, válido |

El certificado original en raw `0x6608a00` permanece intacto. La copia terminal se desplazó desde `0x660b600` a `0x660c000` y vuelve a terminar exactamente en EOF. Se conserva estructura Authenticode, no se afirma validez criptográfica.

La sección raw de `.oplog` contiene blob SHA-256 `d054c3181b99fa77384929a86f7260c0d4ffc8f8feae8cf6598a78aa2bea443d` y padding cero. Ghidra la mapea como una página de `0x1000`, initialized/read/write/execute.

## 3. Hooks y eventos

Se redirigen nueve sitios; todos los stubs existentes permanecen sin cambios.

| ID | Evento | Hook | Cobertura |
|---:|---|---:|---|
| 1/2 | selección pre/post | `0x141934f25` | Llama selección218 entre ambos registros |
| 3/4 | lifecycle pre/post | `0x141980290` | Llama lifecycle188 entre ambos registros |
| 5 | Vista direct | `0x141934ec8` | Entrada y tail-jump a Vista256 |
| 6/7 | Aspectos open pre/post | `0x141934fbe` | Llama stub open; original retorna al wrapper |
| 8 | Aspectos receiver | `0x1419357bd` | Entrada, HeroID emitido y tail-jump |
| 9/10 | Gesto open pre/post | `0x141934fd9` | Llama stub open; original retorna al wrapper |
| 11 | Gesto receiver | `0x1419357b5` | Entrada, HeroID emitido y tail-jump |
| 12 | Guard Aspectos | `0x141980b2e` | Replay CMP y conserva flags para JNZ |
| 13 | Guard Gesto | `0x14197de7e` | Replay `MOV RCX,[RAX]; MOV [RSI],RCX` |

Vista y receivers son deliberadamente eventos de entrada: sus stubs poseen salidas/dependencias de stack que no admiten un post genérico sin duplicar código. Esta cobertura evita cambiar su comportamiento.

## 4. Registro binario v2

Cada registro ocupa 256 bytes y empieza con `OPRP0002`. Incluye:

- evento, tamaño, secuencia atómica comenzando en 1, hook y contexto;
- widget e inventario/lista como punteros separados de sus valores;
- raw `Collection_Hero+0x284`, pending `+0x28`, selected `+0x30`, `list+0x278` y panel;
- settings y `settings+0x50`;
- firstHero obtenido con el helper ya validado como sólo lectura;
- owner, datos crudos del delegate, contador/capacidad;
- punteros Vista/Aspectos/Gesto `+0x2e0/+0x2e8/+0x2f0` y sus IDs crudos `+0x260/+0x264`;
- HeroID emitido en receiver o héroe previo del guard de Gesto;
- currentIndex y pestaña solicitada;
- puntero y valor pending-local de los guards;
- máscara de campos muestreados para distinguir `not_sampled`, puntero null y HeroID cero.

Ruta de log:

```text
C:\Users\Pablo\overprime-revival\analysis-lobby-data\agent-selection-runtime-probe\direct-tabs\probe.bin
```

Se usa `CreateFileW(FILE_APPEND_DATA, OPEN_ALWAYS)`, `WriteFile`, `CloseHandle`; no hay imports nuevos. Un fallo de E/S se ignora y el stub original continúa.

## 5. Conservación de comportamiento y ABI

- Selección/lifecycle: pre/post, preservan resultado RAX y argumentos esenciales antes del stub original.
- Vista: conserva EAX/currentIndex y ESI/pestaña, restaura stack y salta a Vista256.
- Aspectos/Gesto open: conservan RCX hijo antes del stub y RAX después.
- Receivers: guardan RCX/RDX/R8/R9/RAX, restauran stack completo y hacen tail-jump al stub original; Aspectos conserva su acceso relativo al stack del llamador.
- Guard Aspectos: `PUSHFQ/POPFQ` y restauración mediante `LEA RSP` sin alterar flags.
- Guard Gesto: replay exacto de los seis bytes sustituidos.
- Snapshot guarda todos los no volátiles que usa, reserva shadow space y separa record/locales de argumentos de pila.
- `RSP mod 16 = 0` antes de cada llamada. No se añaden setters, broadcasts ni lógica de selección.

## 6. Candidato y CLI

```text
Ruta: C:/Users/Pablo/overprime-revival/server/target/agent-runtime-probe-integration/ParagonClient-Win64-Shipping-runtime-probe.exe
SHA-256: 52adeea141cee11a099ac10994e647dd34b0bd397fe4b72ec6e83bd6873782c4
Tamaño: 107014536 bytes
```

Comando exacto:

```bash
patch_client --input C:/Users/Pablo/overprime-revival/server/target/agent-direct-tabs-integration/ParagonClient-Win64-Shipping-direct-tabs.exe --output C:/Users/Pablo/overprime-revival/server/target/agent-runtime-probe-integration/ParagonClient-Win64-Shipping-runtime-probe.exe --update-collection-runtime-probe
```

El modo exige SHA585d9ccb…, rechaza `.oplog` existente, otros flags de parche e `input==output`. No reescribe CDN/GUID/login/auto-start ni stubs existentes.

Cambios en bytes ya existentes: **60 posiciones en 21 rangos**, limitados a cabeceras PE y las nueve redirecciones. El resto del prefijo hasta `.oplog` está preservado. Detalle en el manifiesto.

## 7. Validación realizada

### Rust

Todos pasaron:

```text
rustfmt --edition 2024 --check src/bin/patch_client.rs
cargo fmt --check
cargo check --offline --bin patch_client --target-dir target/agent-runtime-probe-integration/cargo-target
cargo test --offline --bin patch_client --target-dir target/agent-runtime-probe-integration/cargo-target
cargo build --offline --bin patch_client --target-dir target/agent-runtime-probe-integration/cargo-target
```

`cargo test` ejecutó 0 pruebas unitarias. Los rechazos CLI y validaciones binarias cubren el comportamiento nuevo.

### PE/diff independiente

`inspect_candidate.py` comprobó base/candidato, cabeceras, 9 secciones anteriores, `.oprev`, stubs, `.oplog`, checksum, Security Directory, certificado terminal y diff. Resultado: 60 posiciones existentes/21 rangos, todo explicado.

### Ghidra sobre el EXE real

El candidato se importó sin autoanálisis en un proyecto temporal y después se abrió `-noanalysis -readOnly`.

Resultado `ghidra-direct-probe-summary.tsv`:

```text
.oplog VA=0x1468d3000, mapped size=0x1000, raw size=0xa00
permissions=initialized read write execute
hooks=9
relocations=52
external branches=15
status=ok
```

Se desensamblaron wrappers/snapshot/writer y se comprobaron calls, saltos, RIP-relatives, contador y las tres IAT.

### Decodificador y rechazos

- 13 registros sintéticos, uno por evento, decodificados correctamente.
- Secuencia, máscara, null/cero, pending local e IDs comprobados.
- Base incorrecta: rechazada.
- Idempotencia: `.oplog` detectado y rechazado.
- `input==output`: rechazado sin modificar candidato.
- Onboarding/direct-tabs adicionales: rechazados.
- Ningún rechazo creó salida.

Incidencias de desarrollo corregidas antes del resultado final: cálculo duplicado de `next_va` en el generador, REX.B de `MOV R8,RBX`, marcado de pestaña Vista y expectativa del tamaño mapeado Ghidra (`0x1000`, no raw `0xa00`). Las pasadas finales están limpias.

## 8. Prueba exacta para el usuario

1. El orquestador despliega **este candidato exacto** con respaldo y verifica SHA52adeea1…78c4. Este trabajo no lo instaló.
2. Renombrar/eliminar cualquier `probe.bin` anterior.
3. El usuario abre manualmente Colección y visita Vista → Aspectos → Gesto → Maestría. Si puede elegir un héroe manualmente, hacerlo una vez y cambiar de pestaña.
4. Cerrar el cliente y conservar `probe.bin` más la captura JSONL de esa sesión.
5. Decodificar sin herramientas nuevas:

```bash
python C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-selection-runtime-probe/direct-tabs/decode_probe_log.py C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-selection-runtime-probe/direct-tabs/probe.bin
```

Interpretación prioritaria:

- Sin evento open: `no_call` o salida antes del hook; no atribuirlo todavía al builder.
- Open pre sin post: stub/builder no retornó o proceso terminó.
- Guard Aspectos12 con pending-local y `skin+0x264` ambos cero: `hero_zero` en el guard objetivo.
- Open Gesto sin guard13: guard temprano owner/inventario, `early_guard`.
- Guard Gesto13 con pending-local y héroe previo cero: `hero_zero` después de owner/inventario y limpieza previa.
- Receiver con HeroID real pero child ID cero: `later_widget_guard`.
- Open post con child ID no cero y pestaña coincidente: camino `populated`; la imagen visible la confirma el usuario por separado.
- Lifecycle `settings_50 != 0`, firstHero cero, owner/delegate nulo o contador cero: seleccionar la rama correspondiente antes de cualquier fix nuevo.

## 9. Límites de ausencia de archivo y runtime

- La sonda no se ejecutó aquí; no se conoce todavía su efecto de timing en una sesión real.
- Si `probe.bin` no existe, puede significar que ningún hook se alcanzó **o que CreateFileW falló**. Comprobar ruta/permisos; ausencia no identifica un guard.
- Un pre sin post no identifica por sí solo un guard.
- `.oplog` es RWX para código+ruta+contador; es una sección de diagnóstico.
- Lifecycle no tiene back-pointer demostrado al widget padre; `Collection_Hero+0x284` se muestrea en eventos con contexto padre.
- No hay timestamp/thread id; la secuencia atómica proporciona el orden.
- Authenticode se conserva estructuralmente, sin validación criptográfica.
- Este binario no repara la selección y no debe presentarse como otra corrección.

## 10. Entrega y limpieza

Se conservan:

- EXE candidato y `candidate-runtime-probe-manifest.json` bajo `server/target/agent-runtime-probe-integration/`.
- `decode_probe_log.py`, blob, tablas de relocs/layout, validación Ghidra y scripts reproducibles bajo este directorio de análisis.

Se eliminan `cargo-target`, `ghidra-temp`, backup fuente y JSON auxiliares de validación tras consolidar el manifiesto. No se creó `probe.bin`, no se instalaron DLLs y no quedaron servicios/procesos propios.

`patch_client.rs` SHA-256 final: `6d1be1c8d6fdc7539945e49ef65c44f5e758d52b10ed66413dcaf011bf0c93c6`.

El siguiente paso es desplegar con respaldo y analizar una sesión real decodificada antes de proponer cualquier cambio funcional adicional.
