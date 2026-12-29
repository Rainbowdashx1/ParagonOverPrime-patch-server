# AddBot Custom: disponibilidad local de héroes y candidato mínimo

**Etiqueta: Investigación.** Se cerró la ruta del primer guard que impide `custom_ls_slotchangebot`, se revisaron héroe/posición por defecto y se validó un candidato local de dos bytes sobre el cliente vigente. No se generó ni instaló un EXE parcheado.

## 1. Resultado ejecutivo

1. La captura real ya tiene perfil propio, host y región alineados. La creación Custom funciona y no aparece ningún request `custom_ls_slotchangebot`. El fallo investigado está en la ruta local anterior al constructor `0x141450770`.
2. `OnClickAddBot (0x14199fbf0)` sólo envía el request si `0x1419abfe0` devuelve verdadero. Ese guard reconstruye las listas disponibles llamando `0x14145c890` y después elimina los héroes ya usados por el equipo.
3. El inicializador `0x14145c890` no obtiene sus candidatos de `hero_info` ni de una respuesta Custom. Recorre seis IDs nativos y consulta directamente `ProductClientData` mediante `IsHeroDisabledOrBanned`. Si la clave falta o el producto está Disabled/Banned, el ID no entra en ninguna lista.
4. Los 41 héroes de `hero_info` y el parche previo de `HasHero` no cambian este resultado: son rutas distintas de la consulta directa a ProductClientData.
5. **Candidato mínimo elegido: NOP local de dos bytes en `VA 0x14145ca01`, `RVA 0x145ca01`, `raw 0x145c001`, `74 40 -> 90 90`.** Los bytes de toda la ventana del filtro coinciden entre el PE original Ghidra y el cliente vigente `4dca7d97…`.
6. El candidato permite que entren los seis IDs nativos y conserva la eliminación posterior por solapes. También omite el rechazo Product Banned en este callsite. No añade los otros 35 héroes del catálogo ni convierte Countess en candidata.
7. El slot vacío inicializa `bot_hero_id=0` y `bot_position=0`. El click serializa esos campos sin crear un default propio. Por tanto, pasar disponibilidad no demuestra que el siguiente request tenga un héroe válido; debe capturarse antes de considerar otro cambio.

## 2. Alcance de archivos

Entregable persistente:

- `analysis-match-start/agent-custom-addbot-availability/INFORME.md`.

Lecturas principales:

- `captures/front/1798447260159-2-127.0.0.1_55560-packets.jsonl`.
- PE original Ghidra `E:/SteamLibrary/steamapps/common/Overprime/Overprime/Binaries/Win64/ParagonClient-Win64-Shipping.exe.original`.
- `client-patched/ParagonClient-Win64-Shipping.exe`.
- `server/src/unlocked_catalog.rs`, `server/src/rooms.rs`.
- `analysis-match-start/agent-custom-room-slots/INFORME.md`.
- `analysis-lobby-data/agent-hero-list-population/state-map-writers/INFORME.md`.
- `analysis-match-start/agent-bots/matchmaking/bot-roster/decompiled-bot-rpc/1419ad6b0.c`.

Las sondas `std`, sus binarios y los decompilados nuevos se crearon sólo en `server/target/agent-custom-addbot-availability/`; sus hashes y resultados quedan abajo. No se editó producción, `patch_client.rs`, plantillas, cliente activo, assets ni documentación compartida. No se ejecutó Paragon/UI, no se descargó/instaló software y no se reiniciaron servicios.

## 3. Captura real: qué queda descartado como primer fallo

Archivo: `captures/front/1798447260159-2-127.0.0.1_55560-packets.jsonl`.

- Línea 10: `oneway.my_profile` contiene `account_id=E8DFB0A34B4447428B6D8FF59B4F9147`, `nickname=Player3`, `region=Local`.
- Líneas 18–19: `custom_ls_create` usa `pickType:6`, `region:"Local"`; la respuesta tiene `result:0`, `GamePickType:6`, `Region:"Local"`.
- `HostUser.UserLoginID` es exactamente el GUID de `my_profile.account_id`; el mismo registro es host y está en Team1.
- Línea 5: `hero_info` contiene 41 héroes, incluidos los seis candidatos nativos y Countess 1027.
- Toda la sesión: cero mensajes con `Protocol:"custom_ls_slotchangebot"`.
- Hay dos leave con ACK `result:0`; el último roomlist tiene `gameWaitRoomList:[]` y `result:0`.

