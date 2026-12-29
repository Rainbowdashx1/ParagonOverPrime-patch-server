use crate::game_inventory_runtime::hero_inventory_manager_export;
use crate::hero_classes::{hero_class, local_hero_net_guids};
use crate::hero_skill_components::hero_skill_component_export;
use crate::pawn::{PawnSpawnPlan, PawnSpawnPlanConfig};
use crate::unreal::{
    DynamicActorSpawnTransform, NetObjectReference,
    encode_dynamic_actor_open_payload_with_transform,
    encode_unmapped_reliable_actor_open_bunch_on_channel_with_exports,
};

pub fn hero_pawn_plan_config(
    actor_net_guid: u32,
    hero_id: u32,
) -> Result<PawnSpawnPlanConfig, String> {
    hero_class(hero_id).ok_or_else(|| format!("unknown hero class {hero_id}"))?;
    let net_guids = local_hero_net_guids(hero_id).unwrap();
    Ok(PawnSpawnPlanConfig::new(
        actor_net_guid,
        net_guids.class,
        net_guids.package,
    ))
}

pub fn pawn_plan_for_hero(
    config: PawnSpawnPlanConfig,
    hero_id: u32,
    transform: DynamicActorSpawnTransform,
) -> Result<PawnSpawnPlan, String> {
    let net_guids =
        local_hero_net_guids(hero_id).ok_or_else(|| format!("unknown hero class {hero_id}"))?;
    if config.class_net_guid != net_guids.class || config.package_net_guid != net_guids.package {
        return Err("Pawn plan class/package NetGUIDs do not match the selected hero".into());
    }
    let mut plan = PawnSpawnPlan::new(config.clone(), transform)?;
    if hero_id == 1002
        && config.skill_component_net_guid.is_none()
        && config.inventory_manager_net_guid.is_none()
    {
        return Ok(plan);
    }
    let mut mappings = hero_class_mappings(hero_id)?;
    if let Some(component) = config.skill_component_net_guid {
        mappings.push(hero_skill_component_export(
            hero_id,
            config.actor_net_guid,
            component,
            &[
                config.actor_net_guid,
                config.class_net_guid,
                config.package_net_guid,
            ],
        )?);
    }
    if let Some(manager) = config.inventory_manager_net_guid {
        mappings.push(hero_inventory_manager_export(
            hero_id,
            config.actor_net_guid,
            manager,
            &[
                config.actor_net_guid,
                config.class_net_guid,
                config.package_net_guid,
            ],
        )?);
    }
    let (payload, payload_bit_count) = encode_dynamic_actor_open_payload_with_transform(
        &mappings,
        config.actor_net_guid,
        config.level_net_guid,
        config.class_net_guid,
        &transform,
    )?;
    let (bunch, bunch_bit_count) =
        encode_unmapped_reliable_actor_open_bunch_on_channel_with_exports(
            &payload,
            payload_bit_count,
            config.pawn_channel,
            config.pawn_open_sequence,
            config.max_packet_bytes,
        )?;
    plan.mappings = mappings;
    let open = &mut plan.steps[plan.indices.open_pawn];
    open.payload = payload;
    open.payload_bit_count = payload_bit_count;
    open.bunch = bunch;
    open.bunch_bit_count = bunch_bit_count;
    Ok(plan)
}

pub fn hero_class_mappings(hero_id: u32) -> Result<Vec<NetObjectReference>, String> {
    let hero = hero_class(hero_id).ok_or_else(|| format!("unknown hero class {hero_id}"))?;
    let net_guids = local_hero_net_guids(hero_id).unwrap();
    let package = NetObjectReference {
        net_guid: net_guids.package,
        flags: 1,
        outer: Some(Box::new(NetObjectReference::mapped(0))),
        path: hero.package_path.to_string(),
        network_checksum: None,
    };
    Ok(vec![NetObjectReference {
        net_guid: net_guids.class,
        flags: 1,
        outer: Some(Box::new(package)),
        path: hero.class_name.to_string(),
        network_checksum: None,
    }])
}
