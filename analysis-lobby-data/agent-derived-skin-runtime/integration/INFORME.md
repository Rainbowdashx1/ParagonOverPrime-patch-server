# Integración de Pawn completo para skins derivadas

## Resultado y etiqueta

**Fuente + investigación + validación offline.** Se cerró `InventoryManager` para las **186 clases derivadas** y se amplió `hero_skin_runtime` para construir planes Pawn con `SkillComponent` e `InventoryManager` en las **227 selecciones válidas**: 41 bases + 186 derivadas. **Soportadas: 227/227. Bloqueadas: 0.**

`match_spawner` acepta ahora héroe/skin del catálogo y conserva la asignación ordenada de tres NetGUID dinámicos. Las bases mantienen igualdad completa de planes y bytes frente a la implementación anterior.

Queda pendiente el registro y la sustitución de consultas en `game.rs` por el orquestador después de agent88. El diff exacto aparece en la sección 6 y fue compilado/ejercido sobre una copia temporal del `game.rs` vivo. No se editó el archivo de agent88 ni se desplegó código.

## 1. Alcance y estado vivo revisado

Archivos fuente modificados:

- `server/src/hero_skin_runtime.rs`: metadata/export de `InventoryManager`, planes completos, búsqueda inversa por NetGUID y conversión de error a `String`.
- `server/src/match_spawner.rs`: validación de las 227 parejas héroe/skin y reserva triple Pawn/Skill/Inventory.

Se conservaron sin cambios `hero_pawn.rs`, `pawn.rs`, `hero_classes.rs` y la integración de agent79. Tampoco se editaron `game.rs`, `main.rs`, `lib.rs`, `round*`, `overprime.rs`, `rooms.rs`, `patch_client`, plantillas, estado, lanzadores ni documentos compartidos.

Antes de trabajar se leyeron `AGENTS.md`, los cuatro documentos operativos de `docs/`, el informe anterior de skins y el inventario de agent79. Se comprobó el código vivo de `hero_pawn.rs`, `pawn.rs`, `match_spawner.rs`, `game_inventory_runtime.rs`, `game.rs` y `lib.rs`.

Había cinco servicios activos usando `server/target/debug/overprime-local-server.exe`: CDN 18080, login 19000, frontal 19001, UDP 7777 y ping 27760. UDP conserva `--round-teams-file`, seed/skip/rule cero. No se detuvo, reinició ni reemplazó ninguno.

## 2. Cierre demostrado de InventoryManager

Se amplió `../scripts/AuditDerivedHeroSkins.java` y se ejecutó con Ghidra `OverprimeParallel`, `-noanalysis -readOnly`, sobre una instantánea temporal y el PAK instalado. Cada una de las 186 clases debía cumplir simultáneamente:

1. Un único export `Inventory Manager` bajo el CDO de la clase derivada.
2. `FName number = 0`.
3. Clase resuelta exactamente `/Script/Overprime.PSInventoryManager`.
4. Template resuelto exactamente al componente del CDO del héroe base.
5. Export serial presente y consumible; todos tienen tamaño serial 53.

Resultado: **186/186 cerrados**, sin diferencias ni bloqueados. La ruta derivada exacta es:

```text
/Game/InGame/Heroes/Hero_<base>.Default__Hero_<base>_C.Inventory Manager
```

Las clases base conservan su arquetipo ya demostrado:

```text
/Game/InGame/Heroes/OP_CharacterBP.Default__OP_CharacterBP_C.Inventory Manager
```

`../inventory-managers.tsv` contiene por skin: clase derivada, export, outer, clase del manager, template, tamaño y SHA-256 del serial. `../summary.tsv` registra `base_inventory_template_count=186`; `../blocked-skins.tsv` permanece vacío.

El runtime no se limita a reutilizar el nombre. Conserva el arquetipo exacto en `HeroSkinInventoryManagerMetadata` y exige que los mappings usen la clase/paquete de la skin seleccionada.

## 3. API completa de hero_skin_runtime

Nuevos elementos:

```rust
pub struct HeroSkinInventoryManagerMetadata {
    pub class_path: &'static str,
    pub wire_name: &'static str,
    pub archetype_path: String,
}

HeroSkinRuntime::inventory_manager_metadata()

hero_skin_runtime_by_local_net_guids(
    hero_id, class_net_guid, package_net_guid
) -> Option<HeroSkinRuntime>

hero_skin_inventory_manager_export(
    hero_id, skin_id, pawn_net_guid, manager_net_guid, mapped_net_guids
) -> Result<NetObjectReference, HeroSkinRuntimeError>

encode_hero_skin_inventory_manager_exports(
    hero_id, skin_id, pawn_net_guid, manager_net_guid, mapped_net_guids
) -> Result<(Vec<u8>, usize), HeroSkinRuntimeError>
```

