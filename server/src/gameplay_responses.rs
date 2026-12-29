#![forbid(unsafe_code)]

pub const OP_PLAYER_CONTROLLER_HANDLE_MAX: u32 = 212;
pub const OP_SKILL_COMPONENT_HANDLE_MAX: u32 = 41;

pub const RESPONSE_TARGET_STAT_INFO_HANDLE: u32 = 155;
pub const ON_SERVER_SIDE_CAST_SKILL_FAILED_HANDLE: u32 = 21;
pub const PLAY_SKILL_NETWORK_ERROR_HANDLE: u32 = 25;
pub const REQUEST_CANCEL_ATTACK_FUNCTION_HANDLE: u32 = 29;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NetworkName {
    Mapped(u32),
    Unmapped { name: String, number: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum StatusType {
    None = 0,
    Health = 1,
    Mana = 2,
    HealthRegen = 3,
    ManaRegen = 4,
    PhysicalPower = 5,
    MagicalPower = 6,
    AttackSpeed = 7,
    MovementSpeed = 8,
    JumpZVelocity = 9,
    NormalLifesteal = 10,
    SkillPhysicalLifesteal = 11,
    SkillMagicalLifesteal = 12,
    AllLifesteal = 13,
    Cooldown = 14,
    SpellCooldown = 15,
    PhysicalProtection = 16,
    MagicalProtection = 17,
    PhysicalPenetrationValue = 18,
    PhysicalPenetrationPercent = 19,
    MagicalPenetrationValue = 20,
    MagicalPenetrationPercent = 21,
    CriticalChance = 22,
    CriticalDamage = 23,
    Ccr = 24,
    Range = 25,
    Splash = 26,
    CriticalDamageProtection = 27,
    IncomingDamageIncrement = 28,
    IncomingDamageDecrement = 29,
    OutgoingDamageIncrement = 30,
    OutgoingDamageDecrement = 31,
    Energy = 32,
    EnergyRegen = 33,
    Max = 34,
}

impl TryFrom<u8> for StatusType {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::None),
            1 => Ok(Self::Health),
            2 => Ok(Self::Mana),
            3 => Ok(Self::HealthRegen),
            4 => Ok(Self::ManaRegen),
            5 => Ok(Self::PhysicalPower),
            6 => Ok(Self::MagicalPower),
            7 => Ok(Self::AttackSpeed),
            8 => Ok(Self::MovementSpeed),
            9 => Ok(Self::JumpZVelocity),
            10 => Ok(Self::NormalLifesteal),
            11 => Ok(Self::SkillPhysicalLifesteal),
            12 => Ok(Self::SkillMagicalLifesteal),
            13 => Ok(Self::AllLifesteal),
            14 => Ok(Self::Cooldown),
            15 => Ok(Self::SpellCooldown),
            16 => Ok(Self::PhysicalProtection),
            17 => Ok(Self::MagicalProtection),
            18 => Ok(Self::PhysicalPenetrationValue),
            19 => Ok(Self::PhysicalPenetrationPercent),
            20 => Ok(Self::MagicalPenetrationValue),
            21 => Ok(Self::MagicalPenetrationPercent),
            22 => Ok(Self::CriticalChance),
            23 => Ok(Self::CriticalDamage),
            24 => Ok(Self::Ccr),
            25 => Ok(Self::Range),
            26 => Ok(Self::Splash),
            27 => Ok(Self::CriticalDamageProtection),
            28 => Ok(Self::IncomingDamageIncrement),
            29 => Ok(Self::IncomingDamageDecrement),
            30 => Ok(Self::OutgoingDamageIncrement),
            31 => Ok(Self::OutgoingDamageDecrement),
            32 => Ok(Self::Energy),
            33 => Ok(Self::EnergyRegen),
            34 => Ok(Self::Max),
            _ => Err(format!("EStatusType value {value} is outside 0..34")),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CanUseSkillResult {
    CanUse = 0,
    CasterInvalid = 1,
    NoSkillTable = 2,
    SkillBlock = 3,
    NoTargetSelectInstant = 4,
    CastBanAnotherSkill = 5,
    ActionBanAnotherSkill = 6,
    NoCharge = 7,
    CanLockInput = 8,
    SilenceDebuff = 9,
    UseableCheckMove = 10,
    CantUsePassive = 11,
    CanCastInAir = 12,
    CanCastInHardCc = 13,
    GlobalCoolTime = 14,
    CoolTime = 15,
    ResourceCheck = 16,
    CurrentlyChargingAnotherSkill = 17,
    NotOwningItem = 18,
    PreviousSkillWaitingConfirmation = 19,
    PreviousClientPredictionSkillNotFinished = 20,
    CanUseAnotherMoveSkill = 21,
    CastCondition = 22,
    HackSuspicion = 23,
    CantUseByCollisionCheck = 24,
    MapTableSkillSlotToLock = 25,
    Paused = 26,
    CasterIsStructure = 27,
}

impl TryFrom<u8> for CanUseSkillResult {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::CanUse),
            1 => Ok(Self::CasterInvalid),
            2 => Ok(Self::NoSkillTable),
            3 => Ok(Self::SkillBlock),
            4 => Ok(Self::NoTargetSelectInstant),
            5 => Ok(Self::CastBanAnotherSkill),
            6 => Ok(Self::ActionBanAnotherSkill),
            7 => Ok(Self::NoCharge),
            8 => Ok(Self::CanLockInput),
            9 => Ok(Self::SilenceDebuff),
            10 => Ok(Self::UseableCheckMove),
            11 => Ok(Self::CantUsePassive),
            12 => Ok(Self::CanCastInAir),
            13 => Ok(Self::CanCastInHardCc),
            14 => Ok(Self::GlobalCoolTime),
            15 => Ok(Self::CoolTime),
            16 => Ok(Self::ResourceCheck),
            17 => Ok(Self::CurrentlyChargingAnotherSkill),
            18 => Ok(Self::NotOwningItem),
            19 => Ok(Self::PreviousSkillWaitingConfirmation),
            20 => Ok(Self::PreviousClientPredictionSkillNotFinished),
            21 => Ok(Self::CanUseAnotherMoveSkill),
            22 => Ok(Self::CastCondition),
            23 => Ok(Self::HackSuspicion),
            24 => Ok(Self::CantUseByCollisionCheck),
            25 => Ok(Self::MapTableSkillSlotToLock),
            26 => Ok(Self::Paused),
            27 => Ok(Self::CasterIsStructure),
            _ => Err(format!("ECanUseSkillResult value {value} is outside 0..27")),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SkillSlot {
    None = 0,
    NoneIgnoreCoolTime = 1,
    BaseAttack = 2,
    Q = 3,
    Rmb = 4,
    E = 5,
    Ultimate = 6,
    SpellSlot1 = 7,
    SpellSlot2 = 8,
    ItemInventoryActiveSlot1 = 9,
    ItemInventoryActiveSlot2 = 10,
    ItemInventorySlot1 = 11,
    ItemInventorySlot2 = 12,
    ItemInventorySlot3 = 13,
    ItemInventorySlot4 = 14,
    ItemInventorySlot5 = 15,
    ItemInventorySlot6 = 16,
    ItemInventorySlot7 = 17,
    Passive = 18,
    Recall = 19,
    TravelMode = 20,
    TravelModeCancel = 21,
    Taunt = 22,
    OrbDropSkill = 23,
    BlueBuffSkill = 24,
    RedBuffSkill = 25,
    SpritSkill = 26,
    RiverBuffSkill = 27,
    GreenBuffSkill = 28,
    PurpleBuffSkill = 29,
    JumpPadSkill = 30,
    ManaStackItem = 31,
    GuardianShockWave = 32,
    GuardianSkill = 33,
    ElixirSkill = 34,
    MapSkinSkill = 35,
    WardSkill = 36,
    OutGameItem = 37,
    Max = 38,
}

impl TryFrom<u8> for SkillSlot {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::None),
            1 => Ok(Self::NoneIgnoreCoolTime),
            2 => Ok(Self::BaseAttack),
            3 => Ok(Self::Q),
            4 => Ok(Self::Rmb),
            5 => Ok(Self::E),
            6 => Ok(Self::Ultimate),
            7 => Ok(Self::SpellSlot1),
            8 => Ok(Self::SpellSlot2),
            9 => Ok(Self::ItemInventoryActiveSlot1),
            10 => Ok(Self::ItemInventoryActiveSlot2),
            11 => Ok(Self::ItemInventorySlot1),
            12 => Ok(Self::ItemInventorySlot2),
            13 => Ok(Self::ItemInventorySlot3),
            14 => Ok(Self::ItemInventorySlot4),
            15 => Ok(Self::ItemInventorySlot5),
            16 => Ok(Self::ItemInventorySlot6),
            17 => Ok(Self::ItemInventorySlot7),
            18 => Ok(Self::Passive),
            19 => Ok(Self::Recall),
            20 => Ok(Self::TravelMode),
            21 => Ok(Self::TravelModeCancel),
            22 => Ok(Self::Taunt),
            23 => Ok(Self::OrbDropSkill),
            24 => Ok(Self::BlueBuffSkill),
            25 => Ok(Self::RedBuffSkill),
            26 => Ok(Self::SpritSkill),
            27 => Ok(Self::RiverBuffSkill),
            28 => Ok(Self::GreenBuffSkill),
            29 => Ok(Self::PurpleBuffSkill),
            30 => Ok(Self::JumpPadSkill),
            31 => Ok(Self::ManaStackItem),
            32 => Ok(Self::GuardianShockWave),
            33 => Ok(Self::GuardianSkill),
            34 => Ok(Self::ElixirSkill),
            35 => Ok(Self::MapSkinSkill),
            36 => Ok(Self::WardSkill),
            37 => Ok(Self::OutGameItem),
            38 => Ok(Self::Max),
            _ => Err(format!("ESkillSlot value {value} is outside 0..38")),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SlotDataType {
    Unset = 0,
    Item = 1,
    Skill = 2,
    Spell = 3,
}

impl TryFrom<u8> for SlotDataType {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Unset),
            1 => Ok(Self::Item),
            2 => Ok(Self::Skill),
            3 => Ok(Self::Spell),
            _ => Err(format!("ESlotDataType value {value} is outside 0..3")),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SkillPreparationStatus {
    Started = 0,
    StoppedCasted = 1,
    StoppedUserCanceled = 2,
    StoppedInterrupted = 3,
}

impl TryFrom<u8> for SkillPreparationStatus {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Started),
            1 => Ok(Self::StoppedCasted),
            2 => Ok(Self::StoppedUserCanceled),
            3 => Ok(Self::StoppedInterrupted),
            _ => Err(format!("skill preparation status {value} is outside 0..3")),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotData {
    pub replicated_table_unique_index: i32,
    pub slot: SkillSlot,
    pub data_type: SlotDataType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetText {
    Empty,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CanUseReason {
    pub reason_type: CanUseSkillResult,
    pub reason_argument: SlotData,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SkillCanUseResult {
    pub cant_use_reasons: Vec<CanUseReason>,
    pub result: NetworkName,
    pub result_value: f32,
    pub result_string_override: NetText,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ServerSideCastSkillFailedParams {
    pub slot_data: Option<SlotData>,
    pub result: Option<SkillCanUseResult>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CancelAttackParams {
    pub skill_table_unique_index: Option<i32>,
    pub preparation_state_finished_reason: Option<SkillPreparationStatus>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TargetStatInfoResponse {
    pub target_player_base_net_guid: Option<u32>,
    pub stat_map_keys: Option<Vec<StatusType>>,
    pub stat_map_values: Option<Vec<f32>>,
}

impl TargetStatInfoResponse {
    pub const fn handle(&self) -> u32 {
        RESPONSE_TARGET_STAT_INFO_HANDLE
    }

    pub const fn is_reliable(&self) -> bool {
        true
    }

    pub fn encode_params(&self) -> Result<(Vec<u8>, usize), String> {
        let mut writer = BitWriter::default();
        write_optional_mapped_object(&mut writer, self.target_player_base_net_guid)?;
        writer.bit(self.stat_map_keys.is_some());
        if let Some(keys) = &self.stat_map_keys {
            write_array_len(&mut writer, keys.len(), "target stat key")?;
            for key in keys {
                writer.bits(*key as u8 as u64, 6);
            }
        }
        writer.bit(self.stat_map_values.is_some());
        if let Some(values) = &self.stat_map_values {
            write_array_len(&mut writer, values.len(), "target stat value")?;
            for value in values {
                writer.f32(*value);
            }
        }
        Ok(writer.finish())
    }

    pub fn decode_params(data: &[u8], bit_len: usize) -> Result<Self, String> {
        let mut reader = BitReader::new(data, bit_len)?;
        let target_player_base_net_guid = read_optional_mapped_object(&mut reader)?;
        let stat_map_keys = if reader.bit()? {
            let count = read_array_len(&mut reader, 6, "target stat key")?;
            let mut keys = Vec::with_capacity(count);
            for _ in 0..count {
                keys.push(StatusType::try_from(reader.bits(6)? as u8)?);
            }
            Some(keys)
        } else {
            None
        };
        let stat_map_values = if reader.bit()? {
            let count = read_array_len(&mut reader, 32, "target stat value")?;
            let mut values = Vec::with_capacity(count);
            for _ in 0..count {
                values.push(reader.f32()?);
            }
            Some(values)
        } else {
            None
        };
        reader.finish()?;
        Ok(Self {
            target_player_base_net_guid,
            stat_map_keys,
            stat_map_values,
        })
    }

    pub fn encode_command(&self) -> Result<(Vec<u8>, usize), String> {
        let (bytes, bit_len) = self.encode_params()?;
        encode_command_parts(
            self.handle(),
            OP_PLAYER_CONTROLLER_HANDLE_MAX,
            &bytes,
            bit_len,
        )
    }

    pub fn decode_command(data: &[u8], bit_len: usize) -> Result<Self, String> {
        let (handle, payload) =
            decode_command_parts(data, bit_len, OP_PLAYER_CONTROLLER_HANDLE_MAX)?;
        if handle != RESPONSE_TARGET_STAT_INFO_HANDLE {
            return Err(format!(
                "PlayerController response handle {handle} is not ResponseTargetStatInfo"
            ));
        }
        Self::decode_params(payload.bytes(), payload.bit_len())
    }

    pub fn encode_content(&self) -> Result<(Vec<u8>, usize), String> {
        let (bytes, bit_len) = self.encode_command()?;
        encode_content_parts(ContentTarget::Actor, &bytes, bit_len)
    }

    pub fn decode_content(data: &[u8], bit_len: usize) -> Result<Self, String> {
        let (target, command) = decode_content_parts(data, bit_len)?;
        if target != ContentTarget::Actor {
            return Err("ResponseTargetStatInfo target is not the PlayerController actor".into());
        }
        let (handle, payload) = decode_command_parts(
            command.bytes(),
            command.bit_len(),
            OP_PLAYER_CONTROLLER_HANDLE_MAX,
        )?;
        if handle != RESPONSE_TARGET_STAT_INFO_HANDLE {
            return Err(format!(
                "PlayerController response handle {handle} is not ResponseTargetStatInfo"
            ));
        }
        Self::decode_params(payload.bytes(), payload.bit_len())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SkillGameplayResponse {
    OnServerSideCastSkillFailed(ServerSideCastSkillFailedParams),
    PlaySkillNetworkError,
    RequestCancelAttackFunction(CancelAttackParams),
}

impl SkillGameplayResponse {
    pub const fn handle(&self) -> u32 {
        match self {
            Self::OnServerSideCastSkillFailed(_) => ON_SERVER_SIDE_CAST_SKILL_FAILED_HANDLE,
            Self::PlaySkillNetworkError => PLAY_SKILL_NETWORK_ERROR_HANDLE,
            Self::RequestCancelAttackFunction(_) => REQUEST_CANCEL_ATTACK_FUNCTION_HANDLE,
        }
    }

    pub const fn is_reliable(&self) -> bool {
        match self {
            Self::OnServerSideCastSkillFailed(_) | Self::RequestCancelAttackFunction(_) => true,
            Self::PlaySkillNetworkError => false,
        }
    }

    pub fn encode_params(&self) -> Result<(Vec<u8>, usize), String> {
        let mut writer = BitWriter::default();
        match self {
            Self::OnServerSideCastSkillFailed(params) => {
                write_optional_slot_data(&mut writer, params.slot_data);
                writer.bit(params.result.is_some());
                if let Some(result) = &params.result {
                    write_skill_can_use_result(&mut writer, result)?;
                }
            }
            Self::PlaySkillNetworkError => {}
            Self::RequestCancelAttackFunction(params) => {
                writer.bit(params.skill_table_unique_index.is_some());
                if let Some(value) = params.skill_table_unique_index {
                    writer.u32(value as u32);
                }
                writer.bit(params.preparation_state_finished_reason.is_some());
                if let Some(value) = params.preparation_state_finished_reason {
                    writer.bits(value as u8 as u64, 2);
                }
            }
        }
        Ok(writer.finish())
    }

    pub fn decode_params(handle: u32, data: &[u8], bit_len: usize) -> Result<Self, String> {
        let mut reader = BitReader::new(data, bit_len)?;
        let response = match handle {
            ON_SERVER_SIDE_CAST_SKILL_FAILED_HANDLE => {
                let slot_data = read_optional_slot_data(&mut reader)?;
                let result = if reader.bit()? {
                    Some(read_skill_can_use_result(&mut reader)?)
                } else {
                    None
                };
                Self::OnServerSideCastSkillFailed(ServerSideCastSkillFailedParams {
                    slot_data,
                    result,
                })
            }
            PLAY_SKILL_NETWORK_ERROR_HANDLE => Self::PlaySkillNetworkError,
            REQUEST_CANCEL_ATTACK_FUNCTION_HANDLE => {
                let skill_table_unique_index = if reader.bit()? {
                    Some(reader.u32()? as i32)
                } else {
                    None
                };
                let preparation_state_finished_reason = if reader.bit()? {
                    Some(SkillPreparationStatus::try_from(reader.bits(2)? as u8)?)
                } else {
                    None
                };
                Self::RequestCancelAttackFunction(CancelAttackParams {
                    skill_table_unique_index,
                    preparation_state_finished_reason,
                })
            }
            _ => {
                return Err(format!(
                    "unsupported UOPSkillComponent response handle {handle}"
                ));
            }
        };
        reader.finish()?;
        Ok(response)
    }

    pub fn encode_command(&self) -> Result<(Vec<u8>, usize), String> {
        let (bytes, bit_len) = self.encode_params()?;
        encode_command_parts(
            self.handle(),
            OP_SKILL_COMPONENT_HANDLE_MAX,
            &bytes,
            bit_len,
        )
    }

    pub fn decode_command(data: &[u8], bit_len: usize) -> Result<Self, String> {
        let (handle, payload) = decode_command_parts(data, bit_len, OP_SKILL_COMPONENT_HANDLE_MAX)?;
        Self::decode_params(handle, payload.bytes(), payload.bit_len())
    }

    pub fn encode_content(&self, component_net_guid: u32) -> Result<(Vec<u8>, usize), String> {
        validate_component_net_guid(component_net_guid)?;
        let (bytes, bit_len) = self.encode_command()?;
        encode_content_parts(
            ContentTarget::SubObject(component_net_guid),
            &bytes,
            bit_len,
        )
    }

    pub fn decode_content(data: &[u8], bit_len: usize) -> Result<(u32, Self), String> {
        let (target, command) = decode_content_parts(data, bit_len)?;
        let ContentTarget::SubObject(component_net_guid) = target else {
            return Err("Skill response target is the channel actor".into());
        };
        validate_component_net_guid(component_net_guid)?;
        let (handle, payload) = decode_command_parts(
            command.bytes(),
            command.bit_len(),
            OP_SKILL_COMPONENT_HANDLE_MAX,
        )?;
        let response = Self::decode_params(handle, payload.bytes(), payload.bit_len())?;
        Ok((component_net_guid, response))
    }
}

fn write_skill_can_use_result(
    writer: &mut BitWriter,
    result: &SkillCanUseResult,
) -> Result<(), String> {
    write_array_len(writer, result.cant_use_reasons.len(), "cant-use reason")?;
    for reason in &result.cant_use_reasons {
        writer.bits(reason.reason_type as u8 as u64, 5);
        write_slot_data(writer, reason.reason_argument);
    }
    write_network_name(writer, &result.result)?;
    writer.f32(result.result_value);
    write_empty_net_text(writer, result.result_string_override);
    Ok(())
}

fn read_skill_can_use_result(reader: &mut BitReader<'_>) -> Result<SkillCanUseResult, String> {
    let count = read_array_len(reader, 45, "cant-use reason")?;
    let mut cant_use_reasons = Vec::with_capacity(count);
    for _ in 0..count {
        cant_use_reasons.push(CanUseReason {
            reason_type: CanUseSkillResult::try_from(reader.bits(5)? as u8)?,
            reason_argument: read_slot_data(reader)?,
        });
    }
    Ok(SkillCanUseResult {
        cant_use_reasons,
        result: read_network_name(reader)?,
        result_value: reader.f32()?,
        result_string_override: read_empty_net_text(reader)?,
    })
}

fn write_empty_net_text(writer: &mut BitWriter, value: NetText) {
    match value {
        NetText::Empty => {
            writer.u32(0);
            writer.u8(0xff);
        }
    }
}

fn read_empty_net_text(reader: &mut BitReader<'_>) -> Result<NetText, String> {
    if reader.u32()? != 0 {
        return Err("non-default FText flags are outside this minimal response codec".into());
    }
    if reader.u8()? != 0xff {
        return Err("non-empty FText histories are outside this minimal response codec".into());
    }
    Ok(NetText::Empty)
}

fn write_array_len(writer: &mut BitWriter, length: usize, name: &str) -> Result<(), String> {
    let count = u16::try_from(length).map_err(|_| format!("{name} array exceeds u16::MAX"))?;
    writer.u16(count);
    Ok(())
}

fn read_array_len(
    reader: &mut BitReader<'_>,
    minimum_element_bits: usize,
    name: &str,
) -> Result<usize, String> {
    let count = reader.u16()? as usize;
    if count > reader.remaining() / minimum_element_bits {
        return Err(format!("{name} array exceeds its remaining bits"));
    }
    Ok(count)
}

fn write_optional_slot_data(writer: &mut BitWriter, value: Option<SlotData>) {
    writer.bit(value.is_some());
    if let Some(value) = value {
        write_slot_data(writer, value);
    }
}

fn read_optional_slot_data(reader: &mut BitReader<'_>) -> Result<Option<SlotData>, String> {
    if reader.bit()? {
        Ok(Some(read_slot_data(reader)?))
    } else {
        Ok(None)
    }
}

fn write_slot_data(writer: &mut BitWriter, value: SlotData) {
    writer.u32(value.replicated_table_unique_index as u32);
    writer.bits(value.slot as u8 as u64, 6);
    writer.bits(value.data_type as u8 as u64, 2);
}

fn read_slot_data(reader: &mut BitReader<'_>) -> Result<SlotData, String> {
    Ok(SlotData {
        replicated_table_unique_index: reader.u32()? as i32,
        slot: SkillSlot::try_from(reader.bits(6)? as u8)?,
        data_type: SlotDataType::try_from(reader.bits(2)? as u8)?,
    })
}

fn write_optional_mapped_object(writer: &mut BitWriter, value: Option<u32>) -> Result<(), String> {
    writer.bit(value.is_some());
    if let Some(value) = value {
        write_mapped_object(writer, value)?;
    }
    Ok(())
}

fn read_optional_mapped_object(reader: &mut BitReader<'_>) -> Result<Option<u32>, String> {
    if reader.bit()? {
        Ok(Some(read_mapped_object(reader)?))
    } else {
        Ok(None)
    }
}

fn write_mapped_object(writer: &mut BitWriter, net_guid: u32) -> Result<(), String> {
    validate_mapped_guid(net_guid)?;
    writer.packed(net_guid);
    Ok(())
}

fn read_mapped_object(reader: &mut BitReader<'_>) -> Result<u32, String> {
    let net_guid = reader.packed()?;
    validate_mapped_guid(net_guid)?;
    Ok(net_guid)
}

fn validate_mapped_guid(net_guid: u32) -> Result<(), String> {
    if net_guid == 1 {
        return Err("inline NetGUID path exports are outside the mapped-object codec".into());
    }
    Ok(())
}

fn validate_component_net_guid(net_guid: u32) -> Result<(), String> {
    validate_mapped_guid(net_guid)?;
    if net_guid == 0 {
        return Err("SkillComponent response requires a non-null mapped NetGUID".into());
    }
    Ok(())
}

fn write_network_name(writer: &mut BitWriter, value: &NetworkName) -> Result<(), String> {
    match value {
        NetworkName::Mapped(index) => {
            writer.bit(true);
            writer.packed(*index);
        }
        NetworkName::Unmapped { name, number } => {
            writer.bit(false);
            write_net_string(writer, name)?;
            writer.u32(*number);
        }
    }
    Ok(())
}

fn read_network_name(reader: &mut BitReader<'_>) -> Result<NetworkName, String> {
    if reader.bit()? {
        Ok(NetworkName::Mapped(reader.packed()?))
    } else {
        Ok(NetworkName::Unmapped {
            name: read_net_string(reader)?,
            number: reader.u32()?,
        })
    }
}

fn write_net_string(writer: &mut BitWriter, value: &str) -> Result<(), String> {
    if value.is_empty() {
        writer.u32(0);
        return Ok(());
    }
    let units: Vec<u16> = value.encode_utf16().collect();
    let count =
        i32::try_from(units.len() + 1).map_err(|_| "network string is too long".to_string())?;
    if units.iter().all(|&unit| unit <= 0x7f) {
        writer.u32(count as u32);
        for unit in units {
            writer.u8(unit as u8);
        }
        writer.u8(0);
    } else {
        writer.u32((-count) as u32);
        for unit in units {
            writer.u16(unit);
        }
        writer.u16(0);
    }
    Ok(())
}

fn read_net_string(reader: &mut BitReader<'_>) -> Result<String, String> {
    let count = reader.u32()? as i32;
    if count == 0 {
        return Ok(String::new());
    }
    let length = count
        .checked_abs()
        .ok_or_else(|| "network string length overflows i32".to_string())?
        as usize;
    if count < 0 {
        let bits = length
            .checked_mul(16)
            .ok_or_else(|| "wide network string length overflows usize".to_string())?;
        if bits > reader.remaining() {
            return Err("wide network string exceeds its remaining bits".into());
        }
        let mut units = Vec::with_capacity(length);
        for _ in 0..length {
            units.push(reader.u16()?);
        }
        if units.pop() != Some(0) {
            return Err("wide network string has no null terminator".into());
        }
        String::from_utf16(&units).map_err(|_| "wide network string is invalid UTF-16".into())
    } else {
        if length > reader.remaining() / 8 {
            return Err("ANSI network string exceeds its remaining bits".into());
        }
        let mut bytes = Vec::with_capacity(length);
        for _ in 0..length {
            bytes.push(reader.u8()?);
        }
        if bytes.pop() != Some(0) {
            return Err("ANSI network string has no null terminator".into());
        }
        String::from_utf8(bytes).map_err(|_| "ANSI network string is not valid UTF-8".into())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PackedBits {
    bytes: Vec<u8>,
    bit_len: usize,
}

impl PackedBits {
    fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    fn bit_len(&self) -> usize {
        self.bit_len
    }
}

fn encode_command_parts(
    handle: u32,
    handle_max: u32,
    params: &[u8],
    params_bit_len: usize,
) -> Result<(Vec<u8>, usize), String> {
    if handle_max == 0 || handle >= handle_max {
        return Err(format!(
            "RPC handle {handle} is outside maximum {handle_max}"
        ));
    }
    let params_bit_len = u32::try_from(params_bit_len)
        .map_err(|_| "RPC parameter bit length exceeds u32".to_string())?;
    let mut writer = BitWriter::default();
    writer.bounded(handle as u64, handle_max as u64)?;
    writer.packed(params_bit_len);
    writer.append(params, params_bit_len as usize)?;
    Ok(writer.finish())
}

fn decode_command_parts(
    data: &[u8],
    bit_len: usize,
    handle_max: u32,
) -> Result<(u32, PackedBits), String> {
    if handle_max == 0 {
        return Err("RPC handle maximum is zero".into());
    }
    let mut reader = BitReader::new(data, bit_len)?;
    let handle = reader.bounded(handle_max as u64)? as u32;
    let payload_bit_len = reader.packed()? as usize;
    let payload = reader.bitstream(payload_bit_len)?;
    reader.finish()?;
    Ok((handle, payload))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ContentTarget {
    Actor,
    SubObject(u32),
}

fn encode_content_parts(
    target: ContentTarget,
    command: &[u8],
    command_bit_len: usize,
) -> Result<(Vec<u8>, usize), String> {
    let command_bit_len = u32::try_from(command_bit_len)
        .map_err(|_| "RPC command bit length exceeds u32".to_string())?;
    let mut writer = BitWriter::default();
    writer.bit(false);
    match target {
        ContentTarget::Actor => writer.bit(true),
        ContentTarget::SubObject(net_guid) => {
            writer.bit(false);
            write_mapped_object(&mut writer, net_guid)?;
            writer.bit(true);
        }
    }
    writer.packed(command_bit_len);
    writer.append(command, command_bit_len as usize)?;
    Ok(writer.finish())
}

fn decode_content_parts(
    data: &[u8],
    bit_len: usize,
) -> Result<(ContentTarget, PackedBits), String> {
    let mut reader = BitReader::new(data, bit_len)?;
    if reader.bit()? {
        return Err("RPC content has a property payload".into());
    }
    let target = if reader.bit()? {
        ContentTarget::Actor
    } else {
        let net_guid = read_mapped_object(&mut reader)?;
        if !reader.bit()? {
            return Err(
                "S2C SubObject content does not use the stable default-subobject form".into(),
            );
        }
        ContentTarget::SubObject(net_guid)
    };
    let command_bit_len = reader.packed()? as usize;
    let command = reader.bitstream(command_bit_len)?;
    reader.finish()?;
    Ok((target, command))
}

#[derive(Default)]
struct BitWriter {
    bytes: Vec<u8>,
    bit_len: usize,
}

impl BitWriter {
    fn bit(&mut self, value: bool) {
        if self.bit_len % 8 == 0 {
            self.bytes.push(0);
        }
        if value {
            self.bytes[self.bit_len / 8] |= 1 << (self.bit_len % 8);
        }
        self.bit_len += 1;
    }

    fn bits(&mut self, value: u64, count: u32) {
        for bit in 0..count {
            self.bit(value & (1_u64 << bit) != 0);
        }
    }

    fn u8(&mut self, value: u8) {
        self.bits(value as u64, 8);
    }

    fn u16(&mut self, value: u16) {
        self.bits(value as u64, 16);
    }

    fn u32(&mut self, value: u32) {
        self.bits(value as u64, 32);
    }

    fn f32(&mut self, value: f32) {
        self.u32(value.to_bits());
    }

    fn bounded(&mut self, value: u64, maximum: u64) -> Result<(), String> {
        if maximum == 0 || value >= maximum {
            return Err(format!(
                "bounded value {value} is outside maximum {maximum}"
            ));
        }
        let mut accumulated = 0_u64;
        let mut mask = 1_u64;
        while mask != 0 && mask + accumulated < maximum {
            let set = value & mask != 0;
            self.bit(set);
            if set {
                accumulated += mask;
            }
            mask <<= 1;
        }
        Ok(())
    }

    fn packed(&mut self, mut value: u32) {
        loop {
            let remaining = value >> 7;
            let encoded = ((value & 0x7f) << 1) as u8 | u8::from(remaining != 0);
            self.u8(encoded);
            if remaining == 0 {
                break;
            }
            value = remaining;
        }
    }

    fn append(&mut self, data: &[u8], bit_len: usize) -> Result<(), String> {
        validate_bitstream(data, bit_len)?;
        for position in 0..bit_len {
            self.bit(data[position / 8] & (1 << (position % 8)) != 0);
        }
        Ok(())
    }

    fn finish(self) -> (Vec<u8>, usize) {
        (self.bytes, self.bit_len)
    }
}

struct BitReader<'a> {
    data: &'a [u8],
    bit_len: usize,
    position: usize,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8], bit_len: usize) -> Result<Self, String> {
        validate_bitstream(data, bit_len)?;
        Ok(Self {
            data,
            bit_len,
            position: 0,
        })
    }

    fn bit(&mut self) -> Result<bool, String> {
        if self.position >= self.bit_len {
            return Err(format!("bitstream is truncated at bit {}", self.position));
        }
        let value = self.data[self.position / 8] & (1 << (self.position % 8)) != 0;
        self.position += 1;
        Ok(value)
    }

    fn bits(&mut self, count: u32) -> Result<u64, String> {
        let mut value = 0_u64;
        for bit in 0..count {
            if self.bit()? {
                value |= 1_u64 << bit;
            }
        }
        Ok(value)
    }

    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.bits(8)? as u8)
    }

    fn u16(&mut self) -> Result<u16, String> {
        Ok(self.bits(16)? as u16)
    }

    fn u32(&mut self) -> Result<u32, String> {
        Ok(self.bits(32)? as u32)
    }

    fn f32(&mut self) -> Result<f32, String> {
        Ok(f32::from_bits(self.u32()?))
    }

    fn bounded(&mut self, maximum: u64) -> Result<u64, String> {
        let mut value = 0_u64;
        let mut accumulated = 0_u64;
        let mut mask = 1_u64;
        while mask != 0 && mask + accumulated < maximum {
            if self.bit()? {
                value |= mask;
                accumulated += mask;
            }
            mask <<= 1;
        }
        if value >= maximum {
            return Err(format!(
                "bounded value {value} is outside maximum {maximum}"
            ));
        }
        Ok(value)
    }

    fn packed(&mut self) -> Result<u32, String> {
        let mut value = 0_u32;
        for group in 0..5 {
            let encoded = self.u8()?;
            let payload = u32::from(encoded >> 1);
            let shift = group * 7;
            if shift == 28 && payload > 0x0f {
                return Err("packed integer overflows u32".into());
            }
            value |= payload << shift;
            if encoded & 1 == 0 {
                if group > 0 && payload == 0 {
                    return Err("packed integer is not canonically encoded".into());
                }
                return Ok(value);
            }
        }
        Err("packed integer overflows u32".into())
    }

    fn remaining(&self) -> usize {
        self.bit_len - self.position
    }

    fn bitstream(&mut self, bit_len: usize) -> Result<PackedBits, String> {
        if bit_len > self.remaining() {
            return Err("nested bitstream exceeds its remaining bits".into());
        }
        let mut bytes = vec![0_u8; bit_len.div_ceil(8)];
        for position in 0..bit_len {
            if self.bit()? {
                bytes[position / 8] |= 1 << (position % 8);
            }
        }
        Ok(PackedBits { bytes, bit_len })
    }

    fn finish(&self) -> Result<(), String> {
        if self.position != self.bit_len {
            return Err(format!(
                "bitstream has trailing bits: consumed {} of {}",
                self.position, self.bit_len
            ));
        }
        Ok(())
    }
}

fn validate_bitstream(data: &[u8], bit_len: usize) -> Result<(), String> {
    if bit_len > data.len() * 8 || data.len() != bit_len.div_ceil(8) {
        return Err(format!(
            "bit length {bit_len} does not match {} input bytes",
            data.len()
        ));
    }
    if bit_len % 8 != 0 && data.last().is_some_and(|last| last >> (bit_len % 8) != 0) {
        return Err("bitstream padding is nonzero".into());
    }
    Ok(())
}
