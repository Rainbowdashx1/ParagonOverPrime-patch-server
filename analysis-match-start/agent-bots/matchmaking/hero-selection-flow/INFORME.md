# Flujo servidor de `SelectHero157` / `SelectHeroSkin158`

## Resultado

La replicación de PC/PS no basta para que `SelectHero157` avance. El handler exige además un `AOPGameState` válido con `RoundHandlerComponent` en `GameState+0x280`, un PS enlazado y válido, no espectador y no bloqueado, y un HeroID no nulo, no baneado y no duplicado según modo/equipo.

No hay una guarda `RoundStatus` en la admisión de `SelectHero157`. `Waiting(0)` puede aceptar la escritura/PS92, pero el evento posterior al lock `0x141676b60` no avanza en Waiting: exige `Picking(50)` o `Drafting(60)` para producir la transición normal de todos lockeados/countdown.

`SelectHeroSkin158` tiene muchas menos guardas: SkinID no nulo, PS válido y no espectador. No consulta RoundHandler, RoundStatus, equipo, lock previo ni catálogo de skins.

El camino nativo produce **PS92 para HeroID+lock** y **PS91 para skin explícita**. PS90 combinado no es equivalente: escribe HeroID+SkinID y fuerza lock=true, pero no calcula default ni emite los delegates de selección.

`JoinBattle122` no valida RoundStatus. Waiting no lo rechaza por sí mismo; el servidor exige lock-in y skin válida para spawn humano. El HadServerRevisionCheck inicial con Waiting tampoco ejecuta su rama automática de JoinBattle.

## 1. Regla implementable de inicialización

Para una selección VS_AI normal deben existir, como mínimo:

```text
World.GameState (AOPGameState válido)
  +0x238/+0x240 PlayerArray con los PS autoritativos
  +0x280 RoundHandlerComponent válido
  +0x368 HeroSelectionType coherente con el modo

RoundHandlerComponent
  +0x118 enlace a GameState
  +0x188 RoundStartTimerCountdown
  +0x1f8 RoundStatus: Waiting inicial; Picking=50 o Drafting=60 antes del lock normal
  +0x248 ServerBannedHeroList, vacío si no hay bans demostrados
  +0x2a8/+0x2b0 pending draft players cuando se use Drafting

PC
  +0x228 PlayerState válido y del tipo AOP_PlayerState

PS
  +0x42a TeamNum coherente
  +0x459 bIsSpectator=false para selección/spawn humano
  +0x5cc SelectedHeroID, preview inicial permitido
  +0x5d4 SelectedHeroSkinID, puede comenzar vacío
  +0x5dc bIsHeroLockIn=false antes de aceptar un nuevo SelectHero
  +0x22a bit 0x08 claro para humanos; el evento de readiness los distingue de bots
```

En Drafting, el array pending debe contener los jugadores previstos. Si comienza vacío, el primer lock puede satisfacer la condición de finalización de forma prematura. En Picking, un PlayerArray vacío puede hacer que la comprobación “todos los humanos lockeados” sea vacuamente verdadera; no representa una partida correctamente inicializada.

La lista completa de guardas está en `selection-rules.tsv`.

## 2. Condiciones exactas de `SelectHero157`

Cadena:

```text
RPC thunk 0x141aeac70
  -> PC virtual +0x1100
  -> 0x141771fe0(PC, HeroID, IsLockIn)
```

### 2.1 Objeto obligatorio `RoundHandlerComponent`

Antes de las comprobaciones de PS, `0x141771fe0` llama a `0x1416744e0`. Esa función:

1. obtiene `World+0x120`;
2. exige que sea del tipo identificado por `0x141ad0c00` (AOPGameState);
3. devuelve `GameState+0x280`.

La propiedad está identificada como `RoundHandlerComponent` en `op-game-state-properties.tsv:4`. Si el puntero es cero, selección termina sin PS92.

### 2.2 HeroID baneado

`0x1416747a0(RoundHandler)` copia el array en `RoundHandler+0x248`. La propiedad es `ServerBannedHeroList`. El handler recorre esos FName y rechaza si HeroID aparece en la lista.

No se inventaron bans: una lista vacía es el estado inicial neutro demostrado por ausencia de elementos.

### 2.3 PlayerState, spectator y lock previo

Después, `0x141771fe0` obtiene PS mediante `0x141750480(PC)` y exige:

- PS no nulo y de clase AOP_PlayerState;
- objeto no pendiente de eliminación;
- `PS+0x459 bIsSpectator == 0`;
- `PS+0x5dc bIsHeroLockIn == 0`.

`0x1417aa070` repite lock previo cuando su cuarto argumento es cero, como ocurre en este handler. Un PS inicializado con lock=true rechaza cualquier cambio posterior mediante SelectHero157.

