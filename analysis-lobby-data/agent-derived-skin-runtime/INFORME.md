# Runtime local de clases Pawn para skins derivadas

## Resultado

Se cerró la metadata estática y el plan de serialización para las **186 skins no base** del catálogo: **186 soportadas y 0 bloqueadas**. Junto con las 41 bases, `server/src/hero_skin_runtime.rs` resuelve las **227 selecciones** existentes.

Cada derivada tiene paquete y clase propios en el PAK, hereda directamente de la clase de su héroe base y conserva la metadata de red y movimiento del base. El Pawn debe exportar su clase/paquete derivado; no se sustituye por `Hero_<base>_C`.

La lista completa, con ruta, padre y NetGUID local por skin, está en `supported-skins.tsv`. `blocked-skins.tsv` contiene únicamente la cabecera: no hay entradas bloqueadas en esta revisión.

## 1. Ruta nativa y rutas exactas de clase

La exportación Ghidra nueva confirma:

```text
FUN_141531dd0 = GetHeroClassBySkinID
  busca la fila por SkinID
  toma la cadena HeroBP de esa fila
  carga el objeto de clase

FUN_141713f60 = UOPUnitManager.SpawnUnit
  llama a FUN_141531dd0
  pasa la clase resultante a FUN_143612200 = SpawnActor
```

Evidencia: `native/141531dd0.c:17-35`, `native/141713f60.c:33-38,81-90` y `native/summary.tsv`, con 2/2 decompilaciones `ok`.

Para las 186 filas no base se comprobaron simultáneamente:

1. La fila real `DT_HeroSkin` y su `SkinID`, sin completar huecos ni derivar IDs.
2. Los archivos `Overprime/Content/InGame/Heroes/<HeroBP>.uasset/.uexp` en el PAK instalado.
3. Un único export de clase `<HeroBP>_C` de tipo `BlueprintGeneratedClass`.
4. Un único CDO `Default__<HeroBP>_C` asociado a esa clase.
5. El padre resuelto mediante `FPackageIndex`, sin inferirlo del nombre.

La ruta de cada selección es, con el `HeroBP` real de su fila:

```text
/Game/InGame/Heroes/<HeroBP>.<HeroBP>_C
```

y la cadena cerrada para las 186 es:

```text
<HeroBP>_C
  -> Hero_<base>_C
  -> OP_CharacterBP_C
  -> AOP_Character
```

Los dos últimos niveles y su metadata base están cerrados en `analysis-actor-bootstrap/movement-research/agent-hero-network-metadata/`. La relación nueva y exacta por skin está en `class-audit.tsv` y `supported-skins.tsv`.

## 2. Qué se reutiliza y qué requiere export propio

| Metadata | Resultado para las 186 derivadas | Criterio |
|---|---|---|
| Propiedades net propias | **0**; se reutiliza el máximo base | Se consumieron 25 campos propios no-net y el barrido independiente coincidió con las listas seleccionadas |
| UFunctions net propias | **0**; se reutiliza el máximo base | 26 exports de función auditados, todos sin flag net `0x40` |
| `SerializeInt.max` | **50**, reutilizado | Padre directo base y cero propiedades/funciones net añadidas |
| Comandos RepLayout | **53**, reutilizados | Ninguna derivada añade propiedades net |
| `ReplicatedMovement` wire | **6**, reutilizado | Mismo layout base |
| `Owner` wire | **15**, reutilizado | Mismo layout base |
| `APawn.PlayerState` wire | **19**, reutilizado | Mismo layout base |
| `APawn.Controller` wire | **20**, reutilizado | Mismo layout base |
| Niveles de movimiento | Location=0, Velocity=0, Rotation=0; reutilizados | No aparecen `ReplicatedMovement`, sus tres niveles ni `GatherCurrentMovement` en los names de las derivadas |
| Clase/paquete del Pawn | **Export propio obligatorio** | La ruta derivada es distinta y no puede reutilizar el mapping de la clase base |
| `SkillComponent` clase | `/Script/Overprime.OPSkillComponent`, reutilizado | Los 186 exports lo resuelven exactamente |
| `SkillComponent` wire name | `SkillComponent`, reutilizado | `FName number=0` en los 186 |
| Outer dinámico | El Pawn dinámico; flags componente `3`, outer `2` | Misma forma wire que el base |
| `SkillComponent` arquetipo | **Template del CDO del héroe base**, reutilizado por herencia | Ruta exacta por skin en `skill-components.tsv` |

