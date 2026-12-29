# CharacterData de las 41 clases base de héroe

## Resultado

Quedan cerrados `capsule_radius+0x46c` y `capsule_half_height+0x468` para las 41 clases base. **No son idénticas**: hay 21 variantes de radio/altura. Once héroes conservan el par nativo 42/96; 26 serializan un radio propio y 19 una altura propia en su `CollisionCylinder`.

La escala necesita separar dos campos:

- `RelativeScale3D` inicial (`+0x134/+0x138/+0x13c`) es `(1,1,1)` en el constructor de escena y ninguno de los 41 CDO/capsules ni OP_CharacterBP serializa un override.
- `capsule_scale` usado por el ajuste (`+0x1e0/+0x1e4/+0x1e8`) es `ComponentToWorld.Scale3D`, es decir, estado del transform de mundo. Debe suministrarse como entrada runtime para un personaje ya existente; no se publica como una constante actual por `hero_id`.

Producción nueva: `server/src/hero_collision.rs`. Expone metadata estática de dimensiones, una función que recibe la escala de mundo actual y una variante explícita para el root recién inicializado. Los IDs desconocidos devuelven `None`.

La tabla completa con valores decimales, bits IEEE-754 y origen de cada campo está en `hero-collision-values.tsv`.

## 1. Cadena nativa de constructores

Las direcciones de registro son thunks. El desensamblado lineal resolvió sus destinos antes de atribuir los valores:

| Nivel | Escritura de radio `+0x46c` | Escritura de altura `+0x468` |
|---|---:|---:|
| `UCapsuleComponent`, implementación `0x1434b9230` | `0x1434b927d`: `0x41b00000` = 22 | `0x1434b9287`: `0x42300000` = 44 |
| `ACharacter`, implementación `0x1434914c0` | `0x143491686`: `0x42080000` = 34 | `0x143491690`: `0x42b00000` = 88 |
| `AOP_Character`, implementación `0x1415bcee0` | `0x1415bd182`: `0x42280000` = 42 | `0x1415bd18c`: `0x42c00000` = 96 |

Por tanto 42/96 no procede de una convención Unreal: son las escrituras concretas de `AOP_Character` después de crear su capsule. `ACharacter` también fija `RootComponent = CapsuleComponent` en `decompiled-native-targets/1434914c0.c:82-94`.

Los thunks y las instrucciones completas están en:

- `constructor-thunks.instructions.tsv`
- `native-constructor-instructions.tsv`
- `decompiled-native-targets/`
- `decompiled-constructor-chain/`

OP_CharacterBP y cada héroe aplican después sus overrides de CDO. Una dimensión ausente hereda individualmente 42 o 96; por ejemplo, Rampage cambia sólo radio a 70 y conserva altura 96, mientras Revenant cambia sólo altura a 104 y conserva radio 42.

## 2. Revisión de los 42 paquetes

`ExportHeroCollisionAssets.java` leyó en una ejecución Ghidra:

- los 41 pares `.uasset/.uexp` ya extraídos en `movement-research/agent-hero-network-metadata/assets`;
- `OP_CharacterBP.uasset/.uexp`;
- el CDO y `CollisionCylinder` de cada paquete;
- clase, template y outer del template;
- todas las propiedades del capsule y las propiedades relevantes del CDO.

Se exigió un CDO y un capsule por paquete, consumo válido de sus listas de propiedades y tamaño serial coherente. Los 42 objetos terminaron con cuatro bytes de terminador; sus hex completos están en `asset-capsule-objects.tsv`.

La cadena de templates es uniforme:

```text
Hero_X.CollisionCylinder
  -> Default__OP_CharacterBP_C.CollisionCylinder
  -> Default__OP_Character.CollisionCylinder
```

OP_CharacterBP no serializa radio, altura ni escala; su capsule contiene el delegate y `bVisible`. Las variantes aparecen en los CDO de héroe. Resultados:

```text
paquetes                              42
héroes                                41
overrides CapsuleRadius               26
overrides CapsuleHalfHeight           19
ambos valores nativos 42/96           11
pares radio/altura distintos          21
overrides RelativeScale3D              0
```

`asset-capsule-properties.tsv` conserva cada override y su hex. `collision-validation.tsv` resume las comprobaciones.

