#![forbid(unsafe_code)]

use crate::game_inventory_runtime::{
    INVENTORY_MANAGER_CLASS_PATH, INVENTORY_MANAGER_WIRE_NAME, hero_inventory_manager_export,
};
use crate::hero_classes::{
    HERO_CLASSES, HeroClass, LocalHeroNetGuids, hero_class, local_hero_net_guids,
};
use crate::hero_movement_config::{HeroMovementConfig, hero_movement_config};
use crate::hero_network_metadata::{HeroNetworkMetadata, hero_network_metadata};
use crate::hero_pawn::pawn_plan_for_hero;
use crate::hero_skill_components::{
    SKILL_COMPONENT_CLASS_PATH, SKILL_COMPONENT_WIRE_NAME, hero_skill_component_export,
};
use crate::pawn::{PawnSpawnPlan, PawnSpawnPlanConfig};
use crate::unlocked_catalog::{CatalogError, SKINS, Skin};
use crate::unreal::{
    DynamicActorSpawnTransform, NetObjectReference,
    encode_dynamic_actor_open_payload_with_transform, encode_net_guid_exports,
    encode_unmapped_reliable_actor_open_bunch_on_channel_with_exports,
};
use std::collections::BTreeSet;
use std::error::Error;
use std::fmt::{self, Display, Formatter};

pub const HERO_PACKAGE_ROOT: &str = "/Game/InGame/Heroes";
pub const OP_CHARACTER_CLASS_PATH: &str = "/Game/InGame/Heroes/OP_CharacterBP.OP_CharacterBP_C";
pub const OP_CHARACTER_SKILL_COMPONENT_TEMPLATE_PATH: &str =
    "/Game/InGame/Heroes/OP_CharacterBP.Default__OP_CharacterBP_C.SkillComponent";
pub const OP_CHARACTER_INVENTORY_MANAGER_TEMPLATE_PATH: &str =
    "/Game/InGame/Heroes/OP_CharacterBP.Default__OP_CharacterBP_C.Inventory Manager";
pub const FIRST_DERIVED_HERO_CLASS_NET_GUID: u32 = 187;
pub const DERIVED_HERO_NET_GUID_STRIDE: u32 = 4;
pub const AUDITED_DERIVED_SKIN_COUNT: usize = 186;

