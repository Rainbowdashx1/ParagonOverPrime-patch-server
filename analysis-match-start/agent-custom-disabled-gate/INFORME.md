# Gate “Partida personalizada desactivada”

Fecha: 2026-12-28.

Estado: **Investigación**. No se modificó producción, cliente, plantillas, servidor ni documentos compartidos. No se ejecutó Paragon/UI, no se descargó contenido y no se reiniciaron servicios.

## Resultado exacto

El popup es `ERR.Service_102`. En la ruta observada lo dispara `UOPCustomMatch_CreateRoomPage::CreateRoomByData`, cuyo cuerpo nativo comienza en `0x14198c5d0`, cuando el array interno de `Bind_MapSelector` tiene `Num == 0`.

Ese array se llena en `UOPCustomMatch_CreateRoomMapSelector::Init` (`0x14198ec40`) desde `lobby_response.matchmaking_setting.maps`. Una entrada sólo se añade si cumple:

```text
use == true && lock == false && match_type == 5 (EMT_Custom)
```

La plantilla activa contiene únicamente Agolith con `match_type:3` (`EMT_VS_AI`). Por tanto el selector Custom queda vacío y el popup se produce antes de serializar `custom_ls_create`.

Candidato mínimo conservador: añadir una segunda entrada `maps` con el mismo esquema ya aceptado, `key=LV_Agolith_P`, `use=true`, `lock=false`, `numplayers=[5]`, `match_type=5`, conservando la entrada tipo 3. No se necesita un booleano `custom_enabled`, cambiar región, party, `game_setting`, CDN ni parchear el cliente para este guard.

## 1. Alcance y fuentes revisadas

Entradas principales:

- `captures/front/1798435621850-1-127.0.0.1_53959-packets.jsonl`.
- `analysis-match-start/agent-bot-standalone-integration/INFORME.md`.
- `analysis-match-start/agent-vs-ai-button/INFORME.md` y sus utilidades de extracción/inspección.
- `analysis-room-flow/INFORME.md` para separar `custom_ls_info result:1` de este gate.
- `analysis-match-start/agent-bots/INFORME.md` y `analysis-match-start/decompiled-core/141507050.c` para el parser de `matchmaking_setting.maps`.
- Pak instalado `E:/SteamLibrary/steamapps/common/Overprime/Overprime/Content/Paks/pakchunk0-WindowsClient.pak`.
- Proyecto `ghidra/parallel-project/OverprimeParallel`, siempre `-noanalysis -readOnly`.

El único resultado persistente de esta tarea es este `analysis-match-start/agent-custom-disabled-gate/INFORME.md`. Assets, scripts, ejecutables y logs de trabajo se mantuvieron bajo `server/target/agent-custom-disabled-gate/` hasta la limpieza.

## 2. Qué demuestra la captura y qué no

| Líneas | Hecho | Interpretación sustentada |
|---|---|---|
| 7–9 | Llegan `lobby_response`, mapas y `party_info` | Lobby y party ya están disponibles; no explican el popup |
| 8 | `maps` sólo contiene `LV_Agolith_P`, `use:true`, `lock:false`, `numplayers:[5]`, `match_type:3` | Hay mapa VS AI, pero ninguna entrada Custom tipo 5 |
| 12–13 | `custom_ls_info` recibe `result:1` | No hay sala actual; el callback no emite `ERR.Service_102` |
| 15–17 | Cliente pide `region:""` y recibe `""` | La región vacía es un hecho separado; el guard recuperado no la lee |
| 18–25 | Tres `custom_ls_roomlist` y respuestas vacías | La lista de salas sí se ejecuta |
| Toda la captura | No hay `custom_ls_create` ni gamestart | El corte está antes de los handlers standalone de create/gamestart |
| Toda la captura | No hay `error_code:102` | No se evidencia la ruta del despachador global de errores |

`analysis-room-flow` fija create en constructor `0x141450cb0` y callback `0x14143bd90`. La ausencia del request encaja con el guard previo descrito abajo; `custom_ls_info result:1` no se reinterpreta como señal de deshabilitación.

## 3. Texto y assets UMG

### 3.1 Localización exacta

Se extrajeron sólo `OverPrime-en.locres`, `OverPrime-es-419.locres`, `OverPrime-ko.locres` y `OverPrimeStringTable` desde offsets ya catalogados en `analysis-game-transition/pak-map-files-all.tsv`.

