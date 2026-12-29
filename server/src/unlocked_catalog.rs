use std::fmt::{self, Display, Formatter};

pub const TRANSPORT_EXPIRY_UNIX_SECONDS: i64 = 253_402_300_799;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Hero {
    pub id: i32,
    pub row_name: &'static str,
    pub class_name: &'static str,
    pub base_skin_id: i32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Skin {
    pub id: i32,
    pub hero_id: i32,
    pub source_row: u16,
    pub name_key: &'static str,
    pub pawn_class: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EmotionGainedType {
    Default,
    Purchase,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EmotionType {
    Emote,
    EmoteAnimation,
    Emotion,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ItemGrade {
    Common,
    Epic,
    Rare,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Emotion {
    pub id: i32,
    pub hero_id: Option<i32>,
    pub source_row: u16,
    pub name_key: &'static str,
    pub gained_type: EmotionGainedType,
    pub emotion_type: EmotionType,
    pub grade: ItemGrade,
    pub is_base: bool,
}

pub const HEROES: [Hero; 41] = [
    Hero {
        id: 1001,
        row_name: "01Murdock",
        class_name: "Hero_Murdock",
        base_skin_id: 1001001,
    },
    Hero {
        id: 1002,
        row_name: "02Twinblast",
        class_name: "Hero_Twinblast",
        base_skin_id: 1002001,
    },
    Hero {
        id: 1003,
        row_name: "03Muriel",
        class_name: "Hero_Muriel",
        base_skin_id: 1003001,
    },
    Hero {
        id: 1004,
        row_name: "04Rampage",
        class_name: "Hero_Rampage",
        base_skin_id: 1004001,
    },
    Hero {
        id: 1005,
        row_name: "05Kallari",
        class_name: "Hero_Kallari",
        base_skin_id: 1005001,
    },
    Hero {
        id: 1006,
        row_name: "06Grux",
        class_name: "Hero_Grux",
        base_skin_id: 1006001,
    },
    Hero {
        id: 1007,
        row_name: "07Steel",
        class_name: "Hero_Steel",
        base_skin_id: 1007001,
    },
    Hero {
        id: 1009,
        row_name: "09Sparrow",
        class_name: "Hero_Sparrow",
        base_skin_id: 1009001,
    },
    Hero {
        id: 1010,
        row_name: "10Sevarog",
        class_name: "Hero_Sevarog",
        base_skin_id: 1010001,
    },
    Hero {
        id: 1011,
        row_name: "11Kwang",
        class_name: "Hero_Kwang",
        base_skin_id: 1011001,
    },
    Hero {
        id: 1012,
        row_name: "12Gideon",
        class_name: "Hero_Gideon",
        base_skin_id: 1012001,
    },
    Hero {
        id: 1013,
        row_name: "13TheFey",
        class_name: "Hero_TheFey",
        base_skin_id: 1013001,
    },
    Hero {
        id: 1014,
        row_name: "14Shinbi",
        class_name: "Hero_Shinbi",
        base_skin_id: 1014001,
    },
    Hero {
        id: 1015,
        row_name: "15Revenant",
        class_name: "Hero_Revenant",
        base_skin_id: 1015001,
    },
    Hero {
        id: 1016,
        row_name: "16Aurora",
        class_name: "Hero_Aurora",
        base_skin_id: 1016001,
    },
    Hero {
        id: 1017,
        row_name: "17Phase",
        class_name: "Hero_Phase",
        base_skin_id: 1017001,
    },
    Hero {
        id: 1018,
        row_name: "18Adel",
        class_name: "Hero_Adele",
        base_skin_id: 1018001,
    },
    Hero {
        id: 1019,
        row_name: "19Belica",
        class_name: "Hero_Belica",
        base_skin_id: 1019001,
    },
    Hero {
        id: 1020,
        row_name: "20FengMao",
        class_name: "Hero_FengMao",
        base_skin_id: 1020001,
    },
    Hero {
        id: 1021,
        row_name: "21GrimEXE",
        class_name: "Hero_Grim",
        base_skin_id: 1021001,
    },
    Hero {
        id: 1022,
        row_name: "22Howitzer",
        class_name: "Hero_Howitzer",
        base_skin_id: 1022001,
    },
    Hero {
        id: 1023,
        row_name: "23Khaimera",
        class_name: "Hero_Khaimera",
        base_skin_id: 1023001,
    },
    Hero {
        id: 1024,
        row_name: "24Boris",
        class_name: "Hero_Boris",
        base_skin_id: 1024001,
    },
    Hero {
        id: 1025,
        row_name: "25Narbash",
        class_name: "Hero_Narbash",
        base_skin_id: 1025001,
    },
    Hero {
        id: 1026,
        row_name: "26Gadget",
        class_name: "Hero_Gadget",
        base_skin_id: 1026001,
    },
    Hero {
        id: 1027,
        row_name: "27Countess",
        class_name: "Hero_Countess",
        base_skin_id: 1027001,
    },
    Hero {
        id: 1028,
        row_name: "28Serath",
        class_name: "Hero_Serath",
        base_skin_id: 1028001,
    },
    Hero {
        id: 1029,
        row_name: "29Greystone",
        class_name: "Hero_Greystone",
        base_skin_id: 1029001,
    },
    Hero {
        id: 1030,
        row_name: "30Zena",
        class_name: "Hero_Zena",
        base_skin_id: 1030001,
    },
    Hero {
        id: 1031,
        row_name: "Dekker",
        class_name: "Hero_Dekker",
        base_skin_id: 1031001,
    },
    Hero {
        id: 1032,
        row_name: "32Drongo",
        class_name: "Hero_Drongo",
        base_skin_id: 1032001,
    },
    Hero {
        id: 1033,
        row_name: "Wraith",
        class_name: "Hero_Wraith",
        base_skin_id: 1033001,
    },
    Hero {
        id: 1034,
        row_name: "34Riktor",
        class_name: "Hero_Riktor",
        base_skin_id: 1034001,
    },
    Hero {
        id: 1035,
        row_name: "35Morigesh",
        class_name: "Hero_Morigesh",
        base_skin_id: 1035001,
    },
    Hero {
        id: 1036,
        row_name: "36Wukong",
        class_name: "Hero_Wukong",
        base_skin_id: 1036001,
    },
    Hero {
        id: 1037,
        row_name: "37Iggy",
        class_name: "Hero_Iggy",
        base_skin_id: 1037001,
    },
    Hero {
        id: 1038,
        row_name: "38Yin",
        class_name: "Hero_Yin",
        base_skin_id: 1038001,
    },
    Hero {
        id: 1040,
        row_name: "40Crunch",
        class_name: "Hero_Crunch",
        base_skin_id: 1040001,
    },
    Hero {
        id: 1041,
        row_name: "41Terra",
        class_name: "Hero_Terra",
        base_skin_id: 1041001,
    },
    Hero {
        id: 1042,
        row_name: "42Maco",
        class_name: "Hero_Maco",
        base_skin_id: 1042001,
    },
    Hero {
        id: 1043,
        row_name: "43Marty",
        class_name: "Hero_Marty",
        base_skin_id: 1043001,
    },
];

pub const SKINS: [Skin; 227] = [
    Skin {
        id: 1001001,
        hero_id: 1001,
        source_row: 0,
        name_key: "CHAR.Skin_Murdock_0100",
        pawn_class: "Hero_Murdock",
    },
    Skin {
        id: 1001002,
        hero_id: 1001,
        source_row: 1,
        name_key: "CHAR.Skin_Murdock_0101",
        pawn_class: "Hero_Murdock_0101",
    },
    Skin {
        id: 1001003,
        hero_id: 1001,
        source_row: 2,
        name_key: "CHAR.Skin_Murdock_0102",
        pawn_class: "Hero_Murdock_0102",
    },
    Skin {
        id: 1001005,
        hero_id: 1001,
        source_row: 3,
        name_key: "CHAR.Skin_Murdock_0201",
        pawn_class: "Hero_Murdock_0201",
    },
    Skin {
        id: 1001006,
        hero_id: 1001,
        source_row: 5,
        name_key: "CHAR.Skin_Murdock_0501",
        pawn_class: "Hero_Murdock_0301",
    },
    Skin {
        id: 1001008,
        hero_id: 1001,
        source_row: 6,
        name_key: "CHAR.Skin_Murdock_0303",
        pawn_class: "Hero_Murdock_0303",
    },
    Skin {
        id: 1001011,
        hero_id: 1001,
        source_row: 7,
        name_key: "CHAR.Skin_Murdock_0202",
        pawn_class: "Hero_Murdock_0202",
    },
    Skin {
        id: 1001012,
        hero_id: 1001,
        source_row: 8,
        name_key: "CHAR.Skin_Murdock_0203",
        pawn_class: "Hero_Murdock_0203",
    },
    Skin {
        id: 1001013,
        hero_id: 1001,
        source_row: 9,
        name_key: "CHAR.Skin_Murdock_0204",
        pawn_class: "Hero_Murdock_0204",
    },
    Skin {
        id: 1001901,
        hero_id: 1001,
        source_row: 10,
        name_key: "CHAR.Skin_Murdock_0901",
        pawn_class: "Hero_Murdock_0901",
    },
    Skin {
        id: 1002001,
        hero_id: 1002,
        source_row: 11,
        name_key: "CHAR.Skin_Twinblast_0100",
        pawn_class: "Hero_Twinblast",
    },
    Skin {
        id: 1002004,
        hero_id: 1002,
        source_row: 15,
        name_key: "CHAR.Skin_Twinblast_0103",
        pawn_class: "Hero_Twinblast_0103",
    },
    Skin {
        id: 1002005,
        hero_id: 1002,
        source_row: 14,
        name_key: "CHAR.Skin_Twinblast_0201",
        pawn_class: "Hero_Twinblast_0201",
    },
    Skin {
        id: 1002006,
        hero_id: 1002,
        source_row: 16,
        name_key: "CHAR.Skin_Twinblast_0501",
        pawn_class: "Hero_Twinblast_0301",
    },
    Skin {
        id: 1002008,
        hero_id: 1002,
        source_row: 17,
        name_key: "CHAR.Skin_TwinBlast_0303",
        pawn_class: "Hero_Twinblast_0303",
    },
    Skin {
        id: 1002011,
        hero_id: 1002,
        source_row: 18,
        name_key: "CHAR.Skin_Twinblast_0202",
        pawn_class: "Hero_Twinblast_0202",
    },
    Skin {
        id: 1002012,
        hero_id: 1002,
        source_row: 19,
        name_key: "CHAR.Skin_Twinblast_0204",
        pawn_class: "Hero_Twinblast_0204",
    },
    Skin {
        id: 1002013,
        hero_id: 1002,
        source_row: 20,
        name_key: "CHAR.Skin_Twinblast_0205",
        pawn_class: "Hero_Twinblast_0205",
    },
    Skin {
        id: 1002901,
        hero_id: 1002,
        source_row: 21,
        name_key: "CHAR.Skin_Twinblast_0901",
        pawn_class: "Hero_Twinblast_0901",
    },
    Skin {
        id: 1003001,
        hero_id: 1003,
        source_row: 22,
        name_key: "CHAR.Skin_Muriel_0100",
        pawn_class: "Hero_Muriel",
    },
    Skin {
        id: 1003002,
        hero_id: 1003,
        source_row: 23,
        name_key: "CHAR.Skin_Muriel_0101",
        pawn_class: "Hero_Muriel_0101",
    },
    Skin {
        id: 1003003,
        hero_id: 1003,
        source_row: 24,
        name_key: "CHAR.Skin_Muriel_0102",
        pawn_class: "Hero_Muriel_0102",
    },
    Skin {
        id: 1003004,
        hero_id: 1003,
        source_row: 26,
        name_key: "CHAR.Skin_Muriel_0103",
        pawn_class: "Hero_Muriel_0103",
    },
    Skin {
        id: 1003005,
        hero_id: 1003,
        source_row: 25,
        name_key: "CHAR.Skin_Muriel_0201",
        pawn_class: "Hero_Muriel_0201",
    },
    Skin {
        id: 1003007,
        hero_id: 1003,
        source_row: 27,
        name_key: "CHAR.Skin_Muriel_0302",
        pawn_class: "Hero_Muriel_0302",
    },
    Skin {
        id: 1003008,
        hero_id: 1003,
        source_row: 28,
        name_key: "CHAR.Skin_Muriel_0303",
        pawn_class: "Hero_Muriel_0303",
    },
    Skin {
        id: 1003011,
        hero_id: 1003,
        source_row: 29,
        name_key: "CHAR.Skin_Muriel_0104",
        pawn_class: "Hero_Muriel_0104",
    },
    Skin {
        id: 1003901,
        hero_id: 1003,
        source_row: 31,
        name_key: "CHAR.Skin_Muriel_0901",
        pawn_class: "Hero_Muriel_0901",
    },
    Skin {
        id: 1004001,
        hero_id: 1004,
        source_row: 32,
        name_key: "CHAR.Skin_Rampage_0100",
        pawn_class: "Hero_Rampage",
    },
    Skin {
        id: 1004003,
        hero_id: 1004,
        source_row: 34,
        name_key: "CHAR.Skin_Rampage_0102",
        pawn_class: "Hero_Rampage_0102",
    },
    Skin {
        id: 1004004,
        hero_id: 1004,
        source_row: 36,
        name_key: "CHAR.Skin_Rampage_0103",
        pawn_class: "Hero_Rampage_0103",
    },
    Skin {
        id: 1004005,
        hero_id: 1004,
        source_row: 35,
        name_key: "CHAR.Skin_Rampage_0201",
        pawn_class: "Hero_Rampage_0201",
    },
    Skin {
        id: 1004006,
        hero_id: 1004,
        source_row: 37,
        name_key: "CHAR.Skin_Rampage_0301",
        pawn_class: "Hero_Rampage_0301",
    },
    Skin {
        id: 1004008,
        hero_id: 1004,
        source_row: 38,
        name_key: "CHAR.Skin_Rampage_0501",
        pawn_class: "Hero_Rampage_0303",
    },
    Skin {
        id: 1004011,
        hero_id: 1004,
        source_row: 39,
        name_key: "CHAR.Skin_Rampage_0204",
        pawn_class: "Hero_Rampage_0204",
    },
    Skin {
        id: 1004901,
        hero_id: 1004,
        source_row: 40,
        name_key: "CHAR.Skin_Rampage_0901",
        pawn_class: "Hero_Rampage_0901",
    },
    Skin {
        id: 1005001,
        hero_id: 1005,
        source_row: 41,
        name_key: "CHAR.Skin_Kallari_0100",
        pawn_class: "Hero_Kallari",
    },
    Skin {
        id: 1005005,
        hero_id: 1005,
        source_row: 44,
        name_key: "CHAR.Skin_Kallari_0201",
        pawn_class: "Hero_Kallari_0201",
    },
    Skin {
        id: 1005006,
        hero_id: 1005,
        source_row: 47,
        name_key: "CHAR.Skin_Kallari_0501",
        pawn_class: "Hero_Kallari_0301",
    },
    Skin {
        id: 1005011,
        hero_id: 1005,
        source_row: 45,
        name_key: "CHAR.Skin_Kallari_0202",
        pawn_class: "Hero_Kallari_0202",
    },
    Skin {
        id: 1005901,
        hero_id: 1005,
        source_row: 48,
        name_key: "CHAR.Skin_Kallari_0901",
        pawn_class: "Hero_Kallari_0901",
    },
    Skin {
        id: 1006001,
        hero_id: 1006,
        source_row: 49,
        name_key: "CHAR.Skin_Grux_0100",
        pawn_class: "Hero_Grux",
    },
    Skin {
        id: 1006005,
        hero_id: 1006,
        source_row: 52,
        name_key: "CHAR.Skin_Grux_0201",
        pawn_class: "Hero_Grux_0201",
    },
    Skin {
        id: 1006006,
        hero_id: 1006,
        source_row: 54,
        name_key: "CHAR.Skin_Grux_0501",
        pawn_class: "Hero_Grux_0301",
    },
    Skin {
        id: 1006011,
        hero_id: 1006,
        source_row: 55,
        name_key: "CHAR.Skin_Grux_0202",
        pawn_class: "Hero_Grux_0202",
    },
    Skin {
        id: 1006012,
        hero_id: 1006,
        source_row: 56,
        name_key: "CHAR.Skin_Grux_0203",
        pawn_class: "Hero_Grux_0203",
    },
    Skin {
        id: 1006013,
        hero_id: 1006,
        source_row: 57,
        name_key: "CHAR.Skin_Grux_0204",
        pawn_class: "Hero_Grux_0204",
    },
    Skin {
        id: 1006901,
        hero_id: 1006,
        source_row: 58,
        name_key: "CHAR.Skin_Grux_0901",
        pawn_class: "Hero_Grux_0901",
    },
    Skin {
        id: 1007001,
        hero_id: 1007,
        source_row: 59,
        name_key: "CHAR.Skin_Steel_0100",
        pawn_class: "Hero_Steel",
    },
    Skin {
        id: 1007002,
        hero_id: 1007,
        source_row: 60,
        name_key: "CHAR.Skin_Steel_0101",
        pawn_class: "Hero_Steel_0101",
    },
    Skin {
        id: 1007004,
        hero_id: 1007,
        source_row: 63,
        name_key: "CHAR.Skin_Steel_0103",
        pawn_class: "Hero_Steel_0103",
    },
    Skin {
        id: 1007005,
        hero_id: 1007,
        source_row: 62,
        name_key: "CHAR.Skin_Steel_0201",
        pawn_class: "Hero_Steel_0201",
    },
    Skin {
        id: 1007006,
        hero_id: 1007,
        source_row: 64,
        name_key: "CHAR.Skin_Steel_0501",
        pawn_class: "Hero_Steel_0301",
    },
    Skin {
        id: 1007007,
        hero_id: 1007,
        source_row: 65,
        name_key: "CHAR.Skin_Steel_0302",
        pawn_class: "Hero_Steel_0302",
    },
    Skin {
        id: 1007901,
        hero_id: 1007,
        source_row: 66,
        name_key: "CHAR.Skin_Steel_0901",
        pawn_class: "Hero_Steel_0901",
    },
    Skin {
        id: 1009001,
        hero_id: 1009,
        source_row: 68,
        name_key: "CHAR.Skin_Sparrow_0100",
        pawn_class: "Hero_Sparrow",
    },
    Skin {
        id: 1009003,
        hero_id: 1009,
        source_row: 70,
        name_key: "CHAR.Skin_Sparrow_0102",
        pawn_class: "Hero_Sparrow_0102",
    },
    Skin {
        id: 1009004,
        hero_id: 1009,
        source_row: 72,
        name_key: "CHAR.Skin_Sparrow_0103",
        pawn_class: "Hero_Sparrow_0103",
    },
    Skin {
        id: 1009005,
        hero_id: 1009,
        source_row: 71,
        name_key: "CHAR.Skin_Sparrow_0201",
        pawn_class: "Hero_Sparrow_0201",
    },
    Skin {
        id: 1009007,
        hero_id: 1009,
        source_row: 74,
        name_key: "CHAR.Skin_Sparrow_0302",
        pawn_class: "Hero_Sparrow_0302",
    },
    Skin {
        id: 1009009,
        hero_id: 1009,
        source_row: 75,
        name_key: "CHAR.Skin_Sparrow_0304",
        pawn_class: "Hero_Sparrow_0304",
    },
    Skin {
        id: 1009011,
        hero_id: 1009,
        source_row: 76,
        name_key: "CHAR.Skin_Sparrow_0202",
        pawn_class: "Hero_Sparrow_0202",
    },
    Skin {
        id: 1009012,
        hero_id: 1009,
        source_row: 77,
        name_key: "CHAR.Skin_Sparrow_0203",
        pawn_class: "Hero_Sparrow_0203",
    },
    Skin {
        id: 1009901,
        hero_id: 1009,
        source_row: 78,
        name_key: "CHAR.Skin_Sparrow_0901",
        pawn_class: "Hero_Sparrow_0901",
    },
    Skin {
        id: 1010001,
        hero_id: 1010,
        source_row: 79,
        name_key: "CHAR.Skin_Sevarog_0100",
        pawn_class: "Hero_Sevarog",
    },
    Skin {
        id: 1010003,
        hero_id: 1010,
        source_row: 81,
        name_key: "CHAR.Skin_Sevarog_0102",
        pawn_class: "Hero_Sevarog_0102",
    },
    Skin {
        id: 1010005,
        hero_id: 1010,
        source_row: 82,
        name_key: "CHAR.Skin_Sevarog_0201",
        pawn_class: "Hero_Sevarog_0201",
    },
    Skin {
        id: 1010006,
        hero_id: 1010,
        source_row: 85,
        name_key: "CHAR.Skin_Sevarog_0301",
        pawn_class: "Hero_Sevarog_0301",
    },
    Skin {
        id: 1010011,
        hero_id: 1010,
        source_row: 83,
        name_key: "CHAR.Skin_Sevarog_0202",
        pawn_class: "Hero_Sevarog_0202",
    },
    Skin {
        id: 1010901,
        hero_id: 1010,
        source_row: 86,
        name_key: "CHAR.Skin_Sevarog_0901",
        pawn_class: "Hero_Sevarog_0901",
    },
    Skin {
        id: 1011001,
        hero_id: 1011,
        source_row: 87,
        name_key: "CHAR.Skin_Kwang_0100",
        pawn_class: "Hero_Kwang",
    },
    Skin {
        id: 1011004,
        hero_id: 1011,
        source_row: 91,
        name_key: "CHAR.Skin_Kwang_0103",
        pawn_class: "Hero_Kwang_0103",
    },
    Skin {
        id: 1011005,
        hero_id: 1011,
        source_row: 90,
        name_key: "CHAR.Skin_Kwang_0201",
        pawn_class: "Hero_Kwang_0201",
    },
    Skin {
        id: 1011007,
        hero_id: 1011,
        source_row: 93,
        name_key: "CHAR.Skin_Kwang_0501",
        pawn_class: "Hero_Kwang_0302",
    },
    Skin {
        id: 1011901,
        hero_id: 1011,
        source_row: 94,
        name_key: "CHAR.Skin_Kwang_0901",
        pawn_class: "Hero_Kwang_0901",
    },
    Skin {
        id: 1012001,
        hero_id: 1012,
        source_row: 95,
        name_key: "CHAR.Skin_Gideon_0100",
        pawn_class: "Hero_Gideon",
    },
    Skin {
        id: 1012003,
        hero_id: 1012,
        source_row: 97,
        name_key: "CHAR.Skin_Gideon_0102",
        pawn_class: "Hero_Gideon_0102",
    },
    Skin {
        id: 1012004,
        hero_id: 1012,
        source_row: 99,
        name_key: "CHAR.Skin_Gideon_0103",
        pawn_class: "Hero_Gideon_0103",
    },
    Skin {
        id: 1012005,
        hero_id: 1012,
        source_row: 98,
        name_key: "CHAR.Skin_Gideon_0201",
        pawn_class: "Hero_Gideon_0201",
    },
    Skin {
        id: 1012006,
        hero_id: 1012,
        source_row: 100,
        name_key: "CHAR.Skin_Gideon_0501",
        pawn_class: "Hero_Gideon_0301",
    },
    Skin {
        id: 1012011,
        hero_id: 1012,
        source_row: 101,
        name_key: "CHAR.Skin_Gideon_0202",
        pawn_class: "Hero_Gideon_0202",
    },
    Skin {
        id: 1012012,
        hero_id: 1012,
        source_row: 102,
        name_key: "CHAR.Skin_Gideon_0203",
        pawn_class: "Hero_Gideon_0203",
    },
    Skin {
        id: 1012901,
        hero_id: 1012,
        source_row: 103,
        name_key: "CHAR.Skin_Gideon_0901",
        pawn_class: "Hero_Gideon_0901",
    },
    Skin {
        id: 1013001,
        hero_id: 1013,
        source_row: 104,
        name_key: "CHAR.Skin_TheFey_0100",
        pawn_class: "Hero_TheFey",
    },
    Skin {
        id: 1013002,
        hero_id: 1013,
        source_row: 105,
        name_key: "CHAR.Skin_TheFey_0101",
        pawn_class: "Hero_TheFey_0101",
    },
    Skin {
        id: 1013004,
        hero_id: 1013,
        source_row: 108,
        name_key: "CHAR.Skin_TheFey_0202",
        pawn_class: "Hero_TheFey_0202",
    },
    Skin {
        id: 1013005,
        hero_id: 1013,
        source_row: 107,
        name_key: "CHAR.Skin_TheFey_0201",
        pawn_class: "Hero_TheFey_0201",
    },
    Skin {
        id: 1013007,
        hero_id: 1013,
        source_row: 110,
        name_key: "CHAR.Skin_TheFey_0302",
        pawn_class: "Hero_TheFey_0302",
    },
    Skin {
        id: 1013901,
        hero_id: 1013,
        source_row: 111,
        name_key: "CHAR.Skin_TheFey_0901",
        pawn_class: "Hero_TheFey_0901",
    },
    Skin {
        id: 1014001,
        hero_id: 1014,
        source_row: 112,
        name_key: "CHAR.Skin_Shinbi_0100",
        pawn_class: "Hero_Shinbi",
    },
    Skin {
        id: 1014003,
        hero_id: 1014,
        source_row: 114,
        name_key: "CHAR.Skin_Shinbi_0102",
        pawn_class: "Hero_Shinbi_0102",
    },
    Skin {
        id: 1014004,
        hero_id: 1014,
        source_row: 116,
        name_key: "CHAR.Skin_Shinbi_0103",
        pawn_class: "Hero_Shinbi_0103",
    },
    Skin {
        id: 1014006,
        hero_id: 1014,
        source_row: 117,
        name_key: "CHAR.Skin_Shinbi_0501",
        pawn_class: "Hero_Shinbi_0301",
    },
    Skin {
        id: 1014009,
        hero_id: 1014,
        source_row: 118,
        name_key: "CHAR.Skin_Shinbi_0502",
        pawn_class: "Hero_Shinbi_0304",
    },
    Skin {
        id: 1014011,
        hero_id: 1014,
        source_row: 119,
        name_key: "CHAR.Skin_Shinbi_0202",
        pawn_class: "Hero_Shinbi_0202",
    },
    Skin {
        id: 1014901,
        hero_id: 1014,
        source_row: 120,
        name_key: "CHAR.Skin_Shinbi_0901",
        pawn_class: "Hero_Shinbi_0901",
    },
    Skin {
        id: 1015001,
        hero_id: 1015,
        source_row: 121,
        name_key: "CHAR.Skin_Revenant_0100",
        pawn_class: "Hero_Revenant",
    },
    Skin {
        id: 1015003,
        hero_id: 1015,
        source_row: 123,
        name_key: "CHAR.Skin_Revenant_0102",
        pawn_class: "Hero_Revenant_0102",
    },
    Skin {
        id: 1015005,
        hero_id: 1015,
        source_row: 124,
        name_key: "CHAR.Skin_Revenant_0201",
        pawn_class: "Hero_Revenant_0201",
    },
    Skin {
        id: 1015006,
        hero_id: 1015,
        source_row: 127,
        name_key: "CHAR.Skin_Revenant_0501",
        pawn_class: "Hero_Revenant_0301",
    },
    Skin {
        id: 1015011,
        hero_id: 1015,
        source_row: 125,
        name_key: "CHAR.Skin_Revenant_0202",
        pawn_class: "Hero_Revenant_0202",
    },
    Skin {
        id: 1015901,
        hero_id: 1015,
        source_row: 128,
        name_key: "CHAR.Skin_Revenant_0901",
        pawn_class: "Hero_Revenant_0901",
    },
    Skin {
        id: 1016001,
        hero_id: 1016,
        source_row: 129,
        name_key: "CHAR.Skin_Aurora_0100",
        pawn_class: "Hero_Aurora",
    },
    Skin {
        id: 1016003,
        hero_id: 1016,
        source_row: 131,
        name_key: "CHAR.Skin_Aurora_0102",
        pawn_class: "Hero_Aurora_0102",
    },
    Skin {
        id: 1016004,
        hero_id: 1016,
        source_row: 132,
        name_key: "CHAR.Skin_Aurora_0103",
        pawn_class: "Hero_Aurora_0103",
    },
    Skin {
        id: 1016006,
        hero_id: 1016,
        source_row: 133,
        name_key: "CHAR.Skin_Aurora_0501",
        pawn_class: "Hero_Aurora_0301",
    },
    Skin {
        id: 1016011,
        hero_id: 1016,
        source_row: 130,
        name_key: "CHAR.Skin_Aurora_0202",
        pawn_class: "Hero_Aurora_0202",
    },
    Skin {
        id: 1016901,
        hero_id: 1016,
        source_row: 134,
        name_key: "CHAR.Skin_Aurora_0901",
        pawn_class: "Hero_Aurora_0901",
    },
    Skin {
        id: 1017001,
        hero_id: 1017,
        source_row: 135,
        name_key: "CHAR.Skin_Phase_0100",
        pawn_class: "Hero_Phase",
    },
    Skin {
        id: 1017002,
        hero_id: 1017,
        source_row: 136,
        name_key: "CHAR.Skin_Phase_0101",
        pawn_class: "Hero_Phase_0101",
    },
    Skin {
        id: 1017004,
        hero_id: 1017,
        source_row: 139,
        name_key: "CHAR.Skin_Phase_0103",
        pawn_class: "Hero_Phase_0103",
    },
    Skin {
        id: 1017006,
        hero_id: 1017,
        source_row: 140,
        name_key: "CHAR.Skin_Phase_0501",
        pawn_class: "Hero_Phase_0301",
    },
    Skin {
        id: 1017901,
        hero_id: 1017,
        source_row: 141,
        name_key: "CHAR.Skin_Phase_0901",
        pawn_class: "Hero_Phase_0901",
    },
    Skin {
        id: 1018001,
        hero_id: 1018,
        source_row: 142,
        name_key: "CHAR.Skin_Adele_0100",
        pawn_class: "Hero_Adele",
    },
    Skin {
        id: 1018003,
        hero_id: 1018,
        source_row: 146,
        name_key: "CHAR.Skin_Adele_0202",
        pawn_class: "Hero_Adele_0202",
    },
    Skin {
        id: 1018006,
        hero_id: 1018,
        source_row: 147,
        name_key: "CHAR.Skin_Adele_0301",
        pawn_class: "Hero_Adele_0301",
    },
    Skin {
        id: 1018901,
        hero_id: 1018,
        source_row: 148,
        name_key: "CHAR.Skin_Adele_0901",
        pawn_class: "Hero_Adele_0901",
    },
    Skin {
        id: 1019001,
        hero_id: 1019,
        source_row: 149,
        name_key: "CHAR.Skin_Belica_0100",
        pawn_class: "Hero_Belica",
    },
    Skin {
        id: 1019002,
        hero_id: 1019,
        source_row: 150,
        name_key: "CHAR.Skin_Belica_0101",
        pawn_class: "Hero_Belica_0101",
    },
    Skin {
        id: 1019004,
        hero_id: 1019,
        source_row: 153,
        name_key: "CHAR.Skin_Belica_0103",
        pawn_class: "Hero_Belica_0103",
    },
    Skin {
        id: 1019005,
        hero_id: 1019,
        source_row: 152,
        name_key: "CHAR.Skin_Belica_0201",
        pawn_class: "Hero_Belica_0201",
    },
    Skin {
        id: 1019007,
        hero_id: 1019,
        source_row: 155,
        name_key: "CHAR.Skin_Belica_0302",
        pawn_class: "Hero_Belica_0302",
    },
    Skin {
        id: 1019008,
        hero_id: 1019,
        source_row: 156,
        name_key: "CHAR.Skin_Belica_0303",
        pawn_class: "Hero_Belica_0303",
    },
    Skin {
        id: 1019009,
        hero_id: 1019,
        source_row: 157,
        name_key: "CHAR.Skin_Belica_0304",
        pawn_class: "Hero_Belica_0304",
    },
    Skin {
        id: 1019901,
        hero_id: 1019,
        source_row: 158,
        name_key: "CHAR.Skin_Belica_0901",
        pawn_class: "Hero_Belica_0901",
    },
    Skin {
        id: 1020001,
        hero_id: 1020,
        source_row: 159,
        name_key: "CHAR.Skin_FengMao_0100",
        pawn_class: "Hero_FengMao",
    },
    Skin {
        id: 1020003,
        hero_id: 1020,
        source_row: 161,
        name_key: "CHAR.Skin_FengMao_0102",
        pawn_class: "Hero_FengMao_0102",
    },
    Skin {
        id: 1020004,
        hero_id: 1020,
        source_row: 164,
        name_key: "CHAR.Skin_FengMao_0103",
        pawn_class: "Hero_FengMao_0103",
    },
    Skin {
        id: 1020005,
        hero_id: 1020,
        source_row: 162,
        name_key: "CHAR.Skin_FengMao_0201",
        pawn_class: "Hero_FengMao_0201",
    },
    Skin {
        id: 1020011,
        hero_id: 1020,
        source_row: 163,
        name_key: "CHAR.Skin_FengMao_0202",
        pawn_class: "Hero_FengMao_0202",
    },
    Skin {
        id: 1020901,
        hero_id: 1020,
        source_row: 166,
        name_key: "CHAR.Skin_FengMao_0901",
        pawn_class: "Hero_FengMao_0901",
    },
    Skin {
        id: 1021001,
        hero_id: 1021,
        source_row: 167,
        name_key: "CHAR.Skin_Grim_0100",
        pawn_class: "Hero_Grim",
    },
    Skin {
        id: 1021002,
        hero_id: 1021,
        source_row: 168,
        name_key: "CHAR.Skin_Grim_0101",
        pawn_class: "Hero_Grim_0101",
    },
    Skin {
        id: 1021005,
        hero_id: 1021,
        source_row: 169,
        name_key: "CHAR.Skin_Grim_0201",
        pawn_class: "Hero_Grim_0201",
    },
    Skin {
        id: 1021006,
        hero_id: 1021,
        source_row: 170,
        name_key: "CHAR.Skin_Grim_0301",
        pawn_class: "Hero_Grim_0301",
    },
    Skin {
        id: 1021901,
        hero_id: 1021,
        source_row: 171,
        name_key: "CHAR.Skin_Grim_0901",
        pawn_class: "Hero_Grim_0901",
    },
    Skin {
        id: 1022001,
        hero_id: 1022,
        source_row: 172,
        name_key: "CHAR.Skin_Howitzer_0100",
        pawn_class: "Hero_Howitzer",
    },
    Skin {
        id: 1022003,
        hero_id: 1022,
        source_row: 173,
        name_key: "CHAR.Skin_Howitzer_0102",
        pawn_class: "Hero_Howitzer_0102",
    },
    Skin {
        id: 1022004,
        hero_id: 1022,
        source_row: 174,
        name_key: "CHAR.Skin_Howitzer_0201",
        pawn_class: "Hero_Howitzer_0201",
    },
    Skin {
        id: 1022005,
        hero_id: 1022,
        source_row: 175,
        name_key: "CHAR.Skin_Howitzer_0202",
        pawn_class: "Hero_Howitzer_0202",
    },
    Skin {
        id: 1022006,
        hero_id: 1022,
        source_row: 176,
        name_key: "CHAR.Skin_Howitzer_0501",
        pawn_class: "Hero_Howitzer_0301",
    },
    Skin {
        id: 1022901,
        hero_id: 1022,
        source_row: 178,
        name_key: "CHAR.Skin_Howitzer_0901",
        pawn_class: "Hero_Howitzer_0901",
    },
    Skin {
        id: 1023001,
        hero_id: 1023,
        source_row: 179,
        name_key: "CHAR.Skin_Khaimera_0100",
        pawn_class: "Hero_Khaimera",
    },
    Skin {
        id: 1023002,
        hero_id: 1023,
        source_row: 180,
        name_key: "CHAR.Skin_Khaimera_0101",
        pawn_class: "Hero_Khaimera_0101",
    },
    Skin {
        id: 1023003,
        hero_id: 1023,
        source_row: 181,
        name_key: "CHAR.Skin_Khaimera_0201",
        pawn_class: "Hero_Khaimera_0201",
    },
    Skin {
        id: 1023005,
        hero_id: 1023,
        source_row: 182,
        name_key: "CHAR.Skin_Khaimera_0202",
        pawn_class: "Hero_Khaimera_0202",
    },
    Skin {
        id: 1023006,
        hero_id: 1023,
        source_row: 183,
        name_key: "CHAR.Skin_Khaimera_0301",
        pawn_class: "Hero_Khaimera_0301",
    },
    Skin {
        id: 1023901,
        hero_id: 1023,
        source_row: 184,
        name_key: "CHAR.Skin_Khaimera_0901",
        pawn_class: "Hero_Khaimera_0901",
    },
    Skin {
        id: 1024001,
        hero_id: 1024,
        source_row: 185,
        name_key: "CHAR.Skin_Boris_0100",
        pawn_class: "Hero_Boris",
    },
    Skin {
        id: 1024006,
        hero_id: 1024,
        source_row: 186,
        name_key: "CHAR.Skin_Boris_0301",
        pawn_class: "Hero_Boris_0301",
    },
    Skin {
        id: 1024901,
        hero_id: 1024,
        source_row: 187,
        name_key: "CHAR.Skin_Boris_0901",
        pawn_class: "Hero_Boris_0901",
    },
    Skin {
        id: 1025001,
        hero_id: 1025,
        source_row: 188,
        name_key: "CHAR.Skin_Narbash_0100",
        pawn_class: "Hero_Narbash",
    },
    Skin {
        id: 1025003,
        hero_id: 1025,
        source_row: 190,
        name_key: "CHAR.Skin_Narbash_0102",
        pawn_class: "Hero_Narbash_0102",
    },
    Skin {
        id: 1025006,
        hero_id: 1025,
        source_row: 194,
        name_key: "CHAR.Skin_Narbash_0501",
        pawn_class: "Hero_Narbash_0301",
    },
    Skin {
        id: 1025011,
        hero_id: 1025,
        source_row: 193,
        name_key: "CHAR.Skin_Narbash_0201",
        pawn_class: "Hero_Narbash_0201",
    },
    Skin {
        id: 1025901,
        hero_id: 1025,
        source_row: 195,
        name_key: "CHAR.Skin_Narbash_0901",
        pawn_class: "Hero_Narbash_0901",
    },
    Skin {
        id: 1026001,
        hero_id: 1026,
        source_row: 196,
        name_key: "CHAR.Skin_Gadget_0100",
        pawn_class: "Hero_Gadget",
    },
    Skin {
        id: 1026002,
        hero_id: 1026,
        source_row: 201,
        name_key: "CHAR.Skin_Gadget_0101",
        pawn_class: "Hero_Gadget_0101",
    },
    Skin {
        id: 1026003,
        hero_id: 1026,
        source_row: 198,
        name_key: "CHAR.Skin_Gadget_0202",
        pawn_class: "Hero_Gadget_0202",
    },
    Skin {
        id: 1026004,
        hero_id: 1026,
        source_row: 197,
        name_key: "CHAR.Skin_Gadget_0201",
        pawn_class: "Hero_Gadget_0201",
    },
    Skin {
        id: 1026006,
        hero_id: 1026,
        source_row: 199,
        name_key: "CHAR.Skin_Gadget_0501",
        pawn_class: "Hero_Gadget_0301",
    },
    Skin {
        id: 1026008,
        hero_id: 1026,
        source_row: 200,
        name_key: "CHAR.Skin_Gadget_0303",
        pawn_class: "Hero_Gadget_0303",
    },
    Skin {
        id: 1026901,
        hero_id: 1026,
        source_row: 202,
        name_key: "CHAR.Skin_Gadget_0901",
        pawn_class: "Hero_Gadget_0901",
    },
    Skin {
        id: 1027001,
        hero_id: 1027,
        source_row: 203,
        name_key: "CHAR.Skin_Countess_0100",
        pawn_class: "Hero_Countess",
    },
    Skin {
        id: 1027004,
        hero_id: 1027,
        source_row: 207,
        name_key: "CHAR.Skin_Countess_0103",
        pawn_class: "Hero_Countess_0103",
    },
    Skin {
        id: 1027005,
        hero_id: 1027,
        source_row: 206,
        name_key: "CHAR.Skin_Countess_0201",
        pawn_class: "Hero_Countess_0201",
    },
    Skin {
        id: 1027007,
        hero_id: 1027,
        source_row: 208,
        name_key: "CHAR.Skin_Countess_0501",
        pawn_class: "Hero_Countess_0302",
    },
    Skin {
        id: 1027901,
        hero_id: 1027,
        source_row: 209,
        name_key: "CHAR.Skin_Countess_0901",
        pawn_class: "Hero_Countess_0901",
    },
    Skin {
        id: 1028001,
        hero_id: 1028,
        source_row: 210,
        name_key: "CHAR.Skin_Serath_0100",
        pawn_class: "Hero_Serath",
    },
    Skin {
        id: 1028006,
        hero_id: 1028,
        source_row: 212,
        name_key: "CHAR.Skin_Serath_0501",
        pawn_class: "Hero_Serath_0301",
    },
    Skin {
        id: 1028007,
        hero_id: 1028,
        source_row: 213,
        name_key: "CHAR.Skin_Serath_0302",
        pawn_class: "Hero_Serath_0302",
    },
    Skin {
        id: 1028901,
        hero_id: 1028,
        source_row: 214,
        name_key: "CHAR.Skin_Serath_0901",
        pawn_class: "Hero_Serath_0901",
    },
    Skin {
        id: 1029001,
        hero_id: 1029,
        source_row: 215,
        name_key: "CHAR.Skin_Greystone_0100",
        pawn_class: "Hero_Greystone",
    },
    Skin {
        id: 1029006,
        hero_id: 1029,
        source_row: 216,
        name_key: "CHAR.Skin_Greystone_0301",
        pawn_class: "Hero_Greystone_0301",
    },
    Skin {
        id: 1029901,
        hero_id: 1029,
        source_row: 217,
        name_key: "CHAR.Skin_Greystone_0901",
        pawn_class: "Hero_Greystone_0901",
    },
    Skin {
        id: 1030001,
        hero_id: 1030,
        source_row: 218,
        name_key: "CHAR.Skin_Zena_0100",
        pawn_class: "Hero_Zena",
    },
    Skin {
        id: 1030002,
        hero_id: 1030,
        source_row: 219,
        name_key: "CHAR.Skin_Zena_0201",
        pawn_class: "Hero_Zena_0201",
    },
    Skin {
        id: 1030003,
        hero_id: 1030,
        source_row: 220,
        name_key: "CHAR.Skin_Zena_0202",
        pawn_class: "Hero_Zena_0202",
    },
    Skin {
        id: 1030901,
        hero_id: 1030,
        source_row: 221,
        name_key: "CHAR.Skin_Zena_0901",
        pawn_class: "Hero_Zena_0901",
    },
    Skin {
        id: 1031001,
        hero_id: 1031,
        source_row: 222,
        name_key: "CHAR.Skin_Dekker_0100",
        pawn_class: "Hero_Dekker",
    },
    Skin {
        id: 1031002,
        hero_id: 1031,
        source_row: 223,
        name_key: "CHAR.Skin_Dekker_0101",
        pawn_class: "Hero_Dekker_0101",
    },
    Skin {
        id: 1031003,
        hero_id: 1031,
        source_row: 224,
        name_key: "CHAR.Skin_Dekker_0201",
        pawn_class: "Hero_Dekker_0201",
    },
    Skin {
        id: 1031007,
        hero_id: 1031,
        source_row: 225,
        name_key: "CHAR.Skin_Dekker_0501",
        pawn_class: "Hero_Dekker_0302",
    },
    Skin {
        id: 1031901,
        hero_id: 1031,
        source_row: 226,
        name_key: "CHAR.Skin_Dekker_0901",
        pawn_class: "Hero_Dekker_0901",
    },
    Skin {
        id: 1032001,
        hero_id: 1032,
        source_row: 227,
        name_key: "CHAR.Skin_Drongo_0100",
        pawn_class: "Hero_Drongo",
    },
    Skin {
        id: 1032003,
        hero_id: 1032,
        source_row: 228,
        name_key: "CHAR.Skin_Drongo_0201",
        pawn_class: "Hero_Drongo_0201",
    },
    Skin {
        id: 1032006,
        hero_id: 1032,
        source_row: 229,
        name_key: "CHAR.Skin_Drongo_0301",
        pawn_class: "Hero_Drongo_0301",
    },
    Skin {
        id: 1032901,
        hero_id: 1032,
        source_row: 230,
        name_key: "CHAR.Skin_Drongo_0901",
        pawn_class: "Hero_Drongo_0901",
    },
    Skin {
        id: 1033001,
        hero_id: 1033,
        source_row: 231,
        name_key: "CHAR.Skin_Wraith_0100",
        pawn_class: "Hero_Wraith",
    },
    Skin {
        id: 1033002,
        hero_id: 1033,
        source_row: 232,
        name_key: "CHAR.Skin_Wraith_0201",
        pawn_class: "Hero_Wraith_0201",
    },
    Skin {
        id: 1033006,
        hero_id: 1033,
        source_row: 233,
        name_key: "CHAR.Skin_Wraith_0301",
        pawn_class: "Hero_Wraith_0301",
    },
    Skin {
        id: 1033901,
        hero_id: 1033,
        source_row: 234,
        name_key: "CHAR.Skin_Wraith_0901",
        pawn_class: "Hero_Wraith_0901",
    },
    Skin {
        id: 1034001,
        hero_id: 1034,
        source_row: 235,
        name_key: "CHAR.Skin_Riktor_0100",
        pawn_class: "Hero_Riktor",
    },
    Skin {
        id: 1034002,
        hero_id: 1034,
        source_row: 236,
        name_key: "CHAR.Skin_Riktor_0201",
        pawn_class: "Hero_Riktor_0201",
    },
    Skin {
        id: 1034006,
        hero_id: 1034,
        source_row: 237,
        name_key: "CHAR.Skin_Riktor_0301",
        pawn_class: "Hero_Riktor_0301",
    },
    Skin {
        id: 1034901,
        hero_id: 1034,
        source_row: 238,
        name_key: "CHAR.Skin_Riktor_0901",
        pawn_class: "Hero_Riktor_0901",
    },
    Skin {
        id: 1035001,
        hero_id: 1035,
        source_row: 239,
        name_key: "CHAR.Skin_Morigesh_0100",
        pawn_class: "Hero_Morigesh",
    },
    Skin {
        id: 1035006,
        hero_id: 1035,
        source_row: 240,
        name_key: "CHAR.Skin_Morigesh_0301",
        pawn_class: "Hero_Morigesh_0301",
    },
    Skin {
        id: 1035901,
        hero_id: 1035,
        source_row: 241,
        name_key: "CHAR.Skin_Morigesh_0901",
        pawn_class: "Hero_Morigesh_0901",
    },
    Skin {
        id: 1036001,
        hero_id: 1036,
        source_row: 242,
        name_key: "CHAR.Skin_Wukong_0100",
        pawn_class: "Hero_Wukong",
    },
    Skin {
        id: 1036005,
        hero_id: 1036,
        source_row: 243,
        name_key: "CHAR.Skin_Wukong_0201",
        pawn_class: "Hero_Wukong_0201",
    },
    Skin {
        id: 1036006,
        hero_id: 1036,
        source_row: 244,
        name_key: "CHAR.Skin_Wukong_0501",
        pawn_class: "Hero_Wukong_0301",
    },
    Skin {
        id: 1036901,
        hero_id: 1036,
        source_row: 245,
        name_key: "CHAR.Skin_Wukong_0901",
        pawn_class: "Hero_Wukong_0901",
    },
    Skin {
        id: 1037001,
        hero_id: 1037,
        source_row: 246,
        name_key: "CHAR.Skin_Iggy_0100",
        pawn_class: "Hero_Iggy",
    },
    Skin {
        id: 1037002,
        hero_id: 1037,
        source_row: 248,
        name_key: "CHAR.Skin_Iggy_0202",
        pawn_class: "Hero_Iggy_0202",
    },
    Skin {
        id: 1037005,
        hero_id: 1037,
        source_row: 247,
        name_key: "CHAR.Skin_Iggy_0201",
        pawn_class: "Hero_Iggy_0201",
    },
    Skin {
        id: 1037006,
        hero_id: 1037,
        source_row: 249,
        name_key: "CHAR.Skin_Iggy_0301",
        pawn_class: "Hero_Iggy_0301",
    },
    Skin {
        id: 1037901,
        hero_id: 1037,
        source_row: 250,
        name_key: "CHAR.Skin_Iggy_0901",
        pawn_class: "Hero_Iggy_0901",
    },
    Skin {
        id: 1038001,
        hero_id: 1038,
        source_row: 251,
        name_key: "CHAR.Skin_Yin_0100",
        pawn_class: "Hero_Yin",
    },
    Skin {
        id: 1038006,
        hero_id: 1038,
        source_row: 252,
        name_key: "CHAR.Skin_Yin_0301",
        pawn_class: "Hero_Yin_0301",
    },
    Skin {
        id: 1038901,
        hero_id: 1038,
        source_row: 253,
        name_key: "CHAR.Skin_Yin_0901",
        pawn_class: "Hero_Yin_0901",
    },
    Skin {
        id: 1040001,
        hero_id: 1040,
        source_row: 255,
        name_key: "CHAR.Skin_Crunch_0100",
        pawn_class: "Hero_Crunch",
    },
    Skin {
        id: 1040005,
        hero_id: 1040,
        source_row: 256,
        name_key: "CHAR.Skin_Crunch_0202",
        pawn_class: "Hero_Crunch_0202",
    },
    Skin {
        id: 1040006,
        hero_id: 1040,
        source_row: 257,
        name_key: "CHAR.Skin_Crunch_0301",
        pawn_class: "Hero_Crunch_0301",
    },
    Skin {
        id: 1040901,
        hero_id: 1040,
        source_row: 258,
        name_key: "CHAR.Skin_Crunch_0901",
        pawn_class: "Hero_Crunch_0901",
    },
    Skin {
        id: 1041001,
        hero_id: 1041,
        source_row: 259,
        name_key: "CHAR.Skin_Terra_0100",
        pawn_class: "Hero_Terra",
    },
    Skin {
        id: 1041006,
        hero_id: 1041,
        source_row: 260,
        name_key: "CHAR.Skin_Terra_0301",
        pawn_class: "Hero_Terra_0301",
    },
    Skin {
        id: 1041901,
        hero_id: 1041,
        source_row: 261,
        name_key: "CHAR.Skin_Terra_0901",
        pawn_class: "Hero_Terra_0901",
    },
    Skin {
        id: 1042001,
        hero_id: 1042,
        source_row: 262,
        name_key: "CHAR.Skin_Maco_0100",
        pawn_class: "Hero_Maco",
    },
    Skin {
        id: 1042002,
        hero_id: 1042,
        source_row: 263,
        name_key: "CHAR.Skin_Maco_0201",
        pawn_class: "Hero_Maco_0201",
    },
    Skin {
        id: 1042003,
        hero_id: 1042,
        source_row: 264,
        name_key: "CHAR.Skin_Maco_0202",
        pawn_class: "Hero_Maco_0202",
    },
    Skin {
        id: 1042006,
        hero_id: 1042,
        source_row: 265,
        name_key: "CHAR.Skin_Maco_0301",
        pawn_class: "Hero_Maco_0301",
    },
    Skin {
        id: 1042007,
        hero_id: 1042,
        source_row: 266,
        name_key: "CHAR.Skin_Maco_0302",
        pawn_class: "Hero_Maco_0302",
    },
    Skin {
        id: 1042901,
        hero_id: 1042,
        source_row: 267,
        name_key: "CHAR.Skin_Maco_0901",
        pawn_class: "Hero_Maco_0901",
    },
    Skin {
        id: 1043001,
        hero_id: 1043,
        source_row: 268,
        name_key: "CHAR.Skin_Marty_0100",
        pawn_class: "Hero_Marty",
    },
    Skin {
        id: 1043002,
        hero_id: 1043,
        source_row: 269,
        name_key: "CHAR.Skin_Marty_0201",
        pawn_class: "Hero_Marty_0201",
    },
    Skin {
        id: 1043901,
        hero_id: 1043,
        source_row: 270,
        name_key: "CHAR.Skin_Marty_0901",
        pawn_class: "Hero_Marty_0901",
    },
];

pub const EMOTIONS: [Emotion; 58] = [
    Emotion {
        id: 1010001,
        hero_id: None,
        source_row: 0,
        name_key: "UI.Ingame_Emotion_Select_Btn_Hello",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emote,
        grade: ItemGrade::Common,
        is_base: true,
    },
    Emotion {
        id: 1010002,
        hero_id: None,
        source_row: 1,
        name_key: "UI.Ingame_Emotion_Select_Btn_Good",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emote,
        grade: ItemGrade::Common,
        is_base: true,
    },
    Emotion {
        id: 1010003,
        hero_id: None,
        source_row: 2,
        name_key: "UI.Ingame_Emotion_Select_Btn_Sorry",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emote,
        grade: ItemGrade::Common,
        is_base: true,
    },
    Emotion {
        id: 1010004,
        hero_id: None,
        source_row: 3,
        name_key: "UI.Ingame_Emotion_Select_Btn_Provoke",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emote,
        grade: ItemGrade::Common,
        is_base: true,
    },
    Emotion {
        id: 1010005,
        hero_id: None,
        source_row: 4,
        name_key: "UI.Ingame_Emotion_Select_Btn_Love_it",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emote,
        grade: ItemGrade::Common,
        is_base: true,
    },
    Emotion {
        id: 1010006,
        hero_id: None,
        source_row: 5,
        name_key: "UI.Ingame_Emotion_Select_Btn_Angry",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emote,
        grade: ItemGrade::Common,
        is_base: true,
    },
    Emotion {
        id: 1010007,
        hero_id: None,
        source_row: 6,
        name_key: "UI.Ingame_Emotion_Select_Btn_Question",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emote,
        grade: ItemGrade::Common,
        is_base: true,
    },
    Emotion {
        id: 1010008,
        hero_id: None,
        source_row: 7,
        name_key: "UI.Ingame_Emotion_Select_Btn_Exclamation",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emote,
        grade: ItemGrade::Common,
        is_base: true,
    },
    Emotion {
        id: 1010009,
        hero_id: None,
        source_row: 8,
        name_key: "UI.Emotion_Common_LockOn",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emote,
        grade: ItemGrade::Common,
        is_base: false,
    },
    Emotion {
        id: 1010010,
        hero_id: None,
        source_row: 9,
        name_key: "UI.Emotion_Common_Angry",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emote,
        grade: ItemGrade::Common,
        is_base: false,
    },
    Emotion {
        id: 1010011,
        hero_id: None,
        source_row: 10,
        name_key: "UI.Emotion_Common_ComeOn",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emote,
        grade: ItemGrade::Common,
        is_base: false,
    },
    Emotion {
        id: 1010012,
        hero_id: None,
        source_row: 11,
        name_key: "UI.Emotion_Common_HaveUProblem",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emote,
        grade: ItemGrade::Common,
        is_base: false,
    },
    Emotion {
        id: 1010013,
        hero_id: None,
        source_row: 45,
        name_key: "UI.Emotion_Common_Fully",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emote,
        grade: ItemGrade::Common,
        is_base: false,
    },
    Emotion {
        id: 1010014,
        hero_id: None,
        source_row: 46,
        name_key: "UI.Emotion_Common_Disgusting2",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emote,
        grade: ItemGrade::Common,
        is_base: false,
    },
    Emotion {
        id: 1010015,
        hero_id: None,
        source_row: 47,
        name_key: "UI.Emotion_Common_SoWhat",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emote,
        grade: ItemGrade::Common,
        is_base: false,
    },
    Emotion {
        id: 1010016,
        hero_id: None,
        source_row: 48,
        name_key: "UI.Emotion_Common_Iambest",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emote,
        grade: ItemGrade::Common,
        is_base: false,
    },
    Emotion {
        id: 2010001,
        hero_id: None,
        source_row: 12,
        name_key: "UI.Emotion_Common_Cheers",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::EmoteAnimation,
        grade: ItemGrade::Common,
        is_base: false,
    },
    Emotion {
        id: 2010002,
        hero_id: None,
        source_row: 13,
        name_key: "UI.Emotion_Common_SpinMyHead",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::EmoteAnimation,
        grade: ItemGrade::Common,
        is_base: false,
    },
    Emotion {
        id: 2010003,
        hero_id: None,
        source_row: 14,
        name_key: "UI.Emotion_Common_YouDied",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::EmoteAnimation,
        grade: ItemGrade::Common,
        is_base: false,
    },
    Emotion {
        id: 2010004,
        hero_id: None,
        source_row: 15,
        name_key: "UI.Emotion_Common_PissedOff",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::EmoteAnimation,
        grade: ItemGrade::Common,
        is_base: false,
    },
    Emotion {
        id: 2010005,
        hero_id: None,
        source_row: 16,
        name_key: "UI.Emotion_Common_Disgusting",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::EmoteAnimation,
        grade: ItemGrade::Common,
        is_base: false,
    },
    Emotion {
        id: 2010006,
        hero_id: None,
        source_row: 49,
        name_key: "UI.Emotion_Common_Hello",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::EmoteAnimation,
        grade: ItemGrade::Common,
        is_base: false,
    },
    Emotion {
        id: 2010007,
        hero_id: None,
        source_row: 50,
        name_key: "UI.Emotion_Common_Godblessyou",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::EmoteAnimation,
        grade: ItemGrade::Common,
        is_base: false,
    },
    Emotion {
        id: 2010008,
        hero_id: None,
        source_row: 51,
        name_key: "UI.Emotion_Common_Sleepy",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::EmoteAnimation,
        grade: ItemGrade::Common,
        is_base: false,
    },
    Emotion {
        id: 2010009,
        hero_id: None,
        source_row: 52,
        name_key: "UI.Emotion_Common_WhatamI",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::EmoteAnimation,
        grade: ItemGrade::Common,
        is_base: false,
    },
    Emotion {
        id: 3020001,
        hero_id: Some(1027),
        source_row: 17,
        name_key: "UI.Emotion_Countess_Emote_Taunt_Nope",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020002,
        hero_id: Some(1031),
        source_row: 18,
        name_key: "UI.Emotion_Dekker_Emote_FriendlyWave_M1",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020003,
        hero_id: Some(1032),
        source_row: 19,
        name_key: "UI.Emotion_Drongo_Emote_Laugh",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020004,
        hero_id: Some(1029),
        source_row: 20,
        name_key: "UI.Emotion_Greystone_Emote_Master_SwordPlay_T3",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020005,
        hero_id: Some(1022),
        source_row: 21,
        name_key: "UI.Emotion_Howitzer_Emote_BootyShake_T3",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020006,
        hero_id: Some(1037),
        source_row: 22,
        name_key: "UI.Emotion_IggyScorch_Emote_NaNaBooBoo",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020007,
        hero_id: Some(1005),
        source_row: 23,
        name_key: "UI.Emotion_Kallari_Emote_Taunt_Shhh_T1",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020008,
        hero_id: Some(1023),
        source_row: 24,
        name_key: "UI.Emotion_Khaimera_Emote_Taunt_Howl_T1",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020009,
        hero_id: Some(1011),
        source_row: 25,
        name_key: "UI.Emotion_Kwang_Emote_SwordPoint_M1",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020010,
        hero_id: Some(1001),
        source_row: 26,
        name_key: "UI.Emotion_Murdock_Emote_Point",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020011,
        hero_id: Some(1003),
        source_row: 27,
        name_key: "UI.Emotion_Muriel_Emote_Taunt_Curtsy_T1",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020012,
        hero_id: Some(1025),
        source_row: 28,
        name_key: "UI.Emotion_Narbash_Emote_Master_RockOut_T3",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020013,
        hero_id: Some(1017),
        source_row: 29,
        name_key: "UI.Emotion_Phase_Emote_TeddySaysNo",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020014,
        hero_id: Some(1004),
        source_row: 30,
        name_key: "UI.Emotion_Rampage_Emote_Master_Roar_T3",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020015,
        hero_id: Some(1015),
        source_row: 31,
        name_key: "UI.Emotion_Revenant_Emote_Hat_Lift",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020016,
        hero_id: Some(1028),
        source_row: 32,
        name_key: "UI.Emotion_Serath_Emote_Celebration",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020017,
        hero_id: Some(1010),
        source_row: 33,
        name_key: "UI.Emotion_Sevarog_Emote_Pull_MC_T1",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020018,
        hero_id: Some(1002),
        source_row: 34,
        name_key: "UI.Emotion_Twinblast_Emote_ComeGetSome_T3",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020019,
        hero_id: Some(1033),
        source_row: 35,
        name_key: "UI.Emotion_Wraith_Emote_IDK",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020020,
        hero_id: Some(1036),
        source_row: 36,
        name_key: "UI.Emotion_Wukong_Emote_ComeHere",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020021,
        hero_id: Some(1040),
        source_row: 37,
        name_key: "UI.Emotion_Crunch_Emote_King",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020022,
        hero_id: Some(1020),
        source_row: 38,
        name_key: "UI.Emotion_FengMao_Emote_Waiting",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020023,
        hero_id: Some(1012),
        source_row: 39,
        name_key: "UI.Emotion_Gideon_Emote_Taunt_PraiseMe_T1",
        gained_type: EmotionGainedType::Default,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020024,
        hero_id: Some(1006),
        source_row: 40,
        name_key: "UI.Emotion_Grux_Emote_Master_BattleCry_T3",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020025,
        hero_id: Some(1042),
        source_row: 41,
        name_key: "UI.Emotion_Maco_Emote_Greet_Montage",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020026,
        hero_id: Some(1034),
        source_row: 42,
        name_key: "UI.Emotion_Riktor_Emote_Waiting",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020027,
        hero_id: Some(1009),
        source_row: 43,
        name_key: "UI.Emotion_Sparrow_Emote_Taunt_KickUpDust_M2",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020028,
        hero_id: Some(1038),
        source_row: 44,
        name_key: "UI.Emotion_Yin_Emote_SquashBug",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020029,
        hero_id: Some(1019),
        source_row: 53,
        name_key: "UI.Emotion_Belica_Emote_Salute",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020030,
        hero_id: Some(1024),
        source_row: 54,
        name_key: "UI.Emotion_Boris_Emote_Roar",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020031,
        hero_id: Some(1014),
        source_row: 55,
        name_key: "UI.Emotion_Shinbi_Emote_HappyClap",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3020032,
        hero_id: Some(1007),
        source_row: 56,
        name_key: "UI.Emotion_Steel_Emote_Taunt_Bow_T1",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Rare,
        is_base: false,
    },
    Emotion {
        id: 3030001,
        hero_id: Some(1016),
        source_row: 57,
        name_key: "UI.Emotion_Aurora_Emote_Minion_Kick",
        gained_type: EmotionGainedType::Purchase,
        emotion_type: EmotionType::Emotion,
        grade: ItemGrade::Epic,
        is_base: false,
    },
];

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CatalogError {
    UnknownHero(i32),
    UnknownSkin(i32),
    UnknownEmotion(i32),
    SkinHeroMismatch {
        hero_id: i32,
        skin_id: i32,
        actual_hero_id: i32,
    },
    EmotionHeroMismatch {
        hero_id: i32,
        emotion_id: i32,
        actual_hero_id: i32,
    },
    InvalidCatalog(&'static str),
}

impl Display for CatalogError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            CatalogError::UnknownHero(id) => write!(formatter, "unknown hero {id}"),
            CatalogError::UnknownSkin(id) => write!(formatter, "unknown or editor-only skin {id}"),
            CatalogError::UnknownEmotion(id) => write!(formatter, "unknown emotion {id}"),
            CatalogError::SkinHeroMismatch {
                hero_id,
                skin_id,
                actual_hero_id,
            } => write!(
                formatter,
                "skin {skin_id} belongs to hero {actual_hero_id}, not {hero_id}"
            ),
            CatalogError::EmotionHeroMismatch {
                hero_id,
                emotion_id,
                actual_hero_id,
            } => write!(
                formatter,
                "emotion {emotion_id} belongs to hero {actual_hero_id}, not {hero_id}"
            ),
            CatalogError::InvalidCatalog(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for CatalogError {}

pub fn hero(id: i32) -> Option<&'static Hero> {
    HEROES
        .binary_search_by_key(&id, |entry| entry.id)
        .ok()
        .map(|index| &HEROES[index])
}

pub fn skin(id: i32) -> Option<&'static Skin> {
    SKINS
        .binary_search_by_key(&id, |entry| entry.id)
        .ok()
        .map(|index| &SKINS[index])
}

pub fn emotion(id: i32) -> Option<&'static Emotion> {
    EMOTIONS
        .binary_search_by_key(&id, |entry| entry.id)
        .ok()
        .map(|index| &EMOTIONS[index])
}

pub fn skins_for_hero(hero_id: i32) -> Result<Vec<&'static Skin>, CatalogError> {
    hero(hero_id).ok_or(CatalogError::UnknownHero(hero_id))?;
    Ok(SKINS
        .iter()
        .filter(|entry| entry.hero_id == hero_id)
        .collect())
}

pub fn emotions_for_hero(hero_id: i32) -> Result<Vec<&'static Emotion>, CatalogError> {
    hero(hero_id).ok_or(CatalogError::UnknownHero(hero_id))?;
    Ok(EMOTIONS
        .iter()
        .filter(|entry| entry.hero_id.is_none() || entry.hero_id == Some(hero_id))
        .collect())
}

pub fn validate_skin(hero_id: i32, skin_id: i32) -> Result<&'static Skin, CatalogError> {
    hero(hero_id).ok_or(CatalogError::UnknownHero(hero_id))?;
    let entry = skin(skin_id).ok_or(CatalogError::UnknownSkin(skin_id))?;
    if entry.hero_id != hero_id {
        return Err(CatalogError::SkinHeroMismatch {
            hero_id,
            skin_id,
            actual_hero_id: entry.hero_id,
        });
    }
    Ok(entry)
}

pub fn resolve_skin_request(
    hero_id: i32,
    requested_skin_id: i32,
) -> Result<&'static Skin, CatalogError> {
    let selected_hero = hero(hero_id).ok_or(CatalogError::UnknownHero(hero_id))?;
    let skin_id = if requested_skin_id == 0 {
        selected_hero.base_skin_id
    } else {
        requested_skin_id
    };
    validate_skin(hero_id, skin_id)
}

