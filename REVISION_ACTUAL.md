# Estado actual: VSIA jugable; aviso de sala en validación final

- **Cliente:** `a4f258a50a1ce8d39f52196cff01a7f803eed97b28a87fa276bde79964e17795`, sin cambios.
- **Servidor debug/release:** `16463d8b614011e8f6bd368178649afb2ede014d1485dc5bc5f94c983095d3a0` / `e45947612b615f24b500960e971f866cf3ef4151d74628eeed805141d5a9acd9`.
- **Función validada:** el usuario confirmó partida y combate correctos. La captura registra `ls_add → state10 → 20 → 25 → 50 → 70 → 80 → 90` y el héroe1038.
- **Implementación:** adaptación al host Custom5 nativo y BehaviorTree originales; no se declara recuperado el servidor Unreal dedicado VS_AI.
- **Secuencia:** `mm_request` prepara `gameWaitRoom` y `mm_accept` reutiliza esa sala5v5. Después se envía `mm_server_full` como mensaje independiente para limpiar el estado; «Conexión en espera» ya no aparece según V.
- **Aviso de sala corregido:** `custom_ls_info` sin membresía ahora devuelve `result:0` en vez de producir el error que aparecía al iniciar y volver al lobby. Una sala real se conserva intacta.
- **Validación:** Cargo fmt/test/build PASS; baterías TCP aisladas y postdeploy para VSIA y Custom info. `matches.json` conserva SHA `0c491cc162ef9b190a0a6a8bda05fdc38ac049af3c10b0123e6e2fbd346eb713`.
- **Servicios:** CDN `bash-3cq12180`, login `bash-xksp9jae`, frontal `bash-hbplv5mv`, UDP `bash-zuwbxuyj`, ping `bash-pbbpkqcj`.
- **Evidencia:** `analysis-deployments/lote-vs-ai-prepared-room/`, `lote-vs-ai-clear-after-start/` y `lote-custom-info-no-room/`.
- **Pendiente:** confirmar visualmente que «Ya está participando en una partida personalizada» no aparece al entrar ni volver al lobby. Después se publica en GitHub.

**Prueba actual:** entrar al juego/lobby, jugar VSIA y volver; comprobar que no aparecen «Conexión en espera» ni el aviso de partida personalizada, conservando la partida jugable.

# Historial: acceso a una primera partida con bots

# Historial: `content-unlock` + Custom standalone

- **Cliente actual:** `4dca7d970a8cdf446784beec2e6a8bc7e0722833310d460e45c267df1044bc27`.
- **Respaldo:** `client-patched/ParagonClient-Win64-Shipping-before-content-unlock.exe`, SHA `27429f3e…`.
- **Incluye:** héroes poseídos, posesión de skins, visibilidad Aspectos/Gesto y 15 Karma sin nivel comunitario.
- **Servidor activo:** `b4506c14…`, `--custom-standalone`.
- **Fuente posterior no desplegada:** selección Karma dedicada PC159/PS79.
- **Pendiente V:** Aspectos/Gesto/Karma visibles/equipables y partida Custom con bots.

Detalle: `analysis-deployments/lote-content-unlock/INFORME.md`.

# Historial: `skin-ownership` + Custom standalone

- **Cliente actual:** `27429f3eb672a090e05af23dc8647d6f65561cc97bae83f07ca67a0621c70d52`.
- **Respaldo:** `client-patched/ParagonClient-Win64-Shipping-before-skin-ownership.exe`, SHA `0d278cba…`.
- **V positiva:** héroes visibles y poseídos. Aspectos/Gesto seguían vacíos en detalle antes de este parche.
- **Cambio:** dos NOP en `HasSkin`, conservando ID/inventario y el byte `HasHero`.
- **Pendiente:** Aspectos/Gesto tras este cambio, Karma universal y partida Custom con bots.
- **Servidor:** `b4506c14…`, `--custom-standalone`, sin cambios.

Detalle: `analysis-deployments/lote-skin-ownership/INFORME.md`.

# Historial: `hero-ownership` + Custom standalone

- **Cliente Steam/client-patched actual:** `0d278cba298d35bcf15aa8bb1443ce4111de995516d7296bff719a57b79cf18e`.
- **Base/respaldo:** `client-patched/ParagonClient-Win64-Shipping-before-hero-ownership.exe`, SHA `8c82db7b…`.
- **Cambio:** un byte en `HasHero`, `JZ` → `JMP`, conservando la búsqueda exacta del ID en `hero_info`.
- **Pendiente V:** héroes sin compra y selección/equipamiento. Los héroes ya eran visibles con la base. Skins/emotes/Karma continúan en trabajo.
- **Servidor:** `b4506c14…`, frontal `--custom-standalone`, sin cambios.

