# VS IA después del lote de perfil: guard e inicialización del botón

Fecha: 2026-12-28.

**Investigación.** No se modificó producción, patcher, plantillas, cliente activo ni documentos compartidos; no se instaló ningún byte y no se ejecutó Paragon/UI.

## Resultado

1. **`community_level=0` no participa en el guard de VS IA.** En `CanShowPlayButton (0x141a06350)`, la única comparación de nivel está bajo `ELFT_CustomMatch=11` y exige nivel mayor que 1. VS IA es subflujo FakeAI16 bajo `ELFT_Play=2`; esa comparación no se ejecuta. Tampoco aparece comunidad/nivel en el cuerpo de click `0x1414ebb60`.
2. **El primer hueco concreto de la cadena posterior al perfil es de inicialización, no un nuevo campo de servidor.** `UOPLobbyMainBottomBarWidget::NativeConstruct (0x141a1c220)` suscribe party/matchmaking/región, pero no reevalúa el estado actual de party después de suscribirse. Un `party_info` recibido antes de construir la barra no se reproduce.
3. Esa omisión importa porque, con `party_guid=-1`, `CanShowPlayButton` retorna antes de escribir `ButtonState`/disabled/`button+0x301`, y `UpdateDisableStatus` tampoco escribe cuando no hay party. El evento `OnPartyClientDataEventFired (0x141a25e20)` es el único camino localizado que sincroniza conjuntamente esos estados para la sesión sin party.
4. **No queda medido el último escritor visual en la sesión del usuario.** `Bind_BTN_Start` nace con `DefaultButtonState=EBS_Normal`, pero existen escritores posteriores reales: `SetDisabled_LobbyPlayButton`, `SetSwitchEnableState(false)` y `OnResetButtonState`. Sin runtime no se afirma cuál dejó el estado observado ni si el click llega a `0x1414ebb60`.
5. **Candidato cliente mínimo:** reutilizar el evento nativo de party al terminar `NativeConstruct`, en el callsite `0x141a1cb41`, en lugar de añadir otro push de servidor o forzar enabled/click. La forma concreta se describe abajo. No hay contrato nuevo de servidor ni bytes preparados.

## Captura y hechos de entrada

Fuente: `captures/front/1798447260159-2-127.0.0.1_55560-packets.jsonl`, SHA-256 `ab32883d24db5676c0cd4eddff8b6dab8e1a19f55c0ba3c242c9739858374b4d`.

- Línea8: lobby Agolith tipos3 y5, ambos `use:true`, `lock:false`.
- Línea9: `party_info=[]`, `party_guid=-1`, `party_region=Local`.
- Línea10: `my_profile` con GUID real, `Player3`, `region=Local`; no contiene `community_level`.
- No aparece `user_region_setting_request` en la captura.
- Línea18: create Custom usa `region:"Local"`. Esto demuestra por protocolo que el setter de región deseada ya recibió `Local`.
- No hay `mm_request`.
- La observación visual comunicada es texto `Local`, `LV0 Player3` y botón Jugar desactivado.

Consecuencias:

- No se reabre región: el antiguo guard de longitud en `0x1414fb5c0` tiene ahora un valor válido si el click llega a ese punto.
- No se reabre party: el centinela `-1` y el array vacío ya están presentes.
- No se propone añadir `community_level` al perfil: LV0 explica la presentación, pero no el guard VS IA recuperado.
- No se reabre Custom AddBot.

## 1. `CanShowPlayButton`: guards exactos y comunidad

Cuerpo existente: `analysis-match-start/agent-vs-ai-button/decompiled-native/141a06350.c`.

### Flujo principal

`0x141a06350` lee `LobbyMainFlow+0x301`:

- Para `Play=2`, aplica el valor solicitado y penalty `MasterServerClientData+0x268 < 1`: líneas23-46.
- Para `CustomMatch=11`, aplica además `1 < *(int *)(UserProfileClientData+0x88)`: líneas47-50.
- Para flujos no permitidos pone el resultado a cero: líneas51-54.

