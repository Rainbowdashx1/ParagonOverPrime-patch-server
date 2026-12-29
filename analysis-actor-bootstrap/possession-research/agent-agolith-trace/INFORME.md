# Factibilidad de `ClassifiedTrace` para `LV_Agolith_P`

## Resultado

**No se cierra un backend `ClassifiedTrace` de producción con los datos estáticos actualmente extraídos.** Los assets locales sí contienen geometría de colisión cocinada y un navmesh Detour real alrededor de los diez puntos de spawn. También quedó demostrado el orden nativo de los hits y la ruta exacta de proyección. Lo que falta es instanciar el mundo físico/runtime completo y su clasificación: componentes efectivos de todos los subniveles cargados, actores dinámicos, resultados crudos de PhysX y NavData/filtro activos.

No se creó `server/src/agolith_trace.rs`. Una implementación parcial tendría que inventar hits, clases o navegación para satisfacer `ClassifiedTrace`, o confundir una ausencia de datos con una lista nativa vacía. El backend explícito existente debe seguir devolviendo error mientras no se aporten esos datos.

Sí queda un parser/estructura reutilizable para la parte estática:

- `ExportAgolithNavTiles.java`: lee los headers nativos de los 712 tiles y exporta bounds, conteos y solapes con los ROOT.
- `LV_Agolith_NEwSimpleCollisions-objects.tsv`, `simple-static-mesh-transforms.tsv` y `simple-brush-transforms.tsv`: actores, referencias y transforms extraídos del subnivel.
- `cone-default-instance.tsv`, `cone-response-items.tsv`, `cone-response-2.tsv` y `cone-response-3.tsv`: perfil serializado del `BodySetup` de una malla usada en los spawns.
- Decompilaciones `decompiled-*/`: orden de hits, serializador Detour y proyección nativa.

## 1. Contrato que tendría que cumplir producción

`server/src/world_state.rs:152-157` define:

```text
classified_hits(TraceRequest) -> Result<Vec<ClassifiedHit>, AdjustmentError>
```

`TraceRequest` ya representa cada uno de los 25 barridos `Base±Z500`, la cápsula recibida, `ObjectMask=0x20005` y el extent nominal `(50,50,100)`. Para cada candidato el backend debe producir todos los hits en el orden posterior al ordenado nativo, con:

- `Location` e `ImpactPoint` reales de PhysX;
- `class_byte` resultado de `0x141460dd0`, incluidas las clases 3/8/9;
- `nav_byte=1` sólo si la proyección real acepta, y `2` si realmente rechaza.

Un `Vec` vacío es válido únicamente si la consulta del mundo terminó y no produjo hits. Falta de paquetes, formatos, actores, filtros o NavData debe ser un `AdjustmentError`, no una lista vacía. Tampoco se puede devolver ROOT como si se hubiese demostrado el agotamiento de los 25 candidatos.

## 2. Extracción verificada del PAK local

Origen instalado:

```text
E:\SteamLibrary\steamapps\common\Overprime\Overprime\Content\Paks\pakchunk0-WindowsClient.pak
```

Se usó `DecryptPakIndex.java` mediante Ghidra `-noanalysis -readOnly` sobre `OverprimeParallel`. Los resultados están en `pak/decrypt-*.tsv`:

- PAK versión 11; AES-256-ECB y SHA-1 del índice principal y del directorio completo coinciden.
- 135882 archivos en el directorio completo.
- `LV_Agolith_NEwSimpleCollisions.umap`: 708211 bytes inflados, paquete Unreal válido.
- `LV_Agolith_NEwSimpleCollisions.uexp`: 5422847 bytes inflados.
- `SM_SPL_Cone01.uasset`: 2783 bytes; `.uexp`: 30659 bytes.

Los extractos conservados están en `assets/`. Los BuiltData del subnivel simple contienen `MapBuildDataRegistry`, lightmaps y shadow maps; no aportan el mundo físico de los barridos. Sus binarios de iluminación se borraron después de catalogarlos.

## 3. `LV_Agolith_P`: niveles y NavData

El persistente tiene 212 exports. `RecastNavMesh-Default` es el export 160, tamaño 561218 y offset serial 179125. Después de sus propiedades UObject quedan 560712 bytes de datos de navegación. Propiedades demostradas en `recast-properties.tsv`:

- `AgentRadius=35`;
- cuatro `SupportedAreas` serializadas;
- `bNetLoadOnClient=true`;
- `RootComponent` export 181.

Hay 18 `LevelStreamingAlwaysLoaded`: Design, sounds, Optimized_Ivy01–06, BP, HLOD, NewP02, YH, YH02, YH03, NEwSimpleCollisions, Landscape, Tutorial y Lighting. Por tanto, el mundo de colisión no puede limitarse al subnivel simple sin demostrar las respuestas de los demás. El persistente también contiene `NavMeshBoundsVolume`, cuatro `NavModifierVolume` y sus `BrushComponent/BodySetup/Model`; esos volúmenes no son suelo de spawn.

## 4. Geometría y transforms del subnivel simple

`LV_Agolith_NEwSimpleCollisions` tiene 5076 exports:

| Clase | Cantidad |
|---|---:|
| `StaticMeshActor` / `StaticMeshComponent` | 467 / 467 |
| `BlockingVolume` | 119 |
| `ForceVolume` | 141 |
| `NavModifierVolume` | 656 |
| `NavLinkProxy` | 157 |
| `BodySetup` / `BrushComponent` | 916 / 916 |
| `Model` | 917 |

Los `StaticMeshComponent0` serializan `StaticMesh`, `RelativeLocation`, `RelativeRotation`, `RelativeScale3D` y, en algunos casos, `BodyInstance`. Los actores estáticos usan esos componentes como ROOT en las entradas revisadas. Los brushes enlazan `BrushBodySetup` y `Brush` y tienen transforms propios. Todo está resuelto por índice en los TSV de transforms; no se asignó geometría por apariencia visual.

Ejemplo numérico de `near-spawn-static-mesh-transforms.tsv`:

```text
actor=SM_SPL_Cone5
mesh=/Game/Environment/SimpleCollision/AlterOfPower/SM_SPL_Cone01.SM_SPL_Cone01
Location=(-830.5717,15898.364,1922.4373)
Rotation=(0,0,0)
Scale=(0.598196,0.598196,1)
```

Coincide en XY con `Point_PlayerSpawn1`, pero esta coincidencia no es un hit. En el radio de 2000 alrededor de Point1/Point6 aparecen cinco cones de Dawn y otras mallas simples; no aparece allí una malla estática equivalente para Dusk en este subnivel. Es una evidencia concreta de que hay que resolver los demás subniveles antes de cerrar los 25 barridos de ambos equipos.

## 5. `BodySetup`, `Model` y respuestas de objetos

Los `Model` de brushes contienen la topología BSP serializada. Los `BodySetup` contienen propiedades `KAggregateGeom` y datos cocinados PhysX; en los ejemplos aparecen `NSX\x01/CVXM` y datos `ICE`. La presencia de ambos formatos queda en `persistent-body-33-tail.bin`, `persistent-model-121-tail.bin` y `cone-body-0-tail.bin`.

`SM_SPL_Cone01` tiene tres exports:

```text
0 BodySetup    16168 bytes; 14127 bytes posteriores a propiedades
1 NavCollision  3533 bytes
2 StaticMesh   10954 bytes
```

Su `BodySetup.DefaultInstance` serializa:

```text
ObjectType          = ECC_WorldStatic
CollisionProfileName= BlockAll
OPSkillColliderObject = ECR_Overlap
FootIK                = ECR_Block
UnitHitDetection      = ECR_Block
```

Si ese `DefaultInstance` es el usado, el tipo entra por el bit 0 de `0x20005`. El componente del mapa no serializa un `BodyInstance` específico en esta malla, pero falta cerrar el CDO efectivo de `StaticMeshComponent` y el uso de `bUseDefaultCollision`; por eso no se afirma que `WorldStatic/BlockAll` sea ya la respuesta runtime del hit. Los nombres de las respuestas personalizadas tampoco resuelven por sí solos el alias del bit 17.

La geometría cocinada es suficiente como entrada para futuras consultas estáticas, pero todavía no se ha implementado el `SweepMulti` de cápsula contra las instancias PhysX. No se generó un plano ni un suelo sustituto.

