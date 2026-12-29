#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeroClass {
    pub hero_id: u32,
    pub base_skin_id: u32,
    pub package_path: &'static str,
    pub class_name: &'static str,
}

impl HeroClass {
    pub fn class_path(&self) -> String {
        format!("{}.{}", self.package_path, self.class_name)
    }
}

pub const HERO_CLASSES: [HeroClass; 41] = [
    HeroClass {
        hero_id: 1001,
        base_skin_id: 1001001,
        package_path: "/Game/InGame/Heroes/Hero_Murdock",
        class_name: "Hero_Murdock_C",
    },
    HeroClass {
        hero_id: 1002,
        base_skin_id: 1002001,
        package_path: "/Game/InGame/Heroes/Hero_Twinblast",
        class_name: "Hero_Twinblast_C",
    },
    HeroClass {
        hero_id: 1003,
        base_skin_id: 1003001,
        package_path: "/Game/InGame/Heroes/Hero_Muriel",
        class_name: "Hero_Muriel_C",
    },
    HeroClass {
        hero_id: 1004,
        base_skin_id: 1004001,
        package_path: "/Game/InGame/Heroes/Hero_Rampage",
        class_name: "Hero_Rampage_C",
    },
    HeroClass {
        hero_id: 1005,
        base_skin_id: 1005001,
        package_path: "/Game/InGame/Heroes/Hero_Kallari",
        class_name: "Hero_Kallari_C",
    },
    HeroClass {
        hero_id: 1006,
        base_skin_id: 1006001,
        package_path: "/Game/InGame/Heroes/Hero_Grux",
        class_name: "Hero_Grux_C",
    },
    HeroClass {
        hero_id: 1007,
        base_skin_id: 1007001,
        package_path: "/Game/InGame/Heroes/Hero_Steel",
        class_name: "Hero_Steel_C",
    },
    HeroClass {
        hero_id: 1009,
        base_skin_id: 1009001,
        package_path: "/Game/InGame/Heroes/Hero_Sparrow",
        class_name: "Hero_Sparrow_C",
    },
    HeroClass {
        hero_id: 1010,
        base_skin_id: 1010001,
        package_path: "/Game/InGame/Heroes/Hero_Sevarog",
        class_name: "Hero_Sevarog_C",
    },
    HeroClass {
        hero_id: 1011,
        base_skin_id: 1011001,
        package_path: "/Game/InGame/Heroes/Hero_Kwang",
        class_name: "Hero_Kwang_C",
    },
    HeroClass {
        hero_id: 1012,
        base_skin_id: 1012001,
        package_path: "/Game/InGame/Heroes/Hero_Gideon",
        class_name: "Hero_Gideon_C",
    },
    HeroClass {
        hero_id: 1013,
        base_skin_id: 1013001,
        package_path: "/Game/InGame/Heroes/Hero_TheFey",
        class_name: "Hero_TheFey_C",
    },
    HeroClass {
        hero_id: 1014,
        base_skin_id: 1014001,
        package_path: "/Game/InGame/Heroes/Hero_Shinbi",
        class_name: "Hero_Shinbi_C",
    },
    HeroClass {
        hero_id: 1015,
        base_skin_id: 1015001,
        package_path: "/Game/InGame/Heroes/Hero_Revenant",
        class_name: "Hero_Revenant_C",
    },
    HeroClass {
        hero_id: 1016,
        base_skin_id: 1016001,
        package_path: "/Game/InGame/Heroes/Hero_Aurora",
        class_name: "Hero_Aurora_C",
    },
    HeroClass {
        hero_id: 1017,
        base_skin_id: 1017001,
        package_path: "/Game/InGame/Heroes/Hero_Phase",
        class_name: "Hero_Phase_C",
    },
    HeroClass {
        hero_id: 1018,
        base_skin_id: 1018001,
        package_path: "/Game/InGame/Heroes/Hero_Adele",
        class_name: "Hero_Adele_C",
    },
    HeroClass {
        hero_id: 1019,
        base_skin_id: 1019001,
        package_path: "/Game/InGame/Heroes/Hero_Belica",
        class_name: "Hero_Belica_C",
    },
    HeroClass {
        hero_id: 1020,
        base_skin_id: 1020001,
        package_path: "/Game/InGame/Heroes/Hero_FengMao",
        class_name: "Hero_FengMao_C",
    },
    HeroClass {
        hero_id: 1021,
        base_skin_id: 1021001,
        package_path: "/Game/InGame/Heroes/Hero_Grim",
        class_name: "Hero_Grim_C",
    },
    HeroClass {
        hero_id: 1022,
        base_skin_id: 1022001,
        package_path: "/Game/InGame/Heroes/Hero_Howitzer",
        class_name: "Hero_Howitzer_C",
    },
    HeroClass {
        hero_id: 1023,
        base_skin_id: 1023001,
        package_path: "/Game/InGame/Heroes/Hero_Khaimera",
        class_name: "Hero_Khaimera_C",
    },
    HeroClass {
        hero_id: 1024,
        base_skin_id: 1024001,
        package_path: "/Game/InGame/Heroes/Hero_Boris",
        class_name: "Hero_Boris_C",
    },
    HeroClass {
        hero_id: 1025,
        base_skin_id: 1025001,
        package_path: "/Game/InGame/Heroes/Hero_Narbash",
        class_name: "Hero_Narbash_C",
    },
    HeroClass {
        hero_id: 1026,
        base_skin_id: 1026001,
        package_path: "/Game/InGame/Heroes/Hero_Gadget",
        class_name: "Hero_Gadget_C",
    },
    HeroClass {
        hero_id: 1027,
        base_skin_id: 1027001,
        package_path: "/Game/InGame/Heroes/Hero_Countess",
        class_name: "Hero_Countess_C",
    },
    HeroClass {
        hero_id: 1028,
        base_skin_id: 1028001,
        package_path: "/Game/InGame/Heroes/Hero_Serath",
        class_name: "Hero_Serath_C",
    },
    HeroClass {
        hero_id: 1029,
        base_skin_id: 1029001,
        package_path: "/Game/InGame/Heroes/Hero_Greystone",
        class_name: "Hero_Greystone_C",
    },
    HeroClass {
        hero_id: 1030,
        base_skin_id: 1030001,
        package_path: "/Game/InGame/Heroes/Hero_Zena",
        class_name: "Hero_Zena_C",
    },
    HeroClass {
        hero_id: 1031,
        base_skin_id: 1031001,
        package_path: "/Game/InGame/Heroes/Hero_Dekker",
        class_name: "Hero_Dekker_C",
    },
    HeroClass {
        hero_id: 1032,
        base_skin_id: 1032001,
        package_path: "/Game/InGame/Heroes/Hero_Drongo",
        class_name: "Hero_Drongo_C",
    },
    HeroClass {
        hero_id: 1033,
        base_skin_id: 1033001,
        package_path: "/Game/InGame/Heroes/Hero_Wraith",
        class_name: "Hero_Wraith_C",
    },
    HeroClass {
        hero_id: 1034,
        base_skin_id: 1034001,
        package_path: "/Game/InGame/Heroes/Hero_Riktor",
        class_name: "Hero_Riktor_C",
    },
    HeroClass {
        hero_id: 1035,
        base_skin_id: 1035001,
        package_path: "/Game/InGame/Heroes/Hero_Morigesh",
        class_name: "Hero_Morigesh_C",
    },
    HeroClass {
        hero_id: 1036,
        base_skin_id: 1036001,
        package_path: "/Game/InGame/Heroes/Hero_Wukong",
        class_name: "Hero_Wukong_C",
    },
    HeroClass {
        hero_id: 1037,
        base_skin_id: 1037001,
        package_path: "/Game/InGame/Heroes/Hero_Iggy",
        class_name: "Hero_Iggy_C",
    },
    HeroClass {
        hero_id: 1038,
        base_skin_id: 1038001,
        package_path: "/Game/InGame/Heroes/Hero_Yin",
        class_name: "Hero_Yin_C",
    },
    HeroClass {
        hero_id: 1040,
        base_skin_id: 1040001,
        package_path: "/Game/InGame/Heroes/Hero_Crunch",
        class_name: "Hero_Crunch_C",
    },
    HeroClass {
        hero_id: 1041,
        base_skin_id: 1041001,
        package_path: "/Game/InGame/Heroes/Hero_Terra",
        class_name: "Hero_Terra_C",
    },
    HeroClass {
        hero_id: 1042,
        base_skin_id: 1042001,
        package_path: "/Game/InGame/Heroes/Hero_Maco",
        class_name: "Hero_Maco_C",
    },
    HeroClass {
        hero_id: 1043,
        base_skin_id: 1043001,
        package_path: "/Game/InGame/Heroes/Hero_Marty",
        class_name: "Hero_Marty_C",
    },
];

