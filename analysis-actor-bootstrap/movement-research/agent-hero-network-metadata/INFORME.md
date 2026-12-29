# Metadata de red para las 41 clases base de héroe

## Resultado

Las 41 clases de `server/src/hero_classes.rs` quedan cerradas y comparten una única variante:

| Campo | Valor común |
|---|---:|
| Propiedades net propias añadidas por OP_CharacterBP/héroe | 0 |
| UFunctions net propias añadidas | 0 |
| `SerializeInt.max` | **50** |
| Comandos RepLayout | **53** |
| ReplicatedMovement wire | **6** |
| Owner wire | **15** |
| APawn.PlayerState wire | **19** |
| APawn.Controller wire | **20** |

No hay clases sin cerrar ni variantes por `hero_id`. Las 41 herencias son directas:

```text
Hero_<nombre>_C -> OP_CharacterBP_C -> AOP_Character
```

No aparecen clases intermedias especiales en los 41 assets base.

Producción nueva: `server/src/hero_network_metadata.rs`. No modifica `hero_classes.rs`, mappings NetGUID ni código de conexión.

## 1. Catálogo y assets

Una sonda std temporal leyó los 41 registros reales de `hero_classes.rs` y los cruzó con `pak-map-files-all.tsv`. `hero-assets.tsv` conserva ID, skin, package, class y offsets pak.

`BatchExtractHeroAssets.java` ejecutó dentro de Ghidra:

- una única apertura y verificación SHA1 del índice primario;
- extracción de 41 pares `.uasset/.uexp` más OP_CharacterBP;
- verificación de magic package, tamaños y hashes SHA256;
- 84 archivos en total, sin índices monolith/maps temporales.

`asset-extraction.tsv` contiene los 84 hashes. Twinblast y OP_CharacterBP coinciden byte por byte con los hashes cerrados en la investigación anterior.

## 2. Propiedades propias

El parser no reutiliza el supuesto de que Twinblast carece de campos. Recorre cada serial de clase y localiza listas FProperty completas:

- FName de tipo y nombre;
- `inheritedFieldData=0x00200001` en campos de nivel superior;
- ArrayDim, ElementSize, PropertyFlags y RepNotify;
- datos específicos de Struct/Object/Bool y recursión de Array/Set/Map.

La cabecera empírica de functions no es uniforme entre packages; por ello se escanea todo el serial y se exige consumo completo de la lista. Cualquier lista plausible no soportada impide cerrar la clase.

Además, un segundo barrido independiente busca firmas de campos net en todo el serial y exige que coincida exactamente con la lista seleccionada.

Resultados:

- 42 clases analizadas: 41 héroes + OP_CharacterBP;
- 121 propiedades propias encontradas y exportadas en `class-properties.tsv`;
- **0 con flag net `0x20`**;
- varias clases sí tienen campos no-net; no se confunde ausencia de campos con ausencia de campos net;
- Twinblast contiene 22 campos no-net en esta lectura completa y OP_CharacterBP 33, manteniendo ambos `net_property_count=0`.

`class-layout-details.tsv` contiene property count, net count, offsets y padre por clase.

## 3. UFunctions propias

Para cada export se exige:

- outer igual al export de la clase;
- clase importada exactamente `Function`;
- serial suficiente para leer flags en la posición demostrada por `UFunction::Serialize`.

Se conservan flags y `super_index`. Una función net cuenta como propia para el máximo cuando tiene flag `0x40` y `super_index=0`; un override no incrementa el field count.

`class-functions.tsv` audita **356 UFunctions**:

- 0 con flag net;
- 0 funciones net propias;
- 0 incrementos de `SerializeIntMax`.

## 4. Herencia, máximos y handles

AOP_Character aporta el máximo nativo 50 y 53 comandos RepLayout. Para cada clase BP:

```text
child.SerializeIntMax =
    parent.SerializeIntMax + own_net_properties + own_net_functions
```

Todas las sumas son cero, por lo que las 41 clases conservan 50.

Los comandos de propiedades heredadas se construyen padre→hijo. Como ninguna clase añade propiedades net, también conservan los 53 comandos nativos y los handles:

```text
ReplicatedMovement = 6
Owner              = 15
PlayerState        = 19
Controller         = 20
```

`hero-layouts.tsv` contiene las 41 cadenas y valores. `required-parent-assets.tsv` queda únicamente con su cabecera: no faltan assets.

## 5. API Rust

```rust
pub struct HeroNetworkMetadata {
    pub own_net_properties: u32,
    pub own_net_functions: u32,
    pub serialize_int_max: u32,
    pub rep_layout_command_count: u32,
    pub replicated_movement_wire_handle: u32,
    pub owner_wire_handle: u32,
    pub pawn_player_state_wire_handle: u32,
    pub pawn_controller_wire_handle: u32,
}

pub const SHARED_HERO_NETWORK_METADATA: HeroNetworkMetadata;
pub const HERO_NETWORK_METADATA_IDS: [u32; 41];

pub fn hero_network_metadata(hero_id: u32)
    -> Option<&'static HeroNetworkMetadata>;
```

La lista explícita de IDs evita asignar defaults a IDs desconocidos. `hero_network_metadata` devuelve `None` fuera de los 41.

Packages, classes y NetGUID siguen perteneciendo a `hero_classes.rs`; no se duplican en este módulo.

## 6. Vectores y validación

`ExportHeroNetworkMetadataVectors.java` comprobó de forma independiente:

- 41 IDs únicos y 41 layouts cerrados;
- package/class exactos contra `hero-assets.tsv`;
- 42 detalles de clase cerrados;
- 41 padres directos OP_CharacterBP;
- OP_CharacterBP con padre AOP_Character;
- una única variante.

Salidas: `metadata-vectors.tsv` y `catalog-validation.tsv`.

Una sonda Cargo temporal compiló los archivos reales `hero_classes.rs` y `hero_network_metadata.rs`:

```text
41/41 IDs, skins, packages y classes exactos
41/41 lookups y ocho campos metadata exactos
121/121 propiedades auditadas sin flag net
356/356 UFunctions auditadas sin flag net
84/84 hashes de extracción presentes; hashes Twinblast/OP exactos
1 variante compartida; 0 clases abiertas
IDs desconocidos: None
cargo test: 3 passed, 0 failed
cargo fmt --check: PASS
cargo build: PASS
rustc standalone --deny warnings: PASS
```

Los resultados se resumen en `metadata-validation.tsv`.

## 7. Límites

1. El alcance son las 41 clases base del catálogo, no las skins `_0101`, `_0201`, `_0301`, etc. Esas subclases requieren su propia cadena si se seleccionan como clase runtime.
2. Los datos describen el layout estático de los assets analizados; no incluyen cambios runtime de flags ni configuración de consola.
3. No se modificaron mappings NetGUID, spawn, GameConnection ni framing de RPC.
4. No se añadió el módulo a `lib.rs` por la restricción de alcance.