Detalle: `analysis-deployments/lote-hero-ownership/INFORME.md`.

# Historial: `collection-unlock` + Custom standalone

- **Cliente Steam/client-patched actual:** `8c82db7bbe592ef4010619da9683b377eddd4bf4dd1c42ab2768ff6853d8c154`.
- **Servidor debug:** `b4506c1462536e57a8b7ab1de7c66bb23bf9806c8a142a4944080d6cf9b54bb0`.
- **Servidor release:** `0493c1c2715bf3ff6b0a7c81a9f4d673c2ca7dc6989d606f7306a00f8f4bd1e5`.
- **Frontal:** activo con `--custom-standalone`.
- **Respaldo cliente actual:** `client-patched/ParagonClient-Win64-Shipping-before-collection-unlock.exe`, SHA `52adeea141cee11a099ac10994e647dd34b0bd397fe4b72ec6e83bd6873782c4`.

El usuario confirmó que `8c82db7b…` **ya muestra los héroes** en Colección. La interfaz todavía pide comprarlos; el desbloqueo de posesión de héroes/skins continúa en trabajo. Custom standalone aún no tiene confirmación visual de viaje/spawn/IA/combate.

## Histórico: prueba de colección con cliente `8c82db7b…` (superada por `4dca7d97…`)

El orquestador no lanza el cliente. Ábrelo manualmente y realiza una única sesión acotada:

1. Entra al lobby y abre **Héroes/Colección**.
2. Revisa por separado **Vista, Aspectos, Gesto y Maestría**.
3. Anota si aparecen héroes reales, nombres/descripciones, skins y gestos; indica cualquier placeholder/coreano o tarjeta repetida.
4. Si es posible, selecciona manualmente otro héroe, una skin no base y gestos. Cambia de pestaña, vuelve y reconecta para revisar persistencia.
5. Cierra el cliente y comunica el resultado exacto, incluyendo cualquier cierre abrupto. Conserva hora/capturas; la `.oplog` heredada permite revisar `analysis-lobby-data/agent-selection-runtime-probe/direct-tabs/probe.bin` después.

El cambio respecto de52ad es únicamente:

```text
raw 0x197f19b..0x197f1a0: JNZ IsHeroDisabled -> seis NOP
```

Es política local de población. Conserva overview, roles, Category, Sell_Type, bans y demás filtros. No activa productos oficialmente ni escribe ProductClientData. **La población ya quedó confirmada visualmente; el bloqueo restante es posesión/compra.**

## Prueba Custom pendiente de desbloquear el acceso

Actualmente el aviso de modo desactivado impide crear la sala. Cuando se instale una corrección validada de ese gate:

1. Entra en **Partida personalizada** y crea una sala en `LV_Agolith_P`.
2. Añade al menos un bot enemigo; para el primer control usa **Grux1006/Jungle5** si la UI lo permite.
3. Inicia y reporta por separado hasta dónde llega:
   - actualización de sala y bot visible;
   - viaje/carga;
   - draft y Activated90;
   - spawn humano y bot;
   - posesión/BehaviorTree o movimiento del bot;
   - una habilidad y daño.
4. Conserva capturas de pantalla y hora para correlacionar frontal/cliente.

El servidor ya comprobó por protocolo inventario41/227/58, sala Agolith, Grux/Jungle y gamestart `UseDediServer:false` sin `force_join` ni directiva:

```text
PASS deployed Custom standalone: inventory41/227/58; room+bot Grux/Jungle; start UseDediServer=false; no force_join/directive
```

Esto es **Custom local standalone**, no VS_AI, listen ni partida rápida. La cadena nativa `SpawnUnit -> Possess -> ReceivePossess -> BehaviorTree` está respaldada estáticamente, pero su ejecución en esta sesión sigue pendiente.

## Qué contiene el cliente actual

Cadena lineal:

```text
1082d843… triple
  -> 585d9ccb… direct-tabs / .oprev
  -> 52adeea1… sonda v2 / .oplog
  -> 8c82db7b… collection-unlock / seis NOP
```