La ruta del arquetipo derivado es:

```text
/Game/InGame/Heroes/Hero_<base>.Default__Hero_<base>_C.SkillComponent
```

No se sustituyó por el arquetipo `OP_CharacterBP` que utilizan directamente las clases base. El runtime conserva la ruta específica en `HeroSkinSkillComponentMetadata.archetype_path`.

La sonda comprobó que, usando los mismos NetGUID dinámicos de Pawn/componente, el export `SkillComponent` derivado y el del héroe base son **idénticos objeto a objeto y byte a byte en 186/186 casos**. La clase/paquete exportada junto al Pawn sigue siendo la derivada.

### Configuración opcional pendiente

La auditoría de `InventoryManager` existente cubre las clases base. Un plan derivado con `inventory_manager_net_guid=Some(_)` devuelve `UnsupportedDerivedInventoryManager`; no reutiliza silenciosamente los NetGUID de clase base. Los planes derivados estructurales y con `SkillComponent` están cerrados para las 186 skins.

## 3. Política local de NetGUID de clase/paquete

Los NetGUID siguientes son asignaciones **locales sintéticas**, como los mappings base existentes; no son IDs recuperados del asset ni valores atribuidos al servidor original.

Para el ordinal cero-based de la skin no base en el catálogo ordenado por `skin_id`:

```text
class_net_guid   = 187 + ordinal * 4
package_net_guid = 189 + ordinal * 4
```

Cobertura:

- Primera derivada `1001002`: clase **187**, paquete **189**.
- `1002006` / `Hero_Twinblast_0301`: clase **231**, paquete **233**.
- Última derivada `1043901`: clase **927**, paquete **929**.
- Todos son impares, distintos y posteriores al rango base usado hasta 185.
- 227 selecciones producen **454 valores class/package únicos**. Los Pawns y componentes dinámicos continúan usando valores pares asignados por el llamador.

El ordinal sólo asigna mappings locales. Los `skin_id`, `hero_id`, nombres `HeroBP` y rutas proceden de las tablas/assets; no se crearon clases ni IDs de contenido.

## 4. API entregada

Nuevo archivo aislado: `server/src/hero_skin_runtime.rs`, Rust std y `#![forbid(unsafe_code)]`.

Tipos principales:

- `HeroSkinRuntime`: IDs, clase base, package/class/class path, padre, NetGUID locales, metadata de red, movimiento y `SkillComponent`.
- `HeroSkinSkillComponentMetadata`: clase, wire name y arquetipo exacto.
- `HeroSkinRuntimeError`: catálogo, clase no auditada, inconsistencias, NetGUID incorrectos, mapping, red e `InventoryManager` derivado pendiente.
- `SUPPORTED_DERIVED_SKIN_IDS`: whitelist ordenada de los 186 IDs auditados.

Consultas y planes:

```rust
hero_skin_runtime(hero_id, skin_id)
hero_skin_runtime_for_skin(skin_id)
local_hero_skin_net_guids(hero_id, skin_id)
hero_skin_pawn_plan_config(actor_net_guid, hero_id, skin_id)
hero_skin_class_mappings(hero_id, skin_id)
hero_skin_skill_component_export(hero_id, skin_id, pawn, component, mapped)
encode_hero_skin_skill_component_exports(hero_id, skin_id, pawn, component, mapped)
pawn_plan_for_hero_skin(config, hero_id, skin_id, transform)
validate_hero_skin_runtime()
```