### 2.4 Duplicados y equipo

La validación `0x141769530(GameState,PS,HeroID)` devuelve 1 para rechazar:

- PS inválido o HeroID cero;
- en modo distinto de 7: otro PS válido con el **mismo** `TeamNum PS+0x42a` que ya tenga ese HeroID como selected o preselected;
- en modo 7: otro PS válido con ese HeroID sin filtrar por equipo.

`0x141a65c80(...,7)` compara el tipo global en `MatchmakingManager+0x178`; por tanto, la rama global es Ranked=7. VS_AI=3 usa la regla de duplicado por equipo.

El equipo no es una guarda general de admisión. Un único PS con TeamNum por defecto puede pasar; en una partida real los equipos deben estar bien inicializados para que duplicados y spawn tengan la semántica correcta.

### 2.5 RoundStatus/draft turn

No se lee `RoundHandler+0x1f8` ni `DraftStateInfo` en:

- `0x141771fe0`;
- `0x141769530`;
- `0x1417aa070`.

Por tanto, Waiting/Picking/Drafting no son la causa de un rechazo de admisión en estos cuerpos. RoundStatus sí condiciona el evento posterior al lock, sección 5.

## 3. Condiciones exactas de `SelectHeroSkin158`

Cadena:

```text
RPC thunk 0x141aead40
  -> PC virtual +0x10f8
  -> 0x141771f30(PC, HeroSkinID)
```

Guardas demostradas:

- `HeroSkinID != 0`;
- `PC+0x228 PlayerState != 0`, tipo AOP_PlayerState correcto y no pendiente de eliminación;
- `PS+0x459 == 0`.

Después llama a `0x1417aa2b0(PS,SkinID)`, que vuelve a rechazar cero e invoca PS91.

No hay en esta cadena:

- RoundHandler o GameState obligatorio;
- RoundStatus;
- TeamNum;
- lock previo;
- HeroID previamente seleccionado;
- ServerBannedHeroList;
- validación de existencia, propiedad o correspondencia HeroID↔SkinID en DT_HeroSkin.

Si SelectHeroSkin158 “rechaza siempre”, los únicos rechazos nativos de este handler son SkinID cero, enlace/clase/validez de PS o spectator. Una skin desconocida no nula puede pasar este handler y fallar más tarde en el spawn.

## 4. Escrituras y RPC servidor→cliente

### 4.1 SelectHero: PS92

Tras pasar las guardas:

```text
0x141771fe0
  -> 0x1417aa070(PS,HeroID,IsLockIn,0)
  -> 0x141af1d10(PS,HeroID,IsLockIn)
  -> UFunction SetSelectedHero_S2AC, handle 92
```

El receptor `0x141af5330` llama a `PS+0x7f0 = 0x1417aa360`. Ese cuerpo escribe:

```text
PS+0x5cc SelectedHeroID = HeroID
PS+0x5dc bIsHeroLockIn = IsLockIn
si IsLockIn == false:
    conserva PS+0x5d4
si IsLockIn == true:
    PS+0x5d4 = default_skin(HeroID)
```

Después emite el delegate `OnPlayerSelectHero` por el manager en `+0x170`, con PS, HeroID y lock.

En una implementación independiente del servidor hay que actualizar también el PS autoritativo del servidor antes/junto con PS92. Los chequeos de duplicados, el evento de lock y JoinBattle/spawn leen esos campos en servidor; emitir un paquete al cliente no sustituye esa escritura local.

### 4.2 SelectHeroSkin: PS91

```text
0x141771f30
  -> 0x1417aa2b0(PS,HeroSkinID)
  -> UFunction SetSelectedHeroSkin_S2AC, handle 91
```

El receptor `0x141af52a0` llama a `PS+0x7e8 = 0x1417aa2c0`, que escribe `PS+0x5d4` y después emite `OnPlayerSelectHeroSkin` por `+0x180`.

El servidor debe conservar la misma escritura autoritativa para que el getter de spawn use la skin explícita.

### 4.3 PS90 combinado no es sustituto

El receptor combinado `0x141af51d0` llama a `PS+0x7f8 = 0x1417aa050`:

```text
PS+0x5cc = HeroID
PS+0x5d4 = HeroSkinID
PS+0x5dc = 1
return
```

No calcula default y no emite `OnPlayerSelectHero`/`OnPlayerSelectHeroSkin`. Además, los handlers RPC157/158 no invocan PS90. Por eso no debe sustituir la respuesta esperable PS92/91 si se quieren conservar eventos y orden nativos.

### 4.4 Destinatarios: owner y fanout

Flags estáticos:

| RPC | Flags | NetClient 0x4000 | NetMulticast 0x8000 |
|---|---|---|---|
| PS90 | `0x24cc0` | presente | ausente |
| PS91 | `0x44cc1` | presente | ausente |
| PS92 | `0x44cc1` | presente | ausente |

