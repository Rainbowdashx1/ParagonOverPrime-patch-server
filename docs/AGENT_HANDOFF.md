# Handoff técnico

## Lectura inicial

1. `AGENTS.md`: restricciones de reconstrucción, ownership y artefactos activos.
2. `docs/STATUS.md` y `docs/PROJECT_STATE.md`: resultado actual y límites.
3. `docs/VALIDATION_MATRIX.md`: separación V/C/P/S/R/B.
4. `docs/ARCHITECTURE.md`: frontal, Custom standalone, ruta dedicada y cadena de parches.
5. `docs/PATCHING.md` y `docs/patch-manifests/`: reproducción exacta de bytes.
6. `docs/FEEDBACK_LOG.md`: historial sin reescribir crashes ni regresiones.
7. El informe específico del subsistema antes de modificar código.

Los informes de agentes describen su entrega o despliegue en una fecha. El resumen consolidado resuelve las contradicciones entre cortes.

## Hechos que no deben reabrirse sin evidencia nueva

- La partida Custom standalone con bots nativos es V positiva. No es una partida VS_AI ni una partida dedicada Rust.
- El draft permite héroes y Aspectos; lobby Equipment sigue sin request. Son rutas UI diferentes.
- El dropdown de bots parte de seis candidatos nativos, no de una lista de 41 oculta.
- Catálogo de red y posesión visual son contratos distintos. Entregar 41/227/58 no basta para poblar widgets.
- AIController/PlayerState replicados no inician BehaviorTree en un `NM_Client`.
- `cdfc9acd…` fue retirado por crashes; no reinstalarlo ni insertarlo en la cadena.
- El latch de gamestart evita pushes repetidos; conservarlo.

## Frentes abiertos

### Equipment en lobby

Cliente `131b`: fallback HeroID presente y binariamente verificado, preview correcta, ausencia de `lobby_inven_change_equip`. Leer `analysis-lobby-data/agent-lobby-skin-equip/post-deploy-gap/INFORME.md`.

La estática localizó:

- Writer del callback: `0x141937b6c`.
- Thunk: `0x141919020` → handler `0x1419173a0`.
- Actualización tab 2: `0x141937240`; puede mostrar preview/posesión sin instalar el callback si no hubo actualización previa tab 0/1.
- Datos necesarios para decidir: `Equipment+0x2a0`, contadores de binding/thunk y, si procede, `+0x260/+0x261` para ButtonState/Enabled.

No añadir otro fallback HeroID ni cambiar red antes de distinguir binding ausente de input deshabilitado.

Ya está integrada la sonda opcional `--probe-lobby-skin-equip`: `131b → 499e6984…`, registros OPRP0006 para tab2, binding, thunk y handler. Es **fuente de diagnóstico no instalada ni ejecutada**, no una corrección. El parcheador fusionado regeneró `499e` byte por byte y conservó toda la cadena `131b`. Uso, decodificación y rollback: `analysis-lobby-data/agent-lobby-skin-equip/runtime-probe/INFORME.md`; manifiesto: `docs/patch-manifests/lobby-equip-probe/manifest.txt`.

### VS IA

Leer `analysis-match-start/agent-vs-ai-button/post-profile-gate/` y `empty-region-gate/`. `my_profile.region=Local` ya alcanza el setter de región deseada, pero el botón continúa desactivado. Falta medición runtime del widget y sus transiciones Construct/reset/refresh.

### Bots

Leer `analysis-match-start/agent-custom-bot-hero-dropdown/INFORME.md`. La siguiente prueba discriminante es seleccionar manualmente otra opción disponible y capturar el request. No ampliar IDs sin revisar `OPHeroBTList`, BehaviorTree y soporte real por héroe.

### Privadas y matchmaking

Leer `agent-bot-listen-host/`, `agent-explicit-bot-replication/integration/` y `analysis-room-flow/`. Están abiertos MapName/URL, NetDriver, autenticación, endpoint y fanout. El autómata `mm_request/mm_accept` no es una partida rápida terminada.

## Fuentes vivas

- `server/src/overprime.rs`: transporte y frontal.
- `server/src/rooms.rs`: identidad, catálogo/loadout, Custom, bots, leave y latch.
- `server/src/unlocked_catalog.rs`, `karma_catalog.rs`: catálogos reales.
- `server/src/game.rs`, `unreal.rs`, `round_*`, `bot_replication.rs`: dedicado y replicación.
- `server/src/hero_skin_runtime.rs`: selección de clases/componentes para skins.
- `server/src/movement_*`, `gameplay_rpc.rs`, `game_inventory*`: capacidades dedicadas parciales.
- `server/src/bin/patch_client.rs`: parches con hashes/bytes de precondición.

## Builds y publicación

Antes de integrar código:

```bat
cargo fmt --all -- --check
cargo test --offline --locked --manifest-path server/Cargo.toml
cargo build --release --offline --locked --manifest-path server/Cargo.toml --bin overprime-local-server --bin patch_client
```

El crate no depende de crates externos. Las sondas temporales se mantienen bajo `server/target` y se eliminan al terminar. Una build no es evidencia visual.

`scripts/build-release.ps1` genera los assets de Windows. El workflow compila al publicar una release y también admite ejecución manual; detalles en `docs/RELEASES.md`.

No se publican clientes originales/parcheados, proyectos Ghidra, dumps, capturas, estado, respaldos ni binarios dentro del Git. Los ejecutables propios se adjuntan como assets de release.
