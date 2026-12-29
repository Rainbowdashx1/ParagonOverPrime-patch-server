# Export NetGUID de `SkillComponent` para los 41 héroes base

## Resultado

La metadata necesaria para exportar el default subobject queda cerrada para **41/41 héroes base**:

| Campo | Valor |
|---|---|
| Clase de instancia | `/Script/Overprime.OPSkillComponent` |
| Nombre de objeto y wire path relativo | `SkillComponent` |
| Arquetipo compartido inmediato de cada héroe | `/Game/InGame/Heroes/OP_CharacterBP.Default__OP_CharacterBP_C.SkillComponent` |
| Arquetipo del template de `OP_CharacterBP` | `/Script/Overprime.Default__OP_Character.SkillComponent` |
| Outer del export NetGUID | La instancia dinámica del Pawn que posee el componente |
| Flags del componente | `0x03`: path presente + GUID dinámico/par |
| Flags del outer | `0x02`: GUID dinámico/par, sin path porque ya está mapeado |
| Network checksum | Ausente; flag `0x04` desactivado en el plan wire actual |
| Cobertura de assets | **41/41**, sin clases ni paths divergentes |
| Asignación numérica fija de NetGUID | **Bloqueada**: falta allocator/registry de componentes y ciclo de vida entre Pawns |

Producción nueva: `server/src/hero_skill_components.rs`. Es `std`-only, usa los codecs reales de `server/src/unreal.rs` y el catálogo/mappings de `server/src/hero_classes.rs`. El módulo no está registrado ni conectado al dispatcher.

## 1. Procedencia en assets

Cada paquete `Hero_<nombre>` contiene un export heredado llamado exactamente `SkillComponent`. Para los 41 se exigió simultáneamente:

1. Un único export con ese nombre y outer `Default__Hero_<nombre>_C`.
2. `FName number = 0`.
3. Clase resuelta exactamente a `/Script/Overprime.OPSkillComponent`.
4. `templateIndex` resuelto exactamente a `OP_CharacterBP_C.SkillComponent`.
5. CDO del héroe asociado a la clase `Hero_<nombre>_C` esperada.

Por tanto hay dos niveles que no deben confundirse:

- **Asset de cada héroe:** conserva su propio template heredado, con el CDO del héroe como outer estático.
- **Definición compartida:** el arquetipo inmediato de los 41 templates es el `SkillComponent` del CDO de `OP_CharacterBP`; éste a su vez referencia el template nativo de `AOP_Character`.

La cadena comprobada es:

```text
/Script/Overprime.OPSkillComponent                       [clase]
/Script/Overprime.Default__OP_Character.SkillComponent   [template nativo]
  <- /Game/InGame/Heroes/OP_CharacterBP.Default__OP_CharacterBP_C.SkillComponent
  <- /Game/InGame/Heroes/Hero_<nombre>.Default__Hero_<nombre>_C.SkillComponent
  <- instancia runtime de SkillComponent con outer = Pawn dinámico
```

Los 41 exports de héroe tienen serial size 70. Sus hashes SHA256 se conservan como evidencia de procedencia en `hero-skill-components.tsv`; no se usó igualdad de bytes serializados como criterio porque el mapping depende de clase, nombre, outer y arquetipo, no de que los índices serializados sean idénticos entre packages.

`op-character-skill-component.tsv` contiene la fila compartida y su template nativo. Los índices `class_export`, `cdo_export` y `skill_export` de estas tablas son `FPackageIndex` positivos, es decir, base 1.

No apareció ningún `UnitBase`, `OPSkillSystemReplicationTerminal` ni clase BP específica de héroe como sustituto del target.

## 2. Objeto runtime y path wire

El outer estático del CDO sólo describe el asset. Una vez creado el personaje, el objeto que debe resolverse es el componente perteneciente a ese Pawn concreto. El export lleva:

```text
packed(componentNetGUID)
u8 0x03
packed(pawnNetGUID)
u8 0x02
FString("SkillComponent")
```

dentro del stream habitual:

```text
0:1                         // NetGUID exports, no NetField exports
u32 1                       // un export de nivel superior
<registro anterior>
```

