# AutoLearnSkill / LearnSkill: datos y estado previo

## Resultado

Se cerraron los loadouts estáticos de los **41 héroes base**, los cinco slots `BaseAttack/Q/RMB/E/Ultimate`, los 20 puntos del plan automático por héroe, las reglas `Starting_Lv`/`Max_Lv_2..19` y las filas reales de `DT_Skill` asociadas. La cobertura comprobada es:

| Dato | Cobertura |
|---|---:|
| Loadouts default | **41/41** |
| Slots de héroe | **205/205** |
| Puntos `DT_AutoSkill` | **820/820** |
| Reglas de nivel | **205/205** |
| Asociaciones héroe/slot con filas `DT_Skill` | **863** |

Producción nueva: `server/src/hero_skills.rs`, autónoma, `std`-only y sin registro en otros módulos. Exporta datos estáticos y exige un índice del DataManager para construir `RuntimeSlotData`; devuelve `MissingDataManagerTableUniqueIndex` si ese índice no está disponible.

La escritura de aprendizaje en servidor también quedó cerrada: `SkillInventory[slot]` sube un nivel y `SkillPoint` baja uno. La ruta nativa de éxito emite, en orden, Terminal handle **26**, Terminal handle **28** y PC handle **127**, todos S2C fiables.

La asignación numérica concreta de `ReplicatedTableUniqueIndex` y la construcción de la instancia inicial durante spawn quedaron indeterminadas. No se deriva el índice desde el row name ni desde el orden de las filas. El detalle está en `indeterminate-fields.tsv`.

## 1. Fuentes y validez de assets

Se extrajeron del `pakchunk0-WindowsClient.pak` ya usado por el proyecto:

- `/Game/table/DT_SkillSlot`.
- `/Game/table/DT_HeroStatus`.
- `/Game/table/DT_AutoSkill`.
- `/Game/table/DT_SkillMaxLv`.
- `/Game/table/DT_Skill`.

`asset-extraction.tsv` conserva offsets encoded-entry, tamaños y SHA-256 de los diez archivos. El índice primario del pak pasó su comprobación SHA-1. Los cinco `.uexp` fueron consumidos completamente por el parser, con `remaining_bytes=0`; los metadatos están en `tables/*-metadata.tsv`.

La selección estática exigió:

1. Una única fila `DT_SkillSlot` con `HeroID` del catálogo y `DefaultSlotCheck=1`.
2. `DefaultSkillSlotGroupCheck=1` y `SkillSlotGroupID=Common`.
3. Coincidencia de `SkillMaxLv` y `AutoSkillID` en todas las filas `DT_HeroStatus` del mismo héroe.
4. Una única regla `DT_SkillMaxLv` por grupo/slot con `MapCode` vacío.
5. Resolución de cada `GroupID` contra `DT_Skill`, conservando `row_name`, `TableID` y el byte serializado `SkillLevel`.

`DT_AutoSkill` contiene 40 filas para 41 héroes. Terra no recibe una fila inventada: su `DT_HeroStatus` dice explícitamente `AutoSkillID=100401`, por lo que usa el plan de Rampage. `auto-learn-plans.tsv` conserva esa referencia.

## 2. Loadout de los 41 héroes

Los valores son `FName`/`GroupID` de `DT_SkillSlot`; el orden de columnas es el solicitado, no el orden físico del asset. La tabla completa con `SkillMaxLv` y `Starting_Lv` está en `hero-loadouts.tsv`.