## 3. Escala inicial y escala usada por la traza

El constructor `0x143522ef0` escribe directamente `1.0f` en el vector relativo:

```text
0x14352301a  carga 0x3f800000
0x143523033  duplica X/Y
0x143523036  escribe +0x134/+0x138
0x14352303e  escribe +0x13c = 1.0f
```

El mismo constructor inicializa el transform en `+0x1c0`: rotación, traslación `+0x1d0` y escala `+0x1e0`. Ésta última se construye desde globales en `0x143523005–0x143523013`; los bytes estáticos de esas globales están en `native-constructor-constants.tsv` y no se interpretaron como valores runtime. El transform posterior depende del estado del componente.

Para el ajuste de spawn se debe usar:

```text
capsule_scale = (component[+0x1e0], component[+0x1e4], component[+0x1e8])

scaled_radius     = min(capsule_scale.x, capsule_scale.y) * capsule_radius
scaled_halfheight = capsule_scale.z * capsule_half_height
```

Para un root recién inicializado, sin override CDO ni cambio runtime, la escala por defecto es `(1,1,1)`. Para el segundo y siguientes spawns, el ajuste usa el primer personaje existente: si su transform o dimensiones cambiaron desde su creación, hay que conservar esos valores actuales en `WorldCharacter.character`, no reconstruirlos sólo desde la tabla.

## 4. Valores por héroe

`R` y `H` son los floats base en `+0x46c/+0x468`. Con escala inicial 1 coinciden con las dimensiones escaladas. “nativo” significa herencia de la escritura AOP correspondiente; “CDO” significa override serializado en `CollisionCylinder`.

| Hero ID | Clase | R | H | Origen R/H |
|---:|---|---:|---:|---|
| 1001 | Murdock | 42 | 96 | nativo/nativo |
| 1002 | Twinblast | 42 | 96 | nativo/nativo |
| 1003 | Muriel | 35 | 99 | CDO/CDO |
| 1004 | Rampage | 70 | 96 | CDO/nativo |
| 1005 | Kallari | 35 | 96 | CDO/nativo |
| 1006 | Grux | 54.225006 | 98.769066 | CDO/CDO |
| 1007 | Steel | 62.300358 | 113.859535 | CDO/CDO |
| 1009 | Sparrow | 32 | 96 | CDO/nativo |
| 1010 | Sevarog | 43 | 125.06655 | CDO/CDO |
| 1011 | Kwang | 32 | 96 | CDO/nativo |
| 1012 | Gideon | 35 | 92.5 | CDO/CDO |
| 1013 | TheFey | 35 | 82 | CDO/CDO |
| 1014 | Shinbi | 36.7338 | 87.23128 | CDO/CDO |
| 1015 | Revenant | 42 | 104 | nativo/CDO |
| 1016 | Aurora | 32 | 96 | CDO/nativo |
| 1017 | Phase | 32 | 96 | CDO/nativo |
| 1018 | Adele | 42 | 87 | nativo/CDO |
| 1019 | Belica | 32 | 96 | CDO/nativo |
| 1020 | FengMao | 42 | 96 | nativo/nativo |
| 1021 | Grim | 62.300358 | 113.859535 | CDO/CDO |
| 1022 | Howitzer | 70 | 96 | CDO/nativo |
| 1023 | Khaimera | 42 | 96 | nativo/nativo |
| 1024 | Boris | 55 | 116.5 | CDO/CDO |
| 1025 | Narbash | 42 | 96 | nativo/nativo |
| 1026 | Gadget | 32 | 96 | CDO/nativo |
| 1027 | Countess | 32 | 96 | CDO/nativo |
| 1028 | Serath | 42 | 96 | nativo/nativo |
| 1029 | Greystone | 40 | 99 | CDO/CDO |
| 1030 | Zena | 42 | 96 | nativo/nativo |
| 1031 | Dekker | 42 | 96 | nativo/nativo |
| 1032 | Drongo | 42 | 96 | nativo/nativo |
| 1033 | Wraith | 42 | 96 | nativo/nativo |
| 1034 | Riktor | 52 | 115 | CDO/CDO |
| 1035 | Morigesh | 38 | 90 | CDO/CDO |
| 1036 | Wukong | 42 | 96 | nativo/nativo |
| 1037 | Iggy | 42 | 85 | nativo/CDO |
| 1038 | Yin | 36 | 87 | CDO/CDO |
| 1040 | Crunch | 52 | 115 | CDO/CDO |
| 1041 | Terra | 42 | 105.6 | nativo/CDO |
| 1042 | Maco | 32 | 82 | CDO/CDO |
| 1043 | Marty | 35 | 96 | CDO/nativo |

