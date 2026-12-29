# Contrato `request_userprofile` / `my_profile`

## Resultado

**Etiqueta: Investigación.** El contrato estático queda cerrado para el request del propio GUID observado en la captura. La sonda std valida la forma JSON offline; la integración, la prueba por socket real y el resultado visual de sala quedan pendientes.

Para el caso capturado, la respuesta mínima recomendada que cubre correlación, caché/delegado, identidad propia y propagación de región es:

```json
{
  "Protocol": "request_userprofile",
  "ack": 1085793664,
  "user_profile": {
    "account_id": "E8DFB0A34B4447428B6D8FF59B4F9147",
    "nickname": "Player2"
  },
  "my_profile": {
    "account_id": "E8DFB0A34B4447428B6D8FF59B4F9147",
    "nickname": "Player2",
    "region": "Local"
  }
}
```

Está guardada en `response-local-example.json`. En una implementación, `ack` debe copiar dinámicamente el `pid` de cada request; `account_id`, el `user_id` solicitado; y los datos `Player2`/`Local`, la identidad y región efectivas de esa sesión. Los números y textos anteriores forman únicamente el ejemplo histórico.

Las tres piezas tienen funciones distintas:

1. `ack` alcanza el callback registrado y permite ejecutar el delegado UI.
2. `user_profile` llena la caché que ese delegado consulta, asocia la entrada mediante `account_id` y retira el `user_id` del conjunto de solicitudes pendientes.
3. `my_profile` actualiza el perfil propio y lleva `region` a `SetDesiredMatchMakingRegion`.

`Protocol:request_userprofile` es una elección local compatible: el receptor correlacionado selecciona por `ack` y el callback no compara `Protocol`. No hay una respuesta original capturada que confirme el nombre de protocolo usado por el servidor desaparecido.

## Objetivo y alcance

Cerrar el sobre S2C y las ramas de perfil necesarias para el request observado después de crear una sala Custom, con identidad local y región `Local`, sin reabrir los frentes ya desplegados de región vacía→Local o mapas Custom.

El trabajo se limita a `analysis-lobby-data/agent-request-userprofile/`, lecturas de evidencia existente y la sonda temporal ya eliminada `server/target/agent-request-userprofile/`. No contiene integración en Rust, plantillas ni despliegue.

## Captura y orden observado

Fuente: `captures/front/1798439460895-1-127.0.0.1_54389-packets.jsonl`, SHA-256 `446a560c818295fc44d0bd11174f380112921c61b8d7206a6767736eaabc114b`.

- Líneas 23-24: `custom_ls_create` y ACK `result:0` con `gameWaitRoom`. El host y `Team1List[0]` contienen GUID `E8DFB0A34B4447428B6D8FF59B4F9147`, `Nickname:"Player2"`, `IdpNickname:"Player2"` y `ProfileImg:""`; la sala tiene `Region:"Local"`.
- Línea 26: request exacto guardado en `request-observed.json`:

```json
{"Protocol":"request_userprofile","user_id":"E8DFB0A34B4447428B6D8FF59B4F9147","pid":1085793664}
```

- No hay un `out` de perfil posterior en la captura.
- Línea 27: el siguiente request es `custom_ls_leave`.

El orden demostrado es `gameWaitRoom` → `request_userprofile` → `custom_ls_leave`. La relación causal entre la ausencia de respuesta y la salida sigue siendo una hipótesis de correlación. La respuesta debe generarse al recibir `request_userprofile`, conservando el ACK satisfactorio de `custom_ls_create` que ya ocurrió; no hay evidencia para adelantar el perfil al resultado de create.

## Cadena C2S y correlación S2C

### Constructor

`FUN_141556370` (`0x141556370`) recibe maestro, `user_id` y delegado:

- Comprueba el conjunto en `master+0x288` e inserta el `user_id` si aún no existía: `decompiled-constructor/141556370.c:39-64`.
- Crea el protocolo desde `0x144b82210`, decodificado como `request_userprofile`, y escribe solamente `user_id` como cadena: `:65-81` y `decoded-profile-fields.tsv:44-45`.
- Registra `FUN_141526db0` y llama `FUN_141a716b0`: `:82-114`. Ese envío añade `pid` y correlación. Esta ruta no tiene una copia fire-and-forget separada.

### Callback y ACK

`FUN_141526db0` ejecuta primero `FUN_14155fd20(master,response_json)` y después invoca el delegado capturado si está presente: `decompiled-callback/141526db0.c:11-22`.