pub fn validate_emotion(hero_id: i32, emotion_id: i32) -> Result<&'static Emotion, CatalogError> {
    hero(hero_id).ok_or(CatalogError::UnknownHero(hero_id))?;
    let entry = emotion(emotion_id).ok_or(CatalogError::UnknownEmotion(emotion_id))?;
    if let Some(actual_hero_id) = entry.hero_id {
        if actual_hero_id != hero_id {
            return Err(CatalogError::EmotionHeroMismatch {
                hero_id,
                emotion_id,
                actual_hero_id,
            });
        }
    }
    Ok(entry)
}

pub fn validate_emotion_loadout(hero_id: i32, emotion_ids: &[i32]) -> Result<(), CatalogError> {
    for &emotion_id in emotion_ids {
        validate_emotion(hero_id, emotion_id)?;
    }
    Ok(())
}

pub fn validate_catalog() -> Result<(), CatalogError> {
    if HEROES.len() != 41 || SKINS.len() != 227 || EMOTIONS.len() != 58 {
        return Err(CatalogError::InvalidCatalog("unexpected catalog counts"));
    }
    for pair in HEROES.windows(2) {
        if pair[0].id >= pair[1].id {
            return Err(CatalogError::InvalidCatalog(
                "hero IDs are not strictly increasing",
            ));
        }
    }
    for pair in SKINS.windows(2) {
        if pair[0].id >= pair[1].id {
            return Err(CatalogError::InvalidCatalog(
                "skin IDs are not strictly increasing",
            ));
        }
    }
    for pair in EMOTIONS.windows(2) {
        if pair[0].id >= pair[1].id {
            return Err(CatalogError::InvalidCatalog(
                "emotion IDs are not strictly increasing",
            ));
        }
    }
    for selected_hero in &HEROES {
        let base = validate_skin(selected_hero.id, selected_hero.base_skin_id)?;
        if base.pawn_class != selected_hero.class_name {
            return Err(CatalogError::InvalidCatalog(
                "base skin pawn class mismatch",
            ));
        }
        for entry in SKINS
            .iter()
            .filter(|entry| entry.hero_id == selected_hero.id)
        {
            if entry.id != selected_hero.base_skin_id
                && entry.pawn_class == selected_hero.class_name
            {
                return Err(CatalogError::InvalidCatalog(
                    "non-base skin uses the base pawn class",
                ));
            }
        }
    }
    for entry in &EMOTIONS {
        if let Some(hero_id) = entry.hero_id {
            hero(hero_id).ok_or(CatalogError::InvalidCatalog("emotion has unknown hero"))?;
        }
    }
    if EMOTIONS.iter().filter(|entry| entry.is_base).count() != 8 {
        return Err(CatalogError::InvalidCatalog(
            "unexpected base emotion count",
        ));
    }
    Ok(())
}

