use std::collections::{BTreeMap, BTreeSet};
use std::error::Error as StdError;
use std::fmt;

pub const SHOP_SNAPSHOT_SLOTS: [u8; 8] = [9, 10, 11, 12, 13, 14, 15, 16];

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct ItemId(pub u32);

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Slot(pub u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ItemInstance {
    pub item_id: ItemId,
    pub amount: i32,
    pub runtime_id: i32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ItemInfo {
    pub item_id: ItemId,
    pub amount: i32,
    pub runtime_id: i32,
    pub slot: Slot,
}

impl ItemInfo {
    pub const fn empty() -> Self {
        Self {
            item_id: ItemId(0),
            amount: 0,
            runtime_id: 0,
            slot: Slot(0),
        }
    }

    fn occupied(slot: Slot, instance: ItemInstance) -> Self {
        Self {
            item_id: instance.item_id,
            amount: instance.amount,
            runtime_id: instance.runtime_id,
            slot,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ItemGrade {
    Normal,
    Magic,
    Rare,
    Unique,
    Epic,
    Skill,
    Starter,
}

impl ItemGrade {
    fn from_asset(value: &str) -> Option<Self> {
        match value {
            "EItemGrade::EIG_NORMAL" => Some(Self::Normal),
            "EItemGrade::EIG_MAGIC" => Some(Self::Magic),
            "EItemGrade::EIG_RARE" => Some(Self::Rare),
            "EItemGrade::EIG_UNIQUE" => Some(Self::Unique),
            "EItemGrade::EIG_EPIC" => Some(Self::Epic),
            "EItemGrade::EIG_SKILL" => Some(Self::Skill),
            "EItemGrade::EIG_STARTER" => Some(Self::Starter),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ItemDefinition {
    pub item_id: ItemId,
    pub group_id: String,
    pub grade: ItemGrade,
    pub price: i32,
    pub max_item_amount: u8,
    pub refillable: i32,
    pub is_stackable: bool,
    pub use_hidden_slot: bool,
    pub unsellable: bool,
    pub sell_block_time: f32,
    pub table_unique_index: Option<i32>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CombinationRow {
    pub item_id: ItemId,
    pub source_item_id: ItemId,
    pub buy_count: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Catalog {
    items: BTreeMap<ItemId, ItemDefinition>,
    components: BTreeMap<ItemId, Vec<ItemId>>,
    combination_rows: Vec<CombinationRow>,
}

impl Catalog {
    pub fn from_tsv(items: &str, combinations: &str) -> Result<Self, CatalogError> {
        const ITEM_COLUMNS: [&str; 11] = [
            "table_id",
            "group_id",
            "item_grade",
            "item_price",
            "max_item_amount",
            "refillable",
            "is_stackable",
            "use_hidden_slot",
            "unsellable",
            "sell_block_time",
            "row_name",
        ];
        const COMBINATION_COLUMNS: [&str; 3] = ["item_id", "source_item_id", "buy_count"];

        let mut catalog = Self::default();
        let mut lines = items.lines();
        let header = lines.next().ok_or(CatalogError::MissingHeader)?;
        let indices = ColumnIndices::new(header, &ITEM_COLUMNS)?;
        for (offset, line) in lines.enumerate() {
            let line_number = offset + 2;
            if line.is_empty() {
                continue;
            }
            let fields: Vec<&str> = line.split('\t').collect();
            let item_id = ItemId(parse_number(
                &fields,
                indices["table_id"],
                line_number,
                "table_id",
            )?);
            let definition = ItemDefinition {
                item_id,
                group_id: field(&fields, indices["group_id"], line_number)?.to_owned(),
                grade: ItemGrade::from_asset(field(&fields, indices["item_grade"], line_number)?)
                    .ok_or(CatalogError::InvalidGrade { line: line_number })?,
                price: parse_number(&fields, indices["item_price"], line_number, "item_price")?,
                max_item_amount: parse_number(
                    &fields,
                    indices["max_item_amount"],
                    line_number,
                    "max_item_amount",
                )?,
                refillable: parse_number(
                    &fields,
                    indices["refillable"],
                    line_number,
                    "refillable",
                )?,
                is_stackable: parse_bool(&fields, indices["is_stackable"], line_number)?,
                use_hidden_slot: parse_bool(&fields, indices["use_hidden_slot"], line_number)?,
                unsellable: parse_bool(&fields, indices["unsellable"], line_number)?,
                sell_block_time: parse_number(
                    &fields,
                    indices["sell_block_time"],
                    line_number,
                    "sell_block_time",
                )?,
                table_unique_index: None,
            };
            if catalog.items.insert(item_id, definition).is_some() {
                return Err(CatalogError::DuplicateItem(item_id));
            }
        }

        let mut lines = combinations.lines();
        let header = lines.next().ok_or(CatalogError::MissingHeader)?;
        let indices = ColumnIndices::new(header, &COMBINATION_COLUMNS)?;
        for (offset, line) in lines.enumerate() {
            let line_number = offset + 2;
            if line.is_empty() {
                continue;
            }
            let fields: Vec<&str> = line.split('\t').collect();
            let row = CombinationRow {
                item_id: ItemId(parse_number(
                    &fields,
                    indices["item_id"],
                    line_number,
                    "item_id",
                )?),
                source_item_id: ItemId(parse_number(
                    &fields,
                    indices["source_item_id"],
                    line_number,
                    "source_item_id",
                )?),
                buy_count: parse_number(&fields, indices["buy_count"], line_number, "buy_count")?,
            };
            if row.buy_count < 0 {
                return Err(CatalogError::InvalidNumber {
                    line: line_number,
                    field: "buy_count",
                });
            }
            let count = row.buy_count as usize;
            let target = catalog.components.entry(row.item_id).or_default();
            target
                .try_reserve(count)
                .map_err(|_| CatalogError::Capacity)?;
            target.extend(std::iter::repeat_n(row.source_item_id, count));
            catalog.combination_rows.push(row);
        }
        Ok(catalog)
    }

    pub fn item(&self, item_id: ItemId) -> Option<&ItemDefinition> {
        self.items.get(&item_id)
    }

    pub fn components(&self, item_id: ItemId) -> &[ItemId] {
        self.components.get(&item_id).map_or(&[], Vec::as_slice)
    }

    pub fn combination_rows(&self) -> &[CombinationRow] {
        &self.combination_rows
    }

    pub fn items(&self) -> impl Iterator<Item = &ItemDefinition> {
        self.items.values()
    }

    pub fn set_components(
        &mut self,
        item_id: ItemId,
        components: Vec<ItemId>,
    ) -> Result<(), CatalogError> {
        if !self.items.contains_key(&item_id) {
            return Err(CatalogError::UnknownItem(item_id));
        }
        self.components.insert(item_id, components);
        Ok(())
    }

    pub fn set_table_unique_index(
        &mut self,
        item_id: ItemId,
        table_unique_index: i32,
    ) -> Result<(), CatalogError> {
        let item = self
            .items
            .get_mut(&item_id)
            .ok_or(CatalogError::UnknownItem(item_id))?;
        item.table_unique_index = Some(table_unique_index);
        Ok(())
    }
}

struct ColumnIndices {
    names: BTreeMap<String, usize>,
}

impl ColumnIndices {
    fn new(header: &str, required: &[&str]) -> Result<Self, CatalogError> {
        let names: BTreeMap<String, usize> = header
            .split('\t')
            .enumerate()
            .map(|(index, name)| (name.to_owned(), index))
            .collect();
        for name in required {
            if !names.contains_key(*name) {
                return Err(CatalogError::MissingColumn((*name).to_owned()));
            }
        }
        Ok(Self { names })
    }
}

impl std::ops::Index<&str> for ColumnIndices {
    type Output = usize;

    fn index(&self, name: &str) -> &Self::Output {
        &self.names[name]
    }
}

fn field<'a>(fields: &[&'a str], index: usize, line: usize) -> Result<&'a str, CatalogError> {
    fields
        .get(index)
        .copied()
        .ok_or(CatalogError::ShortRow { line })
}

fn parse_number<T: std::str::FromStr>(
    fields: &[&str],
    index: usize,
    line: usize,
    name: &'static str,
) -> Result<T, CatalogError> {
    field(fields, index, line)?
        .parse()
        .map_err(|_| CatalogError::InvalidNumber { line, field: name })
}

fn parse_bool(fields: &[&str], index: usize, line: usize) -> Result<bool, CatalogError> {
    match field(fields, index, line)? {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(CatalogError::InvalidBoolean { line }),
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CatalogError {
    MissingHeader,
    MissingColumn(String),
    ShortRow { line: usize },
    InvalidNumber { line: usize, field: &'static str },
    InvalidBoolean { line: usize },
    InvalidGrade { line: usize },
    DuplicateItem(ItemId),
    UnknownItem(ItemId),
    Capacity,
}

impl fmt::Display for CatalogError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingHeader => write!(formatter, "catalog header is missing"),
            Self::MissingColumn(name) => write!(formatter, "catalog column {name} is missing"),
            Self::ShortRow { line } => write!(formatter, "catalog row {line} is too short"),
            Self::InvalidNumber { line, field } => {
                write!(formatter, "catalog row {line} has an invalid {field}")
            }
            Self::InvalidBoolean { line } => {
                write!(formatter, "catalog row {line} has an invalid boolean")
            }
            Self::InvalidGrade { line } => {
                write!(formatter, "catalog row {line} has an unknown item grade")
            }
            Self::DuplicateItem(item) => write!(formatter, "duplicate item {}", item.0),
            Self::UnknownItem(item) => write!(formatter, "unknown item {}", item.0),
            Self::Capacity => write!(formatter, "catalog capacity could not be reserved"),
        }
    }
}

impl StdError for CatalogError {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UndoEntry {
    pub items: [Option<ItemInfo>; 8],
    pub gold_delta: i32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InventoryResponse {
    SyncItem { item: ItemInfo, is_removing: bool },
    SyncInventoryAll { items: [ItemInfo; 8] },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransactionResult {
    pub gold_delta: i32,
    pub responses: Vec<InventoryResponse>,
}

pub trait InstanceIdSource {
    fn next_instance_id(&mut self) -> Option<i32>;
}

impl<F> InstanceIdSource for F
where
    F: FnMut() -> Option<i32>,
{
    fn next_instance_id(&mut self) -> Option<i32> {
        self()
    }
}

#[derive(Clone, Debug)]
pub struct InventoryState {
    gold: i32,
    items: BTreeMap<Slot, ItemInstance>,
    undo: Vec<UndoEntry>,
}

impl InventoryState {
    pub fn new(gold: i32) -> Self {
        Self {
            gold,
            items: BTreeMap::new(),
            undo: Vec::new(),
        }
    }

    pub fn from_parts(
        gold: i32,
        items: Vec<(Slot, ItemInstance)>,
        undo: Vec<UndoEntry>,
    ) -> Result<Self, InventoryError> {
        let mut map = BTreeMap::new();
        for (slot, instance) in items {
            if instance.amount <= 0 || instance.item_id == ItemId(0) {
                return Err(InventoryError::InvalidAmount);
            }
            if map.insert(slot, instance).is_some() {
                return Err(InventoryError::DuplicateSlot(slot));
            }
        }
        for entry in &undo {
            for (index, item) in entry.items.iter().enumerate() {
                if let Some(item) = item {
                    if item.amount <= 0
                        || item.item_id == ItemId(0)
                        || item.slot.0 != SHOP_SNAPSHOT_SLOTS[index]
                    {
                        return Err(InventoryError::InvalidUndoEntry);
                    }
                }
            }
        }
        Ok(Self {
            gold,
            items: map,
            undo,
        })
    }

    pub fn gold(&self) -> i32 {
        self.gold
    }

    pub fn item(&self, slot: Slot) -> Option<ItemInstance> {
        self.items.get(&slot).copied()
    }

    pub fn items(&self) -> impl Iterator<Item = (Slot, ItemInstance)> + '_ {
        self.items.iter().map(|(slot, item)| (*slot, *item))
    }

    pub fn undo_entries(&self) -> &[UndoEntry] {
        &self.undo
    }

    pub fn inventory_records(&self) -> [ItemInfo; 8] {
        SHOP_SNAPSHOT_SLOTS.map(|raw_slot| {
            let slot = Slot(raw_slot);
            self.items
                .get(&slot)
                .map_or_else(ItemInfo::empty, |item| ItemInfo::occupied(slot, *item))
        })
    }

    pub fn buy_item(
        &mut self,
        catalog: &Catalog,
        item_id: ItemId,
        requested_slot: Slot,
        item_blocked: bool,
        ids: &mut dyn InstanceIdSource,
    ) -> Result<TransactionResult, InventoryError> {
        let definition = catalog
            .item(item_id)
            .ok_or(InventoryError::UnknownItem(item_id))?;
        if item_blocked {
            return Err(InventoryError::ItemBlocked(item_id));
        }
        if definition.price > self.gold {
            return Err(InventoryError::NotEnoughGold {
                required: definition.price,
                available: self.gold,
            });
        }
        let total = self.total_amount(item_id)?;
        if definition.max_item_amount != 0 && total >= i32::from(definition.max_item_amount) {
            return Err(InventoryError::MaxItemAmount(item_id));
        }
        if self.items.len() >= 6 {
            return Err(InventoryError::NoEmptySlot);
        }
        let slot = if requested_slot.0 == 0 {
            self.first_free_slot(definition.grade)
                .ok_or(InventoryError::NoEmptySlot)?
        } else {
            if self.items.contains_key(&requested_slot) {
                return Err(InventoryError::SlotOccupied(requested_slot));
            }
            requested_slot
        };
        let amount = definition.refillable.max(1);
        let gold_after = self
            .gold
            .checked_sub(definition.price)
            .ok_or(InventoryError::GoldOverflow)?;
        let runtime_id = ids
            .next_instance_id()
            .ok_or(InventoryError::MissingInstanceId)?;

        let mut next = self.clone();
        next.push_history(definition.price);
        next.gold = gold_after;
        next.items.insert(
            slot,
            ItemInstance {
                item_id,
                amount,
                runtime_id,
            },
        );
        let result = TransactionResult {
            gold_delta: -definition.price,
            responses: vec![next.full_sync_response()],
        };
        *self = next;
        Ok(result)
    }

    pub fn request_swap_item(
        &mut self,
        origin: Slot,
        target: Slot,
    ) -> Result<TransactionResult, InventoryError> {
        if !self.items.contains_key(&origin) {
            return Err(InventoryError::MissingItem(origin));
        }
        if origin != target {
            if self.items.contains_key(&target) {
                let left = self.items.remove(&origin).expect("origin was checked");
                let right = self.items.remove(&target).expect("target was checked");
                self.items.insert(origin, right);
                self.items.insert(target, left);
            } else {
                let item = self.items.remove(&origin).expect("origin was checked");
                self.items.insert(target, item);
            }
        }
        Ok(TransactionResult {
            gold_delta: 0,
            responses: vec![self.full_sync_response()],
        })
    }

    pub fn sell_item(
        &mut self,
        catalog: &Catalog,
        origin: Slot,
        sell_rate: f32,
        sell_block_remaining: Option<f32>,
    ) -> Result<TransactionResult, InventoryError> {
        let instance = self
            .items
            .get(&origin)
            .copied()
            .ok_or(InventoryError::MissingItem(origin))?;
        let definition = catalog
            .item(instance.item_id)
            .ok_or(InventoryError::UnknownItem(instance.item_id))?;
        if definition.unsellable {
            return Err(InventoryError::UnSellable(instance.item_id));
        }
        if definition.sell_block_time > 0.0 {
            let remaining = sell_block_remaining
                .ok_or(InventoryError::MissingSellBlockTimer(instance.item_id))?;
            if remaining > 0.1 {
                return Err(InventoryError::SellBlocked(instance.item_id));
            }
        }
        let refund = sell_refund(definition.price, sell_rate)?;
        let total = self.total_amount(instance.item_id)?;
        let selected = if definition.is_stackable {
            self.unique_matching_slot(instance.item_id)?
                .unwrap_or(origin)
        } else {
            origin
        };
        let gold_after = self
            .gold
            .checked_add(refund)
            .ok_or(InventoryError::GoldOverflow)?;
        let selected_instance = self
            .items
            .get(&selected)
            .copied()
            .ok_or(InventoryError::MissingItem(selected))?;

        let mut next = self.clone();
        next.push_history(-refund);
        next.gold = gold_after;
        let response = if definition.is_stackable && total >= 2 {
            let updated = ItemInstance {
                amount: selected_instance.amount - 1,
                ..selected_instance
            };
            next.items.insert(selected, updated);
            InventoryResponse::SyncItem {
                item: ItemInfo::occupied(selected, updated),
                is_removing: false,
            }
        } else {
            next.items.remove(&selected);
            InventoryResponse::SyncItem {
                item: ItemInfo::occupied(selected, selected_instance),
                is_removing: true,
            }
        };
        let result = TransactionResult {
            gold_delta: refund,
            responses: vec![response],
        };
        *self = next;
        Ok(result)
    }

    pub fn combine_item(
        &mut self,
        catalog: &Catalog,
        item_id: ItemId,
        requested_slot: Slot,
        item_blocked: bool,
        hidden_slot_available: Option<bool>,
        ids: &mut dyn InstanceIdSource,
    ) -> Result<TransactionResult, InventoryError> {
        let definition = catalog
            .item(item_id)
            .ok_or(InventoryError::UnknownItem(item_id))?;
        if item_blocked {
            return Err(InventoryError::ItemBlocked(item_id));
        }
        let mut available: Vec<ItemId> = self.items.values().map(|item| item.item_id).collect();
        let mut consumed = Vec::new();
        let mut visiting = BTreeSet::new();
        collect_consumed(
            catalog,
            item_id,
            &mut available,
            &mut consumed,
            &mut visiting,
        )?;
        let mut valuation_available: Vec<ItemId> =
            self.items.values().map(|item| item.item_id).collect();
        let owned_value = owned_component_value(
            catalog,
            item_id,
            &mut valuation_available,
            &mut BTreeSet::new(),
        )?;
        let cost = definition
            .price
            .checked_sub(owned_value)
            .ok_or(InventoryError::AmountOverflow)?;
        if cost > self.gold {
            return Err(InventoryError::NotEnoughGold {
                required: cost,
                available: self.gold,
            });
        }

        let consumed_ids: BTreeSet<ItemId> = consumed.iter().copied().collect();
        for current in self.items.values() {
            if current.item_id == item_id || consumed_ids.contains(&current.item_id) {
                continue;
            }
            if let Some(other) = catalog.item(current.item_id) {
                if other.group_id == definition.group_id {
                    return Err(InventoryError::AlreadyHasGroupItem(item_id));
                }
            }
        }

        let total_before = self.total_amount(item_id)?;
        if definition.max_item_amount != 0 && total_before >= i32::from(definition.max_item_amount)
        {
            return Err(InventoryError::MaxItemAmount(item_id));
        }
        let already_owned = self.has_item(item_id);
        if owned_value == 0
            && !(definition.is_stackable && already_owned)
            && self.category_occupied(definition.grade) >= category_capacity(definition.grade)
        {
            if definition.use_hidden_slot {
                match hidden_slot_available {
                    Some(true) => {}
                    Some(false) => return Err(InventoryError::NoEmptySlot),
                    None => return Err(InventoryError::MissingHiddenSlotState(item_id)),
                }
            } else {
                return Err(InventoryError::NoEmptySlot);
            }
        }

        let mut target_slot = if definition.is_stackable && already_owned {
            self.unique_matching_slot(item_id)?
                .ok_or(InventoryError::MissingItem(requested_slot))?
        } else if requested_slot.0 != 0 && !definition.use_hidden_slot {
            if self.items.contains_key(&requested_slot) {
                self.first_free_slot(definition.grade).unwrap_or(Slot(0))
            } else {
                requested_slot
            }
        } else {
            self.first_free_slot(definition.grade).unwrap_or(Slot(0))
        };
        let charged = cost.max(0);
        let gold_after = self
            .gold
            .checked_sub(charged)
            .ok_or(InventoryError::GoldOverflow)?;
        let new_amount = if definition.is_stackable {
            total_before
                .checked_add(1)
                .ok_or(InventoryError::AmountOverflow)?
        } else {
            1
        };

        let mut next = self.clone();
        next.push_history(charged);
        if definition.grade != ItemGrade::Starter {
            let mut lowest_removed = 16_u8;
            for component in consumed {
                if !next.has_item(component) {
                    continue;
                }
                let slot = next
                    .unique_matching_slot(component)?
                    .ok_or(InventoryError::MissingItem(requested_slot))?;
                next.items.remove(&slot);
                lowest_removed = lowest_removed.min(slot.0);
                target_slot = Slot(target_slot.0.min(lowest_removed));
            }
        }
        next.gold = gold_after;
        if let Some(existing) = next.items.get_mut(&target_slot) {
            if existing.item_id != item_id {
                return Err(InventoryError::SlotOccupied(target_slot));
            }
            existing.amount = new_amount;
        } else {
            let runtime_id = ids
                .next_instance_id()
                .ok_or(InventoryError::MissingInstanceId)?;
            next.items.insert(
                target_slot,
                ItemInstance {
                    item_id,
                    amount: new_amount,
                    runtime_id,
                },
            );
        }
        let result = TransactionResult {
            gold_delta: -charged,
            responses: vec![next.full_sync_response()],
        };
        *self = next;
        Ok(result)
    }

    pub fn shop_item_undo(
        &mut self,
        ids: &mut dyn InstanceIdSource,
    ) -> Result<TransactionResult, InventoryError> {
        let entry = self.undo.last().cloned().ok_or(InventoryError::EmptyUndo)?;
        let mut restore = Vec::new();
        for (index, raw_slot) in SHOP_SNAPSHOT_SLOTS.iter().copied().enumerate() {
            let slot = Slot(raw_slot);
            let snapshot = entry.items[index];
            if self
                .item(slot)
                .is_some_and(|current| snapshot_matches(current, snapshot))
            {
                continue;
            }
            if snapshot.is_some() {
                restore.push((index, slot));
            }
        }
        let gold_after = self
            .gold
            .checked_add(entry.gold_delta)
            .ok_or(InventoryError::GoldOverflow)?;
        let mut restored_ids = Vec::new();
        restored_ids
            .try_reserve(restore.len())
            .map_err(|_| InventoryError::AmountOverflow)?;
        for _ in &restore {
            restored_ids.push(
                ids.next_instance_id()
                    .ok_or(InventoryError::MissingInstanceId)?,
            );
        }

        let mut next = self.clone();
        next.undo.pop();
        let mut responses = Vec::new();
        let mut restore_ids = restored_ids.into_iter();
        for (index, raw_slot) in SHOP_SNAPSHOT_SLOTS.iter().copied().enumerate() {
            let slot = Slot(raw_slot);
            let snapshot = entry.items[index];
            if self
                .item(slot)
                .is_some_and(|current| snapshot_matches(current, snapshot))
            {
                continue;
            }
            next.items.remove(&slot);
            if let Some(snapshot) = snapshot {
                let item = ItemInstance {
                    item_id: snapshot.item_id,
                    amount: snapshot.amount,
                    runtime_id: restore_ids.next().expect("IDs were preallocated"),
                };
                next.items.insert(slot, item);
                responses.push(InventoryResponse::SyncItem {
                    item: ItemInfo::occupied(slot, item),
                    is_removing: false,
                });
            }
        }
        next.gold = gold_after;
        responses.push(next.full_sync_response());
        let result = TransactionResult {
            gold_delta: entry.gold_delta,
            responses,
        };
        *self = next;
        Ok(result)
    }

    fn total_amount(&self, item_id: ItemId) -> Result<i32, InventoryError> {
        self.items
            .values()
            .filter(|item| item.item_id == item_id)
            .try_fold(0_i32, |sum, item| {
                sum.checked_add(item.amount)
                    .ok_or(InventoryError::AmountOverflow)
            })
    }

    fn has_item(&self, item_id: ItemId) -> bool {
        self.items.values().any(|item| item.item_id == item_id)
    }

    fn unique_matching_slot(&self, item_id: ItemId) -> Result<Option<Slot>, InventoryError> {
        let mut slots = self
            .items
            .iter()
            .filter(|(_, item)| item.item_id == item_id)
            .map(|(slot, _)| *slot);
        let first = slots.next();
        if slots.next().is_some() {
            return Err(InventoryError::AmbiguousItemSelection(item_id));
        }
        Ok(first)
    }

    fn first_free_slot(&self, grade: ItemGrade) -> Option<Slot> {
        let slots: &[u8] = if grade == ItemGrade::Starter {
            &[9, 10]
        } else {
            &[11, 12, 13, 14, 15, 16]
        };
        slots
            .iter()
            .copied()
            .map(Slot)
            .find(|slot| !self.items.contains_key(slot))
    }

    fn category_occupied(&self, grade: ItemGrade) -> usize {
        self.items
            .keys()
            .filter(|slot| {
                if grade == ItemGrade::Starter {
                    slot.0 == 9 || slot.0 == 10
                } else {
                    (11..=17).contains(&slot.0)
                }
            })
            .count()
    }

    fn push_history(&mut self, gold_delta: i32) {
        self.undo.push(UndoEntry {
            items: SHOP_SNAPSHOT_SLOTS.map(|raw_slot| {
                let slot = Slot(raw_slot);
                self.items
                    .get(&slot)
                    .map(|item| ItemInfo::occupied(slot, *item))
            }),
            gold_delta,
        });
    }

    fn full_sync_response(&self) -> InventoryResponse {
        InventoryResponse::SyncInventoryAll {
            items: self.inventory_records(),
        }
    }
}

fn category_capacity(grade: ItemGrade) -> usize {
    if grade == ItemGrade::Starter { 2 } else { 6 }
}

fn collect_consumed(
    catalog: &Catalog,
    item_id: ItemId,
    available: &mut Vec<ItemId>,
    consumed: &mut Vec<ItemId>,
    visiting: &mut BTreeSet<ItemId>,
) -> Result<(), InventoryError> {
    if catalog.item(item_id).is_none() {
        return Ok(());
    }
    if !visiting.insert(item_id) {
        return Err(InventoryError::RecipeCycle(item_id));
    }
    for component in catalog.components(item_id) {
        if let Some(index) = available
            .iter()
            .position(|candidate| candidate == component)
        {
            available.remove(index);
            consumed.push(*component);
        } else {
            collect_consumed(catalog, *component, available, consumed, visiting)?;
        }
    }
    visiting.remove(&item_id);
    Ok(())
}

fn owned_component_value(
    catalog: &Catalog,
    item_id: ItemId,
    available: &mut Vec<ItemId>,
    visiting: &mut BTreeSet<ItemId>,
) -> Result<i32, InventoryError> {
    if catalog.item(item_id).is_none() {
        return Ok(0);
    }
    if !visiting.insert(item_id) {
        return Err(InventoryError::RecipeCycle(item_id));
    }
    let mut total = 0_i32;
    for component in catalog.components(item_id) {
        let present = available.iter().any(|candidate| candidate == component);
        if present {
            if let Some(definition) = catalog.item(*component) {
                let index = available
                    .iter()
                    .position(|candidate| candidate == component)
                    .expect("presence was checked");
                available.remove(index);
                total = total
                    .checked_add(definition.price)
                    .ok_or(InventoryError::AmountOverflow)?;
            }
        } else {
            total = total
                .checked_add(owned_component_value(
                    catalog, *component, available, visiting,
                )?)
                .ok_or(InventoryError::AmountOverflow)?;
        }
    }
    visiting.remove(&item_id);
    Ok(total)
}

fn snapshot_matches(current: ItemInstance, snapshot: Option<ItemInfo>) -> bool {
    snapshot.is_some_and(|snapshot| {
        snapshot.item_id == current.item_id && snapshot.amount == current.amount
    })
}

fn sell_refund(price: i32, rate: f32) -> Result<i32, InventoryError> {
    if !rate.is_finite() {
        return Err(InventoryError::InvalidSellRate);
    }
    let value = rate * price as f32;
    let rounded = (value + value + 0.5).round_ties_even();
    if !rounded.is_finite() || !(-2_147_483_648.0..2_147_483_648.0).contains(&rounded) {
        return Err(InventoryError::InvalidSellRefund);
    }
    Ok((rounded as i32) >> 1)
}

#[derive(Clone, Debug, PartialEq)]
pub enum InventoryError {
    UnknownItem(ItemId),
    ItemBlocked(ItemId),
    NotEnoughGold { required: i32, available: i32 },
    MaxItemAmount(ItemId),
    NoEmptySlot,
    AlreadyHasGroupItem(ItemId),
    SlotOccupied(Slot),
    MissingItem(Slot),
    UnSellable(ItemId),
    SellBlocked(ItemId),
    MissingSellBlockTimer(ItemId),
    MissingHiddenSlotState(ItemId),
    AmbiguousItemSelection(ItemId),
    MissingInstanceId,
    EmptyUndo,
    InvalidAmount,
    DuplicateSlot(Slot),
    InvalidUndoEntry,
    GoldOverflow,
    AmountOverflow,
    InvalidSellRate,
    InvalidSellRefund,
    RecipeCycle(ItemId),
}

impl fmt::Display for InventoryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownItem(item) => write!(formatter, "item {} has no definition", item.0),
            Self::ItemBlocked(item) => write!(
                formatter,
                "item {} is blocked by the current game mode",
                item.0
            ),
            Self::NotEnoughGold {
                required,
                available,
            } => {
                write!(
                    formatter,
                    "purchase requires {required} gold but only {available} is available"
                )
            }
            Self::MaxItemAmount(item) => {
                write!(formatter, "item {} reached its maximum amount", item.0)
            }
            Self::NoEmptySlot => write!(formatter, "no empty inventory slot is available"),
            Self::AlreadyHasGroupItem(item) => write!(
                formatter,
                "an incompatible group item blocks item {}",
                item.0
            ),
            Self::SlotOccupied(slot) => write!(formatter, "inventory slot {} is occupied", slot.0),
            Self::MissingItem(slot) => write!(formatter, "inventory slot {} has no item", slot.0),
            Self::UnSellable(item) => write!(formatter, "item {} is unsellable", item.0),
            Self::SellBlocked(item) => {
                write!(formatter, "item {} is still blocked from sale", item.0)
            }
            Self::MissingSellBlockTimer(item) => {
                write!(formatter, "item {} requires its sale-block timer", item.0)
            }
            Self::MissingHiddenSlotState(item) => {
                write!(formatter, "item {} requires hidden-slot state", item.0)
            }
            Self::AmbiguousItemSelection(item) => write!(
                formatter,
                "item {} has ambiguous native TMap selection",
                item.0
            ),
            Self::MissingInstanceId => {
                write!(formatter, "the runtime instance-id source is unavailable")
            }
            Self::EmptyUndo => write!(formatter, "the shop undo stack is empty"),
            Self::InvalidAmount => write!(formatter, "an item amount is invalid"),
            Self::DuplicateSlot(slot) => write!(
                formatter,
                "inventory slot {} was supplied more than once",
                slot.0
            ),
            Self::InvalidUndoEntry => write!(formatter, "an undo snapshot is malformed"),
            Self::GoldOverflow => write!(formatter, "the gold result exceeds i32"),
            Self::AmountOverflow => write!(formatter, "an item or recipe amount exceeds i32"),
            Self::InvalidSellRate => write!(formatter, "the sell rate must be finite"),
            Self::InvalidSellRefund => {
                write!(formatter, "the native sell rounding result exceeds i32")
            }
            Self::RecipeCycle(item) => {
                write!(formatter, "the recipe graph cycles at item {}", item.0)
            }
        }
    }
}

impl StdError for InventoryError {}
