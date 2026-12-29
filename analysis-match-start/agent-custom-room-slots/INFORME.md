# Slots Custom, AddBot y condición de inicio

Fecha: 2026-12-28.

Estado: **Investigación**. No se modificó producción, servidor, plantillas, cliente ni documentos compartidos; no se ejecutó Paragon/UI, no se descargó contenido y no se reiniciaron servicios.

## Resultado

1. **No hacen falta placeholders.** `OPCustomMatch_RoomDetailPage` crea `MaxPlayer/2` widgets por equipo y les asigna `SlotIndex=0..4`. Después busca usuarios/bots reales por `SlotIndex` y marca los huecos como `Empty` o `Empty_AddBot`. Añadir objetos vacíos a `Team1List/Team2List` produciría usuarios/bots ficticios, no más slots.
2. **AddBot visible exige identidad de host.** El primer hueco de cada equipo se convierte en `Empty_AddBot` sólo si el usuario local es host, el modo no es `GamePickType==2`, y todavía no hay otro AddBot en ese equipo. `GamePickType!=2` se cumple en la captura (`6`).
3. **La regla de 10 no gobierna la captura tipo 6.** En el host, el start comprueba readiness de humanos no host y, **sólo cuando `GamePickType==2`**, exige `Team1List.Num + Team2List.Num >= 10`. Host y bots no exigen ready; los bots sí cuentan como entradas para ese total.
4. **`gameWaitRoom.Region` no participa en estos guards.** Normalizar sólo `Region:""` a `Local` no cambia población, host, AddBot ni habilitación de start.
5. **Primera diferencia viable para los controles ausentes: perfil propio no alineado.** Host y local-user se calculan comparando `my_profile.account_id` (`own+0x30`) con `RoomPlayer.UserLoginID`. Si no coincide, no hay `Empty_AddBot` y no se actualiza el botón de inicio. La captura no contiene `my_profile`, pero el valor runtime real de `own+0x30` no se midió: la causa de identidad es un candidato fundamentado, no una V confirmada.

Candidato mínimo compatible a probar antes de create, sin exigir `request_userprofile`:

```json
{
  "Protocol": "oneway",
  "my_profile": {
    "account_id": "GUID_de_enter_server",
    "nickname": "Nickname_de_la_sesion",
    "region": "Local"
  }
}
```

Para la sesión capturada, los valores dinámicos son el GUID de `enter_server`, `Player4` y `Local`. `account_id` es el campo necesario para los guards; nickname/región conservan presentación y la región deseada. Este candidato no se aplicó ni se validó visualmente.

## 1. Captura y primera diferencia real

Fuente: `captures/front/1798440947467-4-127.0.0.1_54577-packets.jsonl`.

- Líneas 7–9: lobby con mapas tipos 3 y 5 y party.
- Líneas 15–17: request con región vacía recibe ACK `region:"Local"`.
- Línea 18: roomlist posterior usa `Local`.
- Línea 20: create usa `pickType:6`, `maxplayer:10`, Agolith y **`region:""`**. El ACK de región no fija la región deseada usada por create.
- Línea 21: `GamePickType:6`, `MaxPlayer:10`, `Region:""`, `GameRoomState:0`; un host real en Team1, Team2 vacío. `HostUser.UserLoginID` y `Team1List[0].UserLoginID` coinciden con el GUID de `enter_server`.
- No hay `request_userprofile`, `my_profile`, `slotchangebot` ni gamestart en la sesión.
- Leave posterior no forma parte de esta investigación.

La captura demuestra que faltan datos propios de perfil en el cable, pero no demuestra por sí sola el contenido runtime de `own+0x30`. Tampoco hace falta perfil para **crear** los widgets vacíos: ese bucle depende de `MaxPlayer`.

## 2. Assets y clases

