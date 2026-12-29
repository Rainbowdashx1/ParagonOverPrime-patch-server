use crate::game_inventory::{
    Catalog, InstanceIdSource, InventoryError, InventoryResponse, InventoryState, ItemId,
    TransactionResult,
};
use crate::gameplay_rpc::{NetworkName, PcGameplayRpc};
use crate::hero_classes::{hero_class, local_hero_net_guids};
use crate::unreal::{
    ActorContentBlock, ActorContentObject, NetObjectReference, ReplicationCommand,
    decode_actor_content_block, decode_replication_command, encode_actor_content_block,
    encode_net_guid_exports, encode_net_string, encode_replication_command,
};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error as StdError;
use std::fmt;

pub const INVENTORY_MANAGER_HANDLE_MAX: u32 = 10;
pub const INV_SYNC_ITEM_HANDLE: u32 = 6;
pub const SYNC_INVENTORY_ALL_HANDLE: u32 = 7;
pub const INVENTORY_MANAGER_CLASS_PATH: &str = "/Script/Overprime.PSInventoryManager";
pub const INVENTORY_MANAGER_WIRE_NAME: &str = "Inventory Manager";

pub fn is_inventory_gameplay_rpc(rpc: &PcGameplayRpc) -> bool {
    matches!(
        rpc,
        PcGameplayRpc::BuyItem(_)
            | PcGameplayRpc::CombineItem(_)
            | PcGameplayRpc::RequestSwapItem(_)
            | PcGameplayRpc::SellItem(_)
            | PcGameplayRpc::ShopItemUndo
    )
}

pub fn hero_inventory_manager_export(
    hero_id: u32,
    pawn_net_guid: u32,
    manager_net_guid: u32,
    mapped_net_guids: &[u32],
) -> Result<NetObjectReference, String> {
    hero_class(hero_id).ok_or_else(|| format!("unknown hero class {hero_id}"))?;
    let hero_net_guids = local_hero_net_guids(hero_id).unwrap();
    validate_dynamic_net_guid(pawn_net_guid, "InventoryManager outer Pawn")?;
    validate_dynamic_net_guid(manager_net_guid, "InventoryManager")?;
    if pawn_net_guid == manager_net_guid {
        return Err("InventoryManager and its outer Pawn require distinct NetGUIDs".into());
    }
    if !mapped_net_guids.contains(&pawn_net_guid) {
        return Err("InventoryManager outer Pawn NetGUID is not mapped".into());
    }
    if !mapped_net_guids.contains(&hero_net_guids.class)
        || !mapped_net_guids.contains(&hero_net_guids.package)
    {
        return Err("InventoryManager hero class/package NetGUIDs are not mapped".into());
    }
    if mapped_net_guids.contains(&manager_net_guid) {
        return Err("InventoryManager NetGUID collides with an existing mapping".into());
    }

    let mut outer = NetObjectReference::mapped(pawn_net_guid);
    outer.flags = 2;
    let mut manager = NetObjectReference::mapped(manager_net_guid);
    manager.flags = 3;
    manager.outer = Some(Box::new(outer));
    manager.path = INVENTORY_MANAGER_WIRE_NAME.into();
    Ok(manager)
}

pub fn encode_hero_inventory_manager_exports(
    hero_id: u32,
    pawn_net_guid: u32,
    manager_net_guid: u32,
    mapped_net_guids: &[u32],
) -> Result<(Vec<u8>, usize), String> {
    let reference =
        hero_inventory_manager_export(hero_id, pawn_net_guid, manager_net_guid, mapped_net_guids)?;
    encode_net_guid_exports(&[reference])
}

pub fn encode_inventory_response_params(
    response: &InventoryResponse,
) -> Result<(Vec<u8>, usize), String> {
    let mut writer = BitWriter::default();
    match response {
        InventoryResponse::SyncItem { item, is_removing } => {
            writer.bit(true);
            write_item_info(&mut writer, item)?;
            writer.bit(true);
            writer.bit(*is_removing);
        }
        InventoryResponse::SyncInventoryAll { items } => {
            writer.bit(true);
            writer.u16(items.len() as u16);
            for item in items {
                write_item_info(&mut writer, item)?;
            }
        }
    }
    Ok(writer.finish())
}

