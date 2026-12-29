# Replicación wire de bots explícitos para draft

## Resultado y etiquetas

**Investigación:** se cerró la composición wire de un `OPAIControllerMobaBP_C` y su `OP_PlayerStateBP_C` para bots dados explícitamente por configuración, usando el creador genérico `0x1416162f0` y assets locales.

**Fuente:** `server/src/bot_replication.rs` produce snapshots y planes de bunches Rust `std`, sin dependencias. El módulo no está registrado ni conectado al servidor.

**Protocolo:** 25 vectores independientes generados dentro de Ghidra coinciden con Rust en bits y bytes; 18 bunches de dos planes se encapsularon y decodificaron en paquetes Identity reales del codec. Un export explícito de subobjeto también se verificó. Son vectores sintéticos de configuración, no tráfico del servidor oficial.

No hay etiqueta **Desplegado** ni **Visual**. No se ejecutó Paragon/UI, no se reiniciaron servicios y no se afirma comportamiento de IA, posesión, movimiento o combate.

## 1. Alcance y archivos

Archivos de entrega:

- `server/src/bot_replication.rs`: único archivo Rust nuevo.
- `analysis-match-start/agent-explicit-bot-replication/`: informe, scripts Ghidra, decompilaciones, assets, tablas, vectores y logs de esta tarea.

No se editaron `lib.rs`, `main.rs`, `game.rs`, `game_connection.rs`, `pawn.rs`, `draft_state.rs`, `round_match.rs`, `round_teams.rs`, `overprime.rs`, `rooms.rs`, `unlocked_catalog.rs`, `patch_client.rs` ni documentos compartidos de `docs/`. En el árbol actual `GameConnection` está en `server/src/game.rs`; no existe un `game_connection.rs` separado.

Las sondas Cargo temporales se crearon bajo `server/target/explicit-bot-*` y se eliminaron con sus fuentes, lockfiles, ejecutables, PDB, RMeta/RLib y targets.

## 2. Qué queda cerrado

### 2.1 Clases y creación mínima

La cadena comprobada es:

```text
OPAIControllerMobaBP_C
  -> OPMobaAIController       (getter 0x141b98df0)
  -> OPPlayerAIController     (getter 0x141baed60)
  -> AAIController            (getter 0x143e002e0)

PlayerState asociado:
  /Game/InGame/Core/GameMode/OP_PlayerStateBP.OP_PlayerStateBP_C
```

Clase Blueprint del controller:

```text
/Game/InGame/AI/MobaPlayer/OPAIControllerMobaBP.OPAIControllerMobaBP_C
```

`0x1416162f0` ejecuta `SpawnActor(AIControllerClass)` y utiliza `AI+0x228` como `AOP_PlayerState` creado durante `InitPlayerState`. Después escribe carriles, equipo, PlayerId, login, héroe, skin, lock, `bIsABot`, custom-names y bot name. No asigna `UniqueId` en este helper.

El asset Moba tiene 18 exports. Su clase declara cuatro funciones BP y tres propiedades (`UberGraphFrame`, `AIPerception`, `Blackboard Component`), ninguna con `CPF_Net`. El CDO consume 13 propiedades y termina sin bytes pendientes. Véanse `inspect/OPAIControllerMobaBP/exports.tsv`, `class-child-metadata.tsv`, `class-child-properties.tsv` y `Default__OPAIControllerMobaBP_C-properties.tsv`.

No se encontró una tabla de registro de campos propios de `OPPlayerAIController` análoga a la de `AOP_PlayerState`; `native/AOPPlayerAIController-registration-status.tsv` conserva ese límite. El plan no inventa comandos para los campos raw `AI+0x3dc/+0x3e4` ni un `SerializeInt.max` propio que no necesita.

### 2.2 Apertura y canales

El plan mínimo para identidad/draft es:

```text
GameState ya abierto por el integrador
  -> open AIController en su ActorChannel
  -> open PlayerState en otro ActorChannel
  -> PS.Owner + bIsABot + PlayerId + TeamNum
  -> AIController.PlayerState = PS
  -> RPC de login/héroe/skin/custom-names/bot-name
```

Cada actor usa su NetGUID dinámico, nivel y clase. La primera aparición de una clase por conexión exporta clase/package en el propio open; las siguientes usan referencias mapeadas. `BotMappingState` hace explícito si Moba y/o PS ya estaban mapeados antes de llamar al builder.

No se abre un Pawn, no se emite `ClientRestart` y no se serializa `GameState.PlayerArray` para este objetivo. La evidencia previa citada en `docs/AGENT_HANDOFF.md` y `agent-player-array/RESULTADO.md` demuestra que cada PS abierto ejecuta su alta local mediante `BeginPlay`; por eso GameState y los PS deben preceder a `SyncDraftState21`.

