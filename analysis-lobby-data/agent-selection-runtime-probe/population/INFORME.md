# Sonda de población del catálogo de héroes

> **Corrección posterior al crash real:** el candidato cdf produjo un cierre y fue restaurado por el orquestador. No debe desplegarse de nuevo desde este informe. `0x20` es `catalog_index` para tipo21, no un subtype obligatorio cero. Diagnóstico normativo y decoder corregido: `crash-analysis/INFORME.md`.

**Fuente + artefacto de prueba + investigación. Sin despliegue, ejecución del cliente ni validación visual.** Esta fase extiende la sonda `52adeea1…` para observar catálogo, filtros y panel conforme a `analysis-lobby-data/agent-hero-list-population/INFORME.md`, sección 7. No elige todavía una causa raíz ni cambia población o selección.

## 1. Objetivo y alcance

Archivos modificados/creados:

- **Fuente:** `server/src/bin/patch_client.rs`, nuevo modo selectivo `--update-collection-population-probe`.
- **Artefacto de prueba:** `server/target/agent-population-probe-integration/ParagonClient-Win64-Shipping-population-probe.exe`.
- **Manifiesto:** `server/target/agent-population-probe-integration/candidate-population-probe-manifest.json`.
- **Fuentes, decodificador y evidencia:** `analysis-lobby-data/agent-selection-runtime-probe/population/`.

El parche sólo redirige el lifecycle existente y añade `.oplist`. No escribe en los mapas, no publica HeroID, no crea slots y no cambia respuestas, flags o selección. No se editaron Steam, `client-patched`, producción, plantillas, docs compartidas ni el decoder antiguo.

## 2. Base, sección y candidato

Base obligatoria:

```text
server/target/agent-runtime-probe-integration/ParagonClient-Win64-Shipping-runtime-probe.exe
SHA-256 52adeea141cee11a099ac10994e647dd34b0bd397fe4b72ec6e83bd6873782c4
107014536 bytes, 10 secciones
```

Nueva sección:

| Campo | Valor |
|---|---:|
| Nombre | `.oplist` |
| Header raw | `0x498` |
| Raw | `0x660c000` |
| RVA / VA | `0x68d4000` / `0x1468d4000` |
| VirtualSize | `0x868` / 2152 |
| SizeOfRawData | `0xa00` |
| Characteristics | `0x60000020`, código/read/execute |
| NumberOfSections | 10 → 11 |
| SizeOfImage | `0x68d5000` |
| Certificado copiado | `0x660ca00`, 10632 bytes |
| EOF | 107017096 |
| Checksum PE | `0x6619004` |

`.oprev`, `.oplog`, sus stubs y los wrappers Vista/A/G/triple se conservan byte por byte. La única redirección nueva es raw `0x197f890`, VA `0x141980290`: `E8 BB 2D F5 04` → `E8 6B 3D F5 04`, CALL a `.oplist`.

Candidato final:

```text
Ruta: C:/Users/Pablo/overprime-revival/server/target/agent-population-probe-integration/ParagonClient-Win64-Shipping-population-probe.exe
SHA-256: cdfc9acd05cc326d07a716fc36723d39272228882d19870622af92d380a533dc
Tamaño: 107017096 bytes
```

Blob `.oplist`: SHA-256 `ecd3b1128c73e41688659e2d5ac63347efd40766a6bcbf425742c18485ff1af2`, 2152 bytes; wrapper `0x1468d4000`, observer `0x1468d40c0`, 62 relocaciones internas y 18 referencias externas.

## 3. Construcción y CLI

Desde `C:/Users/Pablo/overprime-revival/server`:

```bash
cargo build --offline --bin patch_client --target-dir target/agent-population-probe-integration/cargo-target

target/agent-population-probe-integration/cargo-target/debug/patch_client.exe \
  --input target/agent-runtime-probe-integration/ParagonClient-Win64-Shipping-runtime-probe.exe \
  --output target/agent-population-probe-integration/ParagonClient-Win64-Shipping-population-probe.exe \
  --update-collection-population-probe
```