`pawn_plan_for_hero_skin` admite ahora las cuatro combinaciones:

- sin componentes;
- sólo `SkillComponent`;
- sólo `InventoryManager`;
- ambos componentes.

Para derivadas, la apertura se reconstruye en orden:

```text
clase/paquete derivado -> SkillComponent opcional -> InventoryManager opcional
```

La lista de mappings usada para validar el manager incluye el Skill ya reservado. Se rechazan GUID impar/nulo, colisiones Pawn/Skill/Inventory, outer ausente, class/package base en una selección derivada y GUID de clase/paquete incoherentes.

Las bases siguen delegando en `pawn_plan_for_hero`, `hero_skill_component_export` y `hero_inventory_manager_export`. Por ello no cambia su serialización.

`hero_skin_runtime_by_local_net_guids` resuelve las 227 selecciones sin exigir un campo `skin_id` nuevo en `PawnSnapshot`. La conversión `From<HeroSkinRuntimeError> for String` permite usar `?` en las funciones actuales de `GameConnection` que devuelven `Result<_, String>`.

Se eliminó el rechazo `UnsupportedDerivedInventoryManager`: las 186 rutas ya están cerradas.

## 4. Integración de match_spawner y NetGUID

Nuevos tipos/funciones:

```rust
pub struct ConnectionSpawnNetGuids {
    pub pawn: u32,
    pub skill_component: u32,
    pub inventory_manager: u32,
}

pub fn reserve_connection_spawn_net_guids(
    player_ids: &mut PlayerIdAllocator
) -> Result<ConnectionSpawnNetGuids, String>
```

La reserva conserva exactamente el orden anterior:

```text
allocate_pawn_net_guid
allocate_component_net_guid  // SkillComponent
allocate_component_net_guid  // InventoryManager
```

Primeras reservas comprobadas:

```text
primera: Pawn 8,  Skill 22, Inventory 24
segunda: Pawn 26, Skill 28, Inventory 30
```

La sonda realizó 128 reservas: 384 GUID dinámicos pares únicos y disjuntos de los 454 GUID impares class/package.

`validate_spawn_hero_skin` usa `unlocked_catalog::validate_skin`, comprueba conversión de IDs y exige relación héroe/skin. El flujo conserva el `skin_id` real al crear `WorldCharacter` y al llamar `queue_hero_pawn_spawn_with_components`. El campo legacy `base_skin_id` se mantiene para no romper tipos existentes, pero transporta el ID seleccionado, base o derivado.

Hasta que el orquestador aplique la sección 6, el `game.rs` vivo todavía rechaza una derivada en su guarda local. `match_spawner` queda preparado sin introducir una dependencia sobre un módulo todavía no registrado y sin romper el crate/agent88.

## 5. Validación real

### Sonda de API y planes

Compilación con módulos reales:

```text
rustc --edition=2024 -D warnings <sonda> : OK
```

Resultados de `verification.txt`:

- 227 selecciones válidas; 186 derivadas soportadas y 0 bloqueadas.
- 186 managers con clase, nombre, número, serial y template exactos.
- **908 planes** decodificados: 227 × cuatro combinaciones opcionales.
- **227 planes completos** con Skill + Inventory.
- Mappings, clase/paquete, transform, actor y layout verificados en cada apertura.
- 186 exports de manager derivados idénticos al base usando los mismos GUID dinámicos.
- 227 búsquedas inversas por NetGUID y 454 class/package únicos.
- **164 planes base idénticos** a `pawn_plan_for_hero`: 41 héroes × cuatro combinaciones. La igualdad incluye mappings, payloads, bunches, bits y pasos.
- 128 reservas triples sin colisiones.
- IDs inválidos, mismatch héroe/skin, skin desconocida, class/package incorrectos, manager impar, colisión y mappings ausentes rechazados.

### Prueba del handoff del orquestador

Se copió temporalmente el `game.rs` vivo bajo `server/target`, se aplicó únicamente el diff de la sección 6 y se compiló con `-D warnings`. La misma batería de 908 planes pasó. Resultado: `verification-orchestrator.txt`.

El `game.rs` de producción no fue editado.

### Crate vivo

Comandos aislados, sin tocar el ejecutable activo:

```text
rustfmt --edition 2024 --check hero_skin_runtime.rs match_spawner.rs : OK
cargo fmt --manifest-path server/Cargo.toml -- --check              : OK
cargo check --offline --target-dir <target-temporal>                 : OK
cargo test --offline --target-dir <target-temporal>                  : OK
cargo build --offline --target-dir <target-temporal>                 : OK
```

