use crate::battle_spawn::point_candidates;
use crate::game::{GameConnection, PlayerIdAllocator, RemotePlayer};
use crate::hero_movement_config::hero_replicated_movement_codec;
use crate::match_spawner::{
    ConnectionSpawn, ConnectionSpawnError, spawn_first_for_connection_with_optional_character,
};
use crate::movement_dispatch::ServerMovePackedEvent;
use crate::movement_runtime::{AuthoritativeMovement, MovementRuntimeOutcome};
use crate::replicated_movement::{ReplicatedMovement, ReplicatedMovementCodec};
use crate::round_match::RoundMatch;
use crate::session_movement::{
    SessionClockBackend, SessionControllerBackend, SessionPositionBackend, SessionSimulationBackend,
};
use crate::spawn::{CharacterData, RandomSource, SelectionRule, Vec3, spawn_points};
use crate::unreal::ActorSpawnVector;
use crate::world_movement::{WorldMoveEventState, WorldMovement};
use crate::world_state::{ClassifiedTrace, WorldCharacterError, WorldCharacters};
use std::cell::RefCell;
use std::collections::HashMap;
use std::net::SocketAddr;

pub fn spawn_initial_on_join_battle(
    round: &RoundMatch,
    game: &mut GameConnection,
    player_ids: &mut PlayerIdAllocator,
    world: &mut WorldCharacters,
    rule: SelectionRule,
    character: CharacterData,
    rng: &mut dyn RandomSource,
    trace: &mut dyn ClassifiedTrace,
) -> Result<Option<ConnectionSpawn<'static>>, String> {
    spawn_initial_on_join_battle_with_optional_character(
        round,
        game,
        player_ids,
        world,
        rule,
        Some(character),
        rng,
        trace,
    )
}

pub fn spawn_initial_on_join_battle_with_optional_character(
    round: &RoundMatch,
    game: &mut GameConnection,
    player_ids: &mut PlayerIdAllocator,
    world: &mut WorldCharacters,
    rule: SelectionRule,
    character: Option<CharacterData>,
    rng: &mut dyn RandomSource,
    trace: &mut dyn ClassifiedTrace,
) -> Result<Option<ConnectionSpawn<'static>>, String> {
    let Some(request) = game.join_battle() else {
        return Ok(None);
    };
    if game.local_pawn_plan().is_some() {
        return Ok(None);
    }
    if request.from_respawn == Some(true) {
        return Err("respawn JoinBattle requires an existing Pawn lifecycle".into());
    }
    if request.in_reconnected == Some(true) {
        return Err("reconnected JoinBattle requires a restored Pawn lifecycle".into());
    }
    let identity = game
        .identity()
        .ok_or_else(|| "JoinBattle spawn has no player identity".to_string())?;
    let player_id = identity
        .player_id
        .ok_or_else(|| "JoinBattle spawn has no PlayerId".to_string())?;
    let player_state = identity
        .net_guids
        .map(|guids| guids.player_state)
        .ok_or_else(|| "JoinBattle spawn has no PlayerState NetGUID".to_string())?;
    let team = round
        .roster()
        .iter()
        .find(|entry| entry.player_state == player_state)
        .map(|entry| entry.team)
        .ok_or_else(|| format!("JoinBattle player {player_id} is absent from the round roster"))?;
    if !matches!(team, 1 | 2) {
        return Err(format!(
            "JoinBattle player {player_id} has unsupported spawn team {team}"
        ));
    }
    let points = spawn_points();
    let point_refs = points.iter().collect::<Vec<_>>();
    let candidates = point_candidates(&point_refs);
    spawn_first_for_connection_with_optional_character(
        game,
        player_ids,
        world,
        &candidates,
        team,
        rule,
        character,
        rng,
        trace,
    )
    .map(Some)
    .map_err(|error: ConnectionSpawnError| error.to_string())
}

pub fn synchronize_remote_spawn_snapshot(
    world: &WorldCharacters,
    player: &mut RemotePlayer,
) -> Result<(), String> {
    let Some(pawn) = player.pawn.as_mut() else {
        return Ok(());
    };
    let player_id = player
        .identity
        .player_id
        .ok_or_else(|| "remote Pawn snapshot has no PlayerId".to_string())?;
    let character = world.get(player_id).ok_or_else(|| {
        format!("remote Pawn snapshot player {player_id} is absent from the world")
    })?;
    if pawn.actor_net_guid != character.pawn_net_guid {
        return Err(format!(
            "remote Pawn snapshot player {player_id} has NetGUID {}, expected {}",
            pawn.actor_net_guid, character.pawn_net_guid
        ));
    }
    let location = pawn
        .transform
        .location
        .as_mut()
        .ok_or_else(|| format!("remote Pawn snapshot player {player_id} has no Location"))?;
    location.value = ActorSpawnVector::new(
        character.location.x,
        character.location.y,
        character.location.z,
    );
    Ok(())
}

pub struct CommittedClientMovement {
    pub outcome: MovementRuntimeOutcome,
    pub replication_errors: Vec<(SocketAddr, String)>,
}

