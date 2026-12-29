#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SkillSlot {
    None = 0,
    BaseAttack = 2,
    Q = 3,
    Rmb = 4,
    E = 5,
    Ultimate = 6,
}

impl SkillSlot {
    pub const fn wire_value(self) -> u8 {
        self as u8
    }

    pub const fn from_wire(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            2 => Some(Self::BaseAttack),
            3 => Some(Self::Q),
            4 => Some(Self::Rmb),
            5 => Some(Self::E),
            6 => Some(Self::Ultimate),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SkillLevelRule {
    pub starting_level: u8,
    pub max_levels_2_through_19: [u8; 18],
}

impl SkillLevelRule {
    pub fn max_level_for_hero_level(&self, hero_level: u8) -> Option<u8> {
        if (2..=19).contains(&hero_level) {
            Some(self.max_levels_2_through_19[usize::from(hero_level - 2)])
        } else {
            None
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SkillTableRow {
    pub row_name: &'static str,
    pub table_id: &'static str,
    pub skill_level: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct HeroSkill {
    pub slot: SkillSlot,
    pub group_id: &'static str,
    pub level_rule: &'static SkillLevelRule,
    pub table_rows: &'static [SkillTableRow],
}

impl HeroSkill {
    pub fn rows_at_level(&self, skill_level: u8) -> impl Iterator<Item = &'static SkillTableRow> {
        self.table_rows
            .iter()
            .filter(move |row| row.skill_level == skill_level)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct HeroSkillLoadout {
    pub hero_id: u32,
    pub skill_slot_id: &'static str,
    pub skill_max_lv_id: &'static str,
    pub auto_skill_id: &'static str,
    pub skills: [HeroSkill; 5],
    auto_plan: [SkillSlot; 20],
}

impl HeroSkillLoadout {
    pub fn skill(&self, slot: SkillSlot) -> Option<&HeroSkill> {
        self.skills.iter().find(|skill| skill.slot == slot)
    }

    pub fn auto_plan_slot(&self, point: u8) -> Option<SkillSlot> {
        match point {
            1..=20 => Some(self.auto_plan[usize::from(point - 1)]),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuntimeSlotData {
    pub replicated_table_unique_index: i32,
    pub slot: SkillSlot,
    pub data_type: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeSlotDataError {
    MissingDataManagerTableUniqueIndex { table_id: &'static str },
}

pub fn runtime_slot_data(
    row: &SkillTableRow,
    slot: SkillSlot,
    data_manager_index: Option<i32>,
) -> Result<RuntimeSlotData, RuntimeSlotDataError> {
    let replicated_table_unique_index =
        data_manager_index.ok_or(RuntimeSlotDataError::MissingDataManagerTableUniqueIndex {
            table_id: row.table_id,
        })?;
    Ok(RuntimeSlotData {
        replicated_table_unique_index,
        slot,
        data_type: 2,
    })
}

pub const HERO_SKILL_LOADOUT_COUNT: usize = 41;

static LEVEL_RULE_0: SkillLevelRule = SkillLevelRule {
    starting_level: 1,
    max_levels_2_through_19: [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
};

static LEVEL_RULE_1: SkillLevelRule = SkillLevelRule {
    starting_level: 0,
    max_levels_2_through_19: [1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5],
};

static LEVEL_RULE_2: SkillLevelRule = SkillLevelRule {
    starting_level: 0,
    max_levels_2_through_19: [0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 3, 3, 3],
};

static LEVEL_RULE_3: SkillLevelRule = SkillLevelRule {
    starting_level: 1,
    max_levels_2_through_19: [2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6],
};

static ROWS_1001_BASEATTACK: &[SkillTableRow] = &[SkillTableRow {
    row_name: "10044",
    table_id: "1001010101",
    skill_level: 1,
}];

static ROWS_1001_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10056",
        table_id: "1001010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10057",
        table_id: "1001010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10058",
        table_id: "1001010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10059",
        table_id: "1001010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10060",
        table_id: "1001010305",
        skill_level: 5,
    },
];

static ROWS_1001_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10046",
        table_id: "1001010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10047",
        table_id: "1001010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10048",
        table_id: "1001010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10049",
        table_id: "1001010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10050",
        table_id: "1001010205",
        skill_level: 5,
    },
];

static ROWS_1001_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10066",
        table_id: "1001010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10067",
        table_id: "1001010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10068",
        table_id: "1001010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10069",
        table_id: "1001010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10070",
        table_id: "1001010405",
        skill_level: 5,
    },
];

static ROWS_1001_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10076",
        table_id: "1001010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10077",
        table_id: "1001010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10078",
        table_id: "1001010503",
        skill_level: 3,
    },
];

static ROWS_1002_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10091",
        table_id: "1002010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10092",
        table_id: "1002010102",
        skill_level: 1,
    },
];

static ROWS_1002_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10098",
        table_id: "1002010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10099",
        table_id: "1002010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10100",
        table_id: "1002010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10101",
        table_id: "1002010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10102",
        table_id: "1002010305",
        skill_level: 5,
    },
];

static ROWS_1002_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10093",
        table_id: "1002010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10094",
        table_id: "1002010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10095",
        table_id: "1002010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10096",
        table_id: "1002010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10097",
        table_id: "1002010205",
        skill_level: 5,
    },
];

static ROWS_1002_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10103",
        table_id: "1002010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10112",
        table_id: "1002010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10121",
        table_id: "1002010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10130",
        table_id: "1002010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10139",
        table_id: "1002010405",
        skill_level: 5,
    },
];

static ROWS_1002_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10148",
        table_id: "1002010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10149",
        table_id: "1002010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10150",
        table_id: "1002010503",
        skill_level: 3,
    },
];

static ROWS_1003_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10160",
        table_id: "1003010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10161",
        table_id: "1003010102",
        skill_level: 1,
    },
];

static ROWS_1003_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10167",
        table_id: "1003010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10168",
        table_id: "1003010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10169",
        table_id: "1003010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10170",
        table_id: "1003010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10171",
        table_id: "1003010305",
        skill_level: 5,
    },
];

static ROWS_1003_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10162",
        table_id: "1003010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10163",
        table_id: "1003010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10164",
        table_id: "1003010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10165",
        table_id: "1003010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10166",
        table_id: "1003010205",
        skill_level: 5,
    },
];

static ROWS_1003_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10172",
        table_id: "1003010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10173",
        table_id: "1003010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10174",
        table_id: "1003010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10175",
        table_id: "1003010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10176",
        table_id: "1003010405",
        skill_level: 5,
    },
];

static ROWS_1003_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10177",
        table_id: "1003010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10178",
        table_id: "1003010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10179",
        table_id: "1003010503",
        skill_level: 3,
    },
];

static ROWS_1004_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10187",
        table_id: "1004010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10188",
        table_id: "1004010102",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10189",
        table_id: "1004010103",
        skill_level: 1,
    },
];

static ROWS_1004_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10201",
        table_id: "1004010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10202",
        table_id: "1004010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10203",
        table_id: "1004010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10204",
        table_id: "1004010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10205",
        table_id: "1004010305",
        skill_level: 5,
    },
];

static ROWS_1004_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10191",
        table_id: "1004010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10192",
        table_id: "1004010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10193",
        table_id: "1004010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10194",
        table_id: "1004010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10195",
        table_id: "1004010205",
        skill_level: 5,
    },
];

static ROWS_1004_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10216",
        table_id: "1004010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10217",
        table_id: "1004010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10218",
        table_id: "1004010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10219",
        table_id: "1004010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10220",
        table_id: "1004010405",
        skill_level: 5,
    },
];