## 6. Orden de hits y significado de `Location`

La ruta nativa queda fijada por:

```text
0x1434b56e0  recibe el buffer crudo de PhysX
0x14348f360  convierte cada entrada de 0x40 bytes mediante 0x14349b4c0
0x143490870  ordena el array de FHitResult de 0x88 bytes
0x141460dd0  copia esos hits y añade clase/navegación
```

`decompiled-followup/143490870.c` demuestra un orden por `FHitResult.Time` (`hit+4`) ascendente. Si los tiempos son iguales, ordena por el flag de penetración inicial (`hit+0x5d&1`), dejando los que no empiezan penetrando antes que los que sí empiezan penetrando. Dos hits idénticos en ambas claves no quedan estabilizados por una clave adicional; reproducir ese empate requiere conservar la secuencia cruda y el algoritmo de ordenado.

`decompiled-followup/14349b4c0.c` demuestra:

```text
hit.Time     = raw.Time / sweepLength
hit.Location = Start + (End-Start) * hit.Time
hit.ImpactPoint = posición de contacto suministrada por PhysX cuando está disponible
```

Así, `Location` es la posición de la cápsula en el impacto; no es el punto proyectado del navmesh ni el contacto del suelo. Este orden elimina la necesidad de adivinar el orden general del broadphase, pero no elimina la necesidad de obtener todos los impactos, tiempos, flags y actores correctos.

## 7. Formato Detour cerrado

Las únicas dos referencias de código a `VAND` localizadas en el PE fueron `0x143cd4e30` y `0x143cda49e` (`native-magic-functions.tsv`). La primera es el `addTile` nativo y comprueba:

```text
magic   = 0x444e4156  // bytes VAND
version = 7
verts   = tile + 0x74
```

Después coloca en secuencia polígonos de 0x20 bytes, links de 0x10, detail meshes de 0x0c, detail vertices de 0x0c, detail triangles de 0x04, BV nodes de 0x10 y conexiones off-mesh. Esto valida el header de 116 bytes usado por el parser.

`ExportAgolithNavTiles.java` produjo `nav-tiles-all.tsv` y `nav-tiles-summary.tsv`:

```text
declared_tile_count = 712
VAND headers        = 712
version 7 headers   = 712
```

La conversión demostrada en `0x143d65270` es:

```text
UE (X,Y,Z) -> Detour (-X,Z,-Y)
Detour (x,y,z) -> UE (-x,-z,y)
```

Con esa conversión, los bounds que solapan el extent nominal alrededor de los ROOT son:

| Puntos | Tile | Detour x/y/layer | Polys / verts | Bounds UE mínimos | Bounds UE máximos |
|---|---|---|---:|---|---|
| 1–3 | 679 | 0 / -17 / 1 | 8 / 22 | (-988,15808,1916) | (0,16796,2116) |
| 4–5 | 680 | -1 / -17 / 1 | 8 / 20 | (0,15808,1916) | (988,16796,2116) |
| 6–7 | 682 | -1 / 16 / 1 | 3 / 9 | (0,-16796,1966) | (988,-15808,2246) |
| 8–10 | 683 | 0 / 16 / 1 | 8 / 16 | (-988,-16796,1966) | (0,-15808,2186) |

**Estos solapes AABB no son resultados de proyección.** Sólo demuestran que existen tiles y polígonos cocinados en la región necesaria.

## 8. Algoritmo de proyección demostrado

La cadena exacta desde el clasificador es:

```text
0x141461812 ProjectPointToNavigation
0x143d318b0 NavigationSystemV1 / NavData por defecto
0x143d2aa20 selección de MainNavData
0x143d36e00 llamada virtual RecastNavMesh+0x220, vtable+0x18
0x143d64c40 exige NavImpl en RecastNavMesh+0x4c8
0x143d65270 conversión UE/Detour y consulta
0x143cdcf50 findNearestPoly modificado por UE
0x143ce6660 queryPolygons, hasta 128 referencias
0x143cd7780 closestPointOnPoly, incluidos detail triangles
```

La vtable `0x14566e0e8` tiene `0x143d64c40` en `+0x18`; el CDO `0x143d77830` crea el `NavImpl`. No es una suposición basada en un algoritmo Recast externo.