Por tanto, perfil propio/host/región ya no explican este click sin request. El servidor no recibió una mutación AddBot que pudiera aceptar o rechazar en esta sesión.

## 4. Primer guard y construcción de disponibilidad

### 4.1 Ruta cerrada

```text
OnClickAddBot 0x14199fbf0
  -> 0x1419abfe0
       -> 0x14145c890                    inicializa listas locales
            -> 0x1414edeb0
                 -> 0x141535380          HeroID -> clave ItemOutgame/Product
                 -> 0x14153f0f0          IsHeroDisabledOrBanned
                      -> 0x14153f010     IsDisabled
                      -> 0x14153ee00     IsBanned
       -> elimina héroes presentes en RoomPlayer del equipo actual
       -> false si la lista final está vacía
  -> 0x141450770                         sólo si el guard devuelve true
     custom_ls_slotchangebot
```

`0x14199fbf0` toma directamente los campos del widget y construye el paquete en la rama verdadera. En la falsa muestra `ERR.EC_31_Custom`; no hay una llamada al constructor en esa rama.

### 4.2 Los seis candidatos nativos

`0x14145c890` limpia los arrays `CustomMatchClientData+0x1c8/+0x1d0` (equipo 0) y `+0x1d8/+0x1e0` (equipo 1). Materializa siete enteros, pero calcula `iVar12 = iStack_68 - 1 = 6` y ejecuta seis iteraciones:

| Orden procesado | HeroID | Héroe del catálogo real |
|---:|---:|---|
| 0 | 1009 | Sparrow |
| 1 | 1010 | Sevarog |
| 2 | 1019 | Belica |
| 3 | 1006 | Grux |
| 4 | 1002 | Twinblast |
| 5 | 1005 | Kallari |

El séptimo entero almacenado es `1027` (Countess), pero queda fuera del bucle. Los nombres se contrastaron con `server/src/unlocked_catalog.rs:54-301`; no se introdujo ningún ID nuevo.

Para cada uno de los seis, el código acepta el héroe sólo cuando `0x1414edeb0` devuelve cero. El alta escribe el mismo HeroID en ambos arrays.

### 4.3 Filtro Product y eliminación posterior

El layout y los predicados fueron cerrados en `analysis-lobby-data/agent-hero-list-population/state-map-writers/INFORME.md`:

```text
OP_GameInstance+0x2f8       ProductClientData
ProductClientData+0x28      TMap de estados
entry+0x10                  product_type
entry+0x11                  activation
activation 0                Disabled
activation 1                Activated
activation 2                Banned
clave ausente               IsDisabled=true
```

El constructor `0x141bb3820` deja ese TMap vacío y no inserta Activated. La investigación de escritores no identificó una inserción/actualización ni un contrato de red que active esos estados. `0x14153f0f0` rechaza tanto Disabled como Banned.

Después, `0x1419abfe0` recorre los `RoomPlayer` del equipo actual (`gameWaitRoom+0x170` o `+0x180`, entrada `0x80`, HeroID `entry+0x48`) y elimina esos IDs de la lista disponible correspondiente. Si el count final es menor que uno devuelve false. Así, una disponibilidad inicial de seis puede reducirse legítimamente al ocupar slots.

## 5. Por qué inventario, colección y `HasHero` no resuelven este guard

- `hero_info` escribe `InventoryClientData+0x40`; el parser no escribe `ProductClientData+0x28`.
- La población de colección tiene un callsite distinto en `0x14197f830`. Su NOP previo no cambia el callsite Custom `0x14145ca01`.
- Las rutas examinadas `product_list`, `product_info`, SDK Product List, `banned_heroes` y `lobby_response` tampoco justifican añadir activación a sus JSON.
- Como control adicional, el sitio `HasHero 0x1414ec7a4` tiene `EB 0F` en el cliente vigente frente a `74 0F` en el original. Esto confirma que ese sitio ya está parcheado, pero `0x14145c890 -> 0x1414edeb0` no lo utiliza.

En consecuencia, entregar otra vez 41 héroes por inventario o ampliar posesión no alimenta el filtro directo de AddBot. Tampoco hay base para aceptar `bot_hero_id:0` en el servidor o inventar campos `owned/enabled/activated`.

## 6. Héroe y posición por defecto

### Hechos estáticos