static ROWS_1004_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10221",
        table_id: "1004010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10222",
        table_id: "1004010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10223",
        table_id: "1004010503",
        skill_level: 3,
    },
];

static ROWS_1005_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10231",
        table_id: "1005010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10232",
        table_id: "1005010102",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10233",
        table_id: "1005010103",
        skill_level: 1,
    },
];

static ROWS_1005_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10240",
        table_id: "1005010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10241",
        table_id: "1005010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10242",
        table_id: "1005010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10243",
        table_id: "1005010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10244",
        table_id: "1005010305",
        skill_level: 5,
    },
];

static ROWS_1005_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10235",
        table_id: "1005010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10236",
        table_id: "1005010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10237",
        table_id: "1005010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10238",
        table_id: "1005010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10239",
        table_id: "1005010205",
        skill_level: 5,
    },
];

static ROWS_1005_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10245",
        table_id: "1005010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10246",
        table_id: "1005010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10247",
        table_id: "1005010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10248",
        table_id: "1005010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10249",
        table_id: "1005010405",
        skill_level: 5,
    },
];

static ROWS_1005_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10250",
        table_id: "1005010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10251",
        table_id: "1005010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10252",
        table_id: "1005010503",
        skill_level: 3,
    },
];

static ROWS_1006_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10264",
        table_id: "1006010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10265",
        table_id: "1006010102",
        skill_level: 1,
    },
];

static ROWS_1006_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10273",
        table_id: "1006010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10274",
        table_id: "1006010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10275",
        table_id: "1006010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10276",
        table_id: "1006010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10277",
        table_id: "1006010305",
        skill_level: 5,
    },
];

static ROWS_1006_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10268",
        table_id: "1006010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10269",
        table_id: "1006010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10270",
        table_id: "1006010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10271",
        table_id: "1006010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10272",
        table_id: "1006010205",
        skill_level: 5,
    },
];

static ROWS_1006_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10278",
        table_id: "1006010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10279",
        table_id: "1006010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10280",
        table_id: "1006010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10281",
        table_id: "1006010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10282",
        table_id: "1006010405",
        skill_level: 5,
    },
];

static ROWS_1006_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10283",
        table_id: "1006010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10284",
        table_id: "1006010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10285",
        table_id: "1006010503",
        skill_level: 3,
    },
];

static ROWS_1007_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10293",
        table_id: "1007010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10294",
        table_id: "1007010102",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10295",
        table_id: "1007010103",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10296",
        table_id: "1007010104",
        skill_level: 1,
    },
];

static ROWS_1007_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10302",
        table_id: "1007010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10303",
        table_id: "1007010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10304",
        table_id: "1007010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10305",
        table_id: "1007010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10306",
        table_id: "1007010305",
        skill_level: 5,
    },
];

static ROWS_1007_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10297",
        table_id: "1007010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10298",
        table_id: "1007010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10299",
        table_id: "1007010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10300",
        table_id: "1007010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10301",
        table_id: "1007010205",
        skill_level: 5,
    },
];

static ROWS_1007_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10307",
        table_id: "1007010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10308",
        table_id: "1007010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10309",
        table_id: "1007010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10310",
        table_id: "1007010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10311",
        table_id: "1007010405",
        skill_level: 5,
    },
];

static ROWS_1007_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10312",
        table_id: "1007010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10313",
        table_id: "1007010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10314",
        table_id: "1007010503",
        skill_level: 3,
    },
];

static ROWS_1009_BASEATTACK: &[SkillTableRow] = &[SkillTableRow {
    row_name: "10322",
    table_id: "1009010101",
    skill_level: 1,
}];

static ROWS_1009_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10329",
        table_id: "1009010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10330",
        table_id: "1009010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10331",
        table_id: "1009010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10332",
        table_id: "1009010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10333",
        table_id: "1009010305",
        skill_level: 5,
    },
];

static ROWS_1009_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10324",
        table_id: "1009010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10325",
        table_id: "1009010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10326",
        table_id: "1009010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10327",
        table_id: "1009010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10328",
        table_id: "1009010205",
        skill_level: 5,
    },
];

static ROWS_1009_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10334",
        table_id: "1009010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10335",
        table_id: "1009010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10336",
        table_id: "1009010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10337",
        table_id: "1009010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10338",
        table_id: "1009010405",
        skill_level: 5,
    },
];

static ROWS_1009_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10339",
        table_id: "1009010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10340",
        table_id: "1009010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10341",
        table_id: "1009010503",
        skill_level: 3,
    },
];

static ROWS_1010_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10347",
        table_id: "1010010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10348",
        table_id: "1010010102",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10349",
        table_id: "1010010103",
        skill_level: 1,
    },
];

static ROWS_1010_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10355",
        table_id: "1010010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10356",
        table_id: "1010010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10357",
        table_id: "1010010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10358",
        table_id: "1010010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10359",
        table_id: "1010010305",
        skill_level: 5,
    },
];

static ROWS_1010_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10350",
        table_id: "1010010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10351",
        table_id: "1010010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10352",
        table_id: "1010010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10353",
        table_id: "1010010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10354",
        table_id: "1010010205",
        skill_level: 5,
    },
];

static ROWS_1010_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10360",
        table_id: "1010010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10361",
        table_id: "1010010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10362",
        table_id: "1010010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10363",
        table_id: "1010010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10364",
        table_id: "1010010405",
        skill_level: 5,
    },
];

static ROWS_1010_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10365",
        table_id: "1010010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10366",
        table_id: "1010010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10367",
        table_id: "1010010503",
        skill_level: 3,
    },
];

static ROWS_1011_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10377",
        table_id: "1011010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10378",
        table_id: "1011010102",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10379",
        table_id: "1011010103",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10380",
        table_id: "1011010104",
        skill_level: 4,
    },
];

static ROWS_1011_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10392",
        table_id: "1011010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10394",
        table_id: "1011010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10396",
        table_id: "1011010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10398",
        table_id: "1011010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10400",
        table_id: "1011010305",
        skill_level: 5,
    },
];

static ROWS_1011_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10382",
        table_id: "1011010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10384",
        table_id: "1011010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10386",
        table_id: "1011010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10388",
        table_id: "1011010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10390",
        table_id: "1011010205",
        skill_level: 5,
    },
];

static ROWS_1011_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10402",
        table_id: "1011010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10411",
        table_id: "1011010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10420",
        table_id: "1011010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10429",
        table_id: "1011010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10438",
        table_id: "1011010405",
        skill_level: 5,
    },
];

static ROWS_1011_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10447",
        table_id: "1011010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10448",
        table_id: "1011010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10449",
        table_id: "1011010503",
        skill_level: 3,
    },
];

static ROWS_1012_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10459",
        table_id: "1012010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10460",
        table_id: "1012010102",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10461",
        table_id: "1012010103",
        skill_level: 1,
    },
];

static ROWS_1012_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10467",
        table_id: "1012010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10468",
        table_id: "1012010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10469",
        table_id: "1012010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10470",
        table_id: "1012010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10471",
        table_id: "1012010305",
        skill_level: 5,
    },
];

static ROWS_1012_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10462",
        table_id: "1012010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10463",
        table_id: "1012010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10464",
        table_id: "1012010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10465",
        table_id: "1012010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10466",
        table_id: "1012010205",
        skill_level: 5,
    },
];

