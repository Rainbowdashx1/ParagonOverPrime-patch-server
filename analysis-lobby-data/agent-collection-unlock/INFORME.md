# Desbloqueo local de héroes en Colección

**Fuente + artefacto de prueba. Sin despliegue ni validación visual.** El usuario solicitó explícitamente todos los héroes desbloqueados como política local de Colección. Este parche omite únicamente el descarte `IsHeroDisabled` durante `FUN_14197f830`; no activa productos oficialmente, no escribe `ProductClientData`, no cambia el `IsHeroDisabled` global y no añade JSON.

## 1. Base y alcance exacto

Base verificada:

```text
server/target/agent-runtime-probe-integration/ParagonClient-Win64-Shipping-runtime-probe.exe
SHA-256 52adeea141cee11a099ac10994e647dd34b0bd397fe4b72ec6e83bd6873782c4
107014536 bytes, 10 secciones
```

Es direct-tabs + sonda v2 `.oplog`. No se usó el population-probe cdf retirado, no se añadieron sondas de población ni secciones.

Archivos:

- **Fuente modificada:** `server/src/bin/patch_client.rs`, modo `--unlock-collection-heroes`.
- **Artefacto de prueba:** `server/target/agent-collection-unlock/ParagonClient-Win64-Shipping-collection-unlocked.exe`.
- **Manifiesto:** `server/target/agent-collection-unlock/candidate-collection-unlock-manifest.json`.
- **Investigación/validación:** `analysis-lobby-data/agent-collection-unlock/`.

La evidencia de política y filtros procede de `agent-hero-list-population/state-map-writers/INFORME.md`: clave ausente o activation cero produce disabled; Category admite Both/Collection_Only y Sell_Type sigue exigiendo 1. Este cambio no pretende sustituir esos otros filtros.

## 2. Corrección del raw verificado

El raw propuesto inicialmente, `0x197f79b`, fue comprobado contra la base real y contiene:

```text
74 06 E8 7E 45 32 ...
```

No contiene el JNZ objetivo. Con el mapping PE usado por `patch_client` (`VA = raw + 0x140000a00`), VA `0x14197fb9b` corresponde a **raw `0x197f19b`**. Allí la base contiene exactamente:

```text
0F 85 8A 01 00 00
```

Por tanto, el parche usa el raw verificado `0x197f19b`, no `0x197f79b`.

## 3. Cambio binario

Secuencia base y candidato:

```asm
0x14197fb94  E8 C7 E2 B6 FF     CALL 0x1414ede60       ; preservado
0x14197fb99  84 C0              TEST AL,AL             ; preservado
0x14197fb9b  0F 85 8A 01 00 00  JNZ 0x14197fd2b        ; base
0x14197fb9b  90 90 90 90 90 90  NOP x6                 ; candidato
0x14197fba1  41 0F B6 4E 10     MOVZX ECX,[R14+0x10]   ; Category, preservado
```

Después de `TEST AL,AL`, los seis NOP no consultan ZF: tanto AL=0 como AL!=0 llegan por fallthrough a `0x14197fba1`. El descarte condicional a `0x14197fd2b` de este sitio deja de ejecutarse.

Diff completo base→candidato:

| Raw | Antes | Después |
|---:|---:|---:|
| `0x197f19b` | `0f` | `90` |
| `0x197f19c` | `85` | `90` |
| `0x197f19d` | `8a` | `90` |
| `0x197f19e` | `01` | `90` |
| `0x197f19f` | `00` | `90` |
| `0x197f1a0` | `00` | `90` |

**Seis posiciones, un rango, longitud sin cambios.** Todo lo demás se conserva byte por byte, incluidos otros saltos a `0x14197fd2b`, overview, roles, Category, Sell_Type, `IsHeroBanned` y su estado de slot, `.oprev`, `.oplog`, certificado y stubs. No hay `.oplist`.

Candidato:

```text
Ruta: C:/Users/Pablo/overprime-revival/server/target/agent-collection-unlock/ParagonClient-Win64-Shipping-collection-unlocked.exe
SHA-256: 8c82db7bbe592ef4010619da9683b377eddd4bf4dd1c42ab2768ff6853d8c154
Tamaño: 107014536 bytes
```

`patch_client.rs` SHA-256: `2ea3d53b2f29e7c4dca6fb20dd4b92d29a37cbfd410848cda83548e10f453abf`.

## 4. CLI selectivo

Desde `C:/Users/Pablo/overprime-revival/server`:

```bash
cargo build --offline --bin patch_client \
  --target-dir target/agent-collection-unlock/cargo-target

target/agent-collection-unlock/cargo-target/debug/patch_client.exe \
  --input target/agent-runtime-probe-integration/ParagonClient-Win64-Shipping-runtime-probe.exe \
  --output target/agent-collection-unlock/ParagonClient-Win64-Shipping-collection-unlocked.exe \
  --unlock-collection-heroes
```

El modo:

- exige SHA52ad y bytes originales `0f858a010000`;
- detecta seis NOP y rechaza una actualización idempotente;
- usa el guard global `input==output`;
- sólo admite `--input`, `--output` y `--overwrite` además del flag;
- verifica mapping raw/VA y exactamente seis diferencias antes de escribir;
- no recalcula cabeceras ni toca secciones, porque el requisito es preservar todos los demás bytes.

## 5. Validación real

Rust/Cargo, todo correcto:

```text
rustfmt --edition 2024 src/bin/patch_client.rs
cargo check --offline --bin patch_client --target-dir target/agent-collection-unlock/cargo-target
cargo fmt --check
cargo test --offline --bin patch_client --target-dir target/agent-collection-unlock/cargo-target
cargo build --offline --bin patch_client --target-dir target/agent-collection-unlock/cargo-target
```

`cargo test`: 0 pruebas unitarias, resultado ok.

Diff independiente:

```text
cmp -l base candidato | wc -l  => 6
posiciones cmp one-based: 26735004..26735009
valores octales: 17/205/212/1/0/0 -> 220 en las seis posiciones
longitudes base/candidato: 107014536 / 107014536
```

Ghidra sobre el EXE real:

- importación temporal sin autoanálisis y posterior `-noanalysis -readOnly`;
- CALL `0x1414ede60` y TEST preservados;
- NOP exactos en `0x14197fb9b..0x14197fba0`;
- continuación `0x14197fba1` conserva lectura de Category;
- flujo incondicional para cualquier AL;
- `.oprev` y `.oplog` presentes, `.oplist` ausente;
- resultado `ghidra-unlock-summary.tsv`: **ok**. Desensamblado en `ghidra-unlock-disassembly.tsv`.

Rechazos CLI ejecutados sin crear salida:

- base incorrecta SHA585d9ccb…;
- entrada ya parcheada;
- `input==output`, con hash del candidato sin cambios;
- combinación con `--update-collection-population-probe`;
- combinación con `--skip-onboarding`;
- combinación con `--guest`.

## 6. Política, límites y handoff

La política local `unlock_collection_heroes` elimina una única exclusión de población por disabled. No modifica activación oficial, posesión de red, ProductClientData ni el helper global. Overview, roles, Category, Sell_Type y demás guards todavía pueden impedir una entrada. En particular, el duplicado de producto documentado para Khaimera no se fuerza a pasar Category/Sell_Type.

La validación es binaria/estática. No se ejecutó cliente/UI, no se instalaron Steam/client-patched, no se reiniciaron servicios y no se descargó/instaló software. No se afirma todavía que los 41 héroes sean visibles o seleccionables.

Se eliminan `cargo-target` y `ghidra-temp`; se conservan candidato, manifiesto, fuente del validador y evidencias.

**Handoff:** el orquestador desplegará este hash exacto con respaldo y coordinará la comprobación visual. Esta entrega no despliega ni añade ninguna otra corrección.