| Héroe | ID | SkillSlotID | BaseAttack | Q | RMB | E | Ultimate | AutoSkillID |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Murdock | 1001 | 100101 | 10010101 | 10010103 | 10010102 | 10010104 | 10010105 | 100101 |
| Twinblast | 1002 | 100201 | 10020101 | 10020103 | 10020102 | 10020104 | 10020105 | 100201 |
| Muriel | 1003 | 100301 | 10030101 | 10030103 | 10030102 | 10030104 | 10030105 | 100301 |
| Rampage | 1004 | 100401 | 10040101 | 10040103 | 10040102 | 10040104 | 10040105 | 100401 |
| Kallari | 1005 | 100501 | 10050101 | 10050103 | 10050102 | 10050104 | 10050105 | 100501 |
| Grux | 1006 | 100601 | 10060101 | 10060103 | 10060102 | 10060104 | 10060105 | 100601 |
| Steel | 1007 | 100701 | 10070101 | 10070103 | 10070102 | 10070104 | 10070105 | 100701 |
| Sparrow | 1009 | 100901 | 10090101 | 10090103 | 10090102 | 10090104 | 10090105 | 100901 |
| Sevarog | 1010 | 101001 | 10100101 | 10100103 | 10100102 | 10100104 | 10100105 | 101001 |
| Kwang | 1011 | 101101 | 10110101 | 10110103 | 10110102 | 10110104 | 10110105 | 101101 |
| Gideon | 1012 | 101201 | 10120101 | 10120103 | 10120102 | 10120104 | 10120105 | 101201 |
| TheFey | 1013 | 101301 | 10130101 | 10130103 | 10130102 | 10130104 | 10130105 | 101301 |
| Shinbi | 1014 | 101401 | 10140101 | 10140103 | 10140102 | 10140104 | 10140105 | 101401 |
| Revenant | 1015 | 101501 | 10150101 | 10150103 | 10150102 | 10150104 | 10150105 | 101501 |
| Aurora | 1016 | 101601 | 10160101 | 10160103 | 10160102 | 10160104 | 10160105 | 101601 |
| Phase | 1017 | 101701 | 10170101 | 10170103 | 10170102 | 10170104 | 10170105 | 101701 |
| Adele | 1018 | 101801 | 10180101 | 10180103 | 10180102 | 10180104 | 10180105 | 101801 |
| Belica | 1019 | 101901 | 10190101 | 10190103 | 10190102 | 10190104 | 10190105 | 101901 |
| FengMao | 1020 | 102001 | 10200101 | 10200103 | 10200102 | 10200104 | 10200105 | 102001 |
| Grim | 1021 | 102101 | 10210101 | 10210103 | 10210102 | 10210104 | 10210105 | 102101 |
| Howitzer | 1022 | 102201 | 10220101 | 10220103 | 10220102 | 10220104 | 10220105 | 102201 |
| Khaimera | 1023 | 102301 | 10230101 | 10230103 | 10230102 | 10230104 | 10230105 | 102301 |
| Boris | 1024 | 102401 | 10240101 | 10240103 | 10240102 | 10240104 | 10240105 | 102401 |
| Narbash | 1025 | 102501 | 10250101 | 10250103 | 10250102 | 10250104 | 10250105 | 102501 |
| Gadget | 1026 | 102601 | 10260101 | 10260103 | 10260102 | 10260104 | 10260105 | 102601 |
| Countess | 1027 | 102701 | 10270101 | 10270103 | 10270102 | 10270104 | 10270105 | 102701 |
| Serath | 1028 | 102801 | 10280101 | 10280103 | 10280102 | 10280104 | 10280105 | 102801 |
| Greystone | 1029 | 102901 | 10290101 | 10290103 | 10290102 | 10290104 | 10290105 | 102901 |
| Zena | 1030 | 103001 | 10300101 | 10300103 | 10300102 | 10300104 | 10300105 | 103001 |
| Dekker | 1031 | 103101 | 10310101 | 10310103 | 10310102 | 10310104 | 10310105 | 103101 |
| Drongo | 1032 | 103201 | 10320101 | 10320103 | 10320102 | 10320104 | 10320105 | 103201 |
| Wraith | 1033 | 103301 | 10330101 | 10330103 | 10330102 | 10330104 | 10330105 | 103301 |
| Riktor | 1034 | 103401 | 10340101 | 10340103 | 10340102 | 10340104 | 10340105 | 103401 |
| Morigesh | 1035 | 103501 | 10350101 | 10350103 | 10350102 | 10350104 | 10350105 | 103501 |
| Wukong | 1036 | 103601 | 10360101 | 10360103 | 10360102 | 10360104 | 10360105 | 103601 |
| Iggy | 1037 | 103701 | 10370101 | 10370103 | 10370102 | 10370104 | 10370105 | 103701 |
| Yin | 1038 | 103801 | 10380101 | 10380103 | 10380102 | 10380104 | 10380105 | 103801 |
| Crunch | 1040 | 104001 | 10400101 | 10400103 | 10400102 | 10400104 | 10400105 | 104001 |
| Terra | 1041 | 104101 | 10410101 | 10410103 | 10410102 | 10410104 | 10410105 | **100401** |
| Maco | 1042 | 104201 | 10420101 | 10420103 | 10420102 | 10420104 | 10420105 | 104201 |
| Marty | 1043 | 104301 | 10430101 | 10430103 | 10430102 | 10430104 | 10430105 | 104301 |

