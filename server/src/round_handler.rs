use crate::unreal::{
    ActorContentBlock, ActorContentObject, NetObjectReference, NetworkName, ReplicationCommand,
    decode_actor_content_block, decode_broadcast_select_position_phase_start_params,
    decode_net_guid_exports, decode_replication_command, encode_actor_content_block,
    encode_broadcast_select_position_phase_start_params, encode_replication_command,
    encode_unmapped_reliable_actor_bunch_on_channel, encode_unreliable_actor_bunch_on_channel,
};
pub use crate::unreal::{
    ROUND_HANDLER_SERIALIZE_INT_MAX, RoundStatus, decode_round_status,
    encode_round_handler_component_exports, encode_round_status, round_handler_component_export,
};
use std::fmt;

pub const ROUND_HANDLER_CLASS_PATH: &str = "/Script/Overprime.OPRoundHandlerComponent";
pub const ROUND_HANDLER_NAME: &str = "Round Handler";
pub const LEGACY_NEW_AGORA_MAP_ID: &str = "Legacy_NewAgora";
pub const HERO_SELECTION_TYPE_NONE: u8 = 0;
pub const GAME_STATE_ACTOR_CHANNEL_INDEX: u32 = 3;
pub const ROUND_COUNTDOWN_REP_LAYOUT_COMMAND: u32 = 3;
pub const ROUND_STATUS_REP_LAYOUT_COMMAND: u32 = 4;
pub const BROADCAST_DEFAULT_SPELL_HANDLE: u32 = 15;
pub const BROADCAST_SELECT_POSITION_PHASE_START_HANDLE: u32 = 17;
pub const SYNC_DRAFT_STATE_HANDLE: u32 = 21;
pub const SYNC_GAME_MODE_TYPE_HANDLE: u32 = 23;
pub const SYNC_SERVER_BANNED_HERO_LIST_HANDLE: u32 = 25;
pub const FUNC_NET_RELIABLE: u32 = 0x80;
pub const ROUND_HANDLER_NETWORK_NAME_MAX: u32 = 0x19a;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoundHandlerRpcDescriptor {
    pub handle: u32,
    pub function_name: &'static str,
    pub ufunction_flags: u32,
}

impl RoundHandlerRpcDescriptor {
    pub const fn is_reliable(&self) -> bool {
        self.ufunction_flags & FUNC_NET_RELIABLE != 0
    }
}

pub const ROUND_HANDLER_RPC_DESCRIPTORS: [RoundHandlerRpcDescriptor; 5] = [
    RoundHandlerRpcDescriptor {
        handle: BROADCAST_DEFAULT_SPELL_HANDLE,
        function_name: "BroadcastDefaultSpell",
        ufunction_flags: 0x24cc0,
    },
    RoundHandlerRpcDescriptor {
        handle: BROADCAST_SELECT_POSITION_PHASE_START_HANDLE,
        function_name: "BroadcastSelectPositionPhaseStart",
        ufunction_flags: 0x44cc1,
    },
    RoundHandlerRpcDescriptor {
        handle: SYNC_DRAFT_STATE_HANDLE,
        function_name: "SyncDraftState",
        ufunction_flags: 0x24cc0,
    },
    RoundHandlerRpcDescriptor {
        handle: SYNC_GAME_MODE_TYPE_HANDLE,
        function_name: "SyncGameModeType",
        ufunction_flags: 0x24cc0,
    },
    RoundHandlerRpcDescriptor {
        handle: SYNC_SERVER_BANNED_HERO_LIST_HANDLE,
        function_name: "SyncServerBannedHeroList",
        ufunction_flags: 0x44cc1,
    },
];

pub fn round_handler_rpc_descriptor(handle: u32) -> Option<&'static RoundHandlerRpcDescriptor> {
    ROUND_HANDLER_RPC_DESCRIPTORS
        .iter()
        .find(|descriptor| descriptor.handle == handle)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SelectedGameModeType {
    None = 0,
    Normal = 1,
    Single = 2,
    VsAi = 3,
    Training = 4,
    Custom = 5,
    Tutorial = 6,
    Ranked = 7,
    NormalAi = 8,
    FakeAi2 = 9,
    BattleRoyal2 = 10,
    TrollNormal = 11,
    TrollRanked = 12,
    TrollAi = 13,
}

impl TryFrom<u8> for SelectedGameModeType {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::None),
            1 => Ok(Self::Normal),
            2 => Ok(Self::Single),
            3 => Ok(Self::VsAi),
            4 => Ok(Self::Training),
            5 => Ok(Self::Custom),
            6 => Ok(Self::Tutorial),
            7 => Ok(Self::Ranked),
            8 => Ok(Self::NormalAi),
            9 => Ok(Self::FakeAi2),
            10 => Ok(Self::BattleRoyal2),
            11 => Ok(Self::TrollNormal),
            12 => Ok(Self::TrollRanked),
            13 => Ok(Self::TrollAi),
            _ => Err(format!("unknown ESelectedGameModeType value {value}")),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RoundHandlerRpc {
    BroadcastDefaultSpell,
    BroadcastSelectPositionPhaseStart(i32),
    SyncGameModeType(SelectedGameModeType),
    SyncServerBannedHeroList(Vec<NetworkName>),
}

