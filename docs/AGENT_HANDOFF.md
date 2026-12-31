# Handoff operativo para futuros agentes

Corte actual: **servidor `16463d8b…`, release `e4594761…`, cliente `a4f258a5…`, lobby `77224115…`**. **V positiva de partida y combate VSIA y de la desaparición de «Conexión en espera» y del aviso de partida personalizada.** La implementación es una adaptación al host Custom5 nativo: `mm_request` prepara una sala 5v5 antes de `mm_matched`; `PendingMatch` conserva la instancia y `mm_accept` la reutiliza. Después se envía `mm_server_full` como mensaje independiente para limpiar el estado. `custom_ls_info` sin membresía devuelve `result:0`; salas reales conservadas. OFF conserva la ruta dedicada anterior y `matches.json` permanece en `0c491cc1…`. Servicios: `bash-3cq12180`, `bash-xksp9jae`, `bash-hbplv5mv`, `bash-zuwbxuyj`, `bash-pbbpkqcj`. Evidencia final: `analysis-deployments/lote-vs-ai-prepared-room/`, `lote-vs-ai-clear-after-start/` y `lote-custom-info-no-room/`. El servidor Unreal dedicado original sigue siendo trabajo separado y no se presenta como completado.

## 1. Leer en este orden

1. `AGENTS.md`: restricciones, ownership, artefactos activos y despliegue transaccional.
2. `docs/PROJECT_STATE.md`: estado consolidado, hashes, servicios, incidentes y contradicciones.
3. `docs/VALIDATION_MATRIX.md`: separación P/V/crash/rollback/candidato.
4. `docs/ARCHITECTURE.md`: Custom standalone, bots dedicados, Pawn227, ProductClientData y mapa de parches.
5. `REVISION_ACTUAL.md`: dos pruebas manuales actuales; el orquestador no lanza el cliente.
6. `docs/FEEDBACK_LOG.md`: historial visual sin reescribir fallos antiguos.
7. Lotes actuales:
   - `analysis-deployments/lote-collection-unlock/INFORME.md`.
   - `analysis-deployments/lote-custom-standalone/INFORME.md`.
8. Colección, en este orden:
   - `analysis-lobby-data/agent-collection-unlock/INFORME.md`.
   - `analysis-lobby-data/agent-selection-runtime-probe/direct-tabs/INFORME.md`.
   - `analysis-lobby-data/agent-hero-list-population/INFORME.md`.
   - `analysis-lobby-data/agent-hero-list-population/state-map-writers/INFORME.md` — corrige nombres/offsets del informe padre.
   - `analysis-lobby-data/agent-selection-runtime-probe/population/crash-analysis/INFORME.md`.
9. Bots y autoridad:
   - `analysis-match-start/agent-bot-standalone-integration/INFORME.md`.
   - `analysis-match-start/agent-explicit-bot-replication/integration/INFORME.md`.
   - `analysis-match-start/agent-bot-ai-runtime/INFORME.md`.
   - `analysis-match-start/agent-bot-listen-host/INFORME.md`.
10. Pawn derivado:
    - `analysis-lobby-data/agent-derived-skin-runtime/integration/INFORME.md`.
    - `integration/live-validation.tsv` — estado integrado y batería908; el informe principal anterior describe una fase más temprana.
11. Historial de parches, sólo si hace falta reconstruir bytes:
    - `lote-catalogo-party-vsa`, `lote-direct-tabs`, `lote-runtime-probe`, `lote-population-probe` bajo `analysis-deployments/`.
    - Manifiestos en `server/target/agent-*-integration/` y `agent-collection-unlock/`.

Los informes de agentes describen su entrega inicial. “No registrado/no desplegado” en agente88, agente89 o collection-unlock está superado por integración/lotes posteriores; contrastar siempre con `lib.rs`, `game.rs`, `main.rs` y hashes actuales.

## 2. Qué hacer primero y qué no adelantar

### Prioridad inmediata

El cliente actual `4dca7d97…` ya tiene V positiva de héroes/Aspectos/Karma en lobby. Los dos gates previos quedaron identificados:

- VS IA: `0x1414fb5c0` exige región deseada con longitud suficiente antes de `mm_request`. El ACK vacío→Local está desplegado, pero escribe la región global; no garantiza el setter `0x141500b00` del estado deseado. El enabled del botón sigue sin causa visual cerrada.
- Custom: `0x14198c5d0` mostraba `ERR.Service_102` porque el selector estaba vacío. `0x14198ec40` exige `use && !lock && match_type==5`. Ya se desplegó la segunda entrada Agolith tipo5 conservando tipo3; create/addbot/gamestart pasó postdeploy.