Incluye selección218, lifecycle dedupe188, onboarding81, candidatos directos Vista/Aspectos/Gesto, Vista256 en `.oprev` y sonda v2 `.oplog`. No contiene `.oplist` ni el population-probe retirado.

La sonda v2 anterior demostró que los hooks se ejecutaban, pero `firstHero=0`, pending/selected/widget=0, settings=0 y guards de Aspectos/Gesto con héroe0. Estos datos explican por qué se investigó población; no predicen el resultado visual actual.

## Population-probe retirado: no confundir con el actual

`cdfc9acd…` se cerró abruptamente dos veces al abrir Héroes. Se restauró52ad y se verificó el rollback **antes** de collection-unlock.

La auditoría corrigió `catalog_index` en el decoder. La guarda UObject omitida es una hipótesis de crash, no una instrucción confirmada por dump/RIP. **No reinstalar `cdfc9acd…`.**

Detalle: `analysis-lobby-data/agent-selection-runtime-probe/population/crash-analysis/INFORME.md`.

## Bots dedicados y skins: integrados, pero no activos/visualizados

- `bot_replication` agente88 está integrado y compilado en b450. La configuración activa sigue con un humano/equipo1 y **cero bots**.
- La candidata `analysis-match-start/agent-explicit-bot-replication/integration/local-vs-ai-five-enemies.json` pasó parser, pero **no está instalada**.
- Bots dedicados en draft no implican Pawn, posesión, IA o combate.
- `hero_skin_runtime` está registrado/integrado en `game.rs/lib` y compilado en b450.
- La validación offline pasó 227 selecciones/908 planes, spawn local/remoto base y1002006. No hay validación visual o partida.
- `game_inventory_runtime` compila, pero no hay `InventoryRuntime` configurado; no hay compras funcionales.

Un cliente conectado a Rust (`NM_Client`) no inicia el cerebro por recibir actores. Custom standalone es el primer intento de reutilizar autoridad y BT nativos. Listen para amigos queda para la fase posterior.

## Servicios actuales

| Servicio | Tarea | PID |
|---|---|---:|
| CDN | `bash-1qhzmtke` | 4628 |
| Login | `bash-nv8r31k5` | 13976 |
| Frontal con `--custom-standalone` | `bash-5biu63t4` | 10476 |
| UDP | `bash-yjif0isy` | 10992 |
| Ping | `bash-6o9mfpdj` | 15384 |

Los lanzadores aceptan `OVERPRIME_CUSTOM_STANDALONE=1`. Sin esa opción, Custom conserva el modo dedicado anterior.

## Rollback selectivo

- Cliente actual4dca→27429: restaurar `client-patched/ParagonClient-Win64-Shipping-before-content-unlock.exe` con el cliente cerrado y coordinación.
- Servidor actualbc4/ccdf→dcd71/6fa50: restaurar `before-custom-leave-debug.exe` y `before-custom-leave-release.exe`; reiniciar con argumentos previos. Lobby71af→726c: restaurar `server/backups/lobby_request-before-custom-map.json` sólo si se revierte mapa Custom.
- Histórico cliente8c82→52ad: `before-collection-unlock.exe`; no usar como rollback directo del actual.
- Servidor Custom standalone: ver `analysis-deployments/lote-custom-standalone/INFORME.md`.
- No usar cdf como rollback: está retirado por crashes.

## Prioridades y referencias

1. Colección y primera partida contra bots: pruebas anteriores.
2. Salas privadas con jugadores y bots: listen/privadas después.
3. Matchmaking/partidas rápidas: última fase.

Referencias principales:

- `analysis-deployments/lote-collection-unlock/INFORME.md`.
- `analysis-deployments/lote-custom-standalone/INFORME.md`.
- `analysis-lobby-data/agent-collection-unlock/INFORME.md`.
- `analysis-lobby-data/agent-hero-list-population/state-map-writers/INFORME.md`.
- `analysis-match-start/agent-bot-standalone-integration/INFORME.md`.
- `analysis-match-start/agent-explicit-bot-replication/integration/INFORME.md`.
- `analysis-lobby-data/agent-derived-skin-runtime/integration/INFORME.md` y `live-validation.tsv`.
- `analysis-match-start/agent-bot-ai-runtime/INFORME.md` y `agent-bot-listen-host/INFORME.md`.

El objetivo global sigue abierto. El siguiente hito es habilitar el acceso real a VS IA/Custom y después validar visualmente una partida con bot. Las pruebas históricas de colección no deben repetirse como si el cliente actual fuera8c82.
