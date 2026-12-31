use overprime_local_server::{
    accounts::ActiveAccountRegistry,
    battle_runtime::{
        spawn_initial_on_join_battle_with_optional_character, synchronize_remote_spawn_snapshot,
    },
    bot_replication::BotPlayerStateSnapshot,
    game::{ClientRpcEvent, GameConnection, HeroSelection, PlayerIdAllocator, RemotePlayer},
    gameplay_capture::{append_pc_gameplay_event, append_skill_gameplay_event},
    match_directives::{self, MatchType},
    overprime, ping, rooms,
    round_handler::SelectedGameModeType,
    round_match::RoundMatch,
    round_runtime::{
        configured_vs_ai_team_map, drive_vs_ai_round, ensure_vs_ai_bots, fanout_round_outputs,
        is_vs_ai_session, update_vs_ai_roster, vs_ai_roster,
    },
    round_teams::{RoundTeams, load_round_teams},
    spawn::{AdjustmentError, SelectionRule},
    spawn_rng::UcrtRandom,
    stateless::StatelessServer,
    unreal,
    world_state::WorldCharacters,
};
use std::collections::HashMap;
use std::env;
use std::fmt::{self, Display, Formatter};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const MAX_HTTP_HEADER_SIZE: usize = 64 * 1024;
const MAX_HTTP_BODY_SIZE: usize = 16 * 1024 * 1024;
static CONNECTION_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy)]
enum Mode {
    Tcp,
    Udp,
    Http,
    Overprime,
    Unreal,
    Ping,
}

struct Config {
    mode: Mode,
    bind: SocketAddr,
    advertise: Option<SocketAddr>,
    game_endpoint: Option<SocketAddr>,
    game_map: Option<String>,
    capture_dir: PathBuf,
    root: Option<PathBuf>,
    response_dir: Option<PathBuf>,
    tutorial_progress_file: Option<PathBuf>,
    hero_loadout_file: Option<PathBuf>,
    match_directive_file: Option<PathBuf>,
    round_teams_file: Option<PathBuf>,
    spawn_random_seed: Option<u32>,
    spawn_random_skip: usize,
    spawn_selection_rule: Option<SelectionRule>,
    skip_tutorial: bool,
    custom_standalone: bool,
    dynamic_config: Option<SocketAddr>,
    reply: Option<Vec<u8>>,
    direct_stateless: bool,
}

#[derive(Debug)]
struct AppError(String);

