# Estado del proyecto Overprime Revival

**Corte actual 2026-12-31:** servidor debug `16463d8b…`, release `e4594761…`, cliente `a4f258a5…`, lobby `77224115…`. **V positiva de partida y combate VSIA; «Conexión en espera» eliminado.** La sala se prepara en `mm_request`, se reutiliza en `mm_accept` y después se limpia matchmaking con `mm_server_full` independiente. `custom_ls_info` sin membresía ahora devuelve `result:0` para evitar el aviso de partida personalizada al entrar/volver al lobby; salas reales conservadas. OFF conserva el dedicado y `matches.json` sigue en `0c491cc1…`. Sólo falta V final del aviso de sala antes de publicar. Despliegues: `lote-vs-ai-prepared-room`, `lote-vs-ai-clear-after-start` y `lote-custom-info-no-room`.

El defecto ASLR del emisor está confirmado: usaba la base preferida para calcular los trece destinos de sampler. La atribución del cierre a esa instrucción sigue siendo hipótesis fuerte sin RIP/dump nuevo. Evidencia: `analysis-match-start/agent-vs-ai-button/runtime-probe/crash-analysis/INFORME.md`; captura `1798529170111-0-…`, sin `lobby_request` ni `probe.bin`. Respaldo `client-patched/ParagonClient-Win64-Shipping-before-vs-ai-probe.exe` (`131b0bd1…`) y log histórico `probe-before-vs-ai-71c9.bin` conservados.

Servicios monitorizados actuales: CDN `bash-3cq12180`/PID17720, login `bash-xksp9jae`/PID20964, frontal `bash-hbplv5mv`/PID6924 con `--custom-standalone`, UDP `bash-zuwbxuyj`/PID20672 y ping `bash-pbbpkqcj`/PID22320. Respaldos inmediatos: `before-custom-info-no-room-{debug,release}.exe` (`8a730fc0…`/`5fcf6885…`); retirada completa VSIA: `before-vs-ai-native-local-{debug,release}.exe` (`f640a482…`/`d30d4ef4…`).

**Feedback y diagnóstico actual (2026-12-28):** la captura previa `1798435621850-1-…` mostraba región vacía, ausencia de `mm_request` y ausencia de `custom_ls_create`. Ghidra cerró el guard de request de región deseada y el guard del selector Custom (`match_type=5`). Penalización quedó descartada: su constructor la inicializa en cero. Los lotes actuales son `lote-region-default` y `lote-custom-map-type5`; ninguno equivale todavía a V de partida/bots.

## 1. Prioridades y reglas

Orden de producto fijado por el usuario:

1. **Colección y bots:** ver héroes/skins/gestos y jugar una primera partida contra bots.
2. **Privadas:** varios jugadores compartiendo salas con bots, primero local y después LAN/Internet.
3. **Matchmaking:** partidas rápidas y emparejamiento público después de las fases anteriores.

El autómata `mm_request/mm_accept` existente es infraestructura de protocolo de la tercera fase, no una partida rápida terminada.

Reglas vigentes en `AGENTS.md`:

- Ghidra/assets locales, Rust `std`, sin descargas ni datos inventados.
- Las pruebas visuales las hace el usuario; los agentes no ejecutan Paragon ni automatizan UI.
- Plantillas `responses*`, estado, binarios y cliente activo sólo se cambian en transacciones coordinadas.
- Cada agente informa en su directorio; el orquestador consolida `docs/` y `REVISION_ACTUAL.md`.
- Compilar, integrar o pasar una sonda no equivale a Visual.

## 2. Niveles de evidencia

| Código | Significado |
|---|---|
| **V** | Confirmación visual/manual del usuario, positiva o negativa. |
| **C** | Cliente real/captura o log de esa ejecución; no describe imagen sin V. |
| **P** | Protocolo/offline, vectores, handler real, TCP/UDP o batería de serialización. |
| **S** | Fuente no integrada en el binario desplegado. |
| **R** | Investigación parcial o hipótesis no cerrada. |
| **B** | Bloqueo/dato indeterminado concreto. |

