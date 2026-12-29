# Handles RepLayout de UOPRoundHandlerComponent

## Resultado

Para esta build, la reconstrucción estática del cache produce:

| Campo | Handle decimal | Handle hex | `SerializeInt` max |
|---|---:|---:|---:|
| `UOPRoundHandlerComponent.RoundStatus` | **3** | **0x03** | 27 |
| `UOPRoundHandlerComponent.BroadcastSelectPositionPhaseStart` | **17** | **0x11** | 27 |

`RoundStatus` no usa el índice 7 de su descriptor: es la segunda propiedad replicada propia, con índice local 1 y base heredada 2. La RPC no usa el índice 6 del getter: es la sexta función de red propia ordenada por nombre, índice 5, detrás de diez propiedades propias.

El mapa completo está en `round-handle-map.tsv`; las comprobaciones numéricas, todas satisfactorias, en `handle-validation.tsv`.

## Algoritmo demostrado

La asignación está en `0x141e2f790` (`decompiled-cache/141e2f790.c`):

1. Si existe clase padre en `UClass+0x40`, construye primero su cache, lo enlaza en `cache+8` y fija `BaseHandle = parent.BaseHandle + parent.FieldCount` (`:88-93`).
2. Añade las propiedades propias. Para cada entrada de 0x20 bytes calcula `handle = BaseHandle + FieldCount`, incrementa `FieldCount` y guarda el resultado en `entry+0x10` (`:173-190`). El tipo de entrada es 0.
3. Añade después las funciones propias, con la misma fórmula y tipo de entrada 1 (`:194-260`, especialmente `:238-259`).
4. El receptor localiza una entrada con `BaseHandle <= H < BaseHandle + FieldCount` y sigue `cache+8` para los handles heredados; esto cierra la interpretación del algoritmo.

`0x141e1cda0` prepara las listas de `UClass` (`decompiled-class-cache/141e1cda0.c`):

- Copia las propiedades del padre a la lista acumulada y marca el inicio de las propias (`:47-73`).
- Filtra propiedades propias con `property+0x40 & 0x20` (`CPF_Net`) y comprueba su propietario (`:83-111`).
- Ordena esas propiedades por offset y, en empates, por nombre mediante `0x141e05780`; después las añade a la lista de clase (`:144-174`). El comparador está en `decompiled-class-cache/141e05780.c:93-118`.
- Filtra funciones con flag `0x40` y sin superfunción (`:121-143`) y las ordena por el nombre en `function+0x18` mediante `0x141e05bc0` (`:184-187`; comparador en `decompiled-order/141e05bc0.c:89-114`).
- Una propiedad con `ArrayDim > 1` aparece repetida en la lista intermedia, pero `0x141e2f790` crea una sola entrada de cache y avanza por `ArrayDim` (`decompiled-cache/141e2f790.c:184-192`). Los arrays no multiplican handles.

Para otra clase se necesitan su cadena de padres y las listas de propiedades/funciones ya registradas, o sus tablas estáticas equivalentes. Para los dos campos de este informe esas tablas están disponibles y no falta un valor runtime.

## Reconstrucción de la base y el orden

| Clase | Descriptores declarados | Propiedades con flag 0x20 | Funciones con flag 0x40 | Base | Total de campos |
|---|---:|---:|---:|---:|---:|
| `UObject` | 0 propiedades, 1 función | 0 | 0 | 0 | 0 |
| `UActorComponent` | 19 propiedades, 26 funciones | 2 | 0 | 0 | 2 |
| `UOPRoundHandlerComponent` | 33 propiedades, 43 funciones | 10 | 14 | 2 | 24 |

La única función declarada por `UObject`, `ExecuteUbergraph`, tiene flags `0x8020800`, sin `0x40` (`uobject-static-functions.tsv`). El padre aporta `bIsActive` y `bReplicates`; sus 26 funciones no tienen el flag de red (`parent-static-functions.tsv`). Por tanto la base de `UOPRoundHandlerComponent` es exactamente 2.