static ROWS_1012_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10472",
        table_id: "1012010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10473",
        table_id: "1012010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10474",
        table_id: "1012010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10475",
        table_id: "1012010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10476",
        table_id: "1012010405",
        skill_level: 5,
    },
];

static ROWS_1012_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10477",
        table_id: "1012010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10478",
        table_id: "1012010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10479",
        table_id: "1012010503",
        skill_level: 3,
    },
];

static ROWS_1013_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10489",
        table_id: "1013010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10490",
        table_id: "1013010102",
        skill_level: 1,
    },
];

static ROWS_1013_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10496",
        table_id: "1013010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10497",
        table_id: "1013010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10498",
        table_id: "1013010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10499",
        table_id: "1013010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10500",
        table_id: "1013010305",
        skill_level: 5,
    },
];

static ROWS_1013_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10491",
        table_id: "1013010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10492",
        table_id: "1013010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10493",
        table_id: "1013010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10494",
        table_id: "1013010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10495",
        table_id: "1013010205",
        skill_level: 5,
    },
];

static ROWS_1013_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10501",
        table_id: "1013010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10502",
        table_id: "1013010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10503",
        table_id: "1013010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10504",
        table_id: "1013010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10505",
        table_id: "1013010405",
        skill_level: 5,
    },
];

static ROWS_1013_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10506",
        table_id: "1013010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10507",
        table_id: "1013010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10508",
        table_id: "1013010503",
        skill_level: 3,
    },
];

static ROWS_1014_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10516",
        table_id: "1014010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10517",
        table_id: "1014010102",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10518",
        table_id: "1014010103",
        skill_level: 1,
    },
];

static ROWS_1014_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10529",
        table_id: "1014010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10530",
        table_id: "1014010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10531",
        table_id: "1014010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10532",
        table_id: "1014010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10533",
        table_id: "1014010305",
        skill_level: 5,
    },
];

static ROWS_1014_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10519",
        table_id: "1014010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10521",
        table_id: "1014010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10523",
        table_id: "1014010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10525",
        table_id: "1014010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10527",
        table_id: "1014010205",
        skill_level: 5,
    },
];

static ROWS_1014_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10534",
        table_id: "1014010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10535",
        table_id: "1014010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10536",
        table_id: "1014010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10537",
        table_id: "1014010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10538",
        table_id: "1014010405",
        skill_level: 5,
    },
];

static ROWS_1014_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10539",
        table_id: "1014010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10540",
        table_id: "1014010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10541",
        table_id: "1014010503",
        skill_level: 3,
    },
];

static ROWS_1015_BASEATTACK: &[SkillTableRow] = &[SkillTableRow {
    row_name: "10550",
    table_id: "1015010101",
    skill_level: 1,
}];

static ROWS_1015_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10577",
        table_id: "1015010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10578",
        table_id: "1015010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10579",
        table_id: "1015010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10580",
        table_id: "1015010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10581",
        table_id: "1015010305",
        skill_level: 5,
    },
];

static ROWS_1015_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10553",
        table_id: "1015010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10557",
        table_id: "1015010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10561",
        table_id: "1015010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10565",
        table_id: "1015010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10569",
        table_id: "1015010205",
        skill_level: 5,
    },
    SkillTableRow {
        row_name: "10573",
        table_id: "1015010206",
        skill_level: 6,
    },
];

static ROWS_1015_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10582",
        table_id: "1015010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10583",
        table_id: "1015010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10584",
        table_id: "1015010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10585",
        table_id: "1015010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10586",
        table_id: "1015010405",
        skill_level: 5,
    },
];

static ROWS_1015_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10587",
        table_id: "1015010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10588",
        table_id: "1015010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10589",
        table_id: "1015010503",
        skill_level: 3,
    },
];

static ROWS_1016_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10599",
        table_id: "1016010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10600",
        table_id: "1016010102",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10601",
        table_id: "1016010103",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10602",
        table_id: "1016010104",
        skill_level: 1,
    },
];

static ROWS_1016_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10648",
        table_id: "1016010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10649",
        table_id: "1016010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10650",
        table_id: "1016010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10651",
        table_id: "1016010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10652",
        table_id: "1016010305",
        skill_level: 5,
    },
];

static ROWS_1016_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10603",
        table_id: "1016010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10612",
        table_id: "1016010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10621",
        table_id: "1016010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10630",
        table_id: "1016010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10639",
        table_id: "1016010205",
        skill_level: 5,
    },
];

static ROWS_1016_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10653",
        table_id: "1016010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10654",
        table_id: "1016010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10655",
        table_id: "1016010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10656",
        table_id: "1016010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10657",
        table_id: "1016010405",
        skill_level: 5,
    },
];

static ROWS_1016_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10658",
        table_id: "1016010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10659",
        table_id: "1016010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10660",
        table_id: "1016010503",
        skill_level: 3,
    },
];

static ROWS_1017_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10669",
        table_id: "1017010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10670",
        table_id: "1017010102",
        skill_level: 1,
    },
];

static ROWS_1017_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10681",
        table_id: "1017010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10682",
        table_id: "1017010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10683",
        table_id: "1017010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10684",
        table_id: "1017010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10685",
        table_id: "1017010305",
        skill_level: 5,
    },
];

static ROWS_1017_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10671",
        table_id: "1017010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10673",
        table_id: "1017010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10675",
        table_id: "1017010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10677",
        table_id: "1017010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10679",
        table_id: "1017010205",
        skill_level: 5,
    },
];

static ROWS_1017_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10686",
        table_id: "1017010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10687",
        table_id: "1017010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10688",
        table_id: "1017010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10689",
        table_id: "1017010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10690",
        table_id: "1017010405",
        skill_level: 5,
    },
];

static ROWS_1017_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10691",
        table_id: "1017010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10692",
        table_id: "1017010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10693",
        table_id: "1017010503",
        skill_level: 3,
    },
];

static ROWS_1018_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10702",
        table_id: "1018010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10703",
        table_id: "1018010102",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10704",
        table_id: "1018010103",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10705",
        table_id: "1018010104",
        skill_level: 1,
    },
];

static ROWS_1018_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10718",
        table_id: "1018010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10720",
        table_id: "1018010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10722",
        table_id: "1018010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10724",
        table_id: "1018010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10726",
        table_id: "1018010305",
        skill_level: 5,
    },
];

static ROWS_1018_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10708",
        table_id: "1018010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10710",
        table_id: "1018010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10712",
        table_id: "1018010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10714",
        table_id: "1018010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10716",
        table_id: "1018010205",
        skill_level: 5,
    },
];

static ROWS_1018_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10728",
        table_id: "1018010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10729",
        table_id: "1018010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10730",
        table_id: "1018010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10731",
        table_id: "1018010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10732",
        table_id: "1018010405",
        skill_level: 5,
    },
];

static ROWS_1018_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10733",
        table_id: "1018010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10734",
        table_id: "1018010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10735",
        table_id: "1018010503",
        skill_level: 3,
    },
];

static ROWS_1019_BASEATTACK: &[SkillTableRow] = &[SkillTableRow {
    row_name: "10740",
    table_id: "1019010101",
    skill_level: 1,
}];

static ROWS_1019_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10746",
        table_id: "1019010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10747",
        table_id: "1019010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10748",
        table_id: "1019010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10749",
        table_id: "1019010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10750",
        table_id: "1019010305",
        skill_level: 5,
    },
];

static ROWS_1019_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10741",
        table_id: "1019010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10742",
        table_id: "1019010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10743",
        table_id: "1019010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10744",
        table_id: "1019010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10745",
        table_id: "1019010205",
        skill_level: 5,
    },
];

