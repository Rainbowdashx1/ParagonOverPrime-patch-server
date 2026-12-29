# `ClientSyncID` y secuencia de posesión inicial

## Resultado utilizable

- `ClientSyncID` es un RPC **cliente→servidor, fiable y con validación**. Su thunk nativo es `0x141ae45d0`, su implementación `0x14175bec0` y su validación `0x140802f70`, que devuelve `true`. Deserializa exactamente dos `FString`: `LoginID` y `ClientName`.
- No se localizó un writer/emisor nativo de `ClientSyncID` ni valores reales emitidos. La implementación receptora no lee los dos argumentos: usa `PlayerState+0x328 ClientLoginID` y el componente `PC+0x618`.
- Quedan confirmados `ClientRestart=40`, `ServerAcknowledgePossession=66` y `OnPossessToClient=128`. En cliente, `ClientRestart(NewPawn)` ejecuta la posesión y después el cliente emite `ServerAcknowledgePossession(P)` por el canal del PC.
- `OnPossessToClient` tiene implementación vacía en esta clase y su writer no tiene llamadores nativos directos. No hay evidencia de que sea un requisito previo para `ClientRestart` o el ACK.
- El CDO de `OP_GameModeBP` fija `DefaultPawnClass=null`. Ni `OP_BattleGameModeBP` ni `OP_GameMode_NewAgora` lo sobrescriben. Por tanto no se debe crear `/Script/Engine.DefaultPawn` como Pawn inicial. La ruta que selecciona/crea el primer Pawn sigue sin determinar.

## 1. Cierre de `ClientSyncID`

### Identidad y registro

| Campo | Valor |
|---|---|
| Descriptor UFunction | `0x145d8ff50` |
| Handle RepLayout | **96** |
| `FunctionFlags` | `0x84220cc0` |
| `parms_size` | `0x20` |
| Dirección/fiabilidad | cliente→servidor, fiable, validación |
| Par registro nativo | `0x144cd27f0` |
| Thunk | **`0x141ae45d0`** |
| Validación | **`0x140802f70` → `true`** |
| Implementación | **`0x14175bec0`** |

`0x141ae2d70` recorre 196 pares `(nombre, puntero nativo)` desde `0x144cd2690`. El par 22 asocia `ClientSyncID` con `0x141ae45d0`; no es una inferencia por vecindad. La tabla completa está en `op-playercontroller-native-registration.tsv` y el constructor en `analysis-actor-bootstrap/client-hello-research/decompiled-class-constructor/141ae2d70.c`.

El thunk (`decompiled-client-sync/141ae45d0.c`):

1. inicializa y deserializa un `FString`;
2. inicializa y deserializa otro `FString`;
3. consume el terminador del frame;
4. llama al slot `+0x1038` para validar;
5. si acepta, llama al slot `+0x1040`.

El constructor `0x141addb10` instala la vtable `0x144bbf7b0`. Sus slots concretos (`pc-targeted-vtable-slots.tsv`) dan:

```text
+0x1038 -> 0x140802f70   validación común, return 1
+0x1040 -> 0x14175bec0   ClientSyncID_Implementation
+0x1048 -> 0x140802f70   ClientHello_Validate
+0x1050 -> 0x14175ade0   ClientHello_Implementation
```

### Parámetros y comportamiento del handler

`client-sync-id-properties.tsv` confirma dos descriptores reales y ningún campo adicional:

| Orden | Nombre | Tipo | Offset |
|---|---|---|---:|
| 0 | `LoginID` | `FString` | `0x00` |
| 1 | `ClientName` | `FString` | `0x10` |

La implementación está en `decompiled-implementations/14175bec0.c` y `client-sync-id-implementation.instructions.tsv`. Su prólogo guarda `RCX` y no lee los `RDX/R8` de entrada antes de reutilizarlos. El cuerpo:

- obtiene el `PlayerState` mediante `0x1417631f0`;
- copia `PS+0x328 ClientLoginID`;
- si `PC+0x618` no es nulo, llama a `0x1414abc10` con esa copia, un literal y una salida;
- no consulta ninguno de los dos parámetros RPC.

El literal de `0x144bc14a0` es la ruta fuente `OP_PlayerController.cpp`, conservado en `client-sync-id-literal.tsv`.

### Emisor y valores

El FName `ClientSyncID` usa el global `0x1460ab838`; sus únicas referencias son el inicializador (`client-rpc-name-global-references.tsv`). No se halló un writer equivalente al de `ClientHello`. El writer `0x141adebe0` pertenece a `ClientHello`, no a `ClientSyncID`.

Tampoco aparece `ClientSyncID` en los nombres del `OP_PlayerControllerBP` extraído. Esto no descarta una llamada por reflexión desde otro Blueprint no examinado. Los valores reales `LoginID`/`ClientName` del emisor quedan **indeterminados**. Los valores de los vectores siguientes son sintéticos.

## 2. Bytes de `ClientSyncID`

### Capas incluidas

Se reproduce el framing RepLayout demostrado por `0x143597760`, `0x143597650` y `0x1438e04f0`:

```text
parameterPayload =
    LoginID.present: 1 bit
    si present: LoginID FString
    ClientName.present: 1 bit
    si present: ClientName FString

innerBlock =
    H = SerializeInt(96, 212)
    M = packed(parameterPayload bit length)
    parameterPayload: M bits

ActorContentBlock =
    P = 0: 1 bit
    A = 1: 1 bit                    // target = actor del canal PC
    N = packed(innerBlock bit length)
    innerBlock: N bits
```

Todos los campos son LSB-first y consecutivos. No hay alineación entre handle, longitudes y parámetros. Para estos valores, `SerializeInt(96,212)` consume 7 bits.

Una cadena vacía se omite con `present=0`: `UStrProperty::Identical` (`0x141f4a9f0`) compara el default nulo como cadena vacía. Para una cadena presente, `0x141c418e0` fija:

```text
vacía:      int32LE 0
ANSI:       int32LE (caracteres + 1), bytes y 00
UTF-16:     int32LE -(unidades + 1), UTF-16LE y 0000
```

El terminador `P_FINISH` del thunk no agrega un campo de red. El hex siguiente incluye padding cero sólo en el último byte para representarlo; manda `content_bits`.

### Vectores generados y verificados

| Vector | Bits parámetros / inner / contenido | `content_hex` |
|---|---:|---|
| `LoginID=""`, `ClientName=""` | 2 / 17 / **27** | `8A 80 09 00` |
| `LoginID="123"`, `ClientName="Pablo"` | 146 / 169 / **187** | `4E 09 80 4B 04 12 00 00 00 C4 C8 CC 00 34 00 00 00 80 0A 13 63 7B 03 00` |
| `LoginID="123"`, `ClientName=""` | 66 / 81 / **91** | `8A 82 09 13 00 00 00 C4 C8 CC 00 00` |
| `LoginID="123"`, `ClientName="Árbol"` | 194 / 217 / **235** | `CE 0A 80 0B 05 12 00 00 00 C4 C8 CC 00 D4 FF FF FF 0F 06 90 03 10 03 78 03 60 03 00 00 00` |

`ExportClientSyncIdVectors.java` genera y vuelve a leer cada capa. Los cuatro vectores tienen `parameter_exact=true`, `inner_exact=true`, `content_exact=true`, `values_match=true` y `valid=true` en `client-sync-id-rpc-vector-validation.tsv`.

Los hex no incluyen el envelope del bunch, `ChSequence`, paquete UDP ni datagrama. Son contenido de ActorChannel ya abierto, en modo RepLayout; no vectores NetField.

## 3. Tabla RPC y canales

Todos estos RPC pertenecen al PC y usarían el **canal 1** del plan local. Todos son fiables. Los flags completos, thunks y validaciones están en `rpc-summary.tsv`.