El wire path es únicamente el nombre relativo `SkillComponent`. No se inventa el nombre runtime completo del actor, del mundo ni del nivel. El Pawn debe haberse exportado/mapeado antes; por eso el outer no repite su path.

La evidencia nativa ya recuperada en Ghidra fija el formato:

- `analysis-actor-bootstrap/decompiled-netguid/14376bdb0.c:81-110,130-218`: flags, outer recursivo, FString y checksum condicional.
- `analysis-actor-bootstrap/component-research/decompiled-subobjects/143762390.c:24-30`: separación de GUIDs pares dinámicos e impares estables.
- `analysis-actor-bootstrap/component-research/decompiled-guid-virtuals/141f241e0.c`: la estabilidad del nombre depende también del outer.
- `server/src/unreal.rs:3358-3450`: codec local de referencias NetGUID y exports.

Aunque el componente es default subobject, su nombre completo runtime deja de ser estable cuando el outer es un Pawn dinámico. Por eso componente y Pawn usan GUIDs pares.

### Flags y checksum

- Bit `0x01`: hay outer/path.
- Bit `0x02`: GUID dinámico/par.
- Bit `0x04`: hay checksum de red después del path.

El componente usa `0x03`; el outer mapeado usa `0x02`. `network_checksum` es `None` y no se escriben cuatro bytes adicionales. Esto coincide con los mappings NetGUID actuales del servidor. La ruta nativa permite activar `0x04` mediante la configuración de PackageMap; este plan no negocia ese modo y no debe reutilizarse sin añadir ese dato si una futura integración lo activa.

En el contenido C2S posterior se usa una referencia ya mapeada: `P=0`, `A=0`, `packed(componentNetGUID)`. No se repiten path, outer, flags, clase ni checksum en esa referencia.

## 3. NetGUID: unicidad y asignación

Los mappings actuales relevantes son:

| Objeto | NetGUID |
|---|---:|
| GameState dinámico | 2 |
| WorldSettings / level / world / package estable | 3 / 5 / 7 / 9 |
| PC y PS iniciales | 4 / 6 |
| Primer Pawn | 8 |
| RoundHandler | 10 |
| GameState class/package | 11 / 13 |
| PC class/package | 15 / 17 |
| PS class/package | 19 / 21 |
| PC/PS/Pawns dinámicos posteriores | contador par desde 22 |
| Twinblast class/package | 23 / 25 |
| Resto de héroes class/package | pares de valores impares en 27..185 según `local_hero_net_guids` |

La sonda Rust comprobó 41 pares class/package únicos, 82 valores únicos, todos impares y sin colisión con los mappings fijos actuales. El resultado está en `net-guid-validation.tsv`.

No se fija un NetGUID de producción para SkillComponent. `PlayerIdAllocator` administra PC/PS/Pawn, pero no componentes; `actor_net_guid_in_use` tampoco conoce todavía un SkillComponent exportado. Además, un cambio de Pawn exige retirar o sustituir correctamente el mapping anterior antes de reutilizar su número. Sin ese registry y ciclo de vida, una constante o una fórmula `Pawn + constante` puede colisionar con actores posteriores o dejar referencias obsoletas.

El módulo exige que el llamador aporte la lista de mappings ya existentes/planeados y devuelve errores explícitos para:

- héroe desconocido;
- Pawn o componente nulo/impar;
- Pawn y componente con el mismo GUID;
- outer Pawn no mapeado;
- class/package del héroe no mapeados;
- componente que colisiona con cualquier mapping existente.

Para añadir varios componentes, el llamador debe incorporar cada GUID aceptado a esa lista antes de validar el siguiente. La integración futura debe mantener la misma reserva en el registry usado para PC/PS/Pawns remotos y respawns.

## 4. API Rust

```rust
pub const SKILL_COMPONENT_CLASS_PATH: &str =
    "/Script/Overprime.OPSkillComponent";
pub const SKILL_COMPONENT_WIRE_NAME: &str = "SkillComponent";

pub fn hero_skill_component_export(
    hero_id: u32,
    pawn_net_guid: u32,
    component_net_guid: u32,
    mapped_net_guids: &[u32],
) -> Result<NetObjectReference, String>;

pub fn encode_hero_skill_component_exports(
    hero_id: u32,
    pawn_net_guid: u32,
    component_net_guid: u32,
    mapped_net_guids: &[u32],
) -> Result<(Vec<u8>, usize), String>;
```