impl RoundHandlerRpc {
    pub const fn handle(&self) -> u32 {
        match self {
            Self::BroadcastDefaultSpell => BROADCAST_DEFAULT_SPELL_HANDLE,
            Self::BroadcastSelectPositionPhaseStart(_) => {
                BROADCAST_SELECT_POSITION_PHASE_START_HANDLE
            }
            Self::SyncGameModeType(_) => SYNC_GAME_MODE_TYPE_HANDLE,
            Self::SyncServerBannedHeroList(_) => SYNC_SERVER_BANNED_HERO_LIST_HANDLE,
        }
    }

    pub fn descriptor(&self) -> &'static RoundHandlerRpcDescriptor {
        round_handler_rpc_descriptor(self.handle()).unwrap()
    }

    pub fn is_reliable(&self) -> bool {
        self.descriptor().is_reliable()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RoundHandlerReplicationFields {
    pub countdown: Option<i32>,
    pub status: Option<RoundStatus>,
}

impl RoundHandlerReplicationFields {
    pub const fn countdown(countdown: i32) -> Self {
        Self {
            countdown: Some(countdown),
            status: None,
        }
    }

    pub const fn phase(status: RoundStatus, countdown: i32) -> Self {
        Self {
            countdown: Some(countdown),
            status: Some(status),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoundHandlerNetGuids {
    pub game_state: u32,
    pub component: u32,
}

pub fn decode_round_handler_component_exports(
    data: &[u8],
    bit_count: usize,
) -> Result<(RoundHandlerNetGuids, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let (references, consumed) = decode_net_guid_exports(data, bit_count)?;
    if consumed != bit_count {
        return Err("Round Handler exports have trailing bits".into());
    }
    let [reference] = references.as_slice() else {
        return Err("Round Handler export stream must contain exactly one reference".into());
    };
    let Some(outer) = reference.outer.as_deref() else {
        return Err("Round Handler export is missing its GameState outer".into());
    };
    let net_guids = RoundHandlerNetGuids {
        game_state: outer.net_guid,
        component: reference.net_guid,
    };
    let expected = round_handler_component_export(net_guids.game_state, net_guids.component)?;
    if *reference != expected {
        return Err("export is not the stable Round Handler component".into());
    }
    Ok((net_guids, consumed))
}

pub fn encode_round_handler_fields_replayout(
    fields: &RoundHandlerReplicationFields,
) -> Result<(Vec<u8>, usize), String> {
    if fields.countdown.is_none() && fields.status.is_none() {
        return Err("Round Handler RepLayout payload requires at least one field".into());
    }
    let mut writer = BitWriter::default();
    writer.write_bit(false);
    if let Some(countdown) = fields.countdown {
        write_packed_int(&mut writer, ROUND_COUNTDOWN_REP_LAYOUT_COMMAND);
        writer.write_bytes(&countdown.to_le_bytes());
    }
    if let Some(status) = fields.status {
        write_packed_int(&mut writer, ROUND_STATUS_REP_LAYOUT_COMMAND);
        writer.write_bits(status as u8, 7);
    }
    write_packed_int(&mut writer, 0);
    Ok(writer.finish())
}

pub fn decode_round_handler_fields_replayout(
    data: &[u8],
    bit_count: usize,
) -> Result<(RoundHandlerReplicationFields, usize), String> {
    let mut reader = BitReader::new(data, bit_count)?;
    if reader.read_bit()? {
        return Err("RepLayout debug marks are not supported".into());
    }
    let mut fields = RoundHandlerReplicationFields::default();
    let mut previous_command = 0;
    loop {
        let command = reader.read_packed_int()?;
        if command == 0 {
            break;
        }
        if command <= previous_command {
            return Err("Round Handler RepLayout commands are duplicated or out of order".into());
        }
        match command {
            ROUND_COUNTDOWN_REP_LAYOUT_COMMAND => {
                fields.countdown = Some(reader.read_i32()?);
            }
            ROUND_STATUS_REP_LAYOUT_COMMAND => {
                fields.status = Some(RoundStatus::try_from(reader.read_bits(7)?)?);
            }
            _ => return Err("unsupported Round Handler RepLayout command".into()),
        }
        previous_command = command;
    }
    if fields.countdown.is_none() && fields.status.is_none() {
        return Err("Round Handler RepLayout payload has no fields".into());
    }
    if reader.position != bit_count {
        return Err("Round Handler RepLayout payload has trailing bits".into());
    }
    Ok((fields, reader.position))
}

pub fn encode_round_handler_fields_content(
    component_net_guid: u32,
    fields: &RoundHandlerReplicationFields,
) -> Result<(Vec<u8>, usize), String> {
    validate_component_net_guid(component_net_guid)?;
    let (payload, payload_bit_count) = encode_round_handler_fields_replayout(fields)?;
    encode_component_content(component_net_guid, true, payload, payload_bit_count)
}

pub fn decode_round_handler_fields_content(
    data: &[u8],
    bit_count: usize,
    component_net_guid: u32,
) -> Result<(RoundHandlerReplicationFields, usize), String> {
    validate_component_net_guid(component_net_guid)?;
    let (block, consumed) = decode_component_content(data, bit_count, component_net_guid, true)?;
    let (fields, payload_consumed) =
        decode_round_handler_fields_replayout(&block.payload, block.payload_bit_count)?;
    if payload_consumed != block.payload_bit_count {
        return Err("Round Handler content has trailing property bits".into());
    }
    Ok((fields, consumed))
}

pub fn encode_round_handler_fields_bunch_on_channel(
    component_net_guid: u32,
    fields: &RoundHandlerReplicationFields,
    channel_index: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) =
        encode_round_handler_fields_content(component_net_guid, fields)?;
    encode_unreliable_actor_bunch_on_channel(
        &payload,
        payload_bit_count,
        channel_index,
        max_packet_bytes,
    )
}

pub fn encode_sync_game_mode_type_params(game_mode: SelectedGameModeType) -> (Vec<u8>, usize) {
    let mut writer = BitWriter::default();
    writer.write_bit(game_mode != SelectedGameModeType::None);
    if game_mode != SelectedGameModeType::None {
        writer.write_bits(game_mode as u8, 4);
    }
    writer.finish()
}

pub fn decode_sync_game_mode_type_params(
    data: &[u8],
    bit_count: usize,
) -> Result<(SelectedGameModeType, usize), String> {
    let mut reader = BitReader::new(data, bit_count)?;
    let game_mode = if reader.read_bit()? {
        SelectedGameModeType::try_from(reader.read_bits(4)?)?
    } else {
        SelectedGameModeType::None
    };
    if reader.position != bit_count {
        return Err("SyncGameModeType parameters have trailing bits".into());
    }
    if game_mode == SelectedGameModeType::None && bit_count != 1 {
        return Err("SyncGameModeType default value has a noncanonical presence".into());
    }
    Ok((game_mode, reader.position))
}

pub fn encode_sync_server_banned_hero_list_params(
    bans: &[NetworkName],
) -> Result<(Vec<u8>, usize), String> {
    let count = u16::try_from(bans.len())
        .map_err(|_| "SyncServerBannedHeroList array exceeds the native u16 count")?;
    let mut writer = BitWriter::default();
    writer.write_bytes(&count.to_le_bytes());
    for name in bans {
        write_network_name(&mut writer, name)?;
    }
    Ok(writer.finish())
}

pub fn decode_sync_server_banned_hero_list_params(
    data: &[u8],
    bit_count: usize,
) -> Result<(Vec<NetworkName>, usize), String> {
    let mut reader = BitReader::new(data, bit_count)?;
    let count = reader.read_u16()? as usize;
    if count > (bit_count - reader.position) / 9 {
        return Err("SyncServerBannedHeroList count exceeds the remaining bitstream".into());
    }
    let mut bans = Vec::with_capacity(count);
    for _ in 0..count {
        bans.push(read_network_name(&mut reader)?);
    }
    if reader.position != bit_count {
        return Err("SyncServerBannedHeroList parameters have trailing bits".into());
    }
    Ok((bans, reader.position))
}

pub fn encode_round_handler_rpc_command(rpc: &RoundHandlerRpc) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = match rpc {
        RoundHandlerRpc::BroadcastDefaultSpell => (Vec::new(), 0),
        RoundHandlerRpc::BroadcastSelectPositionPhaseStart(phase) => {
            encode_broadcast_select_position_phase_start_params(*phase)
        }
        RoundHandlerRpc::SyncGameModeType(game_mode) => {
            encode_sync_game_mode_type_params(*game_mode)
        }
        RoundHandlerRpc::SyncServerBannedHeroList(bans) => {
            encode_sync_server_banned_hero_list_params(bans)?
        }
    };
    encode_replication_command(&ReplicationCommand {
        handle: rpc.handle(),
        handle_max: ROUND_HANDLER_SERIALIZE_INT_MAX,
        payload,
        payload_bit_count,
    })
}

pub fn decode_round_handler_rpc_command(
    data: &[u8],
    bit_count: usize,
) -> Result<(RoundHandlerRpc, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let (command, consumed) =
        decode_replication_command(data, bit_count, ROUND_HANDLER_SERIALIZE_INT_MAX)?;
    if consumed != bit_count {
        return Err("Round Handler RPC command has trailing bits".into());
    }
    let rpc = decode_round_handler_rpc_params(&command)?;
    if command.handle == BROADCAST_SELECT_POSITION_PHASE_START_HANDLE
        && matches!(rpc, RoundHandlerRpc::BroadcastSelectPositionPhaseStart(0))
        && command.payload_bit_count != 1
    {
        return Err(
            "BroadcastSelectPositionPhaseStart default value has noncanonical presence".into(),
        );
    }
    Ok((rpc, consumed))
}

fn decode_round_handler_rpc_params(
    command: &ReplicationCommand,
) -> Result<RoundHandlerRpc, String> {
    let data = command.payload.as_slice();
    let bit_count = command.payload_bit_count;
    match command.handle {
        BROADCAST_DEFAULT_SPELL_HANDLE => {
            if bit_count != 0 {
                return Err("BroadcastDefaultSpell parameters must be empty".into());
            }
            Ok(RoundHandlerRpc::BroadcastDefaultSpell)
        }
        BROADCAST_SELECT_POSITION_PHASE_START_HANDLE => {
            let (phase, consumed) =
                decode_broadcast_select_position_phase_start_params(data, bit_count)?;
            if consumed != bit_count {
                return Err("BroadcastSelectPositionPhaseStart parameters have trailing bits".into());
            }
            Ok(RoundHandlerRpc::BroadcastSelectPositionPhaseStart(phase))
        }
        SYNC_DRAFT_STATE_HANDLE => Err(
            "SyncDraftState21 requires a complete runtime DraftStateInfo codec; no placeholder is available"
                .into(),
        ),
        SYNC_GAME_MODE_TYPE_HANDLE => {
            let (game_mode, consumed) = decode_sync_game_mode_type_params(data, bit_count)?;
            if consumed != bit_count {
                return Err("SyncGameModeType command has trailing parameter bits".into());
            }
            Ok(RoundHandlerRpc::SyncGameModeType(game_mode))
        }
        SYNC_SERVER_BANNED_HERO_LIST_HANDLE => {
            let (bans, consumed) = decode_sync_server_banned_hero_list_params(data, bit_count)?;
            if consumed != bit_count {
                return Err("SyncServerBannedHeroList command has trailing parameter bits".into());
            }
            Ok(RoundHandlerRpc::SyncServerBannedHeroList(bans))
        }
        _ => Err(format!(
            "unsupported Round Handler RPC handle {}",
            command.handle
        )),
    }
}

pub fn encode_round_handler_rpc_content(
    component_net_guid: u32,
    rpc: &RoundHandlerRpc,
) -> Result<(Vec<u8>, usize), String> {
    validate_component_net_guid(component_net_guid)?;
    let (payload, payload_bit_count) = encode_round_handler_rpc_command(rpc)?;
    encode_component_content(component_net_guid, false, payload, payload_bit_count)
}

pub fn decode_round_handler_rpc_content(
    data: &[u8],
    bit_count: usize,
    component_net_guid: u32,
) -> Result<(RoundHandlerRpc, usize), String> {
    validate_component_net_guid(component_net_guid)?;
    let (block, consumed) = decode_component_content(data, bit_count, component_net_guid, false)?;
    let (rpc, payload_consumed) =
        decode_round_handler_rpc_command(&block.payload, block.payload_bit_count)?;
    if payload_consumed != block.payload_bit_count {
        return Err("Round Handler content has trailing RPC bits".into());
    }
    Ok((rpc, consumed))
}

pub fn encode_round_handler_rpc_bunch_on_channel(
    component_net_guid: u32,
    rpc: &RoundHandlerRpc,
    channel_index: u32,
    reliable_sequence: u32,
    max_packet_bytes: u32,
) -> Result<(Vec<u8>, usize), String> {
    if !rpc.is_reliable() {
        return Err("Round Handler RPC requires its native reliable transport".into());
    }
    let (payload, payload_bit_count) = encode_round_handler_rpc_content(component_net_guid, rpc)?;
    encode_unmapped_reliable_actor_bunch_on_channel(
        &payload,
        payload_bit_count,
        channel_index,
        reliable_sequence,
        max_packet_bytes,
    )
}

fn encode_component_content(
    component_net_guid: u32,
    has_property_payload: bool,
    payload: Vec<u8>,
    payload_bit_count: usize,
) -> Result<(Vec<u8>, usize), String> {
    encode_actor_content_block(
        &ActorContentBlock {
            has_property_payload,
            object: ActorContentObject::Object {
                object: NetObjectReference::mapped(component_net_guid),
                class: None,
            },
            payload,
            payload_bit_count,
        },
        true,
        false,
    )
}

fn decode_component_content(
    data: &[u8],
    bit_count: usize,
    component_net_guid: u32,
    has_property_payload: bool,
) -> Result<(ActorContentBlock, usize), String> {
    validate_zero_bitstream_padding(data, bit_count)?;
    let (block, consumed) = decode_actor_content_block(data, bit_count, true, false)?;
    if consumed != bit_count {
        return Err("Round Handler actor content has trailing bits".into());
    }
    if block.has_property_payload != has_property_payload {
        return Err("Round Handler actor content has the wrong payload kind".into());
    }
    let expected_object = ActorContentObject::Object {
        object: NetObjectReference::mapped(component_net_guid),
        class: None,
    };
    if block.object != expected_object {
        return Err("Round Handler actor content references the wrong component".into());
    }
    Ok((block, consumed))
}

fn validate_component_net_guid(component_net_guid: u32) -> Result<(), String> {
    if component_net_guid < 2 || component_net_guid & 1 != 0 {
        return Err("Round Handler requires a nonzero even NetGUID".into());
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoundHandlerDependency {
    SyncDraftState21,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RoundHandlerError {
    InvalidTimestamp(f64),
    TimestampRegression { previous: f64, requested: f64 },
    DeadlineOverflow { at: f64, countdown: i32 },
    DraftStateSynchronizationRequired,
}

impl fmt::Display for RoundHandlerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTimestamp(timestamp) => {
                write!(
                    formatter,
                    "Round Handler timestamp is not finite: {timestamp}"
                )
            }
            Self::TimestampRegression {
                previous,
                requested,
            } => write!(
                formatter,
                "Round Handler timestamp regressed from {previous} to {requested}"
            ),
            Self::DeadlineOverflow { at, countdown } => write!(
                formatter,
                "Round Handler deadline cannot be represented at {at} with countdown {countdown}"
            ),
            Self::DraftStateSynchronizationRequired => write!(
                formatter,
                "SyncDraftState21 with real runtime references must be sent before SelectDesiredPosition20"
            ),
        }
    }
}

impl std::error::Error for RoundHandlerError {}

#[derive(Clone, Debug, PartialEq)]
pub enum RoundHandlerOutput {
    Properties(RoundHandlerReplicationFields),
    Rpc(RoundHandlerRpc),
}

#[derive(Clone, Debug)]
pub struct RoundHandler {
    game_mode: SelectedGameModeType,
    status: RoundStatus,
    countdown: i32,
    phase_started_at_seconds: f64,
    deadline_seconds: Option<f64>,
    next_countdown_at_seconds: Option<f64>,
    last_timestamp_seconds: f64,
    all_locked: bool,
    all_ready_countdown_started: bool,
    draft_state_synchronized: bool,
    join_queue_pending: bool,
    pending_dependency: Option<RoundHandlerDependency>,
}

impl RoundHandler {
    pub fn new_vs_ai(
        started_at_seconds: f64,
        game_mode: SelectedGameModeType,
    ) -> Result<(Self, Vec<RoundHandlerOutput>), RoundHandlerError> {
        validate_timestamp(started_at_seconds)?;
        let deadline_seconds = Some(deadline(started_at_seconds, 60)?);
        let next_countdown_at_seconds = Some(deadline(started_at_seconds, 1)?);
        Ok((
            Self {
                game_mode,
                status: RoundStatus::Waiting,
                countdown: 60,
                phase_started_at_seconds: started_at_seconds,
                deadline_seconds,
                next_countdown_at_seconds,
                last_timestamp_seconds: started_at_seconds,
                all_locked: false,
                all_ready_countdown_started: false,
                draft_state_synchronized: false,
                join_queue_pending: false,
                pending_dependency: None,
            },
            vec![RoundHandlerOutput::Properties(
                RoundHandlerReplicationFields::phase(RoundStatus::Waiting, 60),
            )],
        ))
    }

    pub const fn game_mode(&self) -> SelectedGameModeType {
        self.game_mode
    }

    pub const fn status(&self) -> RoundStatus {
        self.status
    }

    pub const fn countdown(&self) -> i32 {
        self.countdown
    }

    pub const fn phase_started_at_seconds(&self) -> f64 {
        self.phase_started_at_seconds
    }

    pub const fn deadline_seconds(&self) -> Option<f64> {
        self.deadline_seconds
    }

    pub const fn next_countdown_at_seconds(&self) -> Option<f64> {
        self.next_countdown_at_seconds
    }

    pub const fn all_locked(&self) -> bool {
        self.all_locked
    }

    pub const fn draft_state_synchronized(&self) -> bool {
        self.draft_state_synchronized
    }

    pub const fn join_queue_pending(&self) -> bool {
        self.join_queue_pending
    }

    pub const fn pending_dependency(&self) -> Option<RoundHandlerDependency> {
        self.pending_dependency
    }

    pub fn tick(&mut self, now_seconds: f64) -> Result<Vec<RoundHandlerOutput>, RoundHandlerError> {
        self.observe(now_seconds)?;
        if self.pending_dependency == Some(RoundHandlerDependency::SyncDraftState21)
            && !self.draft_state_synchronized
        {
            return Err(RoundHandlerError::DraftStateSynchronizationRequired);
        }

        let mut outputs = Vec::new();
        loop {
            let Some(next_countdown_at) = self.next_countdown_at_seconds else {
                return Ok(outputs);
            };
            if now_seconds < next_countdown_at {
                return Ok(outputs);
            }
            if self.countdown <= 0 {
                return Ok(outputs);
            }
            self.countdown -= 1;
            self.next_countdown_at_seconds = if self.countdown > 0 {
                Some(next_countdown_at + 1.0)
            } else {
                None
            };
            outputs.push(RoundHandlerOutput::Properties(
                RoundHandlerReplicationFields::countdown(self.countdown),
            ));
            if self.countdown == 0 {
                break;
            }
        }
        self.expire(now_seconds, outputs)
    }

    fn expire(
        &mut self,
        now_seconds: f64,
        mut outputs: Vec<RoundHandlerOutput>,
    ) -> Result<Vec<RoundHandlerOutput>, RoundHandlerError> {
        match self.status {
            RoundStatus::Waiting => {
                outputs.push(RoundHandlerOutput::Rpc(RoundHandlerRpc::SyncGameModeType(
                    self.game_mode,
                )));
                outputs.extend(self.properties_transition(
                    now_seconds,
                    RoundStatus::AllConnected,
                    5,
                )?);
            }
            RoundStatus::AllConnected => {
                if !self.draft_state_synchronized {
                    self.pending_dependency = Some(RoundHandlerDependency::SyncDraftState21);
                    return Ok(outputs);
                }
                self.pending_dependency = None;
                outputs.extend(self.properties_transition(
                    now_seconds,
                    RoundStatus::SelectDesiredPosition,
                    20,
                )?);
            }
            RoundStatus::SelectDesiredPosition => {
                outputs.extend(self.properties_transition(
                    now_seconds,
                    RoundStatus::SelectDesiredPositionWaiting,
                    2,
                )?);
            }
            RoundStatus::SelectDesiredPositionWaiting => {
                let properties = self.set_status(now_seconds, RoundStatus::Picking, 35)?;
                outputs.push(RoundHandlerOutput::Properties(properties.unwrap()));
                outputs.push(RoundHandlerOutput::Rpc(
                    RoundHandlerRpc::BroadcastDefaultSpell,
                ));
            }
            RoundStatus::Picking => {
                outputs.extend(self.properties_transition(
                    now_seconds,
                    RoundStatus::SelectSkin,
                    20,
                )?);
            }
            RoundStatus::SelectSkin => {
                outputs.extend(self.properties_transition(now_seconds, RoundStatus::Ready, 3)?);
            }
            RoundStatus::Ready => {
                let status = if self.join_queue_pending {
                    RoundStatus::JoinProcess
                } else {
                    RoundStatus::Activated
                };
                outputs.extend(self.properties_transition(now_seconds, status, 0)?);
            }
            RoundStatus::JoinProcess | RoundStatus::Activated => {}
            _ => {}
        }
        Ok(outputs)
    }

    pub fn set_all_locked(
        &mut self,
        now_seconds: f64,
        all_locked: bool,
    ) -> Result<Vec<RoundHandlerOutput>, RoundHandlerError> {
        self.observe(now_seconds)?;
        self.all_locked = all_locked;
        if self.status != RoundStatus::Picking || !all_locked || self.all_ready_countdown_started {
            return Ok(Vec::new());
        }
        self.all_ready_countdown_started = true;
        let deadline_seconds = deadline(now_seconds, 5)?;
        let next_countdown_at_seconds = deadline(now_seconds, 1)?;
        self.countdown = 5;
        self.deadline_seconds = Some(deadline_seconds);
        self.next_countdown_at_seconds = Some(next_countdown_at_seconds);
        Ok(vec![RoundHandlerOutput::Properties(
            RoundHandlerReplicationFields::countdown(5),
        )])
    }

    pub fn set_draft_state_synchronized(
        &mut self,
        now_seconds: f64,
        synchronized: bool,
    ) -> Result<Vec<RoundHandlerOutput>, RoundHandlerError> {
        self.observe(now_seconds)?;
        self.draft_state_synchronized |= synchronized;
        if !self.draft_state_synchronized {
            return Ok(Vec::new());
        }
        self.pending_dependency = None;
        if self.status == RoundStatus::AllConnected
            && self.countdown == 0
            && self
                .deadline_seconds
                .is_some_and(|deadline| now_seconds >= deadline)
        {
            return self.properties_transition(now_seconds, RoundStatus::SelectDesiredPosition, 20);
        }
        Ok(Vec::new())
    }

    pub fn set_join_queue_pending(
        &mut self,
        now_seconds: f64,
        pending: bool,
    ) -> Result<Vec<RoundHandlerOutput>, RoundHandlerError> {
        self.observe(now_seconds)?;
        self.join_queue_pending = pending;
        if self.status == RoundStatus::JoinProcess && !pending {
            return self.properties_transition(now_seconds, RoundStatus::Activated, 0);
        }
        Ok(Vec::new())
    }

    fn properties_transition(
        &mut self,
        now_seconds: f64,
        status: RoundStatus,
        countdown: i32,
    ) -> Result<Vec<RoundHandlerOutput>, RoundHandlerError> {
        let properties = self.set_status(now_seconds, status, countdown)?;
        Ok(properties
            .map(|properties| vec![RoundHandlerOutput::Properties(properties)])
            .unwrap_or_default())
    }

    fn set_status(
        &mut self,
        now_seconds: f64,
        status: RoundStatus,
        countdown: i32,
    ) -> Result<Option<RoundHandlerReplicationFields>, RoundHandlerError> {
        if status as u8 <= self.status as u8 {
            return Ok(None);
        }
        let (deadline_seconds, next_countdown_at_seconds) = if countdown > 0 {
            (
                Some(deadline(now_seconds, countdown)?),
                Some(deadline(now_seconds, 1)?),
            )
        } else {
            (None, None)
        };
        self.status = status;
        self.countdown = countdown;
        self.phase_started_at_seconds = now_seconds;
        self.deadline_seconds = deadline_seconds;
        self.next_countdown_at_seconds = next_countdown_at_seconds;
        Ok(Some(RoundHandlerReplicationFields::phase(
            status, countdown,
        )))
    }

    fn observe(&mut self, now_seconds: f64) -> Result<(), RoundHandlerError> {
        validate_timestamp(now_seconds)?;
        if now_seconds < self.last_timestamp_seconds {
            return Err(RoundHandlerError::TimestampRegression {
                previous: self.last_timestamp_seconds,
                requested: now_seconds,
            });
        }
        self.last_timestamp_seconds = now_seconds;
        Ok(())
    }
}

fn validate_timestamp(timestamp: f64) -> Result<(), RoundHandlerError> {
    if timestamp.is_finite() {
        Ok(())
    } else {
        Err(RoundHandlerError::InvalidTimestamp(timestamp))
    }
}

fn deadline(at: f64, countdown: i32) -> Result<f64, RoundHandlerError> {
    let deadline = at + f64::from(countdown);
    if deadline.is_finite() && deadline > at {
        Ok(deadline)
    } else {
        Err(RoundHandlerError::DeadlineOverflow { at, countdown })
    }
}

fn write_network_name(writer: &mut BitWriter, name: &NetworkName) -> Result<(), String> {
    match name {
        NetworkName::Mapped(index) => {
            if *index > ROUND_HANDLER_NETWORK_NAME_MAX {
                return Err("network name is outside the hardcoded range".into());
            }
            writer.write_bit(true);
            write_packed_int(writer, *index);
        }
        NetworkName::Unmapped { name, number } => {
            writer.write_bit(false);
            write_net_string(writer, name)?;
            writer.write_bytes(&number.to_le_bytes());
        }
    }
    Ok(())
}

fn read_network_name(reader: &mut BitReader<'_>) -> Result<NetworkName, String> {
    if reader.read_bit()? {
        let index = reader.read_packed_int()?;
        if index > ROUND_HANDLER_NETWORK_NAME_MAX {
            return Err("network name is outside the hardcoded range".into());
        }
        Ok(NetworkName::Mapped(index))
    } else {
        Ok(NetworkName::Unmapped {
            name: read_net_string(reader)?,
            number: reader.read_u32()?,
        })
    }
}

fn write_net_string(writer: &mut BitWriter, value: &str) -> Result<(), String> {
    if value.is_empty() {
        writer.write_bytes(&0_i32.to_le_bytes());
        return Ok(());
    }
    let units: Vec<u16> = value.encode_utf16().collect();
    let count = i32::try_from(units.len() + 1)
        .map_err(|_| "Unreal string exceeds the signed 32-bit length limit")?;
    if units.iter().all(|&unit| unit <= 0x7f) {
        writer.write_bytes(&count.to_le_bytes());
        for unit in units {
            writer.write_bytes(&[unit as u8]);
        }
        writer.write_bytes(&[0]);
    } else {
        writer.write_bytes(&(-count).to_le_bytes());
        for unit in units {
            writer.write_bytes(&unit.to_le_bytes());
        }
        writer.write_bytes(&0_u16.to_le_bytes());
    }
    Ok(())
}

fn read_net_string(reader: &mut BitReader<'_>) -> Result<String, String> {
    let count = reader.read_i32()?;
    if count == 0 {
        return Ok(String::new());
    }
    let length = count.unsigned_abs() as usize;
    if count < 0 {
        let byte_count = length
            .checked_mul(2)
            .ok_or("Unreal string length overflow")?;
        if byte_count < 2 || byte_count > (reader.bit_count - reader.position) / 8 {
            return Err("wide Unreal string exceeds the remaining bitstream".into());
        }
        let mut units = Vec::with_capacity(length);
        for _ in 0..length {
            units.push(reader.read_u16()?);
        }
        if units.last() != Some(&0) || units[..units.len() - 1].contains(&0) {
            return Err("wide Unreal string has an invalid terminator".into());
        }
        units.pop();
        String::from_utf16(&units).map_err(|error| format!("invalid wide Unreal string: {error}"))
    } else {
        if length == 0 || length > (reader.bit_count - reader.position) / 8 {
            return Err("Unreal string exceeds the remaining bitstream".into());
        }
        let mut bytes = Vec::with_capacity(length);
        for _ in 0..length {
            bytes.push(reader.read_byte()?);
        }
        if bytes.last() != Some(&0) || bytes[..bytes.len() - 1].contains(&0) {
            return Err("Unreal string has an invalid terminator".into());
        }
        bytes.pop();
        if bytes.iter().any(|&byte| byte > 0x7f) {
            return Err("narrow Unreal string contains non-ASCII bytes".into());
        }
        String::from_utf8(bytes).map_err(|error| format!("invalid Unreal ASCII string: {error}"))
    }
}

fn write_packed_int(writer: &mut BitWriter, mut value: u32) {
    loop {
        let remaining = value >> 7;
        let encoded = ((value & 0x7f) << 1) as u8 | u8::from(remaining != 0);
        writer.write_bytes(&[encoded]);
        if remaining == 0 {
            break;
        }
        value = remaining;
    }
}

fn validate_zero_bitstream_padding(data: &[u8], bit_count: usize) -> Result<(), String> {
    if bit_count > data.len() * 8 {
        return Err("bit count exceeds input length".into());
    }
    if (bit_count..data.len() * 8).any(|position| data[position / 8] & (1 << (position % 8)) != 0) {
        return Err("bitstream padding contains nonzero bits".into());
    }
    Ok(())
}

#[derive(Default)]
struct BitWriter {
    bytes: Vec<u8>,
    bit_count: usize,
}

impl BitWriter {
    fn write_bit(&mut self, value: bool) {
        if self.bit_count % 8 == 0 {
            self.bytes.push(0);
        }
        if value {
            self.bytes[self.bit_count / 8] |= 1 << (self.bit_count % 8);
        }
        self.bit_count += 1;
    }

    fn write_bits(&mut self, value: u8, count: usize) {
        for bit in 0..count {
            self.write_bit(value & (1 << bit) != 0);
        }
    }

    fn write_bytes(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.write_bits(byte, 8);
        }
    }

    fn finish(self) -> (Vec<u8>, usize) {
        (self.bytes, self.bit_count)
    }
}

struct BitReader<'a> {
    data: &'a [u8],
    bit_count: usize,
    position: usize,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8], bit_count: usize) -> Result<Self, String> {
        validate_zero_bitstream_padding(data, bit_count)?;
        Ok(Self {
            data,
            bit_count,
            position: 0,
        })
    }

    fn read_bit(&mut self) -> Result<bool, String> {
        if self.position >= self.bit_count {
            return Err("unexpected end of Round Handler bitstream".into());
        }
        let value = self.data[self.position / 8] & (1 << (self.position % 8)) != 0;
        self.position += 1;
        Ok(value)
    }

    fn read_bits(&mut self, count: usize) -> Result<u8, String> {
        let mut value = 0_u8;
        for bit in 0..count {
            if self.read_bit()? {
                value |= 1 << bit;
            }
        }
        Ok(value)
    }

    fn read_byte(&mut self) -> Result<u8, String> {
        self.read_bits(8)
    }

    fn read_u16(&mut self) -> Result<u16, String> {
        Ok(u16::from_le_bytes([self.read_byte()?, self.read_byte()?]))
    }

    fn read_u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes([
            self.read_byte()?,
            self.read_byte()?,
            self.read_byte()?,
            self.read_byte()?,
        ]))
    }

    fn read_i32(&mut self) -> Result<i32, String> {
        Ok(self.read_u32()? as i32)
    }

    fn read_packed_int(&mut self) -> Result<u32, String> {
        let start = self.position;
        let mut value = 0_u32;
        let mut shift = 0_u32;
        loop {
            if shift >= 32 {
                return Err("Unreal packed integer exceeds 32 bits".into());
            }
            let encoded = self.read_byte()?;
            let payload = u32::from(encoded >> 1);
            if shift == 28 && payload > 0x0f {
                return Err("Unreal packed integer overflows u32".into());
            }
            value |= payload << shift;
            if encoded & 1 == 0 {
                break;
            }
            shift += 7;
        }
        let expected_length = match value {
            0..=0x7f => 8,
            0x80..=0x3fff => 16,
            0x4000..=0x1f_ffff => 24,
            0x20_0000..=0x0fff_ffff => 32,
            _ => 40,
        };
        if self.position - start != expected_length {
            return Err("Unreal packed integer is not canonically packed".into());
        }
        Ok(value)
    }
}