impl Display for AppError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl From<io::Error> for AppError {
    fn from(error: io::Error) -> Self {
        Self(error.to_string())
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), AppError> {
    let config = parse_args()?;
    if matches!(config.mode, Mode::Ping) {
        return ping::serve(config.bind).map_err(AppError::from);
    }
    if matches!(config.mode, Mode::Overprime) {
        overprime::set_skip_tutorial(config.skip_tutorial);
        rooms::initialize_shared_with_custom_standalone(
            config.tutorial_progress_file.as_deref(),
            config.hero_loadout_file.as_deref(),
            config.match_directive_file.as_deref(),
            config.custom_standalone,
        )
        .map_err(AppError)?;
        if config.custom_standalone {
            println!("Overprime Custom standalone enabled map=LV_Agolith_P humans_per_room=1");
        }
    }
    fs::create_dir_all(&config.capture_dir)?;
    if matches!(config.mode, Mode::Udp | Mode::Unreal) {
        return run_udp(&config);
    }

    let listener = TcpListener::bind(config.bind)
        .map_err(|error| AppError(format!("cannot bind {}: {error}", config.bind)))?;
    let mode = match config.mode {
        Mode::Tcp => "tcp",
        Mode::Udp => "udp",
        Mode::Http => "http",
        Mode::Overprime => "overprime",
        Mode::Unreal => "unreal",
        Mode::Ping => "ping",
    };
    let advertise = config.advertise.unwrap_or(config.bind);
    let game_endpoint = config
        .game_endpoint
        .unwrap_or_else(|| SocketAddr::new(advertise.ip(), 7777));
    println!("listening mode={mode} address={}", config.bind);

    for incoming in listener.incoming() {
        match incoming {
            Ok(stream) => {
                let capture_dir = config.capture_dir.clone();
                let root = config.root.clone();
                let response_dir = config.response_dir.clone();
                let dynamic_config = config.dynamic_config;
                let reply = config.reply.clone();
                let mode = config.mode;
                thread::spawn(move || {
                    if let Err(error) = handle_connection(
                        stream,
                        mode,
                        &capture_dir,
                        root.as_deref(),
                        response_dir.as_deref(),
                        dynamic_config,
                        reply,
                        advertise,
                        game_endpoint,
                    ) {
                        eprintln!("connection error: {error}");
                    }
                });
            }
            Err(error) => eprintln!("accept error: {error}"),
        }
    }
    Ok(())
}

pub(crate) fn unique_game_mode(
    modes: impl Iterator<Item = SelectedGameModeType>,
) -> Option<SelectedGameModeType> {
    let mut modes = modes;
    let first = modes.next()?;
    modes.all(|mode| mode == first).then_some(first)
}

pub(crate) fn enforce_unique_round_mode(
    game_mode: Option<SelectedGameModeType>,
    round_match: &mut Option<RoundMatch>,
    vs_ai_bots: &mut Option<Vec<BotPlayerStateSnapshot>>,
) -> Option<SelectedGameModeType> {
    if game_mode.is_none() {
        *round_match = None;
        *vs_ai_bots = None;
    }
    game_mode
}

fn selected_round_game_mode(
    games: &HashMap<SocketAddr, GameConnection>,
) -> Option<SelectedGameModeType> {
    unique_game_mode(games.values().filter_map(|game| {
        if !game.joined() || !is_vs_ai_session(game) {
            return None;
        }
        match game.match_directive()?.match_type() {
            MatchType::VsAi => Some(SelectedGameModeType::VsAi),
            MatchType::FakeAi2 => Some(SelectedGameModeType::FakeAi2),
            MatchType::Custom => None,
        }
    }))
}

fn run_udp(config: &Config) -> Result<(), AppError> {
    let socket = UdpSocket::bind(config.bind)
        .map_err(|error| AppError(format!("cannot bind UDP {}: {error}", config.bind)))?;
    if matches!(config.mode, Mode::Unreal) {
        socket.set_read_timeout(Some(Duration::from_millis(50)))?;
    }
    let mut stateless = if matches!(config.mode, Mode::Unreal) && !config.direct_stateless {
        Some(StatelessServer::from_os_random().map_err(AppError)?)
    } else {
        None
    };
    let started = Instant::now();
    let mut games: HashMap<SocketAddr, GameConnection> = HashMap::new();
    let mut player_ids = PlayerIdAllocator::new();
    let mut active_accounts = ActiveAccountRegistry::new();
    let mut round_teams: Option<RoundTeams> = config
        .round_teams_file
        .as_deref()
        .map(load_round_teams)
        .transpose()
        .map_err(AppError)?;
    let mut round_match: Option<RoundMatch> = None;
    let mut vs_ai_bots: Option<Vec<BotPlayerStateSnapshot>> = None;
    let mut last_round_error: Option<String> = None;
    let mut last_round_teams_refresh = 0.0_f64;
    let mut last_round_teams_error: Option<String> = None;
    let mut world = WorldCharacters::new();
    let mut spawn_rng = config.spawn_random_seed.map(|seed| {
        let mut rng = UcrtRandom::from_seed(seed);
        rng.skip(config.spawn_random_skip);
        rng
    });
    let mut last_spawn_errors: HashMap<SocketAddr, String> = HashMap::new();
    if let Some(teams) = &round_teams {
        println!(
            "UDP round teams configured={} explicit_bots={}",
            teams.len(),
            teams.bots().len()
        );
    }
    let mode = if matches!(config.mode, Mode::Unreal) {
        "unreal"
    } else {
        "udp"
    };
    println!("listening mode={mode} address={}", config.bind);
    let mut buffer = [0_u8; 65535];
    loop {
        let now_seconds = started.elapsed().as_secs_f64();
        if let Some(path) = config.round_teams_file.as_deref() {
            if now_seconds - last_round_teams_refresh >= 1.0 {
                last_round_teams_refresh = now_seconds;
                match load_round_teams(path) {
                    Ok(loaded) => {
                        round_teams = Some(loaded);
                        last_round_teams_error = None;
                    }
                    Err(error) => record_round_error(
                        &mut last_round_teams_error,
                        format!("round teams reload: {error}"),
                    ),
                }
            }
        }
        let expired_peers = games
            .iter()
            .filter(|(_, game)| game.should_expire(now_seconds))
            .map(|(peer, _)| *peer)
            .collect::<Vec<_>>();
        for expired_peer in expired_peers {
            println!("UDP idle session expired peer={expired_peer}");
            if let Some(player) =
                remove_game_connection(expired_peer, &mut games, &mut active_accounts, &mut world)
            {
                fanout_remote_player_exit(&mut games, expired_peer, &player, "expiry");
            }
        }
        let game_mode = selected_round_game_mode(&games);
        let has_vs_ai = game_mode.is_some();
        if !has_vs_ai {
            round_match = None;
            vs_ai_bots = None;
            last_round_error = None;
        }
        if has_vs_ai && round_match.is_none() {
            if let Some(teams) = &round_teams {
                let result = (|| -> Result<(), String> {
                    ensure_vs_ai_bots(&mut games, teams, &mut player_ids, &mut vs_ai_bots)?;
                    let team_map = configured_vs_ai_team_map(&games, teams)?;
                    let roster =
                        vs_ai_roster(&games, &team_map, vs_ai_bots.as_deref().unwrap_or(&[]))?;
                    let game_mode = game_mode.ok_or_else(|| {
                        "VS_AI round requires one consistent game mode".to_string()
                    })?;
                    let (round, initial) = RoundMatch::new_vs_ai(now_seconds, roster, game_mode)
                        .map_err(|error| error.to_string())?;
                    let errors = fanout_round_outputs(&mut games, &initial);
                    round_match = Some(round);
                    if let Some((peer, error)) = errors.first() {
                        return Err(format!("VS_AI initial fanout peer={peer}: {error}"));
                    }
                    println!("UDP VS_AI round started from configured roster");
                    Ok(())
                })();
                match result {
                    Ok(()) => last_round_error = None,
                    Err(error) => record_round_error(&mut last_round_error, error),
                }
            }
        }
        if let (Some(round), Some(teams)) = (&mut round_match, &round_teams) {
            let result = (|| -> Result<(), String> {
                let team_map = configured_vs_ai_team_map(&games, teams)?;
                let roster = vs_ai_roster(&games, &team_map, vs_ai_bots.as_deref().unwrap_or(&[]))?;
                let report = drive_vs_ai_round(round, &mut games, roster, now_seconds)
                    .map_err(|error| format!("VS_AI round drive: {error}"))?;
                if let Some((peer, error)) = report.fanout_errors.first() {
                    return Err(format!("VS_AI round fanout peer={peer}: {error}"));
                }
                Ok(())
            })();
            match result {
                Ok(()) => last_round_error = None,
                Err(error) => record_round_error(&mut last_round_error, error),
            }
        }
        let spawn_peers = if round_match.is_some() {
            games
                .iter()
                .filter(|(_, game)| {
                    game.joined()
                        && is_vs_ai_session(game)
                        && game.join_battle().is_some()
                        && game.local_pawn_plan().is_none()
                })
                .map(|(peer, _)| *peer)
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        for spawn_peer in spawn_peers {
            let result = (|| -> Result<Option<RemotePlayer>, String> {
                let rng = spawn_rng
                    .as_mut()
                    .ok_or_else(|| "JoinBattle spawn requires --spawn-random-seed".to_string())?;
                let rule = config.spawn_selection_rule.ok_or_else(|| {
                    "JoinBattle spawn requires --spawn-selection-rule".to_string()
                })?;
                let round = round_match.as_ref().unwrap();
                let mut trace = |_request: &overprime_local_server::spawn::TraceRequest| -> Result<
                    Vec<overprime_local_server::spawn::ClassifiedHit>,
                    AdjustmentError,
                > { Err(AdjustmentError::MissingTraceData) };
                let game = games
                    .get_mut(&spawn_peer)
                    .ok_or_else(|| "spawn session disappeared".to_string())?;
                let spawned = spawn_initial_on_join_battle_with_optional_character(
                    round,
                    game,
                    &mut player_ids,
                    &mut world,
                    rule,
                    None,
                    rng,
                    &mut trace,
                )?;
                let Some(spawned) = spawned else {
                    return Ok(None);
                };
                let mut player = game
                    .joined_player_snapshot()
                    .ok_or_else(|| "spawned player has no replication snapshot".to_string())?;
                synchronize_remote_spawn_snapshot(&world, &mut player)?;
                println!(
                    "UDP JoinBattle spawn peer={spawn_peer} player_id={} hero_id={} pawn_guid={} skill_component_guid={}",
                    spawned.player_id,
                    spawned.hero_id,
                    spawned.pawn_net_guid,
                    spawned.skill_component_net_guid
                );
                Ok(Some(player))
            })();
            match result {
                Ok(Some(player)) => {
                    last_spawn_errors.remove(&spawn_peer);
                    let player_id = player.identity.player_id.unwrap();
                    for (other_peer, other_game) in &mut games {
                        if *other_peer == spawn_peer {
                            continue;
                        }
                        if let Err(error) = other_game.queue_remote_player(player.clone()) {
                            eprintln!(
                                "UDP remote Pawn fanout peer={other_peer} player_id={player_id} error={error}"
                            );
                        }
                    }
                }
                Ok(None) => {}
                Err(error) => record_spawn_error(&mut last_spawn_errors, spawn_peer, error),
            }
        }
        for (peer, game) in &mut games {
            match game.tick_oodle(now_seconds) {
                Ok(Some(reply)) => {
                    let sent = match socket.send_to(&reply, *peer) {
                        Ok(sent) => sent,
                        Err(error) if error.kind() == io::ErrorKind::ConnectionReset => {
                            game.requeue_failed_remote_datagram();
                            eprintln!("UDP keepalive reset peer={peer}; continuing");
                            continue;
                        }
                        Err(error) => {
                            game.requeue_failed_remote_datagram();
                            return Err(error.into());
                        }
                    };
                    if sent != reply.len() {
                        game.requeue_failed_remote_datagram();
                        return Err(AppError(format!(
                            "partial UDP keepalive to {peer}: {sent}/{} bytes",
                            reply.len()
                        )));
                    }
                    let id = CONNECTION_ID.fetch_add(1, Ordering::Relaxed);
                    let stem = capture_stem(*peer, id);
                    let sent_path = config.capture_dir.join(format!("{stem}-sent.bin"));
                    fs::write(&sent_path, &reply)?;
                    println!("UDP keepalive peer={peer} bytes={sent}");
                }
                Ok(None) => {}
                Err(error) => eprintln!("UDP keepalive error peer={peer}: {error}"),
            }
        }
        let (count, peer) = match socket.recv_from(&mut buffer) {
            Ok(received) => received,
            Err(error)
                if matches!(config.mode, Mode::Unreal)
                    && error.kind() == io::ErrorKind::ConnectionReset =>
            {
                eprintln!("UDP receive reset; continuing");
                continue;
            }
            Err(error)
                if matches!(config.mode, Mode::Unreal)
                    && (error.kind() == io::ErrorKind::WouldBlock
                        || error.kind() == io::ErrorKind::TimedOut) =>
            {
                continue;
            }
            Err(error) => return Err(error.into()),
        };
        let id = CONNECTION_ID.fetch_add(1, Ordering::Relaxed);
        let stem = capture_stem(peer, id);
        let received_path = config.capture_dir.join(format!("{stem}-received.bin"));
        fs::write(&received_path, &buffer[..count])?;
        println!(
            "UDP received peer={peer} bytes={count} capture={}",
            received_path.display()
        );
        match unreal::decode_stateless_datagram(&buffer[..count]) {
            Ok(Some(unreal::StatelessPacket::Handshake(packet))) => println!(
                "UDP stateless peer={peer} restart={} challenge={} timestamp_bits={:016x} second_cookie={}",
                packet.has_restarted_handshake,
                packet.challenge_id,
                packet.timestamp.to_bits(),
                packet.restart_cookie.is_some()
            ),
            Ok(Some(unreal::StatelessPacket::Restart(value))) => {
                println!("UDP stateless short peer={peer} restart={value}")
            }
            Ok(None) => {}
            Err(error) => eprintln!("UDP stateless decode peer={peer} error={error}"),
        }
        let now_seconds = started.elapsed().as_secs_f64();
        let mut reply = if matches!(config.mode, Mode::Unreal) {
            let result = if config.direct_stateless {
                unreal::local_connectionless_reply(&buffer[..count])
            } else {
                stateless
                    .as_mut()
                    .unwrap()
                    .handle_datagram(peer, &buffer[..count], now_seconds)
            };
            match result {
                Ok(reply) => reply,
                Err(error) => {
                    eprintln!("UDP handshake decode peer={peer} error={error}");
                    None
                }
            }
        } else {
            config.reply.clone()
        };
        let mut game_response = false;
        let mut newly_joined_player = None;
        let mut newly_joined_vs_ai = false;
        let mut hello_reset_player = None;
        let mut explicit_disconnect = false;
        let mut selection_updates = Vec::new();
        let mut spell_updates = Vec::new();
        if matches!(config.mode, Mode::Unreal) {
            if let Some(bytes) = &reply {
                if let Ok(Some(unreal::StatelessPacket::Handshake(ack))) =
                    unreal::decode_stateless_datagram(bytes)
                {
                    if ack.timestamp < 0.0 {
                        if games
                            .get(&peer)
                            .is_some_and(|game| game.session_cookie() != ack.cookie)
                        {
                            println!("UDP replacing stateless session peer={peer}");
                            if let Some(player) = remove_game_connection(
                                peer,
                                &mut games,
                                &mut active_accounts,
                                &mut world,
                            ) {
                                fanout_remote_player_exit(
                                    &mut games,
                                    peer,
                                    &player,
                                    "cookie_replacement",
                                );
                            }
                        }
                        games.entry(peer).or_insert_with(|| {
                            GameConnection::new(ack.cookie, config.game_map.clone())
                        });
                    }
                }
            }
            if reply.is_none() {
                let mut login_snapshot = if games
                    .get(&peer)
                    .is_some_and(|game| game.install_id().is_none())
                {
                    let mut players = games
                        .iter()
                        .filter(|(other_peer, _)| **other_peer != peer)
                        .filter_map(|(_, game)| game.joined_player_snapshot())
                        .collect::<Vec<_>>();
                    players.sort_by_key(|player| player.identity.player_id);
                    players
                } else {
                    Vec::new()
                };
                for player in &mut login_snapshot {
                    synchronize_remote_spawn_snapshot(&world, player).map_err(AppError)?;
                }
                if let Some(game) = games.get_mut(&peer) {
                    let old_netspeed = game.netspeed();
                    let was_joined = game.joined();
                    let old_checker_stage = game.checker_stage();
                    let old_install_id = game.install_id();
                    let previous_player = game.joined_player_snapshot();
                    match game.handle_oodle_datagram(
                        &buffer[..count],
                        peer,
                        now_seconds,
                        &mut player_ids,
                        &mut active_accounts,
                    ) {
                        Ok(Some(response)) => {
                            reply = Some(response);
                            game_response = true;
                        }
                        Ok(None) => {}
                        Err(error) => {
                            eprintln!("UDP connected decode peer={peer} error={error}");
                        }
                    }
                    if was_joined && !game.joined() {
                        hello_reset_player = previous_player;
                    }
                    explicit_disconnect = game.disconnect_requested();
                    if game.install_id() != old_install_id {
                        if let (Some(install_id), Some(path)) =
                            (game.install_id(), config.hero_loadout_file.as_deref())
                        {
                            match rooms::hero_loadout_from_file(path, install_id) {
                                Ok(loadout) => {
                                    let selection = HeroSelection {
                                        hero: unreal::SelectedHeroParams {
                                            hero_id: unreal::NetworkName::Unmapped {
                                                name: loadout.hero_id.to_string(),
                                                number: 0,
                                            },
                                            is_lock_in: false,
                                        },
                                        skin: unreal::SelectedHeroSkinParams {
                                            skin_id: unreal::NetworkName::Unmapped {
                                                name: loadout.skin_id.to_string(),
                                                number: 0,
                                            },
                                        },
                                    };
                                    if let Err(error) = game.set_hero_selection(selection) {
                                        eprintln!(
                                            "UDP hero selection rejected peer={peer}: {error}"
                                        );
                                    } else {
                                        println!(
                                            "UDP hero selection peer={peer} hero_id={} skin_id={}",
                                            loadout.hero_id, loadout.skin_id
                                        );
                                    }
                                }
                                Err(error) => {
                                    eprintln!("UDP hero loadout read peer={peer}: {error}")
                                }
                            }
                        }
                        if let (Some(install_id), Some(path)) =
                            (game.install_id(), config.match_directive_file.as_deref())
                        {
                            match match_directives::match_directive_from_file(path, install_id) {
                                Ok(Some(directive)) => {
                                    let match_type = directive.match_type();
                                    let map = directive.map().to_string();
                                    match game.set_match_directive(directive) {
                                        Ok(()) => println!(
                                            "UDP match directive peer={peer} machine_id={install_id} match_type={} map={map}",
                                            match_type.code()
                                        ),
                                        Err(error) => eprintln!(
                                            "UDP match directive rejected peer={peer}: {error}"
                                        ),
                                    }
                                }
                                Ok(None) => {}
                                Err(error) => {
                                    eprintln!("UDP match directive read peer={peer}: {error}")
                                }
                            }
                        }
                    }
                    if old_install_id.is_none() && game.install_id().is_some() {
                        let remote_count = login_snapshot.len();
                        match game.snapshot_remote_players(login_snapshot) {
                            Ok(()) if remote_count > 0 => {
                                println!("UDP remote snapshot peer={peer} players={remote_count}")
                            }
                            Ok(()) => {}
                            Err(error) => {
                                eprintln!("UDP remote snapshot peer={peer} error={error}")
                            }
                        }
                        if is_vs_ai_session(game) {
                            if let Some(bots) = vs_ai_bots.as_deref() {
                                match game.snapshot_explicit_bots(bots) {
                                    Ok(count) if count > 0 => println!(
                                        "UDP explicit bot snapshot peer={peer} new_bots={count}"
                                    ),
                                    Ok(_) => {}
                                    Err(error) => eprintln!(
                                        "UDP explicit bot snapshot peer={peer} error={error}"
                                    ),
                                }
                            }
                        }
                    }
                    if game.netspeed() != old_netspeed {
                        if let Some(speed) = game.netspeed() {
                            println!("UDP NMT_Netspeed peer={peer} speed={speed}");
                        }
                    }
                    if game.checker_stage() != old_checker_stage {
                        println!(
                            "UDP checker peer={peer} stage={:?} pid={}",
                            game.checker_stage(),
                            game.checker_pid().unwrap_or("-")
                        );
                    }
                    if game.joined() && !was_joined {
                        newly_joined_vs_ai = is_vs_ai_session(game);
                        let player = game.joined_player_snapshot().ok_or_else(|| {
                            AppError("joined player has no replication identity".into())
                        })?;
                        let player_id = player
                            .identity
                            .player_id
                            .ok_or_else(|| AppError("joined player has no PlayerId".into()))?;
                        newly_joined_player = Some(player);
                        println!("UDP NMT_Join peer={peer} player_id={player_id}");
                    }
                    for event in game.take_client_rpc_events() {
                        let replicate_selection = matches!(
                            &event,
                            ClientRpcEvent::SelectHero(_) | ClientRpcEvent::SelectHeroSkin(_)
                        );
                        let handle = event.handle();
                        match event {
                            ClientRpcEvent::ClientHello(params) => println!(
                                "UDP actor RPC peer={} handle={} name=ClientHello client_version={:?} login_id={:?} client_name_present={} client_token_present={} anonymous_mode={:?} machine_id_present={} build_config_present={} client_revision_present={}",
                                peer,
                                handle,
                                params.client_version,
                                params.login_id,
                                params.client_name.is_some(),
                                params.client_token.is_some(),
                                params.is_anonymous_mode,
                                params.machine_id.is_some(),
                                params.in_current_build_config.is_some(),
                                params.in_client_revision.is_some()
                            ),
                            ClientRpcEvent::ClientSyncId(params) => println!(
                                "UDP actor RPC peer={} handle={} name=ClientSyncID login_id={:?} client_name_present={}",
                                peer,
                                handle,
                                params.login_id,
                                params.client_name.is_some()
                            ),
                            ClientRpcEvent::JoinBattle(params) => println!(
                                "UDP actor RPC peer={} handle={} name=JoinBattle from_respawn={:?} in_reconnected={:?}",
                                peer, handle, params.from_respawn, params.in_reconnected
                            ),
                            ClientRpcEvent::SelectHero(params) => println!(
                                "UDP actor RPC peer={} handle={} name=SelectHero hero_id={:?} lock_in={}",
                                peer, handle, params.hero_id, params.is_lock_in
                            ),
                            ClientRpcEvent::SelectHeroSkin(params) => println!(
                                "UDP actor RPC peer={} handle={} name=SelectHeroSkin skin_id={:?}",
                                peer, handle, params.skin_id
                            ),
                            ClientRpcEvent::SelectPlayerSpell(params) => {
                                let round_status =
                                    round_match.as_ref().map(|round| round.status() as u8);
                                match game.apply_client_player_spell(&params, round_status, false) {
                                    Ok(swapped) => {
                                        if let Some(player_id) = game
                                            .joined_player_snapshot()
                                            .and_then(|player| player.identity.player_id)
                                        {
                                            spell_updates.push((player_id, params.clone()));
                                        }
                                        println!(
                                            "UDP actor RPC peer={} handle={} name=SelectPlayerSpell executed=true slot={} spell_id={:?} editor_tool={} swapped={} slots={:?}",
                                            peer,
                                            handle,
                                            params.slot,
                                            params.spell_id,
                                            params.is_editor_tool,
                                            swapped,
                                            game.karma_slots()
                                        );
                                    }
                                    Err(error) => eprintln!(
                                        "UDP actor RPC peer={peer} handle={handle} name=SelectPlayerSpell executed=false slot={} spell_id={:?} error={error}",
                                        params.slot, params.spell_id
                                    ),
                                }
                            }
                            ClientRpcEvent::PossessToMyCharacterInternal => println!(
                                "UDP actor RPC peer={} handle={} name=PossessToMyCharacter_Internal",
                                peer, handle
                            ),
                            ClientRpcEvent::ServerAcknowledgePossession(params) => println!(
                                "UDP actor RPC peer={} handle={} name=ServerAcknowledgePossession pawn={:?}",
                                peer,
                                handle,
                                params.pawn.as_ref().map(|pawn| pawn.net_guid)
                            ),
                            ClientRpcEvent::PcGameplay(rpc) => {
                                let path = config.capture_dir.join("gameplay-events.jsonl");
                                if let Err(error) =
                                    append_pc_gameplay_event(&path, peer, now_seconds, &rpc)
                                {
                                    eprintln!(
                                        "UDP gameplay capture peer={peer} handle={handle} error={error}"
                                    );
                                }
                                println!(
                                    "UDP actor RPC peer={} handle={} name=PcGameplay decoded_only=true rpc={:?}",
                                    peer, handle, rpc
                                );
                            }
                        }
                        if replicate_selection {
                            if let Some(player) = game.joined_player_snapshot() {
                                selection_updates.push(player);
                            }
                        }
                    }
                    for event in game.take_skill_gameplay_events() {
                        let path = config.capture_dir.join("gameplay-events.jsonl");
                        if let Err(error) = append_skill_gameplay_event(
                            &path,
                            peer,
                            now_seconds,
                            event.component_net_guid,
                            &event.rpc,
                        ) {
                            eprintln!(
                                "UDP skill gameplay capture peer={peer} component={} error={error}",
                                event.component_net_guid
                            );
                        }
                        println!(
                            "UDP actor RPC peer={} name=SkillGameplay decoded_only=true component={} handle={} rpc={:?}",
                            peer,
                            event.component_net_guid,
                            event.rpc.handle(),
                            event.rpc
                        );
                    }
                    for event in game.take_client_move_events() {
                        println!(
                            "UDP ServerMovePacked peer={} channel={} content={} timestamp={:?} location={:?} pending={} old={}",
                            peer,
                            event.channel_index,
                            event.content_index,
                            event.movement.current.common.timestamp,
                            event.movement.current.common.location,
                            event.movement.pending.is_some(),
                            event.movement.old.is_some()
                        );
                    }
                    for bunch in game.take_ready_actor_bunches() {
                        println!(
                            "UDP actor bunch peer={} channel={} reliable={} sequence={:?} bits={}",
                            peer,
                            bunch.channel_index,
                            bunch.reliable,
                            bunch.reliable_sequence,
                            bunch.payload_bit_count
                        );
                    }
                }
                if !explicit_disconnect && hello_reset_player.is_none() {
                    for player in &selection_updates {
                        fanout_remote_player_selection(&mut games, peer, player);
                    }
                    let round_status = round_match.as_ref().map(|round| round.status() as u8);
                    for (player_id, params) in &spell_updates {
                        fanout_remote_player_spell(
                            &mut games,
                            peer,
                            *player_id,
                            params,
                            round_status,
                        );
                    }
                }
                if let Some(player) = hello_reset_player {
                    if let Some(player_id) = player.identity.player_id {
                        world.remove(player_id);
                    }
                    fanout_remote_player_exit(&mut games, peer, &player, "hello_reset");
                }
                if explicit_disconnect {
                    newly_joined_player = None;
                    if let Some(player) =
                        remove_game_connection(peer, &mut games, &mut active_accounts, &mut world)
                    {
                        fanout_remote_player_exit(&mut games, peer, &player, "explicit_disconnect");
                    }
                }
                if let Some(player) = newly_joined_player {
                    let player_id = player.identity.player_id.unwrap();
                    for (other_peer, other_game) in &mut games {
                        if *other_peer == peer {
                            continue;
                        }
                        match other_game.queue_remote_player(player.clone()) {
                            Ok(true) => println!(
                                "UDP remote fanout peer={other_peer} player_id={player_id}"
                            ),
                            Ok(false) => {}
                            Err(error) => eprintln!(
                                "UDP remote fanout peer={other_peer} player_id={player_id} error={error}"
                            ),
                        }
                    }
                    if newly_joined_vs_ai {
                        let game_mode = enforce_unique_round_mode(
                            selected_round_game_mode(&games),
                            &mut round_match,
                            &mut vs_ai_bots,
                        );
                        if game_mode.is_none() {
                            eprintln!("UDP VS_AI mixed game modes rejected; round reset");
                        } else if let Some(teams) = &round_teams {
                            let result = (|| -> Result<(), String> {
                                ensure_vs_ai_bots(
                                    &mut games,
                                    teams,
                                    &mut player_ids,
                                    &mut vs_ai_bots,
                                )?;
                                let team_map = configured_vs_ai_team_map(&games, teams)?;
                                if round_match.is_none() {
                                    let roster = vs_ai_roster(
                                        &games,
                                        &team_map,
                                        vs_ai_bots.as_deref().unwrap_or(&[]),
                                    )?;
                                    let game_mode = game_mode.ok_or_else(|| {
                                        "VS_AI round requires one consistent game mode".to_string()
                                    })?;
                                    let (round, initial) =
                                        RoundMatch::new_vs_ai(now_seconds, roster, game_mode)
                                            .map_err(|error| error.to_string())?;
                                    let errors = fanout_round_outputs(&mut games, &initial);
                                    round_match = Some(round);
                                    if let Some((other_peer, error)) = errors.first() {
                                        return Err(format!(
                                            "VS_AI initial fanout peer={other_peer}: {error}"
                                        ));
                                    }
                                    println!(
                                        "UDP VS_AI round started peer={peer} player_id={player_id}"
                                    );
                                } else {
                                    let round = round_match.as_mut().unwrap();
                                    update_vs_ai_roster(
                                        round,
                                        &games,
                                        &team_map,
                                        vs_ai_bots.as_deref().unwrap_or(&[]),
                                    )?;
                                    let game = games.get_mut(&peer).ok_or_else(|| {
                                        "new VS_AI session disappeared before snapshot".to_string()
                                    })?;
                                    game.queue_round_snapshot(round)?;
                                    println!(
                                        "UDP VS_AI round snapshot peer={peer} player_id={player_id} status={:?}",
                                        round.status()
                                    );
                                }
                                Ok(())
                            })();
                            match result {
                                Ok(()) => last_round_error = None,
                                Err(error) => record_round_error(&mut last_round_error, error),
                            }
                        }
                    }
                }
            }
        }
        if let Some(reply) = reply {
            let sent = match socket.send_to(&reply, peer) {
                Ok(sent) => sent,
                Err(error)
                    if matches!(config.mode, Mode::Unreal)
                        && error.kind() == io::ErrorKind::ConnectionReset =>
                {
                    eprintln!("UDP reply reset peer={peer}; continuing");
                    continue;
                }
                Err(error) => return Err(error.into()),
            };
            if sent != reply.len() {
                return Err(AppError(format!(
                    "partial UDP reply to {peer}: {sent}/{} bytes",
                    reply.len()
                )));
            }
            let sent_path = config.capture_dir.join(format!("{stem}-sent.bin"));
            fs::write(&sent_path, &reply)?;
            if matches!(config.mode, Mode::Unreal) {
                if game_response {
                    println!("UDP connected response peer={peer}");
                } else if config.direct_stateless {
                    println!("UDP direct-ack-zero-cookie peer={peer}");
                } else {
                    println!("UDP stateless challenge/ACK peer={peer}");
                }
            }
            println!("UDP replied peer={peer} bytes={sent}");
        }
    }
}

fn record_spawn_error(errors: &mut HashMap<SocketAddr, String>, peer: SocketAddr, error: String) {
    if errors.get(&peer) != Some(&error) {
        eprintln!("UDP spawn peer={peer}: {error}");
    }
    errors.insert(peer, error);
}

fn record_round_error(last_error: &mut Option<String>, error: String) {
    if last_error.as_deref() != Some(error.as_str()) {
        eprintln!("UDP {error}");
    }
    *last_error = Some(error);
}

fn remove_game_connection(
    peer: SocketAddr,
    games: &mut HashMap<SocketAddr, GameConnection>,
    active_accounts: &mut ActiveAccountRegistry,
    world: &mut WorldCharacters,
) -> Option<RemotePlayer> {
    let mut game = games.remove(&peer)?;
    let player = game.joined_player_snapshot();
    game.release_active_account(active_accounts);
    if let Some(player_id) = player.as_ref().and_then(|player| player.identity.player_id) {
        world.remove(player_id);
        println!("UDP session removed peer={peer} player_id={player_id}");
    } else {
        println!("UDP session removed peer={peer}");
    }
    player
}

fn fanout_remote_player_selection(
    games: &mut HashMap<SocketAddr, GameConnection>,
    source_peer: SocketAddr,
    player: &RemotePlayer,
) {
    let Some(player_id) = player.identity.player_id else {
        return;
    };
    for (other_peer, other_game) in games {
        if *other_peer == source_peer {
            continue;
        }
        match other_game.queue_remote_player_selection(player) {
            Ok(true) => println!(
                "UDP remote selection peer={other_peer} player_id={player_id} lock_in={}",
                player
                    .selection
                    .as_ref()
                    .is_some_and(|selection| selection.hero.is_lock_in)
            ),
            Ok(false) => {}
            Err(error) => eprintln!(
                "UDP remote selection peer={other_peer} player_id={player_id} error={error}"
            ),
        }
    }
}

fn fanout_remote_player_spell(
    games: &mut HashMap<SocketAddr, GameConnection>,
    source_peer: SocketAddr,
    player_id: u32,
    params: &unreal::SelectPlayerSpellParams,
    round_status: Option<u8>,
) {
    for (other_peer, other_game) in games {
        if *other_peer == source_peer {
            continue;
        }
        match other_game.queue_remote_player_spell(player_id, params, round_status) {
            Ok(true) => println!(
                "UDP remote spell peer={other_peer} player_id={player_id} slot={} spell_id={:?} slots={:?}",
                params.slot,
                params.spell_id,
                other_game.remote_karma_slots(player_id)
            ),
            Ok(false) => {}
            Err(error) => {
                eprintln!("UDP remote spell peer={other_peer} player_id={player_id} error={error}")
            }
        }
    }
}

fn fanout_remote_player_exit(
    games: &mut HashMap<SocketAddr, GameConnection>,
    source_peer: SocketAddr,
    player: &RemotePlayer,
    reason: &str,
) {
    let Some(player_id) = player.identity.player_id else {
        return;
    };
    for (other_peer, other_game) in games {
        if *other_peer == source_peer {
            continue;
        }
        match other_game.queue_remote_player_exit(player) {
            Ok(true) => {
                println!("UDP remote close peer={other_peer} player_id={player_id} reason={reason}")
            }
            Ok(false) => {}
            Err(error) => eprintln!(
                "UDP remote close peer={other_peer} player_id={player_id} reason={reason} error={error}"
            ),
        }
    }
}

fn parse_args() -> Result<Config, AppError> {
    let mut mode = None;
    let mut bind: Option<SocketAddr> = None;
    let mut advertise: Option<SocketAddr> = None;
    let mut game_endpoint: Option<SocketAddr> = None;
    let mut game_map = None;
    let mut capture_dir = PathBuf::from("captures");
    let mut root = None;
    let mut response_dir = None;
    let mut tutorial_progress_file = None;
    let mut hero_loadout_file = None;
    let mut match_directive_file = None;
    let mut round_teams_file = None;
    let mut spawn_random_seed = None;
    let mut spawn_random_skip = 0_usize;
    let mut spawn_selection_rule = None;
    let mut skip_tutorial = false;
    let mut custom_standalone = false;
    let mut dynamic_config: Option<SocketAddr> = None;
    let mut reply_path = None;
    let mut direct_stateless = false;
    let mut arguments = env::args().skip(1);

    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "-h" | "--help" => {
                print_help();
                std::process::exit(0);
            }
            "--mode" => {
                let value = next_value(&mut arguments, "--mode")?;
                mode = Some(match value.as_str() {
                    "tcp" => Mode::Tcp,
                    "udp" => Mode::Udp,
                    "http" => Mode::Http,
                    "overprime" => Mode::Overprime,
                    "unreal" => Mode::Unreal,
                    "ping" => Mode::Ping,
                    _ => {
                        return Err(AppError(
                            "--mode must be tcp, udp, http, overprime, unreal or ping".into(),
                        ));
                    }
                });
            }
            "--bind" => {
                let value = next_value(&mut arguments, "--bind")?;
                bind = Some(value.parse().map_err(|error| {
                    AppError(format!("invalid --bind address {value}: {error}"))
                })?);
            }
            "--capture-dir" => {
                capture_dir = PathBuf::from(next_value(&mut arguments, "--capture-dir")?);
            }
            "--advertise" => {
                let value = next_value(&mut arguments, "--advertise")?;
                advertise = Some(value.parse().map_err(|error| {
                    AppError(format!("invalid --advertise address {value}: {error}"))
                })?);
            }
            "--game-endpoint" => {
                let value = next_value(&mut arguments, "--game-endpoint")?;
                game_endpoint = Some(value.parse().map_err(|error| {
                    AppError(format!("invalid --game-endpoint address {value}: {error}"))
                })?);
            }
            "--game-map" => game_map = Some(next_value(&mut arguments, "--game-map")?),
            "--root" => {
                root = Some(PathBuf::from(next_value(&mut arguments, "--root")?));
            }
            "--response-dir" => {
                response_dir = Some(PathBuf::from(next_value(&mut arguments, "--response-dir")?));
            }
            "--tutorial-progress-file" => {
                tutorial_progress_file = Some(PathBuf::from(next_value(
                    &mut arguments,
                    "--tutorial-progress-file",
                )?));
            }
            "--hero-loadout-file" => {
                hero_loadout_file = Some(PathBuf::from(next_value(
                    &mut arguments,
                    "--hero-loadout-file",
                )?));
            }
            "--match-directive-file" => {
                match_directive_file = Some(PathBuf::from(next_value(
                    &mut arguments,
                    "--match-directive-file",
                )?));
            }
            "--round-teams-file" => {
                round_teams_file = Some(PathBuf::from(next_value(
                    &mut arguments,
                    "--round-teams-file",
                )?));
            }
            "--spawn-random-seed" => {
                let value = next_value(&mut arguments, "--spawn-random-seed")?;
                spawn_random_seed = Some(value.parse().map_err(|error| {
                    AppError(format!("invalid --spawn-random-seed {value}: {error}"))
                })?);
            }
            "--spawn-random-skip" => {
                let value = next_value(&mut arguments, "--spawn-random-skip")?;
                spawn_random_skip = value.parse().map_err(|error| {
                    AppError(format!("invalid --spawn-random-skip {value}: {error}"))
                })?;
            }
            "--spawn-selection-rule" => {
                let value = next_value(&mut arguments, "--spawn-selection-rule")?;
                spawn_selection_rule = Some(match value.as_str() {
                    "0" => SelectionRule::TeamFiltered,
                    "1" => SelectionRule::IgnoreTeam,
                    _ => {
                        return Err(AppError(
                            "--spawn-selection-rule must be 0 (team filtered) or 1 (ignore team)"
                                .into(),
                        ));
                    }
                });
            }
            "--dynamic-config" => {
                let value = next_value(&mut arguments, "--dynamic-config")?;
                dynamic_config = Some(value.parse().map_err(|error| {
                    AppError(format!("invalid --dynamic-config address {value}: {error}"))
                })?);
            }
            "--reply" => {
                reply_path = Some(PathBuf::from(next_value(&mut arguments, "--reply")?));
            }
            "--direct-stateless" => direct_stateless = true,
            "--skip-tutorial" => skip_tutorial = true,
            "--custom-standalone" => custom_standalone = true,
            _ => return Err(AppError(format!("unknown argument: {argument}"))),
        }
    }

