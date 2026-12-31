use crate::json::{self, JsonValue};
use crate::match_directives::{
    MatchDirective, MatchType, load_match_directives, save_match_directives,
};
use crate::tutorial_rewards::{
    TutorialRewardLedger, checkpoint_set_ack, observe_legacy_tutorial_progress,
};
use crate::unlocked_catalog;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

const TUTORIAL_PROGRESS_FORMAT_VERSION: i64 = 2;
const CUSTOM_STANDALONE_MAP: &str = "LV_Agolith_P";
const CUSTOM_TEAM_SLOT_COUNT: i64 = 5;
const LEGACY_TUTORIAL_PROGRESS_FORMAT_VERSION: i64 = 1;
const MAX_TUTORIAL_PROGRESS_FILE_BYTES: u64 = 16 * 1024 * 1024;
const MAX_TUTORIAL_ACCOUNTS: usize = 65_536;
const MAX_TUTORIAL_CHECKPOINTS_PER_ACCOUNT: usize = 65_536;
const MAX_TUTORIAL_MACHINE_ID_BYTES: usize = 4 * 1024;
const HERO_LOADOUT_FORMAT_VERSION: i64 = 1;
const MAX_HERO_LOADOUT_FILE_BYTES: u64 = 16 * 1024 * 1024;
const MAX_HERO_LOADOUT_ACCOUNTS: usize = 65_536;
static DURABLE_TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

pub trait RoomSink: Send + Sync {
    fn send(&self, message: &str) -> Result<(), String>;
}

pub struct RoomOutcome {
    pub responses: Vec<String>,
    pub pushes: Vec<RoomPush>,
}

impl RoomOutcome {
    pub fn new(responses: Vec<String>) -> Self {
        Self {
            responses,
            pushes: Vec::new(),
        }
    }
}

pub struct RoomPush {
    connection_id: String,
    sink: Arc<dyn RoomSink>,
    message: String,
}

impl RoomPush {
    pub fn connection_id(&self) -> &str {
        &self.connection_id
    }

    pub fn send(&self) -> Result<(), String> {
        self.sink.send(&self.message)
    }
}