static ROWS_1019_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10751",
        table_id: "1019010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10752",
        table_id: "1019010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10753",
        table_id: "1019010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10754",
        table_id: "1019010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10755",
        table_id: "1019010405",
        skill_level: 5,
    },
];

static ROWS_1019_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10756",
        table_id: "1019010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10757",
        table_id: "1019010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10758",
        table_id: "1019010503",
        skill_level: 3,
    },
];

static ROWS_1020_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10766",
        table_id: "1020010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10767",
        table_id: "1020010102",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10768",
        table_id: "1020010103",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10769",
        table_id: "1020010104",
        skill_level: 1,
    },
];

static ROWS_1020_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10775",
        table_id: "1020010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10776",
        table_id: "1020010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10777",
        table_id: "1020010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10778",
        table_id: "1020010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10779",
        table_id: "1020010305",
        skill_level: 5,
    },
];

static ROWS_1020_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10770",
        table_id: "1020010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10771",
        table_id: "1020010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10772",
        table_id: "1020010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10773",
        table_id: "1020010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10774",
        table_id: "1020010205",
        skill_level: 5,
    },
];

static ROWS_1020_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10780",
        table_id: "1020010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10781",
        table_id: "1020010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10782",
        table_id: "1020010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10783",
        table_id: "1020010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10784",
        table_id: "1020010405",
        skill_level: 5,
    },
];

static ROWS_1020_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10785",
        table_id: "1020010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10786",
        table_id: "1020010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10787",
        table_id: "1020010503",
        skill_level: 3,
    },
];

static ROWS_1021_BASEATTACK: &[SkillTableRow] = &[SkillTableRow {
    row_name: "10796",
    table_id: "1021010101",
    skill_level: 1,
}];

static ROWS_1021_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10803",
        table_id: "1021010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10804",
        table_id: "1021010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10805",
        table_id: "1021010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10806",
        table_id: "1021010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10807",
        table_id: "1021010305",
        skill_level: 5,
    },
];

static ROWS_1021_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10798",
        table_id: "1021010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10799",
        table_id: "1021010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10800",
        table_id: "1021010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10801",
        table_id: "1021010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10802",
        table_id: "1021010205",
        skill_level: 5,
    },
];

static ROWS_1021_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10808",
        table_id: "1021010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10809",
        table_id: "1021010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10810",
        table_id: "1021010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10811",
        table_id: "1021010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10812",
        table_id: "1021010405",
        skill_level: 5,
    },
];

static ROWS_1021_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10818",
        table_id: "1021010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10819",
        table_id: "1021010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10820",
        table_id: "1021010503",
        skill_level: 3,
    },
];

static ROWS_1022_BASEATTACK: &[SkillTableRow] = &[SkillTableRow {
    row_name: "10826",
    table_id: "1022010101",
    skill_level: 1,
}];

static ROWS_1022_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10832",
        table_id: "1022010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10833",
        table_id: "1022010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10834",
        table_id: "1022010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10835",
        table_id: "1022010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10836",
        table_id: "1022010305",
        skill_level: 5,
    },
];

static ROWS_1022_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10827",
        table_id: "1022010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10828",
        table_id: "1022010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10829",
        table_id: "1022010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10830",
        table_id: "1022010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10831",
        table_id: "1022010205",
        skill_level: 5,
    },
];

static ROWS_1022_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10837",
        table_id: "1022010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10839",
        table_id: "1022010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10841",
        table_id: "1022010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10843",
        table_id: "1022010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10845",
        table_id: "1022010405",
        skill_level: 5,
    },
];

static ROWS_1022_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10847",
        table_id: "1022010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10859",
        table_id: "1022010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10871",
        table_id: "1022010503",
        skill_level: 3,
    },
];

static ROWS_1023_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10891",
        table_id: "1023010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10892",
        table_id: "1023010102",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10893",
        table_id: "1023010103",
        skill_level: 1,
    },
];

static ROWS_1023_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10902",
        table_id: "1023010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10903",
        table_id: "1023010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10904",
        table_id: "1023010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10905",
        table_id: "1023010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10906",
        table_id: "1023010305",
        skill_level: 5,
    },
];

static ROWS_1023_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10897",
        table_id: "1023010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10898",
        table_id: "1023010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10899",
        table_id: "1023010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10900",
        table_id: "1023010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10901",
        table_id: "1023010205",
        skill_level: 5,
    },
];

static ROWS_1023_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10907",
        table_id: "1023010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10908",
        table_id: "1023010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10909",
        table_id: "1023010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10910",
        table_id: "1023010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10911",
        table_id: "1023010405",
        skill_level: 5,
    },
];

static ROWS_1023_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10912",
        table_id: "1023010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10913",
        table_id: "1023010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10914",
        table_id: "1023010503",
        skill_level: 3,
    },
];

static ROWS_1024_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10922",
        table_id: "1024010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10923",
        table_id: "1024010102",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10924",
        table_id: "1024010103",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10925",
        table_id: "1024010104",
        skill_level: 1,
    },
];

static ROWS_1024_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10931",
        table_id: "1024010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10932",
        table_id: "1024010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10933",
        table_id: "1024010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10934",
        table_id: "1024010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10935",
        table_id: "1024010305",
        skill_level: 5,
    },
];

static ROWS_1024_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10926",
        table_id: "1024010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10927",
        table_id: "1024010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10928",
        table_id: "1024010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10929",
        table_id: "1024010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10930",
        table_id: "1024010205",
        skill_level: 5,
    },
];

static ROWS_1024_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10936",
        table_id: "1024010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10937",
        table_id: "1024010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10938",
        table_id: "1024010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10939",
        table_id: "1024010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10940",
        table_id: "1024010405",
        skill_level: 5,
    },
];

static ROWS_1024_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10946",
        table_id: "1024010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10947",
        table_id: "1024010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10948",
        table_id: "1024010503",
        skill_level: 3,
    },
];

static ROWS_1025_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10954",
        table_id: "1025010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10955",
        table_id: "1025010102",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10956",
        table_id: "1025010103",
        skill_level: 1,
    },
];

static ROWS_1025_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10972",
        table_id: "1025010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10973",
        table_id: "1025020301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10974",
        table_id: "1025030301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10975",
        table_id: "1025010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10976",
        table_id: "1025020302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10977",
        table_id: "1025030302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10978",
        table_id: "1025010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10979",
        table_id: "1025020303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10980",
        table_id: "1025030303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10981",
        table_id: "1025010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10982",
        table_id: "1025020304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10983",
        table_id: "1025030304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10984",
        table_id: "1025010305",
        skill_level: 5,
    },
    SkillTableRow {
        row_name: "10985",
        table_id: "1025020305",
        skill_level: 5,
    },
    SkillTableRow {
        row_name: "10986",
        table_id: "1025030305",
        skill_level: 5,
    },
];

static ROWS_1025_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10957",
        table_id: "1025010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10958",
        table_id: "1025020201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10959",
        table_id: "1025030201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10960",
        table_id: "1025010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10961",
        table_id: "1025020202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10962",
        table_id: "1025030202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10963",
        table_id: "1025010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10964",
        table_id: "1025020203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10965",
        table_id: "1025030203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10966",
        table_id: "1025010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10967",
        table_id: "1025020204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10968",
        table_id: "1025030204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10969",
        table_id: "1025010205",
        skill_level: 5,
    },
    SkillTableRow {
        row_name: "10970",
        table_id: "1025020205",
        skill_level: 5,
    },
    SkillTableRow {
        row_name: "10971",
        table_id: "1025030205",
        skill_level: 5,
    },
];

