use crate::accounts::{
    AccountAcquisition, AccountLeaseId, AccountOwner, ActiveAccountRegistry, InstallGuid,
};
use crate::bot_replication::{
    BOT_LEVEL_NET_GUID, BotClassNetGuids, BotMappingState, BotPlayerStateSnapshot,
    BotReplicationContext, BotReplicationPlan, BotReplicationRuntime, DEFAULT_BOT_MAX_PACKET_BYTES,
    ExplicitBotConfig, MOBA_AI_CONTROLLER_CLASS_NET_GUID, MOBA_AI_CONTROLLER_PACKAGE_NET_GUID,
    OP_PLAYER_STATE_CLASS_NET_GUID, OP_PLAYER_STATE_PACKAGE_NET_GUID,
    build_bot_replication_snapshot,
};
use crate::game_inventory::InventoryResponse;
use crate::game_inventory_runtime::{
    INVENTORY_MANAGER_WIRE_NAME, InventoryRpcHandler, encode_inventory_response_content,
    is_inventory_gameplay_rpc,
};
use crate::gameplay_responses::{SkillGameplayResponse, TargetStatInfoResponse};
use crate::gameplay_rpc::{
    AUTO_LEARN_SKILL_HANDLE, BUY_ITEM_HANDLE, COMBINE_ITEM_HANDLE, LEARN_SKILL_HANDLE,
    PcGameplayRpc, REQUEST_SWAP_ITEM_HANDLE, SELL_ITEM_HANDLE, SHOP_ITEM_UNDO_HANDLE,
    SkillGameplayRpc, TRY_GET_TARGET_STAT_INFOS_HANDLE,
};
use crate::hero_skin_runtime::{
    hero_skin_pawn_plan_config, hero_skin_runtime, hero_skin_runtime_by_local_net_guids,
    pawn_plan_for_hero_skin,
};
use crate::karma_catalog::{DraftPosition, EMPTY_KARMA_SLOTS, apply_local_karma_selection};
use crate::match_directives::MatchDirective;
use crate::movement_dispatch::{MovementDispatchError, MovementDispatcher, ServerMovePackedEvent};
use crate::movement_replication::TwinblastMovementReplication;
use crate::movement_rpc::{ClientMoveResponsePacked, DecodeError as MovementRpcDecodeError};
use crate::movement_runtime::{MovementRuntimeOutcome, SavedMoveTimestampStore};
use crate::pawn::{OnPossessToBattleStepConfig, PawnPlanStepKind, PawnSpawnPlan};
use crate::reliable::ReliableChannelReceiver;
use crate::replicated_movement::{QuantizedMovement, ReplicatedMovement, ReplicatedMovementCodec};
use crate::round_handler::{GAME_STATE_ACTOR_CHANNEL_INDEX, round_handler_component_export};
use crate::round_match::{RoundMatch, RoundMatchOutput};
use crate::round_replication::RoundReplication;
use crate::session_movement::{
    SessionClockBackend, SessionControllerBackend, SessionMovementBackend, SessionMovementConfig,
    SessionOwnership, SessionPositionBackend, SessionPredictionInit, SessionRuntime,
    SessionSimulationBackend,
};
use crate::unreal::{
    ActorContentObject, CLIENT_HELLO_HANDLE, CLIENT_SYNC_ID_HANDLE, ClientHelloParams,
    ClientSyncIdParams, DecodedBunch, DynamicActorSpawnTransform, HadServerRevisionCheckParams,
    Hello, IdentityPacket, JOIN_BATTLE_HANDLE, JoinBattleParams, Login, NetObjectReference,
    NetText, NetworkName, OP_PLAYER_CONTROLLER_ACTOR_CHANNEL_INDEX,
    OP_PLAYER_CONTROLLER_SERIALIZE_INT_MAX, PLAYER_STATE_ACTOR_CHANNEL_INDEX,
    POSSESS_TO_MY_CHARACTER_INTERNAL_HANDLE, PacketHeader, PlayerInfoForRejoinedUser,
    PlayerStateReplicationFields, SELECT_HERO_HANDLE, SELECT_HERO_SKIN_HANDLE,
    SELECT_PLAYER_SPELL_HANDLE, SERVER_ACKNOWLEDGE_POSSESSION_HANDLE, SelectPlayerSpellParams,
    SelectedHeroParams, SelectedHeroSkinParams, ServerAcknowledgePossessionParams, Welcome,
    concatenate_bitstreams, decode_actor_content_block, decode_bounded_int, decode_checker_control,
    decode_client_hello_params, decode_client_sync_id_params, decode_hello, decode_identity_packet,
    decode_join, decode_join_battle_params, decode_login, decode_netspeed,
    decode_oodle_identity_packet, decode_possess_to_my_character_internal_params,
    decode_replication_command, decode_select_player_spell_params,
    decode_server_acknowledge_possession_params, decode_set_selected_hero_params,
    decode_set_selected_hero_skin_params, encode_actor_owner_link_bunch, encode_challenge,
    encode_checker_control, encode_connected_identity_packet,
    encode_controller_player_state_link_bunch, encode_dynamic_actor_open_payload,
    encode_existing_actor_open_payload, encode_failure, encode_first_identity_packet,
    encode_had_server_revision_check_bunch, encode_mapped_dynamic_actor_open_payload,
    encode_oodle_uncompressed_packet, encode_player_state_fields_bunch,
    encode_player_state_fields_bunch_on_channel, encode_reliable_control_bunch,
    encode_select_player_spell_bunch, encode_select_player_spell_bunch_on_channel,
    encode_send_selected_spell_info_bunch, encode_send_selected_spell_info_bunch_on_channel,
    encode_set_selected_hero_bunch, encode_set_selected_hero_bunch_on_channel,
    encode_set_selected_hero_skin_bunch, encode_set_selected_hero_skin_bunch_on_channel,
    encode_unmapped_reliable_actor_bunch_on_channel,
    encode_unmapped_reliable_actor_close_bunch_on_channel,
    encode_unmapped_reliable_actor_open_bunch_on_channel,
    encode_unmapped_reliable_actor_open_bunch_on_channel_with_exports,
    encode_unmapped_reliable_control_bunch, encode_unreliable_actor_bunch_on_channel,
    encode_welcome, url_option,
};

use std::collections::{HashMap, VecDeque};

const CHECKER_HELLO_TOKEN: &str = "OPConnectionCheckerSendingHello.";
const KEEPALIVE_INTERVAL_SECONDS: f64 = 1.0;
const SESSION_IDLE_TIMEOUT_SECONDS: f64 = 30.0;
const MAX_INITIAL_DATAGRAM_BYTES: usize = 1024;
const MAX_ACK_HISTORY_ENTRIES: usize = 8;
const MAX_CLIENT_RPC_CONTENT_BLOCKS: usize = 64;
const FIRST_REMOTE_ACTOR_CHANNEL: u32 = 6;
const INITIAL_BOT_MAPPINGS: BotMappingState = BotMappingState {
    moba_class: false,
    player_state_class: true,
};
pub const ROUND_HANDLER_COMPONENT_NET_GUID: u32 = 10;
const REMOTE_ACTOR_RETRANSMIT_INTERVAL_SECONDS: f64 = 0.2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckerStage {
    None,
    ReceivedHelloSent,
    StartGameSent,
}

#[derive(Clone)]
struct PacketAckTracker {
    ack_sequence: u16,
    last_written_ack: u16,
    history: [u32; 8],
    pending_late_sequences: Vec<u16>,
}

impl PacketAckTracker {
    fn new(initial_packet_sequence: u16) -> Self {
        let initial_ack = initial_packet_sequence.wrapping_sub(1) & 0x3fff;
        Self {
            ack_sequence: initial_ack,
            last_written_ack: initial_ack,
            history: [0; 8],
            pending_late_sequences: Vec::new(),
        }
    }

    fn is_newer(&self, sequence: u16) -> bool {
        sequence != self.ack_sequence && sequence.wrapping_sub(self.ack_sequence) & 0x3fff < 0x2000
    }

    fn is_tracked_late(&self, sequence: u16) -> bool {
        let distance = self.ack_sequence.wrapping_sub(sequence) & 0x3fff;
        (1..=255).contains(&distance)
    }

    fn has_received(&self, sequence: u16) -> bool {
        let distance = self.ack_sequence.wrapping_sub(sequence) & 0x3fff;
        if distance == 0 {
            return true;
        }
        if distance > 255 {
            return false;
        }
        self.history[(distance / 32) as usize] & (1 << (distance % 32)) != 0
    }

    fn accept(&mut self, sequence: u16, received: bool) {
        if !self.is_newer(sequence) {
            if received && self.is_tracked_late(sequence) && !self.has_received(sequence) {
                let distance = self.ack_sequence.wrapping_sub(sequence) & 0x3fff;
                self.history[(distance / 32) as usize] |= 1 << (distance % 32);
                self.pending_late_sequences.push(sequence);
            }
            return;
        }
        while sequence != self.ack_sequence
            && sequence.wrapping_sub(self.ack_sequence) & 0x3fff < 0x2000
        {
            self.ack_sequence = (self.ack_sequence + 1) & 0x3fff;
            let mut carry = u32::from(received && self.ack_sequence == sequence);
            for entry in &mut self.history {
                let next_carry = *entry >> 31;
                *entry = entry.wrapping_shl(1) | carry;
                carry = next_carry;
            }
        }
    }