| Asset | Clase nativa | Función relevante |
|---|---|---|
| `/Game/UI/Lobby/Flow/CustomGame/Custom_Game_Lobby` | `OPCustomMatch_RoomDetailPage` | Sala, contenedores TeamLeft/TeamRight/Spectator y bottombar |
| `/Game/UI/Lobby/Flow/CustomGame/Slot/Slot_Custom_Player` | `OPCustomMatch_UserSlot` | Paneles User/Bot/Empty/AddBot y eventos de slot |
| `/Game/UI/Lobby/Slot/CustomRoomBottomBar` | `OPCustomRoomBottomBarWidget` | Start/Ready/CancelReady y texto de condición |
| `/Game/UI/Lobby/Flow/CustomGame/Custom_practicel_Main` | Widget practice | Contiene el literal localizado de 10 participantes |

`Custom_Game_Lobby` tiene `UserSlotClass=Slot_Custom_Player_C`, `Bind_Vertical_TeamLeft`, `Bind_Vertical_TeamRight`, `Bind_Warp_TeamSpectator` y `Bind_CustomRoomBottomBar`. Su Ubergraph sólo gestiona presentación/eventos; la población y los guards principales son nativos.

## 3. Población de Team1/Team2 sin placeholders

### `RoomDetailPage::OnUpdate` — `0x1419a8af0`

El cuerpo decompiló completo con estado `ok`. Después de actualizar título/subtítulos llama incondicionalmente tres veces al constructor de slots:

```text
0x141989ad0(TeamLeft,  CustomMatchClientData+0x170, team=0)
0x141989ad0(TeamRight, CustomMatchClientData+0x180, team=1)
0x141989ad0(Spectator, CustomMatchClientData+0x190, team=2)
```

Los offsets `0x170/0x180/0x190` corresponden a las listas dentro de `gameWaitRoom`.

### Constructor de slots — `0x141989ad0`

Si el contenedor no tiene hijos:

```c
if (team == 2)
    count = gameWaitRoom->SpectatorsMaxNum; // +0x5c
else
    count = gameWaitRoom->MaxPlayer >> 1;   // +0x58

for (slot_index = 0; slot_index < count; slot_index++) {
    widget = create(UserSlotClass);
    widget->SlotIndex = slot_index;         // +0x279
    widget->TeamSlotType = team;            // +0x278
    widget->ParentPage = room_detail;        // +0x280
    add_to_container(widget);
}
```

Con `MaxPlayer=10`, crea cinco widgets por equipo aunque `Team2List` esté vacío.

Después, para cada widget:

- Busca en la lista real un `RoomPlayer` con el mismo `SlotIndex`.
- `IsBot=false`: estado `1/UserIn`, llama `SetUser (0x1419b6fb0)` y `OnUpdate` del slot.
- `IsBot=true`: estado `2/BotIn`, llama `SetBot (0x1419ad6b0)`.
- Sin entrada coincidente: estado `3/Empty` o `4/Empty_AddBot` según el guard siguiente.

**Consecuencia:** un placeholder con `IsBot=false` entra en la rama `UserIn`; si además no es host y `IsReady=false`, bloquea readiness. Un placeholder `IsBot=true` entra en `BotIn`. Ninguno es un “slot vacío” nativo. No hay evidencia para añadirlos.

### `SetPanel` — `0x1419b3e40`

El enum ya recuperado y los cuatro paneles confirman:

| Estado | Valor | Panel mostrado |
|---|---:|---|
| `UserIn` | 1 | Usuario |
| `BotIn` | 2 | Bot |
| `Empty` | 3 | Vacío |
| `Empty_AddBot` | 4 | Añadir bot |
| `Locked`/otros | 5/0 | Ninguno de esos paneles |

## 4. Guard de AddBot y envío de `slotchangebot`

### Visibilidad del engranaje/AddBot

En `0x141989ad0`, para un hueco no espectador:

```c
if (is_local_room_leader
    && team != 2
    && !already_have_addbot_in_this_team
    && gameWaitRoom->GamePickType != 2) {
    state = Empty_AddBot; // 4
    already_have_addbot_in_this_team = true;
} else {
    state = Empty;        // 3
}
```

`CustomMatchClientData+0xc1` es `gameWaitRoom.GamePickType` (`0x68+0x59`). Sólo se crea un panel AddBot por equipo en cada refresco. La captura tipo 6 pasa el guard de modo; el punto sospechoso es `is_local_room_leader`.

### Click y request

Cadena:

```text
OnClickAddBot thunk 0x141b212d0
  -> cuerpo 0x14199fbf0
  -> guard 0x1419abfe0
  -> constructor 0x141450770
```

El constructor recibe exactamente:

```text
team_slot_type = widget+0x278
slot_index     = widget+0x279
bot_hero_id    = widget+0x2d0
bot_position   = widget+0x2d4
```

`0x1419abfe0` depura las listas de héroes disponibles de cada equipo eliminando solapes/bans ya presentes en los RoomPlayer. Devuelve falso si la lista seleccionable queda vacía; en ese caso `0x14199fbf0` muestra `ERR.EC_31_Custom` (“Error al crear o cambiar un bot de jugador”). No consulta región ni `MaxPlayer` en ese punto.

`Req_InRoom_SlotChange_Bot` (`0x141ad7f40`) llega al mismo constructor `0x141450770`. Por tanto el handler Rust existente es posterior a estos guards y no puede resolver su visibilidad.

## 5. Start, readiness y regla de 10

### Identidad local previa

Dos funciones gobiernan la actualización:

- `0x14144bff0`: compara el identificador local `own+0x30` con `gameWaitRoom.HostUser.UserLoginID` (`CustomMatchClientData+0x100`). Es el predicado de host usado por AddBot y Start.
- `0x141448420`: busca ese mismo identificador local en `RoomPlayer.UserLoginID` de Team1, Team2 y Spectators. Si no encuentra un registro, `RoomDetailPage::OnUpdate` no ejecuta la actualización final del botón.

El agente `request-userprofile` demostró que `0x14155ee30` copia `my_profile.account_id` a `own+0x30`, nickname a `+0x48` y región a `+0xf0`. No hace falta ese request para crear slots, pero una identidad propia no alineada impide los controles descritos.

### Host: habilitación exacta

En `0x1419a8af0`, para host:

```c
ready = true;
for (player in Team1List + Team2List) {
    if (!player.IsBot && !player.IsHost && !player.IsReady)
        ready = false;
}

enabled = ready;
if (gameWaitRoom.GamePickType == 2)
    enabled = enabled && (Team1List.Num + Team2List.Num >= 10);

bottombar.GamePickType = gameWaitRoom.GamePickType;
show_start(enabled);
```

- Host no necesita ready.
- Bots no necesitan ready.
- Humanos no host sí necesitan ready.
- El total de 10 usa los `Num` de las listas, sin filtrar `IsBot`: humanos y bots cuentan.
- Para `GamePickType!=2` no existe esa exigencia de 10 en este guard.

Con la captura tipo 6, un host solo, listas `1+0`, GUID local alineado y sin humanos no host, el modelo estático produce `enabled=true`.

### Click de Start

- `Req_InRoom_GameStart`: thunk `0x141ad7bb0` → constructor `0x141450230`.
- `OPCustomRoomBottomBarWidget::OnClickDone`: thunk `0x141b274e0` → cuerpo `0x141a22ee0`.
- Si `CurrentBtnType==1` (Start), `0x141a22ee0` llama `0x141450230`; tipos 2/3 envían `custom_ls_ready`.

No hay otra comprobación de 10 en `OnClickDone`; conserva guards genéricos de transición/conexión. El bloqueo de participantes está en el refresco de enabled, no en el constructor del paquete.

### Texto de 10 participantes

La clave exacta es `UI.CustomGame_Competitive_Play_Notice`:

- en: `[Draft Pick] Game can only proceed when 10 players participate.`
- es-419: `[Selección de reclutamiento] La partida solo iniciar proceder si participan 10 jugadores.`
- ko: `[영웅 교차 선택] 게임은 10명이 모두 참여해야 진행할 수 있습니다.`

El literal está serializado en `Custom_practicel_Main.uexp:0x689e`. `CustomRoomBottomBar` contiene además comparaciones UMG de `GamePickType` con `2`, `6` y `7` y varias llamadas de visibilidad sobre `Bind_Text_Condition_Start`; no se usó una decodificación parcial de esas ramas para atribuir el texto a un tipo concreto.