static ROWS_1025_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10987",
        table_id: "1025010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10988",
        table_id: "1025010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10989",
        table_id: "1025010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "10990",
        table_id: "1025010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "10991",
        table_id: "1025010405",
        skill_level: 5,
    },
];

static ROWS_1025_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "10992",
        table_id: "1025010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "10993",
        table_id: "1025010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "10994",
        table_id: "1025010503",
        skill_level: 3,
    },
];

static ROWS_1026_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11002",
        table_id: "1026010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11003",
        table_id: "1026010102",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11004",
        table_id: "1026010103",
        skill_level: 1,
    },
];

static ROWS_1026_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11015",
        table_id: "1026010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11016",
        table_id: "1026010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11017",
        table_id: "1026010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11018",
        table_id: "1026010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11019",
        table_id: "1026010305",
        skill_level: 5,
    },
];

static ROWS_1026_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11005",
        table_id: "1026010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11007",
        table_id: "1026010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11009",
        table_id: "1026010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11011",
        table_id: "1026010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11013",
        table_id: "1026010205",
        skill_level: 5,
    },
];

static ROWS_1026_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11020",
        table_id: "1026010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11021",
        table_id: "1026010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11022",
        table_id: "1026010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11023",
        table_id: "1026010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11024",
        table_id: "1026010405",
        skill_level: 5,
    },
];

static ROWS_1026_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11025",
        table_id: "1026010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11026",
        table_id: "1026010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11027",
        table_id: "1026010503",
        skill_level: 3,
    },
];

static ROWS_1027_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11035",
        table_id: "1027010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11036",
        table_id: "1027010102",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11037",
        table_id: "1027010103",
        skill_level: 1,
    },
];

static ROWS_1027_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11043",
        table_id: "1027010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11045",
        table_id: "1027010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11047",
        table_id: "1027010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11049",
        table_id: "1027010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11051",
        table_id: "1027010305",
        skill_level: 5,
    },
];

static ROWS_1027_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11038",
        table_id: "1027010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11039",
        table_id: "1027010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11040",
        table_id: "1027010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11041",
        table_id: "1027010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11042",
        table_id: "1027010205",
        skill_level: 5,
    },
];

static ROWS_1027_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11053",
        table_id: "1027010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11054",
        table_id: "1027010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11055",
        table_id: "1027010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11056",
        table_id: "1027010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11057",
        table_id: "1027010405",
        skill_level: 5,
    },
];

static ROWS_1027_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11058",
        table_id: "1027010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11059",
        table_id: "1027010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11060",
        table_id: "1027010503",
        skill_level: 3,
    },
];

static ROWS_1028_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11069",
        table_id: "1028010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11070",
        table_id: "1028010102",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11071",
        table_id: "1028010103",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11072",
        table_id: "1028010104",
        skill_level: 1,
    },
];

static ROWS_1028_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11087",
        table_id: "1028010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11088",
        table_id: "1028010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11089",
        table_id: "1028010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11090",
        table_id: "1028010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11091",
        table_id: "1028010305",
        skill_level: 5,
    },
];

static ROWS_1028_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11077",
        table_id: "1028010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11078",
        table_id: "1028010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11079",
        table_id: "1028010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11080",
        table_id: "1028010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11081",
        table_id: "1028010205",
        skill_level: 5,
    },
];

static ROWS_1028_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11097",
        table_id: "1028010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11099",
        table_id: "1028010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11101",
        table_id: "1028010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11103",
        table_id: "1028010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11105",
        table_id: "1028010405",
        skill_level: 5,
    },
];

static ROWS_1028_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11117",
        table_id: "1028010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11118",
        table_id: "1028010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11119",
        table_id: "1028010503",
        skill_level: 3,
    },
];

static ROWS_1029_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11128",
        table_id: "1029010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11129",
        table_id: "1029010102",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11130",
        table_id: "1029010103",
        skill_level: 3,
    },
];

static ROWS_1029_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11136",
        table_id: "1029010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11137",
        table_id: "1029010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11138",
        table_id: "1029010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11139",
        table_id: "1029010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11140",
        table_id: "1029010305",
        skill_level: 5,
    },
];

static ROWS_1029_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11131",
        table_id: "1029010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11132",
        table_id: "1029010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11133",
        table_id: "1029010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11134",
        table_id: "1029010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11135",
        table_id: "1029010205",
        skill_level: 5,
    },
];

static ROWS_1029_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11141",
        table_id: "1029010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11143",
        table_id: "1029010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11145",
        table_id: "1029010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11147",
        table_id: "1029010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11149",
        table_id: "1029010405",
        skill_level: 5,
    },
];

static ROWS_1029_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11151",
        table_id: "1029010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11153",
        table_id: "1029010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11155",
        table_id: "1029010503",
        skill_level: 3,
    },
];

static ROWS_1030_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11164",
        table_id: "1030010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11165",
        table_id: "1030010102",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11166",
        table_id: "1030010103",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11167",
        table_id: "1030010104",
        skill_level: 1,
    },
];

static ROWS_1030_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11173",
        table_id: "1030010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11174",
        table_id: "1030010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11175",
        table_id: "1030010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11176",
        table_id: "1030010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11177",
        table_id: "1030010305",
        skill_level: 5,
    },
];

static ROWS_1030_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11168",
        table_id: "1030010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11169",
        table_id: "1030010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11170",
        table_id: "1030010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11171",
        table_id: "1030010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11172",
        table_id: "1030010205",
        skill_level: 5,
    },
];

static ROWS_1030_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11178",
        table_id: "1030010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11179",
        table_id: "1030010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11180",
        table_id: "1030010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11181",
        table_id: "1030010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11182",
        table_id: "1030010405",
        skill_level: 5,
    },
];

static ROWS_1030_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11183",
        table_id: "1030010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11184",
        table_id: "1030010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11185",
        table_id: "1030010503",
        skill_level: 3,
    },
];

static ROWS_1031_BASEATTACK: &[SkillTableRow] = &[SkillTableRow {
    row_name: "11193",
    table_id: "1031010101",
    skill_level: 1,
}];

static ROWS_1031_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11239",
        table_id: "1031010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11240",
        table_id: "1031010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11241",
        table_id: "1031010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11242",
        table_id: "1031010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11243",
        table_id: "1031010305",
        skill_level: 5,
    },
];

static ROWS_1031_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11194",
        table_id: "1031010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11203",
        table_id: "1031010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11212",
        table_id: "1031010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11221",
        table_id: "1031010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11230",
        table_id: "1031010205",
        skill_level: 5,
    },
];

static ROWS_1031_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11244",
        table_id: "1031010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11246",
        table_id: "1031010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11248",
        table_id: "1031010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11250",
        table_id: "1031010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11252",
        table_id: "1031010405",
        skill_level: 5,
    },
];

static ROWS_1031_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11254",
        table_id: "1031010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11256",
        table_id: "1031010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11258",
        table_id: "1031010503",
        skill_level: 3,
    },
];

static ROWS_1032_BASEATTACK: &[SkillTableRow] = &[SkillTableRow {
    row_name: "11268",
    table_id: "1032010101",
    skill_level: 1,
}];

static ROWS_1032_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11275",
        table_id: "1032010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11276",
        table_id: "1032010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11277",
        table_id: "1032010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11278",
        table_id: "1032010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11279",
        table_id: "1032010305",
        skill_level: 5,
    },
];

