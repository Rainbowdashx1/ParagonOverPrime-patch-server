# Integración Rust dedicada de Karma: PC159 y PS79

**Fuente + Protocolo. Sin despliegue ni validación visual.** Se integró el catálogo real, el decoder C2S, la ejecución de selección y la respuesta fiable PS79. No se ejecutó Paragon/UI, no se reiniciaron servicios y no se tocó cliente/Steam, `patch_client`, rooms/overprime, plantillas, lanzadores ni documentación compartida.

## 1. Alcance y archivos

Archivos modificados/creados:

| Archivo | Cambio |
|---|---|
| `server/src/karma_catalog.rs` | Nuevo catálogo de 15 IDs, defaults, política universal y swap de dos slots. |
| `server/src/lib.rs` | Registra `karma_catalog`. |
| `server/src/unreal.rs` | Codec PC159/PS79, comando/content y bunch fiable PS79. |
| `server/src/game.rs` | Decoder C2S, estado local/remoto, reserva de secuencias, cola PS79 y fanout. |
| `server/src/main.rs` | Ejecuta PC159 con RoundStatus real, logging y fanout a peers. |

`gameplay_rpc.rs` se revisó pero no necesitó cambios: PC159 pertenece al flujo de draft/PlayerState junto a SelectHero157/158, no al grupo decoded-only de tienda. Bots, Custom standalone, `hero_skin_runtime`, inventario, movimiento y demás módulos conservan su fuente.

Evidencia nueva: `analysis-lobby-data/agent-karma-unlock/dedicated-integration/ghidra/decompiled/` y `probe-results.txt`.

## 2. Contrato nativo cerrado con Ghidra

Todas las consultas nuevas usaron `-noanalysis -readOnly`; los seis decompilados terminaron con estado `ok`.

### PC159 C2S

```text
AOP_PlayerController.SelectPlayerSpell
handle 159
flags 0x80220cc0
parameter block size 0x10
reliable, validated, client-to-game-server
ActorChannel 1 (PlayerController)

uint8  InSpellSlotIndex
FName  InSpellID
bool   IsEditorTool
```

Orden wire de parámetros: byte completo de slot, NetworkName/FName existente y un bit bool. No se añaden bits de presencia opcional. El tamaño `0x10` es el bloque de parámetros reflejado, no el número de bits serializados.

Evidencia:

- descriptor `0x145d92110` y propiedades `InSpellSlotIndex`, `InSpellID`, `IsEditorTool`;
- thunk `0x141aeadd0`;
- validador vtable `+0x1118 -> 0x140802f70`, true;
- implementación vtable `+0x1120 -> 0x141772210`.

La implementación normal original exige PS válido/no espectador, ID presente en `SpellDataMap` y nivel. `IsEditorTool` omite esa validación original. La política local de esta integración conserva el bypass de ronda de EditorTool, pero exige siempre ID real y slot válido.

### PS79 respuesta

```text
AOP_PlayerState.SelectPlayerSpell
handle 79
flags 0x24cc0
writer 0x141af17e0
thunk 0x141af4930
receiver 0x1417a95e0
parámetros: los mismos tres valores
```

El writer nativo se invoca una vez desde PC159. PS79 es fiable y usa el canal PlayerState: canal4 para el PS local o el canal dinámico del PS remoto en cada conexión.

Secuencia nativa demostrada:

```text
PC159
  -> PS79(slot, SpellID, IsEditorTool)
       -> actualizar PS+0x618/+0x620 y swap 0/1
       -> SendSelectedSpellInfo PS80(array completo)
```

PS80 está cerrado como siguiente llamada nativa (`writer 0x141af1830`, thunk `0x141af4a40`), pero su codec/array y emisión no forman parte de esta entrega. Esta integración termina en PS79 y no simula PS80.

## 3. Política y estado implementados

`karma_catalog.rs` contiene las 15 filas reales de `DT_Spell` y los seis defaults de `DT_SpellPosition`. `CommunityLv` se conserva como dato del catálogo, pero no participa en la admisión.

Cada `GameConnection` y cada `RemoteActor` tienen `[u32; 2]`, inicialmente `[0,0]`. No se lee/escribe durable, perfil, saldo, nivel, XP ni compras. La política no consulta GUID, por lo que es igual para cuentas nuevas/antiguas.