`0x141989ad0`, al procesar un hueco sin `RoomPlayer`, escribe:

```text
widget+0x2d0 = 0    bot_hero_id (int32)
widget+0x2d4 = 0    bot_position (byte)
```

`OnClickAddBot 0x14199fbf0` no elige un héroe ni una posición: una vez superado `0x1419abfe0`, pasa esos campos directamente a `0x141450770`.

`SetBot 0x1419ad6b0` sí contiene fallbacks aleatorios cuando es llamado para representar un bot, pero no son un default demostrado del click sobre un hueco vacío:

- Para `param_4 < 1001`, copia la lista disponible y **después añade `param_4`**. Si recibe cero, el cero también queda entre los candidatos del sorteo; ese fallback no garantiza un HeroID válido.
- Para `param_5 == 0`, genera una posición entre 1 y 5, sustituyendo 3 por 4.
- Guarda el resultado en `widget+0x2d0/+0x2d4` y puede llamar después a `0x14199fbf0` si cambió algún valor.
- El constructor de slots `0x141989ad0` llama `SetBot` en la rama de un `RoomPlayer` existente con `IsBot=true`, no al inicializar el hueco vacío descrito arriba.

### Decisión

No se fuerza Grux ni otro héroe y no se debilita `validated_bot_hero`. Después de un futuro parche de disponibilidad, el siguiente request real debe decidir si hace falta investigar `Slot_Custom_Player.InitBotUI_BP` u otro escritor de defaults.

Si aparece `bot_hero_id:0`, el handler actual `server/src/rooms.rs:1001-1011` lo rechaza correctamente: `0` no pertenece al catálogo. `bot_position:0` sí está dentro del rango admitido `0..=5` (`rooms.rs:1872-1879`). El NOP de disponibilidad, por sí solo, no es prueba de un AddBot completo.

## 7. Candidato mínimo: local, dos bytes

### Bytes y offset comprobados

Desensamblado del PE original:

```asm
0x14145c9e1  E8 CA 14 09 00  CALL 0x1414edeb0
0x14145c9e6  84 C0            TEST AL,AL
0x14145c9e8  0F 94 C3         SETZ BL
...
0x14145c9ff  84 DB            TEST BL,BL
0x14145ca01  74 40            JZ 0x14145ca43
0x14145ca03  48 63 5F 08      MOVSXD RBX,dword ptr [RDI+0x8]
```

Candidato:

```text
Base obligatoria: cliente SHA-256 4dca7d970a8cdf446784beec2e6a8bc7e0722833310d460e45c267df1044bc27
VA              0x14145ca01
RVA             0x145ca01
raw file offset 0x145c001
antes           74 40
después         90 90
```

La traducción se calculó desde las cabeceras PE32+, no desde una correspondencia histórica:

```text
ImageBase             0x140000000
.text VirtualAddress  0x1000
.text PointerToRawData 0x600
RVA = 0x14145ca01 - 0x140000000 = 0x145ca01
raw = 0x600 + (0x145ca01 - 0x1000) = 0x145c001
```

La sonda leyó `0x14145c9e1..0x14145ca06` (38 bytes) en original y cliente actual y exigió igualdad con el desensamblado antes de aceptar el offset. Ambas comprobaciones pasaron. El cliente vigente conserva `.oprev` y `.oplog`; el candidato parte de ese archivo completo y conserva todos sus parches.

### Alcance exacto

- Sustituye sólo el salto que descarta un candidato en este inicializador. La llamada, canonización y predicados siguen ejecutándose; se ignora su resultado para el alta.
- Los seis IDs nativos pueden entrar en ambos equipos aunque ProductClientData carezca de claves Activated.
- La depuración `0x1419abfe0` sigue eliminando héroes ya presentes en el equipo y sigue pudiendo rechazar por lista agotada.
- El rechazo Product Banned también queda omitido **en este callsite**. Es parte del alcance que debe aceptarse explícitamente antes de desplegar.
- No cambia globalmente `IsHeroDisabledOrBanned`, `IsDisabled`, `IsBanned`, `HasHero`, ProductClientData ni el filtro de colección.
- No habilita los otros 35 héroes ni procesa Countess. Ampliar array, capacidad o límite del bucle sería otro cambio y no está justificado por este candidato.

No se justifica un cambio de servidor como primera intervención: no llega request al handler y no se conoce un contrato que active ProductClientData. Tampoco se preparó un parche en `patch_client.rs` ni un EXE derivado.

