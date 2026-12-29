#![forbid(unsafe_code)]

use crate::spawn::{CharacterData, Vec3};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeroCollisionMetadata {
    pub hero_id: u32,
    pub capsule_radius: f32,
    pub capsule_half_height: f32,
}

pub const DEFAULT_RELATIVE_CAPSULE_SCALE: Vec3 = Vec3::new(1.0, 1.0, 1.0);

pub const HERO_COLLISION_METADATA: [HeroCollisionMetadata; 41] = [
    HeroCollisionMetadata {
        hero_id: 1001,
        capsule_radius: 42.0,
        capsule_half_height: 96.0,
    },
    HeroCollisionMetadata {
        hero_id: 1002,
        capsule_radius: 42.0,
        capsule_half_height: 96.0,
    },
    HeroCollisionMetadata {
        hero_id: 1003,
        capsule_radius: 35.0,
        capsule_half_height: 99.0,
    },
    HeroCollisionMetadata {
        hero_id: 1004,
        capsule_radius: 70.0,
        capsule_half_height: 96.0,
    },
    HeroCollisionMetadata {
        hero_id: 1005,
        capsule_radius: 35.0,
        capsule_half_height: 96.0,
    },
    HeroCollisionMetadata {
        hero_id: 1006,
        capsule_radius: 54.225006,
        capsule_half_height: 98.769066,
    },
    HeroCollisionMetadata {
        hero_id: 1007,
        capsule_radius: 62.300358,
        capsule_half_height: 113.859535,
    },
    HeroCollisionMetadata {
        hero_id: 1009,
        capsule_radius: 32.0,
        capsule_half_height: 96.0,
    },
    HeroCollisionMetadata {
        hero_id: 1010,
        capsule_radius: 43.0,
        capsule_half_height: 125.06655,
    },
    HeroCollisionMetadata {
        hero_id: 1011,
        capsule_radius: 32.0,
        capsule_half_height: 96.0,
    },
    HeroCollisionMetadata {
        hero_id: 1012,
        capsule_radius: 35.0,
        capsule_half_height: 92.5,
    },
    HeroCollisionMetadata {
        hero_id: 1013,
        capsule_radius: 35.0,
        capsule_half_height: 82.0,
    },
    HeroCollisionMetadata {
        hero_id: 1014,
        capsule_radius: 36.7338,
        capsule_half_height: 87.23128,
    },
    HeroCollisionMetadata {
        hero_id: 1015,
        capsule_radius: 42.0,
        capsule_half_height: 104.0,
    },
    HeroCollisionMetadata {
        hero_id: 1016,
        capsule_radius: 32.0,
        capsule_half_height: 96.0,
    },
    HeroCollisionMetadata {
        hero_id: 1017,
        capsule_radius: 32.0,
        capsule_half_height: 96.0,
    },
    HeroCollisionMetadata {
        hero_id: 1018,
        capsule_radius: 42.0,
        capsule_half_height: 87.0,
    },
    HeroCollisionMetadata {
        hero_id: 1019,
        capsule_radius: 32.0,
        capsule_half_height: 96.0,
    },
    HeroCollisionMetadata {
        hero_id: 1020,
        capsule_radius: 42.0,
        capsule_half_height: 96.0,
    },
    HeroCollisionMetadata {
        hero_id: 1021,
        capsule_radius: 62.300358,
        capsule_half_height: 113.859535,
    },
    HeroCollisionMetadata {
        hero_id: 1022,
        capsule_radius: 70.0,
        capsule_half_height: 96.0,
    },
    HeroCollisionMetadata {
        hero_id: 1023,
        capsule_radius: 42.0,
        capsule_half_height: 96.0,
    },
    HeroCollisionMetadata {
        hero_id: 1024,
        capsule_radius: 55.0,
        capsule_half_height: 116.5,
    },
    HeroCollisionMetadata {
        hero_id: 1025,
        capsule_radius: 42.0,
        capsule_half_height: 96.0,
    },
    HeroCollisionMetadata {
        hero_id: 1026,
        capsule_radius: 32.0,
        capsule_half_height: 96.0,
    },
    HeroCollisionMetadata {
        hero_id: 1027,
        capsule_radius: 32.0,
        capsule_half_height: 96.0,
    },
    HeroCollisionMetadata {
        hero_id: 1028,
        capsule_radius: 42.0,
        capsule_half_height: 96.0,
    },
    HeroCollisionMetadata {
        hero_id: 1029,
        capsule_radius: 40.0,
        capsule_half_height: 99.0,
    },
    HeroCollisionMetadata {
        hero_id: 1030,
        capsule_radius: 42.0,
        capsule_half_height: 96.0,
    },
    HeroCollisionMetadata {
        hero_id: 1031,
        capsule_radius: 42.0,
        capsule_half_height: 96.0,
    },
    HeroCollisionMetadata {
        hero_id: 1032,
        capsule_radius: 42.0,
        capsule_half_height: 96.0,
    },
    HeroCollisionMetadata {
        hero_id: 1033,
        capsule_radius: 42.0,
        capsule_half_height: 96.0,
    },
    HeroCollisionMetadata {
        hero_id: 1034,
        capsule_radius: 52.0,
        capsule_half_height: 115.0,
    },
    HeroCollisionMetadata {
        hero_id: 1035,
        capsule_radius: 38.0,
        capsule_half_height: 90.0,
    },
    HeroCollisionMetadata {
        hero_id: 1036,
        capsule_radius: 42.0,
        capsule_half_height: 96.0,
    },
    HeroCollisionMetadata {
        hero_id: 1037,
        capsule_radius: 42.0,
        capsule_half_height: 85.0,
    },
    HeroCollisionMetadata {
        hero_id: 1038,
        capsule_radius: 36.0,
        capsule_half_height: 87.0,
    },
    HeroCollisionMetadata {
        hero_id: 1040,
        capsule_radius: 52.0,
        capsule_half_height: 115.0,
    },
    HeroCollisionMetadata {
        hero_id: 1041,
        capsule_radius: 42.0,
        capsule_half_height: 105.6,
    },
    HeroCollisionMetadata {
        hero_id: 1042,
        capsule_radius: 32.0,
        capsule_half_height: 82.0,
    },
    HeroCollisionMetadata {
        hero_id: 1043,
        capsule_radius: 35.0,
        capsule_half_height: 96.0,
    },
];

pub fn hero_collision_metadata(hero_id: u32) -> Option<&'static HeroCollisionMetadata> {
    HERO_COLLISION_METADATA
        .iter()
        .find(|metadata| metadata.hero_id == hero_id)
}

pub fn hero_character_data(hero_id: u32, capsule_scale: Vec3) -> Option<CharacterData> {
    hero_collision_metadata(hero_id).map(|metadata| CharacterData {
        capsule_scale,
        capsule_radius: metadata.capsule_radius,
        capsule_half_height: metadata.capsule_half_height,
    })
}

/// Para un root recién registrado con transform de identidad y sin cambios runtime.
/// En ajustes posteriores, usar `hero_character_data` con el
/// `ComponentToWorld.Scale3D` actual del personaje.
pub fn default_hero_character_data(hero_id: u32) -> Option<CharacterData> {
    hero_character_data(hero_id, DEFAULT_RELATIVE_CAPSULE_SCALE)
}