`FUN_141a61cf0` lee `ack` como número, busca esa entrada en la tabla de callbacks y la ejecuta: `analysis-lobby-data/agent-region/decompiled/141a61cf0.c:104-118,173-224`. Si falta `ack`, entra al dispatcher general en `:205-207`. El literal `ack` está confirmado en `decoded-profile-fields.tsv:50-51`.

Por ello:

- `ack` debe ser un número entero igual al `pid` recibido.
- Un sobre sin `ack` puede seguir la ruta general, pero no completa este callback/delegado.
- `pid`, `result`, `error_code` y `s_result` no forman parte de esta respuesta: ninguno es leído por el callback de perfil ni por las dos ramas necesarias.

## Por qué hacen falta las dos ramas en este contrato

### `user_profile`: caché, limpieza de pendiente y delegado

En `FUN_14155fd20`, la presencia del objeto `user_profile` (`0x144b7be10`) entra en `analysis-scan/decompiled-lobby-full/14155fd20.c:3772-4007`:

1. Construye el perfil temporal con `0x14151fe40` y lo parsea con `0x14154d300`.
2. Usa el `account_id` parseado como clave de `UserProfiles_By_AccountID`: `:3823-3847`.
3. Copia ese `account_id` al valor común de notificación: `:3994-3999`.
4. Llama `FUN_14105f9b0(master+0x288,account_id)`: `:4001`.

`FUN_14105f9b0` recorre el array, compara cadenas y lo compacta eliminando las coincidencias: `decompiled-getters/14105f9b0.c:21-92`. Es la salida del mismo conjunto de deduplicación que usa el constructor.

Después de las ramas, si alguna actualizó perfil, `FUN_141526240(master+0x1c8,account_id)` emite la notificación interna común: `analysis-scan/decompiled-lobby-full/14155fd20.c:5823-5827` y `decompiled-getters/141526240.c:13-31`. El nombre Blueprint exacto del evento no se ha fijado.

El delegado de `0x1419b7d00` es el leaf `0x14198ad50`. Su primera instrucción es `JMP 0x1419898c0`: `delegate-disassembly.tsv:2`. El destino:

- copia el GUID guardado en el widget;
- llama exclusivamente `FUN_14153cfe0` para consultar la caché;
- pasa el resultado a `FUN_1419bbc10`.

Evidencia: `decompiled-delegate-target/1419898c0.c:17-39`. `FUN_1419bbc10` termina inmediatamente si el perfil es nulo: `decompiled-profile-widget/1419bbc10.c:99-105`.

Consecuencias:

- `my_profile` por sí solo actualiza el perfil propio, pero este delegado sigue consultando una caché vacía.
- `my_profile` por sí solo tampoco ejecuta la retirada de `master+0x288` propia de la rama `user_profile`; una solicitud posterior del mismo ID puede quedar deduplicada.
- `account_id` debe coincidir exactamente con el `user_id` solicitado. Una clave vacía u otro GUID no satisface la búsqueda de `FUN_14153cfe0`.

### `my_profile`: perfil propio y región

La presencia de `my_profile` (`0x144b81f88`) entra en `analysis-scan/decompiled-lobby-full/14155fd20.c:4501-5138`. El parser crea otro perfil temporal, ejecuta la lógica de estado propio y llama `FUN_14155ee30` en `:4981-4984`.

`FUN_14155ee30` copia:

- `account_id` a `own+0x30`;
- `nickname` a `own+0x48`;
- `region` a `own+0xf0`;
- timestamp a `own+0x158`.

Evidencia: `decompiled-profile-core/14155ee30.c:57-79`.

Después, `0x141566373-0x1415663b0` copia `own+0xf0` y llama `FUN_141500b00`, identificado como `SetDesiredMatchMakingRegion`: `analysis-scan/decompiled-lobby-full/14155fd20.c:5001-5011`. `region` es opcional para entrar al parser, pero omitirla deja la cadena vacía y no propaga `Local`.

### Matriz de cierre estático

| Contenido con `ack` | Callback | Caché/delegado | Sale de pendientes `+0x288` | Región propia |
|---|---|---|---|---|
| Sólo sobre | Sí | Perfil nulo | No | No |
| Sólo `my_profile` | Sí | Perfil nulo | No | Sí |
| Sólo `user_profile` | Sí | Sí | Sí | No |
| Ambas ramas | Sí | Sí | Sí | Sí |