`hero_skill_component_export` construye y valida la referencia. `encode_hero_skill_component_exports` delega en `encode_net_guid_exports`, por lo que flags, FString, packed integers y padding proceden del codec común.

El módulo no asigna números, no registra mappings globalmente y no conoce canales ni secuencias fiables. Esas responsabilidades pertenecen a la integración de conexión.

## 5. Vectores wire

Todos los números de esta sección son **sintéticos para validar serialización**, no GUIDs oficiales ni reservas de producción. El caso 8/12 es compatible con el estado fijo del primer Pawn analizado; el caso 298/300 cubre packed integers multibyte.

| Vector | Bits | Hex |
|---|---:|---|
| export Pawn 8, componente 12 | 217 | `02 00 00 00 30 06 20 04 1E 00 00 00 A6 D6 D2 D8 D8 86 DE DA E0 DE DC CA DC E8 00 00` |
| export Pawn 298, componente 300 | 233 | `02 00 00 00 B2 08 06 AA 08 04 1E 00 00 00 A6 D6 D2 D8 D8 86 DE DA E0 DE DC CA DC E8 00 00` |
| contenido `NotifySkillPreparationState`, parámetros ausentes, componente 12 | 33 | `60 78 44 02 00` |
| exports + contenido anterior concatenados | 250 | `02 00 00 00 30 06 20 04 1E 00 00 00 A6 D6 D2 D8 D8 86 DE DA E0 DE DC CA DC E8 00 C0 F0 88 04 00` |

Los vectores de export están en `wire-vectors.tsv`; el vector de integración está en `integration-vectors.tsv`. El último ejercita el `SkillGameplayRpc` real únicamente para comprobar target y framing.

## 6. Verificación

- Auditoría de assets: 42 packages leídos, 41 héroes cerrados, 41 IDs únicos, cero exports ausentes o divergentes. Ver `asset-validation.tsv`.
- Rust: **41/41** referencias con clase/path/outer/flags/checksum esperados, encoding y roundtrip completos.
- Rust contra Java: **41/41** exports idénticos al vector 8/12; vector multibyte 298/300 idéntico.
- Integración real con `SkillGameplayRpc`: target 12 recuperado, RPC decodificado igual al original; contenido y stream concatenado idénticos a Java.
- Rechazos: héroe desconocido, GUIDs nulos/impares, Pawn/componente iguales, outer ausente, class/package ausente y colisiones existentes. Ver `rust-validation.tsv`.
- `rustc --edition=2024 --crate-type=lib --deny warnings` sobre los módulos reales: OK.
- `rustfmt --edition 2024 --check server/src/hero_skill_components.rs`: OK.
- `cargo test --offline --target-dir target/agent-skill-component-standard-test`: OK en lib, main, `patch_client` y doc-tests.
- `OverprimeParallel -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly`: auditoría Ghidra ejecutada y **41/41** héroes cerrados.
- Runtime de Ghidra: el launcher seleccionó OpenJDK 25.0.5.1. Se intentó también la invocación directa con el `JAVA_HOME` 21.0.13.1 indicado, pero esta instalación de Ghidra 12.2 tiene class-file 69 y JDK 21 sólo admite hasta 65 (`UnsupportedClassVersionError`). La evidencia Ghidra válida procede de la ejecución read-only con Java 25; no se descargó otro runtime ni se modificaron preferencias.

## 7. Límites de integración

1. El alcance son los 41 héroes base de `HERO_CLASSES`; no las clases de skins `_0101`, `_0201`, `_0301` ni sustituciones runtime de componente.
2. El checksum queda cerrado para el plan actual sin checksums. El modo opcional `0x04` requiere integración adicional.
3. La asignación/reserva numérica y la invalidación en respawn quedan bloqueadas hasta integrar un registry común de NetGUIDs.
4. No se lanzó cliente/servidor para probar aceptación runtime del export.
5. Esta entrega cubre mapping/export previo al dispatcher; no implementa activación, cooldown, daño, targeting ni ninguna lógica de habilidades.