pub fn decode_inventory_response_params(
    handle: u32,
    data: &[u8],
    bit_count: usize,
) -> Result<InventoryResponse, String> {
    let mut reader = BitReader::new(data, bit_count)?;
    let response = match handle {
        INV_SYNC_ITEM_HANDLE => {
            if !reader.bit()? {
                return Err("INV_SyncItem_S2C requires ItemInfo".into());
            }
            let item = read_item_info(&mut reader)?;
            if !reader.bit()? {
                return Err("INV_SyncItem_S2C requires IsRemoving".into());
            }
            InventoryResponse::SyncItem {
                item,
                is_removing: reader.bit()?,
            }
        }
        SYNC_INVENTORY_ALL_HANDLE => {
            if !reader.bit()? {
                return Err("SyncInventoryAll_S2C_Internal requires ItemsList".into());
            }
            let count = reader.u16()? as usize;
            if count != 8 {
                return Err(format!(
                    "inventory sync contains {count} records instead of eight"
                ));
            }
            let mut items = Vec::with_capacity(count);
            for _ in 0..count {
                items.push(read_item_info(&mut reader)?);
            }
            InventoryResponse::SyncInventoryAll {
                items: items
                    .try_into()
                    .map_err(|_| "inventory sync requires eight records")?,
            }
        }
        _ => {
            return Err(format!(
                "unsupported InventoryManager response handle {handle}"
            ));
        }
    };
    reader.finish()?;
    Ok(response)
}

pub fn encode_inventory_response_content(
    manager_net_guid: u32,
    response: &InventoryResponse,
) -> Result<(Vec<u8>, usize), String> {
    validate_dynamic_net_guid(manager_net_guid, "InventoryManager response")?;
    let (params, params_bit_count) = encode_inventory_response_params(response)?;
    let handle = match response {
        InventoryResponse::SyncItem { .. } => INV_SYNC_ITEM_HANDLE,
        InventoryResponse::SyncInventoryAll { .. } => SYNC_INVENTORY_ALL_HANDLE,
    };
    let (command, command_bit_count) = encode_replication_command(&ReplicationCommand {
        handle,
        handle_max: INVENTORY_MANAGER_HANDLE_MAX,
        payload: params,
        payload_bit_count: params_bit_count,
    })?;
    encode_actor_content_block(
        &ActorContentBlock {
            has_property_payload: false,
            object: ActorContentObject::Object {
                object: NetObjectReference::mapped(manager_net_guid),
                class: None,
            },
            payload: command,
            payload_bit_count: command_bit_count,
        },
        true,
        false,
    )
}

pub fn decode_inventory_response_content(
    data: &[u8],
    bit_count: usize,
) -> Result<(u32, InventoryResponse), String> {
    let (block, consumed) = decode_actor_content_block(data, bit_count, true, false)?;
    if consumed != bit_count || block.has_property_payload {
        return Err("inventory response content has trailing bits or a property payload".into());
    }
    let ActorContentObject::Object { object, class } = block.object else {
        return Err("inventory response targets an actor instead of InventoryManager".into());
    };
    if class.is_some() || object.flags != 0 || object.outer.is_some() || !object.path.is_empty() {
        return Err(
            "inventory response does not use the stable mapped InventoryManager form".into(),
        );
    }
    validate_dynamic_net_guid(object.net_guid, "InventoryManager response")?;
    let (command, command_consumed) = decode_replication_command(
        &block.payload,
        block.payload_bit_count,
        INVENTORY_MANAGER_HANDLE_MAX,
    )?;
    if command_consumed != block.payload_bit_count {
        return Err("inventory response command has trailing bits".into());
    }
    let response = decode_inventory_response_params(
        command.handle,
        &command.payload,
        command.payload_bit_count,
    )?;
    Ok((object.net_guid, response))
}

