use crate::battle_spawn::{FirstSpawnError, FirstSpawnSelection, select_world_first_spawn};
use crate::game::{GameConnection, PlayerIdAllocator};
use crate::hero_collision::default_hero_character_data;
use crate::spawn::{CharacterData, RandomSource, SelectionRule, SpawnCandidate};
use crate::unreal::NetworkName;
use crate::world_state::{ClassifiedTrace, WorldCharacter, WorldCharacterError, WorldCharacters};
use std::error::Error;
use std::fmt::{self, Display, Formatter};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConnectionSpawnNetGuids {
    pub pawn: u32,
    pub skill_component: u32,
    pub inventory_manager: u32,
}

#[derive(Clone, Debug)]
pub struct ConnectionSpawn<'a> {
    pub player_id: u32,
    pub hero_id: u32,
    pub base_skin_id: u32,
    pub pawn_net_guid: u32,
    pub skill_component_net_guid: u32,
    pub inventory_manager_net_guid: u32,
    pub selection: FirstSpawnSelection<'a>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConnectionSpawnError {
    MissingPlayerId,
    MissingHeroSelection,
    UnsupportedHeroSelection,
    Selection(FirstSpawnError),
    World(WorldCharacterError),
    Network(String),
}

impl Display for ConnectionSpawnError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingPlayerId => formatter.write_str("spawn requires an assigned PlayerId"),
            Self::MissingHeroSelection => {
                formatter.write_str("spawn requires a hero/skin selection")
            }
            Self::UnsupportedHeroSelection => {
                formatter.write_str("spawn selection is not a valid catalog hero/skin pair")
            }
            Self::Selection(error) => Display::fmt(error, formatter),
            Self::World(error) => Display::fmt(error, formatter),
            Self::Network(error) => formatter.write_str(error),
        }
    }
}

impl Error for ConnectionSpawnError {}

impl From<FirstSpawnError> for ConnectionSpawnError {
    fn from(error: FirstSpawnError) -> Self {
        Self::Selection(error)
    }
}

impl From<WorldCharacterError> for ConnectionSpawnError {
    fn from(error: WorldCharacterError) -> Self {
        Self::World(error)
    }
}

pub fn reserve_connection_spawn_net_guids(
    player_ids: &mut PlayerIdAllocator,
) -> Result<ConnectionSpawnNetGuids, String> {
    let pawn = player_ids.allocate_pawn_net_guid()?;
    let skill_component = player_ids.allocate_component_net_guid()?;
    let inventory_manager = player_ids.allocate_component_net_guid()?;
    if pawn == skill_component || pawn == inventory_manager || skill_component == inventory_manager
    {
        return Err("Pawn, SkillComponent and InventoryManager NetGUIDs must be distinct".into());
    }
    Ok(ConnectionSpawnNetGuids {
        pawn,
        skill_component,
        inventory_manager,
    })
}

pub fn spawn_first_for_connection<'a>(
    game: &mut GameConnection,
    player_ids: &mut PlayerIdAllocator,
    world: &mut WorldCharacters,
    candidates: &[SpawnCandidate<'a>],
    team: u8,
    rule: SelectionRule,
    character: CharacterData,
    rng: &mut dyn RandomSource,
    trace: &mut dyn ClassifiedTrace,
) -> Result<ConnectionSpawn<'a>, ConnectionSpawnError> {
    spawn_first_for_connection_with_optional_character(
        game,
        player_ids,
        world,
        candidates,
        team,
        rule,
        Some(character),
        rng,
        trace,
    )
}

pub fn spawn_first_for_connection_with_optional_character<'a>(
    game: &mut GameConnection,
    player_ids: &mut PlayerIdAllocator,
    world: &mut WorldCharacters,
    candidates: &[SpawnCandidate<'a>],
    team: u8,
    rule: SelectionRule,
    character: Option<CharacterData>,
    rng: &mut dyn RandomSource,
    trace: &mut dyn ClassifiedTrace,
) -> Result<ConnectionSpawn<'a>, ConnectionSpawnError> {
    let player_id = game
        .identity()
        .and_then(|identity| identity.player_id)
        .ok_or(ConnectionSpawnError::MissingPlayerId)?;
    let loadout = game
        .joined_player_snapshot()
        .and_then(|player| player.selection)
        .ok_or(ConnectionSpawnError::MissingHeroSelection)?;
    let hero_id = selection_name_id(&loadout.hero.hero_id)
        .ok_or(ConnectionSpawnError::UnsupportedHeroSelection)?;
    let skin_id = selection_name_id(&loadout.skin.skin_id)
        .ok_or(ConnectionSpawnError::UnsupportedHeroSelection)?;
    validate_spawn_hero_skin(hero_id, skin_id)?;
    let character = resolve_spawn_character(hero_id, character)?;
    let selection = select_world_first_spawn(candidates, team, rule, world, rng, trace)?;
    let net_guids =
        reserve_connection_spawn_net_guids(player_ids).map_err(ConnectionSpawnError::Network)?;
    let pawn_net_guid = net_guids.pawn;
    let skill_component_net_guid = net_guids.skill_component;
    let inventory_manager_net_guid = net_guids.inventory_manager;
    let mut candidate_world = world.clone();
    candidate_world.add(WorldCharacter {
        player_id,
        hero_id,
        base_skin_id: skin_id,
        pawn_net_guid,
        team,
        character: Some(character),
        location: selection.adjustment.transform.location,
        replicated_movement: None,
    })?;
    game.queue_hero_pawn_spawn_with_components(
        pawn_net_guid,
        hero_id,
        skin_id,
        selection.network_transform(),
        skill_component_net_guid,
        inventory_manager_net_guid,
    )
    .map_err(ConnectionSpawnError::Network)?;
    *world = candidate_world;
    Ok(ConnectionSpawn {
        player_id,
        hero_id,
        base_skin_id: skin_id,
        pawn_net_guid,
        skill_component_net_guid,
        inventory_manager_net_guid,
        selection,
    })
}

pub(crate) fn validate_spawn_hero_skin(
    hero_id: u32,
    skin_id: u32,
) -> Result<(), ConnectionSpawnError> {
    let hero_id =
        i32::try_from(hero_id).map_err(|_| ConnectionSpawnError::UnsupportedHeroSelection)?;
    let skin_id =
        i32::try_from(skin_id).map_err(|_| ConnectionSpawnError::UnsupportedHeroSelection)?;
    crate::unlocked_catalog::validate_skin(hero_id, skin_id)
        .map_err(|_| ConnectionSpawnError::UnsupportedHeroSelection)?;
    Ok(())
}

fn resolve_spawn_character(
    hero_id: u32,
    character: Option<CharacterData>,
) -> Result<CharacterData, ConnectionSpawnError> {
    match character {
        Some(character) => Ok(character),
        None => default_hero_character_data(hero_id)
            .ok_or(ConnectionSpawnError::UnsupportedHeroSelection),
    }
}

fn selection_name_id(name: &NetworkName) -> Option<u32> {
    match name {
        NetworkName::Unmapped { name, number: 0 } => name.parse().ok(),
        _ => None,
    }
}