`SkillMaxLv=1` en 40 héroes; Revenant usa `SkillMaxLv=2`. `Starting_Lv` es 1 para BaseAttack y 0 para Q/RMB/E/Ultimate, salvo **Revenant RMB=1**. Revenant RMB llega a nivel 6; su secuencia completa está en `hero-skill-level-rules.tsv`.

## 3. PC91 AutoLearnSkill

La implementación `0x141755480` obtiene el `AOP_Character` mediante `0x141763160` y consulta `0x1416b1ec0` con el valor de `Character+0x518` y un cursor byte en `*(Character+0x7e0)+0x1d1`.

`0x1416b1ec0` accede a un mapa en el DataManager (`+0x328`) cuyas entradas miden `0x30`. Para cursor 0..19 devuelve respectivamente los bytes en offsets `+0x10..+0x23`: `Point1..Point20` de `DT_AutoSkill`. Fuera de ese rango devuelve slot 0.

Después:

1. Invoca el helper común `0x14176bbc0` con el slot obtenido.
2. Si el helper devuelve éxito, incrementa el cursor.
3. Si el slot es `ESS_None`, la guarda de aprendizaje lo rechaza y el cursor no avanza. Los puntos 19 y 20 de los 41 planes exportados son `ESS_None`.

El módulo conserva los 20 puntos explícitos por héroe; `auto_plan_slot(1..=20)` devuelve el slot serializado, incluido `Some(SkillSlot::None)`. Un punto fuera de rango devuelve `None` de Rust.

La estructura del mapa coincide con `DT_AutoSkill`; la asignación directa de `HeroStatus.AutoSkillID` a `Character+0x518` y el tipo propietario del puntero `Character+0x7e0` quedaron sin trazar. Estos campos están marcados en `indeterminate-fields.tsv`.

## 4. PC124 LearnSkill y escritura en servidor

`0x14176bb30` llama al mismo helper `0x14176bbc0`. Tras éxito escribe `0xff` en el cursor automático; PC91 lo incrementa únicamente después de un aprendizaje válido.

### Guardas demostradas

`0x14169c560` inicia la validación:

- Acepta únicamente valores 3, 4, 5 y 6: Q, RMB, E y Ultimate. BaseAttack y None se rechazan.
- Consulta el nivel actual y exige que sea menor que el nivel aprendible calculado por la ruta de stats `0x14153ad40`.
- Exige punto de habilidad distinto de cero.
- Ejecuta comprobaciones adicionales de contexto y construye mensajes de error nativos.

`hero-skill-level-rules.tsv` aporta los valores estáticos usados por esa ruta. El grafo completo de modificadores de stats y el getter `0x1416fe690` no se convirtieron en lógica Rust.

### Mutaciones demostradas

En `0x1416e5aa0(InventoryManager, slot, 1, true)`:

- Si el slot no existe en `SkillInventory` (`InventoryManager+0x180`), inserta la entrada con nivel 1.
- Si existe, suma uno al nivel.
- Devuelve el nivel resultante.
- Actualiza `ReplicatedSkillLevelReplayProperty` mediante la ruta `0x141716920`.

En `0x1416e5d30(InventoryManager, 0xff)`:

- Suma el byte con signo `-1` a `SkillPoint` en `+0x1d0`, es decir, consume un punto.
- Marca la propiedad replicada, emite el delegate de cambio y sincroniza el nuevo byte.

Cuando el resultado es nivel 1 y se cumple el predicado `0x1416d4c30`, `0x141711ec0` cambia además una máscara de bits. El objeto procede de `0x1416f87c0`; esos dos getters no tienen entrada `.pdata`, por lo que el informe no atribuye esa máscara al SkillComponent.