static ROWS_1032_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11270",
        table_id: "1032010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11271",
        table_id: "1032010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11272",
        table_id: "1032010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11273",
        table_id: "1032010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11274",
        table_id: "1032010205",
        skill_level: 5,
    },
];

static ROWS_1032_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11280",
        table_id: "1032010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11281",
        table_id: "1032010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11282",
        table_id: "1032010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11283",
        table_id: "1032010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11284",
        table_id: "1032010405",
        skill_level: 5,
    },
];

static ROWS_1032_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11285",
        table_id: "1032010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11287",
        table_id: "1032010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11289",
        table_id: "1032010503",
        skill_level: 3,
    },
];

static ROWS_1033_BASEATTACK: &[SkillTableRow] = &[SkillTableRow {
    row_name: "11298",
    table_id: "1033010101",
    skill_level: 1,
}];

static ROWS_1033_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11304",
        table_id: "1033010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11305",
        table_id: "1033010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11306",
        table_id: "1033010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11307",
        table_id: "1033010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11308",
        table_id: "1033010305",
        skill_level: 5,
    },
];

static ROWS_1033_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11299",
        table_id: "1033010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11300",
        table_id: "1033010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11301",
        table_id: "1033010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11302",
        table_id: "1033010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11303",
        table_id: "1033010205",
        skill_level: 5,
    },
];

static ROWS_1033_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11309",
        table_id: "1033010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11310",
        table_id: "1033010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11311",
        table_id: "1033010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11312",
        table_id: "1033010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11313",
        table_id: "1033010405",
        skill_level: 5,
    },
];

static ROWS_1033_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11314",
        table_id: "1033010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11315",
        table_id: "1033010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11316",
        table_id: "1033010503",
        skill_level: 3,
    },
];

static ROWS_1034_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11325",
        table_id: "1034010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11326",
        table_id: "1034010102",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11327",
        table_id: "1034010103",
        skill_level: 1,
    },
];

static ROWS_1034_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11341",
        table_id: "1034010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11342",
        table_id: "1034010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11343",
        table_id: "1034010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11344",
        table_id: "1034010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11345",
        table_id: "1034010305",
        skill_level: 5,
    },
];

static ROWS_1034_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11331",
        table_id: "1034010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11333",
        table_id: "1034010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11335",
        table_id: "1034010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11337",
        table_id: "1034010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11339",
        table_id: "1034010205",
        skill_level: 5,
    },
];

static ROWS_1034_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11346",
        table_id: "1034010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11347",
        table_id: "1034010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11348",
        table_id: "1034010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11349",
        table_id: "1034010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11350",
        table_id: "1034010405",
        skill_level: 5,
    },
];

static ROWS_1034_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11351",
        table_id: "1034010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11352",
        table_id: "1034010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11353",
        table_id: "1034010503",
        skill_level: 3,
    },
];

static ROWS_1035_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11358",
        table_id: "1035010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11359",
        table_id: "1035010102",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11360",
        table_id: "1035010103",
        skill_level: 1,
    },
];

static ROWS_1035_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11366",
        table_id: "1035010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11367",
        table_id: "1035010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11368",
        table_id: "1035010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11369",
        table_id: "1035010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11370",
        table_id: "1035010305",
        skill_level: 5,
    },
];

static ROWS_1035_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11361",
        table_id: "1035010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11362",
        table_id: "1035010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11363",
        table_id: "1035010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11364",
        table_id: "1035010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11365",
        table_id: "1035010205",
        skill_level: 5,
    },
];

static ROWS_1035_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11371",
        table_id: "1035010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11372",
        table_id: "1035010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11373",
        table_id: "1035010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11374",
        table_id: "1035010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11375",
        table_id: "1035010405",
        skill_level: 5,
    },
];

static ROWS_1035_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11376",
        table_id: "1035010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11377",
        table_id: "1035010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11378",
        table_id: "1035010503",
        skill_level: 3,
    },
];

static ROWS_1036_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11386",
        table_id: "1036010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11387",
        table_id: "1036010102",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11388",
        table_id: "1036010103",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11389",
        table_id: "1036010104",
        skill_level: 4,
    },
];

static ROWS_1036_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11440",
        table_id: "1036010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11441",
        table_id: "1036010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11442",
        table_id: "1036010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11443",
        table_id: "1036010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11444",
        table_id: "1036010305",
        skill_level: 5,
    },
];

static ROWS_1036_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11390",
        table_id: "1036010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11391",
        table_id: "1036010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11392",
        table_id: "1036010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11393",
        table_id: "1036010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11394",
        table_id: "1036010205",
        skill_level: 5,
    },
];

static ROWS_1036_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11480",
        table_id: "1036010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11481",
        table_id: "1036010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11482",
        table_id: "1036010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11483",
        table_id: "1036010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11484",
        table_id: "1036010405",
        skill_level: 5,
    },
];

static ROWS_1036_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11490",
        table_id: "1036010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11491",
        table_id: "1036010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11492",
        table_id: "1036010503",
        skill_level: 3,
    },
];

static ROWS_1037_BASEATTACK: &[SkillTableRow] = &[SkillTableRow {
    row_name: "11501",
    table_id: "1037010101",
    skill_level: 1,
}];

static ROWS_1037_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11507",
        table_id: "1037010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11508",
        table_id: "1037010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11509",
        table_id: "1037010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11510",
        table_id: "1037010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11511",
        table_id: "1037010305",
        skill_level: 5,
    },
];

static ROWS_1037_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11502",
        table_id: "1037010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11503",
        table_id: "1037010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11504",
        table_id: "1037010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11505",
        table_id: "1037010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11506",
        table_id: "1037010205",
        skill_level: 5,
    },
];

static ROWS_1037_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11512",
        table_id: "1037010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11513",
        table_id: "1037010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11514",
        table_id: "1037010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11515",
        table_id: "1037010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11516",
        table_id: "1037010405",
        skill_level: 5,
    },
];

static ROWS_1037_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11517",
        table_id: "1037010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11518",
        table_id: "1037010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11519",
        table_id: "1037010503",
        skill_level: 3,
    },
];

static ROWS_1038_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11525",
        table_id: "1038010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11526",
        table_id: "1038010102",
        skill_level: 1,
    },
];

static ROWS_1038_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11539",
        table_id: "1038010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11550",
        table_id: "1038010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11561",
        table_id: "1038010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11572",
        table_id: "1038010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11583",
        table_id: "1038010305",
        skill_level: 5,
    },
];

static ROWS_1038_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11529",
        table_id: "1038010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11531",
        table_id: "1038010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11533",
        table_id: "1038010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11535",
        table_id: "1038010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11537",
        table_id: "1038010205",
        skill_level: 5,
    },
];

static ROWS_1038_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11594",
        table_id: "1038010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11595",
        table_id: "1038010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11596",
        table_id: "1038010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11597",
        table_id: "1038010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11598",
        table_id: "1038010405",
        skill_level: 5,
    },
];

static ROWS_1038_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11599",
        table_id: "1038010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11600",
        table_id: "1038010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11601",
        table_id: "1038010503",
        skill_level: 3,
    },
];

static ROWS_1040_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11609",
        table_id: "1040010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11610",
        table_id: "1040010102",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11611",
        table_id: "1040010103",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11612",
        table_id: "1040010104",
        skill_level: 4,
    },
];