### 2.3 Exports de subobjetos

El CDO Moba referencia `PingSystemForPlayerAI`, `PathFollowingComponent`, `ActionsComp` y `TransformComponent0`; también existen templates de percepción. El plan mínimo de draft no autoequipa ni exporta esos componentes.

Cuando una configuración sí necesite un default subobject, `ExplicitBotConfig.controller_subobject_exports` lo declara explícitamente. Su export viaja en el mismo open del controller, con:

```text
componente: NetGUID dinámico par, flags=0x03, path relativo explícito
outer:      AIController dinámico, flags=0x02
```

Esto reproduce el formato ya validado para default subobjects. La sonda verificó específicamente `PingSystemForPlayerAI`, outer controller y `hasExports=1` sin reexportar la clase. Esta capacidad no prueba que el componente ejecute lógica de gameplay.

### 2.4 RepLayout corregido

Se usa la numeración posterior de `layout-correction`, no los handles antiguos:

| Clase/campo | Comando wire | Uso en el plan |
|---|---:|---|
| `AActor.Owner` | **15** | PS → AIController |
| `APlayerState.bIsABot` | **19** | bit `true` |
| `APlayerState.PlayerId` | **24** | `int32` little-endian |
| `APlayerState.UniqueId` | 27 | no emitido: el creador no lo asigna |
| `APlayerState.PlayerNamePrivate` | 28 | no emitido para el bot-name; el nombre explícito usa RPC88 |
| `AOP_PlayerState.TeamNum` | **51** | byte 1/2 |
| `AController.PlayerState` | **18** | AIController → PS, en canal del controller |

`TeamNum=51` se obtiene del layout corregido: 17 comandos de Actor, 11 de PlayerState, cuatro bool iniciales de OP_PlayerState, HonorPoint/MMR/MVPScore, siete comandos de `HeroMasteryData` y los campos KDA previos. No es el field-cache handle 37.

Los cuatro cambios PS se codifican en un único stream ordenado `15 -> 19 -> 24 -> 51 -> 0`. El vector independiente de Owner40/PlayerId7/Team2 tiene 90 bits:

```text
3ca04cc21c00000098090000
```

### 2.5 RPC y campos sin RepLayout

| Dato | Handle | Payload | En plan |
|---|---:|---|---|
| `OnChangeClientLoginID_S2A` | **68** | `FString InClientLoginID` | sí |
| `SetLanePosition` | **86** | `EPositionType NewPosition`, un byte | codec aislado; no automático |
| `SetPlayerBotName` | **88** | `FText InBotName` | sí |
| `SetSelectedHeroAndHeroSkin_S2AC` | 90 | dos FName | no; el creador usa 92+91 |
| `SetSelectedHeroSkin_S2AC` | **91** | `FName HeroSkinID` | sí |
| `SetSelectedHero_S2AC` | **92** | `FName HeroID` + bit `bIsLockIn` | sí |
| `SetUseCustomPlayerNames` | **94** | bit `bUse` | sí, `true` |

Todos usan `SerializeInt.max=97` de `OP_PlayerStateBP_C` y bunches fiables en el canal PS. Los descriptores y parámetros están en `native/player-state-rpc-parameters.tsv`.

`ClientLoginID`, `SelectedHeroID`, `SelectedHeroSkinID`, `bIsHeroLockIn`, `DesiredLanePosition` y `SelectedLanePosition` no tienen `CPF_Net` en `ps-native-properties.tsv`; no se les asignaron comandos RepLayout ficticios.

### 2.6 Nombre `FText.FromString`

`0x141ca4b90` aplica flags `0x12`. La construcción en `0x141c89720` crea la historia con namespace/key vacíos y source string explícito. La vtable de historia y `0x141cebba0` fijan la serialización Base de namespace, key y source como `FString`.

El parámetro de RPC88 queda:

```text
u32 flags = 0x12
i8 history = 0 (Base)
FString namespace = ""
FString key = ""
FString source = player_bot_name
```

El vector Unicode `Bot Andrés` tiene 312 bits y comprueba la forma UTF-16 con count negativo:

```text
12000000000000000000000000f5ffffff42006f007400200041006e0064007200e90073000000
```

No se reutiliza el `FText` vacío de `HadServerRevisionCheck` como si contuviera un nombre.

### 2.7 Carriles: distinción necesaria

El enum nativo `EPositionType` (`0x145d7c640`, tabla `0x144c472f0`) queda cerrado:

```text
0 None
1 GuardianLane
2 SpiritLaneRange
3 SpiritLaneSupport
4 MidLane
5 Jungle
```