El vector recomendado combina ambas para cerrar todas las columnas. Un objeto vacío sería suficiente para presencia sintáctica, pero no para esta cadena funcional.

## Identidad y consumidores de sala

`FUN_1419b7d00` compara el GUID del widget con `own+0x30`; si no coincide, consulta caché y solicita perfil cuando falta o está obsoleto: `decompiled-callers/1419b7d00.c:93-140`. Con perfil disponible, escribe el texto UI desde `profile+0x48`, es decir, `nickname`: `:142-145`.

`FUN_1419bfbc0` repite la selección propia/caché y puede solicitar sin delegado: `decompiled-callers/1419bfbc0.c:45-89`. `FUN_14153cfe0` busca por la cadena `user_id` en `master+0x30`: `decompiled-cache/14153cfe0.c:15-35`. `FUN_14153fad0` marca el perfil obsoleto después de 300 segundos: `decompiled-cache/14153fad0.c:11-12`.

Para la captura self, `account_id=E8DFB0A34B4447428B6D8FF59B4F9147` y `nickname=Player2` están respaldados por `gameWaitRoom`. El apodo es un dato de presentación: el parser admite su omisión, pero el resultado sería una cadena vacía en los consumidores descritos.

## Campos y omisiones

`FUN_14154d300` reconoce los campos siguientes. La columna de omisión describe el estado nativo resultante, no estadísticas originales recuperadas de la cuenta.

| Campo | Tipo JSON / lectura | Efecto de omitir |
|---|---|---|
| `index` | número → entero | `0` |
| `account_id` | cadena | `""`; impide la asociación funcional |
| `banned` | booleano | `false` |
| `nickname` | cadena | `""`; presentación vacía |
| `mmr` | número → entero, por presencia | conserva `-1` del constructor |
| `lastLogin_Date` | cadena | `""` |
| `lastLogin_Time` | cadena | `""` |
| `community_level` | número → entero | `0` |
| `community_exp` | número → entero | `0` |
| `community_exp_ratio` | número → flotante | conserva `0.5` del constructor |
| `profile_img` | cadena | `""` |
| `recommend` | número → entero | `0` |
| `community_point` | número → entero | `0` |
| `diamond_point` | número → entero | `0` |
| `diamond_free_point` | número → entero, por presencia | conserva `0` |
| `gold_point` | número → entero | `0` |
| `recent_match` | cadena, por presencia | conserva `""` |
| `community_items` | cadena | `""` |
| `applied_community_items` | cadena | `""` |
| `avatar_id` | número → entero, por presencia | conserva `0` |
| `region` | cadena, por presencia | conserva `""`; no propaga `Local` |

Fuentes: `decompiled-profile-core/14154d300.c`, `decompiled-profile-core/14151fe40.c` y `decoded-profile-fields.tsv:2-43`.

Los defaults generales están cerrados:

- Clave ausente: `FUN_141d9ca10` crea un valor JSON nulo/default: `decompiled-getter-defaults/141d9ca10.c:16-50`.
- Número: `FUN_141d9cd80` inicializa el resultado a cero: `decompiled-getter-defaults/141d9cd80.c:14-30`.
- Booleano: `FUN_141d9cd00` inicializa a falso: `decompiled-getter-defaults/141d9cd00.c:14-30`.
- Cadena: `FUN_141d9cf90` inicializa la salida vacía: `decompiled-getter-defaults/141d9cf90.c:14-32`.
- Ratio: `FUN_141d9df50` sólo cambia la salida si la lectura tiene éxito: `decompiled-getters/141d9df50.c:15-24`; el constructor fija `0.5` en `decompiled-profile-core/14151fe40.c:48`.

El vector omite estos campos para evitar fabricar progresión, monedas, historial, MMR o avatar. Sus defaults pueden producir presentación vacía o cero y `community_exp_ratio=0.5`; no se ha demostrado que coincidan con una cuenta original. En particular, `user_profile.region` queda vacío en este mínimo: la propagación de `Local` estudiada se realiza por `my_profile.region`.

## Evidencia del asset instalado

Se extrajo únicamente `Overprime/Content/UI/Lobby/Flow/Profile/Profile_Popup` del pak instalado, offsets codificados `3970828` y `3970856` registrados en `analysis-lobby-data/agent-hero-selection/directory-maps-all.tsv:122164-122165`.

`RosterPakExtract` validó `index_sha1_match=true` y `directory_sha1_match=true`: `extract-Profile_Popup.tsv:1-9`.

