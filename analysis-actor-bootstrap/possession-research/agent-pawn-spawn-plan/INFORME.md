# Plan candidato de spawn y posesión para `1002001`

## Resultado

La identidad base queda cerrada:

```text
SkinID      = 1002001
HeroGroupID = 1002
HeroBP      = Hero_Twinblast
Clase       = /Game/InGame/Heroes/Hero_Twinblast.Hero_Twinblast_C
Herencia    = Hero_Twinblast_C -> OP_CharacterBP_C -> AOP_Character
```

Fuentes: `analysis-lobby-data/agent-hero-catalog/hero-skin/selected-rows.tsv:47-50`, `analysis-actor-bootstrap/possession-research/agent-pawn-class/Hero_Twinblast-exports.tsv:13` y `Hero_Twinblast-imports.tsv:6`.

Se derivó un plan candidato con Pawn `NetGUID=8`, canal Actor 5, clase 23 y paquete 25. Los GUID 8/23/25 y el componente 10 son **mappings locales sintéticos**, no valores del servidor original. PC=4, PS=6 y nivel=5 reutilizan el plan existente.

El plan tiene vectores para spawn estructural, enlaces RepLayout, `ClientRestart`, ACK, PS71 y IDs de `UnitBase`. Están en `pawn-spawn-plan-vectors.tsv`; los campos y comandos se resumen en `pawn-link-fields.tsv`.

**Límite principal:** no quedó cerrada la transform runtime seleccionada ni su serialización de vectores no nulos. El bunch `pawn_spawn_actor8_ch5_open_seq1` tiene los cuatro flags de transform a cero y es sólo un vector estructural. No crea un Pawn correctamente posicionado y no debe desplegarse como solución final.

## 1. Precondiciones

Antes del plan deben existir y estar mapeados:

```text
PC                 NetGUID 4, canal 1
GameState          NetGUID 2, canal 2
WorldSettings      NetGUID 3, canal 3
PS                 NetGUID 6, canal 4
PersistentLevel    NetGUID 5
HeroID             1002
HeroSkinID         1002001
bIsHeroLockIn      true
```

La selección frontal durable y las RPC PS91/92 pertenecen al estado previo. El spawn debe producirse después de procesar `JoinBattle(122)` y la posesión lógica después de `PossessToMyCharacter_Internal(132)`, respetando las condiciones nativas ya investigadas. El plan de red no vuelve a emitir esas RPC entrantes.

## 2. DynamicActorSpawn y exports

### Mappings candidatos

```text
Pawn actor       NetGUID 8, par, canal 5
Pawn class       NetGUID 23
Hero package     NetGUID 25
Level            NetGUID 5, ya exportado
UnitBase         NetGUID 10, outer Pawn 8, nombre UnitBase
```

La referencia de clase anidada usa:

```text
package 25, outer 0
path /Game/InGame/Heroes/Hero_Twinblast

class 23, outer package 25
path Hero_Twinblast_C
```

El payload estructural generado contiene un stream NetGUID con una entrada superior —la clase— y su paquete recursivo, seguido de:

```text
packed(actor=8)
packed(level=5)
packed(class=23)
hasLocation=0
hasRotation=0
hasScale=0
hasVelocity=0
initialContent vacío
```

Resultados:

| Vector | Bits | Uso |
|---|---:|---|
| `pawn_spawn_class23_package25_no_transform_payload` | 581 | Exports + spawn estructural |
| `pawn_spawn_actor8_ch5_open_seq1` | 733 | Apertura fiable canal 5, `ChSequence=1`, exports |

El ActorChannel admite contenido inicial vacío una vez resueltos actor, nivel y clase. Esto demuestra el framing de aceptación, no que una instancia esté posicionada o sea jugable.

### Transform real

Los diez puntos y sus ROOT se recuperaron de `LV_Agolith_P`. La tabla completa con XYZ, Pitch/Yaw/Roll y hex está en `player-spawn-transforms.tsv`.