pub struct RoomService {
    state: Mutex<State>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TutorialProgress {
    pub stage: i64,
    pub is_clear: bool,
    pub cleared_stage: i64,
    pub checkpoints: BTreeMap<i64, i64>,
    pub rewards: TutorialRewardLedger,
}

#[derive(Default)]
struct State {
    rooms: Vec<GameWaitRoom>,
    identities: HashMap<String, Identity>,
    hero_loadouts: HashMap<String, HeroLoadout>,
    hero_loadout_file: Option<PathBuf>,
    match_directives: BTreeMap<String, MatchDirective>,
    match_directive_file: Option<PathBuf>,
    matchmaking: HashMap<String, PendingMatch>,
    custom_standalone: bool,
    tutorial_progress: HashMap<String, TutorialProgress>,
    tutorial_progress_file: Option<PathBuf>,
    memberships: HashMap<String, String>,
    sinks: HashMap<String, Arc<dyn RoomSink>>,
    next_room_number: i32,
    next_player_number: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeroLoadout {
    pub hero_id: i64,
    pub skin_id: i64,
}

impl Default for HeroLoadout {
    fn default() -> Self {
        Self {
            hero_id: 1002,
            skin_id: 1002001,
        }
    }
}

pub fn owned_hero_base_skin_id(hero_id: i64) -> Option<i64> {
    i32::try_from(hero_id)
        .ok()
        .and_then(unlocked_catalog::hero)
        .map(|hero| i64::from(hero.base_skin_id))
}

fn validate_hero_loadout(loadout: HeroLoadout) -> Result<(), String> {
    let hero_id = i32::try_from(loadout.hero_id)
        .map_err(|_| format!("hero_id {} is out of range", loadout.hero_id))?;
    let skin_id = i32::try_from(loadout.skin_id)
        .map_err(|_| format!("skin_id {} is out of range", loadout.skin_id))?;
    unlocked_catalog::validate_skin(hero_id, skin_id)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

struct PendingMatch {
    deadline: SystemTime,
    match_type: MatchType,
    native_room: Option<GameWaitRoom>,
}

#[derive(Clone)]
struct Identity {
    machine_id: String,
    nickname: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionProfile {
    pub account_id: String,
    pub nickname: String,
}

struct GameWaitRoom {
    number: i32,
    id: String,
    name: String,
    password: String,
    creation_date: String,
    max_player: i8,
    game_pick_type: i8,
    spectators_allow: bool,
    spectators_max_num: i8,
    map_name: String,
    server_version: String,
    time_limit_type: i8,
    game_room_state: i8,
    region: String,
    team1: Vec<RoomPlayer>,
    team2: Vec<RoomPlayer>,
    spectators: Vec<RoomPlayer>,
    standalone_start_notified: bool,
}

#[derive(Clone)]
struct RoomPlayer {
    connection_id: String,
    slot_index: i8,
    user_login_id: String,
    nickname: String,
    profile_img: String,
    is_host: bool,
    team_slot_type: i8,
    level: i8,
    is_ready: bool,
    is_playing: bool,
    is_bot: bool,
    bot_hero_id: i32,
    bot_position: i32,
    idp: String,
    idp_id: String,
    idp_nickname: String,
}

static SHARED: OnceLock<RoomService> = OnceLock::new();

pub fn initialize_shared(
    tutorial_progress_file: Option<&Path>,
    hero_loadout_file: Option<&Path>,
) -> Result<(), String> {
    initialize_shared_with_match_directives(tutorial_progress_file, hero_loadout_file, None)
}

pub fn initialize_shared_with_match_directives(
    tutorial_progress_file: Option<&Path>,
    hero_loadout_file: Option<&Path>,
    match_directive_file: Option<&Path>,
) -> Result<(), String> {
    initialize_shared_with_custom_standalone(
        tutorial_progress_file,
        hero_loadout_file,
        match_directive_file,
        false,
    )
}

pub fn initialize_shared_with_custom_standalone(
    tutorial_progress_file: Option<&Path>,
    hero_loadout_file: Option<&Path>,
    match_directive_file: Option<&Path>,
    custom_standalone: bool,
) -> Result<(), String> {
    let service = RoomService::with_files_and_custom_standalone(
        tutorial_progress_file,
        hero_loadout_file,
        match_directive_file,
        custom_standalone,
    )?;
    SHARED
        .set(service)
        .map_err(|_| "shared room service is already initialized".to_string())
}

pub fn shared() -> &'static RoomService {
    SHARED.get_or_init(RoomService::new)
}

impl RoomService {
    pub fn new() -> Self {
        Self::with_state(State::default())
    }

    pub fn with_tutorial_progress_file(path: impl AsRef<Path>) -> Result<Self, String> {
        Self::with_files(Some(path.as_ref()), None, None)
    }

    pub fn with_hero_loadout_file(path: impl AsRef<Path>) -> Result<Self, String> {
        Self::with_files(None, Some(path.as_ref()), None)
    }

    pub fn with_match_directive_file(path: impl AsRef<Path>) -> Result<Self, String> {
        Self::with_files(None, None, Some(path.as_ref()))
    }

    fn with_files(
        tutorial_progress_file: Option<&Path>,
        hero_loadout_file: Option<&Path>,
        match_directive_file: Option<&Path>,
    ) -> Result<Self, String> {
        Self::with_files_and_custom_standalone(
            tutorial_progress_file,
            hero_loadout_file,
            match_directive_file,
            false,
        )
    }

    pub fn with_files_and_custom_standalone(
        tutorial_progress_file: Option<&Path>,
        hero_loadout_file: Option<&Path>,
        match_directive_file: Option<&Path>,
        custom_standalone: bool,
    ) -> Result<Self, String> {
        if tutorial_progress_file.is_some_and(|path| path.as_os_str().is_empty()) {
            return Err("tutorial progress file path cannot be empty".to_string());
        }
        if hero_loadout_file.is_some_and(|path| path.as_os_str().is_empty()) {
            return Err("hero loadout file path cannot be empty".to_string());
        }
        if match_directive_file.is_some_and(|path| path.as_os_str().is_empty()) {
            return Err("match directive file path cannot be empty".to_string());
        }
        let tutorial_progress = tutorial_progress_file
            .map(load_tutorial_progress)
            .transpose()?
            .unwrap_or_default();
        let hero_loadouts = hero_loadout_file
            .map(load_hero_loadouts)
            .transpose()?
            .unwrap_or_default();
        let match_directives = match_directive_file
            .map(load_match_directives)
            .transpose()?
            .unwrap_or_default();
        Ok(Self::with_state(State {
            hero_loadouts,
            hero_loadout_file: hero_loadout_file.map(Path::to_path_buf),
            match_directives,
            match_directive_file: match_directive_file.map(Path::to_path_buf),
            custom_standalone,
            tutorial_progress,
            tutorial_progress_file: tutorial_progress_file.map(Path::to_path_buf),
            ..State::default()
        }))
    }

    fn with_state(mut state: State) -> Self {
        state.next_room_number = 1;
        state.next_player_number = 1;
        Self {
            state: Mutex::new(state),
        }
    }

    pub fn register_connection(&self, connection_id: &str, sink: Arc<dyn RoomSink>) {
        self.lock().sinks.insert(connection_id.to_string(), sink);
    }

    pub fn register_identity(&self, connection_id: &str, machine_id: &str) {
        let machine_id = crate::accounts::InstallGuid::parse(machine_id)
            .map(|id| id.canonical())
            .unwrap_or_else(|_| machine_id.to_string());
        let mut state = self.lock();
        if let Some(identity) = state.identities.get_mut(connection_id) {
            identity.machine_id = machine_id;
            return;
        }
        let nickname = format!("Player{}", state.next_player_number);
        state.next_player_number = state.next_player_number.saturating_add(1);
        state.identities.insert(
            connection_id.to_string(),
            Identity {
                machine_id,
                nickname,
            },
        );
    }

    pub fn session_profile(&self, connection_id: &str) -> Option<SessionProfile> {
        let state = self.lock();
        state
            .identities
            .get(connection_id)
            .map(|identity| SessionProfile {
                account_id: identity.machine_id.clone(),
                nickname: identity.nickname.clone(),
            })
    }

    pub fn hero_loadout(&self, connection_id: &str) -> HeroLoadout {
        let state = self.lock();
        let Some(identity) = state.identities.get(connection_id) else {
            return HeroLoadout::default();
        };
        state
            .hero_loadouts
            .get(&identity.machine_id)
            .copied()
            .unwrap_or_default()
    }

    pub fn set_hero_loadout(
        &self,
        connection_id: &str,
        loadout: HeroLoadout,
    ) -> Result<(), String> {
        let mut state = self.lock();
        let machine_id = state
            .identities
            .get(connection_id)
            .map(|identity| identity.machine_id.clone())
            .ok_or_else(|| "hero equipment arrived before enter_server".to_string())?;
        validate_hero_loadout(loadout)?;
        let mut next_loadouts = state.hero_loadouts.clone();
        next_loadouts.insert(machine_id, loadout);
        if let Some(path) = &state.hero_loadout_file {
            save_hero_loadouts(path, &next_loadouts)?;
        }
        state.hero_loadouts = next_loadouts;
        Ok(())
    }

    pub fn tutorial_progress(&self, connection_id: &str) -> Option<TutorialProgress> {
        let state = self.lock();
        let identity = state.identities.get(connection_id)?;
        state.tutorial_progress.get(&identity.machine_id).cloned()
    }

    pub fn disconnect(&self, connection_id: &str) -> Vec<RoomPush> {
        let mut state = self.lock();
        state.sinks.remove(connection_id);
        state.identities.remove(connection_id);
        state.matchmaking.remove(connection_id);
        state.leave_current_room(connection_id).unwrap_or_default()
    }

    pub fn handle(
        &self,
        protocol: &str,
        request: &JsonValue,
        connection_id: &str,
        game_endpoint: SocketAddr,
    ) -> Result<Option<RoomOutcome>, String> {
        if matches!(
            protocol,
            "mm_request" | "mm_request_extend_region" | "mm_accept" | "mm_decline" | "mm_remove"
        ) {
            return self
                .lock()
                .handle_matchmaking(protocol, request, connection_id, game_endpoint)
                .map(Some);
        }
        if protocol == "tutorial_state_set" {
            return self
                .lock()
                .record_tutorial_state(connection_id, request)
                .map(Some);
        }
        if protocol == "checkpoint_set" {
            return self
                .lock()
                .record_checkpoint(connection_id, request)
                .map(Some);
        }
        if matches!(
            protocol,
            "custom_ls_slotchangebot" | "custom_ls_slotdeletebot"
        ) {
            if !self.lock().custom_standalone {
                return Ok(None);
            }
            let pid = request
                .get("pid")
                .and_then(JsonValue::as_i64)
                .ok_or_else(|| format!("{protocol} packet has no numeric pid"))?;
            let mut state = self.lock();
            let outcome = match protocol {
                "custom_ls_slotchangebot" => {
                    state.change_standalone_bot(request, connection_id, pid)?
                }
                "custom_ls_slotdeletebot" => {
                    state.delete_standalone_bot(request, connection_id, pid)?
                }
                _ => unreachable!(),
            };
            return Ok(Some(outcome));
        }
        if !matches!(
            protocol,
            "custom_ls_create"
                | "custom_ls_roomlist"
                | "custom_ls_info"
                | "custom_ls_join"
                | "custom_ls_leave"
                | "custom_ls_gamestart"
        ) {
            return Ok(None);
        }
        let pid = request
            .get("pid")
            .and_then(JsonValue::as_i64)
            .ok_or_else(|| format!("{protocol} packet has no numeric pid"))?;
        let mut state = self.lock();
        let outcome = match protocol {
            "custom_ls_create" => state.create(request, connection_id, pid)?,
            "custom_ls_roomlist" => state.room_list(pid),
            "custom_ls_info" => state.info(connection_id, pid),
            "custom_ls_join" => state.join(request, connection_id, pid)?,
            "custom_ls_leave" => state.leave(connection_id, pid),
            "custom_ls_gamestart" => state.gamestart(connection_id, pid, game_endpoint)?,
            _ => unreachable!(),
        };
        Ok(Some(outcome))
    }

    pub fn expire_matchmaking(&self, connection_id: &str) -> Option<RoomOutcome> {
        let mut state = self.lock();
        let expired = state
            .matchmaking
            .get(connection_id)
            .is_some_and(|pending| SystemTime::now() >= pending.deadline);
        if !expired {
            return None;
        }
        state.matchmaking.remove(connection_id);
        Some(RoomOutcome::new(vec![
            "{\"Protocol\":\"mm_timeout\",\"mm_timeout\":true}".to_string(),
        ]))
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl State {
    fn record_tutorial_state(
        &mut self,
        connection_id: &str,
        request: &JsonValue,
    ) -> Result<RoomOutcome, String> {
        let stage = request
            .get("stage")
            .and_then(JsonValue::as_i64)
            .ok_or_else(|| "tutorial_state_set has no numeric stage".to_string())?;
        let is_clear = request
            .get("is_clear")
            .and_then(JsonValue::as_bool)
            .ok_or_else(|| "tutorial_state_set has no boolean is_clear".to_string())?;
        let machine_id = self
            .identities
            .get(connection_id)
            .map(|identity| identity.machine_id.clone())
            .ok_or_else(|| "tutorial_state_set arrived before enter_server".to_string())?;
        self.update_tutorial_progress(&machine_id, |progress| {
            progress
                .rewards
                .observe_tutorial_state(stage, is_clear)
                .map_err(|error| error.to_string())?;
            progress.stage = stage;
            progress.is_clear = is_clear;
            if is_clear {
                progress.cleared_stage = progress.cleared_stage.max(stage);
            }
            Ok(())
        })?;
        Ok(RoomOutcome::new(Vec::new()))
    }

    fn record_checkpoint(
        &mut self,
        connection_id: &str,
        request: &JsonValue,
    ) -> Result<RoomOutcome, String> {
        let pid = request
            .get("pid")
            .and_then(JsonValue::as_i64)
            .ok_or_else(|| "checkpoint_set has no numeric pid".to_string())?;
        let group_id = request
            .get("group_id")
            .and_then(JsonValue::as_i64)
            .ok_or_else(|| "checkpoint_set has no numeric group_id".to_string())?;
        let step = request
            .get("step")
            .and_then(JsonValue::as_i64)
            .ok_or_else(|| "checkpoint_set has no numeric step".to_string())?;
        let machine_id = self
            .identities
            .get(connection_id)
            .map(|identity| identity.machine_id.clone())
            .ok_or_else(|| "checkpoint_set arrived before enter_server".to_string())?;
        self.update_tutorial_progress(&machine_id, |progress| {
            progress.rewards.observe_checkpoint(group_id, step);
            progress.checkpoints.insert(group_id, step);
            Ok(())
        })?;
        Ok(RoomOutcome::new(vec![checkpoint_set_ack(
            pid, group_id, step,
        )]))
    }

    fn update_tutorial_progress(
        &mut self,
        machine_id: &str,
        update: impl FnOnce(&mut TutorialProgress) -> Result<(), String>,
    ) -> Result<(), String> {
        let mut next_progress = self.tutorial_progress.clone();
        update(next_progress.entry(machine_id.to_string()).or_default())?;
        if let Some(path) = &self.tutorial_progress_file {
            save_tutorial_progress(path, &next_progress)?;
        }
        self.tutorial_progress = next_progress;
        Ok(())
    }

    fn persist_match_directives(
        &mut self,
        updates: Vec<(crate::accounts::InstallGuid, MatchType)>,
    ) -> Result<(), String> {
        let Some(path) = &self.match_directive_file else {
            return Ok(());
        };
        let mut next_directives = self.match_directives.clone();
        for (machine_id, match_type) in updates {
            let canonical = machine_id.canonical();
            next_directives.insert(canonical, MatchDirective::new(machine_id, match_type));
        }
        save_match_directives(path, &next_directives)?;
        self.match_directives = next_directives;
        Ok(())
    }

    fn persist_connection_match_directive(
        &mut self,
        connection_id: &str,
        match_type: MatchType,
    ) -> Result<(), String> {
        if self.match_directive_file.is_none() {
            return Ok(());
        }
        let identity = self
            .identities
            .get(connection_id)
            .ok_or_else(|| format!("{match_type:?} match directive arrived before enter_server"))?;
        let machine_id = crate::accounts::InstallGuid::parse(&identity.machine_id)
            .map_err(|error| format!("match directive machine_id: {error}"))?;
        self.persist_match_directives(vec![(machine_id, match_type)])
    }

    fn native_vs_ai_room(&mut self, connection_id: &str) -> Result<GameWaitRoom, String> {
        let identity = self
            .identities
            .get(connection_id)
            .cloned()
            .ok_or_else(|| "native VS_AI game start arrived before enter_server".to_string())?;
        let number = self.next_room_number;
        self.next_room_number = self
            .next_room_number
            .checked_add(1)
            .ok_or_else(|| "room number space exhausted".to_string())?;
        let host = RoomPlayer::new(connection_id, &identity, true, 0);
        let mut team1 = vec![host];
        team1.extend(
            [(1010, 3), (1005, 2), (1009, 4), (1006, 5)]
                .into_iter()
                .enumerate()
                .map(|(slot, (hero_id, position))| {
                    RoomPlayer::new_bot(0, (slot + 1) as i8, hero_id, position)
                }),
        );
        let team2 = [(1010, 1), (1009, 2), (1007, 3), (1013, 4), (1006, 5)]
            .into_iter()
            .enumerate()
            .map(|(slot, (hero_id, position))| {
                RoomPlayer::new_bot(1, slot as i8, hero_id, position)
            })
            .collect();
        let room = GameWaitRoom {
            number,
            id: format!("vs-ai-{number}"),
            name: "Batalla contra la IA".to_string(),
            password: String::new(),
            creation_date: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs()
                .to_string(),
            max_player: 10,
            game_pick_type: 6,
            spectators_allow: true,
            spectators_max_num: 4,
            map_name: CUSTOM_STANDALONE_MAP.to_string(),
            server_version: "1.1.0".to_string(),
            time_limit_type: 0,
            game_room_state: 0,
            region: "Local".to_string(),
            team1,
            team2,
            spectators: Vec::new(),
            standalone_start_notified: true,
        };
        if !room.standalone_config_valid() {
            return Err("native VS_AI room configuration is invalid".to_string());
        }
        Ok(room)
    }

    fn native_vs_ai_game_start(room: &GameWaitRoom) -> RoomOutcome {
        let response = object([
            ("Protocol", string("custom_ls_gameStart_Not")),
            ("custom_ls_gameStart_Not", JsonValue::Bool(true)),
            ("UseDediServer", JsonValue::Bool(false)),
            ("gameWaitRoom", room.to_json()),
        ])
        .to_string();
        let clear_matchmaking = object([("mm_server_full", JsonValue::Bool(true))]).to_string();
        RoomOutcome::new(vec![response, clear_matchmaking])
    }

    fn handle_matchmaking(
        &mut self,
        protocol: &str,
        request: &JsonValue,
        connection_id: &str,
        game_endpoint: SocketAddr,
    ) -> Result<RoomOutcome, String> {
        let now = SystemTime::now();
        match protocol {
            "mm_request" => {
                let region = request.get("region").and_then(JsonValue::as_str);
                let match_type = match request.get("matchingType").and_then(JsonValue::as_str) {
                    Some("3") => Some(MatchType::VsAi),
                    Some("9") => Some(MatchType::FakeAi2),
                    _ => None,
                };
                let valid = request.get("is_rank").and_then(JsonValue::as_bool) == Some(false)
                    && request.get("num_players").and_then(JsonValue::as_i64) == Some(5)
                    && request.get("map").and_then(JsonValue::as_str) == Some("LV_Agolith_P")
                    && region == Some("Local")
                    && request.get("extend").and_then(JsonValue::as_bool).is_some()
                    && match_type.is_some()
                    && request
                        .get("language_code")
                        .and_then(JsonValue::as_str)
                        .is_some()
                    && request
                        .get("sound_language_code")
                        .and_then(JsonValue::as_str)
                        .is_some();
                if !valid {
                    return Ok(RoomOutcome::new(Vec::new()));
                }
                if let Some(pending) = self.matchmaking.get(connection_id) {
                    if now < pending.deadline {
                        return Ok(RoomOutcome::new(Vec::new()));
                    }
                }
                let match_type = match_type.unwrap();
                let region = region.unwrap();
                let native_room = if self.custom_standalone {
                    Some(self.native_vs_ai_room(connection_id)?)
                } else {
                    None
                };
                let matched_response = format!(
                    "{{\"Protocol\":\"mm_matched\",\"mm_matched\":{{\"num_players\":5,\"wait_time\":20,\"num_spectators\":0,\"map\":\"LV_Agolith_P\",\"is_rank\":false,\"region\":{},\"matchingType\":{}}}}}",
                    json::quote(region),
                    match_type.code()
                );
                let mut responses = Vec::new();
                if let Some(room) = &native_room {
                    responses.push(object([("gameWaitRoom", room.to_json())]).to_string());
                }
                responses.push(matched_response);
                self.matchmaking.insert(
                    connection_id.to_string(),
                    PendingMatch {
                        deadline: now + std::time::Duration::from_secs(20),
                        match_type,
                        native_room,
                    },
                );
                Ok(RoomOutcome::new(responses))
            }
            "mm_accept" => {
                let Some(pending) = self.matchmaking.remove(connection_id) else {
                    return Ok(RoomOutcome::new(Vec::new()));
                };
                if now >= pending.deadline {
                    return Ok(RoomOutcome::new(Vec::new()));
                }
                if self.custom_standalone {
                    let room = pending
                        .native_room
                        .as_ref()
                        .ok_or_else(|| "native VS_AI match has no prepared room".to_string())?;
                    return Ok(Self::native_vs_ai_game_start(room));
                }
                self.persist_connection_match_directive(connection_id, pending.match_type)?;
                let response = format!(
                    "{{\"Protocol\":\"custom_ls_gameStart_Not\",\"custom_ls_gameStart_Not\":true,\"UseDediServer\":true,\"force_join\":{{\"ip\":{},\"port\":{},\"match_type\":{}}}}}",
                    json::quote(&game_endpoint.ip().to_string()),
                    game_endpoint.port(),
                    pending.match_type.code()
                );
                Ok(RoomOutcome::new(vec![response]))
            }
            "mm_decline" | "mm_remove" => {
                self.matchmaking.remove(connection_id);
                Ok(RoomOutcome::new(Vec::new()))
            }
            "mm_request_extend_region" => Ok(RoomOutcome::new(Vec::new())),
            _ => Ok(RoomOutcome::new(Vec::new())),
        }
    }

    fn create(
        &mut self,
        request: &JsonValue,
        connection_id: &str,
        pid: i64,
    ) -> Result<RoomOutcome, String> {
        let Some(identity) = self.identities.get(connection_id).cloned() else {
            return Ok(error_outcome("custom_ls_create", pid));
        };
        if self.memberships.contains_key(connection_id) {
            return Ok(error_outcome("custom_ls_create", pid));
        }
        if self.custom_standalone && string_field(request, "mapname")? != CUSTOM_STANDALONE_MAP {
            return Ok(error_outcome("custom_ls_create", pid));
        }

        let max_player = number_field(request, "maxplayer")?;
        if max_player <= 0 {
            return Ok(error_outcome("custom_ls_create", pid));
        }
        let number = self.next_room_number;
        self.next_room_number = self
            .next_room_number
            .checked_add(1)
            .ok_or_else(|| "room number space exhausted".to_string())?;
        let id = format!("room-{number}");
        let host = RoomPlayer::new(connection_id, &identity, true, 0);
        let room = GameWaitRoom {
            number,
            id: id.clone(),
            name: string_field(request, "gamename")?,
            password: string_field(request, "password")?,
            creation_date: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs()
                .to_string(),
            max_player,
            game_pick_type: number_field(request, "pickType")?,
            spectators_allow: bool_field(request, "spectatorsAllow")?,
            spectators_max_num: number_field(request, "spectatorsMaxNum")?,
            map_name: string_field(request, "mapname")?,
            server_version: string_field(request, "versioncode")?,
            time_limit_type: number_field(request, "timeLimitType")?,
            game_room_state: 0,
            region: string_field(request, "region")?,
            team1: vec![host],
            team2: Vec::new(),
            spectators: Vec::new(),
            standalone_start_notified: false,
        };
        let response = room_response("custom_ls_create", pid, &room);
        self.memberships.insert(connection_id.to_string(), id);
        self.rooms.push(room);
        Ok(RoomOutcome::new(vec![response]))
    }

    fn room_list(&self, pid: i64) -> RoomOutcome {
        let rooms = self.rooms.iter().map(GameWaitRoom::list_json).collect();
        let response = object([
            ("Protocol", string("custom_ls_roomlist")),
            ("ack", number(pid)),
            ("result", number(0)),
            ("gameWaitRoomList", JsonValue::Array(rooms)),
        ])
        .to_string();
        RoomOutcome::new(vec![response])
    }

    fn info(&self, connection_id: &str, pid: i64) -> RoomOutcome {
        let Some(room) = self.current_room(connection_id) else {
            let response = object([
                ("Protocol", string("custom_ls_info")),
                ("ack", number(pid)),
                ("result", number(0)),
            ])
            .to_string();
            return RoomOutcome::new(vec![response]);
        };
        RoomOutcome::new(vec![room_response("custom_ls_info", pid, room)])
    }

    fn join(
        &mut self,
        request: &JsonValue,
        connection_id: &str,
        pid: i64,
    ) -> Result<RoomOutcome, String> {
        let Some(identity) = self.identities.get(connection_id).cloned() else {
            return Ok(error_outcome("custom_ls_join", pid));
        };
        if self.memberships.contains_key(connection_id) {
            return Ok(error_outcome("custom_ls_join", pid));
        }
        let room_id = string_field(request, "GameWaitRoomID")?;
        let password = string_field(request, "password")?;
        let Some(room_index) = self.rooms.iter().position(|room| room.id == room_id) else {
            return Ok(error_outcome("custom_ls_join", pid));
        };
        if self.rooms[room_index].password != password {
            return Ok(error_outcome("custom_ls_join", pid));
        }
        if self.custom_standalone && self.rooms[room_index].human_count() != 0 {
            return Ok(error_outcome("custom_ls_join", pid));
        }

        let recipient_ids = self.rooms[room_index]
            .players()
            .filter(|player| player.connection_id != connection_id)
            .map(|player| player.connection_id.clone())
            .collect::<Vec<_>>();
        let recipients = recipient_ids
            .into_iter()
            .filter_map(|id| self.sinks.get(&id).cloned().map(|sink| (id, sink)))
            .collect::<Vec<_>>();

        let room = &mut self.rooms[room_index];
        let Some(slot_index) = (0..room.max_player)
            .find(|slot| !room.team1.iter().any(|player| player.slot_index == *slot))
        else {
            return Ok(error_outcome("custom_ls_join", pid));
        };
        room.team1
            .push(RoomPlayer::new(connection_id, &identity, false, slot_index));
        let room_json = room.to_json();
        let join_nickname = identity.nickname.clone();
        self.memberships.insert(connection_id.to_string(), room_id);

        let response = object([
            ("Protocol", string("custom_ls_join")),
            ("ack", number(pid)),
            ("result", number(0)),
            ("gameWaitRoom", room_json.clone()),
        ])
        .to_string();
        let push = object([
            ("Protocol", string("custom_ls_Join_Not")),
            ("custom_ls_Join_Not", JsonValue::Bool(true)),
            ("join_user_nickname", string(&join_nickname)),
            ("gameWaitRoom", room_json),
        ])
        .to_string();
        let pushes = recipients
            .into_iter()
            .map(|(id, sink)| RoomPush {
                connection_id: id,
                sink,
                message: push.clone(),
            })
            .collect();
        Ok(RoomOutcome {
            responses: vec![response],
            pushes,
        })
    }

    fn leave(&mut self, connection_id: &str, pid: i64) -> RoomOutcome {
        let Some(pushes) = self.leave_current_room(connection_id) else {
            return error_outcome("custom_ls_leave", pid);
        };
        let response = object([
            ("Protocol", string("custom_ls_leave")),
            ("ack", number(pid)),
            ("result", number(0)),
        ])
        .to_string();
        RoomOutcome {
            responses: vec![response],
            pushes,
        }
    }

    fn leave_current_room(&mut self, connection_id: &str) -> Option<Vec<RoomPush>> {
        let room_id = self.memberships.get(connection_id)?;
        let room_index = self.rooms.iter().position(|room| room.id == *room_id)?;
        self.memberships.remove(connection_id);
        let leaver_nickname = self.rooms[room_index]
            .players()
            .find(|player| player.connection_id == connection_id)
            .map(|player| player.nickname.clone())
            .unwrap_or_default();
        let was_host = self.rooms[room_index].remove_player(connection_id);
        if self.custom_standalone && self.rooms[room_index].human_count() == 0 {
            self.rooms.remove(room_index);
            return Some(Vec::new());
        }
        if self.rooms[room_index].is_empty() {
            self.rooms.remove(room_index);
            return Some(Vec::new());
        }
        if was_host {
            self.rooms[room_index].promote_host();
        }
        let room_json = self.rooms[room_index].to_json();
        let recipients = self.rooms[room_index]
            .players()
            .filter_map(|player| {
                self.sinks
                    .get(&player.connection_id)
                    .cloned()
                    .map(|sink| (player.connection_id.clone(), sink))
            })
            .collect::<Vec<_>>();
        let leave = object([
            ("Protocol", string("custom_ls_leave_Not")),
            ("custom_ls_leave_Not", JsonValue::Bool(true)),
            ("leave_user_nickname", string(&leaver_nickname)),
            ("gameWaitRoom", room_json),
        ])
        .to_string();
        let mut messages = vec![leave];
        if was_host {
            if let Some(host) = self.rooms[room_index].host() {
                messages.push(
                    object([
                        ("Protocol", string("custom_ls_changeHost_Not")),
                        ("custom_ls_changeHost_Not", JsonValue::Bool(true)),
                        ("change_host_nickname", string(&host.nickname)),
                    ])
                    .to_string(),
                );
            }
        }
        let mut pushes = Vec::new();
        for (recipient_id, sink) in recipients {
            for message in &messages {
                pushes.push(RoomPush {
                    connection_id: recipient_id.clone(),
                    sink: sink.clone(),
                    message: message.clone(),
                });
            }
        }
        Some(pushes)
    }

    fn gamestart(
        &mut self,
        connection_id: &str,
        pid: i64,
        game_endpoint: SocketAddr,
    ) -> Result<RoomOutcome, String> {
        if self.custom_standalone {
            return Ok(self.gamestart_standalone(connection_id, pid));
        }
        let directive_updates = {
            let Some(room) = self.current_room(connection_id) else {
                return Ok(error_outcome("custom_ls_gamestart", pid));
            };
            if !room
                .host()
                .is_some_and(|host| host.connection_id == connection_id)
            {
                return Ok(error_outcome("custom_ls_gamestart", pid));
            }
            if self.match_directive_file.is_none() {
                Vec::new()
            } else {
                room.players()
                    .filter_map(|player| {
                        self.identities
                            .get(&player.connection_id)
                            .map(|identity| (&player.connection_id, identity.machine_id.as_str()))
                    })
                    .map(|(player_connection_id, machine_id)| {
                        crate::accounts::InstallGuid::parse(machine_id)
                            .map(|machine_id| (machine_id, MatchType::Custom))
                            .map_err(|error| {
                                format!(
                                    "custom match directive for connection {player_connection_id:?}: {error}"
                                )
                            })
                    })
                    .collect::<Result<Vec<_>, _>>()?
            }
        };
        self.persist_match_directives(directive_updates)?;
        let room = self
            .current_room(connection_id)
            .ok_or_else(|| "custom room disappeared while starting".to_string())?;
        let response = object([
            ("Protocol", string("custom_ls_gamestart")),
            ("ack", number(pid)),
            ("result", number(0)),
        ])
        .to_string();
        let message = object([
            ("Protocol", string("custom_ls_gameStart_Not")),
            ("custom_ls_gameStart_Not", JsonValue::Bool(true)),
            ("UseDediServer", JsonValue::Bool(true)),
            (
                "force_join",
                object([
                    ("ip", string(&game_endpoint.ip().to_string())),
                    ("port", number(game_endpoint.port())),
                    ("match_type", number(0)),
                ]),
            ),
        ])
        .to_string();
        let pushes = room
            .players()
            .filter_map(|player| {
                self.sinks
                    .get(&player.connection_id)
                    .cloned()
                    .map(|sink| RoomPush {
                        connection_id: player.connection_id.clone(),
                        sink,
                        message: message.clone(),
                    })
            })
            .collect();
        Ok(RoomOutcome {
            responses: vec![response],
            pushes,
        })
    }

    fn standalone_host_room_index(&self, connection_id: &str) -> Option<usize> {
        let room_id = self.memberships.get(connection_id)?;
        let room_index = self.rooms.iter().position(|room| room.id == *room_id)?;
        let room = &self.rooms[room_index];
        (room.human_count() == 1
            && room
                .host()
                .is_some_and(|host| host.connection_id == connection_id))
        .then_some(room_index)
    }

    fn change_standalone_bot(
        &mut self,
        request: &JsonValue,
        connection_id: &str,
        pid: i64,
    ) -> Result<RoomOutcome, String> {
        let protocol = "custom_ls_slotchangebot";
        let team_slot_type = number_field::<i64>(request, "team_slot_type")?;
        let slot_index = number_field::<i64>(request, "slot_index")?;
        let hero_id = number_field::<i64>(request, "bot_hero_id")?;
        let bot_position = number_field::<i64>(request, "bot_position")?;
        let Some(hero_id) = validated_bot_hero(hero_id) else {
            return Ok(error_outcome(protocol, pid));
        };
        if !valid_team_slot(team_slot_type, slot_index) || !valid_bot_position(bot_position) {
            return Ok(error_outcome(protocol, pid));
        }
        let Some(room_index) = self.standalone_host_room_index(connection_id) else {
            return Ok(error_outcome(protocol, pid));
        };
        let room = &mut self.rooms[room_index];
        let existing_index = room.team(team_slot_type).and_then(|players| {
            players
                .iter()
                .position(|player| i64::from(player.slot_index) == slot_index)
        });
        if existing_index.is_none()
            && (room.total_player_count() >= room.max_player as usize
                || room
                    .team(team_slot_type)
                    .is_none_or(|players| players.len() >= CUSTOM_TEAM_SLOT_COUNT as usize))
        {
            return Ok(error_outcome(protocol, pid));
        }
        let players = room.team_mut(team_slot_type).unwrap();
        if let Some(existing_index) = existing_index {
            let player = &mut players[existing_index];
            if !player.is_bot {
                return Ok(error_outcome(protocol, pid));
            }
            player.bot_hero_id = hero_id;
            player.bot_position = bot_position as i32;
            player.team_slot_type = team_slot_type as i8;
        } else {
            players.push(RoomPlayer::new_bot(
                team_slot_type as i8,
                slot_index as i8,
                hero_id,
                bot_position as i32,
            ));
        }
        Ok(standalone_bot_outcome(protocol, pid, room))
    }

    fn delete_standalone_bot(
        &mut self,
        request: &JsonValue,
        connection_id: &str,
        pid: i64,
    ) -> Result<RoomOutcome, String> {
        let protocol = "custom_ls_slotdeletebot";
        let team_slot_type = number_field::<i64>(request, "team_slot_type")?;
        let slot_index = number_field::<i64>(request, "slot_index")?;
        if !valid_team_slot(team_slot_type, slot_index) {
            return Ok(error_outcome(protocol, pid));
        }
        let Some(room_index) = self.standalone_host_room_index(connection_id) else {
            return Ok(error_outcome(protocol, pid));
        };
        let room = &mut self.rooms[room_index];
        let players = room.team_mut(team_slot_type).unwrap();
        let Some(bot_index) = players
            .iter()
            .position(|player| i64::from(player.slot_index) == slot_index && player.is_bot)
        else {
            return Ok(error_outcome(protocol, pid));
        };
        players.remove(bot_index);
        Ok(standalone_bot_outcome(protocol, pid, room))
    }

    fn gamestart_standalone(&mut self, connection_id: &str, pid: i64) -> RoomOutcome {
        let protocol = "custom_ls_gamestart";
        let Some(room_index) = self.standalone_host_room_index(connection_id) else {
            return error_outcome(protocol, pid);
        };
        let room = &mut self.rooms[room_index];
        if !room.standalone_config_valid() {
            return error_outcome(protocol, pid);
        }
        let response = object([
            ("Protocol", string(protocol)),
            ("ack", number(pid)),
            ("result", number(0)),
        ])
        .to_string();
        if room.standalone_start_notified {
            return RoomOutcome::new(vec![response]);
        }
        room.standalone_start_notified = true;
        let message = object([
            ("Protocol", string("custom_ls_gameStart_Not")),
            ("custom_ls_gameStart_Not", JsonValue::Bool(true)),
            ("UseDediServer", JsonValue::Bool(false)),
            ("gameWaitRoom", room.to_json()),
        ])
        .to_string();
        let pushes = self
            .sinks
            .get(connection_id)
            .cloned()
            .into_iter()
            .map(|sink| RoomPush {
                connection_id: connection_id.to_string(),
                sink,
                message: message.clone(),
            })
            .collect();
        RoomOutcome {
            responses: vec![response],
            pushes,
        }
    }

    fn current_room(&self, connection_id: &str) -> Option<&GameWaitRoom> {
        let room_id = self.memberships.get(connection_id)?;
        self.rooms.iter().find(|room| room.id == *room_id)
    }
}

pub fn hero_loadout_from_file(
    path: &Path,
    install_id: crate::accounts::InstallGuid,
) -> Result<HeroLoadout, String> {
    let loadouts = load_hero_loadouts(path)?;
    Ok(loadouts
        .get(&install_id.canonical())
        .copied()
        .unwrap_or_default())
}

fn load_hero_loadouts(path: &Path) -> Result<HashMap<String, HeroLoadout>, String> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(HashMap::new());
        }
        Err(error) => {
            return Err(format!(
                "cannot open hero loadout file {}: {error}",
                path.display()
            ));
        }
    };
    let mut input = String::new();
    file.take(MAX_HERO_LOADOUT_FILE_BYTES + 1)
        .read_to_string(&mut input)
        .map_err(|error| format!("cannot read hero loadout file {}: {error}", path.display()))?;
    if input.len() as u64 > MAX_HERO_LOADOUT_FILE_BYTES {
        return Err(format!(
            "hero loadout file {} exceeds {} bytes",
            path.display(),
            MAX_HERO_LOADOUT_FILE_BYTES
        ));
    }
    let value = json::parse(&input)
        .map_err(|error| format!("invalid hero loadout JSON in {}: {error}", path.display()))?;
    let loadouts = parse_hero_loadouts(value)
        .map_err(|error| format!("invalid hero loadout file {}: {error}", path.display()))?;
    validate_hero_loadouts(&loadouts)
        .map_err(|error| format!("invalid hero loadout file {}: {error}", path.display()))?;
    Ok(loadouts)
}

fn parse_hero_loadouts(value: JsonValue) -> Result<HashMap<String, HeroLoadout>, String> {
    let JsonValue::Array(root) = value else {
        return Err("root must be an array".to_string());
    };
    if root.len() != 2 {
        return Err("root must contain format version and accounts".to_string());
    }
    let version = json_integer(&root[0], "format version")?;
    if version != HERO_LOADOUT_FORMAT_VERSION {
        return Err(format!(
            "unsupported format version {version}; expected {HERO_LOADOUT_FORMAT_VERSION}"
        ));
    }
    let accounts = json_array(&root[1], "accounts")?;
    if accounts.len() > MAX_HERO_LOADOUT_ACCOUNTS {
        return Err(format!(
            "accounts exceeds {MAX_HERO_LOADOUT_ACCOUNTS} entries"
        ));
    }

    let mut loadouts = HashMap::new();
    for (account_index, account) in accounts.iter().enumerate() {
        let context = format!("account {account_index}");
        let fields = json_array(account, &context)?;
        if fields.len() != 3 {
            return Err(format!(
                "{context} must contain machine_id, hero_id and skin_id"
            ));
        }
        let JsonValue::String(machine_id) = &fields[0] else {
            return Err(format!("{context} machine_id must be a string"));
        };
        let machine_id = crate::accounts::InstallGuid::parse(machine_id)
            .map(|id| id.canonical())
            .map_err(|error| format!("{context} machine_id: {error}"))?;
        let loadout = HeroLoadout {
            hero_id: json_integer(&fields[1], &format!("{context} hero_id"))?,
            skin_id: json_integer(&fields[2], &format!("{context} skin_id"))?,
        };
        validate_hero_loadout(loadout).map_err(|error| format!("{context}: {error}"))?;
        if loadouts.insert(machine_id.clone(), loadout).is_some() {
            return Err(format!("duplicate canonical machine_id {machine_id:?}"));
        }
    }
    Ok(loadouts)
}

fn validate_hero_loadouts(loadouts: &HashMap<String, HeroLoadout>) -> Result<(), String> {
    if loadouts.len() > MAX_HERO_LOADOUT_ACCOUNTS {
        return Err(format!(
            "hero loadouts exceed {MAX_HERO_LOADOUT_ACCOUNTS} accounts"
        ));
    }
    for (machine_id, &loadout) in loadouts {
        let canonical = crate::accounts::InstallGuid::parse(machine_id)
            .map(|id| id.canonical())
            .map_err(|error| format!("hero loadout machine_id {machine_id:?}: {error}"))?;
        if canonical != *machine_id {
            return Err(format!(
                "hero loadout machine_id {machine_id:?} is not canonical uppercase"
            ));
        }
        validate_hero_loadout(loadout)
            .map_err(|error| format!("hero loadout for machine_id {machine_id:?}: {error}"))?;
    }
    Ok(())
}

fn serialize_hero_loadouts(loadouts: &HashMap<String, HeroLoadout>) -> Result<String, String> {
    validate_hero_loadouts(loadouts)?;
    let mut accounts = loadouts.iter().collect::<Vec<_>>();
    accounts.sort_by(|left, right| left.0.cmp(right.0));
    let accounts = accounts
        .into_iter()
        .map(|(machine_id, loadout)| {
            JsonValue::Array(vec![
                JsonValue::String(machine_id.clone()),
                JsonValue::Number(loadout.hero_id.to_string()),
                JsonValue::Number(loadout.skin_id.to_string()),
            ])
        })
        .collect();
    let document = JsonValue::Array(vec![
        JsonValue::Number(HERO_LOADOUT_FORMAT_VERSION.to_string()),
        JsonValue::Array(accounts),
    ]);
    Ok(format!("{document}\n"))
}

fn save_hero_loadouts(path: &Path, loadouts: &HashMap<String, HeroLoadout>) -> Result<(), String> {
    let contents = serialize_hero_loadouts(loadouts)?;
    save_durable_file(path, &contents, MAX_HERO_LOADOUT_FILE_BYTES, "hero loadout")
}

fn load_tutorial_progress(path: &Path) -> Result<HashMap<String, TutorialProgress>, String> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(HashMap::new());
        }
        Err(error) => {
            return Err(format!(
                "cannot open tutorial progress file {}: {error}",
                path.display()
            ));
        }
    };
    let mut input = String::new();
    file.take(MAX_TUTORIAL_PROGRESS_FILE_BYTES + 1)
        .read_to_string(&mut input)
        .map_err(|error| {
            format!(
                "cannot read tutorial progress file {}: {error}",
                path.display()
            )
        })?;
    if input.len() as u64 > MAX_TUTORIAL_PROGRESS_FILE_BYTES {
        return Err(format!(
            "tutorial progress file {} exceeds {} bytes",
            path.display(),
            MAX_TUTORIAL_PROGRESS_FILE_BYTES
        ));
    }
    let value = json::parse(&input).map_err(|error| {
        format!(
            "invalid tutorial progress JSON in {}: {error}",
            path.display()
        )
    })?;
    let progress = parse_tutorial_progress(value)
        .map_err(|error| format!("invalid tutorial progress file {}: {error}", path.display()))?;
    validate_tutorial_progress(&progress)
        .map_err(|error| format!("invalid tutorial progress file {}: {error}", path.display()))?;
    Ok(progress)
}