La V posterior mostró Custom con únicamente host, sin AddBot/Start. `agent-custom-room-slots` descartó placeholders y demostró que host/controles comparan `my_profile.account_id` con `RoomPlayer.UserLoginID`; tipo6 no exige diez participantes. El lote `session-profile` ya despliega `oneway.my_profile` (GUID+nickname+Local), respuesta self y leave. P postdeploy pasó dos GUIDs/AddBot/Start/leave; falta V nueva de slots y carga.

Para VS IA, la apertura/aceptación de OpenPopup(2) ya tiene V positiva y la captura confirma mm_accept9/force_join9. El problema actual está después de NMT_Join: el cliente no confirma el snapshot Actor732 y cierra. Los nueve bunches y secuencias son coherentes; la rama de NACK quedó acotada a PC/canal1 o PlayerState/canal4. La siguiente medición debe leer canal/flags y bit de exports en el receptor nativo, sin alterar la lógica. No repetir party, SetButtonEnabled, activación del popup ni cambios de mm_matched. No modificar mapa, match_type, exports, UniqueId o roster sin un fallo demostrado. `71c9…` y `0a70…` siguen retirados. Investigación actual: `analysis-actor-bootstrap/agent-snapshot-nack/INFORME.md` y `agent-snapshot-content/INFORME.md`.

La prioridad inmediata es la **V de Custom con bot**: sesión nueva → crear Agolith → cinco slots/equipo y AddBot → bot enemigo → iniciar. Separar controles, viaje, draft, Activated90, spawn, posesión/BT, movimiento, habilidad y daño.

Lotes actuales: `lote-region-default/`, `lote-custom-map-type5/` y `lote-session-profile/`. Investigaciones: `agent-vs-ai-button/empty-region-gate/`, `agent-custom-room-slots/`, `agent-request-userprofile/`, `agent-profile-integration/`. Penalización quedó descartada: constructor con valor cero.

No reabrir población de héroes, ProductClientData, metadata de skins ni IA de NM_Client sin una discrepancia nueva; esas rutas están cerradas o superadas para el objetivo inmediato.

### Fases posteriores

- Privadas/listen: cerrar MapName frente a URL, NetDriver, endpoint, autenticación y fanout. No lanzar Internet directamente.
- Matchmaking: existe autómata frontal, pero no es objetivo de la primera prueba ni producto terminado.

## 3. Binarios, servicios y respaldos actuales

| Elemento | Valor |
|---|---|
| Debug | `123ce4277c4cce60b60fb99ad497fb07eb8b20036ede2680b2cb0dc1bf817f47` |
| Release | `db69f20a4c7d93d17c7db260cea57fccd0158f98114ee6de8f871a872545b9db` |
| Cliente actual | `a4f258a50a1ce8d39f52196cff01a7f803eed97b28a87fa276bde79964e17795` |
| Respaldo cliente inmediato | `client-patched/ParagonClient-Win64-Shipping-before-channel-vtable-probe.exe`, `f3b5724c…` |
| Respaldos servidor Fake_AI_2 | `before-fake-ai2-debug.exe`; `before-fake-ai2-release.exe` |
| Lobby/respaldo | activo `77224115…`; `lobby_request-before-newest-client-version.json` para revertir sólo versión |

Servicios registrados y comprobados: CDN `bash-mho91w8h`/688, login `bash-3duke4lx`/17520, frontal `bash-j2qv4ryr`/5888 con standalone, UDP `bash-lfj9bzdn`/4984, ping `bash-rpdz115y`/10348.

`OVERPRIME_CUSTOM_STANDALONE=1` activa la flag frontal en ambos lanzadores. OFF conserva Custom dedicado. UDP mantiene equipos/seed/skip/rule0.

## 4. Colección: no repetir trabajo cerrado

### Cadena lineal actual

```text
1082d843… triple
  -> 585d9ccb… direct-tabs + .oprev
  -> 52adeea1… sonda v2 + .oplog
  -> 8c82db7b… collection-unlock + seis NOP
```

El actual conserva triple, direct-tabs y sonda v2. Tiene `.oprev`/`.oplog`, no `.oplist`.