Una sonda Rust `std` parseó el formato locres versión 3: cabecera, namespaces/claves, hashes, índices y array de `FString + refCount`. Validó el total de claves por archivo. Resultado:

| Clave | Idioma | Texto |
|---|---|---|
| `ERR.Service_102` | en | `Custom Game Mode has been disabled for server stability. We apologize for any inconvenience you've experienced.` |
| `ERR.Service_102` | es-419 | `Se desactivó el modo de Partida personalizada para mejorar la estabilidad del servidor. Lamentamos los inconvenientes que pudiste haber experimentado.` |
| `ERR.Service_102` | ko | `서버 안정성을 위해 현재 사용자 설정 게임이 비활성화되었습니다. 게임 이용에 불편을 드려 죄송합니다.` |

Datos de la clave en los tres recursos: namespace `OverPrimeStringTable`, key hash `0dec4cbb`, source hash `eafe1ea3`. Índices localizados: en `1255`, es-419 `1195`, ko `1241`.

La clave ASCII nativa está en `0x144be3e40`; las referencias RIP exactas caen en `0x14198ca42` y `0x141a630b7`.

Se descartó `UI.CustomGame_Competitive_Restriction` (`0x144be42e0`): su texto real es la restricción de Draft Pick que exige 14 héroes, no este mensaje.

### 3.2 Widget y clase

Cadena de assets extraídos mediante los offsets ya catalogados (`Custom_Game_Make`: `3965420/3965448`; `Custom_Game_MapSelector`: `3965160/3965188`; locres en/es-419/ko: `2292004/2292064/2292652`):

- `/Game/UI/Lobby/Flow/CustomGame/Custom_Game_Make`, clase Blueprint `Custom_Game_Make_C`, deriva de `OPCustomMatch_CreateRoomPage`.
- Contiene `Bind_Create`, `Bind_Edit_GameTitle`, `Bind_Edit_Password`, `Bind_MapSelector` y referencia la función nativa `CreateRoomByData`.
- `/Game/UI/Lobby/Flow/CustomGame/Buttons/Custom_Game_MapSelector`, clase `Custom_Game_MapSelector_C`, deriva de `OPCustomMatch_CreateRoomMapSelector`.

La tabla reflejada de `OPCustomMatch_CreateRoomPage` fija:

| Propiedad | Offset |
|---|---:|
| `Bind_Edit_GameTitle` | `0x288` |
| `Bind_Edit_Password` | `0x290` |
| `Bind_MapSelector` | `0x298` |

La tabla de `OPCustomMatch_CreateRoomMapSelector` fija `ParentWidget=0x260`, `Bind_Right=0x268`, `Bind_Left=0x270`, `Bind_Text_Text=0x278`. Después comienza su estado interno: array de mapas en `0x280`, `Num` en `0x288`, capacidad en `0x28c`, índice seleccionado en `0x290`.

## 4. Función que dispara el popup y guard exacto

### 4.1 Ruta CreateRoomByData

La tabla de registro nativo relaciona `CreateRoomByData` con el thunk `0x141b20890`. En `0x141b208a5` hay un salto al cuerpo `0x14198c5d0`.

`0x14198c5d0` primero valida título y contraseña; sus claves de error cercanas son `UI.Custom_RoomName_Input_Error_Desc` y `UI.Custom_RoomPassword_Input_Error_Desc`. Con esos datos válidos, la rama relevante es:

```c
// this = OPCustomMatch_CreateRoomPage
// this+0x298 = Bind_MapSelector
if (*(int32_t *)(*(uint64_t *)(this + 0x298) + 0x288) == 0) {
    // Construye texto desde 0x144be3e40 = ERR.Service_102
    // y abre el popup mediante la ruta de alerta del widget.
} else {
    FUN_14198c260(...); // continúa la creación
}
```

La construcción de la clave ocurre en `0x14198ca42`; la llamada a `FUN_141a5e500` abre la alerta en la misma función. El cuerpo decompiló completo con estado `ok`.

`FUN_14198c260` (`0x14198c260–0x14198c4f3`) termina llamando a `FUN_141450cb0`, el constructor de `custom_ls_create`. Por tanto:

```text
Bind_Create / CreateRoomByData
  -> 0x14198c5d0
  -> Bind_MapSelector.Maps.Num == 0
  -> ERR.Service_102
  -> retorno sin custom_ls_create
```

