use crate::bot_replication::{BotLane, BotPlayerStateSnapshot, BotTeam};
use crate::draft_state::DraftRosterEntry;
use crate::game::{GameConnection, PlayerIdAllocator};
use crate::match_directives::MatchType;
use crate::round_match::{RoundMatch, RoundMatchOutput};
use crate::round_teams::RoundTeams;
use crate::unreal::NetworkName;
use std::collections::HashMap;
use std::net::SocketAddr;

pub fn is_vs_ai_session(game: &GameConnection) -> bool {
    game.match_directive()
        .is_some_and(|directive| directive.match_type() == MatchType::VsAi)
}

pub fn configured_vs_ai_team_map(
    games: &HashMap<SocketAddr, GameConnection>,
    config: &RoundTeams,
) -> Result<HashMap<u32, u8>, String> {
    let mut teams = HashMap::new();
    for game in games
        .values()
        .filter(|game| game.joined() && is_vs_ai_session(game))
    {
        let player_id = game
            .identity()
            .and_then(|identity| identity.player_id)
            .ok_or_else(|| "joined VS_AI session has no PlayerId".to_string())?;
        let install_id = game
            .install_id()
            .ok_or_else(|| format!("VS_AI player {player_id} has no InstallGUID"))?;
        let team = config.team(install_id).ok_or_else(|| {
            format!("VS_AI player {player_id} ({install_id}) has no configured team")
        })?;
        teams.insert(player_id, team);
    }
    Ok(teams)
}

pub fn ensure_vs_ai_bots(
    games: &mut HashMap<SocketAddr, GameConnection>,
    config: &RoundTeams,
    player_ids: &mut PlayerIdAllocator,
    runtime: &mut Option<Vec<BotPlayerStateSnapshot>>,
) -> Result<usize, String> {
    if runtime.is_none() {
        let human_count = games
            .values()
            .filter(|game| game.joined() && is_vs_ai_session(game))
            .count();
        let human_player_ids = games
            .values()
            .filter(|game| game.joined() && is_vs_ai_session(game))
            .filter_map(|game| game.identity().and_then(|identity| identity.player_id))
            .collect::<std::collections::HashSet<_>>();
        let mut bots = Vec::with_capacity(config.bots().len());
        for (index, definition) in config.bots().iter().enumerate() {
            let player_id = u32::try_from(human_count + index)
                .map_err(|_| "explicit bot PlayerId exceeds u32".to_string())?;
            if player_id > i32::MAX as u32 || human_player_ids.contains(&player_id) {
                return Err(format!(
                    "explicit bot PlayerId {player_id} collides with the roster"
                ));
            }
            let net_guids = player_ids.allocate_bot_net_guids()?;
            let team = BotTeam::try_from(definition.team)?;
            let lane = BotLane::try_from(definition.lane)?;
            bots.push(BotPlayerStateSnapshot {
                net_guid: net_guids.player_state,
                owner_net_guid: net_guids.controller,
                is_a_bot: true,
                player_id,
                team,
                client_login_id: definition.client_login_id.clone(),
                player_bot_name: definition.player_bot_name.clone(),
                hero_id: NetworkName::Unmapped {
                    name: definition.hero_id.to_string(),
                    number: 0,
                },
                hero_skin_id: NetworkName::Unmapped {
                    name: definition.hero_skin_id.to_string(),
                    number: 0,
                },
                is_hero_lock_in: true,
                desired_lane_position: lane,
                selected_lane_position: lane,
            });
        }
        *runtime = Some(bots);
    }
    let bots = runtime.as_deref().unwrap_or(&[]);
    let mut queued = 0;
    for game in games
        .values_mut()
        .filter(|game| game.joined() && is_vs_ai_session(game))
    {
        queued += game.snapshot_explicit_bots(bots)?;
    }
    Ok(queued)
}