static ROWS_1040_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11628",
        table_id: "1040010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11631",
        table_id: "1040010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11634",
        table_id: "1040010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11637",
        table_id: "1040010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11640",
        table_id: "1040010305",
        skill_level: 5,
    },
];

static ROWS_1040_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11613",
        table_id: "1040010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11616",
        table_id: "1040010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11619",
        table_id: "1040010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11622",
        table_id: "1040010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11625",
        table_id: "1040010205",
        skill_level: 5,
    },
];

static ROWS_1040_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11643",
        table_id: "1040010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11646",
        table_id: "1040010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11649",
        table_id: "1040010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11652",
        table_id: "1040010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11655",
        table_id: "1040010405",
        skill_level: 5,
    },
];

static ROWS_1040_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11658",
        table_id: "1040010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11661",
        table_id: "1040010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11664",
        table_id: "1040010503",
        skill_level: 3,
    },
];

static ROWS_1041_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11674",
        table_id: "1041010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11675",
        table_id: "1041010102",
        skill_level: 1,
    },
];

static ROWS_1041_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11688",
        table_id: "1041010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11689",
        table_id: "1041010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11690",
        table_id: "1041010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11691",
        table_id: "1041010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11692",
        table_id: "1041010305",
        skill_level: 5,
    },
];

static ROWS_1041_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11678",
        table_id: "1041010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11680",
        table_id: "1041010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11682",
        table_id: "1041010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11684",
        table_id: "1041010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11686",
        table_id: "1041010205",
        skill_level: 5,
    },
];

static ROWS_1041_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11693",
        table_id: "1041010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11694",
        table_id: "1041010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11695",
        table_id: "1041010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11696",
        table_id: "1041010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11697",
        table_id: "1041010405",
        skill_level: 5,
    },
];

static ROWS_1041_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11698",
        table_id: "1041010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11700",
        table_id: "1041010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11702",
        table_id: "1041010503",
        skill_level: 3,
    },
];

static ROWS_1042_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11708",
        table_id: "1042010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11709",
        table_id: "1042010102",
        skill_level: 1,
    },
];

static ROWS_1042_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11727",
        table_id: "1042010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11728",
        table_id: "1042010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11729",
        table_id: "1042010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11730",
        table_id: "1042010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11731",
        table_id: "1042010305",
        skill_level: 5,
    },
];

static ROWS_1042_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11712",
        table_id: "1042010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11715",
        table_id: "1042010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11718",
        table_id: "1042010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11721",
        table_id: "1042010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11724",
        table_id: "1042010205",
        skill_level: 5,
    },
];

static ROWS_1042_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11732",
        table_id: "1042010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11742",
        table_id: "1042010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11752",
        table_id: "1042010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11762",
        table_id: "1042010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11772",
        table_id: "1042010405",
        skill_level: 5,
    },
];

static ROWS_1042_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11782",
        table_id: "1042010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11783",
        table_id: "1042010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11784",
        table_id: "1042010503",
        skill_level: 3,
    },
];

static ROWS_1043_BASEATTACK: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11794",
        table_id: "1043010101",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11795",
        table_id: "1043010102",
        skill_level: 1,
    },
];

static ROWS_1043_Q: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11801",
        table_id: "1043010301",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11802",
        table_id: "1043010302",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11803",
        table_id: "1043010303",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11804",
        table_id: "1043010304",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11805",
        table_id: "1043010305",
        skill_level: 5,
    },
];

static ROWS_1043_RMB: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11796",
        table_id: "1043010201",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11797",
        table_id: "1043010202",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11798",
        table_id: "1043010203",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11799",
        table_id: "1043010204",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11800",
        table_id: "1043010205",
        skill_level: 5,
    },
];

static ROWS_1043_E: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11806",
        table_id: "1043010401",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11807",
        table_id: "1043010402",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11808",
        table_id: "1043010403",
        skill_level: 3,
    },
    SkillTableRow {
        row_name: "11809",
        table_id: "1043010404",
        skill_level: 4,
    },
    SkillTableRow {
        row_name: "11810",
        table_id: "1043010405",
        skill_level: 5,
    },
];

static ROWS_1043_ULTIMATE: &[SkillTableRow] = &[
    SkillTableRow {
        row_name: "11811",
        table_id: "1043010501",
        skill_level: 1,
    },
    SkillTableRow {
        row_name: "11814",
        table_id: "1043010502",
        skill_level: 2,
    },
    SkillTableRow {
        row_name: "11817",
        table_id: "1043010503",
        skill_level: 3,
    },
];