**Crash** y **rollback** se registran como acontecimientos separados; no se ocultan dentro de un resultado P ni se reinterpretan como V del candidato actual.

## 3. Binarios y servicios actuales

| Artefacto | SHA-256 |
|---|---|
| `server/target/debug/overprime-local-server.exe` | `123ce4277c4cce60b60fb99ad497fb07eb8b20036ede2680b2cb0dc1bf817f47` |
| `server/target/release/overprime-local-server.exe` | `db69f20a4c7d93d17c7db260cea57fccd0158f98114ee6de8f871a872545b9db` |
| Steam y `client-patched/ParagonClient-Win64-Shipping.exe` | `a4f258a50a1ce8d39f52196cff01a7f803eed97b28a87fa276bde79964e17795` |
| Respaldo `client-patched/...before-channel-vtable-probe.exe` | `f3b5724c54a3ef0d31c6060a0ead8e9503994ef0a5a76c898065ac4f3ad85c90` |
| Respaldo `server/backups/...before-custom-start-latch-debug.exe` | `bc4aa069995d4b602471e1f340767e56603d43f0d00dab7fe02fab15a0055f20` |
| Respaldo `server/backups/...before-custom-start-latch-release.exe` | `ccdf87eb3a667a22c12cd0f9c1cf85c106776ac67b6c048fe44af020e82b687d` |
| Lobby activo `responses-auto-join/lobby_request.json` | `77224115cc5a6ccec09abc7ad119095033f0bb6ada48116c12df876b02b1c831` |
| Respaldo `server/backups/lobby_request-before-custom-map.json` | `726c7f9125bcd140c085e8cce5075599a1d0874afa8438b9bd1ca881302b6e0b` |

Hashes comprobados directamente con `sha256sum`. `cargo fmt --all -- --check` y `cargo test --offline` pasaron sobre la fuente viva; el crate no tiene tests unitarios y el target temporal fue eliminado.

| Servicio | Tarea | PID | Configuración distintiva |
|---|---|---:|---|
| CDN | `bash-mho91w8h` | 688 | `127.0.0.1:18080` |
| Login | `bash-3duke4lx` | 17520 | `127.0.0.1:19000` |
| Frontal | `bash-j2qv4ryr` | 5888 | `127.0.0.1:19001`, `--custom-standalone` |
| UDP | `bash-lfj9bzdn` | 4984 | `127.0.0.1:7777`, equipos/seed/skip/rule0 |
| Ping | `bash-rpdz115y` | 10348 | `127.0.0.1:27760` |

Los lanzadores aceptan `OVERPRIME_CUSTOM_STANDALONE=1` y lo convierten en la flag del frontal. El modo dedicado Custom permanece disponible cuando la opción está desactivada.

## 4. Cliente actual y cadena histórica de parches

La línea histórica hasta `collection-unlock` es:

```text
1082d843… triple
  -> 585d9ccb… direct-tabs, añade .oprev
  -> 52adeea1… runtime-probe v2, añade .oplog
  -> 8c82db7b… collection-unlock, añade exactamente seis NOP
```

La línea continuó con ownership de héroes/skins y el lote `content-unlock`. El **cliente actual es `4dca7d97…`**, basado en `27429f3e…`, con desbloqueo universal de héroes/skins/emotes/Karma y visibilidad de Aspectos/Gesto. Su respaldo inmediato es `before-content-unlock.exe`; no usar los respaldos históricos52ad/8c82 como rollback directo del actual.

`cdfc9acd… population-probe` fue una rama de diagnóstico aparte, retirada tras dos crashes y revertida a `52adeea1…` **antes** de instalar `8c82db7b…`. No forma parte del cliente actual.

### Contenido de la etapa histórica `8c82db7b…`