pub fn hero_info_json() -> String {
    let mut output = String::from("[");
    for (index, entry) in HEROES.iter().enumerate() {
        if index != 0 {
            output.push(',');
        }
        output.push_str(&format!("[{},0,0,0]", entry.id));
    }
    output.push(']');
    output
}

fn pair_info_json(ids: impl Iterator<Item = i32>) -> String {
    let mut output = String::from("[");
    for (index, id) in ids.enumerate() {
        if index != 0 {
            output.push(',');
        }
        output.push_str(&format!("[{id},{}]", TRANSPORT_EXPIRY_UNIX_SECONDS));
    }
    output.push(']');
    output
}

pub fn skin_info_json() -> String {
    pair_info_json(SKINS.iter().map(|entry| entry.id))
}

pub fn emotion_info_json() -> String {
    pair_info_json(EMOTIONS.iter().map(|entry| entry.id))
}

fn id_list(ids: &[i32]) -> String {
    let mut output = String::from("[");
    for (index, id) in ids.iter().enumerate() {
        if index != 0 {
            output.push(',');
        }
        output.push_str(&id.to_string());
    }
    output.push(']');
    output
}

pub fn lobby_inven_info_json(
    ack: i64,
    hero_id: i32,
    requested_skin_id: i32,
) -> Result<String, CatalogError> {
    let selected_skin = resolve_skin_request(hero_id, requested_skin_id)?;
    Ok(format!(
        "{{\"Protocol\":\"lobby_inven_info\",\"ack\":{ack},\"s_result\":true,\"hero_id\":{hero_id},\"equip_info\":\"[{}]\",\"hero_info\":{},\"skin_info\":{},\"emotion_info\":{},\"emblem_info\":[]}}",
        selected_skin.id,
        hero_info_json(),
        skin_info_json(),
        emotion_info_json()
    ))
}