    let mode = mode.ok_or_else(|| AppError("missing required --mode".into()))?;
    let bind = bind.ok_or_else(|| AppError("missing required --bind".into()))?;
    if matches!(mode, Mode::Http) && root.is_none() {
        return Err(AppError("HTTP mode requires --root".into()));
    }
    if matches!(mode, Mode::Http | Mode::Unreal | Mode::Ping) && reply_path.is_some() {
        return Err(AppError("--reply is only valid in TCP or UDP mode".into()));
    }
    if tutorial_progress_file.is_some() && !matches!(mode, Mode::Overprime) {
        return Err(AppError(
            "--tutorial-progress-file requires --mode overprime".into(),
        ));
    }
    if tutorial_progress_file
        .as_deref()
        .is_some_and(|path| path.as_os_str().is_empty())
    {
        return Err(AppError("--tutorial-progress-file cannot be empty".into()));
    }
    if hero_loadout_file.is_some() && !matches!(mode, Mode::Overprime | Mode::Unreal) {
        return Err(AppError(
            "--hero-loadout-file requires --mode overprime or unreal".into(),
        ));
    }
    if hero_loadout_file
        .as_deref()
        .is_some_and(|path| path.as_os_str().is_empty())
    {
        return Err(AppError("--hero-loadout-file cannot be empty".into()));
    }
    if match_directive_file.is_some() && !matches!(mode, Mode::Overprime | Mode::Unreal) {
        return Err(AppError(
            "--match-directive-file requires --mode overprime or unreal".into(),
        ));
    }
    if match_directive_file
        .as_deref()
        .is_some_and(|path| path.as_os_str().is_empty())
    {
        return Err(AppError("--match-directive-file cannot be empty".into()));
    }
    if round_teams_file.is_some() && !matches!(mode, Mode::Unreal) {
        return Err(AppError("--round-teams-file requires --mode unreal".into()));
    }
    if round_teams_file
        .as_deref()
        .is_some_and(|path| path.as_os_str().is_empty())
    {
        return Err(AppError("--round-teams-file cannot be empty".into()));
    }
    if (spawn_random_seed.is_some() || spawn_random_skip != 0 || spawn_selection_rule.is_some())
        && !matches!(mode, Mode::Unreal)
    {
        return Err(AppError(
            "spawn random/rule options require --mode unreal".into(),
        ));
    }
    if spawn_random_seed.is_some() && round_teams_file.is_none() {
        return Err(AppError(
            "--spawn-random-seed requires --round-teams-file".into(),
        ));
    }
    if spawn_random_seed.is_none() && (spawn_random_skip != 0 || spawn_selection_rule.is_some()) {
        return Err(AppError(
            "spawn skip/selection rule require --spawn-random-seed".into(),
        ));
    }
    if skip_tutorial && !matches!(mode, Mode::Overprime) {
        return Err(AppError("--skip-tutorial requires --mode overprime".into()));
    }
    if custom_standalone && !matches!(mode, Mode::Overprime) {
        return Err(AppError(
            "--custom-standalone requires --mode overprime".into(),
        ));
    }
    if direct_stateless && !matches!(mode, Mode::Unreal) {
        return Err(AppError("--direct-stateless requires --mode unreal".into()));
    }
    if game_map.is_some() && !matches!(mode, Mode::Unreal) {
        return Err(AppError("--game-map requires --mode unreal".into()));
    }
    if game_map.as_deref().is_some_and(str::is_empty) {
        return Err(AppError("--game-map cannot be empty".into()));
    }
    if matches!(mode, Mode::Overprime) && advertise.is_none() && bind.ip().is_unspecified() {
        return Err(AppError(
            "Overprime mode with a wildcard --bind requires --advertise IP:PORT".into(),
        ));
    }
    let reply = reply_path.map(fs::read).transpose()?;

