# Guard de `JoinBattle` en `DraftMenu`

## Resultado

El guard de **visibilidad** del widget que recibe el click normal es:

```text
Cast<OP_GameState>(GetGameState()) válido
y Cast<OP_PlayerState>(GetPlayerController(...).PlayerState) válido
y OP_GameState.RoundHandlerComponent.RoundStatus == 90
y OP_PlayerState.IsHeroLockIn()
```

Con ese resultado, la continuación latent 15 ejecuta:

```text
true  -> button_joinbattlehandle.SetVisibility(Visible=0)
false -> button_joinbattlehandle.SetVisibility(Collapsed=1)
```

`90` es exactamente `ERoundStatus::ERS_ACTIVATED`, confirmado por la tabla nativa `0x144c50fa0` (`round-status-enum.tsv`). No es una comparación `>=80`; `Ready80` y `JoinProcess85` no cumplen el predicado.

El click normal tiene un guard distinto y mucho menor:

```text
PC = Cast<OP_PlayerController>(GetPlayerController(self, 0))
si el cast es válido:
    PC.JoinBattle(FromRespawn=False, InReConnected=False)
```

No lee `RoundStatus`, `LatestRoundState`, `RoundTime`, `IsHeroLockIn` ni el countdown. La llamada está en logical `3205..3243`, stored `3861..3903` (`ubergraph-instructions.tsv:444-466`). Los nombres de los dos booleanos corresponden a la firma RPC122 ya verificada en `analysis-actor-bootstrap/incoming-rpc-research/agent-battle-codecs/wire-format.tsv`.

## 1. Visibilidad, enabled y acción son tres aspectos distintos

| Aspecto | Objeto exacto | Resultado demostrado |
|---|---|---|
| Visibilidad inicial | `button_joinbattlehandle` | `Construct` lo pone `Collapsed=1` antes del delay (`ubergraph-instructions.tsv:418-422`). |
| Visibilidad tras delay | `button_joinbattlehandle` | Exige casts válidos, `RoundStatus==90` y `IsHeroLockIn`; entonces `Visible=0`, en otro caso `Collapsed=1`. |
| Enabled | `Bind_Button_JoinBattle` | La única escritura es `SetIsEnabled(False)` dentro de `DiableTestButtons_BP`, logical `11594..11631` (`ubergraph-instructions.tsv:1731-1737`). |
| Enabled del handle | `button_joinbattlehandle` | No hay ninguna llamada `SetIsEnabled` sobre este objeto en el asset. |
| Click normal | `button_joinbattlehandle` | Export32, `EntryPoint=3104`; sólo exige el cast de PC y llama `JoinBattle(False,False)`. |
| Click RejoinTest | `Bind_Button_RejoinTest` | Export28, `EntryPoint=5451`; salta a3648 y llama `JoinBattle(False,True)`, después `CloseMenuHandle(True)`. |

No existe `SetIsEnabled(True)` en el Ubergraph ni una comparación de fase asociada a enabled. Por tanto ninguna fase puede calificarse como “habilita” dentro de este asset: hay una deshabilitación explícita y separada, sin escritura de habilitación por fase. El valor enabled inicial/heredado de las clases base no se afirma a partir de este bytecode.

`DiableTestButtons_BP` también deshabilita los ForceStart, ChangeTeam y ChangeToSpectator. No se encontró una llamada interna a esa función en este Ubergraph; su export sí es invocable desde fuera.

## 2. Cuándo se evalúa la visibilidad

El único enlace interno demostrado a logical15 es el `Delay(0.2)` de `Construct`:

1. Export20 `Construct` tiene `EntryPoint=7850`, que salta a2834.
2. En logical2957 colapsa `button_joinbattlehandle`.
3. En logical2995 ejecuta `Delay` con float `0.2` y un `LatentActionInfo` de32 bytes.
4. El struct contiene `Linkage=15`, `ExecutionFunction=ExecuteUbergraph_DraftMenu` y `CallbackTarget=Self`.
5. La reanudación15 evalúa el guard de90+lock.