pub fn vs_ai_roster(
    games: &HashMap<SocketAddr, GameConnection>,
    teams: &HashMap<u32, u8>,
    bots: &[BotPlayerStateSnapshot],
) -> Result<Vec<DraftRosterEntry>, String> {
    let mut players = Vec::new();
    for game in games
        .values()
        .filter(|game| game.joined() && is_vs_ai_session(game))
    {
        let identity = game
            .identity()
            .ok_or_else(|| "joined VS_AI session has no identity".to_string())?;
        let player_id = identity
            .player_id
            .ok_or_else(|| "joined VS_AI session has no PlayerId".to_string())?;
        let player_state = identity
            .net_guids
            .map(|guids| guids.player_state)
            .ok_or_else(|| format!("VS_AI player {player_id} has no PlayerState NetGUID"))?;
        let team = teams
            .get(&player_id)
            .copied()
            .ok_or_else(|| format!("VS_AI player {player_id} has no explicit team"))?;
        players.push((player_id, DraftRosterEntry { player_state, team }));
    }
    players.sort_by_key(|(player_id, _)| *player_id);
    let mut roster = players
        .into_iter()
        .map(|(_, entry)| entry)
        .collect::<Vec<_>>();
    roster.extend(bots.iter().map(|bot| DraftRosterEntry {
        player_state: bot.net_guid,
        team: bot.team.code(),
    }));
    Ok(roster)
}

pub fn update_vs_ai_roster(
    round: &mut RoundMatch,
    games: &HashMap<SocketAddr, GameConnection>,
    teams: &HashMap<u32, u8>,
    bots: &[BotPlayerStateSnapshot],
) -> Result<(), String> {
    if round.draft_state().is_some() {
        return Ok(());
    }
    let roster = vs_ai_roster(games, teams, bots)?;
    round.set_roster(roster).map_err(|error| error.to_string())
}

pub fn vs_ai_humans_all_locked(games: &HashMap<SocketAddr, GameConnection>) -> bool {
    let mut count = 0_usize;
    for game in games
        .values()
        .filter(|game| game.joined() && is_vs_ai_session(game))
    {
        count += 1;
        let locked = game
            .joined_player_snapshot()
            .and_then(|player| player.selection)
            .is_some_and(|selection| selection.hero.is_lock_in);
        if !locked {
            return false;
        }
    }
    count > 0
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoundDriveReport {
    pub output_count: usize,
    pub fanout_errors: Vec<(SocketAddr, String)>,
}

pub fn drive_vs_ai_round(
    round: &mut RoundMatch,
    games: &mut HashMap<SocketAddr, GameConnection>,
    roster: Vec<DraftRosterEntry>,
    now_seconds: f64,
) -> Result<RoundDriveReport, String> {
    let mut candidate = round.clone();
    if candidate.draft_state().is_none() {
        candidate
            .set_roster(roster)
            .map_err(|error| error.to_string())?;
    }
    let humans_locked = vs_ai_humans_all_locked(games);
    let mut outputs = candidate
        .set_all_locked(now_seconds, humans_locked)
        .map_err(|error| error.to_string())?;
    outputs.extend(
        candidate
            .tick(now_seconds)
            .map_err(|error| error.to_string())?,
    );
    let output_count = outputs.len();
    let fanout_errors = fanout_round_outputs(games, &outputs);
    *round = candidate;
    Ok(RoundDriveReport {
        output_count,
        fanout_errors,
    })
}

pub fn fanout_round_outputs(
    games: &mut HashMap<SocketAddr, GameConnection>,
    outputs: &[RoundMatchOutput],
) -> Vec<(SocketAddr, String)> {
    let mut errors = Vec::new();
    for (peer, game) in games
        .iter_mut()
        .filter(|(_, game)| game.joined() && is_vs_ai_session(game))
    {
        if let Err(error) = game.queue_round_outputs(outputs) {
            errors.push((*peer, error));
        }
    }
    errors
}