    Ok(Config {
        mode,
        bind,
        advertise,
        game_endpoint,
        game_map,
        capture_dir,
        root,
        response_dir,
        tutorial_progress_file,
        hero_loadout_file,
        match_directive_file,
        round_teams_file,
        spawn_random_seed,
        spawn_random_skip,
        spawn_selection_rule,
        skip_tutorial,
        custom_standalone,
        dynamic_config,
        reply,
        direct_stateless,
    })
}

fn next_value(
    arguments: &mut impl Iterator<Item = String>,
    option: &str,
) -> Result<String, AppError> {
    arguments
        .next()
        .ok_or_else(|| AppError(format!("missing value after {option}")))
}

fn print_help() {
    println!(
        "overprime-local-server\n\
         \n\
         TCP capture/replay:\n\
           overprime-local-server --mode tcp --bind 127.0.0.1:PORT [--reply response.bin]\n\
         \n\
         UDP datagram capture/replay:\n\
           overprime-local-server --mode udp --bind 127.0.0.1:PORT [--reply response.bin]\n\
         \n\
         Unreal game UDP handshake:\n\
           overprime-local-server --mode unreal --bind 127.0.0.1:7777 [--match-directive-file PATH] [--round-teams-file PATH] [--spawn-random-seed N --spawn-selection-rule 0|1] [--direct-stateless]\n\
         \n\
         UDP ping acknowledgement:\n\
           overprime-local-server --mode ping --bind 0.0.0.0:27760\n\
         \n\
         HTTP capture/static responses:\n\
           overprime-local-server --mode http --bind 127.0.0.1:PORT --root site\n\
         \n\
         Overprime login/front protocol:\n\
           overprime-local-server --mode overprime --bind 127.0.0.1:PORT [--advertise IP:PORT] [--tutorial-progress-file PATH] [--hero-loadout-file PATH] [--match-directive-file PATH] [--skip-tutorial] [--custom-standalone]\n\
         \n\
         Common options:\n\
           --capture-dir DIRECTORY   Raw request capture directory (default: captures)\n\
           --response-dir DIRECTORY  JSON response templates: PROTOCOL.json; supports {{pid}}, {{ip}}, {{port}}, {{game_ip}}, {{game_port}}, {{token}}\n\
           --tutorial-progress-file PATH  Overprime mode: durable per-machine tutorial progress JSON\n\
           --hero-loadout-file PATH  Overprime: durable per-GUID hero/base-skin JSON; Unreal: read it for initial actor selection\n\
           --match-directive-file PATH  Overprime: durable per-GUID custom/VS_AI match JSON; Unreal: apply it after Login\n\
           --round-teams-file PATH     Unreal: explicit human InstallGUID/team JSON; enables shared VS_AI round with zero bots; reloads every second\n\
           --spawn-random-seed N      Unreal: explicit UCRT seed for FirstSpawn; requires round teams\n\
           --spawn-random-skip N      Unreal: advance the explicit UCRT state N outputs before spawning\n\
           --spawn-selection-rule 0|1 Unreal: 0=team filtered, 1=ignore team; required for automatic JoinBattle spawn\n\
           --skip-tutorial          Overprime mode: report all four tutorials as completed; replay remains available\n\
           --custom-standalone      Overprime: one-human Custom rooms on LV_Agolith_P; local gamestart notification, explicit slot bots, no dedicated directive/force_join\n\
           --game-endpoint IP:PORT   force_join destination (default: advertised IP, port 7777)\n\
           --game-map MAP            Unreal mode: map/URL sent in NMT_Welcome after Login\n\
           --direct-stateless       Unreal mode: local ACK shortcut without the HMAC challenge\n\
           --dynamic-config IP:PORT  HTTP mode: generate CDN login address dynamically"
    );
}

