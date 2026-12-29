# Flujo nativo de `AOP_PlayerController.ClientHello`

## Resultado

El flujo nativo queda localizado de extremo a extremo:

| Etapa | Dirección | Resultado |
|---|---:|---|
| Origen en cliente | `0x141772d70` | Prepara los valores y llama al emisor en `0x141773077` o `0x141773189` |
| Emisor generado | `0x141adebe0` | Copia los 12 argumentos a un bloque de `0x70` bytes, resuelve `ClientHello` por `FName` y ejecuta virtual `+0x220` |
| Thunk receptor | `0x141ae4160` | Lee los 12 argumentos en orden y llama a `Validate`/`Implementation` |
| Vtable nativa de `AOP_PlayerController` | `0x144bbf7b0` | Escrita por el constructor `0x1417510e0` en el offset cero del objeto |
| `ClientHello_Validate` | `0x140802f70` | `mov al,1; ret`; acepta siempre |
| `ClientHello_Implementation` | `0x14175ade0` | Implementación nativa completa |
| Respuesta en la rama normal | `0x141ae0320` | Emite `HadServerRevisionCheck`, llamada desde `0x14175be1a` |
| Struct `ResponseClientHello` | descriptor `0x145d792f0` | Tamaño `0x48`, alineación 8; es el argumento `InServerData` de la respuesta |

Evidencias principales: `decompiled-client-hello-origin/141772d70.c`, `decompiled-client-hello-sender/141adebe0.c`, `name-initializers-and-handler-prologue.instructions.tsv:46-47`, `decompiled-handlers-and-response/14175ade0.c` y `decompiled-response-flow/141ae0320.c`.

## 1. Emisor y construcción del bloque de parámetros

`0x141adebe0` recibe exactamente 13 parámetros incluyendo `this`: el controlador y los 12 argumentos reflejados. Copia cada `FString`, cada entero, el bool y el enum a sus posiciones y termina con:

```text
UFunction = FUN_141f6db20(this, FName_ClientHello)
this->vtable[0x220](this, UFunction, &Parms)
```

La referencia de emisión es `0x141adedca`, que lee el `FName` global `0x1460ab830`; las referencias completas están en `client-hello-name-and-cache-references.tsv`.

El bloque construido por el emisor tiene este layout, confirmado por las copias de `0x141adebe0` y por el thunk receptor:

| Orden | Offset | Tamaño | Argumento | Tipo nativo |
|---:|---:|---:|---|---|
| 0 | `0x00` | `0x10` | `ClientVersion` | `FString` |
| 1 | `0x10` | `0x10` | `ClientName` | `FString` |
| 2 | `0x20` | `0x10` | `LoginID` | `FString` |
| 3 | `0x30` | 4 | `ClientToken` | `int32` |
| 4 | `0x34` | 1 | `IsAnonymousMode` | `bool` |
| 5 | `0x38` | `0x10` | `MachineID` | `FString` |
| 6 | `0x48` | 1 | `InCurrentBuildConfig` | enum, almacenamiento byte |
| 7 | `0x4c` | 4 | `MyMMR` | `int32` |
| 8 | `0x50` | 4 | `MyRankTier` | `int32` |
| 9 | `0x54` | 4 | `PrevSeasonTier` | `int32` |
| 10 | `0x58` | 4 | `CommunityLevel` | `int32` |
| 11 | `0x60` | `0x10` | `InClientRevision` | `FString` |

`parms_size = 0x70`; los huecos son alineamiento. El descriptor auxiliar `UnderlyingType` no es un argumento. El descriptor genérico bool guarda `field_size=1` y el dato auxiliar `0x70`; el offset real `0x34` se desprende de las copias concretas del emisor y del bloque contiguo, no de interpretar ese auxiliar como un desplazamiento de byte.

## 2. Origen y valores de los 12 argumentos

`FindDirectCalls` encuentra dos llamadores del emisor, ambos dentro de `0x141772d70`: `0x141773077` y `0x141773189` (`client-hello-sender-direct-callers.tsv:3-4`). Ya no es necesario atribuir el envío exclusivamente a Blueprint: existe una ruta nativa directa.

### Valores comunes a las dos rutas

