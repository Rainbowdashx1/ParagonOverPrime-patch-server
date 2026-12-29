# Plan de red mínimo para inicializar y progresar `Round Handler`

## Resultado

`AOPGameState` crea automáticamente `UOPRoundHandlerComponent` con el nombre exacto **`Round Handler`**. El componente comparte el ActorChannel de GameState: para el escenario GameState2 se exporta con outer NetGUID2 y nombre relativo `Round Handler`, y sus propiedades/RPC viajan como subobjeto en ese mismo canal.

El camino VS_AI demostrado para `Legacy_NewAgora`, `ESGMT_VS_AI(3)` y `EHST_None(0)` es:

```text
Waiting0/60
  -> RPC23(GameModeType=3)
AllConnected10/5
  -> [inicialización nativa de equipos/DraftStateInfo]
SelectDesiredPosition20/20
  -> SelectDesiredPositionWaiting25/2
Picking50/35 + RPC15(DefaultSpell)
  -> lock de todos los humanos: conservar Picking50, countdown=5
  -> SelectSkin70/20
  -> Ready80/3
  -> JoinProcess85/0 si hay RequestEnterSequence pendiente
  -> Activated90/0 al vaciar esa cola, o directamente desde Ready80 si estaba vacía
```

La última transición pasa por `0x1416883e0(false)`; no hay que enviar Activated90 como respuesta inmediata al lock-in. El setter `0x141668260` es monotónico y descarta estados menores o iguales al actual.

Los vectores de contenido para export, RepLayout3/4 y RPC15/17/23/25 están en `vectors.tsv`. Fueron generados y decodificados con los codecs reales de `server/src/unreal.rs`, con consumo exacto y padding cero. El plan de estado está cerrado. La reproducción nativa completa también emite `SyncDraftState21` durante la inicialización de equipos; su codec y constructor VS_AI se completaron posteriormente en `server/src/draft_state.rs`. El guard del botón JoinBattle también quedó resuelto en `draft-menu-graph/`: visibilidad con GameState/PlayerState válidos, `RoundStatus==90` y héroe lockeado; el click ejecuta JoinBattle sin otra guarda de fase.

## 1. Creación, clase, path, outer y Owner

### Clase e instancia

```text
Clase:  /Script/Overprime.OPRoundHandlerComponent
Nombre: Round Handler
```

El arquetipo del asset NewAgora es:

```text
/Game/InGame/Core/GameMode/OP_GameStateBP_NewAgora.Default__OP_GameStateBP_NewAgora_C.Round Handler
```

`analysis-game-transition/OP_GameStateBP_NewAgora-exports.tsv:11` contiene el export zero-based9, es decir export Unreal10, con outer `Default__OP_GameStateBP_NewAgora_C`. La propiedad CDO apunta a ese export en `analysis-game-transition/OP_GameStateBP_NewAgora-CDO-properties.tsv:4`.

La creación no depende de recibir un ObjectProperty:

- `AOPGameState 0x1417506f0` construye el nombre mediante el literal `0x144bc0c10`;
- obtiene la clase con `0x141bbc180`;
- llama al constructor de subobjeto `0x141f1c790`;
- guarda el resultado en `GameState+0x280`;
- escribe `RoundHandler+0x118=GameState`.

Fuente: `analysis-actor-bootstrap/client-hello-research/agent-response/decompiled-array-producers/1417506f0.c:258-262,341`.

Por tanto, el outer/Owner lógico es el GameState que crea el componente. `RoundHandler+0x118` es un backlink local y no añade un ObjectReference al wire.

### Export PackageMap

Para GameState dinámico2, la ruta es:

```text
outer NetGUID = 2
relative path = "Round Handler"
component NetGUID = par, distinto y asignado por el runtime
```

No se abre otro ActorChannel. El ejemplo aislado usa componente4, par y sintético, con checksum desactivado:

```text
209 bits
02 00 00 00 10 06 08 04 1C 00 00 00 A4 DE EA DC C8 40 90 C2 DC C8 D8 CA E4 00 00
```

`4` no es un GUID oficial ni una asignación para mezclar con un plan que ya use ese valor para PC/PS. El servidor debe reservar un GUID libre del PackageMap real. Los NetGUIDs de jugadores siempre proceden de sus actores runtime.

El formato de ActorContent para propiedades del componente es:

```text
P=1 | A=0 | packed(componentGUID) | stable=1 |
packed(payloadBits) | RepLayoutPayload
```