fn parse_tutorial_progress(value: JsonValue) -> Result<HashMap<String, TutorialProgress>, String> {
    let JsonValue::Array(root) = value else {
        return Err("root must be an array".to_string());
    };
    if root.len() != 2 {
        return Err("root must contain format version and accounts".to_string());
    }
    let version = json_integer(&root[0], "format version")?;
    if version != LEGACY_TUTORIAL_PROGRESS_FORMAT_VERSION
        && version != TUTORIAL_PROGRESS_FORMAT_VERSION
    {
        return Err(format!(
            "unsupported format version {version}; expected {LEGACY_TUTORIAL_PROGRESS_FORMAT_VERSION} or {TUTORIAL_PROGRESS_FORMAT_VERSION}"
        ));
    }
    let legacy = version == LEGACY_TUTORIAL_PROGRESS_FORMAT_VERSION;
    let accounts = json_array(&root[1], "accounts")?;
    if accounts.len() > MAX_TUTORIAL_ACCOUNTS {
        return Err(format!("accounts exceeds {MAX_TUTORIAL_ACCOUNTS} entries"));
    }

    let mut progress = HashMap::new();
    for (account_index, account) in accounts.iter().enumerate() {
        let context = format!("account {account_index}");
        let fields = json_array(account, &context)?;
        let expected_fields = if legacy { 5 } else { 9 };
        if fields.len() != expected_fields {
            return Err(format!(
                "{context} must contain {expected_fields} fields for format version {version}"
            ));
        }
        let JsonValue::String(machine_id) = &fields[0] else {
            return Err(format!("{context} machine_id must be a string"));
        };
        let stage = json_integer(&fields[1], &format!("{context} stage"))?;
        let JsonValue::Bool(is_clear) = fields[2] else {
            return Err(format!("{context} is_clear must be a boolean"));
        };
        let cleared_stage = json_integer(&fields[3], &format!("{context} cleared_stage"))?;
        let checkpoint_values = json_array(&fields[4], &format!("{context} checkpoints"))?;
        if checkpoint_values.len() > MAX_TUTORIAL_CHECKPOINTS_PER_ACCOUNT {
            return Err(format!(
                "{context} checkpoints exceeds {MAX_TUTORIAL_CHECKPOINTS_PER_ACCOUNT} entries"
            ));
        }
        let mut checkpoints = BTreeMap::new();
        for (checkpoint_index, checkpoint) in checkpoint_values.iter().enumerate() {
            let checkpoint_context = format!("{context} checkpoint {checkpoint_index}");
            let fields = json_array(checkpoint, &checkpoint_context)?;
            if fields.len() != 2 {
                return Err(format!(
                    "{checkpoint_context} must contain group_id and step"
                ));
            }
            let group_id = json_integer(&fields[0], &format!("{checkpoint_context} group_id"))?;
            let step = json_integer(&fields[1], &format!("{checkpoint_context} step"))?;
            if checkpoints.insert(group_id, step).is_some() {
                return Err(format!(
                    "{context} has duplicate checkpoint group_id {group_id}"
                ));
            }
        }
        let rewards = if legacy {
            let mut rewards = TutorialRewardLedger::default();
            observe_legacy_tutorial_progress(&mut rewards, stage, is_clear, &checkpoints)
                .map_err(|error| format!("{context} legacy reward ledger: {error}"))?;
            rewards
        } else {
            let completed_stages =
                parse_tutorial_stage_set(&fields[5], &format!("{context} completed stages"))?;
            let granted_stages =
                parse_tutorial_stage_set(&fields[6], &format!("{context} granted stages"))?;
            let JsonValue::Bool(onboarding_checkpoint_seen) = fields[7] else {
                return Err(format!(
                    "{context} onboarding_checkpoint_seen must be a boolean"
                ));
            };
            let JsonValue::Bool(onboarding_granted) = fields[8] else {
                return Err(format!("{context} onboarding_granted must be a boolean"));
            };
            TutorialRewardLedger::from_parts(
                completed_stages,
                granted_stages,
                onboarding_checkpoint_seen,
                onboarding_granted,
            )
            .map_err(|error| format!("{context} reward ledger: {error}"))?
        };
        let tutorial = TutorialProgress {
            stage,
            is_clear,
            cleared_stage,
            checkpoints,
            rewards,
        };
        if progress.insert(machine_id.clone(), tutorial).is_some() {
            return Err(format!("duplicate machine_id {machine_id:?}"));
        }
    }
    Ok(progress)
}