pub fn hero_class(hero_id: u32) -> Option<&'static HeroClass> {
    HERO_CLASSES.iter().find(|hero| hero.hero_id == hero_id)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalHeroNetGuids {
    pub class: u32,
    pub package: u32,
}

pub fn local_hero_net_guids(hero_id: u32) -> Option<LocalHeroNetGuids> {
    hero_class(hero_id)?;
    if hero_id == 1002 {
        return Some(LocalHeroNetGuids {
            class: 23,
            package: 25,
        });
    }
    let ordinal = HERO_CLASSES
        .iter()
        .filter(|hero| hero.hero_id != 1002)
        .position(|hero| hero.hero_id == hero_id)? as u32;
    Some(LocalHeroNetGuids {
        class: 27 + ordinal * 4,
        package: 29 + ordinal * 4,
    })
}

pub fn hero_class_by_local_net_guids(class: u32, package: u32) -> Option<&'static HeroClass> {
    HERO_CLASSES.iter().find(|hero| {
        local_hero_net_guids(hero.hero_id)
            .is_some_and(|guids| guids.class == class && guids.package == package)
    })
}

pub fn hero_class_for_selection(hero_id: u32, skin_id: u32) -> Option<&'static HeroClass> {
    HERO_CLASSES
        .iter()
        .find(|hero| hero.hero_id == hero_id && hero.base_skin_id == skin_id)
}