Para RPC se usa `P=0`; el resto de la referencia estable es igual. No se escribe clase para este default subobject estable. La justificación y el procesamiento de exports antes de contenido están en `analysis-actor-bootstrap/component-research/INFORME.md`.

## 2. Campos replicados y campos locales

La tabla completa está en `fields-and-rpc.tsv`.

| Campo | Red |
|---|---|
| `GameState+0x280 RoundHandlerComponent` | ObjectProperty sin `CPF_Net`; creación nativa + export PackageMap |
| `GameState+0x368 HeroSelectionType` | Enum sin `CPF_Net`; inicialización por mapa/modo |
| `RoundHandler+0x118` | Backlink local escrito por el constructor |
| `RoundHandler+0x188 RoundStartTimerCountdown` | Field cache2, **RepLayout command3**, int32 LE |
| `RoundHandler+0x1f8 RoundStatus` | Field cache3, **RepLayout command4**, 7 bits |
| `RoundHandler+0x248 ServerBannedHeroList` | Sin `CPF_Net`; RPC25 si se sincroniza |
| `RoundHandler+0x2a0 DraftStateInfo` | Field cache11; struct0x50; también RPC21 |
| `GameState+0x238/+0x240 PlayerArray` | Sin serialización de red; cada PS se añade en su BeginPlay |

Los handles de field cache no son los índices de comandos RepLayout. Para las dos propiedades escalares:

```text
payload = debug(0) | packed(command) | rawValue | ... | packed(0)
```

Una sola fase ocupa 24 bits de payload y 43 bits de ActorContent. Un countdown ocupa 49 y 68 bits. El bloque combinado countdown+estado ocupa 64 y 83 bits. `packed(0)` finaliza los comandos cambiados; no representa una lista vacía.

### HeroSelectionType y GameModeType son distintos

`SyncGameModeType23` recibe `Newtype:ESelectedGameModeType`. Su thunk `0x141bc0710` llama al virtual `+0x420`, que resuelve a `0x14168be50` y escribe el byte en el manager global `+0x178`. No escribe `GameState+0x368`.

Para VS_AI se seleccionó una fila que fija ambos valores de origen:

```text
DT_Map row_index=6, row_name=7
MapID=Legacy_NewAgora
GameModeToUse=ESGMT_VS_AI=3
HeroSelectionType=EHST_None=0
```

Detalle en `vs-ai-map-selection.tsv`. No se encontró una RPC que sustituya esa inicialización de HeroSelectionType.

### Bans

`SyncServerBannedHeroList25` tiene un parámetro `InList:TArray<FName>`. El receptor `0x141bc0910` llama al virtual `+0x448 = 0x14168bf00`; las instrucciones `0x14168bf0f–0x14168bf19` copian el argumento a `RoundHandler+0x248/+0x250`. Con bans vacíos por defecto no hace falta emitir tráfico. Se incluye el vector de lista vacía para probar el codec.

### Pending y equipos dentro de DraftStateInfo

El pending de Drafting es `DraftStateInfo.Current_Order`, en `RoundHandler+0x2a8/+0x2b0`, no otro array replicado independiente. El struct contiene:

```text
+0x00 IsSet:bool
+0x08 Current_Order:TArray<PlayerState>
+0x18 Order_Set:TArray<DraftStatePlayerSetInfo>
+0x28 DraftStep:byte
+0x29 IsPreparing:bool
+0x2a StartTeam:byte
+0x30 Captured_T1_Order:TArray<PlayerState>
+0x40 Captured_T2_Order:TArray<PlayerState>
```

Cada `DraftStatePlayerSetInfo` contiene `Players:TArray<PlayerState>`. Fuentes: `draft-state-info-properties.tsv` y `draft-state-player-set-info-properties.tsv`. Las referencias deben usar los NetGUIDs PS reales. `Picking50` no consume pending; `Drafting60` retira PS hasta dejarlo vacío.

## 3. RPC nativos y efectos

| Handle | RPC | Cuándo aparece | Parámetros/efecto |
|---:|---|---|---|
| 15 | `BroadcastDefaultSpell` | Entrada a50 y60 | Sin parámetros |
| 17 | `BroadcastSelectPositionPhaseStart` | Estado30 y rondas de posición | int32 Phase, presencia default-zero; no pertenece al camino None0 |
| 21 | `SyncDraftState` | Inicialización de equipos y Drafting60 | Struct0x50 con referencias runtime |
| 23 | `SyncGameModeType` | Expiración de Waiting | ESelectedGameModeType; VS_AI3; escribe manager+0x178 |
| 25 | `SyncServerBannedHeroList` | Cuando se sincronizan bans | TArray<FName>; copia a+0x248 |