El orden del struct está verificado en memoria nativa: `Linkage+0`, `UUID+4`, `ExecutionFunction+8`, `CallbackTarget+16` (`latent-action-info-memory.tsv`). Los ocho enlaces latent del asset resuelven a instrucciones válidas (`graph-validation.tsv:4`). El delay fijo de0.2 no contiene ninguna lectura de `RoundTime` o `RoundStartTimerCountdown`.

`OnRoundStateChanged_BPNE` no tiene caso90: compara 0,10,20,30,50,70 y80. Tampoco escribe la visibilidad del handle. Por ello el predicado de fase está cerrado, pero no se afirma que cada transición replicada a90 vuelva a evaluarlo. Dentro del asset, el refresco demostrado es la continuación de `Construct+Delay(0.2)`; para que termine `Visible`, esa continuación debe ejecutarse cuando ya se cumplen90+lock.

## 3. Matriz por fase

La tabla completa, con enabled y click por separado, está en `round-status-matrix.tsv`.

| Fase | Visibilidad si se evalúa la continuación15 | `OnRoundStateChanged_BPNE` | Countdown |
|---|---|---|---|
| Waiting0 | Collapsed | Rama Waiting | No pasa el guard `LatestRoundState==10` |
| AllConnected10 | Collapsed | `PlayCount` | Si `RoundTime<=3`, `StartBoom` con el texto del tiempo |
| Picking50 | Collapsed | Rama Picking/ARAM | No pasa el guard10 |
| SelectSkin70 | Collapsed | Cierre del selector de skin | No pasa el guard10 |
| Ready80 | Collapsed | Animación `Bind_Battle_Ready` para no espectador | No pasa el guard10 |
| JoinProcess85 | Collapsed | Sin caso85 | No pasa el guard10 |
| Activated90 | Visible sólo con casts válidos+lock; en otro caso Collapsed | Sin caso90 | No pasa el guard10 |

En todas las filas, el handler del click normal conserva el mismo comportamiento si se invoca: cast de PC y `JoinBattle(False,False)`, sin guard de fase/countdown. La visibilidad determina la presentación normal del widget; el handler no vuelve a validar esa presentación.

### Ready80 y RejoinTest no son el mismo camino

La rama Ready80 reproduce `Bind_Battle_Ready` y termina con `PopExecutionFlow` en logical5450. La instrucción siguiente, logical5451 `Jump3648`, es el **EntryPoint del export28 RejoinTest**, no la continuación de Ready80. `thunk-entrypoints.tsv` fija ambos valores y evita interpretar el listado lineal como caída directa a `JoinBattle(False,True)`.

`OnDraftBanPickAllPhaseEnd_BP`, export19, entra en7855 y ejecuta lógica de equipo/animaciones. No contiene una llamada `JoinBattle`.

## 4. Countdown

`OnRoundTimerChanged_BPNE`, export27, entra en5456 y exige:

```text
LatestRoundState == 10
y RoundTime <= 3
```

Si ambas condiciones se cumplen, convierte `RoundTime` a texto y llama `DraftMenuNotify.StartBoom(text,False)`. En otro caso termina por flujo. No escribe visibilidad/enabled ni llama `JoinBattle` (`ubergraph-instructions.tsv:838-869`). El countdown no participa en ninguno de los tres guards de JoinBattle analizados.

## 5. Serialización y VM verificadas

Fuentes nativas obtenidas con Ghidra `-noanalysis -readOnly` sobre `OverprimeParallel`:

- `UStruct::Serialize`: `0x141e18b60`.
- `UFunction::Serialize`: `0x141e18770`.
- Cabecera/carga del script: `0x141f63db0` y `0x141f731f0`.
- Deserializador de expresiones: `0x141e19ae0`, slot `UFunction vtable+0x2c8`.
- `UObject::ProcessEvent`: `0x141f754e0`, slot `+0x220`.
- Dispatcher de handlers: tabla `0x146194490`; `ComputedJump` en `0x141f830f0` fija `Code=ScriptBase+EntryPoint`.
- `UnknownCode`: `0x141f87610`; los inicializadores rellenan la tabla y registran handlers individuales. `opcode_registrations.rs` recupera82 registros con índice y dirección, incluido el caso especial token0 con `XOR ECX,ECX`.

Layout del export1:

```text
export zero-based1, uexp start47
145 FProperty de nivel superior; Array/Enum contienen propiedades internas recursivas
properties_end          = 7766
logical_script_size     = 11820
stored_script_size      = 14848
script_start            = 7774 (relativo al export)
script_end              = 22622
tail                    = 12 bytes, FunctionFlags=0x00808001
```

Los operandos variables explican la diferencia stored/logical:

- `FFieldPath`: `path_count:u32`, `FName[8]*count`, `owner:FPackageIndex:u32`; en runtime se sustituye por8 bytes.
- `FName`:8 bytes almacenados,12 en runtime.
- Referencias de objeto/función:4 almacenados,8 en runtime.

Los saltos y EntryPoints usan offsets **lógicos**. `bytecode.rs` mantiene ambos cursores y resuelve `FFieldPath`, imports/exports y argumentos. El listado completo está en `ubergraph-instructions.tsv`; el mapa lógico→almacenado está en `ubergraph-offset-map.tsv`.

## 6. Verificación

`bash reproduce.sh` terminó correctamente y vuelve a generar las tablas usando sólo Rust std. Resultados:

- Script consumido exactamente: `14848/14848` stored y `11820/11820` logical;410 expresiones raíz.
- `32/32` EntryPoints de thunk son instrucciones válidas.
- `31/31` destinos `JumpIfNot` válidos.
- `26/26` destinos `Jump/PushExecutionFlow` válidos.
- `8/8` enlaces latent válidos.
- `16/16` destinos de casos y `8/8` finales de switch válidos.
- Enum nativo:85=`ERS_JOIN_PROCESS`,90=`ERS_ACTIVATED`, tabla cotejada en Ghidra y PE.
- Slate nativo: `Visible=0` y `Collapsed=1`, tabla `0x145182090` (`slate-visibility.tsv`).
- Handlers centrales y operandos cotejados con `decompiled-serialize-expr/`, `decompiled-used-handlers/`, `decompiled-additional-handlers/` y `native-opcode-evidence.tsv`.

La tabla de82 registros no pretende cubrir los256 tokens. Los tokens usados `0x04`, `0x20` y `0x30` no tienen registro recuperado en esa tabla; su gramática sí quedó cerrada por `SerializeExpr` y por el consumo exacto del script. Ningún opcode necesario para los guards queda sintácticamente indeterminado.

## 7. Reproducción

Desde este directorio:

```bash
bash reproduce.sh
```

El script compila en `.reproduce-bin/`, regenera propiedades, thunks, bytecode, registros nativos, mapas y validaciones, y borra los binarios al salir. No usa Cargo, dependencias, red, UI ni cliente. No se editó producción ni archivos de otros agentes y no se utilizó `server/target`.

Las decompilaciones se reproducen con el JDK indicado y, por ejemplo:

```bash
export JAVA_HOME='C:\Program Files\Android\openjdk\jdk-21.0.13.1'
"C:/Users/Pablo/ghidra_12.2_PUBLIC/support/analyzeHeadless.bat" \
  "C:/Users/Pablo/overprime-revival/ghidra/parallel-project" OverprimeParallel \
  -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly \
  -scriptPath "C:/Users/Pablo/overprime-revival/ghidra/scripts" \
  -postScript DecompilePeFunctionsAt \
  "C:/Users/Pablo/overprime-revival/analysis-match-start/agent-bots/matchmaking/round-handler/draft-menu-graph/decompiled-serialization" \
  141e18b60 141f63db0 141f731f0 141e18770
```

`NativeSearch.java` es la sonda propia para cadenas y referencias; las invocaciones completas quedan en los logs Ghidra conservados.

## 8. Límites concretos

1. No se ejecutó UI ni cliente. El guard y los caminos del grafo están cerrados por bytes y nativo; la apariencia visual end-to-end no se presenta como ejecutada.
2. El refresco por una transición a90 no se inventa: el asset sólo demuestra el enlace `Construct -> Delay -> EntryPoint15`, y `OnRoundStateChanged_BPNE` no tiene caso90.
3. No se afirma el valor enabled inicial/heredado; dentro de `DraftMenu` sólo hay deshabilitación explícita y ninguna habilitación por fase.
