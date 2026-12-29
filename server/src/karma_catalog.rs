use std::error::Error;
use std::fmt::{self, Display, Formatter};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftPosition {
    None,
    GuardianLane,
    MidLane,
    Jungle,
    SpiritLaneRange,
    SpiritLaneSupport,
}

const NO_POSITION_RESTRICTION: &[DraftPosition] = &[];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KarmaSpell {
    pub row_name: &'static str,
    pub spell_id: u32,
    pub skill_id: u32,
    pub community_level_required: u8,
    pub positions: &'static [DraftPosition],
}

pub const KARMA_SPELLS: [KarmaSpell; 15] = [
    KarmaSpell {
        row_name: "1",
        spell_id: 40101000,
        skill_id: 40101000,
        community_level_required: 1,
        positions: NO_POSITION_RESTRICTION,
    },
    KarmaSpell {
        row_name: "2",
        spell_id: 40101001,
        skill_id: 40101001,
        community_level_required: 1,
        positions: NO_POSITION_RESTRICTION,
    },
    KarmaSpell {
        row_name: "3",
        spell_id: 40101002,
        skill_id: 40101002,
        community_level_required: 3,
        positions: NO_POSITION_RESTRICTION,
    },
    KarmaSpell {
        row_name: "4",
        spell_id: 40101003,
        skill_id: 40101003,
        community_level_required: 2,
        positions: NO_POSITION_RESTRICTION,
    },
    KarmaSpell {
        row_name: "5",
        spell_id: 40101004,
        skill_id: 40101004,
        community_level_required: 1,
        positions: NO_POSITION_RESTRICTION,
    },
    KarmaSpell {
        row_name: "6",
        spell_id: 40101005,
        skill_id: 40101005,
        community_level_required: 5,
        positions: NO_POSITION_RESTRICTION,
    },
    KarmaSpell {
        row_name: "7",
        spell_id: 40101006,
        skill_id: 40101006,
        community_level_required: 1,
        positions: NO_POSITION_RESTRICTION,
    },
    KarmaSpell {
        row_name: "9",
        spell_id: 40101008,
        skill_id: 40101008,
        community_level_required: 6,
        positions: NO_POSITION_RESTRICTION,
    },
    KarmaSpell {
        row_name: "10",
        spell_id: 40101009,
        skill_id: 40101009,
        community_level_required: 7,
        positions: NO_POSITION_RESTRICTION,
    },
    KarmaSpell {
        row_name: "11",
        spell_id: 40101010,
        skill_id: 40101010,
        community_level_required: 9,
        positions: NO_POSITION_RESTRICTION,
    },
    KarmaSpell {
        row_name: "13",
        spell_id: 40101012,
        skill_id: 40101012,
        community_level_required: 4,
        positions: NO_POSITION_RESTRICTION,
    },
    KarmaSpell {
        row_name: "15",
        spell_id: 40101014,
        skill_id: 40101014,
        community_level_required: 1,
        positions: NO_POSITION_RESTRICTION,
    },
    KarmaSpell {
        row_name: "16",
        spell_id: 40101015,
        skill_id: 40101015,
        community_level_required: 8,
        positions: NO_POSITION_RESTRICTION,
    },
    KarmaSpell {
        row_name: "17",
        spell_id: 40101016,
        skill_id: 40101016,
        community_level_required: 10,
        positions: NO_POSITION_RESTRICTION,
    },
    KarmaSpell {
        row_name: "19",
        spell_id: 40101018,
        skill_id: 40101018,
        community_level_required: 10,
        positions: NO_POSITION_RESTRICTION,
    },
];

pub const DEFAULT_SPELLS_BY_POSITION: [(DraftPosition, u32, u32); 6] = [
    (DraftPosition::None, 40101006, 40101001),
    (DraftPosition::GuardianLane, 40101006, 40101001),
    (DraftPosition::MidLane, 40101006, 40101001),
    (DraftPosition::Jungle, 40101006, 40101000),
    (DraftPosition::SpiritLaneRange, 40101006, 40101001),
    (DraftPosition::SpiritLaneSupport, 40101006, 40101014),
];

pub const EMPTY_KARMA_SLOTS: [u32; 2] = [0, 0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KarmaSelectionError {
    Spectator,
    InvalidSlot(u8),
    UnknownSpell(u32),
    RoundUnavailable,
    InvalidRoundStatus(u8),
    PositionNotAllowed {
        spell_id: u32,
        position: DraftPosition,
    },
}

impl Display for KarmaSelectionError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Spectator => formatter.write_str("spectators cannot select Karma"),
            Self::InvalidSlot(slot) => write!(formatter, "Karma slot {slot} is outside 0..=1"),
            Self::UnknownSpell(spell_id) => {
                write!(
                    formatter,
                    "Karma SpellID {spell_id} is absent from DT_Spell"
                )
            }
            Self::RoundUnavailable => {
                formatter.write_str("Karma selection requires an active draft round")
            }
            Self::InvalidRoundStatus(status) => write!(
                formatter,
                "Karma selection requires RoundStatus 50, 60 or 70, got {status}"
            ),
            Self::PositionNotAllowed { spell_id, position } => write!(
                formatter,
                "Karma SpellID {spell_id} does not allow position {position:?}"
            ),
        }
    }
}

impl Error for KarmaSelectionError {}

pub fn karma_spell(spell_id: u32) -> Option<&'static KarmaSpell> {
    KARMA_SPELLS.iter().find(|spell| spell.spell_id == spell_id)
}

pub fn apply_local_karma_selection(
    slots: &mut [u32; 2],
    slot: u8,
    spell_id: u32,
    is_editor_tool: bool,
    spectator: bool,
    round_status: Option<u8>,
    position: DraftPosition,
) -> Result<bool, KarmaSelectionError> {
    if spectator {
        return Err(KarmaSelectionError::Spectator);
    }
    if slot > 1 {
        return Err(KarmaSelectionError::InvalidSlot(slot));
    }
    let spell = karma_spell(spell_id).ok_or(KarmaSelectionError::UnknownSpell(spell_id))?;
    if !spell.positions.is_empty() && !spell.positions.contains(&position) {
        return Err(KarmaSelectionError::PositionNotAllowed { spell_id, position });
    }
    if !is_editor_tool {
        let status = round_status.ok_or(KarmaSelectionError::RoundUnavailable)?;
        if !matches!(status, 50 | 60 | 70) {
            return Err(KarmaSelectionError::InvalidRoundStatus(status));
        }
    }

    let target = usize::from(slot);
    let other = usize::from(1 - slot);
    let swapped = slots[other] == spell_id;
    if swapped {
        slots[other] = slots[target];
    }
    slots[target] = spell_id;
    Ok(swapped)
}