Todos usan máximo de field cache27. Los vectores RPC contienen sólo ActorContent; el canal, fiabilidad, secuencia y datagrama deben salir del emisor runtime.

`RoundStatus` y countdown se replican como propiedades; no existe un RPC `SetRoundStatus` que deba inventarse. Sus RepNotify son `OnRoundStateChanged_Event` y `OnTimeCountDownChanged`.

## 4. Transiciones y countdowns demostrados

El cuerpo del setter es `0x141668260–0x1416687bd`; el temporizador es `0x1416689f0–0x141668f01`. `countdown-jump-table.tsv` resuelve sus 86 entradas y `transitions.tsv` da las condiciones y mensajes.

La fuente `0x141674550` consulta `UOPDataSettings.DraftTimer_NormalGame` o `DraftTimer_RankGame`. El asset local `DefaultOPDataSettings.ini:16-18`, extraído del pak instalado y validado contra los hashes del índice, fija para NormalGame:

| Estado | Countdown |
|---|---:|
| Waiting0 | 60 |
| AllConnected10 | 5 |
| SelectDesiredPosition20 | 20 |
| SelectPosition30 | 10 |
| Pickbaning40 | 15 |
| Picking50 | 35 |
| Drafting60 | 20 |
| SelectSkin70 | 20 |
| Ready80 | 3 |
| JoinProcess85 | 0 |
| Activated90 | 0 |
| Ending100 | 5 |

Casos especiales nativos:

- estado15 devuelve1;
- estados25/35/45 devuelven2;
- ciertos modos devuelven1;
- all-human-locked en Picking usa `DraftTimer_AllReady=5`;
- all-locked en Drafting pone countdown0;
- el inicializador `0x1416656a0` usa60 en la rama NetMode1 y el global50000 de `0x145d7511c` en la otra.

Al entrar en50/60 se emite RPC15. Al entrar en60 también RPC21. Al salir de Waiting se emite RPC23. Los pasos70→80→85/90 se producen por expiración del timer y replicación de propiedades, sin un RPC de fase adicional.

## 5. Plan VS_AI con jugadores reales

La versión por pasos está en `network-plan.tsv`.

1. Abrir GameState2 antes que los PS para que sus BeginPlay puedan registrarse.
2. Crear/exportar `Round Handler` como subobjeto estable; asignar un componente NetGUID runtime libre.
3. Abrir los PC/PS reales y mantener en servidor PlayerArray, equipos, `bIsSpectator=false` para jugadores y bit humano `PS+0x22a & 8 == 0`.
4. Seleccionar el perfil `Legacy_NewAgora` row7: GameModeType3, HeroSelectionType0, bans vacíos.
5. En el perfil local NetMode1, inicializar Waiting0/countdown60.
6. Al expirar Waiting, enviar RPC23(VS_AI3), después10/5.
7. Reproducir la inicialización nativa de equipos. El flujo original emite RPC21 antes de20/20; el esquema está identificado y las referencias deben construirse desde el roster real.
8. Avanzar25/2, después50/35 y RPC15.
9. Procesar SelectHero157/SelectHeroSkin158 según el entregable previo: actualizar PS autoritativo, responder PS92/PS91 al owner y evaluar todos los humanos lockeados.
10. Cuando todos estén lockeados, mantener50 y replicar countdown5. Esperar el timer; enviar70/20,80/3,85/0 sólo si hay cola y finalmente90/0 por la rama del helper.
11. Recibir JoinBattle122 cuando el cliente lo emita. El handler `0x14176a600` exige PS válido, no espectador, lock y skin; no añade una guarda RoundStatus.

No hay bits de PlayerArray ni valores NetGUID de jugadores prefijados en estos vectores. El servidor debe conservar el estado autoritativo aunque también envíe RPC al cliente.

## 6. Vectores principales

Todos los hex de `vectors.tsv` usan GameState2/componente4, checksum desactivado y padding final cero. No incluyen envelope de bunch ni datagrama.

