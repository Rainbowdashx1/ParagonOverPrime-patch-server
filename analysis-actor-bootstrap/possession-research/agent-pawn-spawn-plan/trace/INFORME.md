# Ajuste final de spawn: `0x141603e30` / `0x141733c20`

## Resultado

La ruta normal de `FirstSpawn` pasa el actor explícito en cero. `0x141603e30` busca entonces el primer `UnitBase+0xa0` de `UnitManager+0x270/+0x278` que sea `OP_Character`. Si no existe, devuelve el ROOT completo.

Con personaje, el ajuste no es una traza `ROOT -> ROOT+Z150`. El valor `ROOT+Z150` sólo inicializa el búfer que después se usa como salida. Para cada uno de 25 candidatos `(i,j)`, con `i,j=-2..2` y orden aleatorio nativo, se ejecuta un barrido vertical de cápsula:

```text
Base       = (ROOT.X + 100*i, ROOT.Y + 100*j, ROOT.Z)
SweepStart = Base + (0,0,500)
SweepEnd   = Base - (0,0,500)
```

La consulta es por tipos de objeto, con máscara `0x20005` (bits 0, 2 y 17) y `bTraceAgainstAllObjects=0`. El wrapper interno carga además el canal 0 de `0x1462a800c`; el constructor del filtro demuestra que la máscara de objetos es el campo efectivo `0x20005`.

Un impacto aceptado escribe `FHitResult.Location` (`hit+0x0c`) en la salida y devuelve `true`. La aceptación también requiere el resultado de una proyección a `NavigationSystemV1` desde `hit.ImpactPoint`, con extensión `(50,50,100)` y NavData/filtro por defecto. El punto proyectado no sustituye a `hit.Location`.

Si todos los candidatos son rechazados, `0x141733c20` copia `Start=ROOT.Location` en la salida y devuelve `false`. `0x141603e30` ignora ese booleano y conserva Rotation y Scale del ROOT. Por tanto, sí existe una rama demostrada que conserva ROOT con personajes presentes: el agotamiento sin impacto aceptable.

No se obtuvo un `Location` ajustado numérico: hacen falta los impactos reales del mundo físico, su clasificación y la navegación runtime. Los vectores condicionales demostrados están en `demonstrated-vectors.tsv`.

## 1. Condición exacta que conduce al ajuste

### Actor explícito

El tercer argumento de `0x141603e30` se comprueba contra la clase cuyo getter es `0x141c1f560`; su nombre en `0x144eb7952` es `PlayerBase`.

```text
si explicit_actor != null && explicit_actor es PlayerBase:
    actor = explicit_actor
    configuración.ignore_actor = true
si no:
    actor = buscar_OP_Character_en_UnitManager()
    configuración.ignore_actor = false
```

La comprobación de herencia es la comparación de clase/tabla implementada en `0x141603e68–0x141603e8d`. Si falla, se toma la misma búsqueda automática que con argumento nulo.

### Búsqueda automática

`0x141704ba0` recorre en orden `UnitManager+0x270`, con cantidad en `+0x278`, después de validar el mundo/estado y obtener el manager desde `+0x288`. El callback `0x1415f8170` hace solamente:

```text
para entry en UnitManager.entries:             // entry = UnitBase*
    candidate = entry->field_0xa0
    si candidate != null && candidate es OP_Character:
        encontrado = candidate
        detener                                  // primero en el orden del array
```

El getter `0x141acd920` usa el nombre `OP_Character` en `0x144cb3bda`. No hay en este callback una comprobación de vida, equipo, distancia o controlador. Null y clases no elegibles se saltan. Si el manager/estado no está disponible o el recorrido termina, `encontrado=null`.

Evidencia: `decompiled-initial/141704ba0.c`, `decompiled-initial/1415f8170.c`, `class-strings.tsv` y `trace-core.instructions.tsv:112-190`.

### Salida sin personaje

Con `encontrado=null`, `0x14160421a–0x141604240` copia los 48 bytes del transform ROOT al resultado. No llama a `0x141733a70` ni a `0x141733c20`.

## 2. Configuración construida por `0x141603e30`

Los offsets siguientes son relativos al bloque que se copia con `0x1415effa0` y llega como cuarto argumento a `0x141733c20`.