| Punto | Equipo | X | Y | Z | Yaw aproximado |
|---|---:|---:|---:|---:|---:|
| `Point_PlayerSpawn1` | 1 | -830.5717 | 15898.364 | 2100 | -90 |
| `Point_PlayerSpawn2` | 1 | -488.7446 | 16020.224 | 2100 | -90 |
| `Point_PlayerSpawn3` | 1 | -121.9095 | 16066.299 | 2100 | -90 |
| `Point_PlayerSpawn4` | 1 | 243.0281 | 16008.045 | 2100 | -90 |
| `Point_PlayerSpawn5` | 1 | 582.8567 | 15893.595 | 2100 | -90 |
| `Point_PlayerSpawn6` | 2 | 628.3101 | -15891.615 | 2100 | +90 |
| `Point_PlayerSpawn7` | 2 | 250.0971 | -16036.684 | 2100 | +90 |
| `Point_PlayerSpawn8` | 2 | -104.2673 | -16170.063 | 2100 | +90 |
| `Point_PlayerSpawn9` | 2 | -480.0000 | -16037.404 | 2100 | +90 |
| `Point_PlayerSpawn10` | 2 | -835.0466 | -15892.336 | 2100 | +90 |

Son transforms de los actores del mapa, no el resultado final garantizado de `FirstSpawn`.

`0x141a58d60` (`decompiled-first-spawn-transform/141a58d60.c`) demuestra:

1. Reúne todos los `APoint_PlayerSpawn`.
2. Contiene una rama especial de tutorial por stage.
3. Mezcla la lista mediante `0x141a41050`, que usa `rand()`.
4. Aplica `GameState+0x350 HeroSpawnZoneSelectionRule`.
5. En la rama de equipo filtra `Point+0x248 == TeamNum`.
6. `0x1416038d0` calcula distancia XY al actor más cercano y el llamador conserva el punto con mejor score.
7. `0x141603e30` extrae el transform y puede ejecutar trazas/ajustar Z.

Por tanto, no se puede seleccionar estáticamente uno de los cinco puntos para una sesión dedicated. Si no hay actores para puntuar, el orden mezclado influye en el candidato; si los hay, participan sus posiciones runtime.

Últimos rangos verificados:

```text
0x141a58d60–0x141a59230  selección FirstSpawn
0x1416038d0–0x141603a54  score
0x141603e30–0x141604269  transform final y posible ajuste
```

La codificación de vectores presentes depende de versión/opciones en `0x1437600b0–0x143760148`. No se generó un vector Location/Rotation no nulo sin validar esa rama. No se sustituye la transform por coordenadas cero en una integración real.

## 3. Enlaces necesarios y candidatos RepLayout

**Corrección:** los handles antiguos 35/39/40/78 y sus vectores están obsoletos. FRepMovement es una hoja custom y FRepAttachment ocupa 8 comandos; la tabla real por clase, verificación CppOps y vectores Java/Rust están en `layout-correction/INFORME.md`.

Los valores siguientes son handles wire RepLayout (`comando_absoluto_cero_based+1`), no handles de field cache ni handles `SerializeInt` de RPC.

| Objeto/canal | Propiedad | Field cache | Wire real | Valor candidato |
|---|---|---:|---:|---|
| Pawn / 5 | `Owner` | 7 | 15 | PC 4 |
| Pawn / 5 | `APawn.PlayerState` | 11 | 19 | PS 6 |
| Pawn / 5 | `APawn.Controller` | 12 | 20 | PC 4 |
| PC / 1 | `AController.PlayerState` | 10 | 18 | PS 6 |
| PC / 1 | `AController.Pawn` | 11 | 19 | Pawn 8 |
| PS / 4 | `Owner` | 7 | 15 | PC 4 |
| PS / 4 | `PlayerId` | 16 | 24 | runtime |
| PS / 4 | `UniqueId` | 19 | 27 | runtime |
| PS / 4 | `ControllingCharacter` | 42 | 58 | Pawn 8 |

En Hero, `ReplicatedMovement` usa field cache 5, comando absoluto 5 y wire 6; el handle 26 se rechaza. Hero_Twinblast/OP_CharacterBP añaden cero propiedades net. OP_PlayerControllerBP tiene 26 propiedades propias, ninguna net, y OP_PlayerStateBP no añade ChildProperties.

Para PS, HeroMasteryData conserva siete comandos y LastDeadPosition tres tras comprobar sus capacidades CppOps. UniqueId sí es una hoja custom. Los resultados son PlayerId=24, UniqueId=27, HeroMasteryData=36, LastDeadPosition=55 y ControllingCharacter=58; no se aplicó una resta `-20/-21` sin evaluar los structs.

Cada contenido de objeto mapeado mide 35 bits:

```text
pawn_owner_pc4_content                  cbf0400000
pawn_playerstate_ps6_content            cb30610000
pawn_controller_pc4_content             cb40410000
pc_pawn_pawn8_content                   cb30810000
ps_controlling_character_pawn8_content  cba0830000
```

