# Matriz de validación

**Corte actual 2026-12-31:** servidor `16463d8b…`, release `e4594761…`, cliente `a4f258a5…`, lobby `77224115…`, frontal `--custom-standalone`. **V positiva de partida/combate y ausencia de «Conexión en espera».** Sala preparada y reutilizada, limpieza posterior independiente y `custom_ls_info result:0` sin membresía desplegados. P postdeploy para VSIA y Custom info; OFF conserva dedicado y `matches.json` permanece idéntico. Sólo falta V final del aviso de partida personalizada antes de publicar. Servicios actuales: `bash-3cq12180`, `bash-xksp9jae`, `bash-hbplv5mv`, `bash-zuwbxuyj`, `bash-pbbpkqcj`. P=protocolo/offline, V=visual, C=cliente/captura, S=fuente no integrada, R=investigación parcial, B=bloqueado. Las tablas posteriores conservan sus cortes históricos.

## 1. Colección: candidatos, crash y rollback

| Elemento | Estado desplegado | Evidencia | Resultado/límite |
|---|---|---|---|
| Catálogo de red 41/227/58 y `user_equip_not` | Sí | P/C | Datos llegan; no crean slots visuales por sí solos. |
| Catálogo universal cuenta existente/nueva | Sí | **P comparada** | GUID real y GUID nuevo reciben listas idénticas 41/227/58; `agent-unlocked-catalog/universal-accounts.tsv`. |
| Triple1082 (218/188/81) | Heredado en actual | P estática; V histórica negativa | Lobby volvió, pestañas siguieron vacías con ese corte. |
| Direct-tabs585d + `.oprev` | Heredado en actual | P estática; V histórica negativa | Usuario confirmó apertura/lobby, pero placeholders/coreano persistieron. |
| Sonda v2 52ad + `.oplog` | Heredada en actual | C/P | Hooks ejecutados, settings0, firstHero0, pending/selected/widget0; Aspectos/Gesto guards alcanzados con héroe0. |
| Population-probe cdf + `.oplist` | **Retirado** | **Crash: dos cierres al abrir Héroes, V** | No reinstalar. No es antecesor lineal del actual; se revirtió antes de8c82. |
| Rollback cdf →52ad | **Completado** | Hash verificado | Ocurrió antes de collection-unlock. |
| Auditoría cdf | Investigación | R/P de decoder | `0x20=catalog_index`; índice8/clase nula. Guarda UObject omitida es hipótesis, no RIP confirmado. |
| Collection-unlock8c82 | Histórico, superado | V positiva de población + P estática | Los héroes aparecen; el cliente actual continuó con ownership y contenido. |
| Ownership universal héroes/skins/emotes | **Desplegado en 4dca** | **V positiva + P comparada** | Catálogo y posesión para GUID nuevo/antiguo, sin compras/saldo/historial. |
| Karma universal | **Desplegado en 4dca/3689** | **V positiva de lobby + P PC159/PS79/PS80** | 15 IDs reales; efectos de combate y persistencia extrema siguen separados. |
| Alcance NOP | Actual | P estática | Omite sólo JNZ IsHeroDisabled en población. Overview/roles/Category/Sell_Type/bans siguen activos. |
| Vista/Aspectos/Gesto | Desplegado en4dca | **V positiva de lobby** | Aspectos/gestos visibles; duplicados de rueda corregidos por P postdeploy. |
| Maestría | Ruta común | V histórica positiva | Repetir con selección actual; `hero_id:0` histórico mostró desconexión de lista. |
| Selección manual/persistencia | Actual por probar | P de código anteriores | Cambiar héroe/skin/gesto, pestañas y reconexión; sin V actual. |
| ProductClientData Activated writer | Sin contrato | R/B | Constructor mapa vacío; writer no identificado. No proponer JSON. |
| ProductDataMap/filtros | Investigación cerrada | P estática/assets | GameInstance+2f8, DataManager+11f8, Category+10, Sell_Type+30, 41 productos ordinarios. |

## 2. Bloqueos actuales de inicio de partida