- Triple previo: selección218 + lifecycle dedupe188 + onboarding81 reubicado.
- Direct-tabs: candidatos directos Vista/Aspectos/Gesto y sección `.oprev`; Vista usa stub256.
- Sonda v2 `.oplog`: observación de selección/lifecycle, hooks directos y guards; sigue siendo instrumentación, no una reparación adicional.
- Seis NOP en raw `0x197f19b..0x197f1a0`, VA `0x14197fb9b`:

```text
0f 85 8a 01 00 00 -> 90 90 90 90 90 90
```

Esto omite sólo el JNZ que descarta por `IsHeroDisabled` durante `FUN_14197f830`. Conserva CALL/TEST, overview, roles, Category, Sell_Type, bans, ProductClientData, `.oprev`, `.oplog` y todos los demás bytes. No hay `.oplist` en el cliente actual.

Es una **política local explícita**, no activación oficial, contrato de servidor ni prueba de que los 41 héroes sean visibles/seleccionables. Informe: `analysis-deployments/lote-collection-unlock/INFORME.md`.

## 5. Diagnóstico de colección: hechos y límites

### Sonda v2 anterior

La sesión `52adeea1…` demostró mediante hooks ejecutándose:

- lifecycle y selección llamados, delegates presentes;
- `settings+0x50=0`;
- `firstHero=FUN_14194ef00(list)=0`;
- widget/pending/selected en cero;
- Aspectos y Gesto alcanzaban sus guards con héroe/pending cero.

Por tanto, el primer cero quedó acotado a población/validez de slots, no a ausencia de ejecución de los hooks. Esta evidencia no predice el resultado de los seis NOP actuales.

### Population-probe retirado

- `cdfc9acd…` produjo dos cierres abruptos al abrir Héroes: **crash histórico con V del usuario**.
- Se restauró `52adeea1…` y se verificó el hash: **rollback completado antes de collection-unlock**.
- La auditoría corrigió el decoder: para tipo21, offset `0x20` es `catalog_index`; el registro disponible es índice8/clase nula y no demuestra `disabled=8`.
- La sonda omite la validación UObject nativa antes de HeroFName. Es una hipótesis principal del crash, **no una instrucción culpable confirmada** sin RIP/dump.
- No reinstalar `cdfc9acd…` ni reutilizar su sonda como reparada.

Informe: `analysis-lobby-data/agent-selection-runtime-probe/population/crash-analysis/INFORME.md`.

### ProductClientData y filtros

Investigación cerrada en `agent-hero-list-population/state-map-writers`:

- `OP_GameInstance+0x2f8` = `ProductClientData`.
- Su constructor deja el mapa de estados y filtro de roles vacíos.
- Mapa base `ProductClientData+0x28`, entrada `0x1c`: tipo en `+0x10`, activación en `+0x11`.
- `DataManager+0x11f8` = `ProductDataMap`; fila de producto `+0x10` = Category y `+0x30` = Sell_Type.
- Población admite Category Both1/Collection_Only3 y exige Sell_Type1.
- Hay 41 productos ordinarios válidos; el duplicado Khaimera `990000003` tiene Category/Sell_Type inválidos y no se fuerza.
- El writer que inserta claves o escribe Activated **no está identificado**. Las rutas examinadas de `hero_info`, productos, SDK y bans no lo demuestran.

No proponer JSON de activación ni repetir escaneos amplios. Collection-unlock evita un filtro localmente; no cierra ese contrato oficial.

## 6. Frontal común desplegado

Se conservan del lote catálogo/party:

- Inventario 41 héroes/227 skins/58 gestos, ACK seguido de `user_equip_not` sin ACK.
- Skins base/no base persistentes y `emotion_change_equip`.
- Party vacío `party_guid=-1`, región Local, exactamente una vez por conexión tras lobby; party autoritativa conservada.
- `tutorial_state:4`, overlay `1:3` sin mutar durable y guard nativo de onboarding heredado en el cliente.