fn write_item_info(
    writer: &mut BitWriter,
    item: &crate::game_inventory::ItemInfo,
) -> Result<(), String> {
    if item.slot.0 > 38 {
        return Err(format!(
            "inventory slot {} is outside ESkillSlot",
            item.slot.0
        ));
    }
    if item.item_id == ItemId(0) {
        if *item != crate::game_inventory::ItemInfo::empty() {
            return Err("an empty ItemName requires an entirely empty ItemInfo".into());
        }
        writer.bit(true);
        writer.packed(0);
    } else {
        writer.bit(false);
        writer.string(&item.item_id.0.to_string())?;
        writer.u32(0);
    }
    writer.i32(item.amount);
    writer.i32(item.runtime_id);
    writer.bits(item.slot.0 as u64, 6);
    Ok(())
}

fn read_item_info(reader: &mut BitReader<'_>) -> Result<crate::game_inventory::ItemInfo, String> {
    let item_id = if reader.bit()? {
        let index = reader.packed()?;
        if index != 0 {
            return Err("mapped item names require a runtime name map".into());
        }
        ItemId(0)
    } else {
        let name = reader.string()?;
        let number = reader.u32()?;
        if number != 0 {
            return Err("item FName number must be zero".into());
        }
        if name == "None" {
            ItemId(0)
        } else {
            ItemId(
                name.parse()
                    .map_err(|_| "item FName is not a numeric table ID")?,
            )
        }
    };
    let item = crate::game_inventory::ItemInfo {
        item_id,
        amount: reader.i32()?,
        runtime_id: reader.i32()?,
        slot: crate::game_inventory::Slot(reader.bits(6)? as u8),
    };
    if item.slot.0 > 38 {
        return Err("inventory slot is outside ESkillSlot".into());
    }
    if item.item_id == ItemId(0) && item != crate::game_inventory::ItemInfo::empty() {
        return Err("an empty ItemName has nonzero ItemInfo fields".into());
    }
    Ok(item)
}

#[derive(Clone, Debug, Default)]
pub struct InventoryContext {
    pub mapped_item_names: Option<BTreeMap<u32, ItemId>>,
    pub blocked_items: Option<BTreeSet<ItemId>>,
    pub sell_rate: Option<f32>,
    pub hidden_slot_available: Option<bool>,
    pub sell_block_remaining: Option<f32>,
}

pub trait InventoryRpcHandler {
    fn handle_inventory_rpc(
        &mut self,
        rpc: &PcGameplayRpc,
    ) -> Result<TransactionResult, InventoryIntegrationError>;
}

pub struct InventoryRuntime {
    catalog: Catalog,
    state: InventoryState,
    ids: Box<dyn InstanceIdSource>,
    context: InventoryContext,
}

impl InventoryRuntime {
    pub fn new(
        catalog: Catalog,
        state: InventoryState,
        ids: Box<dyn InstanceIdSource>,
        context: InventoryContext,
    ) -> Self {
        Self {
            catalog,
            state,
            ids,
            context,
        }
    }

    pub fn state(&self) -> &InventoryState {
        &self.state
    }

    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }
}

