#![forbid(unsafe_code)]

use crate::unreal::{
    ActorContentBlock, ActorContentObject, NetObjectReference, NetworkName,
    OP_PLAYER_STATE_SERIALIZE_INT_MAX, ReplicationCommand, SelectedHeroParams,
    SelectedHeroSkinParams, encode_actor_content_block, encode_controller_player_state_content,
    encode_dynamic_actor_open_payload, encode_mapped_dynamic_actor_open_payload,
    encode_replication_command, encode_set_selected_hero_content,
    encode_set_selected_hero_skin_content, encode_unmapped_reliable_actor_bunch_on_channel,
    encode_unmapped_reliable_actor_open_bunch_on_channel,
    encode_unmapped_reliable_actor_open_bunch_on_channel_with_exports,
    encode_unreliable_actor_bunch_on_channel,
};
use std::collections::HashSet;

pub const MOBA_AI_CONTROLLER_PACKAGE_PATH: &str = "/Game/InGame/AI/MobaPlayer/OPAIControllerMobaBP";
pub const MOBA_AI_CONTROLLER_CLASS_NAME: &str = "OPAIControllerMobaBP_C";
pub const OP_PLAYER_STATE_PACKAGE_PATH: &str = "/Game/InGame/Core/GameMode/OP_PlayerStateBP";
pub const OP_PLAYER_STATE_CLASS_NAME: &str = "OP_PlayerStateBP_C";
pub const MOBA_AI_CONTROLLER_CLASS_NET_GUID: u32 = 187;
pub const MOBA_AI_CONTROLLER_PACKAGE_NET_GUID: u32 = 189;
pub const OP_PLAYER_STATE_CLASS_NET_GUID: u32 = 19;
pub const OP_PLAYER_STATE_PACKAGE_NET_GUID: u32 = 21;
pub const BOT_LEVEL_NET_GUID: u32 = 5;
pub const DEFAULT_BOT_MAX_PACKET_BYTES: u32 = 1024;

pub const BOT_OWNER_REP_LAYOUT_COMMAND: u32 = 15;
pub const BOT_IS_A_BOT_REP_LAYOUT_COMMAND: u32 = 19;
pub const BOT_PLAYER_ID_REP_LAYOUT_COMMAND: u32 = 24;
pub const BOT_TEAM_NUM_REP_LAYOUT_COMMAND: u32 = 51;

pub const ON_CHANGE_CLIENT_LOGIN_ID_HANDLE: u32 = 68;
pub const SET_LANE_POSITION_HANDLE: u32 = 86;
pub const SET_PLAYER_BOT_NAME_HANDLE: u32 = 88;
pub const SET_SELECTED_HERO_SKIN_HANDLE: u32 = 91;
pub const SET_SELECTED_HERO_HANDLE: u32 = 92;
pub const SET_USE_CUSTOM_PLAYER_NAMES_HANDLE: u32 = 94;

pub const FTEXT_FROM_STRING_FLAGS: u32 = 0x12;
pub const FTEXT_HISTORY_BASE: u8 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BotTeam {
    Team1,
    Team2,
}

impl BotTeam {
    pub const fn code(self) -> u8 {
        match self {
            Self::Team1 => 1,
            Self::Team2 => 2,
        }
    }
}

impl TryFrom<u8> for BotTeam {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Team1),
            2 => Ok(Self::Team2),
            _ => Err(format!(
                "explicit bot team must be 1 or 2 for draft, got {value}"
            )),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BotLane {
    None,
    GuardianLane,
    SpiritLaneRange,
    SpiritLaneSupport,
    MidLane,
    Jungle,
}

impl BotLane {
    pub const fn code(self) -> u8 {
        match self {
            Self::None => 0,
            Self::GuardianLane => 1,
            Self::SpiritLaneRange => 2,
            Self::SpiritLaneSupport => 3,
            Self::MidLane => 4,
            Self::Jungle => 5,
        }
    }
}