| Offset | Valor ruta normal | Uso demostrado |
|---:|---:|---|
| `+0x00` | `500.0f` | Z añadida a Base para SweepStart |
| `+0x04` | `-500.0f` | Z añadida a Base para SweepEnd |
| `+0x08` | `100.0f` | separación de la malla y base de la extensión de navegación |
| `+0x0c` | `2` | índices desde -2 hasta 2, ambos inclusive |
| `+0x10` | `2` | modo de clasificación/selección; activa la prueba de navegación |
| `+0x11` | `0` | desactiva el fallback especial de selección sin impactos |
| `+0x12` | `2` | orden aleatorio mediante `0x14171be00` y `rand()` |
| `+0x13` | `0` | malla en ejes X/Y del mundo |
| `+0x14..0x1c` | `(1,0,0)` | vector del comparador general; el orden aleatorio 2 no lo usa |
| `+0x20` | `10.0f` | parámetro angular del comparador general; no interviene en orden 2 |
| `+0x24` | `0` automática / `1` explícita | añadir el actor a `IgnoreActors` |
| `+0x25` | `2` | modo de filtrado posterior de impactos |
| `+0x26` | `0` | elegir `hit+0x0c Location`, no `hit+0x18 ImpactPoint` |
| `+0x27` | `1` | flag de la clasificación general |
| `+0x28` | `1` | hace que el selector omita resultados con byte de clase 9 |
| `+0x29` | `0` | desactiva la segunda familia de comprobaciones de techo |
| `+0x30` | `null` | no hay filtro personalizado de candidatos; se conservan los 25 |

Las constantes float se verificaron en la imagen: `trace-constants.tsv`. Las escrituras de ambos bloques están en `trace-core.instructions.tsv:56-88` y `:158-190`.

## 3. Forma, canal, filtros e ignorados

### Cápsula del barrido

`0x141733a70` toma el `CapsuleComponent` de `actor+0x290` y construye el contexto de `0x141733c20`:

```text
Radius     = min(capsule.scale_x, capsule.scale_y) * capsule.float_0x46c
HalfHeight = capsule.scale_z                       * capsule.float_0x468
scale_x/y/z = capsule+0x1e0/+0x1e4/+0x1e8
```

`0x141460dd0` materializa la forma con tipo `3`, radio en `shape+4` y media altura en `shape+8`. La rotación pasada al barrido es el cuaternión identidad `(0,0,0,1)` de `0x145ded630`.

Son dimensiones del primer personaje elegible usado para el ajuste. No se determinaron como constantes universales. El componente `CollisionCylinder` extraído de `Hero_Twinblast` sólo serializa un delegate y no aporta sus dimensiones (`Hero_Twinblast-CollisionCylinder-properties.tsv`).

### Tipos de objeto y canal

La llamada en `0x14146130b` entra en `0x1434eba40`, que construye la forma transformada y llama a `0x1434b56e0` en `0x1434ebb3a`.

```text
TraceChannel interno   = dword [0x1462a800c] = 0
ObjectTypesToQuery     = 0x00020005           // bits 0, 2 y 17
bTraceAgainstAllObjects = 0
Rotation               = identidad
Shape                  = cápsula anterior
```

En la numeración base de UE, los bits 0 y 2 corresponden a WorldStatic y Pawn; el bit 17 es GameTraceChannel1. El alias Overprime del canal 17 no quedó resuelto y no es necesario para reproducir el filtro numérico.

`0x14386add0–0x14386ae32` confirma que, cuando la máscara no es cero, el campo `ObjectTypesToQuery` se copia al filtro (`decompiled-filter/14386add0.c`). No debe sustituirse esta consulta por una traza de un único canal.

### Actores ignorados

En la ruta automática usada por `FirstSpawn` normal, `config+0x24=0`: no se añade ningún actor mediante `0x143493c40`.

En la ruta con `PlayerBase` explícito, `config+0x24=1`; si el actor no es nulo, `0x1414610ef -> 0x143493c40` añade su identificador de objeto a la lista de ignorados del query. No se encontró otra llamada a ese helper en esta construcción.

Esto no elimina el filtrado posterior de `0x141460dd0`: sus decisiones también consultan clases/estado del actor y componente de cada impacto. Para reproducirlo hacen falta esos datos de los hits, no sólo una lista de triángulos.

## 4. Navegación requerida para aceptar

Dentro de la clasificación de impactos, el modo 2 ejecuta en `0x141461812`:

```text
nav_ok = ProjectPointToNavigation_143d318b0(
    World,
    Point       = hit.ImpactPoint,       // hit+0x18
    NavData     = null,                  // selecciona datos por defecto
    QueryFilter = null,                  // filtro por defecto
    Extent      = (50,50,100)
)
hit.byte_0x89 = nav_ok ? 1 : 2
```

La extensión se forma como `(CellSize*0.5, CellSize*0.5, CellSize)` con `CellSize=100`. El helper obtiene `NavigationSystemV1` —nombre confirmado en `navigation-class-string.tsv`—, elige NavData si el argumento es nulo y termina en `0x143d36e00`.

Si no hay sistema o NavData, `0x143d318b0` devuelve `false`. Esto hace `byte_0x89=2`, que no satisface la aceptación. El resultado de la proyección se usa como validación; la salida final sigue tomándose de `hit.Location`.