| Elemento | Estado | Evidencia | Resultado/límite |
|---|---|---|---|
| Botón/flujo Fake_AI_2 | **Aceptación desplegada; viaje falla** | **V positiva + C frontal/UDP** | Popup y mm_accept9 confirmados. Welcome/Netspeed/Join completos; snapshot Actor732 sin ACK y cierre del cliente. |
| Activación OpenPopup(2) `e84f08d6…` | **V positiva de apertura/aceptación** | Usuario + captura + tipo/ABI/ASLR/SEC_IMAGE PASS | Sólo JustMatched llama OpenPopup; aceptación manual. No equivale a partida. Informe `lote-main-lobby-openpopup`. |
| Snapshot inicial Actor732 | **NACK reproducido; causa runtime pendiente** | Tres capturas + análisis Ghidra | Nueve bunches completos y secuencias correctas; acotado a PC/canal1 o PlayerState/canal4. f3b: canal previo incompatible confirmado y BaseEngine Voice1. Asignación correcta Actor2-5 y remotos/Pawn desde6 en implementación; sin V todavía. GameState NetGUID2 se conserva. |
| Viaje/mapa/draft/spawn/IA/combate | **Sin V** | No hay ClientHello/ClientRestart/JoinBattle posterior | `VS_AI round started` sólo indica creación Rust de RoundMatch. |
| Negociación Fake_AI_2=9 | **Desplegado + P postdeploy** | TCP real19001 + revisión independiente | Lobby3/5/9, matched3/9, force_join y estado restaurado. No es V ni partida completa. |
| Guard de mezcla de rondas | **Corregido** | Ronda3+unión9 y9+3, más uniones coherentes | Reset antes de bots/roster/snapshot; no encola modo incorrecto. |
| Versión de lobby | **Desplegado + P postdeploy** | Parser nativo + TCP real | `newest_client_version:"1.1.0"` escribe `MasterServerClientData+0x88`; evita el aviso de actualización. Falta V del guard y mm_request posterior. |
| Sonda selection v2 `666a…` | **Diagnóstico completado** | Autor+revisor; índices/RAX/ABI/ASLR PASS | Selección/setter escriben9. Informe `selection-results`. |
| Sesión v3 `87bf…` | **Completada** | V de lobby + 61 registros + captura | Botón bloqueado, click sin precheck/mm_request; PartyUpdated rechazado. Informe `runtime-results-v3`. |
| Sonda OPRP0004 v2 `0a70…` | **Retirada** | Dos terminaciones C/WER `0xc0000005` | Sin probe.bin ni base/RIP contextual. El defecto de slots compartido se corrigió en v3. |
| Sonda OPRP0004 `71c9…` | **Retirada** | **Crash V antes del lobby** + P estática posterior | Defecto ASLR confirmado en dispatch; atribución del RIP no disponible. Rollback histórico completado. Informe `runtime-probe/crash-analysis`. |
| Región vacía | **Desplegada, P postdeploy** | TCP real19001 | `""→Local`, explícitas conservadas, lobby/inventario/party intactos. El ACK no garantiza setter de región deseada. |
| Aviso Custom deshabilitada | **Causa corregida/desplegada, P postdeploy** | Ghidra + TCP real | Faltaba mapa `match_type:5`; ahora lobby tiene3 y5. Falta V de popup/create desde UI. |
| Penalización/perfil | **Descartado como causa inicial** | R estática cerrada | Constructor `0x14151f830` pone `penalty_level(+0x268)=0`; `profile_userrecord` es otro contrato. |
| Guards posteriores de click | Identificados | R estática | Plataforma, versión, restricción y cola; no se afirma cuál se ejecuta en la sesión visual. |

## 3. Custom standalone desplegado

| Elemento | Estado | Evidencia | Resultado/límite |
|---|---|---|---|
| Frontal `--custom-standalone` | **Sí** | P postdeploy | Servicios actuales dcd71; flag sólo Overprime. |
| Lobby mapas VS IA+Custom | **Tipos3 y5** | **P postdeploy** | Agolith duplicado por match_type; corrige selector Custom vacío, sin V aún. |
| `OVERPRIME_CUSTOM_STANDALONE=1` | Lanzadores | Fuente verificada | Activa flag en local/red; OFF conserva dedicado. |
| Sala Agolith, un humano | Sí | P postdeploy | Create y roster válidos; segundo humano rechazado por diseño standalone. |
| Añadir/actualizar/borrar bots | Sí | P aislada/postdeploy | Slots0..4, posiciones0..5, capacidad/host/héroe validados. |
| Bot de control Grux1006/Jungle5 | Sí en protocolo | **P postdeploy** | Skin base1006001, `gameWaitRoom` conserva bot; sin V. |
| Gamestart standalone | Sí | **P postdeploy** | `UseDediServer:false`, sin `force_join`, `?listen` o directiva. |
| Modo OFF dedicado | Conservado | P de control | `UseDediServer:true`, force_join/directiva Custom anteriores. |
| Viaje/carga Custom | No validado | Pendiente V | El push compatible no prueba ClientTravel real. |
| Draft/Activated90/spawn | No validado | Pendiente V | No confundir roster JSON con actores en mundo. |
| Bot visible/posesión/BT | No validado | R estática + pendiente V | Cadena nativa candidata existe; ejecución no reportada. |
| Movimiento/habilidad/daño | No validado | Pendiente V | No hay IA o combate confirmado. |
| Clasificación del modo | Actual | Hecho de arquitectura | Custom local standalone, **no VS_AI/listen/quick play**. |