No se observó escritura de cooldown en estas funciones. El alcance cerrado es inventario/nivel/punto y sus respuestas; no demuestra activación ni combate funcional.

## 5. Respuestas S2C

`native-metadata/response-functions.tsv` y `response-properties.tsv` fueron leídos desde los descriptores UFunction reales. `s2c-responses.tsv` resume la integración.

| Orden | Clase / handle | RPC fiable | Parámetros |
|---:|---|---|---|
| 1 | ReplicationTerminal **26**, max41 | `SyncSkillLevel_S2C_Reliable` | `InInventoryManager:ObjectProperty`, `InSkillSlot:ESkillSlot`, `NewAmount:i32` |
| 2 | ReplicationTerminal **28**, max41 | `SyncSkillPoint_S2C_Reliable` | `InInventoryManager:ObjectProperty`, `InSkillPoint:ByteProperty` |
| 3 | PC **127**, max212 | `OnLearnSkill_Client` | `InSkillSlot:ESkillSlot`, `InLevel:i32` |

Los wrappers son `0x141be1d40`, `0x141be1e40` y `0x141ae09b0`. El helper los alcanza en ese orden durante el éxito.

Para reproducir la secuencia nativa hay que emitir los tres. Los datos mínimos que transportan el cambio de estado son nivel en handle 26 y punto restante en handle 28. Handle 127 es una notificación explícita con slot/nivel; su emisión nativa quedó cerrada, pero no se afirma que omitirla rompa el estado del cliente sin analizar el receptor.

Las respuestas del Terminal necesitan exportar/mapear antes tanto el `OPSkillSystemReplicationTerminal` como el `InventoryManager` referenciado. PC127 usa el ActorChannel del PC. No se añadieron codecs ni writers en archivos prohibidos.

Las ramas de fallo examinadas no emiten una respuesta S2C específica. No se asigna `PlaySkillNetworkError` a PC91/PC124 sin evidencia.

## 6. Origen de `SlotData.ReplicatedTableUniqueIndex`

El wire `SlotData` sigue siendo el struct de 40 bits ya cerrado: `i32 + Slot:6 + DataType:2`. La instancia nativa tiene además caché runtime:

- `+0x00`: índice replicado `i32`; `-1` representa ausencia en el resolver.
- `+0x04`: slot byte.
- `+0x05`: `DataType` byte.
- `+0x10`: `FName TableID` cacheado; este campo no forma parte del wire de 40 bits.

`0x141448b30` resuelve el `TableID` según `DataType`:

| DataType | Uso |
|---:|---|
| 1 | item, mapa en DataManager `+0x3c0` |
| 2 | skill, mapa base del DataManager |
| 3 | spell, mapa en DataManager `+0x460` |

Para skill, `0x141446030` consulta entradas de `0x14` bytes con clave `i32` en `+0` y valor `FName` en `+4`. `0x14145f090` fija `DataType=2`, guarda el `FName` en la caché y consulta el mapa inverso `0x1414460e0`, cuyas entradas guardan `FName` en `+0` e índice `i32` en `+8`.

Por tanto, `ReplicatedTableUniqueIndex` procede de un **bimap runtime índice↔TableID mantenido por el DataManager**. El row name de `DT_Skill` es otra clave: `0x1414a9d00` lo usa como `FName` para localizar la fila, y `0x1416b5980` lee `GroupID` en `row+0x10`. Un valor como row name `10098` para Twinblast Q nivel 1 no se convierte automáticamente en índice wire 10098.

La población del bimap no quedó localizada. Los dos descriptores `SkillDataTable` explorados no condujeron a un class-info válido; el fallo queda en `ghidra-data-manager-class.log`. En consecuencia:

- `hero-skill-table-rows.tsv` conserva row names y TableIDs reales.
- Rust no fabrica índices a partir de row names, posiciones ni niveles.
- `runtime_slot_data(row, slot, None)` devuelve `MissingDataManagerTableUniqueIndex`.
- Solo un `data_manager_index=Some(i32)` externo permite construir el struct runtime.

## 7. Datos estáticos frente a instancia runtime

Datos estáticos cerrados:

- `SkillSlotID`, cinco `GroupID`, `SkillMaxLv` y `AutoSkillID` por héroe.
- Los 20 slots del plan automático.
- `Starting_Lv` y `Max_Lv_2..19` por slot.
- Todas las filas `DT_Skill` de esos grupos, con su `SkillLevel` serializado.