- `Profile_Popup.uasset`: 29.923 bytes, SHA-256 `696752d068eda5c5d23ae02c17b83876a5685e7d50a1c09bf479825b68f44bce`.
- `Profile_Popup.uexp`: 42.912 bytes, SHA-256 `332b106648408a7c9a355b61c48952fb3b6acdb7243640334f10eb3db4d35d06`.

`RosterAssetInspect` produjo 444 nombres, 116 imports y 113 exports: `profile-popup-metadata/metadata.tsv`. El paquete importa `OPProfilePopupWidget` y contiene `Bind_Text_UserName`, `Profile_Portrait_C`, `ProfileSub_Stats_C` y `ProfileSub_MatchHistory_popup_C`: `profile-popup-metadata/names.tsv:16-19,61-64,128-134` e `imports.tsv:14,60-62,75-77,86-88`.

Esto respalda nickname/retrato/estadísticas/historial como presentación. Los campos estadísticos no se añaden al mínimo sin datos originales.

## Validación ejecutada

### Ghidra

Todas las pasadas finales usaron:

```bash
JAVA_HOME='C:\Users\Pablo\Downloads\TestSITEFINITY\tools\jdk-25.0.5.1+2' \
"C:/Users/Pablo/ghidra_12.2_PUBLIC/support/analyzeHeadless.bat" \
"C:/Users/Pablo/overprime-revival/ghidra/parallel-project" OverprimeParallel \
-process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly \
-scriptPath "<scripts>" -postScript "<script y argumentos>"
```

Base original: SHA-256 `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4`. El cliente actual `4dca7d970a8cdf446784beec2e6a8bc7e0722833310d460e45c267df1044bc27` se usó sólo como contexto, no como fuente de offsets.

Los `summary.tsv` de `decompiled-constructor`, `decompiled-callback`, `decompiled-profile-core`, `decompiled-callers`, `decompiled-cache`, `decompiled-getters`, `decompiled-getter-defaults`, `decompiled-delegate-target` y `decompiled-profile-widget` terminan con estado `ok`. Los comandos completos están en los `ghidra-*.log` de este directorio.

Incidencias resueltas:

- `DecompilePeFunctionsAt 14198ad50` informó `No .pdata function contains 14198ad50`; quedó registrado en `ghidra-delegate.log` y el summary correspondiente sólo tiene cabecera.
- `DisassembleExactRange` con seguimiento de flujo superó nueve minutos y se detuvo. `ghidra-getters-and-delegate.log` conserva ese intento. La repetición con `LinearDisassemble`, `followFlow=false`, terminó y produjo el `JMP` en `delegate-disassembly.tsv`.

### Sonda std offline

Se creó temporalmente `server/target/agent-request-userprofile/probe.rs`, con parser y constructor JSON usando únicamente `std`. Se compiló y ejecutó:

```bash
rustc --edition=2021 probe.rs -o probe.exe
./probe.exe request-observed.json response-local-example.json
```

Resultado real:

```text
PASS example + 4 dynamic ACK/identity cases + omitted-field controls + negative ACK control
```

Cubrió `ack=pid` para cuatro valores, otro GUID de prueba, escape de apodo, tipos y claves exactas, ausencia de estadísticas y un control que rechaza ACK incorrecto. Es una validación del modelo offline, no de ejecución nativa.

Limpieza ejecutada:

```bash
rm -rf -- "C:/Users/Pablo/overprime-revival/server/target/agent-request-userprofile"
test ! -e "C:/Users/Pablo/overprime-revival/server/target/agent-request-userprofile"
```

Ambos comandos terminaron correctamente. No quedan tareas Ghidra propias activas; la pasada desbordada fue detenida.

### Hashes directos

`sha256sum` verificó la captura, lobby activo, servidor debug y cliente de contexto, request y respuesta de ejemplo. La tabla completa, incluidos los dos assets, está en `validation-hashes.tsv`.

- Servidor contexto: `dcd71e3d507ae863acaf9a159b5332fb1f196e8e85374c9f10af63bfcd241822`.
- Lobby activo: `71af4cfade841e04050e2e717e2effe980ac3fcea278504924afc53eaba74b86`.
- Request observado: `8054e883d24a43b9bcac9ce8d8b8a623d88c87573cc3d9b52df2d31aa77752a8`.
- Respuesta ejemplo: `2efde7f5377dd0957aec36bfd9335c3130ce1c70e32c0419109253ebde996153`.

