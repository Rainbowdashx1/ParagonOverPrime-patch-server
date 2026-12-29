# Parche final de contenido: héroes, skins, Karma y visibilidad Aspectos/Gesto

**Fuente + artefacto de prueba. Sin despliegue ni validación visual.** Compone la visibilidad validada sobre el candidato Karma actual cad115, conservando héroe, skin, Karma, población y direct-tabs. Steam/client-patched no se tocaron.

## Base y cambios nuevos

Base verificada:

```text
server/target/agent-karma-current/ParagonClient-Win64-Shipping-karma-unlocked.exe
SHA-256 cad11569b9b0c910e9cfab9bb7dfb8352e6ea7d5629ac60960b07e8ba38434d4
107014536 bytes
```

Precondiciones comprobadas: Karma4, HasHero `EB 0F`, HasSkin `90 90`, seis NOP de población y ambos contextos de 16 bytes.

Cambios nuevos:

| Área | Raw | VA | Antes | Después | Fallthrough |
|---|---:|---:|---|---|---|
| Aspectos | `0x19802e8` | `0x141980ce8` | `0f 85 9f 01 00 00` | seis NOP | `0x141980cee` |
| Gesto | `0x197e185` | `0x14197eb85` | `0f 85 98 02 00 00` | seis NOP | `0x14197eb8b` |

Contextos originales exigidos:

```text
Aspectos raw 0x19802e1: E8 3A F1 BB FF 84 C0 0F 85 9F 01 00 00 48 8B CF
Gesto    raw 0x197e17e: E8 8D 04 BC FF 84 C0 0F 85 98 02 00 00 48 C7 45
```

Total nuevo: **12 posiciones**. Los CALL/TEST disabled quedan intactos; sólo se elimina el descarte condicional.

## Candidato final

```text
Ruta: C:/Users/Pablo/overprime-revival/server/target/agent-content-unlock/ParagonClient-Win64-Shipping-content-unlocked.exe
SHA-256: 4dca7d970a8cdf446784beec2e6a8bc7e0722833310d460e45c267df1044bc27
Tamaño: 107014536 bytes
```

Diffs independientes:

- contra **cad115**: 12 posiciones de visibilidad;
- contra **27429**: 16 posiciones = Karma4 + visibilidad12;
- contra **8c82**: 19 posiciones = HasHero1 + HasSkin2 + Karma4 + visibilidad12. Los seis NOP de población ya están en 8c82.

Todos los demás bytes se conservan: Category, Display, Sell_Type, HeroID, clases, AddChild, owned/banned, Karma, héroe, skin, población, `.oprev`, `.oplog` y stubs. No hay `.oplist` ni secciones nuevas.

`patch_client.rs` SHA-256: `d53235fc306ebe51720f21e990ced8c243ad2e8143a39da0297e62173a0e113e`.

## Seguridad de IDs

Se reutiliza la auditoría de `agent-detail-skin-emotion-lists/visibility-unlock`:

- Aspectos: 227 entradas de catálogo, 41 grupos nativos por HeroGroupID, hasta 186 no base, 41 base implícitas, cero EditorOnly jugables con productos y cero grupos jugables inválidos.
- Gesto: 58 filas reales, 25 globales y 33 específicas; sólo filas existentes con HeroID cero o héroe actual antes del branch.

No se insertan IDs, productos, activaciones ni inventario. Los límites son conjuntos potenciales estáticos; no se simula orden runtime de ProductDataMap ni guards posteriores de widgets.

## CLI

Desde `C:/Users/Pablo/overprime-revival/server`:

```bash
cargo build --offline --bin patch_client \
  --target-dir target/agent-content-unlock/cargo-target

target/agent-content-unlock/cargo-target/debug/patch_client.exe \
  --input target/agent-karma-current/ParagonClient-Win64-Shipping-karma-unlocked.exe \
  --output target/agent-content-unlock/ParagonClient-Win64-Shipping-content-unlocked.exe \
  --unlock-skin-emotion-visibility
```

El modo exige hash cad115, Karma/héroe/skin/población, ambos contextos16 y bytes originales. Detecta idempotencia, `input==output` y flags incompatibles; exige exactamente 12 diferencias y tamaño idéntico.

## Validación

Correctos: rustfmt, `cargo fmt --check`, `cargo check --offline`, `cargo test --offline` y build offline con target `agent-content-unlock`. `cargo test` ejecutó 0 pruebas unitarias.

Ghidra sobre el EXE real, importación sin autoanálisis y proceso `-noanalysis -readOnly`:

- Aspectos y Gesto: seis NOP y fallthrough correctos;
- CALL/TEST disabled preservados;
- Category/Display, lookups y AddChild preservados;
- Karma4, HasHero, HasSkin y seis NOP de población preservados;
- `.oprev`/`.oplog` presentes y `.oplist` ausente;
- `ghidra-content-summary.tsv`: **ok**.

Rechazos CLI sin crear salida: base 27429 sin Karma, visibilidad ya aplicada, `input==output`, combinación con `--unlock-karma`, `--update-collection-population-probe` y `--guest`.

## Límites visuales y handoff

No se ejecutó UI/cliente, no se reiniciaron servicios, no se editó otro Rust y no se instalaron Steam/client-patched. No se afirma todavía el número exacto de tarjetas visibles, lock/equipar, selección/ACK o comportamiento con cuenta existente/nueva. Selección Karma, draft, PS79 y efectos en partida mantienen sus límites propios.

El orquestador desplegará este hash exacto con respaldo de **27429**. Esta tarea no despliega. Se eliminan `cargo-target` y `ghidra-temp`; se conservan candidato, manifiesto y evidencias en este directorio.