fn handle_connection(
    mut stream: TcpStream,
    mode: Mode,
    capture_dir: &Path,
    root: Option<&Path>,
    response_dir: Option<&Path>,
    dynamic_config: Option<SocketAddr>,
    reply: Option<Vec<u8>>,
    advertise: SocketAddr,
    game_endpoint: SocketAddr,
) -> Result<(), AppError> {
    let peer = stream.peer_addr()?;
    let id = CONNECTION_ID.fetch_add(1, Ordering::Relaxed);
    let stem = capture_stem(peer, id);
    println!("connected peer={peer} id={id}");
    stream.set_read_timeout(Some(Duration::from_secs(120)))?;

    match mode {
        Mode::Tcp => handle_tcp(&mut stream, capture_dir, &stem, reply)?,
        Mode::Udp => return Err(AppError("UDP mode does not use TCP connections".into())),
        Mode::Unreal => return Err(AppError("Unreal mode uses UDP connections".into())),
        Mode::Ping => return Err(AppError("Ping mode uses UDP datagrams".into())),
        Mode::Http => handle_http(
            &mut stream,
            capture_dir,
            &stem,
            root.unwrap(),
            dynamic_config,
        )?,
        Mode::Overprime => overprime::serve_connection(
            &mut stream,
            capture_dir,
            &stem,
            advertise,
            game_endpoint,
            response_dir,
        )
        .map_err(AppError)?,
    }

    println!("disconnected peer={peer} id={id}");
    Ok(())
}

