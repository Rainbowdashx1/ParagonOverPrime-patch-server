#![forbid(unsafe_code)]

pub const OP_PLAYER_CONTROLLER_HANDLE_MAX: u32 = 212;
pub const OP_SKILL_COMPONENT_HANDLE_MAX: u32 = 41;

pub const AUTO_LEARN_SKILL_HANDLE: u32 = 91;
pub const BUY_ITEM_HANDLE: u32 = 92;
pub const COMBINE_ITEM_HANDLE: u32 = 103;
pub const LEARN_SKILL_HANDLE: u32 = 124;
pub const REQUEST_SWAP_ITEM_HANDLE: u32 = 154;
pub const SELL_ITEM_HANDLE: u32 = 160;
pub const SHOP_ITEM_UNDO_HANDLE: u32 = 187;
pub const TRY_GET_TARGET_STAT_INFOS_HANDLE: u32 = 202;

pub const FIRE_CHARGING_SKILL_HANDLE: u32 = 9;
pub const NOTIFY_FAILED_TO_ACTIVATE_NEXT_AUTO_ACTIVE_HANDLE: u32 = 16;
pub const NOTIFY_SKILL_PREPARATION_STATE_HANDLE: u32 = 17;
pub const REQUEST_ACTIVATE_SKILL_INDEX_HANDLE: u32 = 27;
pub const REQUEST_ACTIVATE_SKILL_HANDLE: u32 = 28;
pub const SEND_CAST_CANCEL_REQUEST_HANDLE: u32 = 32;
pub const SEND_RANGE_BASE_ATTACK_HIT_RESULT_HANDLE: u32 = 34;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NetworkName {
    Mapped(u32),
    Unmapped { name: String, number: u32 },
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
pub enum SkillCastType {
    None = 0,
    SmartKey = 1,
    OnReleaseCasting = 2,
}

impl TryFrom<u8> for SkillCastType {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::None),
            1 => Ok(Self::SmartKey),
            2 => Ok(Self::OnReleaseCasting),
            _ => Err(format!("ESkillCastType value {value} is outside 0..2")),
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
pub struct CastSkillArgument {
    pub cast_type: SkillCastType,
    pub main_target_net_guid: u32,
    pub target_net_guid: u32,
    pub check_collided_target_can_use_skill: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ActivateSkillParams {
    pub slot_data: Option<SlotData>,
    pub position: Option<[f32; 3]>,
    pub argument: Option<CastSkillArgument>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotifyPreparationParams {
    pub slot_data: Option<SlotData>,
    pub status: Option<SkillPreparationStatus>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotifyFailedNextAutoActiveParams {
    pub previous_slot: Option<SlotData>,
    pub slot_data: Option<SlotData>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CastCancelParams {
    pub skill_ids: Option<Vec<SlotData>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NetQuantizeVector {
    pub header: u8,
    pub biased_components: [u32; 3],
}

impl NetQuantizeVector {
    pub fn scaled_components(&self) -> Option<[i32; 3]> {
        if self.header >= 20 {
            return None;
        }
        let bias = 1_i64 << (self.header + 1);
        Some(
            self.biased_components
                .map(|component| (i64::from(component) - bias) as i32),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NetQuantizeNormal {
    pub raw: [u16; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RangeBaseAttackHitParams {
    pub time_checksum: Option<f32>,
    pub slot: Option<SlotData>,
    pub collider_table_unique_index: Option<i32>,
    pub skill_state_unique_id: Option<i32>,
    pub target_net_guid: Option<u32>,
    pub hit_location: Option<NetQuantizeVector>,
    pub hit_normal: Option<NetQuantizeNormal>,
    pub hit_surface: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuyItemParams {
    pub item_name: Option<NetworkName>,
    pub to_inventory: Option<SkillSlot>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CombineItemParams {
    pub top_item_name: Option<NetworkName>,
    pub to_inventory_slot: Option<SkillSlot>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LearnSkillParams {
    pub skill_slot: Option<SkillSlot>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SwapItemsParams {
    pub origin_slot: Option<SkillSlot>,
    pub target_slot: Option<SkillSlot>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SellItemParams {
    pub origin_slot: Option<SkillSlot>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TargetStatInfosParams {
    pub target_player_base_net_guid: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PcGameplayRpc {
    AutoLearnSkill,
    BuyItem(BuyItemParams),
    CombineItem(CombineItemParams),
    LearnSkill(LearnSkillParams),
    RequestSwapItem(SwapItemsParams),
    SellItem(SellItemParams),
    ShopItemUndo,
    TryGetTargetStatInfos(TargetStatInfosParams),
}

impl PcGameplayRpc {
    pub fn handle(&self) -> u32 {
        match self {
            Self::AutoLearnSkill => AUTO_LEARN_SKILL_HANDLE,
            Self::BuyItem(_) => BUY_ITEM_HANDLE,
            Self::CombineItem(_) => COMBINE_ITEM_HANDLE,
            Self::LearnSkill(_) => LEARN_SKILL_HANDLE,
            Self::RequestSwapItem(_) => REQUEST_SWAP_ITEM_HANDLE,
            Self::SellItem(_) => SELL_ITEM_HANDLE,
            Self::ShopItemUndo => SHOP_ITEM_UNDO_HANDLE,
            Self::TryGetTargetStatInfos(_) => TRY_GET_TARGET_STAT_INFOS_HANDLE,
        }
    }

    pub fn encode_params(&self) -> Result<(Vec<u8>, usize), String> {
        let mut writer = BitWriter::default();
        match self {
            Self::AutoLearnSkill | Self::ShopItemUndo => {}
            Self::BuyItem(params) => {
                write_optional_name(&mut writer, params.item_name.as_ref())?;
                write_optional_skill_slot(&mut writer, params.to_inventory);
            }
            Self::CombineItem(params) => {
                write_optional_name(&mut writer, params.top_item_name.as_ref())?;
                write_optional_skill_slot(&mut writer, params.to_inventory_slot);
            }
            Self::LearnSkill(params) => {
                write_optional_skill_slot(&mut writer, params.skill_slot);
            }
            Self::RequestSwapItem(params) => {
                write_optional_skill_slot(&mut writer, params.origin_slot);
                write_optional_skill_slot(&mut writer, params.target_slot);
            }
            Self::SellItem(params) => {
                write_optional_skill_slot(&mut writer, params.origin_slot);
            }
            Self::TryGetTargetStatInfos(params) => {
                write_optional_mapped_object(&mut writer, params.target_player_base_net_guid)?;
            }
        }
        Ok(writer.finish())
    }

    pub fn decode_params(handle: u32, data: &[u8], bit_len: usize) -> Result<Self, String> {
        let mut reader = BitReader::new(data, bit_len)?;
        let rpc = match handle {
            AUTO_LEARN_SKILL_HANDLE => Self::AutoLearnSkill,
            BUY_ITEM_HANDLE => Self::BuyItem(BuyItemParams {
                item_name: read_optional_name(&mut reader)?,
                to_inventory: read_optional_skill_slot(&mut reader)?,
            }),
            COMBINE_ITEM_HANDLE => Self::CombineItem(CombineItemParams {
                top_item_name: read_optional_name(&mut reader)?,
                to_inventory_slot: read_optional_skill_slot(&mut reader)?,
            }),
            LEARN_SKILL_HANDLE => Self::LearnSkill(LearnSkillParams {
                skill_slot: read_optional_skill_slot(&mut reader)?,
            }),
            REQUEST_SWAP_ITEM_HANDLE => Self::RequestSwapItem(SwapItemsParams {
                origin_slot: read_optional_skill_slot(&mut reader)?,
                target_slot: read_optional_skill_slot(&mut reader)?,
            }),
            SELL_ITEM_HANDLE => Self::SellItem(SellItemParams {
                origin_slot: read_optional_skill_slot(&mut reader)?,
            }),
            SHOP_ITEM_UNDO_HANDLE => Self::ShopItemUndo,
            TRY_GET_TARGET_STAT_INFOS_HANDLE => {
                Self::TryGetTargetStatInfos(TargetStatInfosParams {
                    target_player_base_net_guid: read_optional_mapped_object(&mut reader)?,
                })
            }
            _ => {
                return Err(format!(
                    "unsupported OP_PlayerController gameplay handle {handle}"
                ));
            }
        };
        reader.finish()?;
        Ok(rpc)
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
        Self::decode_params(handle, payload.bytes(), payload.bit_len())
    }

    pub fn encode_content(&self) -> Result<(Vec<u8>, usize), String> {
        let (bytes, bit_len) = self.encode_command()?;
        encode_content_parts(ContentTarget::Actor, &bytes, bit_len)
    }

    pub fn decode_content(data: &[u8], bit_len: usize) -> Result<Self, String> {
        let (target, command) = decode_content_parts(data, bit_len)?;
        if target != ContentTarget::Actor {
            return Err("PlayerController gameplay RPC target is not the channel actor".into());
        }
        let (handle, payload) = decode_command_parts(
            command.bytes(),
            command.bit_len(),
            OP_PLAYER_CONTROLLER_HANDLE_MAX,
        )?;
        Self::decode_params(handle, payload.bytes(), payload.bit_len())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SkillGameplayRpc {
    FireChargingSkill(ActivateSkillParams),
    NotifyFailedToActivateNextAutoActive(NotifyFailedNextAutoActiveParams),
    NotifySkillPreparationState(NotifyPreparationParams),
    RequestActivateSkillIndex(ActivateSkillParams),
    RequestActivateSkill(ActivateSkillParams),
    SendCastCancelRequest(CastCancelParams),
    SendRangeBaseAttackHitResult(RangeBaseAttackHitParams),
}

impl SkillGameplayRpc {
    pub fn handle(&self) -> u32 {
        match self {
            Self::FireChargingSkill(_) => FIRE_CHARGING_SKILL_HANDLE,
            Self::NotifyFailedToActivateNextAutoActive(_) => {
                NOTIFY_FAILED_TO_ACTIVATE_NEXT_AUTO_ACTIVE_HANDLE
            }
            Self::NotifySkillPreparationState(_) => NOTIFY_SKILL_PREPARATION_STATE_HANDLE,
            Self::RequestActivateSkillIndex(_) => REQUEST_ACTIVATE_SKILL_INDEX_HANDLE,
            Self::RequestActivateSkill(_) => REQUEST_ACTIVATE_SKILL_HANDLE,
            Self::SendCastCancelRequest(_) => SEND_CAST_CANCEL_REQUEST_HANDLE,
            Self::SendRangeBaseAttackHitResult(_) => SEND_RANGE_BASE_ATTACK_HIT_RESULT_HANDLE,
        }
    }

    pub fn encode_params(&self) -> Result<(Vec<u8>, usize), String> {
        let mut writer = BitWriter::default();
        match self {
            Self::FireChargingSkill(params)
            | Self::RequestActivateSkillIndex(params)
            | Self::RequestActivateSkill(params) => write_activate_params(&mut writer, params)?,
            Self::NotifyFailedToActivateNextAutoActive(params) => {
                write_optional_slot_data(&mut writer, params.previous_slot);
                write_optional_slot_data(&mut writer, params.slot_data);
            }
            Self::NotifySkillPreparationState(params) => {
                write_optional_slot_data(&mut writer, params.slot_data);
                writer.bit(params.status.is_some());
                if let Some(status) = params.status {
                    writer.bits(status as u8 as u64, 2);
                }
            }
            Self::SendCastCancelRequest(params) => {
                writer.bit(params.skill_ids.is_some());
                if let Some(skill_ids) = &params.skill_ids {
                    let count = u16::try_from(skill_ids.len())
                        .map_err(|_| "cast-cancel SlotData array exceeds u16::MAX".to_string())?;
                    writer.u16(count);
                    for slot in skill_ids {
                        write_slot_data(&mut writer, *slot);
                    }
                }
            }
            Self::SendRangeBaseAttackHitResult(params) => {
                write_optional_f32(&mut writer, params.time_checksum);
                write_optional_slot_data(&mut writer, params.slot);
                write_optional_i32(&mut writer, params.collider_table_unique_index);
                write_optional_i32(&mut writer, params.skill_state_unique_id);
                write_optional_mapped_object(&mut writer, params.target_net_guid)?;
                write_optional_quantize(&mut writer, params.hit_location)?;
                write_optional_normal(&mut writer, params.hit_normal);
                write_optional_surface(&mut writer, params.hit_surface)?;
            }
        }
        Ok(writer.finish())
    }

    pub fn decode_params(handle: u32, data: &[u8], bit_len: usize) -> Result<Self, String> {
        let mut reader = BitReader::new(data, bit_len)?;
        let rpc = match handle {
            FIRE_CHARGING_SKILL_HANDLE => {
                Self::FireChargingSkill(read_activate_params(&mut reader)?)
            }
            NOTIFY_FAILED_TO_ACTIVATE_NEXT_AUTO_ACTIVE_HANDLE => {
                Self::NotifyFailedToActivateNextAutoActive(NotifyFailedNextAutoActiveParams {
                    previous_slot: read_optional_slot_data(&mut reader)?,
                    slot_data: read_optional_slot_data(&mut reader)?,
                })
            }
            NOTIFY_SKILL_PREPARATION_STATE_HANDLE => {
                let slot_data = read_optional_slot_data(&mut reader)?;
                let status = if reader.bit()? {
                    Some(SkillPreparationStatus::try_from(reader.bits(2)? as u8)?)
                } else {
                    None
                };
                Self::NotifySkillPreparationState(NotifyPreparationParams { slot_data, status })
            }
            REQUEST_ACTIVATE_SKILL_INDEX_HANDLE => {
                Self::RequestActivateSkillIndex(read_activate_params(&mut reader)?)
            }
            REQUEST_ACTIVATE_SKILL_HANDLE => {
                Self::RequestActivateSkill(read_activate_params(&mut reader)?)
            }
            SEND_CAST_CANCEL_REQUEST_HANDLE => {
                let skill_ids = if reader.bit()? {
                    let count = reader.u16()? as usize;
                    if count > reader.remaining() / 40 {
                        return Err("cast-cancel SlotData array exceeds its remaining bits".into());
                    }
                    let mut values = Vec::with_capacity(count);
                    for _ in 0..count {
                        values.push(read_slot_data(&mut reader)?);
                    }
                    Some(values)
                } else {
                    None
                };
                Self::SendCastCancelRequest(CastCancelParams { skill_ids })
            }
            SEND_RANGE_BASE_ATTACK_HIT_RESULT_HANDLE => {
                Self::SendRangeBaseAttackHitResult(RangeBaseAttackHitParams {
                    time_checksum: read_optional_f32(&mut reader)?,
                    slot: read_optional_slot_data(&mut reader)?,
                    collider_table_unique_index: read_optional_i32(&mut reader)?,
                    skill_state_unique_id: read_optional_i32(&mut reader)?,
                    target_net_guid: read_optional_mapped_object(&mut reader)?,
                    hit_location: read_optional_quantize(&mut reader)?,
                    hit_normal: read_optional_normal(&mut reader)?,
                    hit_surface: read_optional_surface(&mut reader)?,
                })
            }
            _ => {
                return Err(format!(
                    "unsupported UOPSkillComponent gameplay handle {handle}"
                ));
            }
        };
        reader.finish()?;
        Ok(rpc)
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
        validate_mapped_guid(component_net_guid)?;
        if component_net_guid == 0 {
            return Err("SkillComponent RPC requires a non-null mapped NetGUID".into());
        }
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
            return Err("SkillComponent gameplay RPC target is the channel actor".into());
        };
        if component_net_guid == 0 {
            return Err("SkillComponent gameplay RPC has a null target NetGUID".into());
        }
        let (handle, payload) = decode_command_parts(
            command.bytes(),
            command.bit_len(),
            OP_SKILL_COMPONENT_HANDLE_MAX,
        )?;
        let rpc = Self::decode_params(handle, payload.bytes(), payload.bit_len())?;
        Ok((component_net_guid, rpc))
    }
}

fn write_activate_params(
    writer: &mut BitWriter,
    params: &ActivateSkillParams,
) -> Result<(), String> {
    write_optional_slot_data(writer, params.slot_data);
    writer.bit(params.position.is_some());
    if let Some(position) = params.position {
        for component in position {
            writer.f32(component);
        }
    }
    writer.bit(params.argument.is_some());
    if let Some(argument) = params.argument {
        write_cast_argument(writer, argument)?;
    }
    Ok(())
}

fn read_activate_params(reader: &mut BitReader<'_>) -> Result<ActivateSkillParams, String> {
    let slot_data = read_optional_slot_data(reader)?;
    let position = if reader.bit()? {
        Some([reader.f32()?, reader.f32()?, reader.f32()?])
    } else {
        None
    };
    let argument = if reader.bit()? {
        Some(read_cast_argument(reader)?)
    } else {
        None
    };
    Ok(ActivateSkillParams {
        slot_data,
        position,
        argument,
    })
}

fn write_optional_f32(writer: &mut BitWriter, value: Option<f32>) {
    writer.bit(value.is_some());
    if let Some(value) = value {
        writer.f32(value);
    }
}

fn read_optional_f32(reader: &mut BitReader<'_>) -> Result<Option<f32>, String> {
    if reader.bit()? {
        Ok(Some(reader.f32()?))
    } else {
        Ok(None)
    }
}

fn write_optional_i32(writer: &mut BitWriter, value: Option<i32>) {
    writer.bit(value.is_some());
    if let Some(value) = value {
        writer.u32(value as u32);
    }
}

fn read_optional_i32(reader: &mut BitReader<'_>) -> Result<Option<i32>, String> {
    if reader.bit()? {
        Ok(Some(reader.u32()? as i32))
    } else {
        Ok(None)
    }
}

fn write_optional_surface(writer: &mut BitWriter, value: Option<u8>) -> Result<(), String> {
    writer.bit(value.is_some());
    if let Some(value) = value {
        if value > 63 {
            return Err(format!("PhysicalSurface value {value} is outside 0..63"));
        }
        writer.bits(value as u64, 6);
    }
    Ok(())
}

fn read_optional_surface(reader: &mut BitReader<'_>) -> Result<Option<u8>, String> {
    if reader.bit()? {
        Ok(Some(reader.bits(6)? as u8))
    } else {
        Ok(None)
    }
}

fn write_optional_quantize(
    writer: &mut BitWriter,
    value: Option<NetQuantizeVector>,
) -> Result<(), String> {
    writer.bit(value.is_some());
    if let Some(value) = value {
        if value.header >= 20 {
            return Err(format!(
                "Vector_NetQuantize header {} is outside 0..19",
                value.header
            ));
        }
        writer.bounded(value.header as u64, 20)?;
        let component_max = 1_u64 << (value.header + 2);
        for component in value.biased_components {
            writer.bounded(component as u64, component_max)?;
        }
    }
    Ok(())
}

fn read_optional_quantize(reader: &mut BitReader<'_>) -> Result<Option<NetQuantizeVector>, String> {
    if !reader.bit()? {
        return Ok(None);
    }
    let header = reader.bounded(20)? as u8;
    let component_max = 1_u64 << (header + 2);
    let mut biased_components = [0_u32; 3];
    for component in &mut biased_components {
        *component = reader.bounded(component_max)? as u32;
    }
    Ok(Some(NetQuantizeVector {
        header,
        biased_components,
    }))
}

fn write_optional_normal(writer: &mut BitWriter, value: Option<NetQuantizeNormal>) {
    writer.bit(value.is_some());
    if let Some(value) = value {
        for component in value.raw {
            writer.u16(component);
        }
    }
}

fn read_optional_normal(reader: &mut BitReader<'_>) -> Result<Option<NetQuantizeNormal>, String> {
    if !reader.bit()? {
        return Ok(None);
    }
    Ok(Some(NetQuantizeNormal {
        raw: [reader.u16()?, reader.u16()?, reader.u16()?],
    }))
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

fn write_cast_argument(writer: &mut BitWriter, value: CastSkillArgument) -> Result<(), String> {
    writer.bits(value.cast_type as u8 as u64, 2);
    write_mapped_object(writer, value.main_target_net_guid)?;
    write_mapped_object(writer, value.target_net_guid)?;
    writer.bit(value.check_collided_target_can_use_skill);
    Ok(())
}

fn read_cast_argument(reader: &mut BitReader<'_>) -> Result<CastSkillArgument, String> {
    Ok(CastSkillArgument {
        cast_type: SkillCastType::try_from(reader.bits(2)? as u8)?,
        main_target_net_guid: read_mapped_object(reader)?,
        target_net_guid: read_mapped_object(reader)?,
        check_collided_target_can_use_skill: reader.bit()?,
    })
}

fn write_optional_skill_slot(writer: &mut BitWriter, value: Option<SkillSlot>) {
    writer.bit(value.is_some());
    if let Some(value) = value {
        writer.bits(value as u8 as u64, 6);
    }
}

fn read_optional_skill_slot(reader: &mut BitReader<'_>) -> Result<Option<SkillSlot>, String> {
    if reader.bit()? {
        Ok(Some(SkillSlot::try_from(reader.bits(6)? as u8)?))
    } else {
        Ok(None)
    }
}

fn write_optional_name(writer: &mut BitWriter, value: Option<&NetworkName>) -> Result<(), String> {
    writer.bit(value.is_some());
    if let Some(value) = value {
        write_network_name(writer, value)?;
    }
    Ok(())
}

fn read_optional_name(reader: &mut BitReader<'_>) -> Result<Option<NetworkName>, String> {
    if reader.bit()? {
        Ok(Some(read_network_name(reader)?))
    } else {
        Ok(None)
    }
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
        ContentTarget::SubObject(read_mapped_object(&mut reader)?)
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