Cargo test pasó en lib, main, `patch_client` y doc-tests; el proyecto define 0 pruebas permanentes. Las sondas cubren el módulo todavía no registrado.

Hashes de fuentes y evidencias: `hashes.sha256`. En este corte:

```text
hero_skin_runtime.rs  3c8ac9347e8530949bfadb4482663028de2b3b196cddaf20416fc60fc39495c5
match_spawner.rs      68e140e29fb407900347e47a4aacc3020eab44fc7e4649149ebdd5659022631b
inventory-managers.tsv 30b1f3beea4ad38cc5ae281c6e103cfbcc83de76af94c9b233f3262c1a09f103
```

## 6. Handoff mínimo para el orquestador

Aplicar después de terminar agent88 y repetir entonces la búsqueda de llamadas base por si cambió el archivo.

### 6.1 `server/src/lib.rs`

Añadir una línea junto a los módulos de héroe:

```rust
pub mod hero_skin_runtime;
```

### 6.2 Imports de `game.rs`

Sustituir los imports base usados para Pawn por:

```rust
use crate::hero_skin_runtime::{
    hero_skin_pawn_plan_config, hero_skin_runtime, hero_skin_runtime_by_local_net_guids,
    pawn_plan_for_hero_skin,
};
```

### 6.3 `queue_hero_pawn_spawn_with_optional_components`

Reemplazar la guarda base:

```rust
let runtime = hero_skin_runtime(hero_id, skin_id)?;
```

Usar esa resolución en las cuatro líneas siguientes:

```rust
let hero_net_guids = runtime.net_guids();
let mut config = hero_skin_pawn_plan_config(actor_net_guid, hero_id, skin_id)?;
let metadata = runtime.network_metadata();
let plan = pawn_plan_for_hero_skin(config, hero_id, skin_id, transform)?;
```

Las asignaciones actuales de Skill, Inventory, PC/PS, canales y secuencias se conservan entre esas líneas. Actualizar también los textos `base skin` a `selected skin` para describir el comportamiento integrado.

### 6.4 `validate_pawn_snapshot`

Sustituir el bloque `local_hero_net_guids` + comparación base por:

```rust
hero_skin_runtime_by_local_net_guids(
    pawn.hero_id,
    pawn.class_net_guid,
    pawn.package_net_guid,
)
.ok_or_else(|| format!("unknown Pawn hero/skin class for hero {}", pawn.hero_id))?;
```

La propia búsqueda exige igualdad exacta de class/package. No hace falta modificar `PawnSnapshot`.

### 6.5 `encode_remote_pawn_bunches`

Antes de construir el config:

```rust
let runtime = hero_skin_runtime_by_local_net_guids(
    pawn.hero_id,
    pawn.class_net_guid,
    pawn.package_net_guid,
)
.ok_or_else(|| format!("unknown remote Pawn hero/skin class for hero {}", pawn.hero_id))?;
```

Sustituir las dos llamadas base:

```rust
let mut config = hero_skin_pawn_plan_config(
    pawn.actor_net_guid,
    pawn.hero_id,
    runtime.skin_id(),
)?;

let plan = pawn_plan_for_hero_skin(
    config,
    pawn.hero_id,
    runtime.skin_id(),
    pawn.transform,
)?;
```

Con este diff, la ruta de `match_spawner` usa la clase derivada, el spawn local exporta ambos componentes y la replicación remota conserva la misma selección sin nuevos campos de snapshot.

## 7. Bloqueos, límites y limpieza

- **Bloqueo de metadata por skin: ninguno.** Las 227 tienen planes completos cerrados offline.
- **Integración viva pendiente:** `lib.rs` no registra aún el módulo y el `game.rs` de agent88 conserva las consultas base hasta el handoff anterior.
- No se afirma IA, VSIA, partida, apariencia visual ni aceptación por el cliente. Esta fase valida assets, mappings y serialización local.
- No se desplegó ni reinició ningún servicio.
- Las copias de `game.rs`, fuentes de sondas, EXE/PDB, instantánea Ghidra y targets Cargo temporales se eliminaron al terminar. Los logs, tablas, hashes y resultados quedan en este directorio y en el directorio padre.

## 8. Archivos de esta fase

- Fuente: `server/src/hero_skin_runtime.rs`, `server/src/match_spawner.rs`.
- Investigación reproducible: `../scripts/AuditDerivedHeroSkins.java`.
- Evidencia assets: `../inventory-managers.tsv`, `../class-audit.tsv`, `../summary.tsv`, `../supported-skins.tsv`, `../blocked-skins.tsv`.
- Fase: `INFORME.md`, `ghidra-inventory.log`, `verification.txt`, `verification-orchestrator.txt`, `hashes.sha256`.