fn handle_tcp(
    stream: &mut TcpStream,
    capture_dir: &Path,
    stem: &str,
    reply: Option<Vec<u8>>,
) -> Result<(), AppError> {
    let received_path = capture_dir.join(format!("{stem}-received.bin"));
    let sent_path = capture_dir.join(format!("{stem}-sent.bin"));
    let mut received_capture = File::create(received_path)?;
    let mut sent_capture = File::create(sent_path)?;
    let mut buffer = [0_u8; 16 * 1024];
    let mut reply_sent = false;

    loop {
        let count = match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => count,
            Err(error)
                if error.kind() == io::ErrorKind::WouldBlock
                    || error.kind() == io::ErrorKind::TimedOut =>
            {
                eprintln!("TCP read timeout; capture retained");
                break;
            }
            Err(error) => return Err(error.into()),
        };
        received_capture.write_all(&buffer[..count])?;
        received_capture.flush()?;
        println!(
            "TCP received bytes={count} total_capture={}",
            received_capture.metadata()?.len()
        );

        if !reply_sent {
            if let Some(response) = &reply {
                stream.write_all(response)?;
                stream.flush()?;
                sent_capture.write_all(response)?;
                sent_capture.flush()?;
                println!("TCP replied bytes={}", response.len());
                reply_sent = true;
            }
        }
    }
    Ok(())
}