Collection-unlock cambia exactamente raw `0x197f19b..0x197f1a0`, JNZ de `IsHeroDisabled` en `FUN_14197f830`, por seis NOP. CALL/TEST, Category y resto de filtros se conservan. Es política local, no Activated oficial ni contrato JSON.

### Resultados v2 ya obtenidos

No repetir otra sonda para saber si los hooks antiguos se ejecutan:

- selection/lifecycle sí se llamaron;
- `settings+0x50=0`;
- delegates presentes;
- `firstHero=0`;
- widget/pending/selected=0;
- Aspectos/Gesto llegaron a guards con héroe/pending0.

Esto acotó el problema a población/validez de slots antes del parche NOP actual. El resultado después del NOP todavía no existe.

### CDF retirado

`cdfc9acd…` no es una versión candidata válida:

- dos crashes del usuario al abrir Héroes;
- rollback52ad completado antes de8c82;
- `.oplist` sólo existe en esa rama;
- decoder corregido: tipo21/`0x20` = `catalog_index`, no subtype/fail_mask;
- registro índice8/clase nula no demuestra disabled8 ni filtros;
- guarda UObject omitida es hipótesis principal, no instrucción confirmada sin RIP/dump.

No reinstalar cdf, no pedir otra ejecución de ese binario y no presentar la auditoría como fix.

### ProductClientData: hechos que no reabrir

- GameInstance+0x2f8 = ProductClientData; constructor mapa/roles vacíos.
- Mapa base+0x28, entrada0x1c; tipo+0x10, activation+0x11.
- DataManager+0x11f8 = ProductDataMap.
- Producto+0x10 = Category; +0x30 = Sell_Type.
- 41 productos ordinarios pasan Both/Sell_Type1; duplicado Khaimera990000003 no.
- `hero_info`, product_list/product_info, SDK y banned_heroes examinados no son writers demostrados.
- Writer de claves/Activated sigue sin identificar.

No proponer `owned/enabled/activated` en JSON, no repetir escaneos raw amplios ni los lotes Ghidra que quedaron sin salida. Si la prueba8c82 exige más datos, diseñar medición pasiva desde cero; no reutilizar llamadas nativas/CDF.

## 5. Custom standalone y bots: no mezclar rutas

### Custom standalone actual

- Un humano, Agolith, bots explícitos add/update/delete por protocolos de slot.
- ACK + actualización `gameWaitRoom` separada.
- Gamestart `UseDediServer:false`, roster conservado, sin force_join/directiva/listen.
- OFF: protocolos de bots sin interceptar y gamestart dedicado anterior.
- P postdeploy exacto: Grux/Jungle, inventory41/227/58, no force_join/directive.

Esto prueba frontal/contrato, no viaje, actores ni IA. No llamarlo VS_AI/listen/quick.

### Bots dedicados agente88

Ya están registrados/integrados/compilados en b450: allocator, AIController/PS, roster, draft, PreviousPlayerInfos, canales/ACK/retransmisión.

La configuración activa no contiene `bots`. La candidata con cinco enemigos en `integration/local-vs-ai-five-enemies.json` sólo pasó parser y no está instalada. No afirmar cinco bots en runtime ni copiarla a estado activo sin transacción y objetivo de prueba.

Draft dedicado no implica Pawn, OnPossess, BT o combate. NM_Client no despierta cerebro por OnRep y Brain/Blackboard no se replican.

### Autoridad nativa

La primera ruta de IA es Custom standalone:

```text
Custom5 local -> AI+PS -> Activated90 -> SpawnUnit -> Possess
-> ReceivePossess -> BBFighter/BT Linner-Jungler -> skillBT de héroe
```

Es evidencia estática, no ejecución confirmada. Listen para amigos queda después; no añadir `?listen` al standalone actual.

## 6. Pawn227, inventario y gameplay

`hero_skin_runtime` ya está registrado en `lib.rs` y usado en `game.rs` para local/remoto, inversa class/package, Skill e InventoryManager. La batería integrada pasó 227 selecciones/908 planes, base1002001 y derivada1002006, 164 planes base idénticos y allocator sin colisiones. Compilado en b450; sin V de partida/apariencia.

No reabrir metadata de las186 derivadas salvo discrepancia concreta. No volver a describir el módulo como aislado.