pub static HERO_SKILL_LOADOUTS: [HeroSkillLoadout; 41] = [
    HeroSkillLoadout {
        hero_id: 1001,
        skill_slot_id: "100101",
        skill_max_lv_id: "1",
        auto_skill_id: "100101",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10010101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1001_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10010103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1001_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10010102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1001_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10010104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1001_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10010105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1001_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1002,
        skill_slot_id: "100201",
        skill_max_lv_id: "1",
        auto_skill_id: "100201",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10020101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1002_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10020103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1002_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10020102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1002_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10020104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1002_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10020105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1002_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1003,
        skill_slot_id: "100301",
        skill_max_lv_id: "1",
        auto_skill_id: "100301",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10030101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1003_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10030103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1003_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10030102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1003_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10030104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1003_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10030105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1003_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1004,
        skill_slot_id: "100401",
        skill_max_lv_id: "1",
        auto_skill_id: "100401",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10040101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1004_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10040103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1004_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10040102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1004_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10040104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1004_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10040105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1004_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1005,
        skill_slot_id: "100501",
        skill_max_lv_id: "1",
        auto_skill_id: "100501",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10050101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1005_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10050103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1005_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10050102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1005_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10050104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1005_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10050105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1005_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1006,
        skill_slot_id: "100601",
        skill_max_lv_id: "1",
        auto_skill_id: "100601",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10060101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1006_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10060103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1006_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10060102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1006_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10060104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1006_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10060105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1006_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1007,
        skill_slot_id: "100701",
        skill_max_lv_id: "1",
        auto_skill_id: "100701",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10070101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1007_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10070103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1007_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10070102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1007_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10070104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1007_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10070105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1007_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1009,
        skill_slot_id: "100901",
        skill_max_lv_id: "1",
        auto_skill_id: "100901",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10090101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1009_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10090103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1009_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10090102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1009_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10090104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1009_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10090105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1009_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1010,
        skill_slot_id: "101001",
        skill_max_lv_id: "1",
        auto_skill_id: "101001",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10100101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1010_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10100103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1010_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10100102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1010_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10100104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1010_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10100105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1010_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1011,
        skill_slot_id: "101101",
        skill_max_lv_id: "1",
        auto_skill_id: "101101",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10110101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1011_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10110103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1011_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10110102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1011_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10110104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1011_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10110105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1011_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1012,
        skill_slot_id: "101201",
        skill_max_lv_id: "1",
        auto_skill_id: "101201",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10120101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1012_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10120103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1012_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10120102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1012_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10120104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1012_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10120105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1012_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1013,
        skill_slot_id: "101301",
        skill_max_lv_id: "1",
        auto_skill_id: "101301",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10130101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1013_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10130103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1013_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10130102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1013_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10130104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1013_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10130105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1013_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1014,
        skill_slot_id: "101401",
        skill_max_lv_id: "1",
        auto_skill_id: "101401",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10140101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1014_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10140103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1014_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10140102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1014_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10140104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1014_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10140105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1014_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1015,
        skill_slot_id: "101501",
        skill_max_lv_id: "2",
        auto_skill_id: "101501",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10150101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1015_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10150103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1015_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10150102",
                level_rule: &LEVEL_RULE_3,
                table_rows: ROWS_1015_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10150104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1015_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10150105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1015_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1016,
        skill_slot_id: "101601",
        skill_max_lv_id: "1",
        auto_skill_id: "101601",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10160101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1016_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10160103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1016_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10160102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1016_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10160104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1016_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10160105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1016_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1017,
        skill_slot_id: "101701",
        skill_max_lv_id: "1",
        auto_skill_id: "101701",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10170101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1017_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10170103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1017_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10170102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1017_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10170104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1017_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10170105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1017_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1018,
        skill_slot_id: "101801",
        skill_max_lv_id: "1",
        auto_skill_id: "101801",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10180101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1018_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10180103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1018_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10180102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1018_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10180104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1018_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10180105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1018_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1019,
        skill_slot_id: "101901",
        skill_max_lv_id: "1",
        auto_skill_id: "101901",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10190101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1019_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10190103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1019_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10190102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1019_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10190104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1019_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10190105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1019_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1020,
        skill_slot_id: "102001",
        skill_max_lv_id: "1",
        auto_skill_id: "102001",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10200101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1020_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10200103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1020_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10200102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1020_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10200104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1020_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10200105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1020_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1021,
        skill_slot_id: "102101",
        skill_max_lv_id: "1",
        auto_skill_id: "102101",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10210101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1021_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10210103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1021_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10210102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1021_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10210104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1021_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10210105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1021_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1022,
        skill_slot_id: "102201",
        skill_max_lv_id: "1",
        auto_skill_id: "102201",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10220101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1022_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10220103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1022_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10220102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1022_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10220104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1022_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10220105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1022_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1023,
        skill_slot_id: "102301",
        skill_max_lv_id: "1",
        auto_skill_id: "102301",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10230101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1023_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10230103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1023_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10230102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1023_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10230104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1023_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10230105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1023_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1024,
        skill_slot_id: "102401",
        skill_max_lv_id: "1",
        auto_skill_id: "102401",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10240101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1024_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10240103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1024_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10240102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1024_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10240104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1024_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10240105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1024_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1025,
        skill_slot_id: "102501",
        skill_max_lv_id: "1",
        auto_skill_id: "102501",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10250101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1025_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10250103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1025_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10250102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1025_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10250104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1025_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10250105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1025_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1026,
        skill_slot_id: "102601",
        skill_max_lv_id: "1",
        auto_skill_id: "102601",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10260101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1026_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10260103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1026_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10260102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1026_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10260104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1026_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10260105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1026_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1027,
        skill_slot_id: "102701",
        skill_max_lv_id: "1",
        auto_skill_id: "102701",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10270101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1027_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10270103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1027_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10270102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1027_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10270104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1027_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10270105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1027_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1028,
        skill_slot_id: "102801",
        skill_max_lv_id: "1",
        auto_skill_id: "102801",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10280101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1028_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10280103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1028_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10280102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1028_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10280104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1028_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10280105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1028_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1029,
        skill_slot_id: "102901",
        skill_max_lv_id: "1",
        auto_skill_id: "102901",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10290101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1029_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10290103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1029_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10290102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1029_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10290104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1029_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10290105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1029_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1030,
        skill_slot_id: "103001",
        skill_max_lv_id: "1",
        auto_skill_id: "103001",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10300101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1030_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10300103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1030_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10300102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1030_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10300104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1030_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10300105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1030_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1031,
        skill_slot_id: "103101",
        skill_max_lv_id: "1",
        auto_skill_id: "103101",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10310101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1031_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10310103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1031_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10310102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1031_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10310104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1031_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10310105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1031_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1032,
        skill_slot_id: "103201",
        skill_max_lv_id: "1",
        auto_skill_id: "103201",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10320101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1032_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10320103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1032_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10320102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1032_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10320104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1032_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10320105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1032_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1033,
        skill_slot_id: "103301",
        skill_max_lv_id: "1",
        auto_skill_id: "103301",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10330101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1033_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10330103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1033_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10330102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1033_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10330104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1033_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10330105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1033_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1034,
        skill_slot_id: "103401",
        skill_max_lv_id: "1",
        auto_skill_id: "103401",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10340101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1034_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10340103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1034_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10340102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1034_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10340104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1034_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10340105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1034_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1035,
        skill_slot_id: "103501",
        skill_max_lv_id: "1",
        auto_skill_id: "103501",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10350101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1035_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10350103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1035_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10350102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1035_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10350104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1035_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10350105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1035_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1036,
        skill_slot_id: "103601",
        skill_max_lv_id: "1",
        auto_skill_id: "103601",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10360101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1036_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10360103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1036_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10360102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1036_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10360104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1036_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10360105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1036_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1037,
        skill_slot_id: "103701",
        skill_max_lv_id: "1",
        auto_skill_id: "103701",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10370101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1037_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10370103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1037_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10370102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1037_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10370104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1037_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10370105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1037_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1038,
        skill_slot_id: "103801",
        skill_max_lv_id: "1",
        auto_skill_id: "103801",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10380101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1038_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10380103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1038_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10380102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1038_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10380104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1038_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10380105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1038_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1040,
        skill_slot_id: "104001",
        skill_max_lv_id: "1",
        auto_skill_id: "104001",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10400101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1040_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10400103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1040_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10400102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1040_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10400104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1040_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10400105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1040_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1041,
        skill_slot_id: "104101",
        skill_max_lv_id: "1",
        auto_skill_id: "100401",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10410101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1041_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10410103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1041_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10410102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1041_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10410104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1041_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10410105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1041_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1042,
        skill_slot_id: "104201",
        skill_max_lv_id: "1",
        auto_skill_id: "104201",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10420101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1042_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10420103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1042_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10420102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1042_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10420104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1042_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10420105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1042_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
    HeroSkillLoadout {
        hero_id: 1043,
        skill_slot_id: "104301",
        skill_max_lv_id: "1",
        auto_skill_id: "104301",
        skills: [
            HeroSkill {
                slot: SkillSlot::BaseAttack,
                group_id: "10430101",
                level_rule: &LEVEL_RULE_0,
                table_rows: ROWS_1043_BASEATTACK,
            },
            HeroSkill {
                slot: SkillSlot::Q,
                group_id: "10430103",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1043_Q,
            },
            HeroSkill {
                slot: SkillSlot::Rmb,
                group_id: "10430102",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1043_RMB,
            },
            HeroSkill {
                slot: SkillSlot::E,
                group_id: "10430104",
                level_rule: &LEVEL_RULE_1,
                table_rows: ROWS_1043_E,
            },
            HeroSkill {
                slot: SkillSlot::Ultimate,
                group_id: "10430105",
                level_rule: &LEVEL_RULE_2,
                table_rows: ROWS_1043_ULTIMATE,
            },
        ],
        auto_plan: [
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::Rmb,
            SkillSlot::Rmb,
            SkillSlot::Ultimate,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Rmb,
            SkillSlot::Q,
            SkillSlot::Ultimate,
            SkillSlot::Q,
            SkillSlot::Q,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::Ultimate,
            SkillSlot::E,
            SkillSlot::E,
            SkillSlot::None,
            SkillSlot::None,
        ],
    },
];

pub fn hero_skill_loadout(hero_id: u32) -> Option<&'static HeroSkillLoadout> {
    HERO_SKILL_LOADOUTS
        .iter()
        .find(|loadout| loadout.hero_id == hero_id)
}