    fn outgoing_history(&mut self) -> Vec<u32> {
        let difference = self.ack_sequence.wrapping_sub(self.last_written_ack) & 0x3fff;
        let mut count = if difference < 0x2000 {
            ((difference + 31) >> 5).max(1).min(8) as usize
        } else {
            8
        };
        for sequence in self.pending_late_sequences.drain(..) {
            let distance = self.ack_sequence.wrapping_sub(sequence) & 0x3fff;
            if (1..=255).contains(&distance) {
                count = count.max((distance / 32) as usize + 1);
            }
        }
        self.last_written_ack = self.ack_sequence;
        self.history[..count].to_vec()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerNetGuids {
    pub controller: u32,
    pub player_state: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlayerIdentity {
    pub login: Login,
    pub client_login_id: String,
    pub player_id: Option<u32>,
    pub net_guids: Option<PlayerNetGuids>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeroSelection {
    pub hero: SelectedHeroParams,
    pub skin: SelectedHeroSkinParams,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PawnSnapshot {
    pub hero_id: u32,
    pub actor_net_guid: u32,
    pub skill_component_net_guid: Option<u32>,
    pub inventory_manager_net_guid: Option<u32>,
    pub class_net_guid: u32,
    pub package_net_guid: u32,
    pub transform: DynamicActorSpawnTransform,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RemotePlayer {
    pub identity: PlayerIdentity,
    pub selection: Option<HeroSelection>,
    pub karma_slots: [u32; 2],
    pub pawn: Option<PawnSnapshot>,
}

#[derive(Clone, Debug)]
struct RemoteActor {
    player: RemotePlayer,
    controller_channel: u32,
    player_state_channel: u32,
    pawn_channel: Option<u32>,
    next_player_state_reliable_sequence: u32,
    karma_slots: [u32; 2],
    active: bool,
}

#[derive(Clone, Debug)]
struct RemoteBot {
    snapshot: BotPlayerStateSnapshot,
    plan: BotReplicationPlan,
}

struct LocalPawn {
    hero_id: u32,
    plan: PawnSpawnPlan,
    acknowledged: bool,
    movement_dispatcher: MovementDispatcher,
    next_pawn_reliable_sequence: u32,
}

#[derive(Clone)]
struct UnackedRemoteDatagram {
    bunches: Vec<(Vec<u8>, usize)>,
    packet_sequences: Vec<u16>,
    last_sent_seconds: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ClientRpcEvent {
    ClientHello(ClientHelloParams),
    ClientSyncId(ClientSyncIdParams),
    JoinBattle(JoinBattleParams),
    SelectHero(SelectedHeroParams),
    SelectHeroSkin(SelectedHeroSkinParams),
    SelectPlayerSpell(SelectPlayerSpellParams),
    PossessToMyCharacterInternal,
    ServerAcknowledgePossession(ServerAcknowledgePossessionParams),
    PcGameplay(PcGameplayRpc),
}

impl ClientRpcEvent {
    pub fn handle(&self) -> u32 {
        match self {
            Self::ClientHello(_) => CLIENT_HELLO_HANDLE,
            Self::ClientSyncId(_) => CLIENT_SYNC_ID_HANDLE,
            Self::JoinBattle(_) => JOIN_BATTLE_HANDLE,
            Self::SelectHero(_) => SELECT_HERO_HANDLE,
            Self::SelectHeroSkin(_) => SELECT_HERO_SKIN_HANDLE,
            Self::SelectPlayerSpell(_) => SELECT_PLAYER_SPELL_HANDLE,
            Self::PossessToMyCharacterInternal => POSSESS_TO_MY_CHARACTER_INTERNAL_HANDLE,
            Self::ServerAcknowledgePossession(_) => SERVER_ACKNOWLEDGE_POSSESSION_HANDLE,
            Self::PcGameplay(rpc) => rpc.handle(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SkillGameplayEvent {
    pub component_net_guid: u32,
    pub rpc: SkillGameplayRpc,
}

pub struct PlayerIdAllocator {
    next: u32,
    next_actor_net_guid: u32,
    first_pawn_net_guid_allocated: bool,
}

impl PlayerIdAllocator {
    pub fn new() -> Self {
        Self {
            next: 0x100,
            next_actor_net_guid: 22,
            first_pawn_net_guid_allocated: false,
        }
    }

    fn net_guids_for(&self, player_id: u32) -> Result<PlayerNetGuids, String> {
        if player_id == 0x100 {
            return Ok(PlayerNetGuids {
                controller: 4,
                player_state: 6,
            });
        }
        let controller = self.next_actor_net_guid;
        let player_state = controller
            .checked_add(2)
            .ok_or_else(|| "player NetGUID space is exhausted".to_string())?;
        Ok(PlayerNetGuids {
            controller,
            player_state,
        })
    }

    pub fn allocate_pawn_net_guid(&mut self) -> Result<u32, String> {
        if !self.first_pawn_net_guid_allocated {
            self.first_pawn_net_guid_allocated = true;
            return Ok(8);
        }
        let net_guid = self.next_actor_net_guid;
        self.next_actor_net_guid = net_guid
            .checked_add(2)
            .ok_or_else(|| "dynamic actor NetGUID space is exhausted".to_string())?;
        Ok(net_guid)
    }

    pub fn allocate_component_net_guid(&mut self) -> Result<u32, String> {
        let net_guid = self.next_actor_net_guid;
        self.next_actor_net_guid = net_guid
            .checked_add(2)
            .ok_or_else(|| "dynamic component NetGUID space is exhausted".to_string())?;
        Ok(net_guid)
    }

    pub fn allocate_bot_net_guids(&mut self) -> Result<PlayerNetGuids, String> {
        let net_guids = self.net_guids_for(0)?;
        self.next_actor_net_guid = net_guids
            .player_state
            .checked_add(2)
            .ok_or_else(|| "bot NetGUID space is exhausted".to_string())?;
        Ok(net_guids)
    }

    pub fn allocate(&mut self) -> Result<(u32, PlayerNetGuids), String> {
        let player_id = self.next;
        let net_guids = self.net_guids_for(player_id)?;
        let next_player_id = self
            .next
            .checked_add(1)
            .ok_or_else(|| "PlayerId space is exhausted".to_string())?;
        if player_id != 0x100 {
            self.next_actor_net_guid = net_guids
                .player_state
                .checked_add(2)
                .ok_or_else(|| "player NetGUID space is exhausted".to_string())?;
        }
        self.next = next_player_id;
        Ok((player_id, net_guids))
    }
}

impl Default for PlayerIdAllocator {
    fn default() -> Self {
        Self::new()
    }
}

struct HadServerRevisionCheckState {
    client_hello_packet_sequence: u16,
    client_hello_reliable_sequence: u32,
    bunch: Option<(Vec<u8>, usize)>,
    reply: Option<Vec<u8>>,
    reply_packet_sequence: Option<u16>,
}

impl HadServerRevisionCheckState {
    fn new(client_hello_packet_sequence: u16, client_hello_reliable_sequence: u32) -> Self {
        Self {
            client_hello_packet_sequence,
            client_hello_reliable_sequence,
            bunch: None,
            reply: None,
            reply_packet_sequence: None,
        }
    }
}

struct LoginFailureState {
    reason: String,
    reply: Vec<u8>,
    reliable_sequence: u32,
}

pub struct GameConnection {
    cookie: [u8; 20],
    out_sequence: u16,
    control_reliable_sequence: u32,
    incoming: PacketAckTracker,
    map_name: Option<String>,
    control_name: Option<NetworkName>,
    checker_stage: CheckerStage,
    checker_hello_reply: Option<Vec<u8>>,
    checker_hello_sequence: Option<u32>,
    checker_start_reply: Option<Vec<u8>>,
    checker_start_sequence: Option<u32>,
    checker_pid: Option<String>,
    challenge_reply: Option<Vec<u8>>,
    hello_request_sequence: Option<u32>,
    challenge_value: Option<String>,
    challenge_sequence: Option<u32>,
    welcome_reply: Option<Vec<u8>>,
    welcome_value: Option<Welcome>,
    welcome_sequence: Option<u32>,
    install_id: Option<InstallGuid>,
    match_directive: Option<MatchDirective>,
    round_replication: Option<RoundReplication>,
    active_lease: Option<AccountLeaseId>,
    login_failure: Option<LoginFailureState>,
    post_welcome_reply: Option<Vec<u8>>,
    post_welcome_request_sequence: Option<u16>,
    last_outgoing_seconds: Option<f64>,
    initial_actor_bunches: Option<Vec<(Vec<u8>, usize)>>,
    pending_initial_actor_bunches: VecDeque<(Vec<u8>, usize)>,
    local_pawn: Option<LocalPawn>,
    remote_actors: Vec<RemoteActor>,
    remote_bots: Vec<RemoteBot>,
    bot_mappings: BotMappingState,
    next_actor_channel: u32,
    pending_remote_actor_bunches: VecDeque<(Vec<u8>, usize)>,
    pending_remote_close_bunches: VecDeque<(Vec<u8>, usize)>,
    pending_unreliable_actor_bunches: VecDeque<(Vec<u8>, usize)>,
    unacked_remote_datagrams: VecDeque<UnackedRemoteDatagram>,
    last_remote_datagram_sequence: Option<u16>,
    actor_receivers: HashMap<u32, ReliableChannelReceiver>,
    actor_reliable_seed: u32,
    ready_actor_bunches: Vec<DecodedBunch>,
    client_hello: Option<ClientHelloParams>,
    had_server_revision_check: Option<HadServerRevisionCheckState>,
    client_sync_id: Option<ClientSyncIdParams>,
    join_battle: Option<JoinBattleParams>,
    select_hero: Option<SelectedHeroParams>,
    select_hero_skin: Option<SelectedHeroSkinParams>,
    karma_slots: [u32; 2],
    possess_to_my_character_requested: bool,
    server_acknowledge_possession: Option<ServerAcknowledgePossessionParams>,
    client_rpc_events: VecDeque<ClientRpcEvent>,
    client_move_events: VecDeque<ServerMovePackedEvent>,
    skill_gameplay_events: VecDeque<SkillGameplayEvent>,
    inventory_rpc_handler: Option<Box<dyn InventoryRpcHandler>>,
    movement_session: Option<SessionRuntime>,
    movement_saved_moves: SavedMoveTimestampStore,
    identity: Option<PlayerIdentity>,
    hero_selection: Option<HeroSelection>,
    effective_selection: Option<HeroSelection>,
    next_player_state_reliable_sequence: Option<u32>,
    next_player_controller_reliable_sequence: Option<u32>,
    netspeed: Option<u32>,
    last_incoming_seconds: f64,
    joined: bool,
    disconnect_requested: bool,
}

impl GameConnection {
    pub fn new(cookie: [u8; 20], map_name: Option<String>) -> Self {
        let out_sequence = initial_out_sequence(&cookie);
        Self {
            cookie,
            out_sequence,
            control_reliable_sequence: (u32::from(out_sequence) + 1) & 0x3ff,
            incoming: PacketAckTracker::new(0),
            map_name,
            control_name: None,
            checker_stage: CheckerStage::None,
            checker_hello_reply: None,
            checker_hello_sequence: None,
            checker_start_reply: None,
            checker_start_sequence: None,
            checker_pid: None,
            challenge_reply: None,
            hello_request_sequence: None,
            challenge_value: None,
            challenge_sequence: None,
            welcome_reply: None,
            welcome_value: None,
            welcome_sequence: None,
            install_id: None,
            match_directive: None,
            round_replication: None,
            active_lease: None,
            login_failure: None,
            post_welcome_reply: None,
            post_welcome_request_sequence: None,
            last_outgoing_seconds: None,
            initial_actor_bunches: None,
            pending_initial_actor_bunches: VecDeque::new(),
            local_pawn: None,
            remote_actors: Vec::new(),
            remote_bots: Vec::new(),
            bot_mappings: INITIAL_BOT_MAPPINGS,
            next_actor_channel: FIRST_REMOTE_ACTOR_CHANNEL,
            pending_remote_actor_bunches: VecDeque::new(),
            pending_remote_close_bunches: VecDeque::new(),
            pending_unreliable_actor_bunches: VecDeque::new(),
            unacked_remote_datagrams: VecDeque::new(),
            last_remote_datagram_sequence: None,
            actor_receivers: HashMap::new(),
            actor_reliable_seed: 0,
            ready_actor_bunches: Vec::new(),
            client_hello: None,
            had_server_revision_check: None,
            client_sync_id: None,
            join_battle: None,
            select_hero: None,
            select_hero_skin: None,
            karma_slots: EMPTY_KARMA_SLOTS,
            possess_to_my_character_requested: false,
            server_acknowledge_possession: None,
            client_rpc_events: VecDeque::new(),
            client_move_events: VecDeque::new(),
            skill_gameplay_events: VecDeque::new(),
            inventory_rpc_handler: None,
            movement_session: None,
            movement_saved_moves: SavedMoveTimestampStore::default(),
            identity: None,
            hero_selection: None,
            effective_selection: None,
            next_player_state_reliable_sequence: None,
            next_player_controller_reliable_sequence: None,
            netspeed: None,
            last_incoming_seconds: 0.0,
            joined: false,
            disconnect_requested: false,
        }
    }

    pub fn netspeed(&self) -> Option<u32> {
        self.netspeed
    }

    pub fn session_cookie(&self) -> [u8; 20] {
        self.cookie
    }

    pub fn joined(&self) -> bool {
        self.joined
    }

    pub fn disconnect_requested(&self) -> bool {
        self.disconnect_requested
    }

    pub fn identity(&self) -> Option<&PlayerIdentity> {
        self.identity.as_ref()
    }

    pub fn install_id(&self) -> Option<InstallGuid> {
        self.install_id
    }

    pub fn set_match_directive(&mut self, directive: MatchDirective) -> Result<(), String> {
        if self.joined || self.initial_actor_bunches.is_some() {
            return Err("match directive cannot change after the initial actor plan".into());
        }
        let game_map = self
            .map_name
            .as_deref()
            .ok_or_else(|| "match directive requires --game-map".to_string())?;
        if directive.map() != game_map {
            return Err(format!(
                "match directive map {:?} does not match game_map {game_map:?}",
                directive.map()
            ));
        }
        self.match_directive = Some(directive);
        Ok(())
    }

    pub fn match_directive(&self) -> Option<&MatchDirective> {
        self.match_directive.as_ref()
    }

    pub fn round_replication(&self) -> Option<&RoundReplication> {
        self.round_replication.as_ref()
    }

    pub fn queue_round_outputs(&mut self, outputs: &[RoundMatchOutput]) -> Result<usize, String> {
        let replication = self
            .round_replication
            .as_mut()
            .ok_or_else(|| "RoundHandler replication is not active for this session".to_string())?;
        let bunches = replication.encode_match_outputs(outputs)?;
        let count = bunches.len();
        self.pending_remote_actor_bunches.extend(bunches);
        Ok(count)
    }

    pub fn queue_round_snapshot(&mut self, round: &RoundMatch) -> Result<usize, String> {
        self.queue_round_outputs(&round.snapshot())
    }

    pub fn set_hero_selection(&mut self, selection: HeroSelection) -> Result<(), String> {
        if self.joined || self.initial_actor_bunches.is_some() {
            return Err("hero selection cannot change after the initial actor plan".into());
        }
        self.hero_selection = Some(selection.clone());
        self.effective_selection = Some(selection);
        Ok(())
    }

    pub fn hero_selection(&self) -> Option<&HeroSelection> {
        self.hero_selection.as_ref()
    }

    pub fn joined_player_snapshot(&self) -> Option<RemotePlayer> {
        if !self.joined {
            return None;
        }
        let identity = self.identity.as_ref()?;
        if identity.player_id.is_none() || identity.net_guids.is_none() {
            return None;
        }
        Some(RemotePlayer {
            identity: identity.clone(),
            selection: self.effective_selection.clone(),
            karma_slots: self.karma_slots,
            pawn: self.local_pawn.as_ref().map(|pawn| PawnSnapshot {
                hero_id: pawn.hero_id,
                actor_net_guid: pawn.plan.config.actor_net_guid,
                skill_component_net_guid: pawn.plan.config.skill_component_net_guid,
                inventory_manager_net_guid: pawn.plan.config.inventory_manager_net_guid,
                class_net_guid: pawn.plan.config.class_net_guid,
                package_net_guid: pawn.plan.config.package_net_guid,
                transform: pawn.plan.transform,
            }),
        })
    }

    pub fn snapshot_remote_players(&mut self, players: Vec<RemotePlayer>) -> Result<(), String> {
        for player in players {
            self.queue_remote_player(player)?;
        }
        Ok(())
    }

    pub fn snapshot_explicit_bots(
        &mut self,
        snapshots: &[BotPlayerStateSnapshot],
    ) -> Result<usize, String> {
        let mut configs = Vec::new();
        let mut new_snapshots = Vec::new();
        for snapshot in snapshots {
            if let Some(existing) = self.remote_bots.iter().find(|bot| {
                bot.snapshot.player_id == snapshot.player_id
                    || bot.snapshot.net_guid == snapshot.net_guid
                    || bot.snapshot.owner_net_guid == snapshot.owner_net_guid
            }) {
                if existing.snapshot == *snapshot {
                    continue;
                }
                return Err(format!(
                    "explicit bot {} was already replicated with different state",
                    snapshot.player_id
                ));
            }
            if self
                .identity
                .as_ref()
                .and_then(|identity| identity.player_id)
                == Some(snapshot.player_id)
                || self
                    .remote_actors
                    .iter()
                    .any(|actor| actor.player.identity.player_id == Some(snapshot.player_id))
            {
                return Err(format!(
                    "explicit bot PlayerId {} collides with a human player",
                    snapshot.player_id
                ));
            }
            if self.actor_net_guid_in_use(snapshot.net_guid)
                || self.actor_net_guid_in_use(snapshot.owner_net_guid)
            {
                return Err(format!(
                    "explicit bot {} NetGUIDs collide with a replicated actor",
                    snapshot.player_id
                ));
            }
            let channels = self.allocate_actor_channels(2)?;
            let open_sequence = (u32::from(initial_out_sequence(&self.cookie)) + 1) & 0x3ff;
            configs.push(ExplicitBotConfig {
                player_id: snapshot.player_id,
                team: snapshot.team,
                client_login_id: snapshot.client_login_id.clone(),
                player_bot_name: snapshot.player_bot_name.clone(),
                hero_id: snapshot.hero_id.clone(),
                hero_skin_id: snapshot.hero_skin_id.clone(),
                is_hero_lock_in: snapshot.is_hero_lock_in,
                lane: snapshot.desired_lane_position,
                controller_net_guid: snapshot.owner_net_guid,
                controller_subobject_exports: Vec::new(),
                player_state_net_guid: snapshot.net_guid,
                controller_channel: channels[0],
                player_state_channel: channels[1],
                controller_open_sequence: open_sequence,
                player_state_open_sequence: open_sequence,
            });
            new_snapshots.push(snapshot.clone());
        }
        if configs.is_empty() {
            return Ok(0);
        }

        let occupied_actor_net_guids = self.occupied_actor_net_guids();
        let occupied_channels = self.occupied_actor_channels();
        let occupied_player_ids = self.occupied_player_ids();
        let runtime = BotReplicationRuntime {
            game_state_net_guid: 2,
            level_net_guid: BOT_LEVEL_NET_GUID,
            moba_class: BotClassNetGuids {
                class: MOBA_AI_CONTROLLER_CLASS_NET_GUID,
                package: MOBA_AI_CONTROLLER_PACKAGE_NET_GUID,
            },
            player_state_class: BotClassNetGuids {
                class: OP_PLAYER_STATE_CLASS_NET_GUID,
                package: OP_PLAYER_STATE_PACKAGE_NET_GUID,
            },
            max_packet_bytes: DEFAULT_BOT_MAX_PACKET_BYTES,
        };
        let built = build_bot_replication_snapshot(
            &configs,
            &runtime,
            BotReplicationContext {
                occupied_actor_net_guids: &occupied_actor_net_guids,
                occupied_channels: &occupied_channels,
                occupied_player_ids: &occupied_player_ids,
                mappings: self.bot_mappings,
            },
        )?;
        let mut queued_bunches = Vec::new();
        if self.initial_actor_bunches.is_some() {
            for plan in &built.plans {
                let bunches = plan
                    .steps
                    .iter()
                    .map(|step| (step.bunch.clone(), step.bunch_bit_count))
                    .collect::<Vec<_>>();
                let mut remaining = bunches.as_slice();
                while !remaining.is_empty() {
                    let (_, consumed) = encode_remote_actor_prefix(
                        0,
                        0,
                        &[0; MAX_ACK_HISTORY_ENTRIES],
                        remaining,
                        false,
                    )?;
                    remaining = &remaining[consumed..];
                }
                queued_bunches.extend(bunches);
            }
        }
        self.bot_mappings = built.resulting_mappings;
        for (snapshot, plan) in new_snapshots.into_iter().zip(built.plans) {
            self.remote_bots.push(RemoteBot { snapshot, plan });
        }
        if self.initial_actor_bunches.is_some() {
            self.pending_remote_actor_bunches.extend(queued_bunches);
        }
        Ok(configs.len())
    }

    fn occupied_actor_net_guids(&self) -> Vec<u32> {
        let mut result = vec![2];
        if self.round_replication.is_some() {
            result.push(ROUND_HANDLER_COMPONENT_NET_GUID);
        }
        if let Some(guids) = self
            .identity
            .as_ref()
            .and_then(|identity| identity.net_guids)
        {
            result.extend([guids.controller, guids.player_state]);
        }
        if let Some(pawn) = &self.local_pawn {
            result.push(pawn.plan.config.actor_net_guid);
            result.extend(pawn.plan.config.skill_component_net_guid);
            result.extend(pawn.plan.config.inventory_manager_net_guid);
        }
        for actor in &self.remote_actors {
            if let Some(guids) = actor.player.identity.net_guids {
                result.extend([guids.controller, guids.player_state]);
            }
            if let Some(pawn) = &actor.player.pawn {
                result.push(pawn.actor_net_guid);
                result.extend(pawn.skill_component_net_guid);
                result.extend(pawn.inventory_manager_net_guid);
            }
        }
        for bot in &self.remote_bots {
            result.extend([bot.snapshot.owner_net_guid, bot.snapshot.net_guid]);
        }
        result
    }

    fn occupied_actor_channels(&self) -> Vec<u32> {
        let mut result = vec![1, 2, 3, 4, 5];
        if let Some(pawn) = &self.local_pawn {
            result.push(pawn.plan.config.pawn_channel);
        }
        for actor in &self.remote_actors {
            result.extend([actor.controller_channel, actor.player_state_channel]);
            result.extend(actor.pawn_channel);
        }
        for bot in &self.remote_bots {
            result.extend([
                bot.plan.config.controller_channel,
                bot.plan.config.player_state_channel,
            ]);
        }
        result
    }

    fn occupied_player_ids(&self) -> Vec<u32> {
        let mut result = Vec::new();
        if let Some(player_id) = self
            .identity
            .as_ref()
            .and_then(|identity| identity.player_id)
        {
            result.push(player_id);
        }
        result.extend(
            self.remote_actors
                .iter()
                .filter_map(|actor| actor.player.identity.player_id),
        );
        result.extend(self.remote_bots.iter().map(|bot| bot.snapshot.player_id));
        result
    }

    fn allocate_actor_channels(&mut self, count: u32) -> Result<Vec<u32>, String> {
        let start = self.next_actor_channel;
        let end = start
            .checked_add(count)
            .filter(|end| *end <= 1024)
            .ok_or_else(|| "remote ActorChannel space is exhausted".to_string())?;
        self.next_actor_channel = end;
        Ok((start..end).collect())
    }

    pub fn reserve_pawn_actor_channel(&mut self) -> Result<u32, String> {
        Ok(self.allocate_actor_channels(1)?[0])
    }

    pub fn queue_remote_player(&mut self, player: RemotePlayer) -> Result<bool, String> {
        let player_id = player
            .identity
            .player_id
            .ok_or_else(|| "remote player requires an assigned PlayerId".to_string())?;
        let net_guids = player
            .identity
            .net_guids
            .ok_or_else(|| "remote player requires assigned NetGUIDs".to_string())?;
        if let Some(own) = &self.identity {
            if own.player_id == Some(player_id) || own.net_guids == Some(net_guids) {
                if own.player_id == Some(player_id) && own.net_guids == Some(net_guids) {
                    return Ok(false);
                }
                return Err("remote player identity collides with the local player".into());
            }
        }
        if self.remote_bots.iter().any(|bot| {
            bot.snapshot.player_id == player_id
                || bot.snapshot.owner_net_guid == net_guids.controller
                || bot.snapshot.net_guid == net_guids.player_state
        }) {
            return Err("remote human player collides with an explicit bot".into());
        }
        if let Some(index) = self
            .remote_actors
            .iter()
            .position(|actor| actor.player.identity.player_id == Some(player_id))
        {
            if self.remote_actors[index].player.identity.net_guids != Some(net_guids) {
                return Err("remote PlayerId was already assigned different NetGUIDs".into());
            }
            if !self.remote_actors[index].active {
                return Ok(false);
            }
            let Some(pawn) = player.pawn.clone() else {
                return Ok(false);
            };
            if let Some(existing) = &self.remote_actors[index].player.pawn {
                if existing == &pawn {
                    return Ok(false);
                }
                return Err(
                    "remote player Pawn was already replicated with different state".into(),
                );
            }
            self.validate_pawn_snapshot(&pawn, net_guids)?;
            let pawn_channel = self.reserve_pawn_actor_channel()?;
            let bunches = if self.initial_actor_bunches.is_some() {
                let reliable_sequence = (u32::from(initial_out_sequence(&self.cookie)) + 1) & 0x3ff;
                let bunches = encode_remote_pawn_bunches(
                    &self.remote_actors[index],
                    &pawn,
                    pawn_channel,
                    reliable_sequence,
                )?;
                encode_remote_actor_prefix(0, 0, &[0; MAX_ACK_HISTORY_ENTRIES], &bunches, false)?;
                Some(bunches)
            } else {
                None
            };
            self.remote_actors[index].player.pawn = Some(pawn);
            self.remote_actors[index].pawn_channel = Some(pawn_channel);
            if let Some(bunches) = bunches {
                self.pending_remote_actor_bunches.extend(bunches);
            }
            return Ok(true);
        }

        self.validate_new_remote_net_guids(net_guids)?;
        if let Some(pawn) = &player.pawn {
            self.validate_pawn_snapshot(pawn, net_guids)?;
        }
        let has_pawn = player.pawn.is_some();
        let channels = self.allocate_actor_channels(if has_pawn { 3 } else { 2 })?;
        let controller_channel = channels[0];
        let player_state_channel = channels[1];
        let pawn_channel = has_pawn.then(|| channels[2]);
        let reliable_sequence = (u32::from(initial_out_sequence(&self.cookie)) + 1) & 0x3ff;
        let karma_slots = player.karma_slots;
        let selection_sequences = if player.selection.is_some() { 3 } else { 1 };
        let karma_sequences = u32::from(karma_slots != EMPTY_KARMA_SLOTS);
        let next_player_state_reliable_sequence =
            (reliable_sequence + selection_sequences + karma_sequences) & 0x3ff;
        let remote = RemoteActor {
            player,
            controller_channel,
            player_state_channel,
            pawn_channel,
            next_player_state_reliable_sequence,
            karma_slots,
            active: true,
        };
        if self.initial_actor_bunches.is_some() {
            let bunches = encode_remote_actor_bunches(&remote, reliable_sequence)?;
            if has_pawn {
                encode_remote_actor_prefix(0, 0, &[0; MAX_ACK_HISTORY_ENTRIES], &bunches, false)?;
            }
            self.pending_remote_actor_bunches.extend(bunches);
        }
        self.remote_actors.push(remote);
        Ok(true)
    }

    pub fn queue_remote_player_selection(&mut self, player: &RemotePlayer) -> Result<bool, String> {
        let player_id = player
            .identity
            .player_id
            .ok_or_else(|| "remote selection requires an assigned PlayerId".to_string())?;
        let net_guids = player
            .identity
            .net_guids
            .ok_or_else(|| "remote selection requires assigned NetGUIDs".to_string())?;
        let Some(index) = self.remote_actors.iter().position(|actor| {
            actor.active
                && actor.player.identity.player_id == Some(player_id)
                && actor.player.identity.net_guids == Some(net_guids)
        }) else {
            return Ok(false);
        };
        let Some(selection) = player.selection.clone() else {
            return Ok(false);
        };
        if self.remote_actors[index].player.selection.as_ref() == Some(&selection) {
            return Ok(false);
        }
        let bunches = if self.initial_actor_bunches.is_some() {
            let remote = &mut self.remote_actors[index];
            let sequence = remote.next_player_state_reliable_sequence;
            let bunches = vec![
                encode_set_selected_hero_bunch_on_channel(
                    &selection.hero,
                    remote.player_state_channel,
                    sequence,
                    1024,
                )?,
                encode_set_selected_hero_skin_bunch_on_channel(
                    &selection.skin,
                    remote.player_state_channel,
                    (sequence + 1) & 0x3ff,
                    1024,
                )?,
            ];
            encode_remote_actor_prefix(0, 0, &[0; MAX_ACK_HISTORY_ENTRIES], &bunches, false)?;
            remote.next_player_state_reliable_sequence = (sequence + 2) & 0x3ff;
            Some(bunches)
        } else {
            None
        };
        self.remote_actors[index].player.selection = Some(selection);
        if let Some(bunches) = bunches {
            self.pending_remote_actor_bunches.extend(bunches);
        }
        Ok(true)
    }

    pub fn queue_remote_player_spell(
        &mut self,
        player_id: u32,
        params: &SelectPlayerSpellParams,
        round_status: Option<u8>,
    ) -> Result<bool, String> {
        let Some(index) = self
            .remote_actors
            .iter()
            .position(|actor| actor.active && actor.player.identity.player_id == Some(player_id))
        else {
            return Ok(false);
        };
        let spell_id = karma_network_name_id(&params.spell_id)?;
        let mut karma_slots = self.remote_actors[index].karma_slots;
        apply_local_karma_selection(
            &mut karma_slots,
            params.slot,
            spell_id,
            params.is_editor_tool,
            false,
            round_status,
            DraftPosition::None,
        )
        .map_err(|error| error.to_string())?;
        if self.initial_actor_bunches.is_none() {
            let remote = &mut self.remote_actors[index];
            remote.karma_slots = karma_slots;
            remote.player.karma_slots = karma_slots;
            return Ok(false);
        }
        let remote = &mut self.remote_actors[index];
        let sequence = remote.next_player_state_reliable_sequence;
        let spell_info = karma_slot_names(karma_slots);
        let bunches = vec![
            encode_select_player_spell_bunch_on_channel(
                params,
                remote.player_state_channel,
                sequence,
                1024,
            )?,
            encode_send_selected_spell_info_bunch_on_channel(
                &spell_info,
                remote.player_state_channel,
                (sequence + 1) & 0x3ff,
                1024,
            )?,
        ];
        encode_remote_actor_prefix(0, 0, &[0; MAX_ACK_HISTORY_ENTRIES], &bunches, false)?;
        remote.next_player_state_reliable_sequence = (sequence + 2) & 0x3ff;
        remote.karma_slots = karma_slots;
        remote.player.karma_slots = karma_slots;
        self.pending_remote_actor_bunches.extend(bunches);
        Ok(true)
    }

    pub fn remote_karma_slots(&self, player_id: u32) -> Option<[u32; 2]> {
        self.remote_actors
            .iter()
            .find(|actor| actor.active && actor.player.identity.player_id == Some(player_id))
            .map(|actor| actor.karma_slots)
    }

    fn validate_new_remote_net_guids(&self, net_guids: PlayerNetGuids) -> Result<(), String> {
        if net_guids.controller < 2
            || net_guids.player_state < 2
            || net_guids.controller & 1 != 0
            || net_guids.player_state & 1 != 0
            || net_guids.controller == net_guids.player_state
        {
            return Err("remote PC/PS NetGUIDs must be distinct nonzero even values".into());
        }
        if self.actor_net_guid_in_use(net_guids.controller)
            || self.actor_net_guid_in_use(net_guids.player_state)
        {
            return Err("remote player NetGUIDs collide with a replicated actor".into());
        }
        Ok(())
    }

    fn validate_pawn_snapshot(
        &self,
        pawn: &PawnSnapshot,
        owner: PlayerNetGuids,
    ) -> Result<(), String> {
        if pawn.actor_net_guid < 2 || pawn.actor_net_guid & 1 != 0 {
            return Err("remote Pawn actor must use a nonzero even NetGUID".into());
        }
        hero_skin_runtime_by_local_net_guids(
            pawn.hero_id,
            pawn.class_net_guid,
            pawn.package_net_guid,
        )
        .ok_or_else(|| format!("unknown Pawn hero/skin class for hero {}", pawn.hero_id))?;
        if pawn.transform.location.is_none() || pawn.transform.rotation.is_none() {
            return Err("remote Pawn requires explicit Location and Rotation".into());
        }
        if pawn.actor_net_guid == owner.controller || pawn.actor_net_guid == owner.player_state {
            return Err("remote Pawn actor collides with its PC/PS NetGUIDs".into());
        }
        if self.actor_net_guid_in_use(pawn.actor_net_guid) {
            return Err("remote Pawn actor NetGUID is already replicated".into());
        }
        if let Some(component) = pawn.skill_component_net_guid {
            if component < 2 || component & 1 != 0 {
                return Err("Pawn SkillComponent must use a nonzero even NetGUID".into());
            }
            if component == pawn.actor_net_guid
                || component == owner.controller
                || component == owner.player_state
            {
                return Err("Pawn SkillComponent collides with its owning actors".into());
            }
            if self.actor_net_guid_in_use(component) {
                return Err("Pawn SkillComponent NetGUID is already replicated".into());
            }
        }
        if let Some(manager) = pawn.inventory_manager_net_guid {
            if manager < 2 || manager & 1 != 0 {
                return Err("Pawn InventoryManager must use a nonzero even NetGUID".into());
            }
            if manager == pawn.actor_net_guid
                || manager == owner.controller
                || manager == owner.player_state
                || pawn.skill_component_net_guid == Some(manager)
            {
                return Err("Pawn InventoryManager collides with its owning actors".into());
            }
            if self.actor_net_guid_in_use(manager) {
                return Err("Pawn InventoryManager NetGUID is already replicated".into());
            }
        }
        Ok(())
    }

    fn actor_net_guid_in_use(&self, net_guid: u32) -> bool {
        net_guid == 2
            || (self.round_replication.is_some() && net_guid == ROUND_HANDLER_COMPONENT_NET_GUID)
            || self
                .identity
                .as_ref()
                .and_then(|identity| identity.net_guids)
                .is_some_and(|net_guids| {
                    net_guids.controller == net_guid || net_guids.player_state == net_guid
                })
            || self.local_pawn.as_ref().is_some_and(|pawn| {
                pawn.plan.config.actor_net_guid == net_guid
                    || pawn.plan.config.skill_component_net_guid == Some(net_guid)
                    || pawn.plan.config.inventory_manager_net_guid == Some(net_guid)
            })
            || self.remote_bots.iter().any(|bot| {
                bot.snapshot.net_guid == net_guid || bot.snapshot.owner_net_guid == net_guid
            })
            || self.remote_actors.iter().any(|actor| {
                actor.player.identity.net_guids.is_some_and(|net_guids| {
                    net_guids.controller == net_guid || net_guids.player_state == net_guid
                }) || actor.player.pawn.as_ref().is_some_and(|pawn| {
                    pawn.actor_net_guid == net_guid
                        || pawn.skill_component_net_guid == Some(net_guid)
                        || pawn.inventory_manager_net_guid == Some(net_guid)
                })
            })
    }

    pub fn queue_remote_player_exit(&mut self, player: &RemotePlayer) -> Result<bool, String> {
        let player_id = player
            .identity
            .player_id
            .ok_or_else(|| "remote player exit requires an assigned PlayerId".to_string())?;
        let net_guids = player
            .identity
            .net_guids
            .ok_or_else(|| "remote player exit requires assigned NetGUIDs".to_string())?;
        let Some(index) = self.remote_actors.iter().position(|actor| {
            actor.active
                && actor.player.identity.player_id == Some(player_id)
                && actor.player.identity.net_guids == Some(net_guids)
        }) else {
            return Ok(false);
        };
        let bunches = if self.initial_actor_bunches.is_some() {
            let reliable_sequence = (u32::from(initial_out_sequence(&self.cookie)) + 1) & 0x3ff;
            Some(encode_remote_actor_close_bunches(
                &self.remote_actors[index],
                reliable_sequence,
            )?)
        } else {
            None
        };
        self.remote_actors[index].active = false;
        if let Some(bunches) = bunches {
            self.pending_remote_close_bunches.extend(bunches);
        }
        Ok(true)
    }

    pub fn login_failure_reason(&self) -> Option<&str> {
        self.login_failure
            .as_ref()
            .map(|state| state.reason.as_str())
    }

    pub fn release_active_account(&mut self, accounts: &mut ActiveAccountRegistry) -> bool {
        let (Some(install_id), Some(lease_id)) = (self.install_id, self.active_lease) else {
            return false;
        };
        self.active_lease = None;
        accounts.release(install_id, lease_id)
    }

    pub fn take_ready_actor_bunches(&mut self) -> Vec<DecodedBunch> {
        std::mem::take(&mut self.ready_actor_bunches)
    }

    pub fn client_hello(&self) -> Option<&ClientHelloParams> {
        self.client_hello.as_ref()
    }

    pub fn client_sync_id(&self) -> Option<&ClientSyncIdParams> {
        self.client_sync_id.as_ref()
    }

    pub fn join_battle(&self) -> Option<&JoinBattleParams> {
        self.join_battle.as_ref()
    }

    pub fn select_hero(&self) -> Option<&SelectedHeroParams> {
        self.select_hero.as_ref()
    }

    pub fn select_hero_skin(&self) -> Option<&SelectedHeroSkinParams> {
        self.select_hero_skin.as_ref()
    }

    pub fn karma_slots(&self) -> [u32; 2] {
        self.karma_slots
    }

    pub fn apply_client_player_spell(
        &mut self,
        params: &SelectPlayerSpellParams,
        round_status: Option<u8>,
        spectator: bool,
    ) -> Result<bool, String> {
        if !self.joined {
            return Err("SelectPlayerSpell requires a joined player".into());
        }
        let spell_id = karma_network_name_id(&params.spell_id)?;
        let mut karma_slots = self.karma_slots;
        let swapped = apply_local_karma_selection(
            &mut karma_slots,
            params.slot,
            spell_id,
            params.is_editor_tool,
            spectator,
            round_status,
            DraftPosition::None,
        )
        .map_err(|error| error.to_string())?;
        let sequence = self.next_player_state_reliable_sequence.ok_or_else(|| {
            "SelectPlayerSpell response requires the initial PlayerState plan".to_string()
        })?;
        let spell_info = karma_slot_names(karma_slots);
        let responses = vec![
            encode_select_player_spell_bunch(params, sequence, 1024)?,
            encode_send_selected_spell_info_bunch(&spell_info, (sequence + 1) & 0x3ff, 1024)?,
        ];
        encode_remote_actor_prefix(0, 0, &[0; MAX_ACK_HISTORY_ENTRIES], &responses, false)?;
        self.karma_slots = karma_slots;
        self.next_player_state_reliable_sequence = Some((sequence + 2) & 0x3ff);
        self.pending_remote_actor_bunches.extend(responses);
        Ok(swapped)
    }

    fn apply_client_hero(&mut self, params: &SelectedHeroParams) -> Result<(), String> {
        if default_base_skin_name(&params.hero_id).is_none()
            || self
                .effective_selection
                .as_ref()
                .is_some_and(|selection| selection.hero.is_lock_in)
        {
            return Ok(());
        }
        let sequence = if self.joined {
            Some(self.next_player_state_reliable_sequence.ok_or_else(|| {
                "SelectHero response requires the initial PlayerState plan".to_string()
            })?)
        } else {
            None
        };
        let response = sequence
            .map(|sequence| encode_set_selected_hero_bunch(params, sequence, 1024))
            .transpose()?;
        self.select_hero = Some(params.clone());
        if self.effective_selection.is_none() {
            self.effective_selection = Some(HeroSelection {
                hero: params.clone(),
                skin: SelectedHeroSkinParams {
                    skin_id: NetworkName::Mapped(0),
                },
            });
        }
        let selection = self.effective_selection.as_mut().unwrap();
        selection.hero = params.clone();
        if params.is_lock_in {
            if let Some(skin_id) = default_base_skin_name(&params.hero_id) {
                selection.skin = SelectedHeroSkinParams { skin_id };
            }
        }
        if let (Some(sequence), Some(response)) = (sequence, response) {
            self.next_player_state_reliable_sequence = Some((sequence + 1) & 0x3ff);
            self.pending_remote_actor_bunches.push_back(response);
        }
        Ok(())
    }

    fn apply_client_hero_skin(&mut self, params: &SelectedHeroSkinParams) -> Result<(), String> {
        if !network_name_present(&params.skin_id) {
            return Ok(());
        }
        let sequence = if self.joined {
            Some(self.next_player_state_reliable_sequence.ok_or_else(|| {
                "SelectHeroSkin response requires the initial PlayerState plan".to_string()
            })?)
        } else {
            None
        };
        let response = sequence
            .map(|sequence| encode_set_selected_hero_skin_bunch(params, sequence, 1024))
            .transpose()?;
        self.select_hero_skin = Some(params.clone());
        if self.effective_selection.is_none() {
            self.effective_selection = Some(HeroSelection {
                hero: SelectedHeroParams {
                    hero_id: NetworkName::Mapped(0),
                    is_lock_in: false,
                },
                skin: params.clone(),
            });
        }
        self.effective_selection.as_mut().unwrap().skin = params.clone();
        if let (Some(sequence), Some(response)) = (sequence, response) {
            self.next_player_state_reliable_sequence = Some((sequence + 1) & 0x3ff);
            self.pending_remote_actor_bunches.push_back(response);
        }
        Ok(())
    }

    pub fn possess_to_my_character_requested(&self) -> bool {
        self.possess_to_my_character_requested
    }

    pub fn server_acknowledge_possession(&self) -> Option<&ServerAcknowledgePossessionParams> {
        self.server_acknowledge_possession.as_ref()
    }

    pub fn install_inventory_rpc_handler(
        &mut self,
        handler: Box<dyn InventoryRpcHandler>,
    ) -> Result<(), String> {
        if self.inventory_rpc_handler.is_some() {
            return Err("inventory RPC handler is already installed".into());
        }
        self.inventory_rpc_handler = Some(handler);
        Ok(())
    }

    pub fn local_inventory_manager_net_guid(&self) -> Option<u32> {
        self.local_pawn
            .as_ref()
            .and_then(|pawn| pawn.plan.config.inventory_manager_net_guid)
    }

    pub fn take_client_rpc_events(&mut self) -> Vec<ClientRpcEvent> {
        self.client_rpc_events.drain(..).collect()
    }

    pub fn take_client_move_events(&mut self) -> Vec<ServerMovePackedEvent> {
        self.client_move_events.drain(..).collect()
    }

    pub fn take_skill_gameplay_events(&mut self) -> Vec<SkillGameplayEvent> {
        self.skill_gameplay_events.drain(..).collect()
    }

    pub fn initialize_movement_session(
        &mut self,
        config: SessionMovementConfig,
        initial: SessionPredictionInit,
    ) -> Result<(), String> {
        if self.movement_session.is_some() {
            return Err("movement session is already initialized".into());
        }
        let channel = self
            .local_pawn
            .as_ref()
            .ok_or_else(|| "movement session requires a local Pawn".to_string())?
            .plan
            .config
            .pawn_channel;
        self.movement_session = Some(
            config
                .build_runtime(channel, initial)
                .map_err(|error| error.to_string())?,
        );
        Ok(())
    }

    pub fn process_client_move_event(
        &mut self,
        event: &ServerMovePackedEvent,
        clock: &mut dyn SessionClockBackend,
        controller: &mut dyn SessionControllerBackend,
        simulation: &mut dyn SessionSimulationBackend,
        position: &mut dyn SessionPositionBackend,
    ) -> Result<MovementRuntimeOutcome, String> {
        let ownership = SessionOwnership::from_session_apis(
            self.local_pawn_plan(),
            self.local_pawn_acknowledged(),
            self.server_acknowledge_possession(),
        )
        .map_err(|error| error.to_string())?;
        let smoothing = self
            .movement_session
            .as_ref()
            .ok_or_else(|| "movement session is not initialized".to_string())?
            .smoothing;
        let mut backend = SessionMovementBackend::new(
            ownership, smoothing, clock, controller, simulation, position,
        );
        let outcome = self
            .movement_session
            .as_mut()
            .unwrap()
            .runtime
            .process_event(event, &mut backend, &mut self.movement_saved_moves)
            .map_err(|error| error.to_string())?;
        Ok(outcome)
    }

    pub fn should_expire(&self, now_seconds: f64) -> bool {
        (self.joined || self.active_lease.is_some() || self.login_failure.is_some())
            && now_seconds - self.last_incoming_seconds >= SESSION_IDLE_TIMEOUT_SECONDS
    }

    pub fn checker_stage(&self) -> CheckerStage {
        self.checker_stage
    }

    pub fn checker_pid(&self) -> Option<&str> {
        self.checker_pid.as_deref()
    }

    fn take_control_sequence(&mut self) -> u32 {
        let sequence = self.control_reliable_sequence;
        self.control_reliable_sequence = (self.control_reliable_sequence + 1) & 0x3ff;
        sequence
    }

    fn reset_for_normal_hello(&mut self) {
        let initial_reliable = initial_out_sequence(&self.cookie);
        self.out_sequence = initial_reliable;
        self.control_reliable_sequence = (u32::from(initial_reliable) + 1) & 0x3ff;
        self.control_name = None;
        self.checker_stage = CheckerStage::None;
        self.checker_hello_reply = None;
        self.checker_hello_sequence = None;
        self.checker_start_reply = None;
        self.checker_start_sequence = None;
        self.checker_pid = None;
        self.challenge_reply = None;
        self.hello_request_sequence = None;
        self.challenge_value = None;
        self.challenge_sequence = None;
        self.welcome_reply = None;
        self.welcome_value = None;
        self.welcome_sequence = None;
        self.active_lease = None;
        self.install_id = None;
        self.match_directive = None;
        self.round_replication = None;
        self.login_failure = None;
        self.post_welcome_reply = None;
        self.post_welcome_request_sequence = None;
        self.last_outgoing_seconds = None;
        self.initial_actor_bunches = None;
        self.pending_initial_actor_bunches.clear();
        self.local_pawn = None;
        self.remote_actors.clear();
        self.remote_bots.clear();
        self.bot_mappings = INITIAL_BOT_MAPPINGS;
        self.next_actor_channel = FIRST_REMOTE_ACTOR_CHANNEL;
        self.pending_remote_actor_bunches.clear();
        self.pending_remote_close_bunches.clear();
        self.pending_unreliable_actor_bunches.clear();
        self.unacked_remote_datagrams.clear();
        self.last_remote_datagram_sequence = None;
        self.actor_receivers.clear();
        self.actor_reliable_seed = 0;
        self.ready_actor_bunches.clear();
        self.client_hello = None;
        self.had_server_revision_check = None;
        self.client_sync_id = None;
        self.join_battle = None;
        self.select_hero = None;
        self.select_hero_skin = None;
        self.karma_slots = EMPTY_KARMA_SLOTS;
        self.possess_to_my_character_requested = false;
        self.server_acknowledge_possession = None;
        self.client_rpc_events.clear();
        self.client_move_events.clear();
        self.skill_gameplay_events.clear();
        self.inventory_rpc_handler = None;
        self.movement_session = None;
        self.movement_saved_moves = SavedMoveTimestampStore::default();
        self.identity = None;
        self.hero_selection = None;
        self.effective_selection = None;
        self.next_player_state_reliable_sequence = None;
        self.next_player_controller_reliable_sequence = None;
        self.netspeed = None;
        self.last_incoming_seconds = 0.0;
        self.joined = false;
        self.disconnect_requested = false;
    }

    pub fn handle_datagram(
        &mut self,
        data: &[u8],
        peer: std::net::SocketAddr,
        now_seconds: f64,
        player_ids: &mut PlayerIdAllocator,
        accounts: &mut ActiveAccountRegistry,
    ) -> Result<Option<Vec<u8>>, String> {
        self.handle_datagram_inner(data, peer, now_seconds, false, player_ids, accounts)
    }

    pub fn handle_oodle_datagram(
        &mut self,
        data: &[u8],
        peer: std::net::SocketAddr,
        now_seconds: f64,
        player_ids: &mut PlayerIdAllocator,
        accounts: &mut ActiveAccountRegistry,
    ) -> Result<Option<Vec<u8>>, String> {
        self.handle_datagram_inner(data, peer, now_seconds, true, player_ids, accounts)
    }

    pub fn requeue_failed_remote_datagram(&mut self) {
        let Some(sequence) = self.last_remote_datagram_sequence.take() else {
            return;
        };
        if let Some(datagram) = self
            .unacked_remote_datagrams
            .iter_mut()
            .find(|datagram| datagram.packet_sequences.last() == Some(&sequence))
        {
            datagram.last_sent_seconds = None;
        }
    }

    pub fn tick(&mut self, now_seconds: f64) -> Result<Option<Vec<u8>>, String> {
        self.tick_inner(now_seconds, false)
    }

    pub fn tick_oodle(&mut self, now_seconds: f64) -> Result<Option<Vec<u8>>, String> {
        self.tick_inner(now_seconds, true)
    }

    fn player_state_plan_ready(&self) -> bool {
        self.joined
            && self.initial_actor_bunches.is_some()
            && self.pending_initial_actor_bunches.is_empty()
            && self.pending_remote_actor_bunches.is_empty()
            && self.pending_remote_close_bunches.is_empty()
            && self.pending_unreliable_actor_bunches.is_empty()
    }

    pub fn reserve_player_controller_reliable_sequence(&mut self) -> Result<u32, String> {
        if !self.player_state_plan_ready() {
            return Err("PlayerController RPC requires the completed actor plan".into());
        }
        if !self
            .had_server_revision_check
            .as_ref()
            .is_some_and(|state| state.bunch.is_some())
        {
            return Err("PlayerController RPC requires HadServerRevisionCheck first".into());
        }
        let sequence = self
            .next_player_controller_reliable_sequence
            .ok_or_else(|| "PlayerController reliable sequence is not initialized".to_string())?;
        self.next_player_controller_reliable_sequence = Some((sequence + 1) & 0x3ff);
        Ok(sequence)
    }

    fn reserve_player_state_reliable_sequence(&mut self) -> Result<u32, String> {
        if !self.player_state_plan_ready() {
            return Err("PlayerState RPC requires the completed actor plan".into());
        }
        let sequence = self
            .next_player_state_reliable_sequence
            .ok_or_else(|| "PlayerState reliable sequence is not initialized".to_string())?;
        self.next_player_state_reliable_sequence = Some((sequence + 1) & 0x3ff);
        Ok(sequence)
    }

    pub fn queue_base_pawn_spawn(
        &mut self,
        actor_net_guid: u32,
        transform: DynamicActorSpawnTransform,
    ) -> Result<(), String> {
        self.queue_hero_pawn_spawn(actor_net_guid, 1002, 1_002_001, transform)
    }

    pub fn queue_hero_pawn_spawn(
        &mut self,
        actor_net_guid: u32,
        hero_id: u32,
        skin_id: u32,
        transform: DynamicActorSpawnTransform,
    ) -> Result<(), String> {
        self.queue_hero_pawn_spawn_with_optional_components(
            actor_net_guid,
            hero_id,
            skin_id,
            transform,
            None,
            None,
        )
    }

    pub fn queue_hero_pawn_spawn_with_component(
        &mut self,
        actor_net_guid: u32,
        hero_id: u32,
        skin_id: u32,
        transform: DynamicActorSpawnTransform,
        skill_component_net_guid: u32,
    ) -> Result<(), String> {
        self.queue_hero_pawn_spawn_with_optional_components(
            actor_net_guid,
            hero_id,
            skin_id,
            transform,
            Some(skill_component_net_guid),
            None,
        )
    }

    pub fn queue_hero_pawn_spawn_with_components(
        &mut self,
        actor_net_guid: u32,
        hero_id: u32,
        skin_id: u32,
        transform: DynamicActorSpawnTransform,
        skill_component_net_guid: u32,
        inventory_manager_net_guid: u32,
    ) -> Result<(), String> {
        self.queue_hero_pawn_spawn_with_optional_components(
            actor_net_guid,
            hero_id,
            skin_id,
            transform,
            Some(skill_component_net_guid),
            Some(inventory_manager_net_guid),
        )
    }

    fn queue_hero_pawn_spawn_with_optional_components(
        &mut self,
        actor_net_guid: u32,
        hero_id: u32,
        skin_id: u32,
        transform: DynamicActorSpawnTransform,
        skill_component_net_guid: Option<u32>,
        inventory_manager_net_guid: Option<u32>,
    ) -> Result<(), String> {
        if !self.player_state_plan_ready() {
            return Err("Pawn spawn requires the completed actor plan".into());
        }
        if self.local_pawn.is_some() {
            return Err("this connection already has a Pawn spawn plan".into());
        }
        let runtime = hero_skin_runtime(hero_id, skin_id)?;
        self.effective_selection
            .as_ref()
            .filter(|selection| {
                selection.hero.is_lock_in
                    && network_name_is_number(&selection.hero.hero_id, hero_id)
                    && network_name_is_number(&selection.skin.skin_id, skin_id)
            })
            .ok_or_else(|| {
                format!("Pawn spawn requires locked hero {hero_id} and selected skin {skin_id}")
            })?;
        let net_guids = self
            .identity
            .as_ref()
            .and_then(|identity| identity.net_guids)
            .ok_or_else(|| "Pawn spawn requires the local player NetGUIDs".to_string())?;
        let hero_net_guids = runtime.net_guids();
        self.validate_pawn_snapshot(
            &PawnSnapshot {
                hero_id,
                actor_net_guid,
                skill_component_net_guid,
                inventory_manager_net_guid,
                class_net_guid: hero_net_guids.class,
                package_net_guid: hero_net_guids.package,
                transform,
            },
            net_guids,
        )?;
        let mut config = hero_skin_pawn_plan_config(actor_net_guid, hero_id, skin_id)?;
        config.skill_component_net_guid = skill_component_net_guid;
        config.inventory_manager_net_guid = inventory_manager_net_guid;
        config.player_controller_net_guid = net_guids.controller;
        config.player_state_net_guid = net_guids.player_state;
        config.client_restart_sequence = self.reserve_player_controller_reliable_sequence()?;
        config.on_possess_to_battle = Some(OnPossessToBattleStepConfig {
            reliable_sequence: self.reserve_player_state_reliable_sequence()?,
        });
        config.pawn_channel = self.reserve_pawn_actor_channel()?;
        config.pawn_open_sequence = (u32::from(initial_out_sequence(&self.cookie)) + 1) & 0x3ff;
        let next_pawn_reliable_sequence = (config.pawn_open_sequence + 1) & 0x3ff;
        let metadata = runtime.network_metadata();
        let movement_dispatcher =
            MovementDispatcher::new(config.pawn_channel, metadata.serialize_int_max)
                .map_err(|error| error.to_string())?;
        let plan = pawn_plan_for_hero_skin(config, hero_id, skin_id, transform)?;
        let bunches = plan
            .steps
            .iter()
            .map(|step| (step.bunch.clone(), step.bunch_bit_count))
            .collect::<Vec<_>>();
        encode_remote_actor_prefix(0, 0, &[0; MAX_ACK_HISTORY_ENTRIES], &bunches, false)?;
        self.pending_remote_actor_bunches.extend(bunches);
        self.local_pawn = Some(LocalPawn {
            hero_id,
            plan,
            acknowledged: false,
            movement_dispatcher,
            next_pawn_reliable_sequence,
        });
        Ok(())
    }

    pub fn local_pawn_plan(&self) -> Option<&PawnSpawnPlan> {
        self.local_pawn.as_ref().map(|pawn| &pawn.plan)
    }

    pub fn local_pawn_acknowledged(&self) -> bool {
        self.local_pawn
            .as_ref()
            .is_some_and(|pawn| pawn.acknowledged)
    }

    pub fn queue_target_stat_info_response(
        &mut self,
        response: &TargetStatInfoResponse,
    ) -> Result<(), String> {
        let (content, content_bits) = response.encode_content()?;
        let sequence = self.reserve_player_controller_reliable_sequence()?;
        let bunch = encode_unmapped_reliable_actor_bunch_on_channel(
            &content,
            content_bits,
            OP_PLAYER_CONTROLLER_ACTOR_CHANNEL_INDEX,
            sequence,
            1024,
        )?;
        encode_remote_actor_prefix(
            0,
            0,
            &[0; MAX_ACK_HISTORY_ENTRIES],
            std::slice::from_ref(&bunch),
            false,
        )?;
        self.pending_remote_actor_bunches.push_back(bunch);
        Ok(())
    }

    pub fn queue_skill_gameplay_response(
        &mut self,
        response: &SkillGameplayResponse,
    ) -> Result<(), String> {
        let (channel, component) = self
            .local_pawn
            .as_ref()
            .and_then(|pawn| {
                pawn.plan
                    .config
                    .skill_component_net_guid
                    .map(|component| (pawn.plan.config.pawn_channel, component))
            })
            .ok_or_else(|| "Skill response requires a mapped local SkillComponent".to_string())?;
        let (content, content_bits) = response.encode_content(component)?;
        if response.is_reliable() {
            let sequence = self
                .local_pawn
                .as_ref()
                .unwrap()
                .next_pawn_reliable_sequence;
            let bunch = encode_unmapped_reliable_actor_bunch_on_channel(
                &content,
                content_bits,
                channel,
                sequence,
                1024,
            )?;
            encode_remote_actor_prefix(
                0,
                0,
                &[0; MAX_ACK_HISTORY_ENTRIES],
                std::slice::from_ref(&bunch),
                false,
            )?;
            self.local_pawn
                .as_mut()
                .unwrap()
                .next_pawn_reliable_sequence = (sequence + 1) & 0x3ff;
            self.pending_remote_actor_bunches.push_back(bunch);
            Ok(())
        } else {
            let bunch =
                encode_unreliable_actor_bunch_on_channel(&content, content_bits, channel, 1024)?;
            self.push_unreliable_actor_bunch(bunch)
        }
    }

    pub fn process_inventory_gameplay_rpc(&mut self, rpc: &PcGameplayRpc) -> Result<(), String> {
        if self.local_inventory_manager_net_guid().is_none() {
            return Err(format!(
                "inventory RPC handle {} requires a spawned Pawn with an exported InventoryManager",
                rpc.handle()
            ));
        }
        let transaction = {
            let handler = self.inventory_rpc_handler.as_mut().ok_or_else(|| {
                format!(
                    "inventory RPC handle {} has no configured inventory runtime",
                    rpc.handle()
                )
            })?;
            handler.handle_inventory_rpc(rpc).map_err(|error| {
                format!("inventory RPC handle {} rejected: {error}", rpc.handle())
            })?
        };
        for response in &transaction.responses {
            self.queue_inventory_gameplay_response(response)?;
        }
        Ok(())
    }

    pub fn queue_inventory_gameplay_response(
        &mut self,
        response: &InventoryResponse,
    ) -> Result<(), String> {
        let pawn = self
            .local_pawn
            .as_ref()
            .ok_or_else(|| "inventory response requires a local Pawn".to_string())?;
        let channel = pawn.plan.config.pawn_channel;
        let manager = pawn.plan.config.inventory_manager_net_guid.ok_or_else(|| {
            "inventory response requires an exported InventoryManager".to_string()
        })?;
        if !pawn.plan.mappings.iter().any(|mapping| {
            mapping.net_guid == manager && mapping.path == INVENTORY_MANAGER_WIRE_NAME
        }) {
            return Err(
                "inventory response InventoryManager NetGUID is absent from Pawn exports".into(),
            );
        }
        let (content, content_bits) = encode_inventory_response_content(manager, response)?;
        let sequence = pawn.next_pawn_reliable_sequence;
        let bunch = encode_unmapped_reliable_actor_bunch_on_channel(
            &content,
            content_bits,
            channel,
            sequence,
            1024,
        )?;
        encode_remote_actor_prefix(
            0,
            0,
            &[0; MAX_ACK_HISTORY_ENTRIES],
            std::slice::from_ref(&bunch),
            false,
        )?;
        self.local_pawn
            .as_mut()
            .unwrap()
            .next_pawn_reliable_sequence = (sequence + 1) & 0x3ff;
        self.pending_remote_actor_bunches.push_back(bunch);
        Ok(())
    }

    pub fn queue_client_move_response(
        &mut self,
        response: &ClientMoveResponsePacked,
    ) -> Result<(), String> {
        let encoded = self
            .local_pawn
            .as_ref()
            .ok_or_else(|| "ClientMoveResponse requires a local Pawn".to_string())?
            .movement_dispatcher
            .encode_client_move_response_packed_bunch(response)
            .map_err(|error| error.to_string())?;
        self.push_unreliable_actor_bunch((encoded.bunch, encoded.bunch_bit_count))
    }

    pub fn queue_remote_pawn_movement(
        &mut self,
        player_id: u32,
        codec: &ReplicatedMovementCodec,
        movement: &ReplicatedMovement,
    ) -> Result<(), String> {
        let encoded = self
            .remote_movement_replication(player_id)?
            .encode(codec, movement)?;
        self.push_unreliable_actor_bunch((encoded.bytes, encoded.bit_count))
    }

    pub fn queue_remote_pawn_movement_scaled(
        &mut self,
        player_id: u32,
        codec: &ReplicatedMovementCodec,
        movement: &QuantizedMovement,
    ) -> Result<(), String> {
        let encoded = self
            .remote_movement_replication(player_id)?
            .encode_scaled(codec, movement)?;
        self.push_unreliable_actor_bunch((encoded.bytes, encoded.bit_count))
    }

    fn remote_movement_replication(
        &self,
        player_id: u32,
    ) -> Result<TwinblastMovementReplication, String> {
        let remote = self
            .remote_actors
            .iter()
            .find(|remote| remote.active && remote.player.identity.player_id == Some(player_id))
            .ok_or_else(|| format!("remote player {player_id} is not active"))?;
        let channel = remote
            .pawn_channel
            .ok_or_else(|| format!("remote player {player_id} has no Pawn channel"))?;
        TwinblastMovementReplication::new(channel, 1024)
    }

    fn push_unreliable_actor_bunch(&mut self, bunch: (Vec<u8>, usize)) -> Result<(), String> {
        encode_remote_actor_prefix(
            0,
            0,
            &[0; MAX_ACK_HISTORY_ENTRIES],
            std::slice::from_ref(&bunch),
            false,
        )?;
        self.pending_unreliable_actor_bunches.push_back(bunch);
        Ok(())
    }

    fn had_response_pending(&self) -> bool {
        self.player_state_plan_ready()
            && self
                .had_server_revision_check
                .as_ref()
                .is_some_and(|state| state.bunch.is_none())
    }

    fn is_had_client_hello_retry(&self, packet: &IdentityPacket) -> bool {
        let Some(state) = &self.had_server_revision_check else {
            return false;
        };
        if state.reply.is_none() {
            return false;
        }
        packet.bunches.iter().any(|bunch| {
            bunch.channel_index == OP_PLAYER_CONTROLLER_ACTOR_CHANNEL_INDEX
                && bunch.reliable
                && bunch.reliable_sequence == Some(state.client_hello_reliable_sequence)
                && match decode_client_rpc_bunch(bunch) {
                    Ok(Some(events)) => events
                        .iter()
                        .any(|event| matches!(event, ClientRpcEvent::ClientHello(_))),
                    _ => false,
                }
        })
    }

    fn encode_had_response(
        &mut self,
        out_sequence: u16,
        ack_sequence: u16,
        history: &[u32],
        oodle: bool,
        reply_packet_sequence: u16,
    ) -> Result<Vec<u8>, String> {
        if !self.player_state_plan_ready() {
            return Err(
                "HadServerRevisionCheck requires the completed PlayerState actor plan".into(),
            );
        }
        let own = self
            .joined_player_snapshot()
            .ok_or_else(|| "HadServerRevisionCheck requires the local player".to_string())?;
        let mut player_infos = self
            .remote_actors
            .iter()
            .filter(|actor| actor.active)
            .map(|actor| player_info_for_snapshot(&actor.player, actor.karma_slots))
            .collect::<Result<Vec<_>, String>>()?;
        player_infos.push(player_info_for_snapshot(&own, self.karma_slots)?);
        player_infos.sort_by_key(|(player_id, _)| *player_id);
        let mut player_infos = player_infos
            .into_iter()
            .map(|(_, info)| info)
            .collect::<Vec<_>>();
        player_infos.extend(
            self.remote_bots
                .iter()
                .map(|bot| player_info_for_bot(&bot.snapshot)),
        );
        let reliable_sequence = (u32::from(initial_out_sequence(&self.cookie)) + 2) & 0x3ff;
        let state = self
            .had_server_revision_check
            .as_mut()
            .ok_or_else(|| "HadServerRevisionCheck request is missing".to_string())?;
        if state.bunch.is_none() {
            let params = HadServerRevisionCheckParams::new_server(player_infos);
            state.bunch = Some(encode_had_server_revision_check_bunch(
                &params,
                reliable_sequence,
                1024,
            )?);
            self.next_player_controller_reliable_sequence = Some((reliable_sequence + 1) & 0x3ff);
        }
        let (bunch, bunch_bits) = state.bunch.as_ref().unwrap();
        let (identity, _) = encode_connected_identity_packet(
            out_sequence,
            ack_sequence,
            history,
            bunch,
            *bunch_bits,
        )?;
        let reply = encode_outgoing(identity, oodle)?;
        if reply.len() > MAX_INITIAL_DATAGRAM_BYTES {
            return Err(format!(
                "HadServerRevisionCheck datagram exceeds {MAX_INITIAL_DATAGRAM_BYTES} bytes"
            ));
        }
        state.reply = Some(reply.clone());
        state.reply_packet_sequence = Some(reply_packet_sequence);
        Ok(reply)
    }

    fn tick_inner(&mut self, now_seconds: f64, oodle: bool) -> Result<Option<Vec<u8>>, String> {
        if !self.joined {
            return Ok(None);
        }
        self.last_remote_datagram_sequence = None;
        let initial_pending = !self.pending_initial_actor_bunches.is_empty();
        let remote_pending = !initial_pending
            && self.initial_actor_bunches.is_some()
            && !self.pending_remote_actor_bunches.is_empty();
        let close_pending = !initial_pending
            && !remote_pending
            && self.initial_actor_bunches.is_some()
            && !self.pending_remote_close_bunches.is_empty();

        if !initial_pending {
            let retry = self.unacked_remote_datagrams.iter().position(|datagram| {
                datagram.last_sent_seconds.is_none_or(|last_sent| {
                    now_seconds - last_sent >= REMOTE_ACTOR_RETRANSMIT_INTERVAL_SECONDS
                })
            });
            if let Some(index) = retry {
                let bunches = self.unacked_remote_datagrams[index].bunches.clone();
                let mut incoming = self.incoming.clone();
                let history = incoming.outgoing_history();
                let packet_sequence = self.out_sequence;
                let reply = encode_initial_actor_datagram(
                    packet_sequence,
                    incoming.ack_sequence,
                    &history,
                    &bunches,
                    oodle,
                )?;
                let datagram = &mut self.unacked_remote_datagrams[index];
                if datagram.packet_sequences.len() == MAX_ACK_HISTORY_ENTRIES * 32 {
                    datagram.packet_sequences.remove(0);
                }
                datagram.packet_sequences.push(packet_sequence);
                datagram.last_sent_seconds = Some(now_seconds);
                self.last_remote_datagram_sequence = Some(packet_sequence);
                self.incoming = incoming;
                self.out_sequence = (self.out_sequence + 1) & 0x3fff;
                self.last_outgoing_seconds = Some(now_seconds);
                return Ok(Some(reply));
            }
        }

        if initial_pending || remote_pending || close_pending {
            let pending = if initial_pending {
                &self.pending_initial_actor_bunches
            } else if remote_pending {
                &self.pending_remote_actor_bunches
            } else {
                &self.pending_remote_close_bunches
            };
            let mut incoming = self.incoming.clone();
            let history = incoming.outgoing_history();
            let bunches = pending.iter().cloned().collect::<Vec<_>>();
            let (reply, consumed) = if initial_pending {
                encode_initial_actor_prefix(
                    self.out_sequence,
                    incoming.ack_sequence,
                    &history,
                    &bunches,
                    oodle,
                )?
            } else {
                encode_remote_actor_prefix(
                    self.out_sequence,
                    incoming.ack_sequence,
                    &history,
                    &bunches,
                    oodle,
                )?
            };
            if initial_pending {
                self.pending_initial_actor_bunches.drain(..consumed);
            } else if remote_pending {
                self.pending_remote_actor_bunches.drain(..consumed);
            } else {
                self.pending_remote_close_bunches.drain(..consumed);
            }
            if !initial_pending {
                let packet_sequence = self.out_sequence;
                self.unacked_remote_datagrams
                    .push_back(UnackedRemoteDatagram {
                        bunches: bunches[..consumed].to_vec(),
                        packet_sequences: vec![packet_sequence],
                        last_sent_seconds: Some(now_seconds),
                    });
                self.last_remote_datagram_sequence = Some(packet_sequence);
            }
            self.incoming = incoming;
            self.out_sequence = (self.out_sequence + 1) & 0x3fff;
            self.last_outgoing_seconds = Some(now_seconds);
            return Ok(Some(reply));
        }
        if self.initial_actor_bunches.is_some() && !self.pending_unreliable_actor_bunches.is_empty()
        {
            let mut incoming = self.incoming.clone();
            let history = incoming.outgoing_history();
            let bunches = self
                .pending_unreliable_actor_bunches
                .iter()
                .cloned()
                .collect::<Vec<_>>();
            let (reply, consumed) = encode_remote_actor_prefix(
                self.out_sequence,
                incoming.ack_sequence,
                &history,
                &bunches,
                oodle,
            )?;
            self.pending_unreliable_actor_bunches.drain(..consumed);
            self.incoming = incoming;
            self.out_sequence = (self.out_sequence + 1) & 0x3fff;
            self.last_outgoing_seconds = Some(now_seconds);
            return Ok(Some(reply));
        }
        if self.had_response_pending() {
            let request_sequence = self
                .had_server_revision_check
                .as_ref()
                .unwrap()
                .client_hello_packet_sequence;
            let mut incoming = self.incoming.clone();
            let history = incoming.outgoing_history();
            let reply = self.encode_had_response(
                self.out_sequence,
                incoming.ack_sequence,
                &history,
                oodle,
                request_sequence,
            )?;
            self.incoming = incoming;
            self.out_sequence = (self.out_sequence + 1) & 0x3fff;
            self.last_outgoing_seconds = Some(now_seconds);
            return Ok(Some(reply));
        }
        if self
            .last_outgoing_seconds
            .is_some_and(|last| now_seconds - last < KEEPALIVE_INTERVAL_SECONDS)
        {
            return Ok(None);
        }
        let mut incoming = self.incoming.clone();
        let history = incoming.outgoing_history();
        let (reply, _) = encode_connected_identity_packet(
            self.out_sequence,
            incoming.ack_sequence,
            &history,
            &[],
            0,
        )?;
        let reply = encode_outgoing(reply, oodle)?;
        self.incoming = incoming;
        self.out_sequence = (self.out_sequence + 1) & 0x3fff;
        self.last_outgoing_seconds = Some(now_seconds);
        Ok(Some(reply))
    }

    fn handle_datagram_inner(
        &mut self,
        data: &[u8],
        peer: std::net::SocketAddr,
        now_seconds: f64,
        oodle: bool,
        player_ids: &mut PlayerIdAllocator,
        accounts: &mut ActiveAccountRegistry,
    ) -> Result<Option<Vec<u8>>, String> {
        let packet = if oodle {
            decode_oodle_identity_packet(data, 1024)?
        } else {
            decode_identity_packet(data, 1024)?
        };
        self.last_incoming_seconds = now_seconds;
        if let (Some(install_id), Some(lease_id)) = (self.install_id, self.active_lease) {
            accounts.touch(install_id, lease_id, now_seconds);
        }
        if self.checker_stage == CheckerStage::StartGameSent
            || (self.checker_stage == CheckerStage::ReceivedHelloSent
                && self.incoming.is_newer(packet.header.packet_sequence))
        {
            if let Some((message, bunch)) = find_checker_control(&packet.bunches) {
                if message.starts_with("OPControlMsg:PID:") || message.starts_with("PID:") {
                    return self.handle_checker_control(&packet, &message, bunch, oodle);
                }
            }
        }
        if let Some((hello, bunch)) = find_hello(&packet.bunches) {
            if hello.encryption_token == CHECKER_HELLO_TOKEN {
                return self.handle_checker_hello(&packet, bunch, now_seconds, oodle);
            }
            return self.handle_hello(&packet, hello, bunch, now_seconds, oodle, accounts);
        }
        if let Some((message, bunch)) = find_checker_control(&packet.bunches) {
            return self.handle_checker_control(&packet, &message, bunch, oodle);
        }
        if let Some((login, bunch)) = find_login(&packet.bunches) {
            return self.handle_login(&packet, login, bunch, peer, now_seconds, oodle, accounts);
        }
        self.handle_post_welcome(&packet, oodle, now_seconds, player_ids)
    }

    fn handle_checker_hello(
        &mut self,
        packet: &IdentityPacket,
        bunch: &DecodedBunch,
        now_seconds: f64,
        oodle: bool,
    ) -> Result<Option<Vec<u8>>, String> {
        if let Some(reply) = &self.checker_hello_reply {
            if self.incoming.is_newer(packet.header.packet_sequence) {
                return self.retransmit_checker_hello(packet, bunch, oodle);
            }
            return Ok(Some(reply.clone()));
        }
        if !packet.first_packet || bunch.channel_index != 0 || !bunch.reliable {
            return Ok(None);
        }
        match &bunch.control_name {
            Some(NetworkName::Mapped(255)) => {}
            Some(NetworkName::Unmapped { name, .. }) if name == "Control" => {}
            _ => return Ok(None),
        }

        let reliable_sequence = self.take_control_sequence();
        let payload = encode_checker_control("ReceivedHelloMessage.")?;
        let payload_bits = payload.len() * 8;
        let (bunch_data, bunch_bits) = encode_control_payload(
            bunch.control_name.as_ref().unwrap(),
            &payload,
            payload_bits,
            reliable_sequence,
        )?;
        let timestamp = if now_seconds >= 1.0 {
            0x3ff
        } else {
            (now_seconds.fract() * 1000.0) as u32 & 0x3ff
        };
        let mut incoming = PacketAckTracker::new(packet.header.packet_sequence);
        incoming.accept(packet.header.packet_sequence, true);
        self.out_sequence = initial_out_sequence(&self.cookie);
        let history = incoming.outgoing_history();
        let (reply, _) = encode_first_identity_packet(
            self.out_sequence,
            incoming.ack_sequence,
            &history,
            timestamp,
            &bunch_data,
            bunch_bits,
        )?;
        let reply = encode_outgoing(reply, oodle)?;
        self.incoming = incoming;
        self.out_sequence = (self.out_sequence + 1) & 0x3fff;
        self.control_reliable_sequence = (reliable_sequence + 1) & 0x3ff;
        self.control_name = bunch.control_name.clone();
        self.checker_stage = CheckerStage::ReceivedHelloSent;
        self.checker_hello_sequence = Some(reliable_sequence);
        self.checker_hello_reply = Some(reply.clone());
        Ok(Some(reply))
    }

    fn retransmit_checker_hello(
        &mut self,
        packet: &IdentityPacket,
        bunch: &DecodedBunch,
        oodle: bool,
    ) -> Result<Option<Vec<u8>>, String> {
        let reliable_sequence = self
            .checker_hello_sequence
            .ok_or_else(|| "checker response sequence is missing".to_string())?;
        let payload = encode_checker_control("ReceivedHelloMessage.")?;
        let Some(reply) =
            self.retransmit_control_payload(packet, bunch, &payload, reliable_sequence, oodle)?
        else {
            return Ok(None);
        };
        self.checker_hello_reply = Some(reply.clone());
        Ok(Some(reply))
    }

    fn retransmit_control_payload(
        &mut self,
        packet: &IdentityPacket,
        bunch: &DecodedBunch,
        payload: &[u8],
        reliable_sequence: u32,
        oodle: bool,
    ) -> Result<Option<Vec<u8>>, String> {
        if bunch.channel_index != 0 || !bunch.reliable || bunch.control_name != self.control_name {
            return Ok(None);
        }
        let payload_bits = payload.len() * 8;
        let (bunch_data, bunch_bits) = encode_control_payload(
            self.control_name.as_ref().unwrap(),
            payload,
            payload_bits,
            reliable_sequence,
        )?;
        let mut incoming = self.incoming.clone();
        incoming.accept(packet.header.packet_sequence, true);
        let history = incoming.outgoing_history();
        let (reply, _) = encode_connected_identity_packet(
            self.out_sequence,
            incoming.ack_sequence,
            &history,
            &bunch_data,
            bunch_bits,
        )?;
        let reply = encode_outgoing(reply, oodle)?;
        self.incoming = incoming;
        self.out_sequence = (self.out_sequence + 1) & 0x3fff;
        Ok(Some(reply))
    }

    fn handle_checker_control(
        &mut self,
        packet: &IdentityPacket,
        message: &str,
        bunch: &DecodedBunch,
        oodle: bool,
    ) -> Result<Option<Vec<u8>>, String> {
        let is_pid = message.starts_with("OPControlMsg:PID:") || message.starts_with("PID:");
        if self.checker_stage == CheckerStage::StartGameSent {
            if !is_pid {
                return Ok(None);
            }
            if self.incoming.is_newer(packet.header.packet_sequence) {
                let reliable_sequence = self
                    .checker_start_sequence
                    .ok_or_else(|| "StartGame response sequence is missing".to_string())?;
                let payload = encode_checker_control("StartGame.")?;
                let reply = self.retransmit_control_payload(
                    packet,
                    bunch,
                    &payload,
                    reliable_sequence,
                    oodle,
                )?;
                if let Some(reply) = &reply {
                    self.checker_start_reply = Some(reply.clone());
                }
                return Ok(reply);
            }
            return Ok(self.checker_start_reply.clone());
        }
        if self.checker_stage != CheckerStage::ReceivedHelloSent
            || !is_pid
            || !self.incoming.is_newer(packet.header.packet_sequence)
            || bunch.channel_index != 0
            || !bunch.reliable
            || bunch.control_name != self.control_name
        {
            return Ok(None);
        }

        let payload = encode_checker_control("StartGame.")?;
        let payload_bits = payload.len() * 8;
        let reliable_sequence = self.take_control_sequence();
        let (bunch_data, bunch_bits) = encode_control_payload(
            self.control_name.as_ref().unwrap(),
            &payload,
            payload_bits,
            reliable_sequence,
        )?;
        let mut incoming = self.incoming.clone();
        incoming.accept(packet.header.packet_sequence, true);
        let history = incoming.outgoing_history();
        let (reply, _) = encode_connected_identity_packet(
            self.out_sequence,
            incoming.ack_sequence,
            &history,
            &bunch_data,
            bunch_bits,
        )?;
        let reply = encode_outgoing(reply, oodle)?;
        self.incoming = incoming;
        self.out_sequence = (self.out_sequence + 1) & 0x3fff;
        self.checker_pid = Some(message.to_string());
        self.checker_stage = CheckerStage::StartGameSent;
        self.checker_start_sequence = Some(reliable_sequence);
        self.checker_start_reply = Some(reply.clone());
        Ok(Some(reply))
    }

    fn handle_hello(
        &mut self,
        packet: &IdentityPacket,
        hello: Hello,
        bunch: &DecodedBunch,
        now_seconds: f64,
        oodle: bool,
        accounts: &mut ActiveAccountRegistry,
    ) -> Result<Option<Vec<u8>>, String> {
        if !hello.encryption_token.is_empty() {
            return Ok(None);
        }
        if self.challenge_reply.is_some()
            && self.incoming.is_newer(packet.header.packet_sequence)
            && packet.first_packet
            && bunch.channel_index == 0
            && bunch.reliable
            && bunch.control_name == self.control_name
            && bunch.reliable_sequence != self.hello_request_sequence
        {
            self.release_active_account(accounts);
            self.reset_for_normal_hello();
        }
        if let Some(reply) = &self.challenge_reply {
            if self.incoming.is_newer(packet.header.packet_sequence) {
                let challenge = self
                    .challenge_value
                    .clone()
                    .ok_or_else(|| "Challenge value is missing".to_string())?;
                let reliable_sequence = self
                    .challenge_sequence
                    .ok_or_else(|| "Challenge response sequence is missing".to_string())?;
                let payload = encode_challenge(&challenge)?;
                let reply = self.retransmit_control_payload(
                    packet,
                    bunch,
                    &payload,
                    reliable_sequence,
                    oodle,
                )?;
                if let Some(reply) = &reply {
                    self.challenge_reply = Some(reply.clone());
                }
                return Ok(reply);
            }
            return Ok(Some(reply.clone()));
        }
        if !packet.first_packet || bunch.channel_index != 0 || !bunch.reliable {
            return Ok(None);
        }
        match &bunch.control_name {
            Some(NetworkName::Mapped(255)) => {}
            Some(NetworkName::Unmapped { name, .. }) if name == "Control" => {}
            _ => return Ok(None),
        }

        let challenge = format!("{:08X}", challenge_counter(now_seconds));
        self.release_active_account(accounts);
        self.reset_for_normal_hello();
        self.actor_reliable_seed = u32::from(packet.header.packet_sequence) & 0x3ff;
        let payload = encode_challenge(&challenge)?;
        let payload_bits = payload.len() * 8;
        let reliable_sequence = self.take_control_sequence();
        let (bunch_data, bunch_bits) = encode_control_payload(
            bunch.control_name.as_ref().unwrap(),
            &payload,
            payload_bits,
            reliable_sequence,
        )?;
        let timestamp = if now_seconds >= 1.0 {
            0x3ff
        } else {
            (now_seconds.fract() * 1000.0) as u32 & 0x3ff
        };
        let mut incoming = PacketAckTracker::new(packet.header.packet_sequence);
        incoming.accept(packet.header.packet_sequence, true);
        self.out_sequence = initial_out_sequence(&self.cookie);
        let history = incoming.outgoing_history();
        let (reply, _) = encode_first_identity_packet(
            self.out_sequence,
            incoming.ack_sequence,
            &history,
            timestamp,
            &bunch_data,
            bunch_bits,
        )?;
        let reply = encode_outgoing(reply, oodle)?;
        self.incoming = incoming;
        self.out_sequence = (self.out_sequence + 1) & 0x3fff;
        self.control_name = bunch.control_name.clone();
        self.challenge_value = Some(challenge);
        self.hello_request_sequence = bunch.reliable_sequence;
        self.challenge_sequence = Some(reliable_sequence);
        self.challenge_reply = Some(reply.clone());
        Ok(Some(reply))
    }

    fn handle_login(
        &mut self,
        packet: &IdentityPacket,
        login: Login,
        bunch: &DecodedBunch,
        peer: std::net::SocketAddr,
        now_seconds: f64,
        oodle: bool,
        accounts: &mut ActiveAccountRegistry,
    ) -> Result<Option<Vec<u8>>, String> {
        if let Some(state) = &self.login_failure {
            if self.incoming.is_newer(packet.header.packet_sequence) {
                let payload = encode_failure(&state.reason)?;
                let reply = self.retransmit_control_payload(
                    packet,
                    bunch,
                    &payload,
                    state.reliable_sequence,
                    oodle,
                )?;
                if let Some(reply) = &reply {
                    self.login_failure.as_mut().unwrap().reply = reply.clone();
                }
                return Ok(reply);
            }
            return Ok(Some(state.reply.clone()));
        }
        if let Some(reply) = &self.welcome_reply {
            if self.incoming.is_newer(packet.header.packet_sequence) {
                let welcome = self
                    .welcome_value
                    .clone()
                    .ok_or_else(|| "Welcome value is missing".to_string())?;
                let reliable_sequence = self
                    .welcome_sequence
                    .ok_or_else(|| "Welcome response sequence is missing".to_string())?;
                let payload = encode_welcome(&welcome)?;
                let reply = self.retransmit_control_payload(
                    packet,
                    bunch,
                    &payload,
                    reliable_sequence,
                    oodle,
                )?;
                if let Some(reply) = &reply {
                    self.welcome_reply = Some(reply.clone());
                }
                return Ok(reply);
            }
            return Ok(Some(reply.clone()));
        }
        if self.challenge_reply.is_none()
            || self.control_name.is_none()
            || !self.incoming.is_newer(packet.header.packet_sequence)
            || bunch.channel_index != 0
            || !bunch.reliable
            || bunch.control_name != self.control_name
        {
            return Ok(None);
        }
        let install_id = match InstallGuid::from_login(&login) {
            Ok(install_id) => install_id,
            Err(error) => {
                eprintln!("UDP invalid install ID peer={peer}: {error}");
                return self.reject_login(packet, bunch, oodle, "invalid_install_guid");
            }
        };
        let Some(map_name) = self.map_name.clone() else {
            return Err("NMT_Login received but --game-map is not configured".into());
        };
        let welcome = Welcome {
            map_name,
            game_name: String::new(),
            options: String::new(),
        };
        let payload = encode_welcome(&welcome)?;
        let acquisition = accounts.acquire(
            install_id,
            AccountOwner {
                peer,
                cookie: self.cookie,
            },
            now_seconds,
        )?;
        let (lease_id, newly_acquired) = match acquisition {
            AccountAcquisition::Granted(lease_id) => (lease_id, true),
            AccountAcquisition::AlreadyOwned(lease_id) => (lease_id, false),
            AccountAcquisition::Conflict(owner_peer) => {
                println!("UDP duplicate install ID rejected peer={peer} owner={owner_peer}");
                return self.reject_login(packet, bunch, oodle, "duplicate_install_guid");
            }
        };
        let result = (|| {
            let payload_bits = payload.len() * 8;
            let reliable_sequence = self.control_reliable_sequence;
            let (bunch_data, bunch_bits) = encode_control_payload(
                self.control_name.as_ref().unwrap(),
                &payload,
                payload_bits,
                reliable_sequence,
            )?;
            let mut incoming = self.incoming.clone();
            incoming.accept(packet.header.packet_sequence, true);
            let history = incoming.outgoing_history();
            let (reply, _) = encode_connected_identity_packet(
                self.out_sequence,
                incoming.ack_sequence,
                &history,
                &bunch_data,
                bunch_bits,
            )?;
            let reply = encode_outgoing(reply, oodle)?;
            self.incoming = incoming;
            self.out_sequence = (self.out_sequence + 1) & 0x3fff;
            self.control_reliable_sequence = (reliable_sequence + 1) & 0x3ff;
            self.welcome_value = Some(welcome);
            self.welcome_sequence = Some(reliable_sequence);
            self.welcome_reply = Some(reply.clone());
            self.install_id = Some(install_id);
            self.active_lease = Some(lease_id);
            self.identity = Some(PlayerIdentity {
                client_login_id: url_option(&login.second, "OPUserID")
                    .unwrap_or_default()
                    .to_string(),
                login,
                player_id: None,
                net_guids: None,
            });
            Ok(Some(reply))
        })();
        if result.is_err() && newly_acquired {
            accounts.release(install_id, lease_id);
        }
        result
    }

    fn reject_login(
        &mut self,
        packet: &IdentityPacket,
        _bunch: &DecodedBunch,
        oodle: bool,
        reason: &str,
    ) -> Result<Option<Vec<u8>>, String> {
        let payload = encode_failure(reason)?;
        let payload_bits = payload.len() * 8;
        let reliable_sequence = self.control_reliable_sequence;
        let (bunch_data, bunch_bits) = encode_control_payload(
            self.control_name.as_ref().unwrap(),
            &payload,
            payload_bits,
            reliable_sequence,
        )?;
        let mut incoming = self.incoming.clone();
        incoming.accept(packet.header.packet_sequence, true);
        let history = incoming.outgoing_history();
        let (reply, _) = encode_connected_identity_packet(
            self.out_sequence,
            incoming.ack_sequence,
            &history,
            &bunch_data,
            bunch_bits,
        )?;
        let reply = encode_outgoing(reply, oodle)?;
        self.incoming = incoming;
        self.out_sequence = (self.out_sequence + 1) & 0x3fff;
        self.control_reliable_sequence = (reliable_sequence + 1) & 0x3ff;
        self.login_failure = Some(LoginFailureState {
            reason: reason.to_string(),
            reply: reply.clone(),
            reliable_sequence,
        });
        Ok(Some(reply))
    }

    fn queue_actor_bunches(
        &mut self,
        packet: &IdentityPacket,
        reliable_only: bool,
    ) -> Result<(), String> {
        for bunch in &packet.bunches {
            if bunch.channel_index == 0 || (reliable_only && !bunch.reliable) {
                continue;
            }
            let seed = self.actor_reliable_seed;
            let mut ready = self
                .actor_receivers
                .entry(bunch.channel_index)
                .or_insert_with(|| {
                    ReliableChannelReceiver::with_initial_sequence(bunch.channel_index, seed)
                })
                .offer(bunch.clone())?;
            let mut ready = ready.drain(..);
            while let Some(bunch) = ready.next() {
                if let Err(error) = self.dispatch_actor_bunch(bunch, packet.header.packet_sequence)
                {
                    self.ready_actor_bunches.extend(ready);
                    return Err(error);
                }
            }
        }
        Ok(())
    }

    fn dispatch_actor_bunch(
        &mut self,
        bunch: DecodedBunch,
        packet_sequence: u16,
    ) -> Result<(), String> {
        let movement_candidate = !bunch.reliable
            && !bunch.open
            && !bunch.close
            && !bunch.dormant
            && !bunch.has_exports
            && !bunch.has_must_be_mapped_guids
            && bunch.payload_bit_count > 0
            && self
                .local_pawn
                .as_ref()
                .is_some_and(|pawn| pawn.plan.config.pawn_channel == bunch.channel_index);
        if movement_candidate {
            let decoded = self
                .local_pawn
                .as_ref()
                .unwrap()
                .movement_dispatcher
                .decode_server_move_packed_bunch(&bunch);
            match decoded {
                Ok(events) => {
                    self.client_move_events.extend(events);
                    return Ok(());
                }
                Err(MovementDispatchError::Rpc { error, .. })
                    if matches!(
                        error,
                        MovementRpcDecodeError::UnexpectedHandle { .. }
                            | MovementRpcDecodeError::NonActorContent
                            | MovementRpcDecodeError::MissingPackedProperty
                            | MovementRpcDecodeError::UnexpectedActorPropertyPayload
                    ) => {}
                Err(error) => {
                    self.ready_actor_bunches.push(bunch);
                    return Err(format!("malformed ServerMovePacked: {error}"));
                }
            }
        }
        let skill_candidate = bunch.reliable
            && !bunch.open
            && !bunch.close
            && !bunch.dormant
            && !bunch.has_exports
            && !bunch.has_must_be_mapped_guids
            && bunch.payload_bit_count > 0
            && self.local_pawn.as_ref().is_some_and(|pawn| {
                pawn.plan.config.pawn_channel == bunch.channel_index
                    && pawn.plan.config.skill_component_net_guid.is_some()
            });
        if skill_candidate {
            let expected = self
                .local_pawn
                .as_ref()
                .unwrap()
                .plan
                .config
                .skill_component_net_guid
                .unwrap();
            match decode_skill_gameplay_bunch(&bunch, expected) {
                Ok(Some(events)) => {
                    self.skill_gameplay_events.extend(events);
                    return Ok(());
                }
                Ok(None) => {}
                Err(error) => {
                    self.ready_actor_bunches.push(bunch);
                    return Err(format!("malformed SkillComponent gameplay RPC: {error}"));
                }
            }
        }
        if bunch.channel_index != OP_PLAYER_CONTROLLER_ACTOR_CHANNEL_INDEX || !bunch.reliable {
            self.ready_actor_bunches.push(bunch);
            return Ok(());
        }
        match decode_client_rpc_bunch(&bunch) {
            Ok(Some(events)) => {
                for event in events {
                    let mut queue_event = true;
                    match &event {
                        ClientRpcEvent::ClientHello(params) => {
                            if self.had_server_revision_check.is_none() {
                                let reliable_sequence =
                                    bunch.reliable_sequence.ok_or_else(|| {
                                        "ClientHello is missing its reliable channel sequence"
                                            .to_string()
                                    })?;
                                self.had_server_revision_check =
                                    Some(HadServerRevisionCheckState::new(
                                        packet_sequence,
                                        reliable_sequence,
                                    ));
                            }
                            self.client_hello = Some(params.clone());
                        }
                        ClientRpcEvent::ClientSyncId(params) => {
                            self.client_sync_id = Some(params.clone());
                        }
                        ClientRpcEvent::JoinBattle(params) => {
                            self.join_battle = Some(params.clone());
                        }
                        ClientRpcEvent::SelectHero(params) => {
                            self.apply_client_hero(params)?;
                        }
                        ClientRpcEvent::SelectHeroSkin(params) => {
                            self.apply_client_hero_skin(params)?;
                        }
                        ClientRpcEvent::SelectPlayerSpell(_) => {}
                        ClientRpcEvent::PossessToMyCharacterInternal => {
                            self.possess_to_my_character_requested = true;
                        }
                        ClientRpcEvent::ServerAcknowledgePossession(params) => {
                            if let Some(pawn) = &mut self.local_pawn {
                                if bunch.channel_index != pawn.plan.config.player_controller_channel
                                {
                                    return Err(
                                        "ServerAcknowledgePossession arrived outside the planned PC channel"
                                            .into(),
                                    );
                                }
                                let expected =
                                    NetObjectReference::mapped(pawn.plan.config.actor_net_guid);
                                if params.pawn.as_ref() != Some(&expected) {
                                    return Err(
                                        "ServerAcknowledgePossession does not reference the planned Pawn"
                                            .into(),
                                    );
                                }
                                pawn.acknowledged = true;
                            }
                            self.server_acknowledge_possession = Some(params.clone());
                        }
                        ClientRpcEvent::PcGameplay(rpc) if is_inventory_gameplay_rpc(rpc) => {
                            self.process_inventory_gameplay_rpc(rpc)?;
                            queue_event = false;
                        }
                        ClientRpcEvent::PcGameplay(_) => {}
                    }
                    if queue_event {
                        self.client_rpc_events.push_back(event);
                    }
                }
                Ok(())
            }
            Ok(None) => {
                self.ready_actor_bunches.push(bunch);
                Ok(())
            }
            Err(error) => {
                let sequence = bunch.reliable_sequence;
                self.ready_actor_bunches.push(bunch);
                Err(format!(
                    "malformed client RPC on channel {}, reliable sequence {sequence:?}: {error}",
                    OP_PLAYER_CONTROLLER_ACTOR_CHANNEL_INDEX
                ))
            }
        }
    }

    fn handle_post_welcome(
        &mut self,
        packet: &IdentityPacket,
        oodle: bool,
        now_seconds: f64,
        player_ids: &mut PlayerIdAllocator,
    ) -> Result<Option<Vec<u8>>, String> {
        if self.welcome_reply.is_none() {
            return Ok(None);
        }
        self.unacked_remote_datagrams.retain(|datagram| {
            !datagram
                .packet_sequences
                .iter()
                .any(|sequence| packet_acknowledged(&packet.header, *sequence))
        });
        if packet.bunches.iter().any(|bunch| {
            bunch.channel_index == 0
                && bunch.reliable
                && bunch.close
                && bunch.control_name == self.control_name
        }) {
            self.disconnect_requested = true;
        }
        let pending_join = !self.joined
            && packet.bunches.iter().any(|bunch| {
                bunch.channel_index == 0
                    && bunch.reliable
                    && bunch.control_name == self.control_name
                    && decode_join(&bunch.payload, bunch.payload_bit_count).is_ok()
            });
        let already_received = self.incoming.has_received(packet.header.packet_sequence);
        if !self.incoming.is_newer(packet.header.packet_sequence) && !pending_join {
            self.queue_actor_bunches(packet, true)?;
            if let Some(state) = &self.had_server_revision_check {
                if state.reply_packet_sequence == Some(packet.header.packet_sequence) {
                    self.last_outgoing_seconds = Some(now_seconds);
                    return Ok(state.reply.clone());
                }
            }
            if self.post_welcome_request_sequence == Some(packet.header.packet_sequence) {
                self.last_outgoing_seconds = Some(now_seconds);
                return Ok(self.post_welcome_reply.clone());
            }
            if !already_received && self.incoming.is_tracked_late(packet.header.packet_sequence) {
                let mut incoming = self.incoming.clone();
                incoming.accept(packet.header.packet_sequence, true);
                let history = incoming.outgoing_history();
                let (reply, _) = encode_connected_identity_packet(
                    self.out_sequence,
                    incoming.ack_sequence,
                    &history,
                    &[],
                    0,
                )?;
                let reply = encode_outgoing(reply, oodle)?;
                self.incoming = incoming;
                self.out_sequence = (self.out_sequence + 1) & 0x3fff;
                self.post_welcome_request_sequence = Some(packet.header.packet_sequence);
                self.post_welcome_reply = Some(reply.clone());
                self.last_outgoing_seconds = Some(now_seconds);
                return Ok(Some(reply));
            }
            return Ok(None);
        }

        let mut join_received = false;
        let mut received_netspeed = None;
        for bunch in &packet.bunches {
            if bunch.channel_index != 0
                || !bunch.reliable
                || bunch.control_name != self.control_name
            {
                continue;
            }
            if let Ok((speed, _)) = decode_netspeed(&bunch.payload, bunch.payload_bit_count) {
                received_netspeed = Some(speed);
            }
            if decode_join(&bunch.payload, bunch.payload_bit_count).is_ok() {
                join_received = true;
            }
        }

        let player_id = if join_received {
            let identity = self
                .identity
                .as_ref()
                .ok_or_else(|| "NMT_Join arrived without a stored NMT_Login".to_string())?;
            Some(identity.player_id.unwrap_or(player_ids.next))
        } else {
            None
        };
        let player_net_guids = if join_received {
            let identity = self.identity.as_ref().unwrap();
            Some(match identity.net_guids {
                Some(net_guids) => net_guids,
                None => player_ids.net_guids_for(player_id.unwrap())?,
            })
        } else {
            None
        };
        let round_handler_enabled = self
            .match_directive
            .as_ref()
            .is_some_and(|directive| directive.match_type().is_vs_ai());
        let actor_bunches = if join_received && self.map_name.as_deref() == Some("LV_Agolith_P") {
            if let Some(bunches) = &self.initial_actor_bunches {
                Some(bunches.clone())
            } else {
                let mut identity = self.identity.as_ref().unwrap().clone();
                identity.player_id = player_id;
                identity.net_guids = player_net_guids;
                let reliable_sequence = (u32::from(initial_out_sequence(&self.cookie)) + 1) & 0x3ff;
                Some(encode_initial_actor_bunches(
                    &identity,
                    reliable_sequence,
                    self.hero_selection.as_ref(),
                    &self.remote_actors,
                    &self.remote_bots,
                    round_handler_enabled,
                )?)
            }
        } else {
            None
        };
        if join_received
            && actor_bunches.is_some()
            && round_handler_enabled
            && self.round_replication.is_none()
        {
            let open_sequence = (u32::from(initial_out_sequence(&self.cookie)) + 1) & 0x3ff;
            self.round_replication = Some(RoundReplication::new(
                ROUND_HANDLER_COMPONENT_NET_GUID,
                open_sequence,
            )?);
        }
        let retransmit_had = actor_bunches.is_none() && self.is_had_client_hello_retry(packet);

        let mut incoming = self.incoming.clone();
        incoming.accept(packet.header.packet_sequence, true);
        let history = incoming.outgoing_history();
        let (mut reply, pending) = if let Some(bunches) = actor_bunches.as_deref() {
            let (reply, consumed) = encode_initial_actor_plan(
                self.out_sequence,
                incoming.ack_sequence,
                &history,
                bunches,
                oodle,
            )?;
            (reply, bunches[consumed..].to_vec())
        } else {
            let (reply, _) = encode_connected_identity_packet(
                self.out_sequence,
                incoming.ack_sequence,
                &history,
                &[],
                0,
            )?;
            (encode_outgoing(reply, oodle)?, Vec::new())
        };

        if join_received
            && actor_bunches.is_some()
            && self.next_player_state_reliable_sequence.is_none()
            && self.next_player_controller_reliable_sequence.is_none()
        {
            let open_sequence = (u32::from(initial_out_sequence(&self.cookie)) + 1) & 0x3ff;
            self.next_player_controller_reliable_sequence = Some((open_sequence + 1) & 0x3ff);
            let consumed = if self.hero_selection.is_some() { 3 } else { 1 };
            self.next_player_state_reliable_sequence = Some((open_sequence + consumed) & 0x3ff);
        }
        self.queue_actor_bunches(packet, false)?;
        if let Some(speed) = received_netspeed {
            self.netspeed = Some(speed);
        }
        if join_received {
            let identity = self.identity.as_mut().unwrap();
            if identity.player_id.is_none() {
                let (allocated, allocated_net_guids) = player_ids.allocate()?;
                debug_assert_eq!(Some(allocated), player_id);
                debug_assert_eq!(Some(allocated_net_guids), player_net_guids);
                identity.player_id = Some(allocated);
                identity.net_guids = Some(allocated_net_guids);
            }
            self.joined = true;
            self.pending_initial_actor_bunches = pending.into_iter().collect();
        }
        if actor_bunches.is_none()
            && self.pending_initial_actor_bunches.is_empty()
            && (retransmit_had || self.had_response_pending())
        {
            reply = self.encode_had_response(
                self.out_sequence,
                incoming.ack_sequence,
                &history,
                oodle,
                packet.header.packet_sequence,
            )?;
        }
        if let Some(bunches) = actor_bunches {
            self.initial_actor_bunches = Some(bunches);
        }
        self.incoming = incoming;
        self.out_sequence = (self.out_sequence + 1) & 0x3fff;
        self.post_welcome_request_sequence = Some(packet.header.packet_sequence);
        self.last_outgoing_seconds = Some(now_seconds);
        self.post_welcome_reply = Some(reply.clone());
        Ok(Some(reply))
    }
}

fn karma_slot_names(slots: [u32; 2]) -> Vec<NetworkName> {
    if slots == EMPTY_KARMA_SLOTS {
        return Vec::new();
    }
    slots
        .into_iter()
        .map(|spell_id| {
            if spell_id == 0 {
                NetworkName::Mapped(0)
            } else {
                NetworkName::Unmapped {
                    name: spell_id.to_string(),
                    number: 0,
                }
            }
        })
        .collect()
}

fn karma_network_name_id(name: &NetworkName) -> Result<u32, String> {
    let NetworkName::Unmapped { name, number: 0 } = name else {
        return Err("SelectPlayerSpell requires an unmapped numeric SpellID FName".into());
    };
    let spell_id = name
        .parse::<u32>()
        .map_err(|_| "SelectPlayerSpell SpellID is not an unsigned decimal ID".to_string())?;
    if spell_id.to_string() != *name {
        return Err("SelectPlayerSpell SpellID is not its canonical decimal FName".into());
    }
    Ok(spell_id)
}

fn network_name_present(name: &NetworkName) -> bool {
    match name {
        NetworkName::Mapped(index) => *index != 0,
        NetworkName::Unmapped { name, .. } => !name.is_empty(),
    }
}

fn network_name_is_number(name: &NetworkName, expected: u32) -> bool {
    match name {
        NetworkName::Unmapped { name, number: 0 } => name.parse::<u32>() == Ok(expected),
        _ => false,
    }
}

fn default_base_skin_name(hero_id: &NetworkName) -> Option<NetworkName> {
    let NetworkName::Unmapped { name, number: 0 } = hero_id else {
        return None;
    };
    let hero_id = name.parse::<i64>().ok()?;
    let skin_id = crate::rooms::owned_hero_base_skin_id(hero_id)?;
    Some(NetworkName::Unmapped {
        name: skin_id.to_string(),
        number: 0,
    })
}

fn packet_acknowledged(header: &PacketHeader, sequence: u16) -> bool {
    let distance = usize::from(header.ack_sequence.wrapping_sub(sequence) & 0x3fff);
    if distance >= 0x2000 || distance >= header.history.len() * 32 {
        return false;
    }
    header.history[distance / 32] & (1 << (distance % 32)) != 0
}

fn player_info_for_bot(bot: &BotPlayerStateSnapshot) -> PlayerInfoForRejoinedUser {
    PlayerInfoForRejoinedUser {
        player_state: NetObjectReference::mapped(bot.net_guid),
        hero_id: bot.hero_id.clone(),
        hero_skin_id: bot.hero_skin_id.clone(),
        player_name: String::new(),
        player_bot_name: NetText::FromString(bot.player_bot_name.clone()),
        spell_ids: Vec::new(),
    }
}

fn player_info_for_snapshot(
    player: &RemotePlayer,
    karma_slots: [u32; 2],
) -> Result<(u32, PlayerInfoForRejoinedUser), String> {
    let player_id = player
        .identity
        .player_id
        .ok_or_else(|| "shared PlayerState is missing PlayerId".to_string())?;
    let player_state = player
        .identity
        .net_guids
        .map(|net_guids| net_guids.player_state)
        .ok_or_else(|| "shared PlayerState is missing its NetGUID".to_string())?;
    let (hero_id, hero_skin_id) = player
        .selection
        .as_ref()
        .map(|selection| {
            (
                selection.hero.hero_id.clone(),
                selection.skin.skin_id.clone(),
            )
        })
        .unwrap_or((NetworkName::Mapped(0), NetworkName::Mapped(0)));
    Ok((
        player_id,
        PlayerInfoForRejoinedUser {
            player_state: NetObjectReference::mapped(player_state),
            hero_id,
            hero_skin_id,
            spell_ids: karma_slot_names(karma_slots),
            ..PlayerInfoForRejoinedUser::default()
        },
    ))
}

fn encode_initial_actor_plan(
    out_sequence: u16,
    ack_sequence: u16,
    history: &[u32],
    bunches: &[(Vec<u8>, usize)],
    oodle: bool,
) -> Result<(Vec<u8>, usize), String> {
    let maximum_history = [0_u32; MAX_ACK_HISTORY_ENTRIES];
    for (index, bunch) in bunches.iter().enumerate() {
        let datagram = encode_initial_actor_datagram(
            0,
            0,
            &maximum_history,
            std::slice::from_ref(bunch),
            oodle,
        )?;
        if datagram.len() > MAX_INITIAL_DATAGRAM_BYTES {
            return Err(format!(
                "initial actor bunch {index} requires {} bytes with the maximum ACK history and {} framing; the limit is {MAX_INITIAL_DATAGRAM_BYTES} bytes",
                datagram.len(),
                if oodle {
                    "Oodle uncompressed"
                } else {
                    "identity"
                },
            ));
        }
    }

    let mut offset = 0;
    let mut datagram_index = 0_u16;
    let mut first = None;
    while offset < bunches.len() {
        let (reply, consumed) = encode_initial_actor_prefix(
            out_sequence.wrapping_add(datagram_index) & 0x3fff,
            ack_sequence,
            history,
            &bunches[offset..],
            oodle,
        )?;
        if first.is_none() {
            first = Some((reply, consumed));
        }
        offset += consumed;
        datagram_index = datagram_index.wrapping_add(1);
    }
    first.ok_or_else(|| "initial actor bunch plan is empty".to_string())
}

fn encode_initial_actor_prefix(
    out_sequence: u16,
    ack_sequence: u16,
    history: &[u32],
    bunches: &[(Vec<u8>, usize)],
    oodle: bool,
) -> Result<(Vec<u8>, usize), String> {
    let mut accepted = None;
    let mut first_oversize = None;
    for consumed in 1..=bunches.len() {
        let reply = encode_initial_actor_datagram(
            out_sequence,
            ack_sequence,
            history,
            &bunches[..consumed],
            oodle,
        )?;
        if reply.len() <= MAX_INITIAL_DATAGRAM_BYTES {
            accepted = Some((reply, consumed));
        } else {
            if consumed == 1 {
                first_oversize = Some(reply.len());
            }
            break;
        }
    }
    accepted.ok_or_else(|| {
        format!(
            "initial actor bunch cannot fit in a {MAX_INITIAL_DATAGRAM_BYTES}-byte datagram including its header and {} framing{}",
            if oodle { "Oodle uncompressed" } else { "identity" },
            first_oversize
                .map(|size| format!("; encoded size is {size} bytes"))
                .unwrap_or_default(),
        )
    })
}

fn encode_remote_actor_prefix(
    out_sequence: u16,
    ack_sequence: u16,
    history: &[u32],
    bunches: &[(Vec<u8>, usize)],
    oodle: bool,
) -> Result<(Vec<u8>, usize), String> {
    let maximum_history = [0_u32; MAX_ACK_HISTORY_ENTRIES];
    let mut consumed = 0;
    for count in 1..=bunches.len() {
        let probe =
            encode_initial_actor_datagram(0, 0, &maximum_history, &bunches[..count], oodle)?;
        if probe.len() > MAX_INITIAL_DATAGRAM_BYTES {
            break;
        }
        consumed = count;
    }
    if consumed == 0 {
        return Err(format!(
            "remote actor bunch cannot fit in a {MAX_INITIAL_DATAGRAM_BYTES}-byte datagram with the maximum ACK history"
        ));
    }
    let reply = encode_initial_actor_datagram(
        out_sequence,
        ack_sequence,
        history,
        &bunches[..consumed],
        oodle,
    )?;
    Ok((reply, consumed))
}

fn encode_initial_actor_datagram(
    out_sequence: u16,
    ack_sequence: u16,
    history: &[u32],
    bunches: &[(Vec<u8>, usize)],
    oodle: bool,
) -> Result<Vec<u8>, String> {
    let parts = bunches
        .iter()
        .map(|(data, bits)| (data.as_slice(), *bits))
        .collect::<Vec<_>>();
    let (bunch_data, bunch_bits) = concatenate_bitstreams(&parts)?;
    let (identity, _) = encode_connected_identity_packet(
        out_sequence,
        ack_sequence,
        history,
        &bunch_data,
        bunch_bits,
    )?;
    encode_outgoing(identity, oodle)
}

fn static_path_reference(
    net_guid: u32,
    outer: Option<NetObjectReference>,
    path: &str,
) -> NetObjectReference {
    NetObjectReference {
        net_guid,
        flags: 1,
        outer: outer.map(Box::new),
        path: path.to_string(),
        network_checksum: None,
    }
}

fn level_reference() -> NetObjectReference {
    let package = static_path_reference(
        9,
        Some(NetObjectReference::mapped(0)),
        "/Game/Maps/Agolith/LV_Agolith_P",
    );
    let world = static_path_reference(7, Some(package), "LV_Agolith_P");
    static_path_reference(5, Some(world), "PersistentLevel")
}

fn world_settings_reference() -> NetObjectReference {
    static_path_reference(3, Some(level_reference()), "WorldSettings")
}

fn class_reference(
    class_guid: u32,
    package_guid: u32,
    package_path: &str,
    class_name: &str,
) -> NetObjectReference {
    let package = static_path_reference(
        package_guid,
        Some(NetObjectReference::mapped(0)),
        package_path,
    );
    static_path_reference(class_guid, Some(package), class_name)
}

fn encode_dynamic_actor_bunch(
    channel_index: u32,
    actor_guid: u32,
    level_guid: u32,
    class_guid: u32,
    mappings: &[NetObjectReference],
    reliable_sequence: u32,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bits) =
        encode_dynamic_actor_open_payload(mappings, actor_guid, level_guid, class_guid)?;
    encode_unmapped_reliable_actor_open_bunch_on_channel_with_exports(
        &payload,
        payload_bits,
        channel_index,
        reliable_sequence,
        1024,
    )
}

fn encode_mapped_dynamic_actor_bunch(
    channel_index: u32,
    actor_guid: u32,
    level_guid: u32,
    class_guid: u32,
    reliable_sequence: u32,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bits) =
        encode_mapped_dynamic_actor_open_payload(actor_guid, level_guid, class_guid)?;
    encode_unmapped_reliable_actor_open_bunch_on_channel(
        &payload,
        payload_bits,
        channel_index,
        reliable_sequence,
        1024,
    )
}

fn encode_world_settings_bunch(
    channel_index: u32,
    reliable_sequence: u32,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bits) =
        encode_existing_actor_open_payload(&[world_settings_reference()], 3)?;
    encode_unmapped_reliable_actor_open_bunch_on_channel_with_exports(
        &payload,
        payload_bits,
        channel_index,
        reliable_sequence,
        1024,
    )
}

fn encode_initial_actor_bunches(
    identity: &PlayerIdentity,
    reliable_sequence: u32,
    selection: Option<&HeroSelection>,
    remote_actors: &[RemoteActor],
    remote_bots: &[RemoteBot],
    include_round_handler: bool,
) -> Result<Vec<(Vec<u8>, usize)>, String> {
    let net_guids = identity
        .net_guids
        .ok_or_else(|| "initial actor plan requires player NetGUIDs".to_string())?;
    let player_controller_class = class_reference(
        15,
        17,
        "/Game/InGame/Core/PlayerController/OP_PlayerControllerBP",
        "OP_PlayerControllerBP_C",
    );
    let player_controller = encode_dynamic_actor_bunch(
        OP_PLAYER_CONTROLLER_ACTOR_CHANNEL_INDEX,
        net_guids.controller,
        5,
        15,
        &[level_reference(), player_controller_class],
        reliable_sequence,
    )?;
    let game_state_class = class_reference(
        11,
        13,
        "/Game/InGame/Core/GameMode/OP_GameStateBP_NewAgora",
        "OP_GameStateBP_NewAgora_C",
    );
    let mut game_state_mappings = vec![game_state_class];
    if include_round_handler {
        game_state_mappings.push(round_handler_component_export(
            2,
            ROUND_HANDLER_COMPONENT_NET_GUID,
        )?);
    }
    let game_state = encode_dynamic_actor_bunch(
        GAME_STATE_ACTOR_CHANNEL_INDEX,
        2,
        5,
        11,
        &game_state_mappings,
        reliable_sequence,
    )?;
    let world_settings = encode_world_settings_bunch(4, reliable_sequence)?;
    let player_state_class = class_reference(
        19,
        21,
        "/Game/InGame/Core/GameMode/OP_PlayerStateBP",
        "OP_PlayerStateBP_C",
    );
    let player_state = encode_dynamic_actor_bunch(
        PLAYER_STATE_ACTOR_CHANNEL_INDEX,
        net_guids.player_state,
        5,
        19,
        &[player_state_class],
        reliable_sequence,
    )?;
    let player_state_owner = encode_actor_owner_link_bunch(
        net_guids.controller,
        PLAYER_STATE_ACTOR_CHANNEL_INDEX,
        1024,
    )?;
    let player_state_fields = encode_player_state_fields_bunch(
        &PlayerStateReplicationFields {
            player_id: Some(identity.player_id.ok_or_else(|| {
                "PlayerState replication requires an assigned PlayerId".to_string()
            })?),
            unique_id: Some(identity.login.unique_id.clone()),
        },
        1024,
    )?;
    let player_state_link = encode_controller_player_state_link_bunch(
        net_guids.player_state,
        OP_PLAYER_CONTROLLER_ACTOR_CHANNEL_INDEX,
        1024,
    )?;
    let mut bunches = vec![
        player_controller,
        game_state,
        world_settings,
        player_state,
        player_state_owner,
        player_state_fields,
        player_state_link,
    ];
    if let Some(selection) = selection {
        bunches.push(encode_set_selected_hero_bunch(
            &selection.hero,
            (reliable_sequence + 1) & 0x3ff,
            1024,
        )?);
        bunches.push(encode_set_selected_hero_skin_bunch(
            &selection.skin,
            (reliable_sequence + 2) & 0x3ff,
            1024,
        )?);
    }
    for remote in remote_actors.iter().filter(|remote| remote.active) {
        bunches.extend(encode_remote_actor_bunches(remote, reliable_sequence)?);
    }
    for bot in remote_bots {
        bunches.extend(
            bot.plan
                .steps
                .iter()
                .map(|step| (step.bunch.clone(), step.bunch_bit_count)),
        );
    }
    Ok(bunches)
}

fn encode_remote_actor_bunches(
    remote: &RemoteActor,
    reliable_sequence: u32,
) -> Result<Vec<(Vec<u8>, usize)>, String> {
    let identity = &remote.player.identity;
    let net_guids = identity
        .net_guids
        .ok_or_else(|| "remote actor plan requires player NetGUIDs".to_string())?;
    let player_controller = encode_mapped_dynamic_actor_bunch(
        remote.controller_channel,
        net_guids.controller,
        5,
        15,
        reliable_sequence,
    )?;
    let player_state = encode_mapped_dynamic_actor_bunch(
        remote.player_state_channel,
        net_guids.player_state,
        5,
        19,
        reliable_sequence,
    )?;
    let player_state_owner =
        encode_actor_owner_link_bunch(net_guids.controller, remote.player_state_channel, 1024)?;
    let player_state_fields = encode_player_state_fields_bunch_on_channel(
        &PlayerStateReplicationFields {
            player_id: Some(identity.player_id.ok_or_else(|| {
                "remote PlayerState replication requires an assigned PlayerId".to_string()
            })?),
            unique_id: Some(identity.login.unique_id.clone()),
        },
        remote.player_state_channel,
        1024,
    )?;
    let player_state_link = encode_controller_player_state_link_bunch(
        net_guids.player_state,
        remote.controller_channel,
        1024,
    )?;
    let mut bunches = vec![
        player_controller,
        player_state,
        player_state_owner,
        player_state_fields,
        player_state_link,
    ];
    if let Some(selection) = &remote.player.selection {
        bunches.push(encode_set_selected_hero_bunch_on_channel(
            &selection.hero,
            remote.player_state_channel,
            (reliable_sequence + 1) & 0x3ff,
            1024,
        )?);
        bunches.push(encode_set_selected_hero_skin_bunch_on_channel(
            &selection.skin,
            remote.player_state_channel,
            (reliable_sequence + 2) & 0x3ff,
            1024,
        )?);
    }
    if remote.karma_slots != EMPTY_KARMA_SLOTS {
        let karma_sequence_offset = if remote.player.selection.is_some() {
            3
        } else {
            1
        };
        bunches.push(encode_send_selected_spell_info_bunch_on_channel(
            &karma_slot_names(remote.karma_slots),
            remote.player_state_channel,
            (reliable_sequence + karma_sequence_offset) & 0x3ff,
            1024,
        )?);
    }
    if let Some(pawn) = &remote.player.pawn {
        let pawn_channel = remote
            .pawn_channel
            .ok_or_else(|| "remote Pawn is missing its ActorChannel".to_string())?;
        bunches.extend(encode_remote_pawn_bunches(
            remote,
            pawn,
            pawn_channel,
            reliable_sequence,
        )?);
    }
    Ok(bunches)
}

fn encode_remote_pawn_bunches(
    remote: &RemoteActor,
    pawn: &PawnSnapshot,
    pawn_channel: u32,
    reliable_sequence: u32,
) -> Result<Vec<(Vec<u8>, usize)>, String> {
    let net_guids = remote
        .player
        .identity
        .net_guids
        .ok_or_else(|| "remote Pawn plan requires player NetGUIDs".to_string())?;
    let runtime = hero_skin_runtime_by_local_net_guids(
        pawn.hero_id,
        pawn.class_net_guid,
        pawn.package_net_guid,
    )
    .ok_or_else(|| {
        format!(
            "unknown remote Pawn hero/skin class for hero {}",
            pawn.hero_id
        )
    })?;
    let mut config =
        hero_skin_pawn_plan_config(pawn.actor_net_guid, pawn.hero_id, runtime.skin_id())?;
    config.skill_component_net_guid = pawn.skill_component_net_guid;
    config.inventory_manager_net_guid = pawn.inventory_manager_net_guid;
    config.player_controller_net_guid = net_guids.controller;
    config.player_state_net_guid = net_guids.player_state;
    config.pawn_channel = pawn_channel;
    config.player_controller_channel = remote.controller_channel;
    config.player_state_channel = remote.player_state_channel;
    config.pawn_open_sequence = reliable_sequence;
    config.client_restart_sequence = reliable_sequence;
    let plan = pawn_plan_for_hero_skin(config, pawn.hero_id, runtime.skin_id(), pawn.transform)?;
    // A proxy carries the replicated possession links; owner-directed RPCs remain local-only.
    Ok(plan
        .steps
        .iter()
        .filter(|step| {
            matches!(
                step.kind,
                PawnPlanStepKind::OpenPawn
                    | PawnPlanStepKind::PawnOwner
                    | PawnPlanStepKind::PawnPlayerState
                    | PawnPlanStepKind::PawnController
                    | PawnPlanStepKind::ControllerPawn
                    | PawnPlanStepKind::PlayerStateControllingCharacter
            )
        })
        .map(|step| (step.bunch.clone(), step.bunch_bit_count))
        .collect())
}

fn encode_remote_actor_close_bunches(
    remote: &RemoteActor,
    reliable_sequence: u32,
) -> Result<Vec<(Vec<u8>, usize)>, String> {
    let player_state_sequence = remote.next_player_state_reliable_sequence;
    let controller_sequence = (reliable_sequence + 1) & 0x3ff;
    let mut bunches = Vec::with_capacity(3);
    if remote.player.pawn.is_some() {
        let pawn_channel = remote
            .pawn_channel
            .ok_or_else(|| "remote Pawn close is missing its ActorChannel".to_string())?;
        bunches.push(encode_unmapped_reliable_actor_close_bunch_on_channel(
            pawn_channel,
            0,
            controller_sequence,
            1024,
        )?);
    }
    bunches.extend([
        encode_unmapped_reliable_actor_close_bunch_on_channel(
            remote.player_state_channel,
            0,
            player_state_sequence,
            1024,
        )?,
        encode_unmapped_reliable_actor_close_bunch_on_channel(
            remote.controller_channel,
            0,
            controller_sequence,
            1024,
        )?,
    ]);
    Ok(bunches)
}

fn initial_out_sequence(cookie: &[u8; 20]) -> u16 {
    u16::from_le_bytes([cookie[0], cookie[1]]) & 0x3fff
}

fn encode_outgoing(identity: Vec<u8>, oodle: bool) -> Result<Vec<u8>, String> {
    if oodle {
        encode_oodle_uncompressed_packet(&identity, 0)
    } else {
        Ok(identity)
    }
}

fn encode_control_payload(
    name: &NetworkName,
    payload: &[u8],
    payload_bits: usize,
    reliable_sequence: u32,
) -> Result<(Vec<u8>, usize), String> {
    match name {
        NetworkName::Mapped(index) => {
            encode_reliable_control_bunch(payload, payload_bits, *index, reliable_sequence, 1024)
        }
        NetworkName::Unmapped { number, .. } => encode_unmapped_reliable_control_bunch(
            payload,
            payload_bits,
            *number,
            reliable_sequence,
            1024,
        ),
    }
}

fn decode_skill_gameplay_bunch(
    bunch: &DecodedBunch,
    expected_component: u32,
) -> Result<Option<Vec<SkillGameplayEvent>>, String> {
    if bunch.open
        || bunch.close
        || bunch.has_exports
        || bunch.has_must_be_mapped_guids
        || bunch.payload_bit_count == 0
        || bunch.payload_bit_count > bunch.payload.len() * 8
    {
        return Ok(None);
    }
    let mut offset = 0;
    let mut events = Vec::new();
    let mut fully_supported = true;
    for block_index in 0..MAX_CLIENT_RPC_CONTENT_BLOCKS {
        if offset == bunch.payload_bit_count {
            break;
        }
        let remaining_bits = bunch.payload_bit_count - offset;
        let remaining = bitstream_suffix(&bunch.payload, offset, remaining_bits);
        let (block, consumed) =
            match decode_actor_content_block(&remaining, remaining_bits, false, false) {
                Ok(decoded) => decoded,
                Err(_) => {
                    fully_supported = false;
                    break;
                }
            };
        if consumed == 0 || consumed > remaining_bits {
            fully_supported = false;
            break;
        }
        offset += consumed;
        if block.has_property_payload || !matches!(&block.object, ActorContentObject::Object { .. })
        {
            fully_supported = false;
            continue;
        }
        let content = bitstream_suffix(&remaining, 0, consumed);
        let (component_net_guid, rpc) = SkillGameplayRpc::decode_content(&content, consumed)
            .map_err(|error| format!("SkillComponent block {block_index}: {error}"))?;
        if component_net_guid != expected_component {
            return Err(format!(
                "SkillComponent block {block_index} targets {component_net_guid}, expected {expected_component}"
            ));
        }
        events.push(SkillGameplayEvent {
            component_net_guid,
            rpc,
        });
    }
    if fully_supported && offset == bunch.payload_bit_count && !events.is_empty() {
        Ok(Some(events))
    } else {
        Ok(None)
    }
}

fn decode_client_rpc_bunch(bunch: &DecodedBunch) -> Result<Option<Vec<ClientRpcEvent>>, String> {
    if bunch.open
        || bunch.close
        || bunch.has_exports
        || bunch.has_must_be_mapped_guids
        || bunch.payload_bit_count == 0
        || bunch.payload_bit_count > bunch.payload.len() * 8
    {
        return Ok(None);
    }

    let mut offset = 0;
    let mut events = Vec::new();
    let mut fully_supported = true;
    for block_index in 0..MAX_CLIENT_RPC_CONTENT_BLOCKS {
        if offset == bunch.payload_bit_count {
            break;
        }
        let remaining_bits = bunch.payload_bit_count - offset;
        let remaining = bitstream_suffix(&bunch.payload, offset, remaining_bits);
        let (block, consumed) =
            match decode_actor_content_block(&remaining, remaining_bits, false, false) {
                Ok(decoded) => decoded,
                Err(_) => {
                    fully_supported = false;
                    break;
                }
            };
        if consumed == 0 || consumed > remaining_bits {
            fully_supported = false;
            break;
        }
        offset += consumed;

        if block.has_property_payload || block.object != ActorContentObject::Actor {
            fully_supported = false;
            continue;
        }
        let Ok((handle, _)) = decode_bounded_int(
            &block.payload,
            block.payload_bit_count,
            OP_PLAYER_CONTROLLER_SERIALIZE_INT_MAX,
        ) else {
            fully_supported = false;
            continue;
        };
        let rpc_name = match handle {
            CLIENT_HELLO_HANDLE => "ClientHello",
            CLIENT_SYNC_ID_HANDLE => "ClientSyncID",
            JOIN_BATTLE_HANDLE => "JoinBattle",
            SELECT_HERO_HANDLE => "SelectHero",
            SELECT_HERO_SKIN_HANDLE => "SelectHeroSkin",
            SELECT_PLAYER_SPELL_HANDLE => "SelectPlayerSpell",
            POSSESS_TO_MY_CHARACTER_INTERNAL_HANDLE => "PossessToMyCharacter_Internal",
            SERVER_ACKNOWLEDGE_POSSESSION_HANDLE => "ServerAcknowledgePossession",
            AUTO_LEARN_SKILL_HANDLE => "AutoLearnSkill",
            BUY_ITEM_HANDLE => "BuyItem",
            COMBINE_ITEM_HANDLE => "CombineItem",
            LEARN_SKILL_HANDLE => "LearnSkill",
            REQUEST_SWAP_ITEM_HANDLE => "RequestSwapItem",
            SELL_ITEM_HANDLE => "SellItem",
            SHOP_ITEM_UNDO_HANDLE => "ShopItemUndo",
            TRY_GET_TARGET_STAT_INFOS_HANDLE => "TryGetTargetStatInfos",
            _ => {
                fully_supported = false;
                continue;
            }
        };
        let (command, command_consumed) = decode_replication_command(
            &block.payload,
            block.payload_bit_count,
            OP_PLAYER_CONTROLLER_SERIALIZE_INT_MAX,
        )
        .map_err(|error| format!("{rpc_name} block {block_index}: {error}"))?;
        if command_consumed != block.payload_bit_count {
            return Err(format!(
                "{rpc_name} block {block_index} has {} trailing command bits",
                block.payload_bit_count - command_consumed
            ));
        }

        match handle {
            CLIENT_HELLO_HANDLE => {
                let (params, parameter_bits) =
                    decode_client_hello_params(&command.payload, command.payload_bit_count)
                        .map_err(|error| {
                            format!("ClientHello block {block_index} parameters: {error}")
                        })?;
                if parameter_bits != command.payload_bit_count {
                    return Err(format!(
                        "ClientHello block {block_index} has trailing parameter bits"
                    ));
                }
                events.push(ClientRpcEvent::ClientHello(params));
            }
            CLIENT_SYNC_ID_HANDLE => {
                let (params, parameter_bits) =
                    decode_client_sync_id_params(&command.payload, command.payload_bit_count)
                        .map_err(|error| {
                            format!("ClientSyncID block {block_index} parameters: {error}")
                        })?;
                if parameter_bits != command.payload_bit_count {
                    return Err(format!(
                        "ClientSyncID block {block_index} has trailing parameter bits"
                    ));
                }
                events.push(ClientRpcEvent::ClientSyncId(params));
            }
            JOIN_BATTLE_HANDLE => {
                let (params, parameter_bits) =
                    decode_join_battle_params(&command.payload, command.payload_bit_count)
                        .map_err(|error| {
                            format!("JoinBattle block {block_index} parameters: {error}")
                        })?;
                if parameter_bits != command.payload_bit_count {
                    return Err(format!(
                        "JoinBattle block {block_index} has trailing parameter bits"
                    ));
                }
                events.push(ClientRpcEvent::JoinBattle(params));
            }
            SELECT_HERO_HANDLE => {
                let (params, parameter_bits) =
                    decode_set_selected_hero_params(&command.payload, command.payload_bit_count)
                        .map_err(|error| {
                            format!("SelectHero block {block_index} parameters: {error}")
                        })?;
                if parameter_bits != command.payload_bit_count {
                    return Err(format!(
                        "SelectHero block {block_index} has trailing parameter bits"
                    ));
                }
                events.push(ClientRpcEvent::SelectHero(params));
            }
            SELECT_HERO_SKIN_HANDLE => {
                let (params, parameter_bits) = decode_set_selected_hero_skin_params(
                    &command.payload,
                    command.payload_bit_count,
                )
                .map_err(|error| {
                    format!("SelectHeroSkin block {block_index} parameters: {error}")
                })?;
                if parameter_bits != command.payload_bit_count {
                    return Err(format!(
                        "SelectHeroSkin block {block_index} has trailing parameter bits"
                    ));
                }
                events.push(ClientRpcEvent::SelectHeroSkin(params));
            }
            SELECT_PLAYER_SPELL_HANDLE => {
                let (params, parameter_bits) =
                    decode_select_player_spell_params(&command.payload, command.payload_bit_count)
                        .map_err(|error| {
                            format!("SelectPlayerSpell block {block_index} parameters: {error}")
                        })?;
                if parameter_bits != command.payload_bit_count {
                    return Err(format!(
                        "SelectPlayerSpell block {block_index} has trailing parameter bits"
                    ));
                }
                events.push(ClientRpcEvent::SelectPlayerSpell(params));
            }
            POSSESS_TO_MY_CHARACTER_INTERNAL_HANDLE => {
                decode_possess_to_my_character_internal_params(
                    &command.payload,
                    command.payload_bit_count,
                )
                .map_err(|error| {
                    format!("PossessToMyCharacter_Internal block {block_index} parameters: {error}")
                })?;
                events.push(ClientRpcEvent::PossessToMyCharacterInternal);
            }
            SERVER_ACKNOWLEDGE_POSSESSION_HANDLE => {
                let (params, parameter_bits) = decode_server_acknowledge_possession_params(
                    &command.payload,
                    command.payload_bit_count,
                )
                .map_err(|error| {
                    format!("ServerAcknowledgePossession block {block_index} parameters: {error}")
                })?;
                if parameter_bits != command.payload_bit_count {
                    return Err(format!(
                        "ServerAcknowledgePossession block {block_index} has trailing parameter bits"
                    ));
                }
                events.push(ClientRpcEvent::ServerAcknowledgePossession(params));
            }
            AUTO_LEARN_SKILL_HANDLE
            | BUY_ITEM_HANDLE
            | COMBINE_ITEM_HANDLE
            | LEARN_SKILL_HANDLE
            | REQUEST_SWAP_ITEM_HANDLE
            | SELL_ITEM_HANDLE
            | SHOP_ITEM_UNDO_HANDLE
            | TRY_GET_TARGET_STAT_INFOS_HANDLE => {
                let rpc = PcGameplayRpc::decode_params(
                    handle,
                    &command.payload,
                    command.payload_bit_count,
                )
                .map_err(|error| format!("{rpc_name} block {block_index} parameters: {error}"))?;
                events.push(ClientRpcEvent::PcGameplay(rpc));
            }
            _ => unreachable!(),
        }
    }

    if fully_supported && offset == bunch.payload_bit_count && !events.is_empty() {
        Ok(Some(events))
    } else {
        Ok(None)
    }
}

fn bitstream_suffix(data: &[u8], offset: usize, bit_count: usize) -> Vec<u8> {
    let mut suffix = vec![0_u8; bit_count.div_ceil(8)];
    for position in 0..bit_count {
        let source = offset + position;
        if data[source / 8] & (1 << (source % 8)) != 0 {
            suffix[position / 8] |= 1 << (position % 8);
        }
    }
    suffix
}

fn find_hello(bunches: &[DecodedBunch]) -> Option<(Hello, &DecodedBunch)> {
    for bunch in bunches {
        if let Ok((hello, _)) = decode_hello(&bunch.payload, bunch.payload_bit_count) {
            return Some((hello, bunch));
        }
    }
    None
}

fn find_checker_control(bunches: &[DecodedBunch]) -> Option<(String, &DecodedBunch)> {
    for bunch in bunches {
        if let Ok((message, _)) = decode_checker_control(&bunch.payload, bunch.payload_bit_count) {
            return Some((message, bunch));
        }
    }
    None
}

fn find_login(bunches: &[DecodedBunch]) -> Option<(Login, &DecodedBunch)> {
    for bunch in bunches {
        if let Ok((login, _)) = decode_login(&bunch.payload, bunch.payload_bit_count) {
            return Some((login, bunch));
        }
    }
    None
}

#[cfg(windows)]
fn challenge_counter(now_seconds: f64) -> u32 {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn QueryPerformanceCounter(value: *mut i64) -> i32;
    }

    let mut value = 0_i64;
    let status = unsafe { QueryPerformanceCounter(&mut value) };
    if status != 0 {
        value as u32
    } else {
        now_seconds.to_bits() as u32
    }
}

#[cfg(not(windows))]
fn challenge_counter(now_seconds: f64) -> u32 {
    now_seconds.to_bits() as u32
}
