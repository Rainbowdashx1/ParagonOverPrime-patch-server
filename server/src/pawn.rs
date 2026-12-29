use crate::unreal::{
    ClientRestartParams, DynamicActorSpawnTransform, NetObjectReference,
    OnPossessToBattleCharacterParams, decode_server_acknowledge_possession_content,
    encode_actor_owner_content, encode_client_restart_content, encode_connected_identity_packet,
    encode_controller_pawn_content, encode_dynamic_actor_open_payload_with_transform,
    encode_on_possess_to_battle_character_content, encode_oodle_uncompressed_packet,
    encode_pawn_controller_content, encode_pawn_player_state_content,
    encode_player_state_controlling_character_content,
    encode_unmapped_reliable_actor_bunch_on_channel,
    encode_unmapped_reliable_actor_open_bunch_on_channel_with_exports,
    encode_unreliable_actor_bunch_on_channel,
};

pub const BASE_HERO_SKIN_ID: u32 = 1_002_001;
pub const BASE_HERO_GROUP_ID: u32 = 1002;
pub const BASE_HERO_PACKAGE_PATH: &str = "/Game/InGame/Heroes/Hero_Twinblast";
pub const BASE_HERO_CLASS_NAME: &str = "Hero_Twinblast_C";
pub const BASE_HERO_CLASS_PATH: &str = "/Game/InGame/Heroes/Hero_Twinblast.Hero_Twinblast_C";
pub const DEFAULT_MAX_PACKET_BYTES: u32 = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OnPossessToBattleStepConfig {
    pub reliable_sequence: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PawnSpawnPlanConfig {
    pub actor_net_guid: u32,
    pub skill_component_net_guid: Option<u32>,
    pub inventory_manager_net_guid: Option<u32>,
    pub class_net_guid: u32,
    pub package_net_guid: u32,
    pub level_net_guid: u32,
    pub player_controller_net_guid: u32,
    pub player_state_net_guid: u32,
    pub pawn_channel: u32,
    pub player_controller_channel: u32,
    pub player_state_channel: u32,
    pub pawn_open_sequence: u32,
    pub client_restart_sequence: u32,
    pub on_possess_to_battle: Option<OnPossessToBattleStepConfig>,
    pub max_packet_bytes: u32,
}

impl PawnSpawnPlanConfig {
    pub fn new(actor_net_guid: u32, class_net_guid: u32, package_net_guid: u32) -> Self {
        Self {
            actor_net_guid,
            skill_component_net_guid: None,
            inventory_manager_net_guid: None,
            class_net_guid,
            package_net_guid,
            level_net_guid: 5,
            player_controller_net_guid: 4,
            player_state_net_guid: 6,
            pawn_channel: 5,
            player_controller_channel: 1,
            player_state_channel: 4,
            pawn_open_sequence: 1,
            client_restart_sequence: 3,
            on_possess_to_battle: None,
            max_packet_bytes: DEFAULT_MAX_PACKET_BYTES,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PawnPlanStepKind {
    OpenPawn,
    PawnOwner,
    PawnPlayerState,
    PawnController,
    ControllerPawn,
    PlayerStateControllingCharacter,
    ClientRestart,
    OnPossessToBattleCharacter,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PawnPlanStep {
    pub kind: PawnPlanStepKind,
    pub channel_index: u32,
    pub reliable: bool,
    pub reliable_sequence: Option<u32>,
    pub payload: Vec<u8>,
    pub payload_bit_count: usize,
    pub bunch: Vec<u8>,
    pub bunch_bit_count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PawnPlanIndices {
    pub open_pawn: usize,
    pub pawn_owner: usize,
    pub pawn_player_state: usize,
    pub pawn_controller: usize,
    pub controller_pawn: usize,
    pub player_state_controlling_character: usize,
    pub client_restart: usize,
    pub on_possess_to_battle: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PawnSpawnPlan {
    pub config: PawnSpawnPlanConfig,
    pub transform: DynamicActorSpawnTransform,
    pub mappings: Vec<NetObjectReference>,
    pub steps: Vec<PawnPlanStep>,
    pub indices: PawnPlanIndices,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PawnAcknowledgement {
    pub pawn_net_guid: u32,
    pub player_controller_channel: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PacketizationConfig {
    pub initial_packet_sequence: u16,
    pub ack_sequence: u16,
    pub history: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlannedDatagram {
    pub step_index: usize,
    pub packet_sequence: u16,
    pub bytes: Vec<u8>,
}

impl PawnSpawnPlan {
    pub fn new(
        config: PawnSpawnPlanConfig,
        transform: DynamicActorSpawnTransform,
    ) -> Result<Self, String> {
        validate_config(&config)?;
        if transform.location.is_none() || transform.rotation.is_none() {
            return Err("Pawn plan requires explicit Location and Rotation".into());
        }

        let mappings = hero_class_mappings(&config);
        let (open_payload, open_payload_bits) = encode_dynamic_actor_open_payload_with_transform(
            &mappings,
            config.actor_net_guid,
            config.level_net_guid,
            config.class_net_guid,
            &transform,
        )?;
        let (open_bunch, open_bunch_bits) =
            encode_unmapped_reliable_actor_open_bunch_on_channel_with_exports(
                &open_payload,
                open_payload_bits,
                config.pawn_channel,
                config.pawn_open_sequence,
                config.max_packet_bytes,
            )?;
        let mut steps = vec![PawnPlanStep {
            kind: PawnPlanStepKind::OpenPawn,
            channel_index: config.pawn_channel,
            reliable: true,
            reliable_sequence: Some(config.pawn_open_sequence),
            payload: open_payload,
            payload_bit_count: open_payload_bits,
            bunch: open_bunch,
            bunch_bit_count: open_bunch_bits,
        }];

        push_unreliable_step(
            &mut steps,
            PawnPlanStepKind::PawnOwner,
            config.pawn_channel,
            encode_actor_owner_content(config.player_controller_net_guid)?,
            config.max_packet_bytes,
        )?;
        push_unreliable_step(
            &mut steps,
            PawnPlanStepKind::PawnPlayerState,
            config.pawn_channel,
            encode_pawn_player_state_content(config.player_state_net_guid)?,
            config.max_packet_bytes,
        )?;
        push_unreliable_step(
            &mut steps,
            PawnPlanStepKind::PawnController,
            config.pawn_channel,
            encode_pawn_controller_content(config.player_controller_net_guid)?,
            config.max_packet_bytes,
        )?;
        push_unreliable_step(
            &mut steps,
            PawnPlanStepKind::ControllerPawn,
            config.player_controller_channel,
            encode_controller_pawn_content(config.actor_net_guid)?,
            config.max_packet_bytes,
        )?;
        push_unreliable_step(
            &mut steps,
            PawnPlanStepKind::PlayerStateControllingCharacter,
            config.player_state_channel,
            encode_player_state_controlling_character_content(config.actor_net_guid)?,
            config.max_packet_bytes,
        )?;

        let restart = ClientRestartParams {
            new_pawn: Some(NetObjectReference::mapped(config.actor_net_guid)),
        };
        push_reliable_step(
            &mut steps,
            PawnPlanStepKind::ClientRestart,
            config.player_controller_channel,
            config.client_restart_sequence,
            encode_client_restart_content(&restart)?,
            config.max_packet_bytes,
        )?;

        let on_possess_to_battle = if let Some(optional) = config.on_possess_to_battle {
            let params = OnPossessToBattleCharacterParams {
                in_character: Some(NetObjectReference::mapped(config.actor_net_guid)),
            };
            push_reliable_step(
                &mut steps,
                PawnPlanStepKind::OnPossessToBattleCharacter,
                config.player_state_channel,
                optional.reliable_sequence,
                encode_on_possess_to_battle_character_content(&params)?,
                config.max_packet_bytes,
            )?;
            Some(steps.len() - 1)
        } else {
            None
        };

        let indices = PawnPlanIndices {
            open_pawn: 0,
            pawn_owner: 1,
            pawn_player_state: 2,
            pawn_controller: 3,
            controller_pawn: 4,
            player_state_controlling_character: 5,
            client_restart: 6,
            on_possess_to_battle,
        };
        Ok(Self {
            config,
            transform,
            mappings,
            steps,
            indices,
        })
    }

    pub fn open_step(&self) -> &PawnPlanStep {
        &self.steps[self.indices.open_pawn]
    }

    pub fn client_restart_step(&self) -> &PawnPlanStep {
        &self.steps[self.indices.client_restart]
    }

    pub fn validate_ack(
        &self,
        channel_index: u32,
        data: &[u8],
        bit_count: usize,
    ) -> Result<PawnAcknowledgement, String> {
        if channel_index != self.config.player_controller_channel {
            return Err("ACK66 arrived on a channel outside this Pawn plan".into());
        }
        let (params, consumed) = decode_server_acknowledge_possession_content(data, bit_count)?;
        if consumed != bit_count {
            return Err("ACK66 content has trailing bits".into());
        }
        let pawn = params
            .pawn
            .ok_or("ACK66 requires a present Pawn reference")?;
        if pawn != NetObjectReference::mapped(self.config.actor_net_guid) {
            return Err("ACK66 Pawn is not the exact mapped Pawn of this plan".into());
        }
        Ok(PawnAcknowledgement {
            pawn_net_guid: self.config.actor_net_guid,
            player_controller_channel: channel_index,
        })
    }

    pub fn packetize(&self, config: &PacketizationConfig) -> Result<Vec<PlannedDatagram>, String> {
        let mut datagrams = Vec::with_capacity(self.steps.len());
        let mut packet_sequence = config.initial_packet_sequence;
        for (step_index, step) in self.steps.iter().enumerate() {
            let (identity, _) = encode_connected_identity_packet(
                packet_sequence,
                config.ack_sequence,
                &config.history,
                &step.bunch,
                step.bunch_bit_count,
            )?;
            let bytes = encode_oodle_uncompressed_packet(&identity, 0)?;
            if bytes.len() > self.config.max_packet_bytes as usize {
                return Err(format!(
                    "packetized Pawn step {} exceeds {} bytes",
                    step_index, self.config.max_packet_bytes
                ));
            }
            datagrams.push(PlannedDatagram {
                step_index,
                packet_sequence,
                bytes,
            });
            packet_sequence = packet_sequence.wrapping_add(1) & 0x3fff;
        }
        Ok(datagrams)
    }
}

fn hero_class_mappings(config: &PawnSpawnPlanConfig) -> Vec<NetObjectReference> {
    let package = NetObjectReference {
        net_guid: config.package_net_guid,
        flags: 1,
        outer: Some(Box::new(NetObjectReference::mapped(0))),
        path: BASE_HERO_PACKAGE_PATH.into(),
        network_checksum: None,
    };
    vec![NetObjectReference {
        net_guid: config.class_net_guid,
        flags: 1,
        outer: Some(Box::new(package)),
        path: BASE_HERO_CLASS_NAME.into(),
        network_checksum: None,
    }]
}

fn push_unreliable_step(
    steps: &mut Vec<PawnPlanStep>,
    kind: PawnPlanStepKind,
    channel_index: u32,
    payload: (Vec<u8>, usize),
    max_packet_bytes: u32,
) -> Result<(), String> {
    let (payload, payload_bit_count) = payload;
    let (bunch, bunch_bit_count) = encode_unreliable_actor_bunch_on_channel(
        &payload,
        payload_bit_count,
        channel_index,
        max_packet_bytes,
    )?;
    steps.push(PawnPlanStep {
        kind,
        channel_index,
        reliable: false,
        reliable_sequence: None,
        payload,
        payload_bit_count,
        bunch,
        bunch_bit_count,
    });
    Ok(())
}

fn push_reliable_step(
    steps: &mut Vec<PawnPlanStep>,
    kind: PawnPlanStepKind,
    channel_index: u32,
    reliable_sequence: u32,
    payload: (Vec<u8>, usize),
    max_packet_bytes: u32,
) -> Result<(), String> {
    let (payload, payload_bit_count) = payload;
    let (bunch, bunch_bit_count) = encode_unmapped_reliable_actor_bunch_on_channel(
        &payload,
        payload_bit_count,
        channel_index,
        reliable_sequence,
        max_packet_bytes,
    )?;
    steps.push(PawnPlanStep {
        kind,
        channel_index,
        reliable: true,
        reliable_sequence: Some(reliable_sequence),
        payload,
        payload_bit_count,
        bunch,
        bunch_bit_count,
    });
    Ok(())
}

fn validate_config(config: &PawnSpawnPlanConfig) -> Result<(), String> {
    if config.actor_net_guid < 2 || config.actor_net_guid & 1 != 0 {
        return Err("Pawn plan actor must use a nonzero even NetGUID".into());
    }
    if let Some(component) = config.skill_component_net_guid {
        if component < 2 || component & 1 != 0 {
            return Err("Pawn plan SkillComponent must use a nonzero even NetGUID".into());
        }
        if component == config.actor_net_guid {
            return Err("Pawn plan actor and SkillComponent NetGUIDs must be distinct".into());
        }
    }
    if let Some(manager) = config.inventory_manager_net_guid {
        if manager < 2 || manager & 1 != 0 {
            return Err("Pawn plan InventoryManager must use a nonzero even NetGUID".into());
        }
        if manager == config.actor_net_guid || config.skill_component_net_guid == Some(manager) {
            return Err(
                "Pawn plan InventoryManager NetGUID collides with its Pawn components".into(),
            );
        }
    }
    if config.class_net_guid == 0
        || config.package_net_guid == 0
        || config.level_net_guid == 0
        || config.player_controller_net_guid == 0
        || config.player_state_net_guid == 0
    {
        return Err("Pawn plan requires nonzero class/package/level/PC/PS NetGUIDs".into());
    }
    if config.actor_net_guid == config.class_net_guid
        || config.actor_net_guid == config.package_net_guid
        || config.class_net_guid == config.package_net_guid
    {
        return Err("Pawn plan actor, class and package NetGUIDs must be distinct".into());
    }
    for channel in [
        config.pawn_channel,
        config.player_controller_channel,
        config.player_state_channel,
    ] {
        if channel == 0 || channel >= 1024 {
            return Err("Pawn plan channels must be between 1 and 1023".into());
        }
    }
    if config.pawn_channel == config.player_controller_channel
        || config.pawn_channel == config.player_state_channel
        || config.player_controller_channel == config.player_state_channel
    {
        return Err("Pawn, PC and PS channels must be distinct".into());
    }
    if config.pawn_open_sequence >= 0x400 || config.client_restart_sequence >= 0x400 {
        return Err("Pawn plan reliable sequences must fit ten bits".into());
    }
    if config
        .on_possess_to_battle
        .is_some_and(|optional| optional.reliable_sequence >= 0x400)
    {
        return Err("PS71 reliable sequence must fit ten bits".into());
    }
    if config.max_packet_bytes == 0 || config.max_packet_bytes > DEFAULT_MAX_PACKET_BYTES {
        return Err("Pawn plan maximum packet size must be between 1 and 1024".into());
    }
    Ok(())
}