## 8. Validación ejecutada

### 8.1 Ghidra, sólo lectura

Comando para cerrar click/guard/defaults:

```bash
JAVA_HOME='C:\Program Files\Android\Android Studio\jbr' \
  C:/Users/Pablo/ghidra_12.2_PUBLIC/support/analyzeHeadless \
  C:/Users/Pablo/overprime-revival/ghidra/parallel-project OverprimeParallel \
  -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly \
  -scriptPath C:/Users/Pablo/overprime-revival/ghidra/scripts \
  -postScript DecompilePeFunctionsAt.java \
  C:/Users/Pablo/overprime-revival/server/target/agent-custom-addbot-availability/decompiled-addbot-controls \
  14199fbf0 1419abfe0 141989ad0
```

Terminó con código 0. `summary.tsv` registró `ok` para las tres funciones y Ghidra informó `Discarding changes ... read-only`. Los decompilados previos de `0x14145c890`, `0x1414edeb0`, `0x141535380` y `0x14153f0f0` también tienen estado `ok`.

### 8.2 Sonda PE `std`

```bash
rustc --edition=2021 inspect_pe.rs -o inspect_pe.exe
./inspect_pe.exe \
  'C:/Users/Pablo/overprime-revival/client-patched/ParagonClient-Win64-Shipping.exe' \
  'E:/SteamLibrary/steamapps/common/Overprime/Overprime/Binaries/Win64/ParagonClient-Win64-Shipping.exe.original'
```

Resultado final, código 0:

```text
PASS original filter window matches                         # original y actual
VA=0x14145ca01 RVA=0x145ca01 section=.text raw=0x145c001  # ambos
PASS candidate local only: ... 74 40 -> 90 90              # ambos
HasHero actual:   EB 0F 32 C0 48 8B 5C 24 50 48 83 C4 30 5F 5E 5D
HasHero original: 74 0F 32 C0 48 8B 5C 24 50 48 83 C4 30 5F 5E 5D
ALL PE READ-ONLY CHECKS PASSED
```

El primer intento usó una ruta relativa con un nivel `..` insuficiente y terminó con `NotFound` antes de leer el archivo. Se corrigió usando rutas absolutas; no hubo escritura en el cliente.

### 8.3 Modelo estático y captura `std`

```bash
rustc --edition=2021 static_model.rs -o static_model.exe
./static_model.exe \
  'C:/Users/Pablo/overprime-revival/captures/front/1798447260159-2-127.0.0.1_55560-packets.jsonl'
```

Resultado final, código 0:

```text
PASS capture: own GUID=HostUser.UserLoginID; create pickType6/Local/result0
PASS capture: hero_info=41 including native six and 1027; slotchangebot requests=0
PASS capture: leave ACK result0=2/2; final roomlist empty/result0
PASS product model: Missing/Disabled=0 candidates; Activated=6 per team; Banned=0
PASS overlap model: remove current-team RoomPlayer hero IDs; empty final list rejects
PASS local-candidate scope: admits native six only; 1027 remains excluded; Product Banned check bypassed at this callsite
ALL ADDBOT AVAILABILITY STATIC MODELS PASSED
```

El primer intento de esta sonda no reconoció el perfil porque las líneas JSONL conservan el payload como cadena con comillas escapadas. Se añadió esa normalización antes de buscar campos y también se aplicó a la comprobación de ausencia de `slotchangebot`; la salida anterior es la ejecución corregida completa.

Estas sondas modelan evidencia estática y leen captura/PE. No invocan funciones nativas, no miden memoria del juego y no sustituyen una prueba visual o de protocolo posterior al parche. No se ejecutó Cargo porque no se modificó fuente del crate.

## 9. Hashes SHA-256

Binarios y captura:

| Archivo | SHA-256 |
|---|---|
| Cliente vigente, 107014536 bytes | `4dca7d970a8cdf446784beec2e6a8bc7e0722833310d460e45c267df1044bc27` |
| PE original Ghidra, 107000712 bytes | `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4` |
| Captura `1798447260159…55560` | `ab32883d24db5676c0cd4eddff8b6dab8e1a19f55c0ba3c242c9739858374b4d` |
| `server/src/unlocked_catalog.rs` | `02e0363f11457771a2e2fb744e35c5007a5b5c5b35552eb805517b86698e086c` |
| `server/src/rooms.rs` | `3343588f16316ac76b536405a280765dda3700e7d33ac7d8719f951120e266e8` |
| `1419ad6b0.c` conservado en bot-roster | `9d9fb6383e3645e39d83f50f086d8f722aecc7a6665e061b0358e64ab724c3be` |