En `0x143cdcf50`, para cada polígono filtrado:

- se calcula el punto más cercano;
- se exige que la diferencia vertical esté dentro del extent;
- con el argumento nativo `param_8=0` del call site, se elige la menor distancia horizontal al cuadrado;
- si la nueva distancia horizontal está dentro de `0.0001` del mejor valor, desempata la menor diferencia vertical;
- `0x143d65270` vuelve a comprobar las tres diferencias contra el extent antes de devolver éxito.

El extent vertical puede ampliarse con `max(RecastNavMesh+0x4a4,0)`, campo identificado como `VerticalDeviationFromGroundCompensation`; el corte especial usa `1048576.0`. El CDO específico no escribe `+0x4a4` y el export no serializa esa propiedad, pero no se consultó una instancia runtime para cerrar su valor efectivo.

El filtro consulta flags include/exclude en `+0x210/+0x212` del filtro Detour. El constructor de `ANavigationData` crea el wrapper de filtro por defecto en `+0x360`, pero su implementación se completa durante el registro runtime. Por ello, los datos horneados y el algoritmo no bastan todavía para emitir `nav_byte=1` en una sesión concreta.

## 9. Límites que impiden producción

1. **Mundo físico completo.** Hay que instanciar los cuerpos de todos los subniveles cargados, con formas cocinadas, escalas/rotaciones, mobility, `CollisionEnabled`, ObjectType y respuestas efectivas. El catálogo de `BodySetup/Model` no es la escena PhysX registrada.
2. **Actores dinámicos.** La máscara incluye Pawn. Sus transforms, cápsulas/cuerpos, estados y componentes no están en el mapa horneado. En la ruta automática no se ignora al primer personaje.
3. **Clasificación.** `0x141460dd0` consulta clases, componentes y virtuals runtime. No es válido fijar todos los `class_byte` a cero para geometría estática ni ignorar las clases 3/8/9 sin ejecutar esa lógica.
4. **Hits crudos.** El orden posterior está demostrado, pero hacen falta los impactos reales, incluidos initial overlaps y empates. Un barrido analítico distinto que produzca otro conjunto no es un backend demostrado.
5. **NavData activo.** El export contiene la base horneada. La selección de MainNavData, filtro por defecto y posibles tiles/registraciones runtime pertenecen al `NavigationSystemV1` activo. Una comprobación de bounds no sustituye `ProjectPointToNavigation`.
6. **Compensación vertical.** Falta confirmar el valor runtime de `RecastNavMesh+0x4a4` antes de fijar el extent vertical efectivo.
7. **Cápsula.** Se mantiene como entrada del `TraceRequest`; no se duplicó el trabajo del agente que la está cerrando.

Una integración con un motor nativo que entregue los hits ordenados y clasificados, o una reproducción completa de PhysX/Detour más el estado runtime, cerraría estas faltas. Una consulta sólo a los triángulos/navmesh horneados sería un submodelo estático, no el backend pedido.

## 10. Verificación y limpieza

- Todas las consultas nativas usaron `analyzeHeadless -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly` en `ghidra/parallel-project/OverprimeParallel`; los `ghidra-*.log` conservan la ejecución.
- Los `summary.tsv` de las carpetas decompiladas registran `ok` para la evidencia usada.
- Los índices PAK verificaron SHA-1 y tamaños inflados; los paquetes conservados tienen magic Unreal válido.
- El parser Java recorrió 712/712 tiles y todos tienen versión 7.
- Sondas Rust `std` independientes reprodujeron los índices UObject, transforms, headers y respuestas; sus fuentes, ejecutables y PDB se borraron con `server/target/agolith-trace-probe`.
- Se borraron tails redundantes, índices PAK regenerables y BuiltData de iluminación. No hay tests permanentes ni archivos de producción nuevos.
- No se ejecutó el juego, una UI, descargas ni reinicios. No se editaron `game.rs`, `main.rs`, `lib.rs`, `world_state.rs`, `spawn.rs`, `spawn_rng.rs` ni módulos de otros agentes.

No se obtuvo un `hit.Location` aceptado numérico. Los vectores numéricos entregados son transforms, bounds de tiles y parámetros nativos; no se presentan como resultado de los barridos.