También se generaron bunches de update no fiables de 62 bits en sus canales. Los 20 vectores corregidos están en `layout-correction/corrected-vectors.tsv`. Los contenidos/bunches antiguos afectados en `pawn-spawn-plan-vectors.tsv` están marcados `obsolete_wrong_layout`; `layout-correction/obsolete-vectors.tsv` los conserva sólo para comprobar que los decoders los rechazan. RPC ClientRestart=40, ACK=66 y PS71=71 no cambia.

### `PC.CurrentCharacter`

`PC+0x7d0 CurrentCharacter` tiene flags `0x10000000000014`, sin el bit net `0x20`. No existe un comando RepLayout para ese campo.

En servidor, `JoinBattle` y el callback `0x14176cb70` lo escriben nativamente. En cliente, `AOP_PlayerState.OnPossessToBattleCharacter(InCharacter)` llega a `0x14176cd00`, que fija el CurrentCharacter local. Por ello se incluye como **candidato condicional**:

```text
PS71 OnPossessToBattleCharacter(Pawn 8)
contenido 34 bits: c21c254200
```

El override `0x14176cb70` llama a `0x1417a9890` bajo la condición `0x143a679e0`. La vtable de `UIpNetDriver` resuelve el virtual `+0x378` a `0x14376c860`, que devuelve `NetDriver+0x88 == 0`; `+0x88` es `ServerConnection`. Una sesión dedicated cumple esta rama y origina PS71 para el propietario. La aceptación visual del enlace `CurrentCharacter` sigue requiriendo validación con el cliente.

`OnPossessToClient(128)` también se emite desde el callback, pero su implementación nativa continúa siendo vacía; no se incluye en el mínimo.

## 4. Orden candidato de red

El orden siguiente es una propuesta de reconstrucción condicionada, no una captura del servidor original:

```text
1. Exportar clase 23/paquete 25 y abrir Pawn 8 en canal 5.
2. Resolver nivel 5 y crear el actor con la transform runtime validada.
3. Exportar/mapear UnitBase si se enviarán subobjetos.
4. Aplicar enlaces Pawn.Owner, Pawn.PlayerState y PS.ControllingCharacter.
5. Reflejar la posesión lógica: Controller.Pawn y Pawn.Controller.
6. Enviar ClientRestart(40) con NewPawn=8 por PC/canal 1.
7. Enviar PS71 si se necesita establecer CurrentCharacter cliente por esa ruta.
8. Esperar ServerAcknowledgePossession(66) originado por el cliente.
9. Continuar con movimiento/estadísticas y demás replicación cuando sus valores sean conocidos.
```

Los pasos 4–5 pueden integrarse en los primeros payloads RepLayout en vez de updates separados. El requisito demostrado para `ClientRestart` es que el Pawn ya exista, sea resoluble por PackageMap y sea el Pawn de la posesión lógica.

### Momento nativo de `ClientRestart`

`APlayerController.OnPossess` (`decompiled-on-possess-base-and-condition/1438788c0.c`) ejecuta:

- asignación/callbacks del Pawn en `:43-99`;
- `0x143ba5780(PC,PC.Pawn)` en `:100`.

Por tanto, el RPC nativo se origina dentro de `OnPossess`, después de que `PC.Pawn` esté asignado. El override Overprime realiza después sus enlaces adicionales y notificaciones. En una reconstrucción manual no se debe enviar handle 40 antes de exports/mapping del actor.

## 5. ACK66: recepción y validación

El vector esperado para Pawn 8 es:

```text
ServerAcknowledgePossession(P=8)
contenido 35 bits: ca08498400
```

Validación del plan:

1. Llega en PC/canal 1 desde el cliente; no lo genera el servidor.
2. Decodificar handle 66 con máximo 212, presencia y referencia mapeada, exigiendo consumo exacto y padding cero.
3. Exigir `P=8` presente y resoluble al Pawn recién creado para este plan.
4. Comprobar que el objeto no tiene el flag nativo `0x10`; `0x14387cb30` rechaza ese objeto.
5. Confirmar contra el estado local que 8 es el Pawn poseído esperado antes de marcar la posesión reconocida.

La validación nativa sólo comprueba el flag `0x10`; la igualdad con el Pawn esperado es una comprobación de autorización/coherencia del plan, no una condición que deba atribuirse al validador nativo.

La implementación `0x14387cab0` guarda `PC+0x2a0 AcknowledgedPawn`. El servidor debe actualizar su estado sólo después de validar el RPC completo; no debe sintetizar ACK al emitir ClientRestart.

## 6. Propiedades iniciales del Character

### Demostrado en los templates base

`Hero_Twinblast` ya contiene:

- `CharacterMesh0.AnimClass` y `SkeletalMesh` (`Hero_Twinblast-CharacterMesh0-properties.tsv`).
- `CharMoveComp` con GroundFriction, BrakingFriction, deceleration y RotationRate (`Hero_Twinblast-CharMoveComp-properties.tsv`).
- `UnitBase.CharacterID=1002` y `CharacterSkinID=1002001` (`Hero_Twinblast-UnitBase-properties.tsv:2-3`).
- UnitName Twinblast y referencias de componentes.

Por tanto, la instancia de la clase base ya tiene recursos de apariencia e IDs correctos en sus defaults. No se demostró que una propiedad RepLayout adicional sea obligatoria para que el ActorChannel cree el actor o para que el CDO instancie su mesh.

### Valores que el spawn nativo escribe

`UOPUnitManager.SpawnUnit` escribe `UnitBase+0x200 CharacterID` y `+0x208 CharacterSkinID`, aplica nivel/argumentos y crea el actor con transform (`0x141713f60`). `JoinBattle` enlaza PS/Pawn y el callback de spawn asigna Owner.

`UnitBase.CharacterID` y `CharacterSkinID` son replicados, comandos 4 y 5. Se generó un contenido explícito con FName literal:

```text
unitbase_character_1002_skin_1002001_content
286 bits, incluye subobjeto 10 estable y dos FName literales
```

Para `1002001` este update es **opcional/redundante como candidato**, porque el template base ya tiene exactamente esos valores. No se afirma que el primer ReplicateActor original los envíe.

### Desconocido

No quedó determinado:

- la lista exacta de comandos del primer `ReplicateActor` después del spawn;
- la transform runtime final ni los valores iniciales de `ReplicatedMovement`;
- TeamNum, Level, Health/Mana/Energy/Shield y estadísticas imprescindibles para gameplay;
- qué componentes adicionales deben exportarse para habilidades, inventario, HUD y movimiento completo;
- si la ausencia de PS71 deja sistemas Overprime cliente sin inicializar, aunque `Controller.Pawn` sí pueda poseerse;
- los campos net añadidos por toda la cadena BP y su primera diferencia respecto al CDO.

El último escritor de estado de unidad verificado es `0x141713f60–0x141714488`. Esos valores no deben sustituirse por salud, nivel o estadísticas inventadas. La aceptación del canal, la apariencia CDO y la jugabilidad completa son tres niveles distintos.

## 7. Plan mínimo por niveles

### A. Creación estructural

```text
exports clase/paquete + DynamicActorSpawn + transform válida
```

La estructura está derivada; la transform real sigue abierta.

### B. Poseer y controlar el Pawn

```text
Pawn.Owner=PC
Pawn.PlayerState=PS
PS.ControllingCharacter=Pawn
Controller.Pawn=Pawn
Pawn.Controller=PC
ClientRestart(Pawn)
ACK cliente(Pawn)
```

Los campos y vectores están derivados. `CurrentCharacter` cliente requiere PS71 u otra ruta demostrada si se necesita el estado específico Overprime.

### C. Visible/jugable con todos los sistemas

El CDO aporta mesh, animación, movimiento e IDs base. No hay evidencia suficiente para afirmar que no hacen falta más propiedades para estadísticas, habilidades o HUD. No se declara cerrado este nivel.

## 8. Verificación y alcance

- Todo el análisis nuevo usó Ghidra `OverprimeParallel`, `-noanalysis -readOnly`, y assets locales ya extraídos.
- `DecodePlayerSpawnTransforms.java` decodificó diez actores y diez ROOT, conservando hex original.
- `BuildPawnSpawnPlanVectors.java` generó los vectores históricos y los RPC `ClientRestart(8)=caa0488400`, `ACK(8)=ca08498400` y PS71; sus RepLayout 35/39/40/78 quedaron obsoletos tras la corrección.
- `layout-correction/scripts/VerifyPlanRepLayouts.java` y `BuildCorrectedPlanVectors.java` fijaron y validaron los handles reales Hero/PC/PS; `pawn-layout-validation.tsv` y `layout-correction/rust-validation.tsv` contienen los resultados actuales.
- Los vectores no incluyen cabecera de paquete UDP ni datagrama Oodle. Las secuencias 1/2/3/4 son ejemplos; deben usar el allocator de cada canal.
- No se editó producción, no se lanzó Paragon/UI, no se descargó contenido y no se usó otro programa de reversing.
- Todos los resultados nuevos están bajo `analysis-actor-bootstrap/possession-research/agent-pawn-spawn-plan/`.