Las diez propiedades propias, ya ordenadas, empiezan así:

```text
local 0, handle 2: RoundStartTimerCountdown (offset 0x188)
local 1, handle 3: RoundStatus              (offset 0x1f8)
local 2, handle 4: DesiredPlayersNum        (offset 0x1f9)
...
local 9, handle 11: DraftStateInfo          (offset 0x2a0)
```

Después aparecen las catorce funciones. Las seis primeras son:

```text
índice función 0, handle 12: BroadcastAddPlayerName
índice función 1, handle 13: BroadcastBanPickPhaseEnd
índice función 2, handle 14: BroadcastBanPickPhaseStart
índice función 3, handle 15: BroadcastDefaultSpell
índice función 4, handle 16: BroadcastPauseStatus_S2C_Reliable
índice función 5, handle 17: BroadcastSelectPositionPhaseStart
```

Por tanto:

```text
RoundStatus = 2 + 1 = 3
BroadcastSelectPositionPhaseStart = 2 + 10 + 5 = 17
SerializeIntMax = BaseHandle + FieldCount + 1 = 2 + 24 + 1 = 27
```

La tabla estática de funciones tiene registros de 0x50 bytes: nombre en `+0x10`, flags en `+0x40`, super-getter en `+8`. Todos los campos seleccionados tienen super-getter cero. Evidencia: `round-handler-static-functions.tsv`, `parent-static-functions.tsv`, `round-properties.tsv` y `parent-properties.tsv`.

## Relación con los comandos RepLayout de 0x20 bytes

Los comandos de layout y las entradas del cache de campos son estructuras distintas, aunque ambas midan 0x20 bytes.

- `0x1438d4740` construye el layout de clase a partir de la lista acumulada de propiedades, incluida la herencia; no añade funciones RPC (`decompiled-layout-order/1438d4740.c:128-143,236-256`).
- `0x1438d5900` construye el layout de una función recorriendo sus parámetros (`decompiled-builders/1438d5900.c:47-123`).
- `0x1438ba9d0` expande recursivamente arrays/estructuras. Las ramas de array añaden sus comandos internos y un comando especial tipo 1; `0x1438bb080` ordena los miembros de estructura por offset/nombre antes de expandirlos (`decompiled-cache/1438ba9d0.c:35-110`, `decompiled-layout-order/1438bb080.c:42-102`).
- Los comandos simples se crean en `0x1438c29d0` con tipo y offset según la propiedad (`decompiled-layout-order/1438c29d0.c:23-44`).
- Al final del builder de clase, el camino normal copia `cmd+0x0c` en `cmd+0x10` (`decompiled-layout-order/1438d4740.c:703-712`; también `decompiled-builders/1438d5900.c:139-146`). Ese valor pertenece a los offsets del comando; no es la asignación del handle de red.

El handle usado por `0x143597760` proviene de la entrada del cache construida por `0x141e2f790`. El índice de un comando RepLayout, el índice de descriptor y el offset de propiedad no deben sustituirlo.

## Verificación y límites

`BuildRoundHandleMap.java` reproduce el algoritmo anterior directamente sobre la memoria del ejecutable en Ghidra. Comprueba los descriptores exactos `0x144e3e068` y `0x145dc98d0`, reconstruye la herencia y valida base 2, diez propiedades, catorce funciones, 24 campos, máximo 27 y los handles 3/17. Los cinco checks `expected_*` de `handle-validation.tsv` son `true`.

La validación es estática sobre esta build; no se capturó un bunch ni se ejecutó Paragon. No se calcularon los valores NetField de `metadata+0x14`, que son independientes de estos handles RepLayout.

Todo el análisis usó `analyzeHeadless -noanalysis -readOnly`. Las evidencias y scripts nuevos están bajo `analysis-actor-bootstrap/handle-research/`; no se modificaron Rust, el ejecutable ni `analysis-actor-bootstrap/INFORME.md`.