fn parse_tutorial_stage_set(value: &JsonValue, context: &str) -> Result<BTreeSet<u8>, String> {
    let values = json_array(value, context)?;
    if values.len() > 4 {
        return Err(format!("{context} exceeds four tutorial stages"));
    }
    let mut stages = BTreeSet::new();
    for (index, value) in values.iter().enumerate() {
        let raw = json_integer(value, &format!("{context} entry {index}"))?;
        let stage = u8::try_from(raw)
            .map_err(|_| format!("{context} entry {index} is outside the u8 range"))?;
        if !stages.insert(stage) {
            return Err(format!("{context} contains duplicate stage {stage}"));
        }
    }
    Ok(stages)
}

fn json_array<'a>(value: &'a JsonValue, context: &str) -> Result<&'a [JsonValue], String> {
    match value {
        JsonValue::Array(values) => Ok(values),
        _ => Err(format!("{context} must be an array")),
    }
}

fn json_integer(value: &JsonValue, context: &str) -> Result<i64, String> {
    match value {
        JsonValue::Number(value) => value
            .parse::<i64>()
            .map_err(|_| format!("{context} must be a signed 64-bit integer")),
        _ => Err(format!("{context} must be a signed 64-bit integer")),
    }
}

fn validate_tutorial_progress(progress: &HashMap<String, TutorialProgress>) -> Result<(), String> {
    if progress.len() > MAX_TUTORIAL_ACCOUNTS {
        return Err(format!(
            "tutorial progress exceeds {MAX_TUTORIAL_ACCOUNTS} accounts"
        ));
    }
    for (machine_id, tutorial) in progress {
        if machine_id.len() > MAX_TUTORIAL_MACHINE_ID_BYTES {
            return Err(format!(
                "tutorial machine_id exceeds {MAX_TUTORIAL_MACHINE_ID_BYTES} bytes"
            ));
        }
        if tutorial.cleared_stage < 0 {
            return Err(format!(
                "tutorial cleared_stage for machine_id {machine_id:?} cannot be negative"
            ));
        }
        if tutorial.checkpoints.len() > MAX_TUTORIAL_CHECKPOINTS_PER_ACCOUNT {
            return Err(format!(
                "tutorial checkpoints for machine_id {machine_id:?} exceed {MAX_TUTORIAL_CHECKPOINTS_PER_ACCOUNT} entries"
            ));
        }
    }
    Ok(())
}