| Caso | Bits | Hex |
|---|---:|---|
| Picking50 | 43 | `21 84 81 20 03 00` |
| Countdown5 | 68 | `21 14 63 50 00 00 00 00 00` |
| Waiting0 + 60 | 83 | `21 04 64 C0 03 00 00 80 00 00 00` |
| AllConnected10 + 5 | 83 | `21 04 64 50 00 00 00 80 A0 00 00` |
| Picking50 + 35 | 83 | `21 04 64 30 02 00 00 80 20 03 00` |
| Picking50 + all-ready5 | 83 | `21 04 64 50 00 00 00 80 20 03 00` |
| SelectSkin70 + 20 | 83 | `21 04 64 40 01 00 00 80 60 04 00` |
| Ready80 + 3 | 83 | `21 04 64 30 00 00 00 80 00 05 00` |
| JoinProcess85 + 0 | 83 | `21 04 64 00 00 00 00 80 50 05 00` |
| Activated90 + 0 | 83 | `21 04 64 00 00 00 00 80 A0 05 00` |
| RPC15 | 31 | `20 C4 78 00` |
| RPC17 Phase0 | 33 | `20 E4 88 02 00` |
| RPC17 Phase1 | 65 | `20 E4 8A 42 03 00 00 00 00` |
| RPC23 VS_AI3 | 37 | `20 24 B9 0A 07` |
| RPC25 lista vacía | 48 | `20 D4 C9 20 00 00` |

El vector Activated90 representa la última etapa ya alcanzada por80/85; no es una inicialización permitida.

## 7. JoinBattle y límite Blueprint

El asset local inspeccionado es:

```text
/Game/UI/Battle/DraftMenu/DraftMenu
```

Contiene los exports:

- `OnRoundStateChanged_BPNE`, export29, serial `229982`, tamaño194;
- `OnRoundTimerChanged_BPNE`, export27, serial `229785`, tamaño139;
- `OnDraftBanPickAllPhaseEnd_BP`, export19, serial `228326`, tamaño143;
- `BndEvt__button_joinbattlehandle...Delegate_OnOPButtonClicked`, export32;
- widgets `Bind_Button_JoinBattle` y `button_joinbattlehandle`.

Fuentes: `DraftMenu-exports.tsv` y `ui-callbacks.tsv`. El cuerpo `ExecuteUbergraph_DraftMenu` no se decompiló. Por ello queda abierto el guard exacto que habilita el botón normal y no se afirma que Ready80 o JoinProcess85 sean suficientes por sí solos.

La rama nativa distinta de `HadServerRevisionCheck` sí está cerrada: exige `InServerRoundStatus>89` y otras guardas para llamar JoinBattle automáticamente. Eso demuestra una ruta Had/rejoin en Activated90, no una orden para emitir un Had90 extra después de cada partida.

## 8. Verificación y límites

- Todos los análisis Ghidra usaron `-noanalysis -readOnly`.
- `decompiled-setroundstatus-direct`, `decompiled-roundstatus-helpers`, `decompiled-countdown-and-sync`, `decompiled-sync-receivers` y `decompiled-sync-implementations` contienen los cuerpos usados.
- `pe-byte-validation.tsv`, `default-countdown-funclet-validation.tsv`, `sync-receiver-pe-validation.tsv` y `sync-implementation-pe-validation.tsv` comparan original/OverprimePatched; todas las filas son `identical=true`.
- `DefaultOPDataSettings-pak.tsv` valida SHA1 de índice/directorio y extracción zlib del INI local.
- La sonda Rust std importó `server/src/unreal.rs` y validó 44 vectores, handles, valores, consumo exacto y padding; resultados en `rust-vector-validation.tsv`.
- No se ejecutó UI ni cliente, no se descargó contenido y no se editó producción.

Límites concretos:

1. **RPC21 completo — actualización posterior:** `server/src/draft_state.rs` implementa las cuatro capas y reprodujo ocho vectores Ghidra, incluidos PS6/24/28 y arrays anidados. `initial_vs_ai_draft_state` reproduce el constructor `0x14143bf80` y el helper `0x141462780`: seis turnos `1,2,2,2,2,1`, consumo desde el frente de cada equipo y sobrantes en Captured_T1/T2. Evidencia: `draft-state-init/decompiled/`. Falta conectar el roster autoritativo y enviar el RPC desde `GameConnection`.
2. **Botón JoinBattle — actualización posterior:** `draft-menu-graph/INFORME.md` cierra el Ubergraph. `button_joinbattlehandle` es Visible sólo con GameState y PlayerState válidos, `RoundStatus==90` y `IsHeroLockIn()`. Construct lo colapsa y evalúa tras Delay0.2; OnRoundStateChanged no actualiza ese handle en cada transición. El click comprueba únicamente el cast a OP_PlayerController y llama `JoinBattle(false,false)`.
3. **Aceptación visual:** no se ejecutó una partida, por lo que el plan de estado y codecs no se presenta como prueba visual end-to-end.
