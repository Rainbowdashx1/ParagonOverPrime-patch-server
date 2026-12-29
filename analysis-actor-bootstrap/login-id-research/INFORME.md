# Valores runtime de login y estado por cliente

## Resultado implementable

| Dato | Valor u origen demostrado | Recomendación para el servidor |
|---|---|---|
| `APlayerState.PlayerId` | Contador global de registro, valor inicial **256** (`0x100`); se asigna el valor anterior y después se incrementa | Mantener `next_player_id` por proceso/servidor, inicializado en 256. Asignar 256, 257, 258… al registrar nuevos jugadores; conservar el ID al reutilizar un PS |
| `APlayerState.UniqueId` | UniqueNetId recibido en el Login y propagado hasta `GameSession::RegisterPlayer` | Decodificar y guardar tamaño, bytes crudos, tipo y validez por conexión; no sustituirlo por un identificador inventado |
| `AOP_PlayerState.ClientLoginID` | Valor de la opción **`OPUserID`** en la ruta normal de `AOP_GameMode::Login` | Guardar el FString por conexión, incluido el caso vacío; usarlo para la lógica AOP de reutilización |
| `AGameModeBase.DefaultPlayerName` | Texto vacío en los constructores nativos y sin override en los CDO actuales de GameMode | Para los GameModes analizados, conservar nombre inicial vacío; tratarlo como configuración del GameMode si se añaden otros assets |

La investigación de estos valores no modificó Rust ni `analysis-actor-bootstrap/INFORME.md`. Su integración posterior en el servidor está documentada en la sección 28 del informe principal.

## 1. PlayerId: secuencia exacta

`0x14362e790`, instalado en `AGameSession+0x658`, realiza tres operaciones sobre `PC+0x228 PlayerState`:

1. llama a `0x1438b2da0` para escribir PlayerId;
2. asigna UniqueId mediante `PS+0x6a8`;
3. llama a `PS+0x6b0` con el booleano de registro.

Las instrucciones muestran el origen exacto del entero:

```text
0x14362e7ab  EDX = dword ptr [0x145e41ae8]
0x14362e7b4  RCX = PC->PlayerState
0x14362e7bb  EAX = EDX + 1
0x14362e7be  [0x145e41ae8] = EAX
0x14362e7c4  call 0x1438b2da0
```

`0x1438b2da0` es simplemente:

```asm
mov dword ptr [RCX + 0x224], EDX
ret
```

Evidencia:

- `decompiled-id-writer-candidates/14362e790.instructions.tsv:10-15`
- `playerstate-presession-thunk.tsv:2-3`
- `gamesession-login-vtable.tsv:2-9`

Los bytes iniciales del contador son `00 01 00 00`, es decir **256** (`playerid-counter-initial.tsv:2`). El primer registro después de iniciar el proceso usa 256 y deja el contador en 257.

El ID no procede del payload, de `PlayerController+0x298 Player` ni de la cantidad de clientes conectados. Es un contador de proceso incrementado en cada ejecución de este registro. Las referencias revisadas no muestran un reinicio; la escritura de incremento está en la propia instrucción `0x14362e7be`.

## 2. UniqueId: payload de plataforma y propagación interna

### 2.1 Formato en NMT_Login

El cliente envía NMT_Login ID 5 con:

```text
uint8 id = 5
FString
FString
UniqueNetId
FString
```

El tercer campo se escribe en `0x1438210d8` mediante `0x14375f8f0` y procede de `PendingNetGame+0x160` (`analysis-unreal-handshake/pending-login-send-disassembly.tsv:57-68`).

`0x14375f8f0` fija el formato del identificador:

- obtiene un entero de tamaño si el UniqueNetId es válido; escribe cero si no lo es;
- escribe `int32 tamaño`;
- si el tamaño es positivo, escribe los bytes crudos del identificador y un FString con su tipo;
- al leer, puede reconstruir el identificador a partir de esos datos.

Evidencia: `analysis-login-unique-id/14375f8f0.c:24-75`.

Los bytes se obtienen mediante métodos virtuales del identificador y el tipo mediante otro virtual. No hay un valor de cuenta fijo en el ejecutable: depende de la identidad local/plataforma representada por ese objeto.

### 2.2 De GameMode.Login a PlayerState

La propagación posterior a `GameMode::Login` está demostrada:

```text
AOP_GameMode::Login 0x14173ccc0
  → GameMode+0x7d8 / 0x143625510
  → GameSession+0x658 / 0x14362e790
  → PlayerState.UniqueId
```