Evidencia: `nav-projection-caller.instructions.tsv:3-37`, `decompiled-overlap/143d318b0.c` y `decompiled-navigation/143d36e00.c`.

## 5. Pseudocódigo especializado para esta ruta

`ClassifyHits_141460dd0` incluye la clasificación completa de actores/componentes y la prueba de navegación anterior. Los bytes `class` y `nav` son los offsets reales `hit+0x88` y `hit+0x89`; se conservan numéricamente para no asignarles nombres no demostrados.

```text
function FinalTransform(Point, explicit_actor):
    root = Point.RootTransform

    if explicit_actor es PlayerBase:
        actor = explicit_actor
        ignore_actor = true
    else:
        actor = FirstOPCharacter(UnitManager.entries_in_order)
        ignore_actor = false

    if actor == null:
        return root                              // rama 0x14160421a

    P = root.Location
    out = P + (0,0,150)                          // inicialización muerta
    found = AdjustWithCharacter(actor, P, out, ignore_actor)
    // found es devuelto por 0x141733a70, pero aquí no se consulta.

    root.Location = out
    return root                                  // Rotation y Scale del ROOT


function AdjustWithCharacter(actor, P, out, ignore_actor) -> bool:
    shape = Capsule(
        Radius     = min(actor.capsule.scale_x,
                         actor.capsule.scale_y) * actor.capsule.float_0x46c,
        HalfHeight = actor.capsule.scale_z       * actor.capsule.float_0x468
    )

    candidates = [(i,j) for i=-2..2 for j=-2..2]
    candidates = NativeRandomSort_14171be00(candidates)

    for (i,j) in candidates:
        Base = (P.x + 100*i, P.y + 100*j, P.z)

        params = DefaultCollisionQueryParams()
        if ignore_actor:
            params.AddIgnoredActor(actor)

        rawHits = SweepMultiByObjectType(
            actor.World,
            Start       = Base + (0,0,500),
            End         = Base - (0,0,500),
            Rotation    = IdentityQuaternion,
            ObjectMask  = 0x20005,
            Shape       = shape,
            Params      = params
        )

        hits = ClassifyHits_141460dd0(rawHits, actor, Base, config)
        // En el bloque correspondiente, ClassifyHits fija hit.nav a
        // 1 si ProjectPointToNavigation(hit.ImpactPoint,(50,50,100))
        // tiene éxito, y a 2 en caso contrario.

        for hit in hits:                         // orden producido por el motor
            if hit.class == 8 || hit.class == 9:
                continue                          // config+0x28=1 para 9
            if hit.class == 3:
                break                             // este candidato fracasa
            if hit.nav == 1:                      // config+0x10=2, primera pasada
                out = hit.Location                // hit+0x0c; config+0x26=0
                return true                       // 0x1417349f1

    out = P                                       // 0x1417348dc–0x1417348ef
    return false                                  // 0x141734951
```

El código genérico contiene una segunda pasada de selección y una familia adicional de comprobaciones. Con esta configuración, la segunda pasada no puede aceptar: el modo 2 exige su flag de primera pasada y `config+0x11=0` impide el fallback sin hits. La familia adicional está desactivada por `config+0x29=0`. El pseudocódigo anterior conserva todas las ramas que pueden cambiar el resultado con las constantes de spawn.

## 6. Ramas ROOT demostradas

Hay dos condiciones distintas que producen ROOT.Location:

1. **Sin personaje elegible.** Se copia directamente el ROOT completo en `0x141603e30`.
2. **Con personaje, sin candidato aceptado.** `0x141733c20` agota los candidatos, copia `Start=P` en `out` y devuelve `false`; el llamador conserva Rotation/Scale del ROOT.

Una ausencia de NavigationSystem/NavData es un ejemplo de mecanismo que provoca rechazo de los impactos, pero no se demostró que la sesión original carezca de navegación. Para afirmar el segundo caso en una sesión concreta hay que demostrar el rechazo total, no inferirlo de que falte una implementación local.

Con un impacto aceptado, `out=hit.Location`; `ROOT+Z150` no sobrevive como valor por defecto porque la salida se sobrescribe tanto en éxito como en agotamiento.

## 7. Datos mínimos para un servidor local al entrar el segundo jugador

Para la ruta normal (`explicit_actor=null`), una vez seleccionado el Point, hacen falta:

| Dato | Motivo |
|---|---|
| ROOT completo del Point seleccionado | `P`, Rotation y Scale de salida |
| Orden y valores de `UnitManager+0x270/+0x278`, con `UnitBase+0xa0` y clase | determinar ausencia o primer `OP_Character` |
| Escala y los dos floats `+0x46c/+0x468` del capsule de ese personaje | radio y media altura de los 25 barridos |
| Orden final de los 25 pares, o el estado actual del CRT `rand()` más el orden nativo | el primer candidato aceptado depende del orden; el RNG ya fue consumido por etapas previas |
| Resultados de barrido contra el mundo: geometría, transforms, tipos de objeto 0/2/17 y respuestas | producir los hits reales en el orden del motor |
| Actores/componentes y estados consultados por `0x141460dd0` | clasificar los hits y aplicar sus rechazos |
| NavigationSystemV1/NavData y geometría de navegación consultable con `(50,50,100)` | establecer `hit.nav=1/2` y permitir la aceptación |