El snapshot copia el carril explícito a `DesiredLanePosition` y `SelectedLanePosition`, igual que el creador. Éste escribe ambos bytes localmente y no invoca RPC86. Por ello el builder no convierte esa escritura local en una RPC que no ha demostrado emitir.

`encode_set_lane_position_content` deja disponible el formato real de RPC86, pero su uso posterior exige decidir con evidencia cómo se sincronizan ambos campos cliente/servidor. El plan actual no afirma esa equivalencia.

## 3. API Rust

Entrada principal:

```rust
build_bot_replication_snapshot(
    inputs: &[ExplicitBotConfig],
    runtime: &BotReplicationRuntime,
    context: BotReplicationContext<'_>,
) -> Result<BotReplicationSnapshot, String>
```

`ExplicitBotConfig` exige por bot:

- `player_id`, `team`, `client_login_id`, `player_bot_name`;
- `hero_id`, `hero_skin_id`, `is_hero_lock_in`, `lane`;
- NetGUID de controller/PS, canales y secuencias de apertura;
- `controller_subobject_exports`, que puede estar vacío.

`BotReplicationRuntime` aporta GameState, nivel, NetGUID clase/package Moba y PS y máximo de paquete. `BotReplicationContext` aporta los NetGUID/canales/PlayerIds ocupados y el estado de mappings de esa conexión.

Salida:

- `player_states`: estado autoritativo esperado, incluyendo owner, bot, identidad, selección y ambos carriles;
- `draft_roster`: `(player_state_net_guid, team)` en el orden de entrada;
- `plans`: bunches y contenidos por bot;
- `resulting_mappings`: estado que debe conservarse para el siguiente bot/conexión.

Cada plan contiene nueve pasos:

```text
OpenController
OpenPlayerState
PlayerStateBotProperties
ControllerPlayerState
ClientLoginId                 seq openPS+1
SelectedHero                  seq openPS+2
SelectedHeroSkin              seq openPS+3
UseCustomPlayerNames          seq openPS+4
PlayerBotName                 seq openPS+5
```

`next_player_state_reliable_sequence` queda en `openPS+6`, con wrap de diez bits. Los pasos RepLayout no fiables no consumen secuencia fiable.

Codecs públicos adicionales:

- `encode_bot_player_state_properties_replayout/content`;
- `encode_on_change_client_login_id_content`;
- `encode_player_bot_name_text` y `encode_set_player_bot_name_content`;
- `encode_set_use_custom_player_names_content`;
- `encode_set_lane_position_content`.

No hay constructor `Default` que elija equipo, héroe, skin, login, nombre o carril. Una lista vacía devuelve cero bots y cero entradas de draft; no completa equipos ni consulta `DT_AIPlayer`.

## 4. Validaciones implementadas

- Equipo exclusivamente 1/2 para entrar en draft; carril enum 0–5.
- Login y nombre obligatorios, sin NUL; error explícito en lugar del fallback nativo por cadena vacía.
- HeroID/HeroSkinID `NetworkName` presentes; mapped cero y unmapped vacío/NUL se rechazan.
- PlayerId dentro del `int32` nativo y único frente a bots y `occupied_player_ids`.
- NetGUID dinámicos pares/no cero para actores y subobjetos; estáticos impares/no cero para nivel/clases/packages.
- Colisiones entre controller, PS, subobjetos, GameState, otros bots y `occupied_actor_net_guids`.
- Canales 1–1023, únicos y sin colisión con `occupied_channels`.
- Secuencias de apertura de diez bits y avance consecutivo de las cinco RPC.
- Clase/package/nivel distintos y estado de mapping previo explícito.
- Tamaño máximo 1–1024 bytes; los encoders rechazan payloads que exceden el límite.
- Roster de entrada limitado al count `u16` usado por draft.
- Paths de subobjetos obligatorios y sin NUL.

## 5. Verificación real

### Ghidra y PAK

Las pasadas finales usaron `OverprimeQuick`, `ParagonClient-Win64-Shipping.exe`, `-noanalysis -readOnly`. MD5 Ghidra `591134083e0ff1b5e5b60be2ba1a0fe2`, SHA-256 `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4`.

PAK local versión 11, índice y directorio SHA-1 correctos:

```text
OPAIControllerMobaBP.uasset
  18417804ef2a15eeb144a37766d3dc4d8389c57da0f318e903503699b730362e
OPAIControllerMobaBP.uexp
  d948421378d9635643e662f795d3a06cfa85d15618dff3aad9eef87aa4793870
```

Logs finales: `ghidra-assets-final.log`, `ghidra-blueprint.log`, `ghidra-text.log`, `ghidra-vectors.log` y los logs dirigidos citados por las tablas. Los logs de intentos desplazados/incompletos y una tabla de registro errónea se eliminaron.

