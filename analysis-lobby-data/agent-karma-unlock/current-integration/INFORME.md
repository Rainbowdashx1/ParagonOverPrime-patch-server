# Integración actual de Karma sobre héroe y skin ownership

**Fuente + artefacto de prueba. Sin despliegue ni validación visual.** Integra los cuatro bytes Karma de agent94 sobre la base 27429 que ya contiene HasHero y HasSkin. El candidato anterior basado sólo en 8c82 no se usó como entrada.

## Base y cambios

Base verificada:

```text
server/target/agent-skin-ownership-current/ParagonClient-Win64-Shipping-skin-ownership.exe
SHA-256 27429f3eb672a090e05af23dc8647d6f65561cc97bae83f07ca67a0621c70d52
107014536 bytes
```

Precondiciones preservadas: HasHero `EB 0F`, HasSkin `90 90`, seis NOP de población, `.oprev`, `.oplog` y stubs.

Cambios exactos:

| Sitio | Raw | VA | Antes | Después | Flujo |
|---|---:|---:|---|---|---|
| PC159, nivel tras validar ID | `0x17718c0` | `0x1417722c0` | `7f 12` | `90 90` | fallthrough `0x1417722c2` |
| Draft, nivel | `0x18774da` | `0x141877eda` | `7e 08` | `eb 08` | JMP `0x141877ee4` |
| Colección, nivel | `0x1995efc` | `0x1419968fc` | `7d 08` | `eb 08` | JMP `0x141996906` |

Total: **cuatro posiciones en tres sitios**. El segundo byte `08` de draft/Colección no cambia.

Diffs independientes:

- contra **27429**: exactamente 4 posiciones Karma;
- contra **8c82**: exactamente 7 posiciones: HasHero 1 + HasSkin 2 + Karma 4. Los seis NOP de población ya pertenecen a 8c82 y no se cuentan de nuevo.

Todo lo demás permanece byte por byte, incluidos ID/espectador PC159, `IsEditorTool`, posición de draft, llamadas de bloqueo, nivel/XP, inventario, formato de red, héroe, skin, población y secciones.

## Candidato

```text
Ruta: C:/Users/Pablo/overprime-revival/server/target/agent-karma-current/ParagonClient-Win64-Shipping-karma-unlocked.exe
SHA-256: cad11569b9b0c910e9cfab9bb7dfb8352e6ea7d5629ac60960b07e8ba38434d4
Tamaño: 107014536 bytes
```

`patch_client.rs` SHA-256: `cb946aa947713fb7f06c291adeb6f0f9f8315cff644d2dc7d1412106527bc766`.

## CLI

Desde `C:/Users/Pablo/overprime-revival/server`:

```bash
cargo build --offline --bin patch_client \
  --target-dir target/agent-karma-current/cargo-target

target/agent-karma-current/cargo-target/debug/patch_client.exe \
  --input target/agent-skin-ownership-current/ParagonClient-Win64-Shipping-skin-ownership.exe \
  --output target/agent-karma-current/ParagonClient-Win64-Shipping-karma-unlocked.exe \
  --unlock-karma
```

`--unlock-karma` exige hash 27429, los tres pares originales y las precondiciones héroe/skin/población. Detecta Karma ya aplicado, `input==output` y flags incompatibles; exige cuatro diferencias y tamaño idéntico antes de escribir.

## Validación

Correctos: rustfmt, `cargo fmt --check`, `cargo check --offline`, `cargo test --offline` y build offline con target `agent-karma-current`. `cargo test` ejecutó 0 pruebas unitarias.

Ghidra sobre el EXE real, importación sin autoanálisis y proceso `-noanalysis -readOnly`:

- PC159 conserva lookup/JZ de SpellID y espectador; NOP NOP llega a `0x1417722c2`.
- Draft conserva posición y salta a `0x141877ee4`.
- Colección salta a `0x141996906`.
- HasHero, HasSkin, seis NOP de población, `.oprev` y `.oplog` preservados; `.oplist` ausente.
- Resultado `ghidra-current-summary.tsv`: **ok**.

El CALL adyacente de Colección se verificó contra el archivo real como `E8 5A 83 F3 FF -> 0x1418cec60`; está intacto y no forma parte del diff. Se corrigió esa expectativa en el validador transient, sin cambiar el candidato.

Rechazos CLI sin crear salida: base 8c82, Karma ya aplicado, `input==output`, combinación con `--unlock-skin-ownership`, `--update-collection-population-probe` y `--guest`.

## Límites y limpieza

La política sigue la ruta nativa de nivel suficiente para IDs reales; no fija nivel/XP, no inserta IDs, no cambia inventario ni añade handler Rust PC159 o formatos de red. Iconos, selección, draft, PS79 y efectos en partida quedan sin validación visual/runtime.

No se editó otro Rust, no se ejecutó UI/servicios y no se instalaron Steam/client-patched. El artefacto queda completo para componerse después con visibilidad o para una transacción posterior del orquestador; esta tarea no lo despliega.

Se eliminan `cargo-target` y `ghidra-temp`; se conservan candidato, manifiesto y evidencias de `current-integration/`.
