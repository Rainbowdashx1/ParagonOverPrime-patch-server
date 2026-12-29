# Admisión de Jugar: penalización y perfil

## Objetivo y alcance

Investigar si el `profile_userrecord` sin respuesta observado en la sesión real puede explicar el botón VS IA desactivado o el aviso de Custom deshabilitada. No se editaron código activo, plantillas, estado, binarios ni cliente; no se ejecutó Paragon/UI ni se reiniciaron servicios.

Archivos de investigación creados únicamente en este directorio:

- `decompiled/1414e04a0.c`: getter del componente que contiene la región de matchmaking.
- `decompiled/1414dbbd0.c`: lectura de la cadena de región en offsets `+0xf8/+0x100`.
- `decompiled/1414ee5a0.c`: guard de party/miembro, sin lectura de perfil estadístico.
- `14153d070-disassembly.tsv`: thunk del getter del objeto de cliente usado por el guard de Jugar.
- `penalty-string-references.tsv`: referencias Ghidra a `mm_client_penalty`, `restriction_time` y campos `penalty_info`.

## Evidencia y resultado

La captura real `captures/front/1798435621850-1-127.0.0.1_53959-packets.jsonl` contiene `profile_userrecord(pid=18329418)` sin respuesta. Esto es un pendiente de protocolo real, pero no demuestra una relación con el botón.

El guard `0x141a06350`, ya exportado en `analysis-match-start/agent-vs-ai-button/decompiled-native/141a06350.c`, comprueba:

```text
enabled = requested_enabled && *(int *)(FUN_14153d070(...) + 0x268) < 1
```

El thunk `0x14153d070` es exactamente `E9 0B 00 00 00`, salto a `0x14153d080`. Ese getter devuelve el objeto en `lVar2+0x230`, según `analysis-lobby-data/agent-onboarding-skip/decompiled-helpers/14153d080.c`.

Las referencias dirigidas demuestran que `penalty_info`, `penalty_second` y `penalty_level` se leen dentro del parser general `0x14155fd20`:

- `penalty_info`: refs `0x141562c51`, `0x141562ce9`.
- `penalty_second`: refs `0x141562dae`, `0x141562e47`.
- `penalty_level`: refs `0x141562edc`, `0x141562f75`.

En `analysis-scan/decompiled-lobby-full/14155fd20.c:2978-2997`, la rama de `penalty_info` escribe `penalty_level` en el objeto `+0x268`, `penalty_group_id` en `+0x26c` y `penalty_second` en `+0x270`. El campo relevante del botón es por tanto **`penalty_level`**, no el tiempo ni una estadística de `profile_userrecord`.

`profile_userrecord` tiene un constructor distinto (`0x141555e10`) y su parser utiliza `profile_game_info`, `profile_heroes_record`, `target_id` y `mode`, documentados en `analysis-lobby-data/agent-profile-responses/INFORME.md`. La rama de `penalty_info` no consulta esos campos. La respuesta vacía de perfil no debe instalarse como supuesta corrección del botón.

La región de matchmaking se obtiene mediante `0x1414e04a0` (componente en `lVar2+0x248`) y `0x1414dbbd0` (cadena en `+0xf8`, longitud en `+0x100`). Esta es una ruta distinta de `penalty_info` y debe cerrarse en la investigación específica de región.

## Segunda pasada: click, plataforma y correlación visual

Se añadió `real-session-gates.tsv` con la comparación de capturas e imágenes. Una captura visual muestra el botón bloqueado con `Local`; otra lo muestra con `Region Area`. Por tanto, la cadena vacía no explica por sí sola el fallo del botón.

El handler de inicio `0x141a019e0` busca una entrada de mapa válida y llama `0x1414ebb60`. En `analysis-match-start/agent-bots/decompiled-ui-gates/1414ebb60.c:48-50`, la primera condición es `FUN_1414d5a10`; si es falsa, sale sin `mm_request`. Después comprueba versión, restricción temporal, estados de cola `+0x28/+0x29/+0x2a` y waiting de party antes de serializar.

`decompiled-admission/1414d5a10.c` está completo (`ok`). Obtiene una interfaz asociada al contexto de mundo y llama su método virtual `+0x28`; si no existe o devuelve falso, abre `SYS.Login_RestartPlatformRequired` / `SYS.Login_FailedOnPlatform` y retorna cero. Los literales están confirmados en `analysis-quick/game-strings.tsv:7478-7479`. Es una comprobación de plataforma, pero su única referencia de llamada recuperada es `0x1414ebb90`, dentro del handler del click. No se ha demostrado que el botón deshabilitado llegue a ejecutarla, así que queda como guard posterior, no como causa inicial.

Se revisaron las tablas de `CanPlayGame` y `CanPlayMatchMaking` de PartyClientData. `party-function-memory.tsv` y `party-getter-references.tsv` muestran que `0x141ba0d30` y `0x141ba0d60` son getters de reflexión; sus cuerpos en `decompiled-party-getters/` sólo inicializan y devuelven objetos UFunction. No se recuperó por esta vía un cuerpo ejecutable del permiso ni una relación nueva con el botón. No se propone parchear estos getters.

El parser de party sí escribe directamente `party_guid` en `PartyInfo+0x28` (`decompiled-party/14150d5d0.c:399-411`), por lo que el push actual tiene el destino nativo correcto. La posibilidad de que su evento llegue antes de crear/suscribir el widget es una hipótesis temporal pendiente, no un resultado demostrado.

## Límites y handoff

- El constructor `0x14151f830` inicializa `param_1[0x4d]=0` (`decompiled-penalty-writers/14151f830.c:87-92`): son ocho bytes en cero desde `+0x268`, por lo que `penalty_level(+0x268)=0` y `penalty_group_id(+0x26c)=0`; también pone `+0x270=0`. La clase registrada como `UOP_UserProfileClientData` en `0x141c074a0` declara tamaño `0x580`, coherente con este constructor que inicializa hasta `+0x568`; su vtable `0x144b813d8` apunta al subsistema `0x141524830`. La penalización nace habilitada y no explica el botón bloqueado.
- No añadir `penalty_info` ni respuestas de perfil como corrección de este guard. El constructor demuestra que el lobby actual no deja ese contador positivo por omisión.
- El aviso Custom se investiga por separado en `analysis-match-start/agent-custom-disabled-gate/`.
- El estado runtime de región vacía se investiga en `analysis-match-start/agent-vs-ai-button/empty-region-gate/`.

## Validación y limpieza

La primera pasada usó `DecompileAtAddresses`, `ScanAddressReferences` y `DisassembleExactRange`. La segunda añadió `DecompilePeFunctionsAt` para `0x1414d5a10` y los getters de reflexión, `DecodeStringsAt`, `ReadPointersAt` y nuevas referencias dirigidas. Una sonda Ghidra temporal de escrituras dword acotó los tres writers de perfil; sus falsos positivos/duplicados y su fuente Java se eliminaron tras exportar las funciones concretas `0x14151f7b0`, `0x14151f830` y `0x141528480`. Los resultados usados están exportados bajo este directorio.

`cargo fmt --all -- --check` y `cargo test --offline --target-dir target/agent-play-gates-baseline` terminaron correctamente sobre la fuente viva; el crate no contiene tests unitarios. El target temporal se eliminó al terminar. No se crearon sondas Rust ni procesos temporales pendientes. Sin hashes de binarios nuevos porque no se produjo ninguno de despliegue.

Clasificación: **Investigación**. No hay corrección desplegada ni validación visual atribuible a esta tarea.