Como interfaz mínima con un backend nativo externo, los dos últimos grupos junto con el mundo físico pueden sustituirse por las **listas de hits ya clasificados por candidato**, en su orden real. Eso es una entrada de datos demostrada, no una aproximación física.

Para la variante con `PlayerBase` explícito hace falta además registrar ese actor como ignorado en el query. En la entrada normal del segundo jugador esa variante no es la usada por los call sites revisados de `FirstSpawn`.

## 8. Vectores demostrados y límites de mapas/assets

`demonstrated-vectors.tsv` incluye:

- Point1 y Point6 sin personaje: Location de salida exactamente ROOT.
- Point1 y Point6 con personaje y rechazo total: Location de salida exactamente ROOT y retorno interno `false`.
- Los parámetros numéricos del candidato central `(0,0)` de Point1/Point6: Z de barrido 2600 y 1600; radio/media altura permanecen como datos runtime.

No hay un vector de impacto aceptado con XYZ numérico. No se asignó suelo, normal ni Location por apariencia visual.

Se revisó el material local ya extraído porque la consulta necesita geometría. `analysis-game-transition/LV_Agolith_P-objects.tsv` contiene actores, `BodySetup` y `Model`; el catálogo lista además `LV_Agolith_NEwSimpleCollisions`. Estos artefactos no constituyen por sí solos el mundo físico y navmesh runtime con las respuestas y estados necesarios para los 25 barridos. El `CollisionCylinder` de Twinblast extraído tampoco serializa sus dimensiones. En consecuencia, los datos locales revisados no permiten cerrar un hit aceptado sin nueva extracción/reproducción del backend real.

## 9. Impacto en `server/src/spawn.rs`

El `TraceRequest::for_point` actual (`server/src/spawn.rs:395-410`) representa `Start=P` y `End=P+Z150`. En el nativo, ese `End` es el valor inicial del búfer de salida y no el extremo de una traza. Los extremos físicos son `Base±Z500` por candidato.

Además, `AdjustmentOutcome::NoCharacter` cubre la primera rama ROOT, pero una implementación fiel necesita distinguir también `found=false` con personaje y `out=P`. El backend debe recibir o consultar capsule, orden de candidatos, mundo de colisión y navegación; no puede resolver el ajuste nativo sólo con `start/end` del request actual.

No se editó `server` ni otros directorios de investigación.

## 10. Últimos call sites y rangos para lo que falta

Para cerrar un Location ajustado numérico o profundizar en la semántica de un hit:

```text
0x141603e30–0x141604269  selección de actor, configuración y transform final
0x141733a70–0x141733c12  contexto y dimensiones del capsule
0x141733c20–0x1417349f7  malla, orden, selección, salida y fallback
0x14144b360–0x14144b54c  selector de impactos usado por esta configuración
0x141460dd0–0x141461972  barrido y clasificación completa de hits
0x14146130b              llamada al wrapper de barrido por objetos
0x1434eba40 / 0x1434ebb3a wrapper y entrada a 0x1434b56e0
0x1434b5abc              último call virtual de barrido, vtable+0x2f8
0x14386add0–0x14386ae32  construcción del filtro con ObjectTypesToQuery
0x141461812              proyección de navegación desde ImpactPoint
0x143d319a8              entrada a 0x143d36e00 / consulta NavData
```

Las decompilaciones entregadas conservan esos rangos. El alias personalizado del bit 17 queda sin determinar; tampoco se derivó el XYZ de un hit aceptado porque faltan los datos runtime físicos y de navegación enumerados. El filtro puede reproducirse numéricamente sin ese alias.

## Verificación

Todos los análisis nuevos usaron `analyzeHeadless -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly` sobre `ghidra/parallel-project/OverprimeParallel`. Los logs `ghidra-*.log` registran la apertura read-only y el descarte de cambios.

Las tablas `decompiled-*/summary.tsv` registran decompilaciones `ok`. `trace-core.instructions.tsv`, `floor-query.instructions.tsv`, `sweep-wrapper.instructions.tsv` y `nav-projection-caller.instructions.tsv` fijan los argumentos en registros/stack. `trace-constants.tsv` conserva hex y float de las constantes.

No se ejecutó el juego ni una UI, no se descargó contenido, no se usó otro reverser y no se añadieron tests permanentes. Los dos scripts Java de este directorio sólo exportan instrucciones y bytes para reproducir la evidencia.
