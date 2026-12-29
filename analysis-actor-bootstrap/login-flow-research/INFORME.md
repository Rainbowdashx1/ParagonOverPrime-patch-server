# Login nativo, creación de PlayerState y mantenimiento de PlayerArray

## Resultado implementable

La ruta nativa de creación asigna `PlayerState.Owner = PlayerController`. El siguiente cambio justificado para Rust es añadir una actualización de `Owner` en el canal 4 de PS6, después de abrir PS6 y antes de actualizar `AController.PlayerState` en PC4:

```text
PC4/canal 1
GameState/canal 2
WorldSettings/canal 3
PS6/canal 4: apertura
PS6/canal 4: Owner = PC4
PC4/canal 1: PlayerState = PS6
```

`AActor.Owner` está en `Actor+0x0e0`, tiene handle de cache 7 y comando RepLayout 35 en `OP_PlayerStateBP_C`. Para `Owner=PC(NetGUID 4)`, el `ActorContentBlock` derivado es:

```text
35 bits, LSB-first: cb30420000
```

El cálculo reproduce primero el vector ya validado del enlace PC→PS (`cb60620000`) y cambia únicamente el comando a 35 y la referencia a NetGUID 4. Es un bloque de contenido, no un datagrama completo; el canal 4 debe aportar su framing y estado de secuencia.

`PlayerArray` no necesita una serialización añadida en este plan. `APlayerState` lo mantiene localmente durante su ciclo de vida también en cliente, siempre que `World.GameState` ya exista. El orden actual abre GameState antes que PS6, por lo que se cumple esa condición.

No se aplicó ningún cambio Rust. Los puntos de integración leídos son `server/src/game.rs:692-723` y `server/src/unreal.rs:1010-1103`.

## 1. Ruta nativa de inicialización localizada

### 1.1 Entrada de GameMode y `InitPlayerState`

`0x1436223f0`, decompilado como rango completo hasta `0x1436225fc`, es una ruta de inicialización de jugador en GameMode:

1. Recibe un `APlayerController*` por referencia.
2. Comprueba la clase del PC y puede sustituirlo por otro mediante los virtuales de GameMode `+0x728` y `+0x818`.
3. Si conserva el PC, ejecuta un virtual del PS `+0x5e0` y después `Controller+0x708`.
4. Ejecuta después los virtuales de GameMode `+0x810` y `+0x7e0`.

Evidencia: `decompiled-complete-login-and-spawn/1436223f0.c:20-80` y `postlogin-entry-linear-disassembly.tsv:107-131`.

El cuerpo base del mismo slot es `0x143622600`; la especialización `0x1436223f0` añade la inicialización del PS en la rama que conserva el PC. El slot es `GameMode+0x730`. El thunk `0x141ad54a0` construye el argumento PC y despacha ese slot (`decompiled-generic-player-init-callers/141ad54a0.c:11-24`).

El nombre exacto del evento UFunction asociado al thunk no quedó resuelto. Por ello se describe como ruta de inicialización de jugador; la identificación completa con `PreLogin`, `PostLogin` y el handler servidor de `NMT_Join` queda separada en la sección de límites.

### 1.2 Override de Overprime del Controller

`0x1417687d0` está instalado en el slot `Controller+0x708` de las vtables de `AOP_PlayerController`. Su comportamiento es:

```text
si 0x141768810(PC) devuelve false:
    0x143582730(PC)                 // ruta genérica
si PC.PlayerState != null:
    limpiar PS+0x22a bit 0x08
```

Evidencia: `decompiled-init-playerstate-callers/1417687d0.c:11-20` y `playercontroller-init-playerstate-address-refs.tsv`.

`0x1416058f0` es otra especialización: según `World+0x10a`, intenta primero `0x141768810`; si no resuelve, reproduce la ruta genérica (`decompiled-playerarray-candidates/1416058f0.c:24-95`).

### 1.3 Construcción del identificador de login

`0x141768810` sale con false cuando `0x14339d740()==3` (cliente). En servidor:

- consulta `0x141734ac0` sobre GameMode usando `Controller+0x298 Player`;
- en una rama AOP utiliza el FString de `PC+0x5f0` si tiene más de un carácter;
- otra rama construye el literal `USER_LOGIN_ID`;
- pasa el FString resultante a `0x141763280`.

Evidencia: `decompiled-playercontroller-init/141768810.c:20-107` y `playercontroller-name-strings.tsv:2`. La selección exacta entre las ramas depende de las clases comprobadas en tiempo de ejecución; el código no demuestra que todas las conexiones usen el literal.

## 2. Creación y reutilización de PlayerState

### 2.1 Ruta genérica `0x143582730`

La ruta genérica:

1. sale en cliente;
2. obtiene World mediante `Controller+0x160`;
3. usa `World+0x118 GameMode`, con fallback al CDO de `GameState+0x220 GameModeClass`;
4. lee `GameMode+0x248 PlayerStateClass`;
5. prepara parámetros de spawn con `Owner=Controller` e `Instigator=Controller->Pawn`;
6. crea el actor con `0x1436ebcb0`;
7. guarda el resultado en `Controller+0x228`;
8. si el nombre tiene menos de dos caracteres, aplica `GameMode+0x290 DefaultPlayerName` mediante `PlayerState+0x688`.

Evidencia: `decompiled-playerstate-writer-chain/143582730.c:24-85`.

### 2.2 Ruta Overprime `0x141763280`

Esta función obtiene la clase de PS y recorre `World+0x120 GameState`, `GameState+0x238/+0x240 PlayerArray`.

Para cada entrada compatible con `AOP_PlayerState` compara `PS+0x328 ClientLoginID` con el FString recibido:

- si coincide, reutiliza el actor y llama a `PlayerState+0x450` con el Controller;
- si no coincide, crea uno con `0x1436ebcb0` y los mismos parámetros `Owner=Controller`, `Instigator=Controller->Pawn`;
- escribe `Controller+0x228`;
- ejecuta los ajustes AOP de flags ya documentados en el cuerpo;
- copia el FString recibido en `PS+0x328 ClientLoginID`.

Evidencia: `decompiled-playerarray-candidates/141763280.c:54-87,92-173`.

`0x14183db30` es otra ruta especializada de login/reconexión. Obtiene un PC mediante `0x14361e4a0`, deriva una cadena de la plataforma cuando está disponible y llama a `0x141763280`; tiene un fallback de cadena propio. Está registrada como callback temporizado por `0x141838770`, no como llamada directa de `PostLogin`.

Evidencia: `analysis-sdk-agent/decompiled-options-and-guest/14183db30.c:74-126` y `decompiled-login-lifecycle/141838770.c:50-77`.

## 3. Owner, nombre e IDs

### 3.1 Owner demostrado

La vtable concreta resuelve `PlayerState+0x450` a `0x1433a86d0`, tanto en `APlayerState` como en `AOP_PlayerState`. Ese método escribe `Actor+0x0e0`, mantiene las listas de hijos del Owner y evita ciclos (`decompiled-virtual-methods/1433a86d0.c:18-55`).

El constructor de parámetros `0x143a54c00` deja `+0x10` y `+0x18` a cero. La inicialización de PS guarda el Controller en `+0x10` y el Pawn actual en `+0x18` (`spawn-params-and-uniqueid-thunks.tsv:2-13`).

El núcleo `0x1436eb180` pasa esos dos campos a:

```c
FUN_1433a1d40(actor, transform, params->owner, params->instigator);
```

En `0x1433a1d40`, el tercer argumento se pasa al virtual `Actor+0x450` y el cuarto se guarda en `Actor+0x118`.

Evidencia:

- `decompiled-complete-login-and-spawn/1436eb180.c:479-518`
- `decompiled-postspawn-owner/1433a1d40.c:110-135`
- `playerstate-base-setowner-slot.tsv`
- `playerstate-vtable-slots.tsv:81`

Por tanto, Owner=PC está demostrado tanto en la creación nueva como en la reutilización. El valor runtime de Instigator depende de que el Pawn ya exista durante el login y no se incluye en el cambio propuesto.

### 3.2 Métodos de nombre resueltos

`PlayerState+0x688` resuelve a `0x1438b2e60`: añade `0x300` al objeto y salta al helper de asignación del FString. Es el setter de `PlayerNamePrivate`.

`PlayerState+0x690` resuelve a:

- `0x1438a7e50` en `APlayerState`: copia `PS+0x300`;
- `0x14178ed70` en `AOP_PlayerState`: si `PS+0x22a bit 0x08` está activo usa el texto de `PS+0x738`; en caso contrario delega en el helper común.

Evidencia: `name-setter-and-gamestate-constructor-disassembly.tsv:2-3`, `decompiled-virtual-methods/1438a7e50.c` y `14178ed70.c`.

La llamada condicional con `DefaultPlayerName` está demostrada, pero el texto runtime resultante no se fijó en esta subtarea. No se propone serializar un nombre nuevo.

### 3.3 PlayerId y UniqueId

`0x14389cb70` copia `PS+0x224 PlayerId`, llama al virtual `+0x6a8` con la identidad de origen y copia el nombre. Es una transferencia entre PlayerStates; no demuestra el valor de una conexión inicial.

El slot `+0x6a8` resuelve a `0x1438b3120`, que opera sobre `PS+0x250 UniqueId` (`playerstate-uniqueid-vtable-slot.tsv` y `spawn-params-and-uniqueid-thunks.tsv:37-39`).

Ni `0x143582730` ni `0x141763280` asignan directamente `PlayerId` o `UniqueId`. Los barridos completos están en:

- `playerstate-playerid-memory-operands.tsv`
- `playerstate-uniqueid-memory-operands.tsv`
- `playerstate-nameprivate-memory-operands.tsv`

Quedan sin determinar los valores runtime iniciales de PlayerId y UniqueId. `ClientLoginID` sí queda asignado por `0x141763280`, pero su contenido depende de la rama de login.