impl InventoryRpcHandler for InventoryRuntime {
    fn handle_inventory_rpc(
        &mut self,
        rpc: &PcGameplayRpc,
    ) -> Result<TransactionResult, InventoryIntegrationError> {
        match rpc {
            PcGameplayRpc::BuyItem(params) => {
                let item_id = resolve_item_id(params.item_name.as_ref(), &self.context)?;
                let slot = required_slot(params.to_inventory, "BuyItem.InToInventory")?;
                let blocked_items = self.context.blocked_items.as_ref().ok_or(
                    InventoryIntegrationError::MissingContext("BuyItem game-mode item filter"),
                )?;
                self.state
                    .buy_item(
                        &self.catalog,
                        item_id,
                        slot,
                        blocked_items.contains(&item_id),
                        self.ids.as_mut(),
                    )
                    .map_err(Into::into)
            }
            PcGameplayRpc::CombineItem(params) => {
                let item_id = resolve_item_id(params.top_item_name.as_ref(), &self.context)?;
                let slot =
                    required_slot(params.to_inventory_slot, "CombineItem.InToInventorySlot")?;
                let blocked_items = self.context.blocked_items.as_ref().ok_or(
                    InventoryIntegrationError::MissingContext("CombineItem game-mode item filter"),
                )?;
                self.state
                    .combine_item(
                        &self.catalog,
                        item_id,
                        slot,
                        blocked_items.contains(&item_id),
                        self.context.hidden_slot_available,
                        self.ids.as_mut(),
                    )
                    .map_err(Into::into)
            }
            PcGameplayRpc::RequestSwapItem(params) => self
                .state
                .request_swap_item(
                    required_slot(params.origin_slot, "RequestSwapItem.OriginSlot")?,
                    required_slot(params.target_slot, "RequestSwapItem.TargetSlot")?,
                )
                .map_err(Into::into),
            PcGameplayRpc::SellItem(params) => {
                let rate =
                    self.context
                        .sell_rate
                        .ok_or(InventoryIntegrationError::MissingContext(
                            "SellItem ingame_shop_sell_rate",
                        ))?;
                self.state
                    .sell_item(
                        &self.catalog,
                        required_slot(params.origin_slot, "SellItem.OriginSlot")?,
                        rate,
                        self.context.sell_block_remaining,
                    )
                    .map_err(Into::into)
            }
            PcGameplayRpc::ShopItemUndo => self
                .state
                .shop_item_undo(self.ids.as_mut())
                .map_err(Into::into),
            _ => Err(InventoryIntegrationError::UnsupportedHandle(rpc.handle())),
        }
    }
}

fn resolve_item_id(
    name: Option<&NetworkName>,
    context: &InventoryContext,
) -> Result<ItemId, InventoryIntegrationError> {
    match name {
        Some(NetworkName::Unmapped { name, number: 0 }) => name
            .parse()
            .map(ItemId)
            .map_err(|_| InventoryIntegrationError::InvalidItemName),
        Some(NetworkName::Unmapped { .. }) => Err(InventoryIntegrationError::InvalidItemName),
        Some(NetworkName::Mapped(index)) => context
            .mapped_item_names
            .as_ref()
            .ok_or(InventoryIntegrationError::MissingContext(
                "inventory network name map",
            ))?
            .get(index)
            .copied()
            .ok_or(InventoryIntegrationError::UnknownMappedName(*index)),
        None => Err(InventoryIntegrationError::MissingParameter("ItemName")),
    }
}

fn required_slot(
    slot: Option<crate::gameplay_rpc::SkillSlot>,
    parameter: &'static str,
) -> Result<crate::game_inventory::Slot, InventoryIntegrationError> {
    slot.map(|slot| crate::game_inventory::Slot(slot as u8))
        .ok_or(InventoryIntegrationError::MissingParameter(parameter))
}

#[derive(Clone, Debug, PartialEq)]
pub enum InventoryIntegrationError {
    MissingParameter(&'static str),
    MissingContext(&'static str),
    InvalidItemName,
    UnknownMappedName(u32),
    UnsupportedHandle(u32),
    Inventory(InventoryError),
}

impl fmt::Display for InventoryIntegrationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingParameter(parameter) => {
                write!(formatter, "inventory RPC is missing {parameter}")
            }
            Self::MissingContext(context) => write!(formatter, "inventory RPC requires {context}"),
            Self::InvalidItemName => formatter.write_str("inventory RPC has an invalid item FName"),
            Self::UnknownMappedName(index) => {
                write!(formatter, "inventory name-map index {index} is unknown")
            }
            Self::UnsupportedHandle(handle) => write!(
                formatter,
                "PC handle {handle} is not an inventory transaction"
            ),
            Self::Inventory(error) => fmt::Display::fmt(error, formatter),
        }
    }
}

impl StdError for InventoryIntegrationError {}

impl From<InventoryError> for InventoryIntegrationError {
    fn from(error: InventoryError) -> Self {
        Self::Inventory(error)
    }
}