Estas rutas tienen P. La posesión de red no crea por sí sola slots visuales ni activa ProductClientData.

## 7. Custom standalone desplegado

`--custom-standalone` cambia únicamente la política de salas Custom del frontal:

- Un humano por sala, mapa `LV_Agolith_P`.
- `custom_ls_slotchangebot` añade/actualiza bots explícitos; `custom_ls_slotdeletebot` los elimina.
- Validación de host, equipos, slots0..4, posiciones0..5, héroe y capacidad.
- Sin autocompletado; se permite iniciar con cero bots.
- `custom_ls_gamestart` conserva `gameWaitRoom` y bots, devuelve `UseDediServer:false`, sin `force_join`, `?listen` ni directiva dedicada.
- Al desconectar el humano se retira una sala que quedaría sólo con bots.
- Con la opción OFF, los handlers de bots no intervienen y gamestart conserva `UseDediServer:true`, `force_join` y directiva Custom.

Sonda real postdeploy contra 19001:

```text
PASS deployed Custom standalone: inventory41/227/58; room+bot Grux/Jungle; start UseDediServer=false; no force_join/directive
```

Comprobó sala Agolith, bot enemigo Grux1006/skin1006001/Jungle5 y ausencia de cambios en `matches.json`. Es **P**, no una partida.

Esta ruta es **Custom local standalone**, no VS_AI, listen ni quick play. El usuario todavía no reporta viaje/carga, draft, Activated90, Pawn, IA, movimiento, habilidad o daño.

Informes: `analysis-deployments/lote-custom-standalone/INFORME.md` y `analysis-match-start/agent-bot-standalone-integration/INFORME.md`.

## 8. Bots dedicados, skins y autoridad de IA

### Bots dedicados agente88

`bot_replication` está registrado e integrado en `game.rs`, `main.rs`, equipos, allocator, roster, draft y `PreviousPlayerInfos`. Está compilado en `b4506c14…`; ya no es fuente aislada.

Validación P aislada: dos humanos+dos bots, aperturas/retransmisión/ACK, draft y nombres. Sin embargo:

- `server/state/front-19001/round-teams.json` activo contiene sólo un humano/equipo1 y **ningún array `bots`**.
- La candidata `analysis-match-start/agent-explicit-bot-replication/integration/local-vs-ai-five-enemies.json` contiene cinco enemigos reales y pasó parser, pero **no está instalada**.
- AIController/PlayerState/draft no crean Pawn ni inician IA. No implican combate ni composición oficial VS_AI.

### Pawn para 227 selecciones agente89

`hero_skin_runtime` está registrado en `lib.rs` y usado por `game.rs` para spawn local/remoto, búsqueda inversa class/package, SkillComponent e InventoryManager. Está compilado en `b4506c14…`.

La validación live-source/offline pasó:

- 227 selecciones y 908 planes (cuatro combinaciones de componentes).
- 227 planes completos Skill+Inventory.
- Spawn local base1002001 y derivado1002006; proxies remotos base/derivado.
- 164 planes base idénticos, 454 class/package y allocator sin colisiones.

Es P de integración/serialización, sin validación visual o partida. Tampoco instala un runtime de tienda.

### Autoridad de IA

La investigación nativa demuestra:

- Un `NM_Client` que recibe AIController/PS/Pawn no ejecuta `OnPossess` por OnRep; BrainComponent/Blackboard no son replicados y AutoPossessAI sale en cliente.
- Custom standalone tiene una cadena nativa autoritativa: creación Custom AI+PS → Activated90 → `SpawnUnit` → `Possess` → `ReceivePossess` → Blackboard/BehaviorTree.
- Ésa es la razón de priorizar el host local para reutilizar IA/assets originales, pero su ejecución real sigue pendiente de la prueba actual.
- Listen para amigos es fase posterior: `LV_Agolith_P?listen` es una opción conocida, pero MapName/URL, NetDriver, endpoint, autenticación y fanout no están cerrados.