Instancias runtime identificadas:

- `SkillInventory` y `SkillPoint` del InventoryManager.
- Cursor automático en el objeto/offset descrito para PC91/PC124.
- Bimap del DataManager y caché `TableID` de `SlotData`.

La selección de la fila inicial durante spawn no se trazó. Esto importa especialmente en BaseAttack: varios héroes tienen varias filas con el mismo `GroupID` y `SkillLevel=1` para cadenas de ataque. La API las devuelve todas mediante `rows_at_level` y no escoge la primera. Por esta razón el módulo no ofrece un constructor de estado inicial de instancia.

## 8. API Rust

`server/src/hero_skills.rs` expone:

```rust
pub static HERO_SKILL_LOADOUTS: [HeroSkillLoadout; 41];
pub fn hero_skill_loadout(hero_id: u32) -> Option<&'static HeroSkillLoadout>;

impl HeroSkillLoadout {
    pub fn skill(&self, slot: SkillSlot) -> Option<&HeroSkill>;
    pub fn auto_plan_slot(&self, point: u8) -> Option<SkillSlot>;
}

impl HeroSkill {
    pub fn rows_at_level(
        &self,
        skill_level: u8,
    ) -> impl Iterator<Item = &'static SkillTableRow>;
}

impl SkillLevelRule {
    pub fn max_level_for_hero_level(&self, hero_level: u8) -> Option<u8>;
}

pub fn runtime_slot_data(
    row: &SkillTableRow,
    slot: SkillSlot,
    data_manager_index: Option<i32>,
) -> Result<RuntimeSlotData, RuntimeSlotDataError>;
```

`SkillSlot` usa los valores wire 0, 2, 3, 4, 5 y 6. `RuntimeSlotData.data_type=2` corresponde a `ESDT_Skill`. `max_level_for_hero_level` expone únicamente el rango representado por `Max_Lv_2..19`; `Starting_Lv` permanece en un campo separado.

El archivo no está registrado en `lib.rs` ni conectado al dispatcher.

## 9. Direcciones y artefactos

`native-addresses.tsv` consolida implementaciones, helpers, thunks, wrappers y getters no cerrados. Las decompilaciones citadas están bajo `decompiled-*/`. Los registros de ejecución están en `ghidra-*.log`.

Binario verificado:

- SHA-256 `36b26c91f313e57dfe4585c854ea639687a1d0e566c71779474b951250747b6f`.
- Base `0x140000000`.
- Ghidra 12.2, JDK indicado, `-noanalysis -readOnly`.

El proyecto original estaba bloqueado por una GUI activa. Se copió temporalmente `OverprimeParallel` bajo `server/target`, se abrió esa instantánea en solo lectura y se descartaron los cambios dirigidos; el proyecto original y su lock no se modificaron. Una primera sonda múltiple activó `ConstantPropagationAnalyzer` al crear una función grande; fue cancelada y no produjo evidencia utilizada. Las ejecuciones posteriores fueron dirigidas y cancelaron la cola de análisis tras cada creación de función.

## 10. Verificación

- Extracción: 10 archivos, hashes en `asset-extraction.tsv`, índice pak íntegro.
- Parseo: cinco DataTables consumidas exactamente, cero bytes residuales.
- Cobertura: `asset-validation.tsv`.
- Rust: `rustc --edition=2024 --crate-type=lib --deny warnings server/src/hero_skills.rs`: **OK**.
- Formato: `rustfmt --edition 2024 --check server/src/hero_skills.rs`: **OK**.
- Sonda temporal ejecutable: **41/41** IDs contra `hero_classes.rs`, **205/205** grupos y reglas, **820/820** puntos, **863/863** filas, filtros por nivel, error de índice ausente y preservación de índice externo. Resultado: `rust-probe-validation.tsv`.

Las sondas, fuentes temporales, ejecutables y targets propios se eliminaron al finalizar. No se añadieron tests permanentes, dependencias, descargas, UI ni cambios en `game.rs`, `gameplay_rpc.rs`, `main.rs`, `lib.rs`, `pawn.rs` o `hero_pawn.rs`.