fn handle_http(
    stream: &mut TcpStream,
    capture_dir: &Path,
    stem: &str,
    root: &Path,
    dynamic_config: Option<SocketAddr>,
) -> Result<(), AppError> {
    let request = read_http_request(stream)?;
    let mut capture = File::create(capture_dir.join(format!("{stem}-request.http")))?;
    capture.write_all(&request)?;
    capture.flush()?;

    let header_end = find_bytes(&request, b"\r\n\r\n")
        .ok_or_else(|| AppError("incomplete HTTP header".into()))?;
    let header = String::from_utf8_lossy(&request[..header_end]);
    let request_line = header.lines().next().unwrap_or_default();
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or_default();
    let target = parts.next().unwrap_or_default();

    if method != "GET" && method != "HEAD" {
        write_http_response(
            stream,
            405,
            "text/plain; charset=utf-8",
            b"Method Not Allowed\n",
            false,
        )?;
        println!("HTTP method={method} target={target} status=405");
        return Ok(());
    }

    if let Some(address) = dynamic_config {
        let path = target.split('?').next().unwrap_or(target);
        if path == "/" || path == "/0.1.1.json" {
            let body = format!(
                "{{\"serveraddress\":\"{}\",\"serverport\":{},\"is_patching\":false,\"patch_desc\":\"\",\"string_info\":\"\",\"tos_http_error_check\":false,\"version\":\"0.1.1\"}}",
                address.ip(),
                address.port()
            ).into_bytes();
            write_http_response(stream, 200, "application/json", &body, method == "HEAD")?;
            println!(
                "HTTP dynamic_config={address} method={method} target={target} status=200 bytes={}",
                body.len()
            );
            return Ok(());
        }
    }

    match resolve_http_path(root, target) {
        Some(path) if path.is_file() => {
            let body = fs::read(&path)?;
            let content_type = content_type_for(&path);
            write_http_response(stream, 200, content_type, &body, method == "HEAD")?;
            println!(
                "HTTP method={method} target={target} status=200 bytes={}",
                body.len()
            );
        }
        _ => {
            write_http_response(
                stream,
                404,
                "text/plain; charset=utf-8",
                b"Not Found\n",
                method == "HEAD",
            )?;
            println!("HTTP method={method} target={target} status=404");
        }
    }
    Ok(())
}