No usar réplica dedicada de draft como evidencia de cerebro activo ni convertir listen en una receta lista.

## 9. Otros límites funcionales

- `profile_responses.rs` sigue sin registrar/conectar: **S**; respuestas vacías condicionadas a cuenta local sin datos.
- `game_inventory_runtime` está compilado, pero `inventory_rpc_handler=None`; no se configura `InventoryRuntime` por balance/allocator/contexto. No hay compras funcionales.
- Skill RPC sigue decoded-only; sin ejecución de habilidades, daño/cooldown/targeting aplicado.
- Movimiento/física y trazas Agolith conservan bloqueos; segundos spawns pueden requerir hits ausentes.
- Recompensas/saldos oficiales no publicados.
- Partidas privadas compartidas y matchmaking real no están validados visualmente.

## 10. Estado visual y rollback actual

- Lobby restaurado con triple `1082d843…`: V histórica positiva. Triple/direct-tabs `585d9ccb…` todavía mostraban placeholders: V histórica negativa.
- `cdfc9acd…`: dos crashes y rollback a52ad completado antes de collection-unlock. No reinstalar.
- Con el cliente actual `4dca7d97…`, el usuario confirmó héroes poseídos, Aspectos y Karma visibles en lobby: **V positiva**. Aspectos equipables y `SelectHeroSkin` tienen recorrido de colección/draft; gestos duplicados y Karma dedicado tienen P postdeploy.
- **V negativa vigente:** VS IA no inicia y Custom muestra el aviso de modo desactivado antes de crear sala. No hay V de viaje, draft de partida, Activated90, Pawn, bots, posesión/BT, movimiento, habilidad o daño.
- Captura `1798435621850-1-…`: party vacío llega; región vacía se confirma; sólo hay roomlist, sin create/gamestart/mm_request. Otra V con `Local` y botón bloqueado impide tratar región vacía como causa única.

Rollback selectivo del cliente actual: con el juego cerrado, restaurar `client-patched/ParagonClient-Win64-Shipping-before-content-unlock.exe` (`27429f3e…`) mediante coordinación. Conserva los arreglos anteriores y retira el lote content-unlock.

Rollback del servidor actual: restaurar `before-custom-leave-debug.exe` (`dcd71e3d…`) y `before-custom-leave-release.exe` (`6fa50446…`), con reinicio coordinado. Rollback del lobby Custom: restaurar `server/backups/lobby_request-before-custom-map.json` (`726c7f91…`) sobre `responses-auto-join/lobby_request.json` sólo para revertir mapa tipo5. Rollback de Custom standalone: informe del lote y respaldo `before-custom-standalone` (`4e54578e…`), sin la flag y con plantillas compatibles.

## 11. Contradicciones documentales restantes

- Los informes originales de agente88/agente89 dicen “no desplegado/no registrado”: describen su entrega inicial. La fuente viva y `lote-custom-standalone` demuestran integración y build b450; active config sigue zero bots.
- `agent-collection-unlock/INFORME.md` se etiqueta fuente/no desplegado; `lote-collection-unlock` fija su posterior instalación8c82. La instalación no eleva la validación a V.
- `agent-hero-list-population` conserva nombres anteriores de campos; `state-map-writers` corrige `+0x11f8=ProductDataMap`, `hero+0x10=Category`, `+0x30=Sell_Type`.
- La auditoría del crash corrige decoder/interpretación, no confirma causa de excepción ni repara cdf.
- OverprimeParallel/36b26c91… y `.exe.original`/6b1abb… son procedencias distintas; offsets de investigación no se reutilizan como parches sin revalidación.

El objetivo global permanece abierto. La próxima acción es cerrar los guards de VS IA y Custom con las investigaciones dirigidas, integrar cualquier corrección con sus artefactos compatibles y validar primero lobby/botón/create por protocolo. Después el usuario debe probar la apertura de una sala con bot y reportar por separado viaje, spawn, IA y combate.