| RPC | Handle | Dirección | Parámetros | Resultado nativo relevante |
|---|---:|---|---|---|
| `ClientHello` | 95 | C→S | 13 campos, `parms_size=0x70` | Contexto de login; no es parte de posesión |
| `ClientSyncID` | **96** | C→S | `LoginID`, `ClientName` | Handler `0x14175bec0`; ignora ambos argumentos |
| `ClientRestart` | **40** | S→C | `NewPawn: ObjectProperty(APawn)` | Thunk `0x143ba8250`; impl. `0x143869500` |
| `ServerAcknowledgePossession` | **66** | C→S | `P: ObjectProperty(APawn)` | Thunk `0x143bac3e0`; impl. `0x14387cab0` |
| `OnPossessToClient` | **128** | S→C | ninguno | Thunk `0x141ae8f00`; impl. vacía `0x140802e00` |
| `PossessToMyCharacter_Internal` | **132** | C→S | ninguno | Usa `PC+0x7d0 CurrentCharacter`; no crea el Pawn inicial |

`ClientRestart` no tiene validación de cliente. `ServerAcknowledgePossession` valida en `0x14387cb30` y rechaza un objeto con flag `0x10`. `OnPossessToClient` no tiene parámetros ni validación.

## 4. Orden de posesión demostrado y límites

### Base existente PC/PS

Se conserva el plan local ya investigado:

```text
PC4/canal 1
GameState2/canal 2
WorldSettings3/canal 3
PS6/canal 4: apertura
PS6/canal 4: Owner = PC4
PC4/canal 1: PlayerState = PS6
```

`Owner=PC` y el enlace posterior están respaldados por `analysis-actor-bootstrap/login-flow-research/INFORME.md`.

### Secuencia condicionada de restart

Cuando exista un Pawn real seleccionado y sus mappings sean resolubles:

1. Exportar/mapear la clase y el actor Pawn antes de una referencia RPC a ese actor.
2. Servidor→cliente: `ClientRestart(handle40, NewPawn)` en PC/canal 1.
3. El thunk `0x143ba8250` recibe el objeto y entra en `0x143869500`.
4. `0x143869500` limpia `AcknowledgedPawn`, llama al slot `+0x6b0` con `NewPawn` y después realiza los ajustes de vista/cámara.
5. Ese slot resuelve a `0x141775850`, que llama a `0x14387f920` y luego a `0x1435937d0`. Este último escribe `Controller+0x250 Pawn` antes de sus callbacks.
6. Si `PC+0x298 Player` es compatible con un local player, la parte final de `0x143869500` entra por el slot `+0xce0` en `0x143861730`. Este helper guarda `PC+0x2a0 AcknowledgedPawn` y llama a `0x143ba6380`.
7. `0x143ba6380` es el writer del ACK: resuelve el FName `ServerAcknowledgePossession` y ejecuta `ProcessEvent` con un único objeto. El cliente envía **handle66 por PC/canal 1**.
8. En servidor, `0x143bac3e0` valida y entra en `0x14387cab0`, que escribe `PC+0x2a0 = P`.

Por tanto, en el cliente el orden es **RPC `ClientRestart` → posesión local → RPC ACK**. El ACK no debe reenviarse artificialmente desde el servidor local: es una respuesta originada por el cliente.

### Qué no quedó demostrado

El writer público de `ClientRestart` es `0x143ba5780`. Sus únicos llamadores directos encontrados son `0x143869620` y `0x1438789f4`, cuerpos de corrección/reintento. Los cuerpos de posesión `0x141775850`, `0x14387f920` y `0x1435937d0` no llaman a ese writer.

No se encontró el disparador nativo de la **primera posesión normal**. La secuencia anterior es una reproducción condicionada del receptor, no una afirmación sobre el orden oficial completo del servidor original.

### `OnPossessToClient` y posesión del héroe