pub fn process_client_movement(
    games: &mut HashMap<SocketAddr, GameConnection>,
    source_peer: SocketAddr,
    event: &ServerMovePackedEvent,
    clock: &mut dyn SessionClockBackend,
    controller: &mut dyn SessionControllerBackend,
    simulation: &mut dyn SessionSimulationBackend,
    position: &mut dyn SessionPositionBackend,
) -> Result<(u32, MovementRuntimeOutcome), String> {
    let game = games
        .get_mut(&source_peer)
        .ok_or_else(|| "movement source session is absent".to_string())?;
    let player_id = game
        .identity()
        .and_then(|identity| identity.player_id)
        .ok_or_else(|| "movement source has no PlayerId".to_string())?;
    let outcome = game.process_client_move_event(event, clock, controller, simulation, position)?;
    Ok((player_id, outcome))
}

pub fn process_world_client_movement(
    world: &mut WorldCharacters,
    games: &mut HashMap<SocketAddr, GameConnection>,
    source_peer: SocketAddr,
    player_id: u32,
    event: &ServerMovePackedEvent,
    state: WorldMoveEventState,
) -> Result<(u32, MovementRuntimeOutcome), String> {
    let session_player_id = games
        .get(&source_peer)
        .and_then(|game| game.identity())
        .and_then(|identity| identity.player_id)
        .ok_or_else(|| "world movement source has no PlayerId".to_string())?;
    if session_player_id != player_id {
        return Err(format!(
            "world movement PlayerId {player_id} does not match session PlayerId {session_player_id}"
        ));
    }
    let shared = RefCell::new(WorldMovement::new(player_id, world));
    shared.borrow_mut().prepare_event(state);
    let result = {
        let mut backends = WorldMovement::backends(&shared);
        process_client_movement(
            games,
            source_peer,
            event,
            &mut backends.clock,
            &mut backends.controller,
            &mut backends.simulation,
            &mut backends.position,
        )
    };
    shared.borrow_mut().clear_event();
    drop(shared);
    result
}

pub fn commit_client_movement(
    world: &mut WorldCharacters,
    games: &mut HashMap<SocketAddr, GameConnection>,
    source_peer: SocketAddr,
    player_id: u32,
    outcome: MovementRuntimeOutcome,
) -> Result<CommittedClientMovement, String> {
    if !games.contains_key(&source_peer) {
        return Err("movement source session disappeared before commit".into());
    }
    let authoritative = outcome
        .accepted
        .map(|accepted| accepted.authoritative)
        .or_else(|| {
            outcome
                .response
                .as_ref()
                .map(|response| response.authoritative)
        });
    let replication_errors = if let Some(authoritative) = authoritative {
        apply_reconciled_hero_movement(world, games, source_peer, player_id, authoritative)?
    } else {
        Vec::new()
    };
    if let Some(response) = &outcome.response {
        games
            .get_mut(&source_peer)
            .unwrap()
            .queue_client_move_response(&response.response)?;
    }
    Ok(CommittedClientMovement {
        outcome,
        replication_errors,
    })
}

pub fn apply_reconciled_hero_movement(
    world: &mut WorldCharacters,
    games: &mut HashMap<SocketAddr, GameConnection>,
    source_peer: SocketAddr,
    player_id: u32,
    authoritative: AuthoritativeMovement,
) -> Result<Vec<(SocketAddr, String)>, String> {
    let hero_id = world
        .get(player_id)
        .ok_or_else(|| format!("movement player {player_id} is absent from the world"))?
        .hero_id;
    let codec = hero_replicated_movement_codec(hero_id)
        .ok_or_else(|| format!("movement player {player_id} has unknown hero {hero_id}"))?;
    let movement = authoritative.replicated_movement;
    world
        .set_movement_state(
            player_id,
            Vec3::new(
                authoritative.world_location[0],
                authoritative.world_location[1],
                authoritative.world_location[2],
            ),
            movement,
        )
        .map_err(|error| error.to_string())?;
    let mut errors = Vec::new();
    for (peer, game) in games.iter_mut().filter(|(peer, _)| **peer != source_peer) {
        if let Err(error) = game.queue_remote_pawn_movement(player_id, &codec, &movement) {
            errors.push((*peer, error));
        }
    }
    Ok(errors)
}

pub fn apply_validated_hero_movement(
    world: &mut WorldCharacters,
    games: &mut HashMap<SocketAddr, GameConnection>,
    source_peer: SocketAddr,
    player_id: u32,
    movement: ReplicatedMovement,
) -> Result<Vec<(SocketAddr, String)>, String> {
    let hero_id = world
        .get(player_id)
        .ok_or_else(|| format!("movement player {player_id} is absent from the world"))?
        .hero_id;
    let codec = hero_replicated_movement_codec(hero_id)
        .ok_or_else(|| format!("movement player {player_id} has unknown hero {hero_id}"))?;
    apply_validated_player_movement(world, games, source_peer, player_id, &codec, movement)
        .map_err(|error| error.to_string())
}

pub fn apply_validated_player_movement(
    world: &mut WorldCharacters,
    games: &mut HashMap<SocketAddr, GameConnection>,
    source_peer: SocketAddr,
    player_id: u32,
    codec: &ReplicatedMovementCodec,
    movement: ReplicatedMovement,
) -> Result<Vec<(SocketAddr, String)>, WorldCharacterError> {
    world.set_replicated_movement(player_id, movement)?;
    let mut errors = Vec::new();
    for (peer, game) in games.iter_mut().filter(|(peer, _)| **peer != source_peer) {
        if let Err(error) = game.queue_remote_pawn_movement(player_id, codec, &movement) {
            errors.push((*peer, error));
        }
    }
    Ok(errors)
}