En `0x143625510`, el argumento de identidad recibido se pasa como `param_4 + 8` a `GameSession+0x658`, junto con el PC y un booleano calculado de las opciones (`decompiled-gamemode-initnewplayer/143625510.c:127-128`).

Después, `0x14362e790` pasa ese argumento a `PS+0x6a8` (`decompiled-id-writer-candidates/14362e790.c:11-17`). El setter `0x1438b3120` opera sobre `PS+0x250`, como quedó documentado en `login-flow-research/spawn-params-and-uniqueid-thunks.tsv:37-39`.

Para el servidor sintético, el valor que debe conservarse es el UniqueNetId del Login del cliente: tamaño, bytes y tipo. No se determinó un literal de cuenta que pueda usarse para todos los clientes. Si el payload representa identidad ausente, el servidor debe conservar esa ausencia.

La copia del case servidor de NMT_Login al argumento de `SpawnPlayActor` no se decompiló completamente; la propagación desde `GameMode::Login` hasta el PS sí está cerrada por las funciones anteriores.

## 3. ClientLoginID: opción OPUserID

### 3.1 Ruta normal AOP

`AOP_GameMode::Login` está en `0x14173ccc0`, slot `GameMode+0x758`. Su cuerpo:

1. construye la clave `OPUserID`;
2. extrae ese valor de las opciones recibidas;
3. inserta/actualiza una entrada en el mapa de `GameMode+0x2c0`;
4. guarda el mismo FString en `PC+0x5f0` al crear un `AOP_PlayerController`.

El literal es `OPUserID` (`gamemode-login-literals.tsv:2`).

Evidencia:

- extracción de opciones: `decompiled-op-gamemode-login-overrides/14173ccc0.c:64-95`
- actualización del mapa: `:97-135`
- escritura de `PC+0x5f0`: `:248-258`

El mapa se comporta como `TMap<FString LoginID, UPlayer* Player>`: la entrada conserva el FString y el puntero de jugador. `0x141734ac0` lo recorre buscando el valor que coincide con `Controller+0x298 Player` y devuelve el FString asociado (`decompiled-id-candidates/141734ac0.c:113-136`).

`0x141768810` usa esa consulta y pasa la cadena a `0x141763280`; esta última la copia a `PS+0x328 ClientLoginID` y la utiliza para reutilizar un PS compatible en `PlayerArray` (`login-flow-research/decompiled-playercontroller-init/141768810.c:33-77,103`; `login-flow-research/decompiled-playerarray-candidates/141763280.c:54-87,165-173`).

Por tanto, `ClientLoginID` es un dato por jugador/conexión. El servidor debe conservar el valor exacto de `OPUserID`, incluso si está vacío. Las opciones viajan dentro de las cadenas URL/opciones del handshake; la extracción debe aceptar la representación de opciones recibida y no asumir un ID de cuenta fijo.

### 3.2 Fallbacks específicos

Existen dos literales de rutas particulares:

- `USER_LOGIN_ID` en `0x141768810`, cuando toma su rama de fallback (`login-id-research/user-login-id-address-refs.tsv` y `login-flow-research/decompiled-playercontroller-init/141768810.c:82-103`).
- ASCII `testLoginID` en el callback temporizado `0x14183db30`; bytes `74 65 73 74 4c 6f 67 69 6e 49 44 00` (`testloginid-bytes.tsv:2`).

Son constantes de esas rutas, no valores universales para todas las conexiones. Asignar `testLoginID` o `USER_LOGIN_ID` a todos los clientes provocaría colisiones en la búsqueda AOP y no representaría el login original.

`ClientLoginID` tiene flags de propiedad sin el bit net ordinario (`player-state-research/ps-native-properties.tsv:2`); este resultado es estado de lógica/reconexión, no una recomendación de inventar un handle RepLayout para ese campo.

## 4. DefaultPlayerName

El constructor nativo `0x14360be10` inicializa `GameMode+0x290` mediante `0x141c89bc0` y no asigna ningún literal posterior (`decompiled-id-writer-candidates/14360be10.c:18-34`).

`0x141c89bc0` copia el FText global por defecto (`decompiled-id-candidates/141c89bc0.c:12-22`). Su inicializador `0x141c89ad0` construye las estructuras de texto sin una cadena fuente (`decompiled-defaultname-and-presession/141c89ad0.c:15-43`). No aparece el texto `Player` ni otro nombre por defecto en esta ruta.

Los CDO inspectados tampoco sobrescriben `DefaultPlayerName`:

- `analysis-game-transition/OP_BattleGameModeBP-CDO-properties.tsv:2-8`
- `analysis-game-transition/OP_GameMode_NewAgora-CDO-properties.tsv:2`

Para estos GameModes, `DefaultPlayerName` es texto vacío. La creación de PS llama al setter de `PlayerNamePrivate` cuando el nombre tiene menos de dos caracteres, pero el valor aplicado por esta configuración es vacío. Otro asset podría cambiar el FText, por lo que debe tratarse como configuración de GameMode y no como una constante universal del protocolo.

## 5. PreLogin, Login, PostLogin y Join

Los slots de `AOP_GameMode` quedaron identificados por vtable y comportamiento:

```text
GameMode+0x750 → 0x141744520  PreLogin
GameMode+0x758 → 0x14173ccc0  Login
GameMode+0x760 → 0x1417443b0  PostLogin
GameMode+0x768 → 0x14173d2f0  Logout
```

Evidencia de vtable: `op-gamemode-login-vtable.tsv:24-31`. PreLogin comprueba la validez del UniqueNetId y puede devolver `op_incompatible_unique_net_id` (`decompiled-op-gamemode-login-overrides/141744520.c:23-70`; `gamemode-login-literals.tsv:3`).

La cadena posterior a Join quedó cerrada desde el método de conexión:

```text
0x143701d60  método de conexión
  → 0x1436ec440  UWorld::SpawnPlayActor
      → GameMode+0x758 / Login
      → configuración del PC
      → GameMode+0x760 / PostLogin
```

`0x1436ec440` pasa a Login el jugador, rol, URL/opciones, UniqueId y error; después configura el PC y llama PostLogin (`decompiled-spawnplayactor-complete/1436ec440.c:67-107`). `0x143701d60` guarda el PC resultante en la conexión y asegura `PC+0x298 Player = Connection` en su ruta de spawn directo (`decompiled-spawnplayactor-network-caller/143701d60.c:66-79,114-130`).

Queda pendiente únicamente la instrucción del case servidor `NMT_Join ID 9` que despacha el método virtual `0x143701d60`. Tampoco se cerró el llamador de red de PreLogin. No se afirma una cadena completa `NMT_Join → PreLogin` porque PreLogin pertenece a la fase de Login y no aparece dentro de `UWorld::SpawnPlayActor`.

## 6. Reconexión: datos que deben conservarse

La ruta `0x14361a560` busca PlayerStates inactivos en `GameMode+0x2e8`:

1. si el UniqueId actual es válido, compara `PS+0x250 UniqueId` con los inactivos;
2. si no es válido, compara `PS+0x240 SavedNetworkAddress` y el nombre;
3. al encontrar coincidencia, reutiliza ese PS, fija Owner, lo reincorpora a GameState y limpia la identidad del PS sustituido.

Evidencia: `decompiled-initnewplayer-complete/14361a560.c:46-67,117-198`.

Además, la ruta AOP `0x141763280` reutiliza por `ClientLoginID`. Para cubrir ambas rutas, el servidor debería conservar por jugador:

```text
UniqueNetId: presente/válido, tamaño, bytes crudos y tipo
OPUserID / ClientLoginID: FString exacto
PlayerId: entero asignado
SavedNetworkAddress o dirección remota equivalente
PlayerNamePrivate: FString, vacío en la configuración actual
PC y PS actuales: identidad de conexión y mappings runtime
Estado: activo, inactivo/desconectado y generación de reconexión
```

Y como estado global del servidor:

```text
next_player_id = 0x100 al arrancar
```

Al crear/registrar un PS nuevo se asigna `next_player_id` y se incrementa. Al reutilizar un PS se conservan su PlayerId y sus identidades almacenadas. No se debe recalcular el ID a partir del índice del cliente ni compartir un único OPUserID/UniqueNetId entre conexiones.

Si UniqueId está ausente y el nombre está vacío, la dirección guardada es especialmente importante para el fallback nativo. Para la lógica propia del servidor, una clave de conexión/generación evita depender exclusivamente de un OPUserID vacío o duplicado.

## 7. Verificación y límites

Todos los análisis nuevos usaron Ghidra `analyzeHeadless -noanalysis -readOnly` sobre `OverprimeQuick`. Las decompilaciones citadas terminaron con estado `ok`.

No se ejecutó Paragon, el ejecutable del juego, UI ni código Rust. Los valores de cuenta concretos de UniqueNetId y OPUserID siguen siendo variables del cliente; el ejecutable demuestra su formato y propagación, no un literal que pueda fijarse para todas las sesiones.