El modo exige exactamente SHA52adeea1…, rechaza `.oplist` existente, `input==output` y cualquier otro flag de parche. El directorio `cargo-target` es temporal y se retira tras la validación; el comando anterior lo reconstruye.

El generador del blob es `population/build_population_probe.rs`, compilado con `rustc --edition=2021 -O`. Sus salidas reproducibles son `population-probe-blob.hex`, `population-probe-layout.tsv`, `population-probe-relocations.tsv`, `population-probe-external-branches.tsv` y `population-probe-summary.tsv`.

## 4. Recorrido nativo observado

El wrapper recibe `R13=list` en lifecycle, llama al observador y hace tail-jump al wrapper v2 `0x1468d3050`. Por eso los eventos v2 1–13, incluidos lifecycle pre/post, siguen presentes.

Punteros y mapas:

```text
panel    = list+0x298
catalog  = func_1414dc730(list)
data     = func_1414a7540(list)
metadata = func_141536050(list)

catalog map = catalog+0x28
overview    = data+0xd98
hero rows   = data+0x11f8
states      = metadata+0x28
aliases     = data+0x1848
roles       = metadata+0x78 data / +0x80 count
slot_class  = list+0x288
```

Para cada TMap con base `M`: total `M+0x08`, freed `M+0x34`, iterator_max `M+0x28`, válido `total-freed`. Un mapa con base nula se registra como cuatro `sentinel(-1)`. Se conservan todos los valores crudos.

El catálogo se recorre por el bitset inline `catalog+0x38` o puntero `+0x48`, máximo `+0x50`, stride `0x18`, clase en `+8`. Se ordenan los bits ascendentemente, con máximo 64 entradas y iterator_max limitado a 4096. Para cada clase no nula se llaman los mismos lookups/comprobaciones del informe; una clase nula incrementa `invalid_class`, no ejecuta filtros y deja `class_valid=0`.

`IsHeroBanned` queda sólo informativo. La candidatura exige fail_mask cero; `first_fail` conserva el primer bit 1/2/4/8/16/32 y `fail_mask` acumula todos los fallos medidos. `class_valid=1` significa puntero de clase no nulo; la guarda adicional de validez UObject no se reproduce en este censo y queda dentro de la rama posterior de creación/clase si hay candidatos.

El panel registra count, child0, clases, HeroID del hijo, helper firstHero, slot y hasta 32 bytes de roles. `child_count=-1` significa panel nulo; count cero es un panel real sin hijos.

## 5. Formato binario v3 y coexistencia con v2

Todos los registros ocupan 256 bytes. Cabecera común:

```text
0x00 magic OPRP0003
0x08 type: 20 resumen/panel, 21 entrada
0x0c record_size=256
0x10 sequence, compartida con v2
0x18 population_id
0x20 subtype para tipo20: 0 resumen, 1 panel; catalog_index para tipo21
```

`population_id` es la secuencia del resumen. El orden de escritura es entradas → resumen → panel; hay que agrupar por `population_id`, no suponer que el resumen aparece primero.

Resumen tipo20/subtipo0:

- DWORD 36 processed, 40 candidates, 44 invalid_class, 48 entries_recorded.
- DWORD 52/56/60/64/68/72: agregados de bits 1/2/4/8/16/32.
- QWORD 80..144: list, panel, catalog, data, metadata, catalog_data, bitset, slot_class, expected_class.
- Cinco mapas en 152/168/184/200/216, cuatro DWORD cada uno.
- QWORD 232 role_data; DWORD 240 role_count.

Entrada tipo21:

```text
32 catalog_index     40 class             48 hero_fname
56 overview_index    60 role              64 role_applies
68 role_allowed      72 first_fail        76 fail_mask
80 disabled          84 banned            88 unit
92 gate30            96 candidate        104 hero_row
112 hero_id_fname   120 overview_found   124 class_valid
128 list            136 catalog
```

Panel tipo20/subtipo1:

```text
36 child_count        48 list             56 panel
64 child0             72 child0_class     80 expected_class
88 child0_hero        96 existing_firstHero
104 slot_class       112 role_data       120 role_count
124 role_bytes_len   128..159 role bytes (máximo 32)
```

Máscaras:

| Bit | Significado |
|---:|---|
| 1 | overview_missing |
| 2 | role_rejected |
| 4 | hero_row_missing |
| 8 | disabled_or_state_missing |
| 16 | unit_rejected; se admiten valores crudos 1 o 3 |
| 32 | gate30_rejected; se exige 1 |

El writer v2 `0x1468d3730` y contador `0x1468d38e8` se reutilizan. El archivo continúa siendo:

```text
analysis-lobby-data/agent-selection-runtime-probe/direct-tabs/probe.bin
```

Puede mezclar `OPRP0002` y `OPRP0003`. El archivo actual de la sesión cdf es un único registro de crash con SHA `cfb810a5…e1`, preservado también como `population/probe-crash-cdfc9acd.bin`; el SHA `760e7dc5…5374f` del informe inicial corresponde al log v2 histórico.

## 6. Decodificador Rust std

Fuente:

```text
C:/Users/Pablo/overprime-revival/analysis-lobby-data/agent-selection-runtime-probe/population/decode_population_probe.rs
SHA-256 2941ddfe0933f7cf77795a48ab759b703ffe9e5c3459596a9720e28b30e0c4a2
```

Desde la raíz del proyecto, sin Python ni dependencias:

```bash
rustc --edition=2021 -O \
  analysis-lobby-data/agent-selection-runtime-probe/population/decode_population_probe.rs \
  -o server/target/agent-population-probe-integration/population-decoder.exe

server/target/agent-population-probe-integration/population-decoder.exe --self-test

server/target/agent-population-probe-integration/population-decoder.exe \
  analysis-lobby-data/agent-selection-runtime-probe/direct-tabs/probe.bin
```

Emite TSV `clave=valor` por registro, distingue `null`, cero, `not_sampled`, `not_applicable` y `sentinel(-1)`, decodifica los 13 eventos v2 y los tres registros v3. Después agrupa poblaciones y comprueba count de entradas, candidatos, agregados de filtros, duplicados/ausencia de resumen/panel y secuencia. Un registro parcial o magic/tipo desconocido es error; un grupo incompleto se marca como advertencia.

Autotest actual: 13 eventos v2, dos entradas v3 (una clase nula con `catalog_index=8`), resumen y panel; comprueba null/cero/sentinel, `not_sampled`, agrupación con resumen posterior a entradas, magic inválido y bytes finales parciales. Resultado: **ok**. En la validación inicial, el log v2 histórico produjo `records=22`, `v2_records=22`, `v3_records=0`, `sequence_gaps=0`, `sequence_regressions=0`, `warnings=0`, `trailing_bytes=0`.

## 7. Validación realizada

Rust/Cargo, todos correctos:

```text
rustfmt --edition 2024 src/bin/patch_client.rs
cargo check --offline --bin patch_client --target-dir target/agent-population-probe-integration/cargo-target
cargo fmt --check
cargo test --offline --bin patch_client --target-dir target/agent-population-probe-integration/cargo-target
cargo build --offline --bin patch_client --target-dir target/agent-population-probe-integration/cargo-target
```

`cargo test` ejecutó 0 pruebas unitarias. La validación específica es binaria, Ghidra, CLI y el autotest del decoder.

Verificador independiente Rust std:

```text
population/verify_population_candidate.rs
SHA-256 8cf0f83e2a82532384f56dd436c95788d7a0bf418222c61b45d76b410ece7506
Resultado population/candidate-pe-verification.tsv: ok
```

Comprueba base/candidato, cabeceras, 11 secciones, checksum, Security Directory, certificado terminal, padding, diff, blob, 62 relocaciones y 18 referencias. En bytes ya existentes encontró **26 posiciones en 13 rangos**, todos limitados a cabeceras PE, nuevo section header y los cinco bytes del hook. Conservación de `.oplog/.oprev` y stubs: correcta. Los `dead_code` al compilar el verificador proceden del módulo crypto existente incluido completo.

Ghidra:

- Se importó el EXE real en proyecto temporal bajo `ghidra-temp`, sin autoanálisis; después se abrió `-noanalysis -readOnly`.
- `ghidra-population-summary.tsv`: `.oplist` en `0x1468d4000`, página `0x1000`, initialized/read/execute, blob exacto, hook correcto, tail-jump `0x1468d3050`, 62 relocaciones y 18 referencias: **ok**.
- `ghidra-population-disassembly.tsv` conserva el desensamblado completo y el hook. Se revisó prólogo/epílogo: el observador guarda RBX/RBP/RDI/RSI/R12–R15, reserva `0x608`, mantiene `RSP mod 16 = 0` en llamadas y separa registros/locales del shadow space.
- Los 14 targets nativos de `ghidra-native-call-summary.tsv` decompilaron con estado `ok`, incluidos expected-class sin argumentos, getters, panel y helper.
- Las funciones lookup/role/row/alias ya analizadas con `OverprimeParallel -noanalysis -readOnly` no insertan en mapas; se conservan en `population/decompiled/`.

Durante la última pasada nativa, el proyecto compartido `OverprimeParallel` estaba bloqueado por otro proceso Java y dos aperturas `readOnly` fueron rechazadas. Los targets se comprobaron entonces sobre el candidato temporal importado, cuyo `.text` quedó demostrado idéntico por el diff completo. Esos cambios de análisis fueron descartados al cerrar `readOnly`; no se forzó ni eliminó el lock ajeno.

Rechazos CLI reales:

- Base incorrecta SHA585d9ccb…: hash inesperado.
- Entrada con `.oplist`: actualización idempotente rechazada.
- `input==output`: rechazado; hash del candidato sin cambios.
- `--skip-onboarding`, `--update-collection-runtime-probe` y `--guest`: incompatibles.

Ningún rechazo creó su archivo de salida.

Incidencias de desarrollo corregidas antes del resultado final: signo de rel32 al validar en Java, API de desensamblado Ghidra 12.2 y offsets v2 del nuevo decoder contrastados con el layout original. Las pasadas finales están limpias.

## 8. Matriz de interpretación de la próxima sesión

| Medición | Siguiente investigación |
|---|---|
| catalog valid_count=0 | Carga/registro del catálogo `DT_HeroList` |
| catalog valid_count=41, candidates=0 | `first_fail/fail_mask` selecciona el filtro |
| Todos los procesados fallan bit8 | Trazar escritor de `metadata+0x28` antes de proponer respuestas |
| candidates>0, child_count=0 | Creación/clase/owner de slot y `list+0x288` |
| child_count>0, child0 nulo o clase distinta | Hijo/clase |
| child0 válido, child0_hero=0 | Publicación de HeroID en slot |
| child0_hero!=0, helper=0 | Discrepancia clase/timing del helper |

El corte inicial no tenía mediciones runtime. La sesión posterior cdf terminó tras una entrada nula de índice8 y sin resumen/panel; la matriz no puede aplicarse hasta obtener una población completa. Ver `crash-analysis/INFORME.md`.

## 9. Límites, despliegue y limpieza

- La entrega inicial no se ejecutó aquí; posteriormente el usuario observó dos cierres con cdf. La auditoría estática no cerró la instrucción culpable.
- La ausencia de log puede deberse a hook no alcanzado o fallo de `CreateFileW`; no identifica por sí sola un guard.
- Clase nula: los campos de filtros cero son `skipped_null_class`, no observaciones. Clase no nula no equivale a toda la guarda UObject nativa.
- Se guardan como máximo 64 entradas y 32 bytes de roles; el asset esperado tiene 41 héroes.
- El certificado se conserva estructuralmente; no se afirma validez criptográfica Authenticode.
- No se instaló el candidato, no se ejecutó UI/cliente, no se reiniciaron servicios y no se instaló/descargó software.
- Se retiran `cargo-target`, `ghidra-temp`, backup fuente y EXE/PDB del builder, decoder y verificador. Se conservan el EXE candidato, manifiesto, fuentes, decoder, blobs, decompilados y evidencias de validación.

**Handoff actualizado:** cdf no debe desplegarse de nuevo. El orquestador debe revisar `crash-analysis/INFORME.md`: hay una omisión confirmada de la guarda UObject antes de HeroFName, pero la instrucción exacta del crash sigue sin cerrarse. No se solicita otra prueba UI en este informe.