Las bases delegan en `pawn_plan_for_hero` y `hero_skill_component_export`. Las derivadas reconstruyen siempre la apertura del Pawn con su propio package/class y validan que la configuración use los mappings esperados.

Una derivada presente en `unlocked_catalog` pero ausente de la whitelist devuelve `UnclosedDerivedClass`. IDs desconocidos, mismatch héroe/skin, GUID de clase/paquete incorrectos, GUID dinámicos inválidos y colisiones de componente también devuelven errores explícitos.

No se editaron `hero_classes.rs`, `hero_network_metadata.rs`, `hero_pawn.rs`, `game.rs`, `main.rs`, `lib.rs`, `match_spawner.rs` ni otros archivos compartidos. El módulo queda listo para que el orquestador lo registre y sustituya las consultas base por esta API en una integración posterior.

## 5. Lista exacta de skins soportadas y bloqueadas

`supported-skins.tsv` es la lista normativa completa: una fila por skin, con `skin_id`, `hero_id`, `pawn_class`, `class_path`, `parent_class_path`, `class_net_guid` y `package_net_guid`.

Resumen exhaustivo de IDs soportados por héroe:

| Héroe | Skins no base soportadas |
|---:|---|
| 1001 | 1001002, 1001003, 1001005, 1001006, 1001008, 1001011, 1001012, 1001013, 1001901 |
| 1002 | 1002004, 1002005, 1002006, 1002008, 1002011, 1002012, 1002013, 1002901 |
| 1003 | 1003002, 1003003, 1003004, 1003005, 1003007, 1003008, 1003011, 1003901 |
| 1004 | 1004003, 1004004, 1004005, 1004006, 1004008, 1004011, 1004901 |
| 1005 | 1005005, 1005006, 1005011, 1005901 |
| 1006 | 1006005, 1006006, 1006011, 1006012, 1006013, 1006901 |
| 1007 | 1007002, 1007004, 1007005, 1007006, 1007007, 1007901 |
| 1009 | 1009003, 1009004, 1009005, 1009007, 1009009, 1009011, 1009012, 1009901 |
| 1010 | 1010003, 1010005, 1010006, 1010011, 1010901 |
| 1011 | 1011004, 1011005, 1011007, 1011901 |
| 1012 | 1012003, 1012004, 1012005, 1012006, 1012011, 1012012, 1012901 |
| 1013 | 1013002, 1013004, 1013005, 1013007, 1013901 |
| 1014 | 1014003, 1014004, 1014006, 1014009, 1014011, 1014901 |
| 1015 | 1015003, 1015005, 1015006, 1015011, 1015901 |
| 1016 | 1016003, 1016004, 1016006, 1016011, 1016901 |
| 1017 | 1017002, 1017004, 1017006, 1017901 |
| 1018 | 1018003, 1018006, 1018901 |
| 1019 | 1019002, 1019004, 1019005, 1019007, 1019008, 1019009, 1019901 |
| 1020 | 1020003, 1020004, 1020005, 1020011, 1020901 |
| 1021 | 1021002, 1021005, 1021006, 1021901 |
| 1022 | 1022003, 1022004, 1022005, 1022006, 1022901 |
| 1023 | 1023002, 1023003, 1023005, 1023006, 1023901 |
| 1024 | 1024006, 1024901 |
| 1025 | 1025003, 1025006, 1025011, 1025901 |
| 1026 | 1026002, 1026003, 1026004, 1026006, 1026008, 1026901 |
| 1027 | 1027004, 1027005, 1027007, 1027901 |
| 1028 | 1028006, 1028007, 1028901 |
| 1029 | 1029006, 1029901 |
| 1030 | 1030002, 1030003, 1030901 |
| 1031 | 1031002, 1031003, 1031007, 1031901 |
| 1032 | 1032003, 1032006, 1032901 |
| 1033 | 1033002, 1033006, 1033901 |
| 1034 | 1034002, 1034006, 1034901 |
| 1035 | 1035006, 1035901 |
| 1036 | 1036005, 1036006, 1036901 |
| 1037 | 1037002, 1037005, 1037006, 1037901 |
| 1038 | 1038006, 1038901 |
| 1040 | 1040005, 1040006, 1040901 |
| 1041 | 1041006, 1041901 |
| 1042 | 1042002, 1042003, 1042006, 1042007, 1042901 |
| 1043 | 1043002, 1043901 |