Bajo los flags de Unreal, las invocaciones son owner-directed. El sufijo `S2AC` no demuestra multicast por sí mismo.

No hay un bucle de fanout a todos los clientes en `0x141771fe0`, `0x141771f30`, `0x1417aa070` o `0x1417aa2b0`. Para que otros jugadores observen los cambios hay que usar la replicación de los PS remotos o llamadas explícitas por destinatario; no se debe convertir cada RPC en multicast inventado.

### 4.5 Optimismo y orden

Los writers cliente `0x141ae14d0` y `0x141ae1520` sólo ejecutan ProcessEvent. No escriben PS+0x5cc/+0x5d4/+0x5dc. Las escrituras demostradas en cliente ocurren al recibir PS92/PS91 o mediante replicación. Una animación/icono optimista de widget queda fuera de esta conclusión.

Orden nativo para una skin explícita tras lock:

```text
PS92(HeroID,lock=true)
  -> escribe HeroID, lock y default skin
  -> OnPlayerSelectHero
PS91(HeroSkinID)
  -> sobrescribe default con skin explícita
  -> OnPlayerSelectHeroSkin
```

La cadena nativa tutorial demuestra `SelectHero(...,true) -> SelectHeroSkin(...)`. Enviar skin antes del lock permite que el cálculo default de PS92 la sobrescriba.

Detalles en `rpc-flow.tsv` y `vectors.tsv`.

## 5. Evento posterior al lock y progreso de ronda

Después de PS92, el handler exterior llama a `0x141676b60(RoundHandler,PS,0)` sólo cuando `IsLockIn=true`.

### Waiting=0

`0x141676b60` no entra en ninguna de sus dos ramas operativas y retorna. No hay all-ready countdown ni avance normal de fase. La escritura/PS92 pudo ocurrir, pero el lock no desbloquea por sí solo el flujo de ronda.

### Picking=50

El evento recorre `GameState.PlayerArray` y comprueba los PS válidos:

- no espectadores;
- humanos (`PS+0x22a & 0x08 == 0`);
- `PS+0x5dc != 0`.

Si queda un humano sin lock, retorna en las ramas que requieren todos listos. Para VS_AI, la progresión normal exige todos los humanos válidos lockeados. Después arma `RoundStartTimerCountdown`, tomado de configuración o default 5, según las ramas de modo.

### Drafting=60

El evento elimina el PS del array pending `+0x2a8/+0x2b0`. Mientras queden entradas, retorna. Cuando queda vacío:

```text
RoundStartTimerCountdown = 0
log: "All Draft Player picked. Skipping Timer.."
```

Esto cierra el evento nativo de todos los draft players lockeados.

El enlace exacto countdown → habilitación del botón Blueprint no se cerró. Último rango nativo completamente analizado: `0x141676b60–0x1416773ba`. No se afirma que Ready(80) o JoinProcess(85) sean suficientes sin esa evidencia.

## 6. JoinBattle122 y Waiting inicial

### Validación RPC

`0x141ae8200` llama a `JoinBattle_Validate` mediante `PC+0x10d8 = 0x140802f70`, que devuelve true. Después ejecuta `PC+0x10e0 = 0x14176a600`.

El cuerpo `0x14176a600–0x14176b929` no lee `RoundHandler+0x1f8`. Los dos booleanos de primer spawn no se consultan en esa rama.

Por tanto, Waiting no rechaza un JoinBattle enviado manualmente.

### Guardas humanas

Para no espectador:

- PC+0x228 PS válido;
- `PS+0x459 == 0`;
- `PS+0x5dc != 0`;
- `0x14178f2c0(PS)` devuelve una skin FName no nula.

Sin lock o sin skin muestra `SYS.HeroNotChoosedOrSpawned` y sale sin crear héroe. Con lock+skin continúa por contexto de equipo y spawn, donde todavía se requieren datos/clases/mundo válidos.

### HadServerRevisionCheck inicial

`0x1417648c0` recibe `InServerRevision`, `InServerRoundStatus` e `InServerData`. Su rama automática de JoinBattle exige `InServerRoundStatus > 89`, es decir `Activated(90)` o superior, más otras guardas.

Con Waiting inicial no llama JoinBattle. Esta recepción no es el evento posterior al lock-in.

### Otros callers nativos

- `0x14188c710–0x14188c7eb`: registra `draft.loading.screen`; con PC/PS válido, no espectador y flag local `+0x2b0==1`, llama JoinBattle en `0x14188c7d6`.
- `0x14187bd40–0x14187bd98`: con PS válido, no espectador y flag capturado cero, llama JoinBattle en `0x14187bd8e`; no comprueba lock en cliente.
- `0x141771220`: cola compartida del receptor HadServerRevisionCheck; puede llamar JoinBattle en la rama Activated/rejoin.

