# Cierre del trigger de posesión y del default de héroe

## Resultado

Los dos enlaces de la sección 7 anterior quedan cerrados para el **tutorial inicial local**:

1. El llamador nativo es **`0x141861530`**. Lee `OPTutorialManager.DefaultHeroID[stage]`, emite selección de héroe/skin, `JoinBattle(0,0)` y después llama a `PossessToMyCharacter`. No hace falta una llamada Blueprint para explicar esta ruta.
2. La selección se aplica mediante los handlers `SelectHero` y `SelectHeroSkin`, que terminan en las implementaciones `0x1417aa360` y `0x1417aa2c0`. Para `stage=1`, la secuencia de escritura es:

```text
PS+0x5cc SelectedHeroID      = 1002
PS+0x5dc bIsHeroLockIn       = true
PS+0x5d4 SelectedHeroSkinID  = 1002006
```

`SelectHero(...,true)` calcula primero una skin default; el `SelectHeroSkin(1002006)` emitido después sobrescribe `PS+0x5d4` con la skin explícita.

El orden de emisión y las escrituras son hechos estáticos. El estado final de una sesión runtime queda condicionado a que esos handlers se ejecuten en el orden emitido; no se capturó tráfico ni se lanzó el cliente.

La comparación de los cuatro llamadores está en `caller-comparison.tsv`; la cadena completa del setter está en `default-hero-setter-chain.tsv`.

## 1. Entrada inicial y llamador de posesión

### Entrada por temporizador

La ruta demostrada es:

```text
0x14168c060
  cuando vence el temporizador +0x1a4
  -> obtiene el OP_PlayerController local
  -> 0x1417652e0
  -> 0x1415ccb00
  -> 0x141861530(manager, PC)
```

Evidencia:

- `decompiled-trigger-entry-and-possess/14168c060.c:42-58` comprueba el temporizador y llama a `0x1417652e0`.
- `decompiled-trigger-entry-and-possess/1417652e0.c:21-24` ejecuta la guarda especial; si devuelve cero usa el `ClientHello` genérico.
- `decompiled-tutorial-initial-chain/1415ccb00.c:14-32` exige:
  - `param_1+0x251 == 1`;
  - el virtual `PC+0x6c8` distinto de cero;
  - un `OPTutorialManager` con `manager+0x823 == 'd'`;
  - `manager+0x934 != -1`.
- El slot `PC+0x6c8` resuelve a `0x143877870` (`can-restart-vtable-slot.tsv`); su cuerpo depende de `PC+0x554` y `0x14339d740` (`decompiled-can-restart-guard/143877870.c`).

Cuando esas guardas se cumplen, `0x1415ccb00` llama a `0x141861530` en `:30` y devuelve true. Éste es el último call site previo verificado; no se le asigna un nombre de evento no demostrado.

### Orden dentro de `0x141861530`

El cuerpo exportado en `decompiled-tutorial-initial-chain/141861530.c` ejecuta:

```text
stage = manager+0x934
entry = DefaultHeroID[stage]              // mapa manager+0x80
row   = 0x141532890(heroData, entry)

0x141772d70(PC)                            // origen de ClientHello
0x141ae14d0(PC, row[1], true)              // SelectHero
0x141ae1520(PC, row[0])                    // SelectHeroSkin
0x1417aa470(PS, 1)                         // equipo, PS+0x42a
0x141ae0860(PC, false, false)              // JoinBattle
... configuración de tutorial ...
0x14176e0f0(PC)                            // PossessToMyCharacter
```

Call sites exactos: lookup `:59-61`, selección `:63-64`, equipo `:65-74`, JoinBattle `:75` y posesión `:246`.

Los FNames de los writers se decodificaron con Ghidra:

| Writer | FName | Handle |
|---|---|---:|
| `0x141ae14d0` | `SelectHero` | 157 |
| `0x141ae1520` | `SelectHeroSkin` | 158 |
| `0x141ae0860` | `JoinBattle` | 122 |
| `0x141ae0db0`, llamado por `0x14176e0f0` si no es espectador | `PossessToMyCharacter_Internal` | 132 |

Fuentes: `writer-fnames.tsv`, `decompiled-writer-fname-inits/`, `decompiled-trigger-entry-and-possess/14176e0f0.c` y `141ae0db0.c`.

Por tanto, el enlace abierto «qué llama a PossessToMyCharacter después del JoinBattle inicial» se cierra con una llamada nativa en el mismo cuerpo `0x141861530`. No es una transición inferida desde la cercanía de funciones.

## 2. Aplicación de `DefaultHeroID[1]=1002006`

### Del mapa a la fila

`0x141861530` usa `manager+0x934` como clave del mapa en `manager+0x80`. La configuración del asset ya extraído fija:

```text
DefaultHeroID[1] -> FName índice 35 -> "1002006"
```

Fuentes:

- `analysis-actor-bootstrap/possession-research/agent-pawn-class/OPTutorialManagerBP-CDO-properties.tsv:2`.
- `analysis-actor-bootstrap/possession-research/agent-pawn-class/OPTutorialManagerBP-names.tsv:37`.

`0x141532890` busca esa clave y devuelve el objeto de fila. El llamador usa `row[1]` como HeroID y `row[0]` como SkinID. La fila local de `DT_HeroSkin` contiene:

```text
SkinID      = 1002006
HeroGroupID = 1002
HeroBP      = Hero_Twinblast_0301
```

Fuente: `analysis-lobby-data/agent-hero-catalog/hero-skin/selected-rows.tsv:67-70`.

### Setter de HeroID y lock-in

La cadena de `SelectHero` es:

```text
0x141ae14d0(PC, HeroID, true)
  -> thunk SelectHero 0x141aeac70
  -> PC+0x1100 = 0x141771fe0
  -> 0x1417aa070(PS, HeroID, true, 0)
  -> 0x141af1d10(PS, HeroID, true)
  -> receptor SetSelectedHero_S2AC 0x141af5330
  -> PS+0x7f0 = 0x1417aa360
```

La implementación `0x1417aa360` escribe literalmente (`decompiled-selected-hero-implementations/1417aa360.c`):

```c
PS->SelectedHeroID;       // +0x5cc = param_2
PS->bIsHeroLockIn;        // +0x5dc = param_3
if (param_3) {
    PS->SelectedHeroSkinID = GetDefaultSkin(HeroID); // +0x5d4 provisional
}
```

Las líneas exactas son `:23-39`. El booleano es el mismo campo que devuelve `IsHeroLockIn`; no se deriva del setter de equipo.

### Setter de skin

La cadena de `SelectHeroSkin` es:

```text
0x141ae1520(PC, SkinID)
  -> thunk SelectHeroSkin 0x141aead40
  -> PC+0x10f8 = 0x141771f30
  -> 0x1417aa2b0(PS, SkinID)
  -> receptor SetSelectedHeroSkin_S2AC 0x141af52a0
  -> PS+0x7e8 = 0x1417aa2c0
```

`0x1417aa2c0` escribe directamente `PS+0x5d4 = param_2` en `:19`.

Como `SelectHeroSkin(1002006)` se emite después de `SelectHero(1002,true)`, la escritura explícita de skin sustituye la default calculada por el primer handler. Esto cierra el setter para los tres campos solicitados.

### Qué no hace el setter

`0x1417aa470(PS,1)` escribe `PS+0x42a`, el equipo. No escribe `SelectedHeroID`, `SelectedHeroSkinID` ni `bIsHeroLockIn` (`decompiled-tutorial-initial-chain/1417aa470.c:18`).

## 3. Contraste con los otros tres llamadores