Con `Num != 0`, la otra rama llega al constructor de create. Las validaciones de nombre/contraseña permanecen activas.

Existe una segunda forma nativa de mostrar la misma clave: el despachador general `0x141a62790` la selecciona cuando procesa `error_code == 102` (`0x66`). La captura no contiene ese campo, así que esta ruta alternativa queda registrada pero no se atribuye al caso observado.

### 4.2 Cómo se llena el array del selector

Cadena reflejada:

```text
Init getter/exec 0x141b21040 -> cuerpo 0x14198ec40
Update exec    0x141b22a90 -> cuerpo 0x1419b93e0
```

`0x14198ec40` decompiló completo (`278` líneas, estado `ok`). Su comportamiento es:

1. Libera el array anterior `this+0x280` y pone `Num=0` en `this+0x288`.
2. Obtiene `MatchMakingClientData` mediante `FUN_1414e04a0`.
3. Copia los registros de mapas desde `*(MatchMakingClientData+0xb0)+0x20/+0x28`; cada registro mide `0x38` bytes.
4. Para cada registro evalúa:

```c
use        = *(uint8_t  *)(record + 0x30);
lock       = *(uint8_t  *)(record + 0x31);
match_type = *(int32_t *)(record + 0x34);

if (use != 0 && lock == 0 && match_type == 5) {
    append_selector_map(record); // elemento de 0x18 bytes en this+0x280
}
```

5. Selecciona una entrada válida, copia su clave al padre y actualiza el texto. Con una sola entrada e índice `0`, el índice es válido.

`Update` (`0x1419b93e0`) actualiza selección/texto; no vuelve a poblar el array desde la red. El candidato debe llegar en `lobby_response` antes de construir la página. Si se actualizara en caliente, hay que reabrir/reconstruir la página para volver a ejecutar `Init`.

### 4.3 Origen de red

El parser existente `0x141507050` procesa `matchmaking_setting` y luego `maps`. En `analysis-match-start/decompiled-core/141507050.c:2470-2644`:

- limpia el array anterior en `param_1[0x16]+0x20/+0x28` (`param_1[0x16]` equivale al desplazamiento `0xb0`);
- lee cada objeto `key`, `use`, `lock`, `numplayers`, `match_type`;
- añade registros de `0x38` bytes al mismo array que consume `Init`.

El enum nativo ya catalogado fija `EMT_VS_AI=3`, `EMT_Practice=4`, `EMT_Custom=5`, `EMT_Tutorial=6`.

Conclusión de origen: este gate procede de `lobby_response.matchmaking_setting.maps`. No procede de `custom_ls_info`, `party_info`, región, `game_setting`, CDN ni de un flag Custom separado. `numplayers` se copia como parte del registro, pero sus valores no participan en el predicado de este guard.

## 5. Candidato mínimo compatible

Añadir a la lista existente, sin sustituir la entrada VS AI:

```json
{
  "key": "LV_Agolith_P",
  "use": true,
  "lock": false,
  "numplayers": [5],
  "match_type": 5
}
```

La lista candidata tendría dos objetos:

```json
"maps": [
  {
    "key": "LV_Agolith_P",
    "use": true,
    "lock": false,
    "numplayers": [5],
    "match_type": 3
  },
  {
    "key": "LV_Agolith_P",
    "use": true,
    "lock": false,
    "numplayers": [5],
    "match_type": 5
  }
]
```

Razones de compatibilidad:

- Usa únicamente claves y tipos del parser nativo ya ejercitados por la plantilla.
- `match_type:5` es el valor Custom recuperado, no un ID nuevo.
- `use:true` y `lock:false` son las dos condiciones explícitas del selector.
- `numplayers` no afecta a este guard; se conserva `[5]` por compatibilidad con el esquema activo y el fallback Agolith/5 ya investigado, no porque el popup lo exija.
- La entrada tipo 3 permanece intacta.
- No se propone omitir el popup, alterar el salto, forzar `Num`, cambiar `CreateRoomByData` ni añadir un flag inventado.

Este candidato sólo cubre el gate del selector. La creación posterior, roster, bots, viaje y partida se validan por separado.

## 6. Validación de protocolo y estática, separadas

### 6.1 Protocolo observado

La captura real aporta el estado de entrada: mapa tipo 3, ausencia de tipo 5, `custom_ls_info result:1`, roomlists y ausencia de create/gamestart. No contiene una prueba del candidato, porque no se cambió la plantilla ni se envió una respuesta nueva al cliente.