pub const SUPPORTED_DERIVED_SKIN_IDS: [u32; AUDITED_DERIVED_SKIN_COUNT] = [
    1001002, 1001003, 1001005, 1001006, 1001008, 1001011, 1001012, 1001013, 1001901, 1002004,
    1002005, 1002006, 1002008, 1002011, 1002012, 1002013, 1002901, 1003002, 1003003, 1003004,
    1003005, 1003007, 1003008, 1003011, 1003901, 1004003, 1004004, 1004005, 1004006, 1004008,
    1004011, 1004901, 1005005, 1005006, 1005011, 1005901, 1006005, 1006006, 1006011, 1006012,
    1006013, 1006901, 1007002, 1007004, 1007005, 1007006, 1007007, 1007901, 1009003, 1009004,
    1009005, 1009007, 1009009, 1009011, 1009012, 1009901, 1010003, 1010005, 1010006, 1010011,
    1010901, 1011004, 1011005, 1011007, 1011901, 1012003, 1012004, 1012005, 1012006, 1012011,
    1012012, 1012901, 1013002, 1013004, 1013005, 1013007, 1013901, 1014003, 1014004, 1014006,
    1014009, 1014011, 1014901, 1015003, 1015005, 1015006, 1015011, 1015901, 1016003, 1016004,
    1016006, 1016011, 1016901, 1017002, 1017004, 1017006, 1017901, 1018003, 1018006, 1018901,
    1019002, 1019004, 1019005, 1019007, 1019008, 1019009, 1019901, 1020003, 1020004, 1020005,
    1020011, 1020901, 1021002, 1021005, 1021006, 1021901, 1022003, 1022004, 1022005, 1022006,
    1022901, 1023002, 1023003, 1023005, 1023006, 1023901, 1024006, 1024901, 1025003, 1025006,
    1025011, 1025901, 1026002, 1026003, 1026004, 1026006, 1026008, 1026901, 1027004, 1027005,
    1027007, 1027901, 1028006, 1028007, 1028901, 1029006, 1029901, 1030002, 1030003, 1030901,
    1031002, 1031003, 1031007, 1031901, 1032003, 1032006, 1032901, 1033002, 1033006, 1033901,
    1034002, 1034006, 1034901, 1035006, 1035901, 1036005, 1036006, 1036901, 1037002, 1037005,
    1037006, 1037901, 1038006, 1038901, 1040005, 1040006, 1040901, 1041006, 1041901, 1042002,
    1042003, 1042006, 1042007, 1042901, 1043002, 1043901,
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeroSkinSkillComponentMetadata {
    pub class_path: &'static str,
    pub wire_name: &'static str,
    pub archetype_path: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeroSkinInventoryManagerMetadata {
    pub class_path: &'static str,
    pub wire_name: &'static str,
    pub archetype_path: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeroSkinRuntime {
    hero_id: u32,
    skin_id: u32,
    base_class: &'static HeroClass,
    package_path: String,
    class_name: String,
    class_path: String,
    parent_class_path: String,
    net_guids: LocalHeroNetGuids,
    network_metadata: &'static HeroNetworkMetadata,
    movement_config: HeroMovementConfig,
    skill_component: HeroSkinSkillComponentMetadata,
    inventory_manager: HeroSkinInventoryManagerMetadata,
    derived: bool,
}

impl HeroSkinRuntime {
    pub fn hero_id(&self) -> u32 {
        self.hero_id
    }

    pub fn skin_id(&self) -> u32 {
        self.skin_id
    }

    pub fn is_derived(&self) -> bool {
        self.derived
    }

    pub fn base_hero_class(&self) -> &'static HeroClass {
        self.base_class
    }

    pub fn package_path(&self) -> &str {
        &self.package_path
    }

    pub fn class_name(&self) -> &str {
        &self.class_name
    }

    pub fn class_path(&self) -> &str {
        &self.class_path
    }

    pub fn parent_class_path(&self) -> &str {
        &self.parent_class_path
    }

    pub fn net_guids(&self) -> LocalHeroNetGuids {
        self.net_guids
    }

    pub fn network_metadata(&self) -> &'static HeroNetworkMetadata {
        self.network_metadata
    }

    pub fn movement_config(&self) -> HeroMovementConfig {
        self.movement_config
    }

    pub fn skill_component_metadata(&self) -> &HeroSkinSkillComponentMetadata {
        &self.skill_component
    }

    pub fn inventory_manager_metadata(&self) -> &HeroSkinInventoryManagerMetadata {
        &self.inventory_manager
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HeroSkinRuntimeError {
    IdOutOfRange {
        hero_id: u32,
        skin_id: u32,
    },
    Catalog(CatalogError),
    UnclosedDerivedClass {
        hero_id: u32,
        skin_id: u32,
        pawn_class: &'static str,
    },
    CatalogMismatch(&'static str),
    ClassPackageNetGuidMismatch {
        skin_id: u32,
        expected: LocalHeroNetGuids,
        actual: LocalHeroNetGuids,
    },
    Mapping(String),
    Network(String),
}

impl Display for HeroSkinRuntimeError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::IdOutOfRange { hero_id, skin_id } => write!(
                formatter,
                "hero/skin IDs exceed the catalog range: hero {hero_id}, skin {skin_id}"
            ),
            Self::Catalog(error) => Display::fmt(error, formatter),
            Self::UnclosedDerivedClass {
                hero_id,
                skin_id,
                pawn_class,
            } => write!(
                formatter,
                "derived skin {skin_id} for hero {hero_id} uses unaudited pawn class {pawn_class}"
            ),
            Self::CatalogMismatch(message) => formatter.write_str(message),
            Self::ClassPackageNetGuidMismatch {
                skin_id,
                expected,
                actual,
            } => write!(
                formatter,
                "Pawn plan class/package NetGUIDs for skin {skin_id} are {}/{}, expected {}/{}",
                actual.class, actual.package, expected.class, expected.package
            ),
            Self::Mapping(message) | Self::Network(message) => formatter.write_str(message),
        }
    }
}

impl Error for HeroSkinRuntimeError {}

impl From<HeroSkinRuntimeError> for String {
    fn from(error: HeroSkinRuntimeError) -> Self {
        error.to_string()
    }
}

impl From<CatalogError> for HeroSkinRuntimeError {
    fn from(error: CatalogError) -> Self {
        Self::Catalog(error)
    }
}

pub fn hero_skin_runtime(
    hero_id: u32,
    skin_id: u32,
) -> Result<HeroSkinRuntime, HeroSkinRuntimeError> {
    if hero_id > i32::MAX as u32 || skin_id > i32::MAX as u32 {
        return Err(HeroSkinRuntimeError::IdOutOfRange { hero_id, skin_id });
    }
    let skin = crate::unlocked_catalog::validate_skin(hero_id as i32, skin_id as i32)?;
    let base_class = hero_class(hero_id).ok_or(HeroSkinRuntimeError::CatalogMismatch(
        "catalog hero has no registered base pawn class",
    ))?;
    if skin.pawn_class != base_class.class_name.trim_end_matches("_C")
        && skin.id == base_class.base_skin_id as i32
    {
        return Err(HeroSkinRuntimeError::CatalogMismatch(
            "base catalog pawn class differs from hero_classes",
        ));
    }
    let derived = skin.id != base_class.base_skin_id as i32;
    if derived && SUPPORTED_DERIVED_SKIN_IDS.binary_search(&skin_id).is_err() {
        return Err(HeroSkinRuntimeError::UnclosedDerivedClass {
            hero_id,
            skin_id,
            pawn_class: skin.pawn_class,
        });
    }
    let network_metadata = hero_network_metadata(hero_id).ok_or(
        HeroSkinRuntimeError::CatalogMismatch("base hero has no closed network metadata"),
    )?;
    let movement_config = hero_movement_config(hero_id).ok_or(
        HeroSkinRuntimeError::CatalogMismatch("base hero has no closed movement metadata"),
    )?;
    let (
        package_path,
        class_name,
        parent_class_path,
        net_guids,
        skill_archetype,
        inventory_archetype,
    ) = if derived {
        let package_path = format!("{HERO_PACKAGE_ROOT}/{}", skin.pawn_class);
        let class_name = format!("{}_C", skin.pawn_class);
        let parent_class_path = base_class.class_path();
        let net_guids = derived_hero_net_guids(skin_id).ok_or(
            HeroSkinRuntimeError::CatalogMismatch("derived skin has no stable catalog ordinal"),
        )?;
        let skill_archetype = format!(
            "{}.Default__{}.SkillComponent",
            base_class.package_path, base_class.class_name
        );
        let inventory_archetype = format!(
            "{}.Default__{}.Inventory Manager",
            base_class.package_path, base_class.class_name
        );
        (
            package_path,
            class_name,
            parent_class_path,
            net_guids,
            skill_archetype,
            inventory_archetype,
        )
    } else {
        (
            base_class.package_path.to_string(),
            base_class.class_name.to_string(),
            OP_CHARACTER_CLASS_PATH.to_string(),
            local_hero_net_guids(hero_id).ok_or(HeroSkinRuntimeError::CatalogMismatch(
                "base hero has no local class/package NetGUIDs",
            ))?,
            OP_CHARACTER_SKILL_COMPONENT_TEMPLATE_PATH.to_string(),
            OP_CHARACTER_INVENTORY_MANAGER_TEMPLATE_PATH.to_string(),
        )
    };
    let class_path = format!("{package_path}.{class_name}");
    Ok(HeroSkinRuntime {
        hero_id,
        skin_id,
        base_class,
        package_path,
        class_name,
        class_path,
        parent_class_path,
        net_guids,
        network_metadata,
        movement_config,
        skill_component: HeroSkinSkillComponentMetadata {
            class_path: SKILL_COMPONENT_CLASS_PATH,
            wire_name: SKILL_COMPONENT_WIRE_NAME,
            archetype_path: skill_archetype,
        },
        inventory_manager: HeroSkinInventoryManagerMetadata {
            class_path: INVENTORY_MANAGER_CLASS_PATH,
            wire_name: INVENTORY_MANAGER_WIRE_NAME,
            archetype_path: inventory_archetype,
        },
        derived,
    })
}

pub fn hero_skin_runtime_for_skin(skin_id: u32) -> Result<HeroSkinRuntime, HeroSkinRuntimeError> {
    let skin_id_i32 = i32::try_from(skin_id).map_err(|_| HeroSkinRuntimeError::IdOutOfRange {
        hero_id: 0,
        skin_id,
    })?;
    let skin =
        crate::unlocked_catalog::skin(skin_id_i32).ok_or(CatalogError::UnknownSkin(skin_id_i32))?;
    hero_skin_runtime(skin.hero_id as u32, skin_id)
}

pub fn hero_skin_runtime_by_local_net_guids(
    hero_id: u32,
    class_net_guid: u32,
    package_net_guid: u32,
) -> Option<HeroSkinRuntime> {
    SKINS
        .iter()
        .filter(|skin| skin.hero_id == hero_id as i32)
        .find_map(|skin| {
            let runtime = hero_skin_runtime(hero_id, skin.id as u32).ok()?;
            (runtime.net_guids()
                == LocalHeroNetGuids {
                    class: class_net_guid,
                    package: package_net_guid,
                })
            .then_some(runtime)
        })
}

pub fn local_hero_skin_net_guids(
    hero_id: u32,
    skin_id: u32,
) -> Result<LocalHeroNetGuids, HeroSkinRuntimeError> {
    Ok(hero_skin_runtime(hero_id, skin_id)?.net_guids())
}

pub fn hero_skin_pawn_plan_config(
    actor_net_guid: u32,
    hero_id: u32,
    skin_id: u32,
) -> Result<PawnSpawnPlanConfig, HeroSkinRuntimeError> {
    let runtime = hero_skin_runtime(hero_id, skin_id)?;
    let net_guids = runtime.net_guids();
    Ok(PawnSpawnPlanConfig::new(
        actor_net_guid,
        net_guids.class,
        net_guids.package,
    ))
}

pub fn hero_skin_class_mappings(
    hero_id: u32,
    skin_id: u32,
) -> Result<Vec<NetObjectReference>, HeroSkinRuntimeError> {
    Ok(class_mappings_for_runtime(&hero_skin_runtime(
        hero_id, skin_id,
    )?))
}

pub fn hero_skin_skill_component_export(
    hero_id: u32,
    skin_id: u32,
    pawn_net_guid: u32,
    component_net_guid: u32,
    mapped_net_guids: &[u32],
) -> Result<NetObjectReference, HeroSkinRuntimeError> {
    let runtime = hero_skin_runtime(hero_id, skin_id)?;
    skill_component_export_for_runtime(
        &runtime,
        pawn_net_guid,
        component_net_guid,
        mapped_net_guids,
    )
}

pub fn encode_hero_skin_skill_component_exports(
    hero_id: u32,
    skin_id: u32,
    pawn_net_guid: u32,
    component_net_guid: u32,
    mapped_net_guids: &[u32],
) -> Result<(Vec<u8>, usize), HeroSkinRuntimeError> {
    let reference = hero_skin_skill_component_export(
        hero_id,
        skin_id,
        pawn_net_guid,
        component_net_guid,
        mapped_net_guids,
    )?;
    encode_net_guid_exports(&[reference]).map_err(HeroSkinRuntimeError::Network)
}

pub fn hero_skin_inventory_manager_export(
    hero_id: u32,
    skin_id: u32,
    pawn_net_guid: u32,
    manager_net_guid: u32,
    mapped_net_guids: &[u32],
) -> Result<NetObjectReference, HeroSkinRuntimeError> {
    let runtime = hero_skin_runtime(hero_id, skin_id)?;
    inventory_manager_export_for_runtime(
        &runtime,
        pawn_net_guid,
        manager_net_guid,
        mapped_net_guids,
    )
}

pub fn encode_hero_skin_inventory_manager_exports(
    hero_id: u32,
    skin_id: u32,
    pawn_net_guid: u32,
    manager_net_guid: u32,
    mapped_net_guids: &[u32],
) -> Result<(Vec<u8>, usize), HeroSkinRuntimeError> {
    let reference = hero_skin_inventory_manager_export(
        hero_id,
        skin_id,
        pawn_net_guid,
        manager_net_guid,
        mapped_net_guids,
    )?;
    encode_net_guid_exports(&[reference]).map_err(HeroSkinRuntimeError::Network)
}

pub fn pawn_plan_for_hero_skin(
    config: PawnSpawnPlanConfig,
    hero_id: u32,
    skin_id: u32,
    transform: DynamicActorSpawnTransform,
) -> Result<PawnSpawnPlan, HeroSkinRuntimeError> {
    let runtime = hero_skin_runtime(hero_id, skin_id)?;
    let expected = runtime.net_guids();
    let actual = LocalHeroNetGuids {
        class: config.class_net_guid,
        package: config.package_net_guid,
    };
    if actual != expected {
        return Err(HeroSkinRuntimeError::ClassPackageNetGuidMismatch {
            skin_id,
            expected,
            actual,
        });
    }
    if !runtime.is_derived() {
        return pawn_plan_for_hero(config, hero_id, transform)
            .map_err(HeroSkinRuntimeError::Network);
    }
    let mut plan =
        PawnSpawnPlan::new(config.clone(), transform).map_err(HeroSkinRuntimeError::Network)?;
    let mut mappings = class_mappings_for_runtime(&runtime);
    let mut mapped_net_guids = vec![
        config.actor_net_guid,
        config.class_net_guid,
        config.package_net_guid,
    ];
    if let Some(component) = config.skill_component_net_guid {
        mappings.push(skill_component_export_for_runtime(
            &runtime,
            config.actor_net_guid,
            component,
            &mapped_net_guids,
        )?);
        mapped_net_guids.push(component);
    }
    if let Some(manager) = config.inventory_manager_net_guid {
        mappings.push(inventory_manager_export_for_runtime(
            &runtime,
            config.actor_net_guid,
            manager,
            &mapped_net_guids,
        )?);
    }
    let (payload, payload_bit_count) = encode_dynamic_actor_open_payload_with_transform(
        &mappings,
        config.actor_net_guid,
        config.level_net_guid,
        config.class_net_guid,
        &transform,
    )
    .map_err(HeroSkinRuntimeError::Network)?;
    let (bunch, bunch_bit_count) =
        encode_unmapped_reliable_actor_open_bunch_on_channel_with_exports(
            &payload,
            payload_bit_count,
            config.pawn_channel,
            config.pawn_open_sequence,
            config.max_packet_bytes,
        )
        .map_err(HeroSkinRuntimeError::Network)?;
    plan.mappings = mappings;
    let open = &mut plan.steps[plan.indices.open_pawn];
    open.payload = payload;
    open.payload_bit_count = payload_bit_count;
    open.bunch = bunch;
    open.bunch_bit_count = bunch_bit_count;
    Ok(plan)
}

pub fn validate_hero_skin_runtime() -> Result<(), HeroSkinRuntimeError> {
    crate::unlocked_catalog::validate_catalog()?;
    for pair in SUPPORTED_DERIVED_SKIN_IDS.windows(2) {
        if pair[0] >= pair[1] {
            return Err(HeroSkinRuntimeError::CatalogMismatch(
                "supported derived skin IDs are not strictly increasing",
            ));
        }
    }
    let mut net_guids = BTreeSet::new();
    let mut derived_count = 0;
    for hero in &HERO_CLASSES {
        for skin in SKINS
            .iter()
            .filter(|skin| skin.hero_id == hero.hero_id as i32)
        {
            let runtime = hero_skin_runtime(hero.hero_id, skin.id as u32)?;
            if runtime.is_derived() {
                derived_count += 1;
            }
            let ids = runtime.net_guids();
            if ids.class & 1 == 0 || ids.package & 1 == 0 || ids.class == ids.package {
                return Err(HeroSkinRuntimeError::CatalogMismatch(
                    "hero class/package NetGUID policy requires distinct odd values",
                ));
            }
            if !net_guids.insert(ids.class) || !net_guids.insert(ids.package) {
                return Err(HeroSkinRuntimeError::CatalogMismatch(
                    "hero class/package NetGUID collision",
                ));
            }
            validate_runtime_paths(&runtime, skin)?;
        }
    }
    if derived_count != AUDITED_DERIVED_SKIN_COUNT || net_guids.len() != 82 + 2 * derived_count {
        return Err(HeroSkinRuntimeError::CatalogMismatch(
            "derived runtime count or NetGUID coverage mismatch",
        ));
    }
    Ok(())
}

fn validate_runtime_paths(
    runtime: &HeroSkinRuntime,
    skin: &Skin,
) -> Result<(), HeroSkinRuntimeError> {
    let expected_package = format!("{HERO_PACKAGE_ROOT}/{}", skin.pawn_class);
    let expected_class = format!("{}_C", skin.pawn_class);
    if runtime.package_path() != expected_package || runtime.class_name() != expected_class {
        return Err(HeroSkinRuntimeError::CatalogMismatch(
            "runtime pawn package/class differs from the audited catalog row",
        ));
    }
    if runtime.is_derived() {
        if runtime.parent_class_path() != runtime.base_hero_class().class_path() {
            return Err(HeroSkinRuntimeError::CatalogMismatch(
                "derived pawn parent differs from its base hero class",
            ));
        }
        let expected_archetype = format!(
            "{}.Default__{}.SkillComponent",
            runtime.base_hero_class().package_path,
            runtime.base_hero_class().class_name
        );
        if runtime.skill_component_metadata().archetype_path != expected_archetype {
            return Err(HeroSkinRuntimeError::CatalogMismatch(
                "derived SkillComponent archetype differs from its base hero template",
            ));
        }
        let expected_inventory_archetype = format!(
            "{}.Default__{}.Inventory Manager",
            runtime.base_hero_class().package_path,
            runtime.base_hero_class().class_name
        );
        if runtime.inventory_manager_metadata().archetype_path != expected_inventory_archetype {
            return Err(HeroSkinRuntimeError::CatalogMismatch(
                "derived InventoryManager archetype differs from its base hero template",
            ));
        }
    }
    Ok(())
}

fn class_mappings_for_runtime(runtime: &HeroSkinRuntime) -> Vec<NetObjectReference> {
    let net_guids = runtime.net_guids();
    let package = NetObjectReference {
        net_guid: net_guids.package,
        flags: 1,
        outer: Some(Box::new(NetObjectReference::mapped(0))),
        path: runtime.package_path().to_string(),
        network_checksum: None,
    };
    vec![NetObjectReference {
        net_guid: net_guids.class,
        flags: 1,
        outer: Some(Box::new(package)),
        path: runtime.class_name().to_string(),
        network_checksum: None,
    }]
}

fn skill_component_export_for_runtime(
    runtime: &HeroSkinRuntime,
    pawn_net_guid: u32,
    component_net_guid: u32,
    mapped_net_guids: &[u32],
) -> Result<NetObjectReference, HeroSkinRuntimeError> {
    if !runtime.is_derived() {
        return hero_skill_component_export(
            runtime.hero_id(),
            pawn_net_guid,
            component_net_guid,
            mapped_net_guids,
        )
        .map_err(HeroSkinRuntimeError::Mapping);
    }
    validate_dynamic_net_guid(pawn_net_guid, "SkillComponent outer Pawn")?;
    validate_dynamic_net_guid(component_net_guid, "SkillComponent")?;
    if pawn_net_guid == component_net_guid {
        return Err(HeroSkinRuntimeError::Mapping(
            "SkillComponent and its outer Pawn require distinct NetGUIDs".into(),
        ));
    }
    if !mapped_net_guids.contains(&pawn_net_guid) {
        return Err(HeroSkinRuntimeError::Mapping(
            "SkillComponent outer Pawn NetGUID is not mapped".into(),
        ));
    }
    let net_guids = runtime.net_guids();
    if !mapped_net_guids.contains(&net_guids.class)
        || !mapped_net_guids.contains(&net_guids.package)
    {
        return Err(HeroSkinRuntimeError::Mapping(
            "SkillComponent derived class/package NetGUIDs are not mapped".into(),
        ));
    }
    if mapped_net_guids.contains(&component_net_guid) {
        return Err(HeroSkinRuntimeError::Mapping(
            "SkillComponent NetGUID collides with an existing mapping".into(),
        ));
    }
    let mut outer = NetObjectReference::mapped(pawn_net_guid);
    outer.flags = 2;
    let mut component = NetObjectReference::mapped(component_net_guid);
    component.flags = 3;
    component.outer = Some(Box::new(outer));
    component.path = SKILL_COMPONENT_WIRE_NAME.into();
    Ok(component)
}

fn inventory_manager_export_for_runtime(
    runtime: &HeroSkinRuntime,
    pawn_net_guid: u32,
    manager_net_guid: u32,
    mapped_net_guids: &[u32],
) -> Result<NetObjectReference, HeroSkinRuntimeError> {
    if !runtime.is_derived() {
        return hero_inventory_manager_export(
            runtime.hero_id(),
            pawn_net_guid,
            manager_net_guid,
            mapped_net_guids,
        )
        .map_err(HeroSkinRuntimeError::Mapping);
    }
    validate_dynamic_net_guid(pawn_net_guid, "InventoryManager outer Pawn")?;
    validate_dynamic_net_guid(manager_net_guid, "InventoryManager")?;
    if pawn_net_guid == manager_net_guid {
        return Err(HeroSkinRuntimeError::Mapping(
            "InventoryManager and its outer Pawn require distinct NetGUIDs".into(),
        ));
    }
    if !mapped_net_guids.contains(&pawn_net_guid) {
        return Err(HeroSkinRuntimeError::Mapping(
            "InventoryManager outer Pawn NetGUID is not mapped".into(),
        ));
    }
    let net_guids = runtime.net_guids();
    if !mapped_net_guids.contains(&net_guids.class)
        || !mapped_net_guids.contains(&net_guids.package)
    {
        return Err(HeroSkinRuntimeError::Mapping(
            "InventoryManager derived class/package NetGUIDs are not mapped".into(),
        ));
    }
    if mapped_net_guids.contains(&manager_net_guid) {
        return Err(HeroSkinRuntimeError::Mapping(
            "InventoryManager NetGUID collides with an existing mapping".into(),
        ));
    }
    let mut outer = NetObjectReference::mapped(pawn_net_guid);
    outer.flags = 2;
    let mut manager = NetObjectReference::mapped(manager_net_guid);
    manager.flags = 3;
    manager.outer = Some(Box::new(outer));
    manager.path = INVENTORY_MANAGER_WIRE_NAME.into();
    Ok(manager)
}

fn validate_dynamic_net_guid(net_guid: u32, object: &str) -> Result<(), HeroSkinRuntimeError> {
    if net_guid < 2 || net_guid & 1 != 0 {
        return Err(HeroSkinRuntimeError::Mapping(format!(
            "{object} requires a nonzero even NetGUID"
        )));
    }
    Ok(())
}

fn derived_hero_net_guids(skin_id: u32) -> Option<LocalHeroNetGuids> {
    let ordinal = SKINS
        .iter()
        .filter(|skin| !is_base_skin(skin))
        .position(|skin| skin.id == skin_id as i32)? as u32;
    let class = FIRST_DERIVED_HERO_CLASS_NET_GUID + ordinal * DERIVED_HERO_NET_GUID_STRIDE;
    Some(LocalHeroNetGuids {
        class,
        package: class + 2,
    })
}

fn is_base_skin(skin: &Skin) -> bool {
    crate::unlocked_catalog::hero(skin.hero_id).is_some_and(|hero| hero.base_skin_id == skin.id)
}