**Bloqueadas: ninguna.** Las 41 skins base también resuelven mediante la rama de delegación existente.

## 6. Verificación

### Assets y Ghidra

Se usó el PAK instalado:

```text
E:/SteamLibrary/steamapps/common/Overprime/Overprime/Content/Paks/pakchunk0-WindowsClient.pak
```

`OverprimeParallel` estaba bloqueado por otro proceso. Se copió temporalmente bajo `server/target/agent-derived-skin-runtime/ghidra-snapshot` y todas las pasadas usaron:

```text
-process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly
```

El proyecto original no se modificó. Se utilizó el JDK 25.0.5.1 ya instalado. Resultados:

- 186 paquetes derivados, 372 archivos extraídos en memoria y 372 SHA-256 en `asset-hashes.tsv`.
- 186/186 padres directos de héroe base.
- 186/186 layouts de red y movimiento reutilizables.
- 186/186 templates `SkillComponent` del héroe base.
- 25 campos propios, todos no-net; 26 funciones propias, todas no-net.
- 186 soportadas, 0 bloqueadas.
- 2/2 decompilaciones nativas `ok`.

Logs: `ghidra-audit.log` y `ghidra-native.log`.

### Rust

Una sonda std temporal bajo `server/target` compiló el módulo nuevo junto con los módulos reales del servidor:

```text
rustc --edition=2024 -D warnings <sonda> : OK
rustfmt --edition 2024 --check server/src/hero_skin_runtime.rs : OK
```

La sonda comparó las tablas Ghidra con la API, línea por línea, y comprobó:

- 227 selecciones y whitelist de 186 derivadas.
- Rutas, padres, metadata, movimiento y templates exactos.
- 454 NetGUID class/package únicos.
- 186 exports `SkillComponent` idénticos al base en su parte dinámica.
- 186 planes derivados con transform y componente, todos decodificados de nuevo con actor, clase y mappings esperados.
- Delegación base idéntica a `pawn_plan_for_hero`.
- Rechazos de selección, GUID, componente e `InventoryManager` pendiente.

Resultados en `verification.txt`.

Comando estándar del proyecto:

```text
cargo test --offline --manifest-path server/Cargo.toml \
  --target-dir server/target/agent-derived-skin-runtime/cargo-test
```

Resultado: OK en lib, main, `patch_client` y doc-tests; esta revisión define 0 pruebas Cargo. La sonda temporal aporta las comprobaciones del módulo aislado.

Las fuentes, EXE/PDB, instantánea Ghidra, resultados Cargo y demás temporales de la sonda se retiraron después de verificar.

La verificación cubre assets estáticos y serialización local. No se evaluó apariencia visual ni una partida.

## 7. Artefactos

- `server/src/hero_skin_runtime.rs`: módulo entregado.
- `scripts/AuditDerivedHeroSkins.java`: auditoría reproducible PAK/assets.
- `class-audit.tsv`: ruta, padre, campos, funciones, layout, componente, movimiento y estado por las 186 skins.
- `class-properties.tsv`: 25 campos propios y flags.
- `class-functions.tsv`: 26 funciones propias y flags.
- `skill-components.tsv`: export, outer, clase, template y hash por skin.
- `asset-hashes.tsv`: offsets, tamaños y SHA-256 de los 372 archivos.
- `supported-skins.tsv`: lista exacta soportada y mappings locales.
- `blocked-skins.tsv`: lista exacta bloqueada, vacía.
- `summary.tsv`: conteos consolidados.
- `native/`: resolvedor de clase y `SpawnUnit`.
- `verification.txt`: resultados de la sonda y comandos finales.
