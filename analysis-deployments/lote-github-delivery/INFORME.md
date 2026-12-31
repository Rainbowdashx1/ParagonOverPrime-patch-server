# Validación de entrega en el repositorio GitHub

Fecha: 2026-12-31. **Protocolo + build de la fuente sincronizada.**

## Alcance

Se compiló la fuente actual de este repositorio y se ejecutaron dos procesos aislados del servidor resultante: ruta local en19101 y control dedicado en19102. No se ejecutó Paragon ni se alteraron los cinco servicios del entorno del usuario.

Comandos:

```bash
cargo fmt --all -- --check
cargo test --offline --target-dir target/github-validation
cargo build --offline --target-dir target/github-validation
cargo build --offline --release --target-dir target/github-validation
```

Todos terminaron correctamente; el crate conserva cero tests unitarios y no hubo fallos.

La sonda TCP usó welcome, framing y AES reales de la librería compilada en el repositorio. Validó:

- `custom_ls_info result:0` sin membresía y sin `gameWaitRoom`.
- `gameWaitRoom` antes de `mm_matched` para tipos3/9.
- Sala preparada exactamente igual a la aceptada, con cinco jugadores por equipo.
- `custom_ls_gameStart_Not UseDediServer:false`, sin `force_join` ni marcador embebido.
- `mm_server_full:true` como segundo mensaje independiente.
- Control dedicado con `UseDediServer:true` y `force_join match_type:3`.

Resultado final: `GITHUB_DELIVERY_TCP_PASS cases=3`.

## Hashes

| Elemento | SHA-256 |
|---|---|
| `server/src/rooms.rs` | `30c3a96cce9c893ba8fc4f40f6421b2605650f1d9cd320ffda2a0e8af71024b6` |
| Debug de validación | `334fbf2dfc463a9c7c66248c8bf2768ba124242f67091547f6265e06464fd7d5` |
| Release de validación | `5ff968b406c1ddce4a9bff720d1dad6509edb3615b521de0db155d7df4bf45f5` |

Evidencias: `native-type3.jsonl`, `native-type9.jsonl`, `dedicated-control.jsonl`.

La primera invocación del arnés se detuvo porque esperaba `custom_ls_info` antes de `login_load_ok`; se corrigió sólo el arnés para esperar el protocolo indicado y se repitió la batería completa. No fue un fallo del servidor ni modificó producción. Los procesos aislados fueron detenidos y `server/target/github-validation` se elimina antes del commit.
