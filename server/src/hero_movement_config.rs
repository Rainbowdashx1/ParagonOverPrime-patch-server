#![forbid(unsafe_code)]

use crate::hero_classes::hero_class;
use crate::replicated_movement::{ReplicatedMovementCodec, RotationLevel, VectorLevel};

pub const HERO_LOCATION_QUANTIZATION_RAW: u8 = 0;
pub const HERO_VELOCITY_QUANTIZATION_RAW: u8 = 0;
pub const HERO_ROTATION_QUANTIZATION_RAW: u8 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeroMovementConfig {
    pub location_level: VectorLevel,
    pub velocity_level: VectorLevel,
    pub rotation_level: RotationLevel,
}

pub const SHARED_HERO_MOVEMENT_CONFIG: HeroMovementConfig = HeroMovementConfig {
    location_level: VectorLevel::Level0,
    velocity_level: VectorLevel::Level0,
    rotation_level: RotationLevel::BYTE,
};

pub const SHARED_HERO_REPLICATED_MOVEMENT_CODEC: ReplicatedMovementCodec =
    ReplicatedMovementCodec::new(
        VectorLevel::Level0,
        VectorLevel::Level0,
        RotationLevel::BYTE,
    );

pub fn hero_movement_config(hero_id: u32) -> Option<HeroMovementConfig> {
    hero_class(hero_id)?;
    Some(SHARED_HERO_MOVEMENT_CONFIG)
}

pub fn hero_replicated_movement_codec(hero_id: u32) -> Option<ReplicatedMovementCodec> {
    hero_class(hero_id)?;
    Some(SHARED_HERO_REPLICATED_MOVEMENT_CODEC)
}