### Sonda Rust std temporal

```text
java_vectors=25/25 exact bits and bytes
plans=2 steps=18 packetized=18 mappings/wrap/roster/open_exports=PASS
invalid_inputs_rejected=27/27
explicit_bot_replication_probe=PASS
```

Cobertura adicional:

- Moba exportado sólo en el primer bot; PS ya mapeado por el plan humano; ambos mapeados en el segundo.
- `openPS=1023` produce RPC 0/1/2/3/4 y siguiente 5.
- Roster de salida conserva Team2 del primer bot y Team1 del segundo, sin reordenar ni rellenar.
- Los 18 bunches se encapsulan/decodifican en Identity y quedan por debajo de 1024 bytes.
- Export independiente de `PingSystemForPlayerAI` con flags/outer y `hasExports` correctos.
- Aperturas full/mapped decodificadas con clase/package y actor exactos.
- ASCII y Unicode, padding, handles, payloads y consumo exacto.

Hashes de entrega:

```text
server/src/bot_replication.rs
  656b3ad5c15bc323355d49e40731bd51a30137819f0817a32dfc1d056ebcd3d6
wire-vectors.tsv
  23490b7893fd77dc406a6f5af0ff030dd3f02a42e94f551732948cf908d8e0cf
rust-probe.log
  86ca2c06f1b27578dfb9b45a4445336538679c35ae103db8e52837d17090642a
```

Validación estándar sobre el estado final:

```text
cargo fmt --all -- --check                    PASS
rustfmt --edition 2024 --check src/bot_replication.rs
                                               PASS
cargo test --offline --target-dir target/explicit-bot-cargo-check
                                               PASS, 0 tests permanentes
cargo build --offline --target-dir target/explicit-bot-cargo-check
                                               PASS
```

Fallos de trabajo corregidos antes del resultado final: el primer shell no tenía `JAVA_HOME`; se reutilizó el JDK local ya instalado. Una contención de lock en OverprimeParallel se evitó usando OverprimeQuick, sin forzar locks. Los primeros offsets manuales del serial UClass se descartaron; el parse final válido empieza en 7421 y termina sin errores. La primera máscara de padding de la sonda era incorrecta para 23 bits; se corrigió y se repitió toda la sonda. Ninguno de esos intentos se usa como evidencia final.

## 6. Qué falta para que bots aparezcan en draft

1. **Integración fuente:** registrar el módulo cuando el orquestador decida y conectar sus planes a las colas/retransmisión de `GameConnection`. Este informe no lo da por integrado ni desplegado.
2. **Asignación runtime:** proporcionar NetGUID, canales, secuencias y listas de ocupados reales por conexión; conservar `resulting_mappings` entre bots.
3. **Roster compartido:** combinar humanos y bots en orden real de alta. Convertir `BotDraftRosterEntry` a `DraftRosterEntry` y reutilizar `initial_vs_ai_draft_state_from_roster`/`RoundMatch`; no crear un `PlayerArray` serializado.
4. **Orden temporal:** GameState antes que los PS y todos los PS del roster antes de `SyncDraftState21`. El builder no envía RPC21 ni modifica el estado de ronda.
5. **Fanout por conexión:** cada receptor necesita su propio plan/mapping state y snapshots de todos los bots activos.
6. **HadServerRevisionCheck:** añadir los bots a `PreviousPlayerInfos` con PS, héroe/skin y textos explícitos que requiera el productor compartido.
7. **Carriles cliente:** si la UI exige los dos campos antes de selección, cerrar la ruta runtime que los actualiza; RPC86 está codificada pero no se emite como sustituto demostrado del creador.
8. **Readiness:** en VS_AI/None0, `all_locked` debe seguir calculándose sobre humanos válidos, excluyendo bots; no invocar selección automática `DT_AIPlayer` al último lock humano.
9. **Prueba manual:** después de integración y despliegue coordinado, el usuario debe confirmar visualmente aparición, equipo, nombre, héroe/skin y orden en draft.

Los NetGUID de los vectores, PlayerIds 7/9, nombres, héroes y equipos son valores sintéticos para validar el formato. No son una propuesta de roster. La cantidad, distribución y selección oficial VS_AI permanecen fuera de esta tarea; este módulo sólo admite instancias explícitas.

## 7. Handoff concreto

El siguiente agente puede consumir `BotReplicationSnapshot` sin repetir reversing. Debe integrar primero un bot explícito en una conexión de prueba, conservando mappings y orden de alta, y comprobar offline que su PS está incluido antes de RPC21. Después debe añadir fanout y `PreviousPlayerInfos`, y finalmente entregar al usuario una prueba visual. Cualquier extensión a Pawn, IA o combate requiere investigación independiente.