La comprobación final con `awk -F '\t'` aceptó las cuatro columnas de todas las filas de `evidence-map.tsv` y `validation-hashes.tsv`, y `test ! -e server/target/agent-request-userprofile` confirmó la limpieza. El intento de `git status --short -- analysis-lobby-data/agent-request-userprofile server/target/agent-request-userprofile` devolvió `fatal: not a git repository`; este directorio de trabajo no dispone de esa comprobación de estado.

## Archivos creados o modificados

Todos son artefactos de investigación bajo `analysis-lobby-data/agent-request-userprofile/`:

- Contrato y trazabilidad: `INFORME.md`, `evidence-map.tsv`, `validation-hashes.tsv`, `request-observed.json`, `response-local-example.json`.
- C2S/callback: `decompiled-constructor/{141556370.c,summary.tsv}`, `decompiled-callback/{141526db0.c,summary.tsv}`, `request-and-profile-refs.tsv` y sus logs `ghidra-constructor.log`, `ghidra-callback.log`, `ghidra-refs.log`.
- Parser/copia: `decompiled-profile-core/{14151fe40.c,14154d300.c,14155ee30.c,summary.tsv}`, `decoded-profile-fields.tsv`, `ghidra-profile-core.log`.
- Callers/caché: `decompiled-callers/{1419b7d00.c,1419bfbc0.c,summary.tsv}`, `decompiled-cache/{14153cfe0.c,14153fad0.c,summary.tsv}`, `ghidra-callers.log`, `ghidra-cache.log`.
- Delegado: `delegate-neighbor-ranges.tsv`, `delegate-disassembly.tsv`, `decompiled-delegate-target/{1419898c0.c,summary.tsv}`, `decompiled-profile-widget/{1419bbc10.c,summary.tsv}`, `decompiled-delegate/summary.tsv` y los logs `ghidra-delegate.log`, `ghidra-delegate-linear.log`, `ghidra-delegate-target.log`, `ghidra-profile-widget.log`.
- Getters y defaults: `decompiled-getters/{141d9d1d0.c,141d9d380.c,141d9d170.c,141d9df50.c,14105f9b0.c,141526240.c,summary.tsv}`, `decompiled-getter-defaults/{141d9ca10.c,141d9cd80.c,141d9cd00.c,141d9cf90.c,summary.tsv}`, `ghidra-getters.log`, `ghidra-getter-defaults.log`.
- Asset: `assets/Profile_Popup.uasset`, `assets/Profile_Popup.uexp`, `extract-Profile_Popup.tsv`, `profile-popup-metadata/{metadata.tsv,names.tsv,imports.tsv,exports.tsv,Default__Profile_Popup_C-properties.tsv}`, `ghidra-profile-popup.log`.
- Intento detenido conservado como evidencia: `ghidra-getters-and-delegate.log`.

La sonda temporal `server/target/agent-request-userprofile/` fue creada y eliminada completa, incluidos fuente, ejecutable y cualquier PDB. No se modificaron fuentes del servidor, `rooms.rs`, `overprime.rs`, plantillas, binarios, documentación compartida ni configuración activa.

## Límites exactos y handoff

1. Falta integrar el handler en la transacción del orquestador. Debe responder una vez al request con `pid`, copiar `ack=pid`, usar el GUID de sesión y el apoyo real de identidad; para self, incluir las dos ramas del ejemplo y la región efectiva `Local` de este flujo.
2. El orden de integración debe conservar primero el `custom_ls_create` ACK con `gameWaitRoom`; el perfil corresponde al request posterior. La prueba de protocolo real debe comprobar que la respuesta sale antes de nuevas acciones de esa conexión.
3. Después del despliegue corresponde capturar request/ACK y repetir la prueba visual del usuario: permanencia en sala, `Player2`, retrato/estado y región deseada `Local`. La captura actual no prueba la causa de `custom_ls_leave`.
4. No hay respuesta original para fijar el nombre original de `Protocol`, estadísticas, catálogo de perfiles ajenos o errores del servidor. El contrato de identidad cerrado es el self GUID capturado.
5. Los defaults omitidos están determinados a nivel parser, pero su resultado visual no está validado. En particular quedan estadísticas en cero/cadenas vacías, `mmr=-1`, ratio `0.5` y `user_profile.region` vacío.
6. Este resultado no valida viaje a partida, bots, game start ni matchmaking. Esos estados pertenecen a otros contratos.
7. No se ejecutó Paragon/UI ni se reiniciaron servicios. La limpieza de sondas y procesos propios está terminada.