| Caller | Orden verificado | Diferencia relevante |
|---|---|---|
| **`0x141861530`** | selección → JoinBattle `:75` → configuración tutorial → Possess `:246` | Lee `DefaultHeroID[stage]`; no emite `SetTraining` |
| **`0x14183db30`** | selección `:344-347` → JoinBattle `:349` → Possess `:350` | No lee el mapa del manager; emite `SetTraining` en `:346` |
| **`0x1418e26d0`** | selección `:357-360` → JoinBattle `:380` → Possess `:381` | Emite `SetTraining` en `:359` |
| **`0x1418e3180`** | selección `:288-291` → JoinBattle `:311` → Possess `:312` | Emite `SetTraining` en `:290` |

Los cuatro llamadores son caminos nativos posteriores a selección/JoinBattle; para el default automático del tutorial, el que aporta el origen del dato y la entrada por guarda es `0x141861530`.

El writer `0x141af1d60`, presente en los otros tres cuerpos, se identificó expresamente como **`SetTraining`**, no como `SetHeroIDs_C2S`:

- FName UTF-16 `SetTraining` en `writer-fnames.tsv:9`.
- `AOP_PlayerState.SetTraining` tiene handle 93 y flags `0x220cc0` en `analysis-actor-bootstrap/player-state-research/ps-native-handle-map.tsv:95`.

No se le atribuye una escritura adicional sin analizar su handler; no es necesario para cerrar la ruta automática `0x141861530`, que no lo llama.

## 4. Hechos, inferencia acotada y límites

### Hechos

1. La entrada por temporizador puede llegar a `0x141861530` mediante los call sites citados.
2. `0x141861530` lee el mapa de defaults por stage y emite SelectHero, SelectHeroSkin, JoinBattle y PossessToMyCharacter en ese orden.
3. `0x1417aa360` escribe `PS+0x5cc` y `PS+0x5dc`; `0x1417aa2c0` escribe `PS+0x5d4`.
4. `0x14183db30`, `0x1418e26d0` y `0x1418e3180` también emiten JoinBattle antes de PossessToMyCharacter.
5. No se necesita invocar Blueprint para completar la cadena nativa del tutorial.

### Inferencia acotada

Si los handlers procesan los mensajes en el orden emitido, el estado resultante para stage 1 es `SelectedHeroID=1002`, `SelectedHeroSkinID=1002006`, `bIsHeroLockIn=true`. Esta es una composición de escrituras demostradas, no una captura runtime.

Los flags recuperados son `0x220cc0` para SelectHero/SelectHeroSkin y `0x84220cc0` para JoinBattle/PossessToMyCharacter_Internal. Se conserva el orden de emisión como hecho; no se añade una garantía de procesamiento de los mensajes no demostrada en esta pasada.

### Límite restante y rangos concretos

La evidencia no elige cuál de `0x1418e26d0` o `0x1418e3180` usaría una sesión **dedicated** concreta. Los últimos cuerpos verificados son:

```text
0x1418e26d0–0x1418e3176
0x1418e3180–0x1418e38f1
```

Ambos llegan al mismo orden de emisión. Atribuir uno a una sesión dedicated requeriría resolver su callback de entrada o una captura; no se inventa esa transición. Este límite no reabre el origen ni el setter del tutorial local.

## 5. Verificación y alcance

- Todas las exportaciones nuevas usaron `analyzeHeadless -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly` sobre `OverprimeParallel`.
- Los `summary.tsv` de las exportaciones PE tienen estado `ok`; las funciones hoja tienen `// Status: ok` en sus `.c`.
- Se reutilizaron únicamente assets locales ya extraídos para la correspondencia `DefaultHeroID[1]` y la fila de skin. No se descargó contenido ni se usó otro programa de reversing.
- No se lanzó Paragon/UI, no se modificó producción, el proyecto Ghidra ni `analysis-actor-bootstrap/INFORME.md`.
- Todos los resultados nuevos están bajo `analysis-actor-bootstrap/possession-research/agent-possession-trigger/`.