`game_inventory_runtime` compila, pero no se instala `InventoryRuntime`: `inventory_rpc_handler=None`. Exportar InventoryManager no proporciona balance, IDs ni contexto. No hay compras funcionales.

`profile_responses.rs` sigue sin registrar/conectar. Skill RPC sigue decoded-only; movimiento/física/Agolith conservan bloqueos. No promocionar estos límites por la nueva build.

## 7. Direcciones legacy ya cerradas

No repetir sin una discrepancia nueva:

- ActorChannel ReceivedBunch `0x143589f60`; apertura `0x1435867d0`; PackageMap writer `0x143779cb0`; ReplicateActor `0x14358db20`.
- Oodle flag bit0; ping destino27760; Login acepta firstPacket=true.
- PC max212, PS max97, héroe max50.
- ClientHello95, ClientSyncID96, Had113/revisión80843; JoinBattle122; SelectHero157/Skin158; ACK posesión66; ClientRestart40.
- ServerMovePacked39, ClientMoveResponsePacked30.
- Layout corregido héroe: ReplicatedMovement6, Owner15, PS19, Controller20; PC PlayerState18/Pawn19; PS PlayerId24/UniqueId27/Controlling58.
- RoundHandler countdown RepLayout3, RoundStatus4; SyncDraft21/GameMode23; Activated90 antes de JoinBattle.

Referencias completas: informes de `analysis-actor-bootstrap/`, `layout-correction/`, `analysis-match-start/agent-bots/` y `analysis-gameplay-rpc/`.

Procedencia: OverprimeParallel/36b26c91… y `.exe.original`/6b1abb… son binarios distintos. No usar direcciones de investigación como offsets de parcheo sin revalidación.

## 8. Flujo de trabajo y validación

1. Leer el informe más reciente y comprobar fuente/servicios vivos.
2. Respetar ownership y dejar informe en el directorio propio.
3. Declarar si el resultado será Investigación, Fuente, Protocolo, Desplegado o Visual.
4. Mantener sondas bajo `server/target`, sin dependencias, y borrarlas al terminar.
5. Validar comportamiento con vectores/handlers reales; `cargo test` sin tests permanentes no basta.
6. Preparar código/plantillas fuera de rutas activas.
7. El orquestador valida árbol, respalda pares compatibles, instala, reinicia y prueba por protocolo.
8. Registrar hashes, argumentos, tareas/PIDs, rollback y límites.
9. Pedir una prueba manual concreta; no elevar P a V.

Comandos estándar para una futura tarea autorizada, no ejecutados en esta consolidación:

```bash
cargo fmt --check
cargo test --offline
cargo build --offline
```

No ejecutar Paragon/UI ni reiniciar servicios desde tareas aisladas.

## 9. Rollback selectivo

- Cliente actuale84f→34b96: con el juego cerrado, restaurar `client-patched/ParagonClient-Win64-Shipping-before-main-lobby-openpopup.exe` sobre Steam/client-patched por coordinación. Retira la activación OpenPopup; no revierte los arreglos anteriores.
- Servidor Fake_AI_2: restaurar `server/backups/overprime-local-server-before-fake-ai2-debug.exe` y `...before-fake-ai2-release.exe`; lobby desde `lobby_request-before-fake-ai2.json`. Para revertir sólo la versión usar `lobby_request-before-newest-client-version.json`. Conservar capturas y no borrar directivas reales.
- Custom standalone OFF: informe `lote-custom-standalone`; respaldo servidor4e545 y plantillas compatibles.
- CDF nunca es destino de rollback.
- `restore-original.cmd` elimina todos los parches y no es rollback selectivo.

No ejecutar ningún rollback como parte de documentación.

## 10. Limpieza y actualización documental

- Eliminar fuentes/EXE/PDB/RMeta/targets/estados temporales propios; conservar vectores, logs y evidencias citados.
- No borrar binarios activos, state, capturas ni archivos de otros agentes.
- Cada agente actualiza su propio informe; el orquestador consolida los cinco docs y REVISION.
- Nuevos crashes: guardar hash, binario, log, contexto y rollback por separado.
- Nueva V: especificar versión exacta; una V de1082/585d/cdf no se transfiere a8c82.

Esta consolidación documental no creó sondas ni procesos. El siguiente hito útil es cerrar los guards de acceso y desplegar una corrección compatible; después se requiere V de crear/iniciar una partida con bot. No repetir población cdf, writers ProductClientData, metadata de skins ni IA de NM_Client.