El enum instalado identifica:

```text
1 Home
2 Play
11 CustomMatch
12 TrainingFlow
13 TutorialFlow
14 Play_SubFlow_Normal
15 Play_SubFlow_Ranked
16 Play_SubFlow_Fake_AI_2
```

Por tanto, la comparación de nivel no gobierna FakeAI16. La rama Ranked15 del dúo tampoco se evalúa sin party real.

La tabla de reflexión `reflection-pointers.tsv:92-97` confirma `InCommunityLevel` en `own+0x80`. Es el campo que el perfil mínimo deja en cero y que alimenta la presentación LV0; no es penalty ni `PartyInfo`.

### Retorno sin party

Después de calcular enabled, `CanShowPlayButton`:

```c
func_0x0001415b0450(Bind_BTN_Start,0);
if (PartyInfo+0x28 == -1)
    return enabled;
```

Evidencia: `141a06350.c:57-61`.

El leaf `0x1415b0450` sólo escribe `button+0x820=0`: `can-show-helper-disassembly.tsv:2-3`. No actualiza `ButtonState`, `button+0x261`, `button+0x301` ni `button+0x7df`.

Las escrituras `SetButtonState(0/3)`, evento disabled y `button+0x301=readiness` están después, en la rama de party real/master: `141a06350.c:63-109`. El retorno temprano sin party no las ejecuta.

## 2. UMG: visibilidad, enabled y deshabilitación

### `UpdateDisableStatus`

El bytecode completo `update-disable-instructions.tsv` demuestra:

```text
HasParty = PartyClientData.HasParty()
if HasParty && GetNextLobbyFlowType() == Home(1):
    Bind_BTN_CancelReady.SetButtonState(3)
    Bind_BTN_Start.SetButtonState(3)
    OnButtonStateDisabled_BPNE(true)
```

Con `party_guid=-1`, `HasParty=false`; este evento no restaura ni cambia enabled.

### `Show_LobbyPlayButton_BP`

En `ubergraph-instructions.tsv:292-307`:

1. si `InIsShow`, llama `UpdateDisableStatus`;
2. llama `SetSwitchEnableState(InIsEnabled,false)`;
3. si `bIsEnabledState`, repite con hitable=true.

No consulta comunidad ni nivel.

`SetSwitchEnableState` (`:381-400`) selecciona visibilidad byte3/0 según `is_enabled_state`. El valor3 corresponde a una visibilidad no interactiva en este widget; el segundo parámetro regula otros controles de la barra. Este es un mecanismo distinto de `ButtonState`.

### `SetDisabled_LobbyPlayButton`

El leaf `0x141a2fae0` (`guard-stub-bytes.tsv:2`) escribe el booleano en `Bind_BTN_Start+0x7df` y salta a `0x141b04180`.

`NativeConstruct` sólo registra este callback en `decompiled-lifecycle/141a1c220.c:398-405`; no lo ejecuta directamente. No hay lectura de comunidad en el setter.

### Valor inicial de `Bind_BTN_Start`

Se inspeccionó el objeto real export zero-based284 del asset, serial offset200240/tamaño276. `bind-btn-start-properties.tsv:2` contiene:

```text
DefaultButtonState = EButtonState::EBS_Normal
```

El consumo fue272 bytes más cuatro bytes finales cero: `bind-btn-start-metadata.tsv`.

Por tanto, el aspecto deshabilitado no debe atribuirse sin más al default del botón. Debe medirse qué escritura posterior o visibilidad no interactiva quedó activa.

## 3. `OnResetButtonState`: escritor adicional localizado

La cadena reflejada recuperada es:

```text
getter 0x141b80870
exec   0x141b837a0
cuerpo 0x141a26890
```

`0x141a26890` es un leaf sin `.pdata`. Su desensamblado lineal `reset-body-disassembly.tsv:2-30` valida el objeto recibido y termina:

```text
JMP 0x1415afd70(objeto,0)
```

`0x1415afd70` escribe `objeto+0x261` y emite los eventos asociados: `decompiled-button-enabled/1415afd70.c:14-27`.

Éste es un escritor disabled real y debe incluirse en la traza runtime. La evidencia estática no demuestra que se disparara en la sesión ni que sea el último escritor; no se propone eliminarlo porque también puede pertenecer a transiciones legítimas.

## 4. Inicialización: party/perfil antes de la barra

### Suscripciones de `NativeConstruct`

`0x141a1c220` realiza, en orden:

1. Inicializa contenido y registra `OnResetButtonState`: líneas180-289.
2. Suscribe `OnDesiredMatchMakingRegionUpdated`: líneas290-319.
3. Suscribe `OnMatchMakingClientDataUpdated`: líneas320-348.
4. Suscribe `OnPartyClientDataEventFired`: líneas349-379.
5. Actualiza el texto de región con `0x141a3ee50`: línea381.
6. Registra los callbacks UMG de Show/SetDisabled y otros: líneas382-417.
7. Llama `0x141a3e830` en el callsite máquina `0x141a1cb41`: línea418 y `construct-refresh-callers.tsv:2`.

No hay llamada a `0x141a25e20`, `0x141a06350` ni `0x141a3b130` después de suscribir party.

El helper final `0x141a3e830` reconstruye miembros de party, nicknames y estados de sus slots: `decompiled-construct-helpers/141a3e830.c:36-174`. No recalcula el botón.

`0x141a1f056` y `0x141a1f1e2` realizan la retirada de suscripciones en destrucción; no añaden un refresco inicial.

### Consecuencia temporal

La captura tiene party y perfil inmediatamente después del lobby. Si `NativeConstruct` ocurre después:

- `PartyInfo` ya contiene `-1`, pero el evento anterior no tiene suscriptor;
- `NativeConstruct` reconstruye party visual, no el estado del botón;
- los refrescos `CanShowPlayButton` sin party no sincronizan todos los campos;
- el estado puede permanecer hasta otro evento de party/matchmaking/navegación.

La captura no contiene timestamps de construcción de widgets. Este orden es un candidato fundamentado y el dato runtime prioritario, no una V confirmada.

## 5. FakeAI16 y navegación

El Ubergraph propio de FakeAI (`fake-ai-ubergraph-instructions.tsv`) sólo ejecuta `Party_Lobby.UpdatePartyMemberInfo()`. No contiene enabled, nivel, número de humanos, bots ni llamada de inicio.

En el evento de navegación de `EntryMenuBottomBar`, FakeAI16:

- pasa las comparaciones contra submenús11/12/14/15;
- cae en el bloque `Show_LobbyPlayButton_BP(true,true)` de `ubergraph-instructions.tsv:1231-1234`.

No hay un caso que excluya específicamente FakeAI16.

El guard `0x1414ee4d0`, investigado durante el descarte, significa “party real y usuario no master”. `0x141a14bb0` lo usa para actualizar cancel-ready de miembros no master; no es un guard de la sesión `party_guid=-1`.

## 6. Botón deshabilitado frente a click fallido

La ausencia de `mm_request` no distingue ambos casos.

### Si está deshabilitado antes del click

`0x141a019e0` exige que el widget de flujo tenga `+0x261!=0` y que el mapa sea admitido antes de llamar `0x1414ebb60`: `decompiled-flow/141a019e0.c:21-57`.

Los estados runtime que separan las rutas son:

- `Bind_BTN_Start+0x260`: `ButtonState`;
- `+0x261`: booleano escrito por `0x1415afd70`;
- `+0x301`: flag de disponibilidad escrito por party/readiness;
- `+0x7df`: flag de `SetDisabled_LobbyPlayButton`;
- visibilidad resultante de `SetSwitchEnableState`.

### Si el click llega a `0x1414ebb60`