Los bits exactos de los valores no enteros —Grux, Steel/Grim, Sevarog, Shinbi y Terra— están en `hero-collision-values.tsv` y fueron comparados contra el módulo Rust.

## 5. API Rust

El módulo reutiliza `spawn::CharacterData` y `spawn::Vec3`; no define una estructura incompatible.

```rust
pub const DEFAULT_RELATIVE_CAPSULE_SCALE: Vec3;
pub const HERO_COLLISION_METADATA: [HeroCollisionMetadata; 41];

pub fn hero_collision_metadata(
    hero_id: u32,
) -> Option<&'static HeroCollisionMetadata>;

pub fn hero_character_data(
    hero_id: u32,
    capsule_scale: Vec3,
) -> Option<CharacterData>;

pub fn default_hero_character_data(
    hero_id: u32,
) -> Option<CharacterData>;
```

Uso para un personaje recién creado con root y escala iniciales:

```rust
let character = default_hero_character_data(hero_id)
    .ok_or(/* hero desconocido */)?;
```

Uso cuando ya se conoce el world scale actual:

```rust
let character = hero_character_data(hero_id, current_component_world_scale)
    .ok_or(/* hero desconocido */)?;
```

El `CharacterData` resultante puede pasarse por valor a `match_spawner::spawn_first_for_connection`. Para el ajuste automático posterior, los datos deben ser los del personaje ya presente que selecciona `UnitManager`, no necesariamente los del nuevo héroe que está entrando.

`default_hero_character_data` está deliberadamente separado de `hero_character_data`: el primero representa el estado inicial; el segundo acepta el estado runtime. IDs como 1008, 1039, 1044 y cualquier otro fuera de los 41 devuelven `None` en las tres consultas.

## 6. Límites

- Los valores de radio/altura cerrados son los defaults efectivos de las 41 clases base después de aplicar CDO. No se afirmó que ninguna habilidad o transición posterior pueda modificarlos; si `+0x468/+0x46c` cambia runtime, deben usarse esos valores actuales.
- `+0x1e0/+0x1e4/+0x1e8` es world scale y no una propiedad constante del asset. La escala relativa inicial compartida sí quedó cerrada.
- No se infirieron dimensiones para skins, variantes `0301`, clones u otras clases fuera del catálogo de 41.
- No se ejecutó una sesión para capturar transforms runtime; la API deja esa entrada explícita.
- `server/src/lib.rs` no registra todavía `hero_collision`, porque su edición estaba fuera del alcance. La sonda compiló los archivos reales directamente.

## 7. Verificación y limpieza

El análisis nativo y la extracción CDO usaron `OverprimeParallel`, `-noanalysis -readOnly` y el `JAVA_HOME` indicado. Los logs `ghidra-*.log` documentan las ejecuciones conservadas.

Dos sondas Rust temporales bajo `server/target` compilaron `spawn.rs` y `hero_collision.rs` reales con `rustc --edition=2024 --deny warnings` y comprobaron:

- 41/41 IDs únicos y templates correctos;
- 42 paquetes consumidos;
- 82/82 campos float bit a bit contra los assets/herencia nativa;
- 26 overrides de radio, 19 de altura, 11 pares nativos y 21 variantes;
- escala relativa inicial `(1,1,1)` y cero overrides;
- fórmula con escala `(2,3,4)` para los 41 héroes;
- `None` para cinco IDs desconocidos;
- generación de `hero-collision-values.tsv` y `collision-validation.tsv`.

Resultado final de la sonda generadora:

```text
generated and validated 41 collision rows, 21 variants, exact bits, scale input, and unknown IDs
```

`rust-validation.tsv` conserva la primera validación independiente y `collision-validation.tsv` la generación final. Todos los fuentes, ejecutables y PDB temporales fueron borrados. No se añadieron tests permanentes, dependencias ni archivos de build, y no se modificaron los módulos prohibidos.