fn serialize_tutorial_progress(
    progress: &HashMap<String, TutorialProgress>,
) -> Result<String, String> {
    validate_tutorial_progress(progress)?;
    let mut accounts = progress.iter().collect::<Vec<_>>();
    accounts.sort_by(|left, right| left.0.cmp(right.0));
    let accounts = accounts
        .into_iter()
        .map(|(machine_id, tutorial)| {
            let checkpoints = tutorial
                .checkpoints
                .iter()
                .map(|(group_id, step)| {
                    JsonValue::Array(vec![
                        JsonValue::Number(group_id.to_string()),
                        JsonValue::Number(step.to_string()),
                    ])
                })
                .collect();
            JsonValue::Array(vec![
                JsonValue::String(machine_id.clone()),
                JsonValue::Number(tutorial.stage.to_string()),
                JsonValue::Bool(tutorial.is_clear),
                JsonValue::Number(tutorial.cleared_stage.to_string()),
                JsonValue::Array(checkpoints),
                tutorial_stage_set_json(tutorial.rewards.completed_stages()),
                tutorial_stage_set_json(tutorial.rewards.granted_stages()),
                JsonValue::Bool(tutorial.rewards.onboarding_checkpoint_seen()),
                JsonValue::Bool(tutorial.rewards.onboarding_granted()),
            ])
        })
        .collect();
    let document = JsonValue::Array(vec![
        JsonValue::Number(TUTORIAL_PROGRESS_FORMAT_VERSION.to_string()),
        JsonValue::Array(accounts),
    ]);
    Ok(format!("{document}\n"))
}

