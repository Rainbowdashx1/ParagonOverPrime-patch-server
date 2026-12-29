use crate::hero_classes::{hero_class, local_hero_net_guids};
use crate::unreal::{NetObjectReference, encode_net_guid_exports};

pub const SKILL_COMPONENT_CLASS_PATH: &str = "/Script/Overprime.OPSkillComponent";
pub const SKILL_COMPONENT_WIRE_NAME: &str = "SkillComponent";

pub fn hero_skill_component_export(
    hero_id: u32,
    pawn_net_guid: u32,
    component_net_guid: u32,
    mapped_net_guids: &[u32],
) -> Result<NetObjectReference, String> {
    hero_class(hero_id).ok_or_else(|| format!("unknown hero class {hero_id}"))?;
    let hero_net_guids = local_hero_net_guids(hero_id).unwrap();
    validate_dynamic_net_guid(pawn_net_guid, "SkillComponent outer Pawn")?;
    validate_dynamic_net_guid(component_net_guid, "SkillComponent")?;
    if pawn_net_guid == component_net_guid {
        return Err("SkillComponent and its outer Pawn require distinct NetGUIDs".into());
    }
    if !mapped_net_guids.contains(&pawn_net_guid) {
        return Err("SkillComponent outer Pawn NetGUID is not mapped".into());
    }
    if !mapped_net_guids.contains(&hero_net_guids.class)
        || !mapped_net_guids.contains(&hero_net_guids.package)
    {
        return Err("SkillComponent hero class/package NetGUIDs are not mapped".into());
    }
    if mapped_net_guids.contains(&component_net_guid) {
        return Err("SkillComponent NetGUID collides with an existing mapping".into());
    }

    let mut outer = NetObjectReference::mapped(pawn_net_guid);
    outer.flags = 2;
    let mut component = NetObjectReference::mapped(component_net_guid);
    component.flags = 3;
    component.outer = Some(Box::new(outer));
    component.path = SKILL_COMPONENT_WIRE_NAME.into();
    Ok(component)
}

pub fn encode_hero_skill_component_exports(
    hero_id: u32,
    pawn_net_guid: u32,
    component_net_guid: u32,
    mapped_net_guids: &[u32],
) -> Result<(Vec<u8>, usize), String> {
    let reference =
        hero_skill_component_export(hero_id, pawn_net_guid, component_net_guid, mapped_net_guids)?;
    encode_net_guid_exports(&[reference])
}

fn validate_dynamic_net_guid(net_guid: u32, object: &str) -> Result<(), String> {
    if net_guid < 2 || net_guid & 1 != 0 {
        return Err(format!("{object} requires a nonzero even NetGUID"));
    }
    Ok(())
}