Por tanto, la **regla numérica** está cerrada (`GamePickType==2`, total de entradas>=10), pero la presencia visual del texto con la captura tipo 6 no demuestra que esa regla esté activa. La relación exacta del literal practice con el texto que el usuario vio en esta sala queda pendiente de V/runtime. No se propone añadir nueve bots para satisfacer un texto cuyo guard no corresponde al tipo capturado.

## 6. Región y perfil: candidato mínimo

`gameWaitRoom.Region` no se lee en `0x141989ad0`, `0x1419a8af0`, `0x14144bff0`, `0x141448420`, `0x1419abfe0` ni `0x141a22ee0`. Es dato de presentación/transporte en estas rutas. Cambiar sólo `""` a `Local` no altera los predicados anteriores.

En cambio, `my_profile` tiene dos efectos nativos relevantes:

1. `account_id` alimenta `own+0x30`, usado por host/local-user.
2. `region` llega a `SetDesiredMatchMakingRegion (0x141500b00)`, lo que explica por qué una sesión sin perfil propio puede crear con `region:""` aunque el ACK global haya respondido `Local`.

El dispatcher general sin `ack`, `0x141a62790`, llama `0x14155fd20`; ese parser reconoce `my_profile` y ejecuta `0x14155ee30`. Por eso el candidato `Protocol:"oneway"` sin `ack` es compatible con la ruta existente. Debe enviarse antes de create para que la sala se construya con identidad y región ya inicializadas.

**Límite del candidato:** otra escritura SDK nativa (`0x1414d5050 -> 0x14155ee30`) también puede actualizar el perfil propio. No se midió su resultado en esta sesión. Por ello no se afirma que `own+0x30` esté vacío; se afirma que la captura carece de `my_profile` y que una desalineación produce exactamente la pérdida de AddBot/Start descrita.

## 7. Validación estática y de protocolo

### Protocolo observado

La captura real valida los valores de entrada: tipo 6, MaxPlayer10, región vacía en create, un host y ausencia de mensajes propios de perfil/bots/start. No contiene una prueba del candidato. No se enviaron respuestas nuevas al cliente ni se modificó producción.

### Estática nativa/UMG

- Funciones principales decompiladas con estado `ok`: `0x141989ad0`, `0x1419a8af0`, `0x1419abfe0`, `0x1419b3e40`, `0x14199fbf0`, `0x141a27390`, `0x141a22ee0`, `0x14144bff0`, `0x141448420`, `0x141988460` y wrappers de requests.
- Thunks leaf verificados por desensamblado pequeño: AddBot `0x141b212d0 -> 0x14199fbf0`, gamestart `0x141ad7bb0 -> 0x141450230`, click Done `0x141b274e0 -> 0x141a22ee0`.
- Extracciones del pak con `index_sha1_match=true` y `directory_sha1_match=true`.
- El proyecto paralelo estuvo bloqueado por otro trabajo; no se mató ese proceso ni se borraron locks. Las operaciones se ejecutaron en el proyecto existente `OverprimeScan`, también `-noanalysis -readOnly`, sobre el mismo PE original. Una pasada propia de desensamblado amplio quedó atascada en `DecompilerSwitchAnalyzer` y fue cancelada; se repitió con rangos pequeños por thunk.

### Sonda `std`

Sonda temporal Rust usando el parser real `server/src/json.rs`. Leyó la captura, construyó el candidato en memoria y evaluó los predicados recuperados. No ejecutó código nativo ni UI.

Salida real:

```text
PASS capture model: MaxPlayer10 creates 5 widgets per team without placeholders; type6; host GUID matches enter_server
PASS identity model: empty own account_id finds no local user/host; aligned my_profile account_id finds both
PASS start model: type6 does not require 10; type2 requires total entries>=10 and readiness; bots count as entries and are readiness-exempt
PASS addbot model: aligned host plus type!=2 permits first Empty_AddBot per team; empty own yields Empty only
PASS candidate oneway my_profile: native account_id/nickname/region only; no ack/user_profile; JSON round-trip
PASS region independence: empty->Local changes no local-user, host, readiness, slot-count or pick-type predicate
ALL CUSTOM ROOM SLOT STATIC PROBES PASSED
```

El caso `own=""` es un control del modelo, no una lectura runtime del cliente.

## 8. Hashes SHA-256