Validaciones de `apply_local_karma_selection`:

- espectador: rechazo;
- slot: sólo 0/1;
- ID: una de las 15 entradas, incluso con EditorTool;
- posición: se conserva la comprobación de `Positions`; las 15 filas actuales la tienen vacía;
- ronda normal: RoundStatus50/60/70;
- EditorTool: permite omitir RoundStatus, sin omitir ID/slot/posición/espectador;
- nivel/compra: no se consultan.

`game.rs` exige además FName `Unmapped`, decimal canónico. Un FName `Mapped` se rechaza porque el servidor todavía no exporta/invierte mappings para los nombres Spell; no se interpreta su índice como si fuera el ID numérico.

Swap implementado sólo como el receptor nativo:

```text
other = 1 - slot
si slots[other] == SpellID:
    slots[other] = valor_anterior_de_slots[slot]
slots[slot] = SpellID
```

## 4. Dispatcher, ejecución y fiabilidad

`decode_client_rpc_bunch` reconoce handle159, decodifica sus parámetros y crea `ClientRpcEvent::SelectPlayerSpell`.

`main.rs` ejecuta ese evento con `round_match.status()`; no usa la ruta `PcGameplay decoded_only=true`. Una admisión rechazada no cambia slots ni emite PS79. Una admisión aceptada cambia estado y encola una PS79 local.

Secuencias salientes:

- se reutiliza `next_player_state_reliable_sequence` local o del `RemoteActor` destino;
- incremento módulo `0x400`;
- canal4 local o canal PS remoto;
- validación de datagrama <=1024 bytes antes de confirmar el estado;
- cola `pending_remote_actor_bunches -> unacked_remote_datagrams`;
- retransmisión existente a 0.2 s hasta ACK/history.

Tras la ejecución local, `main.rs` llama a `queue_remote_player_spell` para las demás conexiones ya replicadas. Cada destinatario recibe su propia PS79 con la secuencia de su canal. No se retransmiten datagramas de un peer a otro: cada conexión conserva su cola independiente.

## 5. Validación real

### Offline/catálogo/codec

Sonda Rust externa al árbol fuente, usando la librería real:

```text
KARMA_OFFLINE_PROBE=PASS spells=15 slots=2 invalid=true swap=true wrap=true codec=true
```

Comprobó:

- las 15 entradas, unicidad y `SpellID == SkillID`;
- las 15 aceptadas sin nivel en una fase válida;
- IDs desconocidos/ausentes rechazados incluso con EditorTool;
- slots2/255, espectador, ronda ausente y estados no válidos;
- aceptación 50/60/70 y bypass EditorTool;
- swap exacto;
- roundtrip de params/client content/PS79 content para cada ID, ambos slots y ambos bool;
- trailing bits rechazados;
- bunches PS79 en secuencias 1022, 1023, 0, 1;
- `ReliableChannelReceiver` atravesando wrap 1023->0->1.

### UDP real, dos GUID

Se ejecutó un binario aislado con `--direct-stateless`, dos sockets independientes y sin tocar el servicio UDP 7777. Se completaron stateless, Hello, Login, Netspeed, Join, plan de actores, ClientHello95 y HadServerRevisionCheck.

Resultado:

```text
KARMA_UDP_PROBE=PASS guids=2 local_channel=4 remote_channel=6 retransmission=true fanout=true swap=true invalid=true
KARMA_DEDICATED_PROBE=PASS
```

Hechos observados:

- GUID A/PlayerId256 y GUID B/PlayerId257 mantienen estados independientes;
- selección normal sin ronda: rechazo sin PS79;
- ID `40101007` con EditorTool: rechazo sin PS79;
- slot2 y `Mapped(9)`: rechazo sin PS79;
- `40101018`/`40101016` válidos con EditorTool: ejecución y PS79;
- PS79 local canal4 y fanout remoto canal6;
- secuencias consecutivas por PS;
- primer datagrama PS79 descartado deliberadamente: misma secuencia fiable y payload retransmitidos, después ACK aceptado;
- fanout en ambas direcciones;
- swap A `[40101018,0] -> [0,40101018]`, `swapped=true`;
- B llegó a `[40101016,40101018]`.