| Argumento | Origen demostrado |
|---|---|
| `ClientVersion` | `0x141a544d0` parte de `"0.1.1"`. Cuando pasa su guard del objeto global almacenado en `0x1460a3d40` y entra en `0x14191ce30`, selecciona el `FString` de ese objeto en `+0x488` si `Num>1`; en caso contrario conserva el fallback (`final-links.instructions.tsv:81-103`) |
| `ClientToken` | **1** |
| `IsAnonymousMode` | **false / 0** |
| `MachineID` | `0x141a56710`: formatea el valor de 16 bytes devuelto por `0x141c69220`, después elimina `"-"` del texto |
| `InCurrentBuildConfig` | byte de `OP_GameInstance+0x4c8`; la clase se comprueba con el getter `0x141b559b0` |
| `MyMMR` | `AOP_PlayerState+0x340`, cargado desde el campo `+0x18` del registro actual encontrado por `0x1414e0af0` |
| `MyRankTier` | `AOP_PlayerState+0x750`, cargado desde el campo `+0x08` del registro actual encontrado por `0x1414e0af0` |
| `PrevSeasonTier` | `AOP_PlayerState+0x754`, cargado desde el campo `+0x08` del registro previo encontrado por `0x1414e0bd0` |
| `InClientRevision` | **FString vacío** en las dos llamadas |

Los registros de rango se buscan en un array con entradas de `0x48` bytes. Si no se encuentra una coincidencia se usa el valor construido por `0x1414cf3d0`; sus números concretos dependen del estado runtime.

### Dos rutas de identidad

Sea `I` el objeto obtenido mediante `0x140b1c200(0x14153d070(PC))`, y `id = FUN_141c56030(I+0x30)`.

- Si `id.Num < 2`, `0x141772d70` sustituye `id` por el nombre obtenido de `AOP_PlayerState` mediante `0x1438a7d60`. En la llamada de `0x141773077`, `ClientName` y `LoginID` reciben ese mismo texto y `CommunityLevel=0`.
- En la otra rama, la llamada de `0x141773189` usa `ClientName=I+0x48`, `LoginID=FUN_141c56030(I+0x30)` y `CommunityLevel=*(int32*)(I+0x80)`.

Evidencia: `decompiled-client-hello-origin/141772d70.c:69-85,110-162`, `decompiled-value-helpers/141a544d0.c`, `141a56710.c`, `1414e0af0.c`, `1414e0bd0.c` y `value-helper-strings.tsv`.

Los valores runtime de identidad, GUID de máquina, configuración, MMR y rangos no son literales recuperables del ejecutable.

## 3. Serialización de red

El emisor generado no copia los `0x70` bytes directamente al datagrama. Entrega el bloque a `ProcessEvent` mediante el virtual `+0x220`; la capa RPC serializa las propiedades de la `UFunction`.

Para la rama RepLayout ya identificada en el proyecto:

```text
ActorContentBlock / RPC
    handle ClientHello = 95
    packed(M)                 // bits del parameterPayload
    parameterPayload          // propiedades en el orden de la tabla anterior
```

El máximo conocido para el PlayerController BP es 212. El descriptor tiene flags `0x80220cc0`: RPC de servidor y fiable. Ninguna propiedad de argumento tiene el flag `0x20000`; en la rama RepLayout normal cada propiedad lleva su bit de presencia y el valor sólo se serializa cuando corresponde. El receptor inicializa el almacenamiento antes de aplicar los valores presentes. Evidencia del mecanismo general: `../../rpc-research/decompiled-rpc-writer/1438e04f0.c:30-75` y `../../rpc-research/decompiled-core/1438db130.c:84-177`.

Los valores presentes usan los serializadores de sus propiedades:

- `FString`: entero con signo de 32 bits; cero para vacío, positivo para caracteres ANSI incluyendo NUL, negativo para UTF-16LE cuyo valor absoluto incluye NUL. Los bits son consecutivos, sin alineamiento a byte.
- `int32`: 32 bits little-endian cuando el valor está presente (`../../component-research/decompiled-int-serialize-leaf/141f54fe0.c`).
- `IsAnonymousMode`: **1 bit** cuando está presente. `0x141f51cc0` calcula el bool, pone el resultado en un byte temporal y llama al virtual de archive `+0x158` con `R8D=1` (`final-links.instructions.tsv:5-16`).
- `InCurrentBuildConfig`: enum `EBuildConfig`, con `Debug=0`, `Development=1`, `Test=2`, `Shipping=3`, `Editor=4`, `Others=5` (`build-config-enum-entries.tsv`). `FEnumProperty` limita el ancho por almacenamiento y máximo (`../../decompiled-property-serializers/141e37e90.c`); para máximo 5 usa **3 bits** cuando está presente.
- `UStrProperty+0x98 = 0x141f51f00`, slot `0x144f387d8` (`string-bool-net-serializer-slots.tsv`).

El thunk `0x141ae4160` consume los 12 en el mismo orden lógico: cinco `FString` en las posiciones 0,1,2,5,11; cuatro `int32` en 7,8,9,10; token `int32`; bool; y enum byte. No añade un campo nativo propio al payload.

En RepLayout normal, el tamaño del `parameterPayload` es:

```text
12 bits de presencia
+ suma de los valores presentes:
    FString  = 32 bits de longitud + datos (8/16 bits por carácter según el signo)
    int32    = 32 bits
    bool     = 1 bit
    enum     = 3 bits
```

Si los 12 están presentes, la parte fija suma **336 bits**, más los caracteres incluyendo NUL de las cinco cadenas. Los valores por defecto pueden quedar representados únicamente por `present=0`; por ejemplo, `IsAnonymousMode=false` e `InClientRevision=""` no requieren su valor en esa rama.

## 4. Vtable, `Validate` e `Implementation`

La cadena concreta para localizar la vtable es:

```text
AOP_PlayerController class getter 0x141adcbd0
  -> constructor helper 0x141addb10
  -> salto a 0x1417510e0
  -> [objeto+0] = 0x144bbf7b0
```

La escritura aparece en `0x1417510fa-0x141751101` (evidencia previa `../../login-id-research/decompiled-id-writer-candidates/1417510e0.instructions.tsv:11-12`); el salto del helper al constructor está en `class-constructor-thunk.instructions.tsv:2-8`.

Por tanto:

```text
0x144bbf7b0 + 0x1048 = 0x144bc07f8 -> 0x140802f70  Validate
0x144bbf7b0 + 0x1050 = 0x144bc0800 -> 0x14175ade0  Implementation
```

Los punteros están exportados en `vtable-and-function-descriptors.tsv:2-3`. `Validate` no inspecciona ningún argumento: sus dos únicas instrucciones son `MOV AL,1` y `RET`.

`Implementation` comprueba primero que el `GameState` sea `AOP_GameState`. En la rama normal:

- usa `LoginID`, `MachineID` e `InCurrentBuildConfig` en registros/mapas de la sesión;
- propaga `ClientName` e `LoginID` al `AOP_PlayerState`;
- escribe `MyRankTier` en `PS+0x750`, `PrevSeasonTier` en `PS+0x754`, `IsAnonymousMode` en `PS+0x338` y `CommunityLevel` en `PS+0x344`;
- compara `ClientVersion` con la versión del servidor y fija `PC+0x579=1` si coinciden o `0` si difieren, además de emitir los mensajes correspondientes;
- construye y envía la respuesta en `0x14175bdfa-0x14175be1a`.

El desensamblado lineal no contiene lecturas de las posiciones de pila de `ClientToken`, `MyMMR` ni `InClientRevision` (`client-hello-implementation.instructions.tsv`). Esos tres argumentos se reciben, pero esta implementación no los utiliza. Las validaciones semánticas posteriores están dentro de `Implementation`; la salida anticipada por estado `ERS_ENDING`, registro ausente o baneo no pasa por la llamada de respuesta.

## 5. `ResponseClientHello` y RPC de respuesta

La referencia UTF-16 `0x144c1c240` conduce al registro de un **struct nativo**, no de una `UFunction`. Su getter `0x141a99210` usa `0x141f6b210`, con tamaño `0x48`, alineación 8 y outer obtenido por `0x141c1e4a0` (`UOPRoundHandlerComponent`). El C++ struct ops `0x141a912c0` también registra tamaño `0x48` y alineación 8.

La respuesta de red sí es una RPC de `AOP_PlayerController`:

```text
HadServerRevisionCheck
UFunction descriptor: 0x145d90630
handle estático: 113
flags: 0x1020cc0 (cliente, fiable)
parms_size: 0x60
emisor nativo: 0x141ae0320
```

Sus tres argumentos efectivos están en `had-server-revision-check-properties.tsv`:

| Orden | Offset | Nombre | Tipo |
|---:|---:|---|---|
| 0 | `0x00` | `InServerRevision` | `FString` |
| 1 | `0x10` | `InServerRoundStatus` | enum byte |
| 2 | `0x18` | `InServerData` | struct `ResponseClientHello`, tamaño `0x48` |

El cuarto descriptor es el `UnderlyingType` auxiliar del enum. `0x141ae0320` copia los tres argumentos y ejecuta el virtual `+0x220` con el `FName` cuyo inicializador está en `0x14067b9c0`; el literal decodificado es `HadServerRevisionCheck`.

### Campos de `ResponseClientHello`

`response-client-hello-properties.tsv` contiene 12 descriptores: 7 miembros y 5 subpropiedades de arrays/enums:

| Offset | Miembro | Tipo/origen en `0x141761fe0` |
|---:|---|---|
| `0x00` | `RespawnTimers` | array rellenado por la operación iniciada con `0x141704ba0` |
| `0x10` | `PreviousPlayerInfos` | array reconstruido desde `GameState+0x238/+0x240`; cada elemento ocupa `0x50` bytes |
| `0x20` | `ARAMSelectables` | array rellenado por el virtual `+0x408` del componente en `PC+0x628` |
| `0x30` | `RejoinStatus` | byte procedente de `PC+0x600` |
| `0x31` | `GamePauseState` | byte en el objeto `GameState+0x280`, offset `+0x198` |
| `0x38` | `Pauser` | objeto en ese mismo objeto, offset `+0x190` |
| `0x40` | `PausedSince` | float en ese mismo objeto, offset `+0x1a0` |

Los otros descriptores son el elemento interno de cada array y dos `UnderlyingType`. `0x141ade660` realiza la copia profunda del struct para la RPC.

`InServerRevision` es una copia del `FString` en el campo `+0x478` del objeto global almacenado en `0x1460a3d40` (`0x14191dad0`, instrucciones en `final-links.instructions.tsv:117-148`) e `InServerRoundStatus` del byte `+0x1f8` del objeto en `GameState+0x280`. Los arrays, estados de rejoin/pausa y marcas de tiempo son datos runtime, no constantes del binario.

## 6. Qué falta

- No hay valores literales para identidad de cuenta, MachineID, build config, MMR/rangos ni para los arrays/estados de la respuesta; sus fuentes y offsets quedan indicados arriba.
- El texto de `ClientVersion` tiene dos fuentes cerradas cuando se ejecuta el selector: el `FString` global en el campo `+0x488` si contiene texto, o el fallback `"0.1.1"`; el contenido runtime del override global no es un literal del ejecutable.
- La descripción de bits de presencia corresponde a RepLayout normal. El modo NetField tiene otro envelope de parámetros y no se ha generado un datagrama sintético para ninguno de los dos modos.
- No se han cerrado aquí los esquemas internos de los elementos de `RespawnTimers`, `PreviousPlayerInfos` y `ARAMSelectables`; sí están cerrados sus offsets como arrays, el stride `0x50` de `PreviousPlayerInfos` y la copia profunda de la respuesta.

## Verificación y alcance

Todos los análisis nuevos usaron `analyzeHeadless -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly` sobre `ghidra/parallel-project/OverprimeParallel`. Los `summary.tsv` de las carpetas `decompiled-*` registran **26/26 decompilaciones `ok`**, sin entradas `decompilation_failed`, `function_not_found` ni `invalid_address`. `DisassembleRestrictedRanges.java` se compiló y ejecutó con Ghidra para limitar el desensamblado a rangos concretos.

No se ejecutó Paragon ni UI, no se descargó/instaló software y no se creó una sonda Rust. Las evidencias nuevas y este informe están únicamente en `analysis-actor-bootstrap/client-hello-research/agent-native/`; no se modificó Rust ni `analysis-actor-bootstrap/INFORME.md`.