fn tutorial_stage_set_json(stages: &BTreeSet<u8>) -> JsonValue {
    JsonValue::Array(
        stages
            .iter()
            .map(|stage| JsonValue::Number(stage.to_string()))
            .collect(),
    )
}

fn save_tutorial_progress(
    path: &Path,
    progress: &HashMap<String, TutorialProgress>,
) -> Result<(), String> {
    let contents = serialize_tutorial_progress(progress)?;
    save_durable_file(
        path,
        &contents,
        MAX_TUTORIAL_PROGRESS_FILE_BYTES,
        "tutorial progress",
    )
}

pub(crate) fn save_durable_file(
    path: &Path,
    contents: &str,
    max_file_bytes: u64,
    description: &str,
) -> Result<(), String> {
    if contents.len() as u64 > max_file_bytes {
        return Err(format!(
            "{description} file {} would exceed {max_file_bytes} bytes",
            path.display()
        ));
    }
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|error| {
        format!(
            "cannot create {description} directory {}: {error}",
            parent.display()
        )
    })?;
    let file_name = path
        .file_name()
        .ok_or_else(|| format!("{description} path {} has no file name", path.display()))?;

    let mut temporary = None;
    for _ in 0..128 {
        let id = DURABLE_TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let mut temporary_name = OsString::from(".");
        temporary_name.push(file_name);
        temporary_name.push(format!(".{}.{}.tmp", std::process::id(), id));
        let temporary_path = parent.join(temporary_name);
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary_path)
        {
            Ok(file) => {
                temporary = Some((temporary_path, file));
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(format!(
                    "cannot create temporary {description} file {}: {error}",
                    temporary_path.display()
                ));
            }
        }
    }
    let Some((temporary_path, mut file)) = temporary else {
        return Err(format!(
            "cannot allocate a temporary {description} file next to {}",
            path.display()
        ));
    };

    let result = (|| {
        file.write_all(contents.as_bytes()).map_err(|error| {
            format!(
                "cannot write temporary {description} file {}: {error}",
                temporary_path.display()
            )
        })?;
        file.flush().map_err(|error| {
            format!(
                "cannot flush temporary {description} file {}: {error}",
                temporary_path.display()
            )
        })?;
        file.sync_all().map_err(|error| {
            format!(
                "cannot sync temporary {description} file {}: {error}",
                temporary_path.display()
            )
        })?;
        drop(file);
        replace_durable_file(&temporary_path, path, description)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary_path);
    }
    result
}