El cuerpo propio `decompiled-click-and-state/1414ebb60.c` revisa, en orden:

1. `FUN_1414d5a10`;
2. igualdad de versión/admisión;
3. cooldown;
4. `IsStarting`/estado de cola;
5. waiting de party;
6. searching/starting;
7. constructor `0x1414fb5c0`, que valida mapa y región deseada antes de serializar.

No lee `community_level`. No se usó `CanRequestMatchmaking` del CheatTerminal, cuya pista estaba descartada.

## 7. Candidato cliente mínimo

### Sitio

`NativeConstruct`, callsite `0x141a1cb41`:

```text
actual:     CALL 0x141a3e830
conceptual: OnPartyClientDataEventFired(this, EPCDE_PartyUpdated=0)
```

La sustitución conceptual es especialmente pequeña porque `0x141a25e20` ya termina llamando `0x141a3e830` en `0x141a25f7a`. Por tanto conserva el refresco final de party y añade la evaluación del estado actual.

No se propone un layout de bytes: invocar `0x141a25e20` requiere el argumento evento0 y debe prepararse, si se decide, en una tarea de parche separada con ABI/cave/referencias validadas.

### Por qué preserva guards

- Reutiliza el mismo evento que se ejecutaría si party llegara después de construir.
- En party real conserva master/no-master, readiness, waiting y Ranked.
- La ruta Show posterior conserva búsqueda/inicio, penalty y flujo.
- No fabrica miembros ni cambia `party_guid`.
- No llama `0x141a019e0`, `0x1414ebb60` ni `0x1414fb5c0`.
- No fuerza click, `mm_request`, matchmaking, travel ni bots.

### Condición de aceptación

Antes de instalar nada debe confirmarse que el evento de party precede a `NativeConstruct` y que no hay un escritor disabled posterior al candidato. Si `OnResetButtonState` o `SetDisabled` se ejecuta después, el candidato no explica por sí solo el estado final y no debe forzarse enabled para compensarlo.

No hay contrato de servidor nuevo: repetir party, añadir nivel o reabrir región no ataca el hueco recuperado.

## 8. Datos runtime mínimos pendientes

En una sesión con botón apagado, registrar en orden:

1. Entrada a `0x141a1c220` (`NativeConstruct`) y a `0x141a25e20` (party), con sus timestamps.
2. Entrada a `0x141a26890` (`OnResetButtonState`) y `0x141a2fae0` (`SetDisabled`).
3. Últimos argumentos de `0x141a3b130`/`Show_LobbyPlayButton` y del evento UMG `SetSwitchEnableState`.
4. `PartyInfo+0x28`, `MainLobbyFlow+0x301`, `LobbyBrowser+0x4a/+0x4b`, penalty+0x268 y queue searching/starting.
5. Los cuatro bytes/campos de `Bind_BTN_Start` enumerados y su visibilidad.
6. En un click manual, breakpoints `0x141a019e0` y `0x1414ebb60`.

Con esos datos se distingue:

- evento party perdido por construcción;
- `CanShowPlayButton=false` por flujo/penalty;
- escritura disabled posterior;
- click que sí entra y falla en un guard posterior.

## 9. Validación ejecutada

### Ghidra y assets

Pasadas con `-noanalysis -readOnly`:

- `OverprimeParallel` para click/state, callers de flujo, referencias iniciales y propiedades del botón.
- `OverprimeScan` para comunidad, tablas de reflexión, ciclo de vida, reset y helpers; la investigación de slots ya verificó este proyecto sobre el mismo PE original SHA-256 `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4`.

Todos los `summary.tsv` de funciones PE dirigidas usados terminan `ok`. Los leafs `0x141a26890`, `0x1415b0450` y `0x141a2fae0` se resolvieron con bytes/desensamblado lineal.

Incidencias:

- Las dos primeras llamadas no iniciaron porque el directorio del log todavía no existía; se creó y se repitieron correctamente.
- Una referencia posterior encontró `OverprimeParallel` bloqueado por otro trabajo (`LockException`). No se tocó el lock ni el proceso; se continuó en `OverprimeScan`.
- `0x141a26890`, `0x1415b0450` no tenían entrada `.pdata`; sus summaries dirigidos vacíos no se usaron como evidencia de C.

Assets originales ya extraídos, verificados de nuevo:

- `EntryMenuBottomBar.uasset`: `2612cd865e09faa11d8904e834caa4e578dd40e3f1c7fcb4febf8d6f9ad776a9`.
- `EntryMenuBottomBar.uexp`: `f14294bea9824a6a6f9a67fa88fd4f2dcaa633efcf548ec4523a3a9c44c3e0e4`.

### Sonda std offline

Se creó temporalmente `server/target/agent-vsa-post-profile/probe.rs`, usando el `server/src/json.rs` real. Compiló con un warning `dead_code` de `as_bool` en ese parser compartido y ejecutó correctamente.

Salida:

```text
PASS capture: maps3/5, party=-1, minimal Player3/Local, create Local, no region request or mm_request
PASS levels: Play=2/FakeAI16 is community-level independent; only Custom=11 checks level>1; penalty preserved
PASS party controls: readiness and searching/starting still produce ButtonState=3
PASS lifecycle model: NativeConstruct subscribes without replay; candidate replays current PartyUpdated once (runtime order unmeasured)
PASS UMG model: no-party UpdateDisableStatus writes nothing; FakeAI16 reaches Show_LobbyPlayButton(true,true)
ALL POST-PROFILE STATIC GUARD PROBES PASSED; no runtime enabled/click claim
```

El modelo no ejecuta código nativo ni prueba el estado visual.

## 10. Archivos y hashes

Artefactos principales bajo `analysis-match-start/agent-vs-ai-button/post-profile-gate/`:

- `INFORME.md`, `evidence-map.tsv`.
- `bind-btn-start-{metadata,properties}.tsv`.
- `decompiled-click-and-state/`, `decompiled-flow-callers/`, `decompiled-lifecycle/`.
- `decompiled-reset/`, `decompiled-reset-body/`, `reset-body-disassembly.tsv`.
- `decompiled-button-enabled/`, `decompiled-community/`, `decompiled-construct-helpers/`.
- `bottombar-{method-refs,strings,function-table}.tsv`, `reflection-pointers.tsv`.
- `community-and-browser-refs.tsv`, `lifecycle-references.tsv`, `construct-refresh-callers.tsv`.
- `can-show-helper-disassembly.tsv` y los `ghidra-*.log` asociados.

Contexto verificado:

- Captura nueva: `ab32883d24db5676c0cd4eddff8b6dab8e1a19f55c0ba3c242c9739858374b4d`.
- Cliente activo, sólo contexto: `4dca7d970a8cdf446784beec2e6a8bc7e0722833310d460e45c267df1044bc27`.
- Servidor debug desplegado, sólo contexto: `bc4aa069995d4b602471e1f340767e56603d43f0d00dab7fe02fab15a0055f20`.

## 11. Limpieza y handoff

Se eliminó completo `server/target/agent-vsa-post-profile/`, incluidos fuente, EXE/PDB y estados temporales. `test ! -e` terminó correctamente. No quedan procesos propios ni sondas activas.

Handoff:

1. Realizar la medición runtime mínima antes de preparar parche.
2. Si confirma party anterior a `NativeConstruct` y ausencia de escritor posterior, evaluar el candidato `0x141a1cb41` en una tarea cliente separada.
3. Mantener intactos readiness/waiting/search y no forzar click/mm_request.
4. Validar visualmente enabled y, en un click manual posterior, observar `mm_request`; separar ese resultado de matched/travel/partida.
5. No añadir `community_level` como reparación VS IA: sólo cambiaría presentación y el guard Custom=11, no el flujo Play=2/FakeAI16.