Los handlers standalone anteriores siguen siendo posteriores a este gate; esta investigación no los modificó ni repitió su batería.

### 6.2 Estática nativa y assets

- Todas las funciones principales (`0x14198c5d0`, `0x14198c260`, `0x14198ec40`, `0x1419b93e0`) decompilaron con `summary.tsv` en estado `ok`.
- Los thunks leaf sin `.pdata` se verificaron por desensamblado dirigido: `Init 0x141b21055 -> 0x14198ec40`; `Update 0x141b22aa5 -> 0x1419b93e0`; `CreateRoomByData 0x141b208a5 -> 0x14198c5d0`.
- Las extracciones del pak validaron `index_sha1_match=true` y `directory_sha1_match=true`.
- Las clases, imports, exports y offsets reflejados proceden de los assets extraídos, no de nombres supuestos.

### 6.3 Sonda offline del candidato

Se compiló con `rustc --edition=2024`, usando directamente el parser real `server/src/json.rs` mediante `#[path]` y sólo `std`. Leyó la plantilla activa sin escribirla, construyó el candidato en memoria y aplicó exactamente el filtro nativo `use && !lock && match_type==5`.

Resultados finales:

```text
PASS current_template: match_type=3 only; custom selector Num=0
PASS candidate: type5 yields Num=1; type3 preserved; JSON round-trip
PASS control_use_false: custom count=0
PASS control_locked: custom count=0
PASS control_vs_ai_not_custom: custom count=0
PASS control_numplayers_not_gate: custom count=1 con numplayers=[]
ALL CUSTOM DISABLED GATE STATIC PROBES PASSED
```

Esto valida JSON y el modelo exacto del guard, no la UI gráfica.

Incidencias de harness durante la investigación: la primera llamada headless no tenía `JAVA_HOME`; se usó el JDK 21 ya instalado. Un intento encontró el proyecto Ghidra bloqueado y se continuó con assets hasta que quedó libre, sin matar procesos ni borrar locks. El lector locres se corrigió para incluir el contador del array y `refCount`; la versión final consumió todos los registros. Exploraciones de offsets que resultaron pertenecer a otros widgets no se usaron como evidencia de la conclusión.

## 7. Hashes SHA-256

### Entradas persistentes

| Archivo | SHA-256 |
|---|---|
| Captura `1798435621850-1-127.0.0.1_53959-packets.jsonl` | `c7880ae13c6c108c323763dcfde3487e65ee8cd087f31bf1e7ca87538e45ec2a` |
| `server/responses-auto-join/lobby_request.json` activa, sin cambios | `726c7f9125bcd140c085e8cce5075599a1d0874afa8438b9bd1ca881302b6e0b` |

### Assets extraídos temporalmente

| Asset | SHA-256 |
|---|---|
| `Custom_Game_Make.uasset` | `91c345496eb25b54d0c5708ed2bbb25aff0f7276a8040ac40d57ff87dde2b7fb` |
| `Custom_Game_Make.uexp` | `8fa5ce0cf2794e3bf34358b63986f310c8dcf0e9e94e4ff1ac9626f7c48be700` |
| `Custom_Game_MapSelector.uasset` | `04d047b27deb111e448aae5f1228ad4a2c6470cfa77ce006f27d2687d5b06a9c` |
| `Custom_Game_MapSelector.uexp` | `2f93f20d5c7352adef74a0073ee331d7b3ffb2282f0a8bc1baf3149e2180a2d0` |
| `OverPrime-en.locres` | `13623fa29b644ba11db2b8229d030570f9e0ce250ed3883e37d89c9d7e724d77` |
| `OverPrime-es-419.locres` | `70b9c345f7f2bbb53dff22fdb68b3fa4471243f2ccaf96150faf3e01b0072ce6` |
| `OverPrime-ko.locres` | `c670a0a0aa75a67d079aaa3f71af646b6585cebb7956aeb6a65072b6f0bf5b8d` |

### Sonda final temporal

- `static_probe.rs`: `57d1a5a7ef246bab76f26768819cb697c573d17b7c8d314f167d66aad5594030`.
- `static-probe-results.tsv`: `4fc54ac701c33d7ed0afcc5d42e04ff456e1d4c8bb335285210fcabcb8b2fc27`.