impl TryFrom<u8> for BotLane {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::None),
            1 => Ok(Self::GuardianLane),
            2 => Ok(Self::SpiritLaneRange),
            3 => Ok(Self::SpiritLaneSupport),
            4 => Ok(Self::MidLane),
            5 => Ok(Self::Jungle),
            _ => Err(format!("EPositionType has no value {value}")),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BotClassNetGuids {
    pub class: u32,
    pub package: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BotMappingState {
    pub moba_class: bool,
    pub player_state_class: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BotReplicationRuntime {
    pub game_state_net_guid: u32,
    pub level_net_guid: u32,
    pub moba_class: BotClassNetGuids,
    pub player_state_class: BotClassNetGuids,
    pub max_packet_bytes: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BotSubobjectExport {
    pub net_guid: u32,
    pub path: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExplicitBotConfig {
    pub player_id: u32,
    pub team: BotTeam,
    pub client_login_id: String,
    pub player_bot_name: String,
    pub hero_id: NetworkName,
    pub hero_skin_id: NetworkName,
    pub is_hero_lock_in: bool,
    pub lane: BotLane,
    pub controller_net_guid: u32,
    pub controller_subobject_exports: Vec<BotSubobjectExport>,
    pub player_state_net_guid: u32,
    pub controller_channel: u32,
    pub player_state_channel: u32,
    pub controller_open_sequence: u32,
    pub player_state_open_sequence: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BotPlayerStateSnapshot {
    pub net_guid: u32,
    pub owner_net_guid: u32,
    pub is_a_bot: bool,
    pub player_id: u32,
    pub team: BotTeam,
    pub client_login_id: String,
    pub player_bot_name: String,
    pub hero_id: NetworkName,
    pub hero_skin_id: NetworkName,
    pub is_hero_lock_in: bool,
    pub desired_lane_position: BotLane,
    pub selected_lane_position: BotLane,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BotDraftRosterEntry {
    pub player_state_net_guid: u32,
    pub team: BotTeam,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BotPlanStepKind {
    OpenController,
    OpenPlayerState,
    PlayerStateBotProperties,
    ControllerPlayerState,
    ClientLoginId,
    SelectedHero,
    SelectedHeroSkin,
    UseCustomPlayerNames,
    PlayerBotName,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BotPlanStep {
    pub kind: BotPlanStepKind,
    pub channel_index: u32,
    pub reliable: bool,
    pub reliable_sequence: Option<u32>,
    pub content: Vec<u8>,
    pub content_bit_count: usize,
    pub bunch: Vec<u8>,
    pub bunch_bit_count: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BotReplicationPlan {
    pub config: ExplicitBotConfig,
    pub steps: Vec<BotPlanStep>,
    pub next_player_state_reliable_sequence: u32,
    pub exports_moba_class: bool,
    pub exports_player_state_class: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BotReplicationSnapshot {
    pub player_states: Vec<BotPlayerStateSnapshot>,
    pub draft_roster: Vec<BotDraftRosterEntry>,
    pub plans: Vec<BotReplicationPlan>,
    pub resulting_mappings: BotMappingState,
}

pub struct BotReplicationContext<'a> {
    pub occupied_actor_net_guids: &'a [u32],
    pub occupied_channels: &'a [u32],
    pub occupied_player_ids: &'a [u32],
    pub mappings: BotMappingState,
}

pub fn build_bot_replication_snapshot(
    inputs: &[ExplicitBotConfig],
    runtime: &BotReplicationRuntime,
    context: BotReplicationContext<'_>,
) -> Result<BotReplicationSnapshot, String> {
    validate_runtime(runtime)?;
    if inputs.len() > u16::MAX as usize {
        return Err("explicit bot roster exceeds the native draft array limit".into());
    }

    let mut used_net_guids = context
        .occupied_actor_net_guids
        .iter()
        .copied()
        .collect::<HashSet<_>>();
    used_net_guids.insert(runtime.game_state_net_guid);
    let mut used_channels = context
        .occupied_channels
        .iter()
        .copied()
        .collect::<HashSet<_>>();
    let mut used_player_ids = context
        .occupied_player_ids
        .iter()
        .copied()
        .collect::<HashSet<_>>();
    let mut mappings = context.mappings;
    let mut plans = Vec::with_capacity(inputs.len());
    let mut player_states = Vec::with_capacity(inputs.len());
    let mut draft_roster = Vec::with_capacity(inputs.len());

    for (index, input) in inputs.iter().enumerate() {
        validate_input(
            input,
            index,
            &mut used_net_guids,
            &mut used_channels,
            &mut used_player_ids,
        )?;
        let plan = build_plan(input, runtime, &mut mappings)?;
        player_states.push(player_state_snapshot(input));
        draft_roster.push(BotDraftRosterEntry {
            player_state_net_guid: input.player_state_net_guid,
            team: input.team,
        });
        plans.push(plan);
    }

    Ok(BotReplicationSnapshot {
        player_states,
        draft_roster,
        plans,
        resulting_mappings: mappings,
    })
}

pub fn encode_bot_player_state_properties_replayout(
    owner_net_guid: u32,
    player_id: u32,
    team: BotTeam,
) -> Result<(Vec<u8>, usize), String> {
    validate_dynamic_net_guid(owner_net_guid, "bot PlayerState Owner")?;
    validate_player_id(player_id)?;
    let mut writer = BitWriter::default();
    writer.write_bit(false);
    writer.write_packed(BOT_OWNER_REP_LAYOUT_COMMAND);
    writer.write_packed(owner_net_guid);
    writer.write_packed(BOT_IS_A_BOT_REP_LAYOUT_COMMAND);
    writer.write_bit(true);
    writer.write_packed(BOT_PLAYER_ID_REP_LAYOUT_COMMAND);
    writer.write_bytes(&player_id.to_le_bytes());
    writer.write_packed(BOT_TEAM_NUM_REP_LAYOUT_COMMAND);
    writer.write_u8(team.code());
    writer.write_packed(0);
    Ok(writer.finish())
}

pub fn encode_bot_player_state_properties_content(
    owner_net_guid: u32,
    player_id: u32,
    team: BotTeam,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) =
        encode_bot_player_state_properties_replayout(owner_net_guid, player_id, team)?;
    encode_actor_property_content(payload, payload_bit_count)
}

pub fn encode_on_change_client_login_id_content(
    client_login_id: &str,
) -> Result<(Vec<u8>, usize), String> {
    validate_explicit_string(client_login_id, "ClientLoginID")?;
    let mut writer = BitWriter::default();
    write_net_string(&mut writer, client_login_id)?;
    let (payload, payload_bit_count) = writer.finish();
    encode_player_state_rpc_content(ON_CHANGE_CLIENT_LOGIN_ID_HANDLE, payload, payload_bit_count)
}

pub fn encode_set_lane_position_content(lane: BotLane) -> Result<(Vec<u8>, usize), String> {
    let mut writer = BitWriter::default();
    writer.write_u8(lane.code());
    let (payload, payload_bit_count) = writer.finish();
    encode_player_state_rpc_content(SET_LANE_POSITION_HANDLE, payload, payload_bit_count)
}

pub fn encode_set_use_custom_player_names_content(
    use_custom_names: bool,
) -> Result<(Vec<u8>, usize), String> {
    let mut writer = BitWriter::default();
    writer.write_bit(use_custom_names);
    let (payload, payload_bit_count) = writer.finish();
    encode_player_state_rpc_content(
        SET_USE_CUSTOM_PLAYER_NAMES_HANDLE,
        payload,
        payload_bit_count,
    )
}

pub fn encode_player_bot_name_text(player_bot_name: &str) -> Result<(Vec<u8>, usize), String> {
    validate_explicit_string(player_bot_name, "PlayerBotName")?;
    let mut writer = BitWriter::default();
    writer.write_bytes(&FTEXT_FROM_STRING_FLAGS.to_le_bytes());
    writer.write_u8(FTEXT_HISTORY_BASE);
    write_net_string(&mut writer, "")?;
    write_net_string(&mut writer, "")?;
    write_net_string(&mut writer, player_bot_name)?;
    Ok(writer.finish())
}

pub fn encode_set_player_bot_name_content(
    player_bot_name: &str,
) -> Result<(Vec<u8>, usize), String> {
    let (payload, payload_bit_count) = encode_player_bot_name_text(player_bot_name)?;
    encode_player_state_rpc_content(SET_PLAYER_BOT_NAME_HANDLE, payload, payload_bit_count)
}

fn build_plan(
    input: &ExplicitBotConfig,
    runtime: &BotReplicationRuntime,
    mappings: &mut BotMappingState,
) -> Result<BotReplicationPlan, String> {
    let mut steps = Vec::with_capacity(9);
    let exports_moba_class = !mappings.moba_class;
    push_open_step(
        &mut steps,
        BotPlanStepKind::OpenController,
        input.controller_net_guid,
        input.controller_channel,
        input.controller_open_sequence,
        runtime.level_net_guid,
        runtime.moba_class,
        MOBA_AI_CONTROLLER_PACKAGE_PATH,
        MOBA_AI_CONTROLLER_CLASS_NAME,
        exports_moba_class,
        &input.controller_subobject_exports,
        runtime.max_packet_bytes,
    )?;
    mappings.moba_class = true;

    let exports_player_state_class = !mappings.player_state_class;
    push_open_step(
        &mut steps,
        BotPlanStepKind::OpenPlayerState,
        input.player_state_net_guid,
        input.player_state_channel,
        input.player_state_open_sequence,
        runtime.level_net_guid,
        runtime.player_state_class,
        OP_PLAYER_STATE_PACKAGE_PATH,
        OP_PLAYER_STATE_CLASS_NAME,
        exports_player_state_class,
        &[],
        runtime.max_packet_bytes,
    )?;
    mappings.player_state_class = true;

    push_unreliable_step(
        &mut steps,
        BotPlanStepKind::PlayerStateBotProperties,
        input.player_state_channel,
        encode_bot_player_state_properties_content(
            input.controller_net_guid,
            input.player_id,
            input.team,
        )?,
        runtime.max_packet_bytes,
    )?;
    push_unreliable_step(
        &mut steps,
        BotPlanStepKind::ControllerPlayerState,
        input.controller_channel,
        encode_controller_player_state_content(input.player_state_net_guid)?,
        runtime.max_packet_bytes,
    )?;

    let mut sequence = (input.player_state_open_sequence + 1) & 0x3ff;
    push_reliable_step(
        &mut steps,
        BotPlanStepKind::ClientLoginId,
        input.player_state_channel,
        sequence,
        encode_on_change_client_login_id_content(&input.client_login_id)?,
        runtime.max_packet_bytes,
    )?;
    sequence = (sequence + 1) & 0x3ff;
    push_reliable_step(
        &mut steps,
        BotPlanStepKind::SelectedHero,
        input.player_state_channel,
        sequence,
        encode_set_selected_hero_content(&SelectedHeroParams {
            hero_id: input.hero_id.clone(),
            is_lock_in: input.is_hero_lock_in,
        })?,
        runtime.max_packet_bytes,
    )?;
    sequence = (sequence + 1) & 0x3ff;
    push_reliable_step(
        &mut steps,
        BotPlanStepKind::SelectedHeroSkin,
        input.player_state_channel,
        sequence,
        encode_set_selected_hero_skin_content(&SelectedHeroSkinParams {
            skin_id: input.hero_skin_id.clone(),
        })?,
        runtime.max_packet_bytes,
    )?;
    sequence = (sequence + 1) & 0x3ff;
    push_reliable_step(
        &mut steps,
        BotPlanStepKind::UseCustomPlayerNames,
        input.player_state_channel,
        sequence,
        encode_set_use_custom_player_names_content(true)?,
        runtime.max_packet_bytes,
    )?;
    sequence = (sequence + 1) & 0x3ff;
    push_reliable_step(
        &mut steps,
        BotPlanStepKind::PlayerBotName,
        input.player_state_channel,
        sequence,
        encode_set_player_bot_name_content(&input.player_bot_name)?,
        runtime.max_packet_bytes,
    )?;

    Ok(BotReplicationPlan {
        config: input.clone(),
        steps,
        next_player_state_reliable_sequence: (sequence + 1) & 0x3ff,
        exports_moba_class,
        exports_player_state_class,
    })
}

fn push_open_step(
    steps: &mut Vec<BotPlanStep>,
    kind: BotPlanStepKind,
    actor_net_guid: u32,
    channel_index: u32,
    reliable_sequence: u32,
    level_net_guid: u32,
    class: BotClassNetGuids,
    package_path: &str,
    class_name: &str,
    export_class: bool,
    subobjects: &[BotSubobjectExport],
    max_packet_bytes: u32,
) -> Result<(), String> {
    let (content, content_bit_count, bunch, bunch_bit_count) = if export_class
        || !subobjects.is_empty()
    {
        let mut mappings = if export_class {
            vec![class_reference(class, package_path, class_name)]
        } else {
            Vec::new()
        };
        mappings.extend(
            subobjects
                .iter()
                .map(|subobject| subobject_reference(actor_net_guid, subobject)),
        );
        let (content, content_bit_count) = encode_dynamic_actor_open_payload(
            &mappings,
            actor_net_guid,
            level_net_guid,
            class.class,
        )?;
        let (bunch, bunch_bit_count) =
            encode_unmapped_reliable_actor_open_bunch_on_channel_with_exports(
                &content,
                content_bit_count,
                channel_index,
                reliable_sequence,
                max_packet_bytes,
            )?;
        (content, content_bit_count, bunch, bunch_bit_count)
    } else {
        let (content, content_bit_count) =
            encode_mapped_dynamic_actor_open_payload(actor_net_guid, level_net_guid, class.class)?;
        let (bunch, bunch_bit_count) = encode_unmapped_reliable_actor_open_bunch_on_channel(
            &content,
            content_bit_count,
            channel_index,
            reliable_sequence,
            max_packet_bytes,
        )?;
        (content, content_bit_count, bunch, bunch_bit_count)
    };
    steps.push(BotPlanStep {
        kind,
        channel_index,
        reliable: true,
        reliable_sequence: Some(reliable_sequence),
        content,
        content_bit_count,
        bunch,
        bunch_bit_count,
    });
    Ok(())
}

fn push_unreliable_step(
    steps: &mut Vec<BotPlanStep>,
    kind: BotPlanStepKind,
    channel_index: u32,
    content: (Vec<u8>, usize),
    max_packet_bytes: u32,
) -> Result<(), String> {
    let (content, content_bit_count) = content;
    let (bunch, bunch_bit_count) = encode_unreliable_actor_bunch_on_channel(
        &content,
        content_bit_count,
        channel_index,
        max_packet_bytes,
    )?;
    steps.push(BotPlanStep {
        kind,
        channel_index,
        reliable: false,
        reliable_sequence: None,
        content,
        content_bit_count,
        bunch,
        bunch_bit_count,
    });
    Ok(())
}

fn push_reliable_step(
    steps: &mut Vec<BotPlanStep>,
    kind: BotPlanStepKind,
    channel_index: u32,
    reliable_sequence: u32,
    content: (Vec<u8>, usize),
    max_packet_bytes: u32,
) -> Result<(), String> {
    let (content, content_bit_count) = content;
    let (bunch, bunch_bit_count) = encode_unmapped_reliable_actor_bunch_on_channel(
        &content,
        content_bit_count,
        channel_index,
        reliable_sequence,
        max_packet_bytes,
    )?;
    steps.push(BotPlanStep {
        kind,
        channel_index,
        reliable: true,
        reliable_sequence: Some(reliable_sequence),
        content,
        content_bit_count,
        bunch,
        bunch_bit_count,
    });
    Ok(())
}

fn encode_actor_property_content(
    payload: Vec<u8>,
    payload_bit_count: usize,
) -> Result<(Vec<u8>, usize), String> {
    encode_actor_content_block(
        &ActorContentBlock {
            has_property_payload: true,
            object: ActorContentObject::Actor,
            payload,
            payload_bit_count,
        },
        false,
        false,
    )
}

fn encode_player_state_rpc_content(
    handle: u32,
    payload: Vec<u8>,
    payload_bit_count: usize,
) -> Result<(Vec<u8>, usize), String> {
    let (command, command_bit_count) = encode_replication_command(&ReplicationCommand {
        handle,
        handle_max: OP_PLAYER_STATE_SERIALIZE_INT_MAX,
        payload,
        payload_bit_count,
    })?;
    encode_actor_content_block(
        &ActorContentBlock {
            has_property_payload: false,
            object: ActorContentObject::Actor,
            payload: command,
            payload_bit_count: command_bit_count,
        },
        false,
        false,
    )
}

fn class_reference(
    class: BotClassNetGuids,
    package_path: &str,
    class_name: &str,
) -> NetObjectReference {
    let package = NetObjectReference {
        net_guid: class.package,
        flags: 1,
        outer: Some(Box::new(NetObjectReference::mapped(0))),
        path: package_path.into(),
        network_checksum: None,
    };
    NetObjectReference {
        net_guid: class.class,
        flags: 1,
        outer: Some(Box::new(package)),
        path: class_name.into(),
        network_checksum: None,
    }
}

fn subobject_reference(owner_net_guid: u32, subobject: &BotSubobjectExport) -> NetObjectReference {
    let mut outer = NetObjectReference::mapped(owner_net_guid);
    outer.flags = 2;
    let mut component = NetObjectReference::mapped(subobject.net_guid);
    component.flags = 3;
    component.outer = Some(Box::new(outer));
    component.path = subobject.path.clone();
    component
}

fn player_state_snapshot(input: &ExplicitBotConfig) -> BotPlayerStateSnapshot {
    BotPlayerStateSnapshot {
        net_guid: input.player_state_net_guid,
        owner_net_guid: input.controller_net_guid,
        is_a_bot: true,
        player_id: input.player_id,
        team: input.team,
        client_login_id: input.client_login_id.clone(),
        player_bot_name: input.player_bot_name.clone(),
        hero_id: input.hero_id.clone(),
        hero_skin_id: input.hero_skin_id.clone(),
        is_hero_lock_in: input.is_hero_lock_in,
        desired_lane_position: input.lane,
        selected_lane_position: input.lane,
    }
}

fn validate_runtime(runtime: &BotReplicationRuntime) -> Result<(), String> {
    validate_dynamic_net_guid(runtime.game_state_net_guid, "GameState")?;
    validate_static_net_guid(runtime.level_net_guid, "level")?;
    for (name, class) in [
        ("Moba AIController", runtime.moba_class),
        ("OP_PlayerState", runtime.player_state_class),
    ] {
        validate_static_net_guid(class.class, "class")?;
        validate_static_net_guid(class.package, "package")?;
        if class.class == class.package {
            return Err(format!("{name} class and package NetGUIDs must differ"));
        }
    }
    let static_guids = [
        runtime.level_net_guid,
        runtime.moba_class.class,
        runtime.moba_class.package,
        runtime.player_state_class.class,
        runtime.player_state_class.package,
    ];
    let unique = static_guids.iter().copied().collect::<HashSet<_>>();
    if unique.len() != static_guids.len() {
        return Err("level, Moba class/package and PS class/package NetGUIDs must differ".into());
    }
    if runtime.max_packet_bytes == 0 || runtime.max_packet_bytes > DEFAULT_BOT_MAX_PACKET_BYTES {
        return Err("bot plan maximum packet size must be between 1 and 1024".into());
    }
    Ok(())
}

fn validate_input(
    input: &ExplicitBotConfig,
    index: usize,
    used_net_guids: &mut HashSet<u32>,
    used_channels: &mut HashSet<u32>,
    used_player_ids: &mut HashSet<u32>,
) -> Result<(), String> {
    validate_player_id(input.player_id).map_err(|error| format!("bot {index}: {error}"))?;
    if !used_player_ids.insert(input.player_id) {
        return Err(format!(
            "bot {index}: PlayerId {} is already used",
            input.player_id
        ));
    }
    validate_explicit_string(&input.client_login_id, "ClientLoginID")
        .map_err(|error| format!("bot {index}: {error}"))?;
    validate_explicit_string(&input.player_bot_name, "PlayerBotName")
        .map_err(|error| format!("bot {index}: {error}"))?;
    validate_network_name(&input.hero_id, "HeroID")?;
    validate_network_name(&input.hero_skin_id, "HeroSkinID")?;
    for (name, net_guid) in [
        ("AIController", input.controller_net_guid),
        ("PlayerState", input.player_state_net_guid),
    ] {
        validate_dynamic_net_guid(net_guid, name)
            .map_err(|error| format!("bot {index}: {error}"))?;
        if !used_net_guids.insert(net_guid) {
            return Err(format!(
                "bot {index}: {name} NetGUID {net_guid} is already used"
            ));
        }
    }
    for (subobject_index, subobject) in input.controller_subobject_exports.iter().enumerate() {
        validate_dynamic_net_guid(subobject.net_guid, "AIController subobject")
            .map_err(|error| format!("bot {index}: {error}"))?;
        if subobject.path.is_empty() || subobject.path.contains('\0') {
            return Err(format!(
                "bot {index}: controller subobject export {subobject_index} requires a nonempty path without NUL"
            ));
        }
        if !used_net_guids.insert(subobject.net_guid) {
            return Err(format!(
                "bot {index}: controller subobject NetGUID {} is already used",
                subobject.net_guid
            ));
        }
    }
    for (name, channel) in [
        ("AIController", input.controller_channel),
        ("PlayerState", input.player_state_channel),
    ] {
        if channel == 0 || channel >= 1024 {
            return Err(format!(
                "bot {index}: {name} channel must be between 1 and 1023"
            ));
        }
        if !used_channels.insert(channel) {
            return Err(format!(
                "bot {index}: {name} channel {channel} is already used"
            ));
        }
    }
    if input.controller_open_sequence >= 0x400 || input.player_state_open_sequence >= 0x400 {
        return Err(format!(
            "bot {index}: open reliable sequences must fit ten bits"
        ));
    }
    Ok(())
}

fn validate_player_id(player_id: u32) -> Result<(), String> {
    if player_id > i32::MAX as u32 {
        return Err("generic bot PlayerId must fit the native signed 32-bit value".into());
    }
    Ok(())
}

fn validate_dynamic_net_guid(net_guid: u32, name: &str) -> Result<(), String> {
    if net_guid < 2 || net_guid & 1 != 0 {
        return Err(format!("{name} requires a nonzero even dynamic NetGUID"));
    }
    Ok(())
}

fn validate_static_net_guid(net_guid: u32, name: &str) -> Result<(), String> {
    if net_guid == 0 || net_guid & 1 == 0 {
        return Err(format!("{name} requires a nonzero odd static NetGUID"));
    }
    Ok(())
}

fn validate_network_name(value: &NetworkName, name: &str) -> Result<(), String> {
    match value {
        NetworkName::Mapped(0) => Err(format!("explicit bot {name} cannot be mapped zero")),
        NetworkName::Mapped(_) => Ok(()),
        NetworkName::Unmapped { name: value, .. } if value.is_empty() || value.contains('\0') => {
            Err(format!(
                "explicit bot {name} requires a nonempty unmapped name without NUL"
            ))
        }
        NetworkName::Unmapped { .. } => Ok(()),
    }
}

fn validate_explicit_string(value: &str, name: &str) -> Result<(), String> {
    if value.is_empty() {
        return Err(format!(
            "explicit bot {name} is required; no fallback is generated"
        ));
    }
    if value.contains('\0') {
        return Err(format!("explicit bot {name} cannot contain NUL"));
    }
    let units = value.encode_utf16().count();
    if units >= i32::MAX as usize {
        return Err(format!(
            "explicit bot {name} exceeds the Unreal string limit"
        ));
    }
    Ok(())
}

fn write_net_string(writer: &mut BitWriter, value: &str) -> Result<(), String> {
    if value.is_empty() {
        writer.write_bytes(&0_i32.to_le_bytes());
        return Ok(());
    }
    let units = value.encode_utf16().collect::<Vec<_>>();
    let count = i32::try_from(units.len() + 1)
        .map_err(|_| "Unreal string exceeds the signed 32-bit length limit")?;
    if units.iter().all(|&unit| unit <= 0x7f) {
        writer.write_bytes(&count.to_le_bytes());
        for unit in units {
            writer.write_u8(unit as u8);
        }
        writer.write_u8(0);
    } else {
        writer.write_bytes(&(-count).to_le_bytes());
        for unit in units {
            writer.write_bytes(&unit.to_le_bytes());
        }
        writer.write_bytes(&0_u16.to_le_bytes());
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

    fn write_u8(&mut self, value: u8) {
        self.write_bytes(&[value]);
    }

    fn write_bytes(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            for bit in 0..8 {
                self.write_bit(byte & (1 << bit) != 0);
            }
        }
    }

    fn write_packed(&mut self, mut value: u32) {
        loop {
            let remaining = value >> 7;
            self.write_u8(((value & 0x7f) << 1) as u8 | u8::from(remaining != 0));
            if remaining == 0 {
                break;
            }
            value = remaining;
        }
    }

    fn finish(self) -> (Vec<u8>, usize) {
        (self.bytes, self.bit_count)
    }
}