fn read_http_request(stream: &mut TcpStream) -> Result<Vec<u8>, AppError> {
    let mut request = Vec::new();
    let mut buffer = [0_u8; 8192];
    let mut expected_size = None;

    loop {
        let count = stream.read(&mut buffer)?;
        if count == 0 {
            return Err(AppError(
                "client closed before complete HTTP request".into(),
            ));
        }
        request.extend_from_slice(&buffer[..count]);

        if expected_size.is_none() {
            if let Some(header_end) = find_bytes(&request, b"\r\n\r\n") {
                if header_end > MAX_HTTP_HEADER_SIZE {
                    return Err(AppError("HTTP header too large".into()));
                }
                let header = String::from_utf8_lossy(&request[..header_end]);
                let content_length = parse_content_length(&header)?;
                if content_length > MAX_HTTP_BODY_SIZE {
                    return Err(AppError("HTTP body too large".into()));
                }
                expected_size = Some(header_end + 4 + content_length);
            } else if request.len() > MAX_HTTP_HEADER_SIZE {
                return Err(AppError("HTTP header too large".into()));
            }
        }

        if expected_size.is_some_and(|size| request.len() >= size) {
            return Ok(request);
        }
    }
}

fn parse_content_length(header: &str) -> Result<usize, AppError> {
    for line in header.split("\r\n").skip(1) {
        if let Some((name, value)) = line.split_once(':') {
            if name.trim().eq_ignore_ascii_case("content-length") {
                return value
                    .trim()
                    .parse()
                    .map_err(|error| AppError(format!("invalid Content-Length: {error}")));
            }
        }
    }
    Ok(0)
}

fn resolve_http_path(root: &Path, target: &str) -> Option<PathBuf> {
    let raw_path = target.split('?').next()?.split('#').next()?;
    let raw_path = raw_path.strip_prefix('/').unwrap_or(raw_path);
    let relative = if raw_path.is_empty() {
        "index.html"
    } else {
        raw_path
    };
    let relative_path = Path::new(relative);
    if relative_path
        .components()
        .any(|component| !matches!(component, Component::Normal(_)))
    {
        return None;
    }
    Some(root.join(relative_path))
}

fn content_type_for(path: &Path) -> &'static str {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("json") => "application/json",
        Some("html") => "text/html; charset=utf-8",
        Some("txt") => "text/plain; charset=utf-8",
        Some("bin") => "application/octet-stream",
        _ => "application/octet-stream",
    }
}

fn write_http_response(
    stream: &mut TcpStream,
    status: u16,
    content_type: &str,
    body: &[u8],
    head_only: bool,
) -> Result<(), AppError> {
    let reason = match status {
        200 => "OK",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Error",
    };
    let header = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    if !head_only {
        stream.write_all(body)?;
    }
    stream.flush()?;
    Ok(())
}

fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn capture_stem(peer: SocketAddr, id: u64) -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let address = peer.to_string().replace([':', '[', ']'], "_");
    format!("{timestamp}-{id}-{address}")
}