fn validate_dynamic_net_guid(net_guid: u32, object: &str) -> Result<(), String> {
    if net_guid < 2 || net_guid & 1 != 0 {
        return Err(format!("{object} requires a nonzero even NetGUID"));
    }
    Ok(())
}

#[derive(Default)]
struct BitWriter {
    bytes: Vec<u8>,
    bit_count: usize,
}

impl BitWriter {
    fn bit(&mut self, value: bool) {
        if self.bit_count % 8 == 0 {
            self.bytes.push(0);
        }
        if value {
            self.bytes[self.bit_count / 8] |= 1 << (self.bit_count % 8);
        }
        self.bit_count += 1;
    }

    fn bits(&mut self, value: u64, count: u32) {
        for bit in 0..count {
            self.bit(value & (1_u64 << bit) != 0);
        }
    }

    fn u16(&mut self, value: u16) {
        self.bits(value as u64, 16);
    }

    fn u32(&mut self, value: u32) {
        self.bits(value as u64, 32);
    }

    fn i32(&mut self, value: i32) {
        self.u32(value as u32);
    }

    fn packed(&mut self, mut value: u32) {
        loop {
            let remaining = value >> 7;
            let encoded = ((value & 0x7f) << 1) as u8 | u8::from(remaining != 0);
            self.bits(encoded as u64, 8);
            if remaining == 0 {
                break;
            }
            value = remaining;
        }
    }

    fn string(&mut self, value: &str) -> Result<(), String> {
        let bytes = encode_net_string(value)?;
        for byte in bytes {
            self.bits(byte as u64, 8);
        }
        Ok(())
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
        if bit_count > data.len() * 8 {
            return Err("inventory response bit count exceeds its input".into());
        }
        Ok(Self {
            data,
            bit_count,
            position: 0,
        })
    }

    fn bit(&mut self) -> Result<bool, String> {
        if self.position >= self.bit_count {
            return Err("inventory response is truncated".into());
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

    fn u16(&mut self) -> Result<u16, String> {
        Ok(self.bits(16)? as u16)
    }

    fn u32(&mut self) -> Result<u32, String> {
        Ok(self.bits(32)? as u32)
    }

    fn i32(&mut self) -> Result<i32, String> {
        Ok(self.u32()? as i32)
    }

    fn packed(&mut self) -> Result<u32, String> {
        let mut value = 0_u32;
        let mut shift = 0_u32;
        loop {
            if shift >= 32 {
                return Err("inventory packed integer exceeds 32 bits".into());
            }
            let encoded = self.bits(8)? as u8;
            let payload = u32::from(encoded >> 1);
            if shift == 28 && payload > 0x0f {
                return Err("inventory packed integer overflows u32".into());
            }
            value |= payload << shift;
            if encoded & 1 == 0 {
                return Ok(value);
            }
            shift += 7;
        }
    }

    fn string(&mut self) -> Result<String, String> {
        let count = self.i32()?;
        if count == 0 {
            return Ok(String::new());
        }
        let length = count
            .checked_abs()
            .ok_or("inventory string length overflows i32")? as usize;
        if count < 0 {
            let mut units = Vec::with_capacity(length);
            for _ in 0..length {
                units.push(self.u16()?);
            }
            if units.pop() != Some(0) {
                return Err("inventory wide string has no terminator".into());
            }
            String::from_utf16(&units).map_err(|_| "inventory wide string is invalid UTF-16".into())
        } else {
            let mut bytes = Vec::with_capacity(length);
            for _ in 0..length {
                bytes.push(self.bits(8)? as u8);
            }
            if bytes.pop() != Some(0) {
                return Err("inventory string has no terminator".into());
            }
            String::from_utf8(bytes).map_err(|_| "inventory string is invalid UTF-8".into())
        }
    }

    fn finish(&self) -> Result<(), String> {
        if self.position > self.bit_count {
            return Err("inventory response reader exceeded its input".into());
        }
        for position in self.position..self.data.len() * 8 {
            if self.data[position / 8] & (1 << (position % 8)) != 0 {
                return Err("inventory response has trailing or nonzero padding bits".into());
            }
        }
        Ok(())
    }
}