Resultado exacto:

```text
PASS deployed Custom standalone: inventory41/227/58; room+bot Grux/Jungle; start UseDediServer=false; no force_join/directive
```

## 4. Bots dedicados y configuración candidata

| Elemento | Estado | Evidencia | Resultado/límite |
|---|---|---|---|
| `bot_replication` agente88 | Integrado y compilado en b450 | P UDP aislada | AIController/PS, roster, draft, PreviousPlayerInfos, retransmisión. |
| Config activa `round-teams.json` | Un humano/equipo1, cero bots | Fuente/estado verificado | No tiene array `bots`; no hay bots dedicados activos. |
| Candidata cinco enemigos | **No instalada** | Parser P solamente | `local-vs-ai-five-enemies.json`; no describir como config activa. |
| Draft con bots | Capacidad compilada | P | Identidad/selección; no Pawn, cerebro, IA o combate. |
| Autoridad NM_Client | Límite nativo | R estática cerrada | OnRep no inicia OnPossess; Brain/Blackboard no replicados. |
| Custom standalone autoridad | Ruta recomendada | R estática + P frontal | SpawnUnit→Possess→ReceivePossess→BT pendiente de ejecución visual. |
| Listen host | Fase posterior | R/B | URL/NetDriver/auth/fanout abiertos; no es el test actual. |

## 5. Pawn skins derivadas y gameplay

| Elemento | Estado | Evidencia | Resultado/límite |
|---|---|---|---|
| `hero_skin_runtime` | **Registrado/integrado en game.rs/lib, compilado b450** | P live-source | Ya no es módulo aislado. |
| 227 selecciones/908 planes | Capacidad desplegada | P | Cuatro combinaciones, 227 full Skill+Inventory. |
| Base y1002006 local/remoto | Capacidad desplegada | P | Clases/exports/bunches exactos; sin apariencia visual o partida. |
| Compatibilidad base | Conservada | P | 164 planes base idénticos, allocator sin colisiones. |
| `game_inventory_runtime` | Compilado | P de integración | `inventory_rpc_handler=None`; no se instala InventoryRuntime. |
| Compras/venta/combine/swap/undo | No funcionales | P decode/reglas | Pawn InventoryManager no equivale a tienda configurada. |
| Skills/daño/cooldown | No funcionales | P decode/R | Siete Skill RPC decoded-only; draft/BT no ejecuta por sí solo combate. |
| Movimiento/Agolith | Bloqueos abiertos | P/B | Sin física completa ni hits aceptados para rutas que los requieren. |
| Perfil | S | P standalone histórica | `profile_responses.rs` sigue sin registrar/conectar. |

## 6. Acceso, tutorial y fases posteriores

| Elemento | Estado | Evidencia | Resultado/límite |
|---|---|---|---|
| Login/lobby/Local0 | Servicios actuales | V histórica + P común | Sin nueva V de8c82; regresión Haz click quedó atrás. |
| Tutorial4/overlay1:3 + guard nativo | Heredado | P/V históricas | Replay/acceso con GUID nuevo requieren V si se cambia política. |
| Party único/VS_AI | Infraestructura común | P | No es el objetivo del primer test Custom; botón/partida VSIA sin V actual. |
| Privadas multi-jugador | Fase2 | P de componentes | Custom standalone actual admite un humano; listen no cerrado. |
| Matchmaking/quick | Fase3 | P de autómata | No priorizar como producto terminado antes de colección+bots/privadas. |

## 7. Pruebas manuales pendientes

### Cliente actual8c82

1. Abrir manualmente Steam/client-patched actual y llegar al lobby.
2. Héroes/Colección: Vista, Aspectos, Gesto y Maestría por separado.
3. Registrar si aparecen héroes reales, textos, skins/gestos y si se puede elegir manualmente.
4. Cambiar héroe/skin/gesto, pestañas y reconexión; cerrar después para conservar `.oplog`/`probe.bin` de la sesión.
5. Si hay crash, reportar versión8c82 y ruta exacta; no reinstalar cdf.

### Custom standalone con bot

1. Partida personalizada → sala `LV_Agolith_P`.
2. Añadir un bot enemigo, primer control Grux/Jungle si la UI lo permite.
3. Iniciar y reportar por separado: viaje/carga, draft, Activated90, spawn humano/bot, posesión/BT, movimiento, habilidad y daño.
4. No etiquetar el resultado como VS_AI/listen/quick ni asumir IA por ver una entrada de draft.

Hasta recibir estos resultados, collection-unlock es candidato P y Custom standalone es P de frontal con cadena de IA estática.