#[cfg(not(windows))]
fn replace_durable_file(
    temporary: &Path,
    destination: &Path,
    description: &str,
) -> Result<(), String> {
    fs::rename(temporary, destination).map_err(|error| {
        format!(
            "cannot replace {description} file {} with {}: {error}",
            destination.display(),
            temporary.display()
        )
    })
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    #[link_name = "MoveFileExW"]
    fn move_file_ex_w(existing: *const u16, replacement: *const u16, flags: u32) -> i32;
}

#[cfg(windows)]
fn replace_durable_file(
    temporary: &Path,
    destination: &Path,
    description: &str,
) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;

    fn wide_path(path: &Path) -> Result<Vec<u16>, String> {
        let mut encoded = path.as_os_str().encode_wide().collect::<Vec<_>>();
        if encoded.contains(&0) {
            return Err(format!("path {} contains a null character", path.display()));
        }
        encoded.push(0);
        Ok(encoded)
    }

    const MOVEFILE_REPLACE_EXISTING: u32 = 0x1;
    const MOVEFILE_WRITE_THROUGH: u32 = 0x8;
    let temporary_wide = wide_path(temporary)?;
    let destination_wide = wide_path(destination)?;
    let result = unsafe {
        move_file_ex_w(
            temporary_wide.as_ptr(),
            destination_wide.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if result == 0 {
        return Err(format!(
            "cannot replace {description} file {} with {}: {}",
            destination.display(),
            temporary.display(),
            std::io::Error::last_os_error()
        ));
    }
    Ok(())
}

impl GameWaitRoom {
    fn players(&self) -> impl Iterator<Item = &RoomPlayer> {
        self.team1
            .iter()
            .chain(self.team2.iter())
            .chain(self.spectators.iter())
    }

    fn human_count(&self) -> usize {
        self.players().filter(|player| !player.is_bot).count()
    }

    fn total_player_count(&self) -> usize {
        self.team1.len() + self.team2.len() + self.spectators.len()
    }

    fn team(&self, team_slot_type: i64) -> Option<&Vec<RoomPlayer>> {
        match team_slot_type {
            0 => Some(&self.team1),
            1 => Some(&self.team2),
            _ => None,
        }
    }

    fn team_mut(&mut self, team_slot_type: i64) -> Option<&mut Vec<RoomPlayer>> {
        match team_slot_type {
            0 => Some(&mut self.team1),
            1 => Some(&mut self.team2),
            _ => None,
        }
    }

    fn standalone_config_valid(&self) -> bool {
        self.map_name == CUSTOM_STANDALONE_MAP
            && self.human_count() == 1
            && self.total_player_count() <= self.max_player as usize
            && self.spectators.is_empty()
            && standalone_team_valid(&self.team1, 0)
            && standalone_team_valid(&self.team2, 1)
    }

    fn is_empty(&self) -> bool {
        self.team1.is_empty() && self.team2.is_empty() && self.spectators.is_empty()
    }

    fn remove_player(&mut self, connection_id: &str) -> bool {
        let was_host = self
            .players()
            .find(|player| player.connection_id == connection_id)
            .is_some_and(|player| player.is_host);
        self.team1
            .retain(|player| player.connection_id != connection_id);
        self.team2
            .retain(|player| player.connection_id != connection_id);
        self.spectators
            .retain(|player| player.connection_id != connection_id);
        was_host
    }

    fn promote_host(&mut self) {
        if let Some(player) = self
            .team1
            .first_mut()
            .or_else(|| self.team2.first_mut())
            .or_else(|| self.spectators.first_mut())
        {
            player.is_host = true;
        }
    }

    fn host(&self) -> Option<&RoomPlayer> {
        self.players().find(|player| player.is_host)
    }

    fn to_json(&self) -> JsonValue {
        let host = self
            .host()
            .map(RoomPlayer::to_json)
            .unwrap_or_else(|| JsonValue::Object(BTreeMap::new()));
        object([
            ("Region", string(&self.region)),
            ("GameWaitRoomNumber", number(self.number)),
            ("GameWaitRoomID", string(&self.id)),
            ("RoomName", string(&self.name)),
            ("RoomPassword", string(&self.password)),
            ("CreationDate", string(&self.creation_date)),
            ("MaxPlayer", number(self.max_player)),
            ("GamePickType", number(self.game_pick_type)),
            ("TimeLimitType", number(self.time_limit_type)),
            ("SpectatorsAllow", JsonValue::Bool(self.spectators_allow)),
            ("SpectatorsMaxNum", number(self.spectators_max_num)),
            ("MapName", string(&self.map_name)),
            ("ServerVersion", string(&self.server_version)),
            ("GameRoomState", number(self.game_room_state)),
            ("HostUser", host),
            (
                "Team1List",
                JsonValue::Array(self.team1.iter().map(RoomPlayer::to_json).collect()),
            ),
            (
                "Team2List",
                JsonValue::Array(self.team2.iter().map(RoomPlayer::to_json).collect()),
            ),
            (
                "Spectators",
                JsonValue::Array(self.spectators.iter().map(RoomPlayer::to_json).collect()),
            ),
        ])
    }

    fn list_json(&self) -> JsonValue {
        let player_count = self.team1.len() + self.team2.len();
        let host_nickname = self.host().map(|host| host.nickname.as_str()).unwrap_or("");
        let host_idp = self.host().map(|host| host.idp.as_str()).unwrap_or("");
        let host_idp_id = self.host().map(|host| host.idp_id.as_str()).unwrap_or("");
        let host_idp_nickname = self
            .host()
            .map(|host| host.idp_nickname.as_str())
            .unwrap_or("");
        object([
            ("GameWaitRoomNumber", number(self.number)),
            ("GameWaitRoomID", string(&self.id)),
            ("RoomName", string(&self.name)),
            ("RoomPassword", string(&self.password)),
            ("MapName", string(&self.map_name)),
            ("MaxPlayer", number(self.max_player)),
            ("PlayerCount", number(player_count)),
            ("PickType", number(self.game_pick_type)),
            ("SpectatorsCount", number(self.spectators.len())),
            ("SpectatorsMaxNum", number(self.spectators_max_num)),
            ("HostUserNickname", string(host_nickname)),
            ("HostUserIdp", string(host_idp)),
            ("HostUserIdpId", string(host_idp_id)),
            ("HostUserIdpNickname", string(host_idp_nickname)),
        ])
    }
}

impl RoomPlayer {
    fn new(connection_id: &str, identity: &Identity, is_host: bool, slot_index: i8) -> Self {
        Self {
            connection_id: connection_id.to_string(),
            slot_index,
            user_login_id: identity.machine_id.clone(),
            nickname: identity.nickname.clone(),
            profile_img: String::new(),
            is_host,
            team_slot_type: 0,
            level: 1,
            is_ready: false,
            is_playing: false,
            is_bot: false,
            bot_hero_id: 0,
            bot_position: 0,
            idp: "overprime".to_string(),
            idp_id: identity.machine_id.clone(),
            idp_nickname: identity.nickname.clone(),
        }
    }

    fn new_bot(team_slot_type: i8, slot_index: i8, hero_id: i32, position: i32) -> Self {
        Self {
            connection_id: String::new(),
            slot_index,
            user_login_id: String::new(),
            nickname: String::new(),
            profile_img: String::new(),
            is_host: false,
            team_slot_type,
            level: 0,
            is_ready: false,
            is_playing: false,
            is_bot: true,
            bot_hero_id: hero_id,
            bot_position: position,
            idp: String::new(),
            idp_id: String::new(),
            idp_nickname: String::new(),
        }
    }

    fn to_json(&self) -> JsonValue {
        object([
            ("SlotIndex", number(self.slot_index)),
            ("UserLoginID", string(&self.user_login_id)),
            ("Nickname", string(&self.nickname)),
            ("ProfileImg", string(&self.profile_img)),
            ("IsHost", JsonValue::Bool(self.is_host)),
            ("TeamSlotType", number(self.team_slot_type)),
            ("Level", number(self.level)),
            ("IsReady", JsonValue::Bool(self.is_ready)),
            ("IsPlaying", JsonValue::Bool(self.is_playing)),
            ("IsBot", JsonValue::Bool(self.is_bot)),
            ("BotHeroId", number(self.bot_hero_id)),
            ("BotPosition", number(self.bot_position)),
            ("Idp", string(&self.idp)),
            ("IdpId", string(&self.idp_id)),
            ("IdpNickname", string(&self.idp_nickname)),
        ])
    }
}

fn validated_bot_hero(hero_id: i64) -> Option<i32> {
    let hero_id = i32::try_from(hero_id).ok()?;
    unlocked_catalog::hero(hero_id).map(|_| hero_id)
}

fn valid_bot_position(position: i64) -> bool {
    (0..=5).contains(&position)
}

fn valid_team_slot(team_slot_type: i64, slot_index: i64) -> bool {
    matches!(team_slot_type, 0 | 1) && (0..CUSTOM_TEAM_SLOT_COUNT).contains(&slot_index)
}

fn standalone_team_valid(players: &[RoomPlayer], team_slot_type: i64) -> bool {
    let mut slots = BTreeSet::new();
    players.len() <= CUSTOM_TEAM_SLOT_COUNT as usize
        && players.iter().all(|player| {
            (0..CUSTOM_TEAM_SLOT_COUNT).contains(&i64::from(player.slot_index))
                && slots.insert(player.slot_index)
                && (!player.is_bot
                    || (i64::from(player.team_slot_type) == team_slot_type
                        && validated_bot_hero(i64::from(player.bot_hero_id)).is_some()
                        && valid_bot_position(i64::from(player.bot_position))))
        })
}

fn standalone_bot_outcome(protocol: &str, pid: i64, room: &GameWaitRoom) -> RoomOutcome {
    let response = object([
        ("Protocol", string(protocol)),
        ("ack", number(pid)),
        ("result", number(0)),
    ])
    .to_string();
    let update = object([("gameWaitRoom", room.to_json())]).to_string();
    RoomOutcome::new(vec![response, update])
}

fn room_response(protocol: &str, pid: i64, room: &GameWaitRoom) -> String {
    object([
        ("Protocol", string(protocol)),
        ("ack", number(pid)),
        ("result", number(0)),
        ("gameWaitRoom", room.to_json()),
    ])
    .to_string()
}

fn error_outcome(protocol: &str, pid: i64) -> RoomOutcome {
    let response = object([
        ("Protocol", string(protocol)),
        ("ack", number(pid)),
        ("result", number(1)),
    ])
    .to_string();
    RoomOutcome::new(vec![response])
}

fn string_field(request: &JsonValue, key: &str) -> Result<String, String> {
    request
        .get(key)
        .and_then(JsonValue::as_str)
        .map(str::to_string)
        .ok_or_else(|| format!("room request has no string {key}"))
}

fn number_field<T>(request: &JsonValue, key: &str) -> Result<T, String>
where
    T: TryFrom<i64>,
{
    let value = request
        .get(key)
        .and_then(JsonValue::as_i64)
        .ok_or_else(|| format!("room request has no numeric {key}"))?;
    T::try_from(value).map_err(|_| format!("room request {key} is out of range"))
}

fn bool_field(request: &JsonValue, key: &str) -> Result<bool, String> {
    request
        .get(key)
        .and_then(JsonValue::as_bool)
        .ok_or_else(|| format!("room request has no boolean {key}"))
}

fn object<const N: usize>(fields: [(&str, JsonValue); N]) -> JsonValue {
    JsonValue::Object(
        fields
            .into_iter()
            .map(|(key, value)| (key.to_string(), value))
            .collect(),
    )
}

fn string(value: &str) -> JsonValue {
    JsonValue::String(value.to_string())
}

fn number(value: impl ToString) -> JsonValue {
    JsonValue::Number(value.to_string())
}