Evidencia temporal antes de eliminarla:

| Archivo | SHA-256 |
|---|---|
| `inspect_pe.rs` | `6e6531d585fd1541cd59e4ca733ec4b20268ed1047a105c6148f2eb3a31b879f` |
| `static_model.rs` final | `68a416db210a661a472da09654020c429f6ab212492ed9f04f0f3a2c7a532fe4` |
| `init-filter-disassembly.tsv` | `fc82e2e49a31c88c54b115e0d958fb19b0918edaed6adba2c0e5ece1b4071daf` |
| `decompiled-init/14145c890.c` | `b47a35c2da677271b810c37a029c1471dcb6e523ff7051aa3ab30c364533a4c0` |
| `decompiled-first-filter/1414edeb0.c` | `1d2bcbaa873498de4973f35b3cf4deff85ffd2e1ccf2f80d050d3f52d16f6571` |
| `decompiled-filter-leaves/141535380.c` | `04688f7ff0b6e816e47b3153caaefc69e4b5dab7752211689727315f7186000c` |
| `decompiled-filter-leaves/14153f0f0.c` | `0a3d4521e5026f661d2101460372b5f142156783a713e9841a30a10e35a6dfef` |
| `decompiled-addbot-controls/14199fbf0.c` | `467af494ec48dc7314bb7d4e938192ad67667e8179124d60c7f40a97f3435c5a` |
| `decompiled-addbot-controls/1419abfe0.c` | `4dbd350b56fc3cfb8bf700fa6bf8ab878b3f5deed0e340d23be66bbfb78b3f76` |
| `decompiled-addbot-controls/141989ad0.c` | `667fdbffd897a71823598654a84f94e18bb11f223ba10a5f471c501fbb3a78f0` |

## 10. Handoff para una transacción posterior

1. Exigir de nuevo el hash base `4dca7d97…`; respaldar ese cliente vigente y aplicar de forma transaccional únicamente `raw 0x145c001: 74 40 -> 90 90`.
2. Comparar antes/después el archivo completo: deben cambiar exactamente esos dos bytes. Verificar el nuevo hash y conservar `.oprev`, `.oplog` y todos los parches existentes.
3. El usuario realiza la V manual: crear sala Custom y pulsar AddBot. Capturar el request real antes de atribuir éxito al NOP.
4. Comprobar `team_slot_type`, `slot_index`, `bot_hero_id` y `bot_position`. El HeroID debe ser real y no uno impuesto por el parche.
5. Si llega `bot_hero_id:0`, detener la ampliación del cambio y cerrar primero `Slot_Custom_Player.InitBotUI_BP`/selección por defecto. No aceptar cero en el servidor ni sustituirlo silenciosamente por Grux.
6. Si llega un request válido, comprobar ACK `result:0`, push `gameWaitRoom`, `IsBot=true`, equipo/slot y héroe/posición efectivos.
7. Validar después y por separado `custom_ls_gamestart`, viaje, aparición del bot, posesión e IA. Ninguno queda demostrado por esta investigación.

## 11. Límites y limpieza

- No se aplicó el candidato; no existe validación V/P posterior a esos dos bytes.
- No quedó identificado un writer/contrato Activated de ProductClientData. La conclusión no depende de inventar uno.
- Queda pendiente determinar el escritor UI que debe convertir los defaults cero en un héroe válido antes del request.
- `0x1414dc730` no produjo decompilado por no tener rango `.pdata`; el callsite y la cadena posterior quedaron cerrados por desensamblado y las funciones siguientes.
- VS IA y Custom leave pertenecen a otras tareas.

**Limpieza completada:** se eliminó `server/target/agent-custom-addbot-availability/` completo, incluidos fuentes Rust, EXE/PDB, decompilados y logs. `test ! -e server/target/agent-custom-addbot-availability` terminó con código 0 y el directorio del entregable contiene únicamente `INFORME.md`. No quedan tareas background; Ghidra, rustc y ambas sondas terminaron en primer plano. `git status --short` no pudo ejecutarse porque este árbol no contiene metadatos `.git`.
