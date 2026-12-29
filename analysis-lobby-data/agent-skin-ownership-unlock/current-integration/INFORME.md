# Integración actual de HasSkin sobre HasHero

**Fuente + artefacto de prueba. Sin despliegue ni validación visual.** Integra el parche HasSkin validado por agent92 sobre la base actual que ya contiene HasHero. No se reutilizó el hash calculado únicamente sobre 8c82.

## Base y cambio

Base comprobada:

```text
server/target/agent-hero-ownership-unlock/ParagonClient-Win64-Shipping-hero-ownership.exe
SHA-256 0d278cba298d35bcf15aa8bb1443ce4111de995516d7296bff719a57b79cf18e
107014536 bytes
```

Precondiciones reales:

- HasHero raw `0x14ebda4`: `EB`; en VA `0x1414ec7a4` queda `EB 0F`, salto a `0x1414ec7b5`.
- HasSkin raw `0x14ec2ee`: `75 60`; VA `0x1414eccee`, JNZ a retorno false `0x1414ecd50`.
- La base difiere de 8c82 en exactamente el byte HasHero `74 -> EB`.

Cambio aplicado:

```text
raw 0x14ec2ee..0x14ec2f0 / VA 0x1414eccee..0x1414eccf0
75 60 -> 90 90
```

El CALL `IsSkinDisabled` y `TEST AL,AL` permanecen. Ambos valores de AL llegan ahora por fallthrough a `0x1414eccf0`. Siguen intactos `param2==1` y su retorno false, array `InventoryClientData+0x50`, count `+0x58`, comparación exacta de SkinID, stride `0x10` y retornos originales.

## Candidato

```text
Ruta: C:/Users/Pablo/overprime-revival/server/target/agent-skin-ownership-current/ParagonClient-Win64-Shipping-skin-ownership.exe
SHA-256: 27429f3eb672a090e05af23dc8647d6f65561cc97bae83f07ca67a0621c70d52
Tamaño: 107014536 bytes
```

Diffs independientes:

- frente a **0d278**: exactamente dos posiciones, `75->90` y `60->90` en HasSkin;
- frente a **8c82**: exactamente tres posiciones, HasHero `74->EB` más las dos de HasSkin.

Todos los demás bytes se conservan, incluidos los seis NOP de Colección, direct-tabs, `.oprev`, `.oplog` y stubs. No hay `.oplist`, secciones nuevas ni cambio de tamaño.

`patch_client.rs` SHA-256: `a7383a162fe590853356cd9e34daf303a82e95acb0e226d80457ed0a7d495926`.

## CLI para orquestador

Desde `C:/Users/Pablo/overprime-revival/server`:

```bash
cargo build --offline --bin patch_client \
  --target-dir target/agent-skin-ownership-current/cargo-target

target/agent-skin-ownership-current/cargo-target/debug/patch_client.exe \
  --input target/agent-hero-ownership-unlock/ParagonClient-Win64-Shipping-hero-ownership.exe \
  --output target/agent-skin-ownership-current/ParagonClient-Win64-Shipping-skin-ownership.exe \
  --unlock-skin-ownership
```

El modo exige hash 0d278, `75 60` y HasHero `EB`; detecta NOP ya aplicados, `input==output` y flags incompatibles, y exige exactamente dos diferencias antes de escribir.

## Validación

Correctos:

```text
rustfmt --edition 2024 src/bin/patch_client.rs
cargo fmt --check
cargo check --offline --bin patch_client --target-dir target/agent-skin-ownership-current/cargo-target
cargo test --offline --bin patch_client --target-dir target/agent-skin-ownership-current/cargo-target
cargo build --offline --bin patch_client --target-dir target/agent-skin-ownership-current/cargo-target
```

`cargo test`: 0 pruebas unitarias, resultado ok.

Ghidra sobre el EXE real, importado sin autoanálisis y procesado `-noanalysis -readOnly`: NOP/fallthrough HasSkin, guards de parámetro e ID, HasHero `EB 0F`, seis NOP de Colección y secciones preservadas. Resultado `ghidra-current-summary.tsv`: **ok**; detalle en `ghidra-current-disassembly.tsv`.

Rechazos CLI sin crear salida: base 8c82 sin HasHero, actualización idempotente, `input==output`, combinación con `--unlock-collection-heroes`, `--update-collection-population-probe` y `--guest`.

## Límites y limpieza

Es política local de posesión para IDs exactos ya presentes; no escribe activación de producto, ProductClientData, inventario ni JSON. IDs ausentes y `param2!=1` siguen devolviendo false.

No se ejecutó UI/cliente, no se instalaron Steam/client-patched, no se reiniciaron servicios y no se editó otro Rust. Falta validación visual de lock/equipar con la cuenta existente y una cuenta nueva. El orquestador desplegará este hash con respaldo.

Se eliminan `cargo-target` y `ghidra-temp`; se conservan candidato, manifiesto y evidencias de este directorio.