Estos callers delimitan el transporte, pero no prueban que Waiting habilite el botón UI normal.

## 7. HeroID, SkinID y default skin

### Validación efectiva

RPC157 valida no nulo, ban y duplicado. No comprueba existencia/posesión en catálogo. RPC158 valida no nulo y PS no espectador; no comprueba DT_HeroSkin ni correspondencia con HeroID.

Consecuencia: un HeroID desconocido no nulo puede pasar admisión y emitir PS92, pero no obtener default skin y fallar spawn. Una SkinID desconocida no nula puede pasar RPC158 y fallar en etapas posteriores.

### Default real

`0x14152fe20(PS,HeroID)` obtiene el manager de datos y llama a `0x1415329b0` sobre su segundo mapa, cuyo almacenamiento base es `+0xc8`, usando HeroID como clave.

El valor devuelto contiene un array:

- si existe y `count > 0`, se copia el primer FName;
- si no existe o está vacío, se devuelve FName cero.

No hay una fórmula `HeroID*1000+1` en esta ruta. La asociación de skins base del catálogo local es evidencia de assets, no una sustitución demostrada del lookup runtime.

`0x14178f2c0(PS)` para spawn:

```text
si PS+0x5d4 != 0: usa esa skin explícita
si es 0: default_skin(PS+0x5cc)
```

El lock=true escribe el default inmediatamente; PS91 posterior puede sustituirlo por una explícita.

Los IDs `1002` y `1002006` aparecen en una cadena nativa demostrada de selección+skin. Se usan en vectores como ejemplo de esa cadena, no como afirmación universal de default.

## 8. Vectores y reglas entregadas

- `selection-rules.tsv`: admisión y estados a inicializar.
- `rpc-flow.tsv`: PS90/91/92, escrituras, delegates, owner/fanout y orden.
- `joinbattle-flow.tsv`: Waiting/Picking/Drafting, HadServerRevisionCheck y callers.
- `validation-default-skin.tsv`: validación y default.
- `vectors.tsv`: 15 vectores positivos/negativos sin bits inventados.

Regla mínima para el servidor actual:

```text
on SelectHero157(HeroID,IsLockIn):
    validar RoundHandler/GameState/PS/spectator/lock/ban/duplicado
    actualizar PS autoritativo como 0x1417aa360
    emitir PS92(HeroID,IsLockIn) al owner
    si IsLockIn:
        ejecutar la transición de RoundHandler correspondiente a Picking/Drafting

on SelectHeroSkin158(SkinID):
    validar SkinID != 0, PS válido y no espectador
    actualizar PS+0x5d4 autoritativo
    emitir PS91(SkinID) al owner

on JoinBattle122:
    no exigir RoundStatus adicional por imitación de 0x14176a600
    exigir lock y skin para spawn humano
```

La transición normal de UI requiere además inicializar Picking/Drafting y la progresión posterior; no se implementa aquí.

## 9. Verificación y límites

Se usaron proyectos originales Quick/Scan para guardas, funclet de bans y receptores. Cuando los tres proyectos originales estaban ocupados, se usó OverprimePatched en sólo lectura para funciones concretas. Una sonda Rust std parseó PE y `.pdata`, y comparó cada rango usado con el ejecutable original:

- `0x141676b60`: 2138 bytes idénticos;
- `0x141771220`, `0x14187bd40`, `0x14188c710`, `0x1417648c0`: idénticos;
- `0x1415329b0`, `0x14178f2c0`: idénticos;
- PS90 `0x1417aa050`: 32 bytes crudos idénticos hasta `0x1417aa070`.

Resultados en `pe-byte-validation.tsv`. No se usa una conclusión de patched sin esa igualdad para la función correspondiente.

Todos los análisis Ghidra fueron `-noanalysis -readOnly`. Una pasada amplia se canceló por stall del switch analyzer y se sustituyó por funciones individuales; los logs permanecen como evidencia.

No se editó producción, no se lanzó UI, no se descargó contenido. Las sondas temporales se retiraron de `server/target`.

Límites concretos:

1. Enlace countdown → botón Blueprint: último rango `0x141676b60–0x1416773ba`; callers JoinBattle delimitados en `joinbattle-flow.tsv`.
2. Fanout original para que todos los clientes vean selección: flags/writers están cerrados; la combinación exacta de RPC owner y replicación remota requiere captura multi-cliente.
3. Población del mapa de default skins: se cerró lookup/primer elemento/fallback cero; no se volcó el constructor completo del mapa.
4. Validez posterior de skin en SpawnUnit: el handler no la valida; el fallo de catálogo/clase posterior no se convierte en una respuesta RPC inventada.