### Intento adicional VS_AI: no validado

Una segunda sonda creó una ronda VS_AI de dos humanos, pero no observó `Picking50` antes de su deadline de 110 s:

```text
KARMA_DEDICATED_PROBE=FAIL RoundStatus50 timeout a=false b=false
```

La causa quedó acotada a esa sonda/ronda, sin atribuirla al handler Karma. Por tanto, la selección normal dentro de VS_AI no se declara validada por UDP. Sus reglas 50/60/70 sí pasaron los vectores offline; el camino ejecutado por UDP fue EditorTool. El intento y sus capturas temporales se eliminaron.

### Build estándar aislado

```text
cargo fmt --all -- --check                  PASS
cargo check --offline                      PASS
cargo test --offline                       PASS, 0 tests permanentes
cargo build --offline                      PASS
```

Todos usaron targets temporales bajo `server/target/agent-karma-dedicated/`. El ejecutable de control no instalado tuvo SHA-256 `2f055bee7314f0a4471258d3284bbe6dc6a2d668e8973237aee9b329536e498b`.

## 6. Límites explícitos

- **PS80:** no implementado; el cliente nativo lo invoca después de PS79. Hace falta cerrar su array wire y decidir la emisión autoritativa con evidencia propia.
- **Late join/rejoin:** se replica a peers ya conectados. El plan inicial de un peer posterior no incluye el estado Karma previo y `PreviousPlayerInfos.spell_ids` sigue vacío.
- **Espectador:** la política rechaza `spectator=true` y fue probada offline. El runtime actual no representa PlayerStates espectadores; `main.rs` sólo dispone de la ruta normal y pasa `false`.
- **Posición:** el runtime no conserva carril seleccionado para esta llamada y usa `DraftPosition::None`. Esto no restringe las 15 filas actuales porque todas tienen `Positions=[]`.
- **Mapped FName:** rechazado hasta disponer de mappings Spell exportados/inversos.
- **Ronda normal:** validada offline y en código; el intento VS_AI de protocolo no llegó a una confirmación positiva.
- **Efectos:** no se añade runtime de activación, cooldown, targeting o daño. PS79/draft no instala hechizos en Pawn, SkillComponent o InventoryManager. Hace falta una fase de gameplay independiente.
- **Visual:** no se afirma icono, selección visible ni efecto Karma en partida. Requiere despliegue coordinado y prueba del usuario.

## 7. Hashes de fuente final

```text
f2ab1ada217e007c8a43da3078e7de258f99111962ea4b2fa229ed8ef06977b5  server/src/karma_catalog.rs
6e51d3f2be322f7d58f0a74ad03697d56dbb29582fd7bd78c03cb49f400fd301  server/src/unreal.rs
60ca93041c79417ecd6297cf386a882420aa6899c9cd1213f6771b1baa86c919  server/src/game.rs
e2b4cc881186a11681841a428ebf73cdc1ab93b0bfad638569cc135cc87b69a4  server/src/main.rs
b53b559185bd1eaef29be012414706e4145bcbcaadba41b02ea03422ca659ac9  server/src/lib.rs
```

`gameplay_rpc.rs` quedó sin cambios, SHA-256 `6ca81ad717272073c5c9b380315f430d6d254105df764b8ccbb2be63e26b7fd2`.

## 8. Limpieza y handoff

Se eliminó completamente `server/target/agent-karma-dedicated/`: fuentes de sonda, Cargo.lock temporal, EXE, PDB, RLib/RMeta, targets, configs y capturas. No quedan procesos aislados ni tareas background. Los cinco servicios preexistentes conservan PID 5320, 11892, 10852, 2948 y 3868.

Handoff:

1. El orquestador puede revisar/integrar esta fuente y desplegarla en una transacción; este agente no instaló ningún binario.
2. La primera validación posterior debe repetir PC159 normal en una ronda que alcance50 y confirmar PS79 local/fanout; el intento aislado anterior no sustituye esa prueba.
3. Después, el usuario debe validar visualmente selección de dos Karma y swap. Los efectos en partida se reportan por separado.
4. Para completar sincronización nativa falta PS80 y snapshot tardío/rejoin; para jugar los Karma falta el runtime de efectos, que no debe inferirse de este protocolo.