El proyecto Ghidra es el mismo cuyo PE original tiene SHA-256 `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4`, registrado en `agent-vs-ai-button/INFORME.md:259`. No se preparó ningún parche. El cliente de referencia para cualquier trabajo futuro sigue siendo `4dca7d970a8cdf446784beec2e6a8bc7e0722833310d460e45c267df1044bc27`.

## 8. Validación visual pendiente y handoff

No se ejecutó UI; queda pendiente confirmar gráficamente que el mapa tipo 5 evita este popup y permite continuar.

Handoff recomendado para una transacción posterior, después de aprobación:

1. Añadir la entrada tipo 5 a `lobby_request.json` conservando la tipo 3 y registrar el hash anterior.
2. Iniciar una sesión nueva para que `lobby_response` llegue antes de construir `Custom_Game_Make`; si la página ya estaba abierta, cerrarla y reabrirla para ejecutar `Init`.
3. Confirmar en captura que `lobby_response.maps` contiene tipos 3 y 5.
4. El usuario abre Partida personalizada y pulsa Crear con nombre/contraseña válidos. Resultado esperado de este guard: no aparece `ERR.Service_102` y el cliente emite `custom_ls_create`.
5. Separar después create ACK, sala, bots y gamestart. No atribuir viaje, spawn, IA o combate a esta corrección.
6. Si reaparece el mismo texto sin cambiar el guard, revisar si la captura contiene `error_code:102`, porque el despachador global `0x141a62790` es la otra ruta nativa de esa clave.

No hace falta preparar parche cliente para este candidato. Si una investigación posterior demuestra otro bloqueo que sí lo requiera, debe partir del hash `4dca7d97…` indicado arriba.

## 9. Limpieza

Se eliminó `server/target/agent-custom-disabled-gate/` completo; `test ! -e server/target/agent-custom-disabled-gate` terminó correctamente. Todas las sondas y pasadas Ghidra se ejecutaron en primer plano y terminaron antes de la limpieza. No se crearon capturas ni estados de servicio, no se detuvo ningún proceso y el único artefacto persistente nuevo es este informe.

## 10. Desplegado / P postdeploy

Estado de esta validación: **Desplegado** y **Protocolo** (P), con resultado `PASS`. No hubo un fallo de protocolo que exigiera rollback de la plantilla.

El orquestador aplicó el candidato y desplegó el frontal. Esta validación fue posterior, de sólo lectura respecto a producción: no editó plantillas, binarios, estado ni documentos compartidos, no reinició servicios y no ejecutó Paragon/UI.

### 10.1 Corte comprobado

- Ejecutable `server/target/debug/overprime-local-server.exe`: SHA-256 `dcd71e3d507ae863acaf9a159b5332fb1f196e8e85374c9f10af63bfcd241822`.
- Frontal real `127.0.0.1:19001`, PID `19976`, con `--custom-standalone`; el listener seguía perteneciendo al mismo PID al terminar.
- Nueva plantilla `server/responses-auto-join/lobby_request.json`: SHA-256 `71af4cfade841e04050e2e717e2effe980ac3fcea278504924afc53eaba74b86`.
- Respaldo `server/backups/lobby_request-before-custom-map.json`: SHA-256 `726c7f9125bcd140c085e8cce5075599a1d0874afa8438b9bd1ca881302b6e0b`, coincidente con la plantilla anterior.
- La plantilla desplegada contiene exactamente dos entradas Agolith: tipos 3 y 5, ambas `use=true`, `lock=false`, `numplayers=[5]`.

### 10.2 Método

Sonda temporal Rust con `std` y el crate local para reutilizar el codec/catálogo reales, bajo `server/target/agent-custom-map-postdeploy/`. Compilación y ejecución offline:

```bash
cargo run --offline \
  --manifest-path target/agent-custom-map-postdeploy/probe/Cargo.toml \
  --target-dir target/agent-custom-map-postdeploy/build
```

Usó welcome inicial, `enter_server`, framing y AES de sesión reales contra el frontal activo. GUID sintético único: `F17E20261228F17E20261228F17E0005`.

Secuencia y aserciones:

1. `welcome` y `enter_server` correctos.
2. Primer `lobby_request`: exactamente dos mapas Agolith, tipos 3 y 5, con los flags y `numplayers` exigidos. Llegó un único push `oneway` con `party_info=[]`, `party_guid=-1`, `party_region=Local`.
3. Segundo `lobby_request`: mismos dos mapas, sin otro `party_info`; una lectura adicional con timeout confirmó que no había otro frame. Por tanto party se emitió una sola vez por la conexión.
4. `custom_ls_create` con los campos nativos ya conocidos y `mapname=LV_Agolith_P`: ACK `result:0`, un humano host sintético y `room-2`.
5. `custom_ls_slotchangebot` Team2/slot0/Grux1006/Jungle5: ACK separado y `gameWaitRoom` con `IsBot=true`, `TeamSlotType=1`, `SlotIndex=0`, `BotHeroId=1006`, `BotPosition=5`. El contrato de catálogo confirmó skin base `1006001`.
6. `custom_ls_gamestart`: ACK `result:0` y push separado `custom_ls_gameStart_Not=true`, `UseDediServer:false`; `gameWaitRoom` conservó humano y bot, sin `force_join` ni `?listen`.
7. Cierre del socket principal. Una segunda conexión, sin `enter_server`, sólo envió `custom_ls_roomlist`: `room-2` desapareció en 112 ms. La lista todavía contenía una sala anterior ajena; la comprobación fue por el ID de la sala sintética, no por lista global vacía.

No se probó `user_region_setting_request`; por tanto esta validación no afirma la correlación opcional región vacía→Local.

### 10.3 Capturas P preservadas

| Captura | Contenido | SHA-256 |
|---|---|---|
| `captures/front/1798439622978-2-127.0.0.1_54434-packets.jsonl` | Enter, dos lobby, party única, create, addbot y gamestart sintéticos | `8eaa4530d99d2f378dcb5fd73ec2bca495dff20964b1889d40f5f4e54713b665` |
| `captures/front/1798439623400-3-127.0.0.1_54435-packets.jsonl` | `custom_ls_roomlist` posterior al cierre; `room-2` ausente | `3a22ab28c4f6e015e3a6762716736538094859c7a88756d9fea816102d164b73` |

Son capturas generadas por el frontal activo durante la prueba y se conservan como evidencia. No se editaron manualmente.

### 10.4 Salida real

```text
PASS welcome/enter_server synthetic GUID F17E20261228F17E20261228F17E0005
PASS lobby maps exactly Agolith type3+type5 use=true lock=false numplayers=[5]; party_info once
PASS custom_ls_create Agolith room room-2
PASS addbot ACK and separate gameWaitRoom Grux1006/Jungle5 base_skin=1006001
PASS gamestart ACK result0 and push UseDediServer=false human+bot no force_join/?listen
PASS disconnected and bot-only room room-2 removed in 112 ms
ALL CUSTOM MAP POSTDEPLOY PROBES PASSED
```

Hashes de los artefactos temporales al obtener esa salida:

- `probe/src/main.rs`: `782c825892d91430db9bf1d4d27d991bd6970da767d4de9fb2144bdff3889ad7`.
- `probe-results.log`: `5fd0e433310ee0b03128d01bff18887644c1745fdff403753fd22baae6ab72cb`.

### 10.5 Estado durable y directivas

| Archivo activo | Antes | Después |
|---|---|---|
| `state/front-19001/matches.json` | Ausente | Ausente; no se creó directiva |
| `state/front-19001/heroes.json` | Ausente | Ausente |
| `state/front-19001/tutorial.json` | `92ddf9bd9a81644a3a414f3b75f626f80020de1e85b4fc5f451a46f570b33a20` | Mismo SHA-256 |

La plantilla y el ejecutable conservaron también sus hashes iniciales después de la prueba. No quedó ningún proceso `custom-map-postdeploy-probe.exe`.

### 10.6 Límites

Este P demuestra que el frontal desplegado entrega los dos mapas y que el flujo standalone sintético funciona por protocolo. El popup `ERR.Service_102` y la emisión de `custom_ls_create` desde la UI real requieren confirmación visual del usuario. No se demuestra viaje/carga, spawn, posesión, IA, movimiento, habilidades, daño ni combate.

Se eliminó `server/target/agent-custom-map-postdeploy/` completo, incluidos fuentes de sonda, Cargo.lock, EXE/PDB y targets. `test ! -e target/agent-custom-map-postdeploy` terminó correctamente. Las dos capturas P anteriores se conservaron deliberadamente como evidencia; no se creó ningún estado temporal adicional.