- Writer: `0x141ae0a50`, sin llamadores directos en `possession-writer-direct-callers.tsv`.
- Thunk: `0x141ae8f00`; slot `+0x1150` → stub vacío `0x140802e00`.
- No aparece en los nombres del PC BP ni del BattleGameMode BP extraídos.

No se le asigna una posición obligatoria en la secuencia mínima ni se usa como sustituto de `ClientRestart`.

`PossessToMyCharacter_Internal` es una ruta posterior distinta: `0x14176e1f0` toma `PC+0x7d0 CurrentCharacter` y llama a `0x143585320`. Exige que ese objeto runtime ya exista; no demuestra creación ni clase inicial.

El desglose ordenado está en `possession-order.tsv` y la resolución de FNames/writers en `fname-rpc-evidence.tsv`.

## 5. Pawn: clases recuperadas y límite actual

| Fuente | Campo | Valor/clase | Interpretación |
|---|---|---|---|
| `AGameModeBase` | `DefaultPawnClass` | `/Script/Engine.DefaultPawn` | Default nativo anterior a los BP |
| **`OP_GameModeBP` CDO** | `DefaultPawnClass` | **null**, índice objeto `0` | Anula explícitamente el default nativo |
| `OP_BattleGameModeBP` CDO | `DefaultPawnClass` | heredado | No aparece entre sus siete propiedades |
| `OP_GameMode_NewAgora` CDO | `DefaultPawnClass` | heredado | Sólo serializa `GameStateClass` |
| PC BP CDO | `OPSpectatorClass` | `/Game/InGame/Actors/BP_OPSpectator.BP_OPSpectator_C` | Clase concreta de espectador del PC |
| BattleGameMode CDO | `SpectatorClass` | `/Script/Overprime.OP_ReplayPawn` | Clase de espectador/replay del GameMode |
| PC nativo | `CurrentCharacter` | `PC+0x7d0`, objeto runtime | Pawn del héroe ya seleccionado/creado |
| PS CDO | `ControllingCharacter` | null, `PS+0x450` | No hay héroe inicial en el CDO |

El asset intermedio se extrajo del pak local. `OP_GameModeBP-CDO-properties.tsv` contiene `DefaultPawnClass`, tipo `ObjectProperty`, valor hexadecimal `00000000`; el parser consumió exactamente los 211 bytes del CDO sin resto.

Las dos clases de espectador son reales, pero su contexto no demuestra cuál se posee al entrar. La última comprobación de `SpawnOPSpectatorPawn` encontró su FName `0x1460abb98`, pero ninguna referencia de código fuera del inicializador; el PC BP tampoco contiene ese nombre.

**Límite:** la clase/path del primer Pawn y el canal de su actor quedan indeterminados. No se asigna un Pawn sintético ni se propone enviar posesión hasta cerrar esa ruta. La evidencia está en `pawn-class-evidence.tsv`.

## 6. Verificación

- Análisis estático con `analyzeHeadless`, proyecto `ghidra/parallel-project OverprimeParallel`, `-process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly`.
- Las decompilaciones citadas tienen estado `ok` en sus `summary.tsv`. Los thunks sin entrada `.pdata` se decompilaron por separado como funciones hoja.
- Tablas nativas exportadas: 196 pares de `AOP_PlayerController` y 135 de `APlayerController`.
- Cuatro vectores Ghidra generados y verificados con consumo exacto; resultado **4/4 válidos**.
- `OP_GameModeBP.uasset/.uexp`: índice y directorio del pak con SHA-1 coincidente, 135882 archivos; entradas `2261616` y `2261644`. La extracción usó los scripts Java originales del proyecto fuera de Ghidra durante un bloqueo temporal del proyecto; adaptador, clases e índices temporales fueron eliminados.
- Una exportación opcional con `DisassembleExactRange` agotó tiempo y no sustenta ninguna conclusión; se sustituyó por lecturas qword dirigidas.
- No se lanzó Paragon ni UI, no se descargó/instaló contenido y no se modificaron Rust ni `analysis-actor-bootstrap/INFORME.md`.