| Archivo | SHA-256 |
|---|---|
| Captura real | `b2274d381799042cce6797432673b357246adbda8d211db4148b8b1af63d65f0` |
| `Custom_Game_Lobby.uasset` | `376e168925c00de164ff2d611b9a76f5a0c9ed0e1a3e19ac723d8de0d415dfee` |
| `Custom_Game_Lobby.uexp` | `39b27069eba4e0d27ce44bdbccbf5dca371e014f772ed287bdd7eaa08af04dda` |
| `Slot_Custom_Player.uasset` | `7dda002bfa6fff72934652e1e6d6ff1facb04bcaf90d636dc25dbef62e247c3e` |
| `Slot_Custom_Player.uexp` | `a61d909dee80c42d97140e43d74e5fa2b4bd329ed0508f32ad32984f71f371a8` |
| `CustomRoomBottomBar.uasset` | `6509929fe0c6620c8e867779f575c517644a9f7a53e98ce5f11e203cef1588ff` |
| `CustomRoomBottomBar.uexp` | `ba2a8df6b37bd7f1c8337504e17d5bc706e60b7fe05c2be103d08312ab5110d9` |
| `Custom_practicel_Main.uasset` | `60c71a524d9cd1d3b7bd65a9033af8547efc1461300e0465a53ca1bcdd8f8b97` |
| `Custom_practicel_Main.uexp` | `49cb2032d2f39e99aeff4ecbdb08d60c8929bcbd4cc0a7e6b65120ebcb656d12` |
| `OverPrime-en.locres` | `13623fa29b644ba11db2b8229d030570f9e0ce250ed3883e37d89c9d7e724d77` |
| `OverPrime-es-419.locres` | `70b9c345f7f2bbb53dff22fdb68b3fa4471243f2ccaf96150faf3e01b0072ce6` |
| `OverPrime-ko.locres` | `c670a0a0aa75a67d079aaa3f71af646b6585cebb7956aeb6a65072b6f0bf5b8d` |
| `141989ad0.c` temporal | `387d0a2461f855e74b522109b5f924828fe5b774c4de9a2ac577d18a08ac5ea0` |
| `1419a8af0.c` temporal | `cf77ed2ab1dae2af67504701b5c29bb98a33fc15255a435174396ea19137816d` |
| `1419abfe0.c` temporal | `2b820c353f25443440fb9cc3806e8bc18064aa45dc926da029491440a34e743b` |
| `static_probe.rs` temporal | `51437226c019c34d8a4a61d789df6f9418f6e1b6e90a66c8f4bb28604914ef4b` |
| `static-probe-results.tsv` temporal | `d049fa3d27e63242dbb1ffd09f6ce1db015406edd799c1df3e3aa77eae250f08` |

PE original de referencia: `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4`, registrado por los informes Ghidra previos.

## 9. Handoff y V pendiente

Orden recomendado para la siguiente prueba, sin añadir placeholders:

1. Emitir `oneway.my_profile` con `account_id` dinámico antes de create.
2. Capturar que create pasa a usar la región deseada; esto es un efecto secundario, no la prueba principal.
3. El usuario abre la sala y reporta por separado: cinco huecos por equipo, primer AddBot de Team1/Team2, request `slotchangebot`, botón Start y texto de condición.
4. En tipo 6, no exigir diez participantes por el texto. En tipo 2, comprobar readiness de humanos no host y total humano+bot>=10.
5. Si los controles siguen ausentes, medir runtime `own+0x30`, `HostUser.UserLoginID`, `FUN_14144bff0`, `FUN_141448420` y los hijos creados por `0x141989ad0`. No inventar otro esquema de RoomPlayer antes de ese dato.

No se afirma viaje, spawn, IA ni combate. El candidato de perfil y la desaparición/visibilidad del texto de 10 requieren validación visual.

## 10. Limpieza

Se eliminó `server/target/agent-custom-room-slots/` completo, incluidos assets, decompilados, scripts Rust/Java, EXE/PDB y logs. `test ! -e target/agent-custom-room-slots` terminó correctamente. La única pasada en segundo plano propia fue cancelada antes por quedar atascada; el resto terminó en primer plano. No se creó estado de servicio ni se modificó producción.