pub fn lobby_inven_change_equip_json(
    ack: i64,
    hero_id: i32,
    requested_skin_id: i32,
) -> Result<String, CatalogError> {
    let selected_skin = resolve_skin_request(hero_id, requested_skin_id)?;
    Ok(format!(
        "{{\"Protocol\":\"lobby_inven_change_equip\",\"ack\":{ack},\"s_result\":true,\"hero_id\":{hero_id},\"equip_info\":\"[{}]\"}}",
        selected_skin.id
    ))
}

pub fn skin_equip_not_json(hero_id: i32, requested_skin_id: i32) -> Result<String, CatalogError> {
    let selected_skin = resolve_skin_request(hero_id, requested_skin_id)?;
    Ok(format!(
        "{{\"Protocol\":\"user_equip_not\",\"s_result\":true,\"hero_id\":{hero_id},\"equip_info\":\"[{}]\"}}",
        selected_skin.id
    ))
}

pub fn emotion_change_equip_request_json(
    hero_id: i32,
    emotion_ids: &[i32],
) -> Result<String, CatalogError> {
    validate_emotion_loadout(hero_id, emotion_ids)?;
    Ok(format!(
        "{{\"Protocol\":\"emotion_change_equip\",\"hero_id\":{hero_id},\"equip_info\":{}}}",
        id_list(emotion_ids)
    ))
}

pub fn user_equip_not_json(hero_id: i32, emotion_ids: &[i32]) -> Result<String, CatalogError> {
    validate_emotion_loadout(hero_id, emotion_ids)?;
    Ok(format!(
        "{{\"Protocol\":\"user_equip_not\",\"s_result\":true,\"emotion_equip_info\":[{{\"hero_id\":{hero_id},\"equip_info\":\"{}\"}}]}}",
        id_list(emotion_ids)
    ))
}