## 4. Mantenimiento nativo de PlayerArray

### 4.1 Vtables concretas

El constructor real de `AOP_GameState` instala la vtable `0x144bbf010` (`playerstate-lifecycle-thunks-disassembly.tsv:43-59`). Sus slots son:

```text
GameState+0x688 -> 0x14360fda0  alta
GameState+0x690 -> 0x14362eb10  borrado
```

Las vtables de `APlayerState` (`0x145423fb0`) y `AOP_PlayerState` (`0x144bc2390`) comparten estos métodos:

```text
PS+0x490 -> 0x1438ae540  inicio/BeginPlay
PS+0x540 -> 0x14389e570  destrucción
PS+0x648 -> 0x1438ae340  actualización de inactivo
```

Evidencia: `playerstate-vtable-slots.tsv:5,27,89,111` y `playerarray-add-remove-address-refs.tsv:93-94,244-245`.

### 4.2 Alta con AddUnique

`0x14360fda0` comprueba `PS+0x22a bit 0x20` (inactivo) y, si está ausente, llama a `0x140ae56b0(GameState+0x238,&PS)`.

`0x140ae56b0` es `AddUnique`: recorre el TArray, devuelve el índice si el puntero ya existe y sólo inserta cuando no estaba (`decompiled-playerarray-helper/140ae56b0.c:13-33`).

`0x1438ae540` llama primero a `0x1433a1600`, cuyo cuerpo marca el estado de actor iniciado, y después ejecuta:

```c
world = this->GetWorld();
gameState = world->gameState_120;
if (gameState != NULL)
    gameState->vfunc_688(this);       // AddPlayerState
```

No hay una comprobación de NetMode ni de autoridad antes del alta. Después actualiza flags de espectador y `StartTime` según el rol (`decompiled-login-lifecycle/1438ae540.c:16-53`).

En el spawn actual, GameState ya está abierto antes que PS6. Al entrar PS6 en BeginPlay, el cliente ejecuta este mismo alta local. Esto explica el mantenimiento del TArray sin un handle RepLayout para `PlayerArray`.

### 4.3 Borrado y cambio de inactivo

`0x14389e570` obtiene `World.GameState` y ejecuta `GameState+0x690(this)` antes del resto de la limpieza (`decompiled-login-lifecycle/14389e570.c:31-39`).

`0x14362eb10` busca igualdad de puntero, compacta con `memmove`, decrementa `ArrayNum` y puede reducir la capacidad (`decompiled-playerarray-candidates/14362eb10.c:17-57`).

`0x1438ae340` ejecuta borrado seguido de alta. Como el alta omite actores inactivos, esta secuencia retira el PS cuando el bit correspondiente está activo y lo reincorpora cuando se limpia (`decompiled-login-lifecycle/1438ae340.c:12-16`).

## 5. Relación con NMT Join y límites restantes

Hechos ya disponibles en `analysis-join-protocol/`:

- el primer Join normal del cliente es Control ID 9, payload lógico `09`;
- `0x140e9a71f` es BeaconJoin ID 26, no el Join normal;
- el dispatcher especial del driver envía ID 9 al caso por defecto `0x140e9af54`.

En esta subtarea no se localizó el case base del servidor que conecta ese ID 9 con la ruta GameMode+0x730. Tampoco se usó el getter estático `K2_PostLogin` como prueba del flujo. Por tanto:

- la creación, Owner, enlace `Controller+0x228` y mantenimiento de `PlayerArray` están demostrados en los cuerpos nativos citados;
- la sucesión completa `NMT_Join -> PreLogin/PostLogin -> GameMode+0x730` sigue sin una evidencia de llamadas completa;
- los valores iniciales de PlayerId, UniqueId, ClientLoginID y DefaultPlayerName dependen de datos runtime no fijados aquí.

Estas dos limitaciones no alteran el cambio Owner ni la conclusión sobre PlayerArray, derivados de las rutas concretas de creación y del ciclo de vida del actor.

## 6. Verificación

Todos los análisis nuevos usaron `OverprimeQuick` con Ghidra `analyzeHeadless -noanalysis -readOnly`. Las decompilaciones citadas terminaron con estado `ok`; los rangos con funclets se exportaron explícitamente para evitar tomar un funclet como entrada independiente.

El auxiliar `scripts/FindFieldMemoryOperands.java` tenía un límite superior por defecto de `-1`, que descartaba todas las direcciones cuando no se pasaba un rango. Se corrigió a `Long.MAX_VALUE` y los tres barridos se repitieron con resultados.

El vector Owner se comprobó con un cálculo JShell independiente: el mismo empaquetador reprodujo `cb60620000:35` para el enlace PC conocido y produjo `cb30420000:35` para Owner=PC4 (`owner-property-vector-validation.tsv`). No se ejecutó el juego ni se modificó el ejecutable, Rust o `analysis-actor-bootstrap/INFORME.md`.
