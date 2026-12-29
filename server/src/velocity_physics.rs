#![forbid(unsafe_code)]

use std::fmt;

pub const MIN_TICK_TIME: f32 = f32::from_bits(0x3586_37bd);
pub const SMALL_NUMBER: f32 = f32::from_bits(0x38d1_b717);
pub const KINDA_SMALL_NUMBER: f32 = f32::from_bits(0x322b_cc77);
pub const OVER_VELOCITY_PERCENT: f32 = f32::from_bits(0x3f81_47ae);
pub const MIN_BRAKING_SUB_STEP_TIME: f32 = f32::from_bits(0x3c5a_740e);
pub const MAX_BRAKING_SUB_STEP_TIME: f32 = f32::from_bits(0x3d4c_cccd);
pub const BRAKE_TO_STOP_VELOCITY_SQUARED: f32 = f32::from_bits(0x42c8_0000);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VelocityPhysicsError {
    MissingRsqrtSeed,
    MissingBrakingConfig,
    MissingSeparateBrakingFriction,
    UnsupportedRequestedMove,
    UnsupportedForceMaxAcceleration,
    UnsupportedPostVelocityUpdate,
}

impl fmt::Display for VelocityPhysicsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingRsqrtSeed => {
                formatter.write_str("velocity operation requires an RSQRTSS seed")
            }
            Self::MissingBrakingConfig => {
                formatter.write_str("velocity braking requires real component settings")
            }
            Self::MissingSeparateBrakingFriction => {
                formatter.write_str("separate braking friction is enabled but its value is absent")
            }
            Self::UnsupportedRequestedMove => {
                formatter.write_str("requested-move CalcVelocity route is not implemented")
            }
            Self::UnsupportedForceMaxAcceleration => {
                formatter.write_str("force-max-acceleration CalcVelocity route is not implemented")
            }
            Self::UnsupportedPostVelocityUpdate => {
                formatter.write_str("post CalcVelocity virtual +0xb10 is not implemented")
            }
        }
    }
}

impl std::error::Error for VelocityPhysicsError {}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CalcVelocityGate {
    pub component_active: bool,
    pub has_anim_root_motion: bool,
    pub delta_time: f32,
    pub owner_present: bool,
    pub owner_byte_f0: u8,
    pub component_byte_389: i8,
}

pub fn calc_velocity_skipped(gate: CalcVelocityGate) -> bool {
    !gate.component_active
        || gate.has_anim_root_motion
        || !comiss_at_least(gate.delta_time, MIN_TICK_TIME)
        || (gate.owner_present && gate.owner_byte_f0 == 1 && gate.component_byte_389 >= 0)
}

pub fn clamp_friction(friction: f32) -> f32 {
    sse_max(friction, 0.0)
}

pub const fn min_analog_speed(movement_mode: u8, configured_speed: f32) -> f32 {
    if matches!(movement_mode, 1 | 2 | 3) {
        configured_speed
    } else {
        0.0
    }
}

pub fn effective_max_speed(
    max_speed: f32,
    analogue_input: f32,
    minimum_analogue_speed: f32,
    requested_speed: f32,
) -> (f32, f32) {
    let integration_limit = sse_max(max_speed * analogue_input, minimum_analogue_speed);
    let effective_limit = sse_max(integration_limit, requested_speed);
    (integration_limit, effective_limit)
}

pub fn is_exceeding_max_speed(velocity: [f32; 3], max_speed: f32) -> bool {
    let clamped_max = sse_max(max_speed, 0.0);
    let threshold = clamped_max * clamped_max * OVER_VELOCITY_PERCENT;
    threshold < squared_magnitude(velocity)
}

pub fn acceleration_is_zero(acceleration: [f32; 3]) -> bool {
    acceleration
        .iter()
        .all(|component| ucomiss_equal_or_unordered(0.0, *component))
}

pub fn safe_normal(
    vector: [f32; 3],
    rsqrt_seed: Option<f32>,
) -> Result<[f32; 3], VelocityPhysicsError> {
    safe_normal_with_seed(vector, rsqrt_seed)
}

pub fn friction_velocity(
    velocity: [f32; 3],
    acceleration: [f32; 3],
    delta_time: f32,
    friction: f32,
    rsqrt_seed: Option<f32>,
) -> Result<[f32; 3], VelocityPhysicsError> {
    let direction = safe_normal_with_seed(acceleration, rsqrt_seed)?;
    let speed = squared_magnitude(velocity).sqrt();
    let factor = sse_min(delta_time * friction, 1.0);
    Ok([
        velocity[0] - (velocity[0] - direction[0] * speed) * factor,
        velocity[1] - (velocity[1] - direction[1] * speed) * factor,
        velocity[2] - (velocity[2] - direction[2] * speed) * factor,
    ])
}

pub fn apply_fluid_braking(
    velocity: [f32; 3],
    delta_time: f32,
    friction: f32,
    fluid: bool,
) -> [f32; 3] {
    if !fluid {
        return velocity;
    }
    let remaining = 1.0 - sse_min(delta_time * friction, 1.0);
    velocity.map(|component| remaining * component)
}

pub fn recover_overmax_after_braking(
    was_exceeding: bool,
    old_velocity: [f32; 3],
    braked_velocity: [f32; 3],
    acceleration: [f32; 3],
    max_speed: f32,
    rsqrt_seed: Option<f32>,
) -> Result<[f32; 3], VelocityPhysicsError> {
    if !was_exceeding || comiss_at_least(squared_magnitude(braked_velocity), max_speed * max_speed)
    {
        return Ok(braked_velocity);
    }
    let acceleration_alignment = old_velocity[1] * acceleration[1]
        + old_velocity[0] * acceleration[0]
        + old_velocity[2] * acceleration[2];
    if !(acceleration_alignment > 0.0) {
        return Ok(braked_velocity);
    }
    Ok(safe_normal_with_seed(old_velocity, rsqrt_seed)?.map(|component| component * max_speed))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VelocityIntegration {
    pub velocity: [f32; 3],
    pub max_speed: f32,
}

pub fn integrate_velocity(
    velocity: [f32; 3],
    acceleration: [f32; 3],
    delta_time: f32,
    max_speed: f32,
    currently_exceeding: bool,
    rsqrt_seed: Option<f32>,
) -> Result<VelocityIntegration, VelocityPhysicsError> {
    let new_max_speed = if currently_exceeding {
        squared_magnitude(velocity).sqrt()
    } else {
        max_speed
    };
    let integrated = [
        delta_time * acceleration[0] + velocity[0],
        acceleration[1] * delta_time + velocity[1],
        acceleration[2] * delta_time + velocity[2],
    ];
    Ok(VelocityIntegration {
        velocity: clamp_velocity_to_max_size(integrated, new_max_speed, rsqrt_seed)?,
        max_speed: new_max_speed,
    })
}

pub fn clamp_velocity_to_max_size(
    velocity: [f32; 3],
    max_speed: f32,
    rsqrt_seed: Option<f32>,
) -> Result<[f32; 3], VelocityPhysicsError> {
    if !comiss_at_least(max_speed, SMALL_NUMBER) {
        return Ok([0.0; 3]);
    }
    let magnitude = squared_magnitude(velocity);
    if !(magnitude > max_speed * max_speed) {
        return Ok(velocity);
    }
    let seed = rsqrt_seed.ok_or(VelocityPhysicsError::MissingRsqrtSeed)?;
    let scale = refined_rsqrt(magnitude, seed) * max_speed;
    Ok(velocity.map(|component| component * scale))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VelocityBrakingSettings {
    pub braking_friction_factor: f32,
    pub braking_sub_step_time: f32,
}

pub fn apply_velocity_braking(
    mut velocity: [f32; 3],
    delta_time: f32,
    friction: f32,
    braking_deceleration: f32,
    component_active: bool,
    has_anim_root_motion: bool,
    settings: Option<VelocityBrakingSettings>,
    rsqrt_seed: Option<f32>,
) -> Result<[f32; 3], VelocityPhysicsError> {
    if acceleration_is_zero(velocity)
        || !component_active
        || has_anim_root_motion
        || !comiss_at_least(delta_time, MIN_TICK_TIME)
    {
        return Ok(velocity);
    }
    let settings = settings.ok_or(VelocityPhysicsError::MissingBrakingConfig)?;
    let braking_deceleration = sse_max(braking_deceleration, 0.0);
    let friction_factor = sse_max(
        sse_max(settings.braking_friction_factor, 0.0) * friction,
        0.0,
    );
    let friction_zero = ucomiss_equal_or_unordered(friction_factor, 0.0);
    let deceleration_zero = ucomiss_equal_or_unordered(braking_deceleration, 0.0);
    if friction_zero && deceleration_zero {
        return Ok(velocity);
    }
    let sub_step = if !comiss_at_least(settings.braking_sub_step_time, MIN_BRAKING_SUB_STEP_TIME) {
        MIN_BRAKING_SUB_STEP_TIME
    } else {
        sse_min(settings.braking_sub_step_time, MAX_BRAKING_SUB_STEP_TIME)
    };
    let braking = if deceleration_zero {
        [0.0; 3]
    } else {
        let direction = safe_normal_with_seed(velocity, rsqrt_seed)?;
        let deceleration = -braking_deceleration;
        direction.map(|component| component * deceleration)
    };
    let negative_friction = f32::from_bits(friction_factor.to_bits() ^ 0x8000_0000);
    let old_velocity = velocity;
    let mut remaining = delta_time;
    loop {
        let step = if !(remaining > sub_step) || friction_zero {
            remaining
        } else {
            sse_min(remaining * 0.5, sub_step)
        };
        remaining -= step;
        velocity = [
            (velocity[0] * negative_friction + braking[0]) * step + velocity[0],
            (velocity[1] * negative_friction + braking[1]) * step + velocity[1],
            (velocity[2] * negative_friction + braking[2]) * step + velocity[2],
        ];
        let alignment = old_velocity[1] * velocity[1]
            + old_velocity[0] * velocity[0]
            + old_velocity[2] * velocity[2];
        if !(alignment > 0.0) {
            return Ok([0.0; 3]);
        }
        if !comiss_at_least(remaining, MIN_TICK_TIME) {
            break;
        }
    }
    let magnitude = squared_magnitude(velocity);
    if !(magnitude > SMALL_NUMBER)
        || (!deceleration_zero && !(magnitude > BRAKE_TO_STOP_VELOCITY_SQUARED))
    {
        return Ok([0.0; 3]);
    }
    Ok(velocity)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OpVelocityState {
    pub cancel_pending: bool,
    pub cancellation_counter: i32,
    pub cancellation_floor: i32,
    pub impulse_velocity: [f32; 3],
    pub impulse_remaining: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OpVelocityUpdate {
    pub velocity: [f32; 3],
    pub state: OpVelocityState,
}

pub fn op_calc_velocity_post(
    base_velocity: [f32; 3],
    delta_time: f32,
    mut state: OpVelocityState,
) -> OpVelocityUpdate {
    if state.cancel_pending {
        state.cancel_pending = false;
        return OpVelocityUpdate {
            velocity: [0.0; 3],
            state,
        };
    }
    let mut velocity = if state
        .cancellation_counter
        .wrapping_sub(state.cancellation_floor)
        > 0
    {
        [0.0; 3]
    } else {
        base_velocity
    };
    if state.impulse_remaining > 0.0 {
        let impulse_step = state
            .impulse_velocity
            .map(|component| component * delta_time);
        let consumed = squared_magnitude(impulse_step).sqrt();
        if !comiss_at_least(state.impulse_remaining, consumed) {
            let ratio = state.impulse_remaining / consumed;
            state.impulse_remaining = 0.0;
            velocity = [
                state.impulse_velocity[0] * ratio,
                ratio * state.impulse_velocity[1],
                ratio * state.impulse_velocity[2],
            ];
            state.cancel_pending = true;
        } else {
            state.impulse_remaining -= consumed;
            velocity = state.impulse_velocity;
        }
    }
    OpVelocityUpdate { velocity, state }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CalcVelocityRsqrtSeeds {
    pub friction_direction: Option<f32>,
    pub braking_direction: Option<f32>,
    pub recovery_direction: Option<f32>,
    pub integration_clamp: Option<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CalcVelocityInput {
    pub gate: CalcVelocityGate,
    pub requested_move_applied: bool,
    pub force_max_acceleration: bool,
    pub post_velocity_update: bool,
    pub velocity: [f32; 3],
    pub acceleration: [f32; 3],
    pub friction: f32,
    pub fluid: bool,
    pub braking_deceleration: f32,
    pub max_speed: f32,
    pub configured_min_analog_speed: f32,
    pub analogue_input: f32,
    pub movement_mode: u8,
    pub use_separate_braking_friction: bool,
    pub separate_braking_friction: Option<f32>,
    pub braking_settings: Option<VelocityBrakingSettings>,
    pub seeds: CalcVelocityRsqrtSeeds,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CalcVelocityOutput {
    pub velocity: [f32; 3],
    pub skipped: bool,
}

pub fn calc_velocity_unrequested(
    input: CalcVelocityInput,
) -> Result<CalcVelocityOutput, VelocityPhysicsError> {
    if calc_velocity_skipped(input.gate) {
        return Ok(CalcVelocityOutput {
            velocity: input.velocity,
            skipped: true,
        });
    }
    if input.requested_move_applied {
        return Err(VelocityPhysicsError::UnsupportedRequestedMove);
    }
    if input.force_max_acceleration {
        return Err(VelocityPhysicsError::UnsupportedForceMaxAcceleration);
    }
    if input.post_velocity_update {
        return Err(VelocityPhysicsError::UnsupportedPostVelocityUpdate);
    }

    let friction = clamp_friction(input.friction);
    let minimum_analogue = min_analog_speed(input.movement_mode, input.configured_min_analog_speed);
    let (integration_limit, effective_limit) =
        effective_max_speed(input.max_speed, input.analogue_input, minimum_analogue, 0.0);
    let zero_acceleration = acceleration_is_zero(input.acceleration);
    let was_exceeding = is_exceeding_max_speed(input.velocity, effective_limit);
    let mut velocity = if zero_acceleration || was_exceeding {
        let braking_friction = if input.use_separate_braking_friction {
            input
                .separate_braking_friction
                .ok_or(VelocityPhysicsError::MissingSeparateBrakingFriction)?
        } else {
            friction
        };
        let braked = apply_velocity_braking(
            input.velocity,
            input.gate.delta_time,
            braking_friction,
            input.braking_deceleration,
            input.gate.component_active,
            input.gate.has_anim_root_motion,
            input.braking_settings,
            input.seeds.braking_direction,
        )?;
        recover_overmax_after_braking(
            was_exceeding,
            input.velocity,
            braked,
            input.acceleration,
            effective_limit,
            input.seeds.recovery_direction,
        )?
    } else {
        friction_velocity(
            input.velocity,
            input.acceleration,
            input.gate.delta_time,
            friction,
            input.seeds.friction_direction,
        )?
    };
    velocity = apply_fluid_braking(velocity, input.gate.delta_time, friction, input.fluid);
    if !zero_acceleration {
        let currently_exceeding = is_exceeding_max_speed(velocity, integration_limit);
        velocity = integrate_velocity(
            velocity,
            input.acceleration,
            input.gate.delta_time,
            integration_limit,
            currently_exceeding,
            input.seeds.integration_clamp,
        )?
        .velocity;
    }
    Ok(CalcVelocityOutput {
        velocity,
        skipped: false,
    })
}

fn safe_normal_with_seed(
    vector: [f32; 3],
    rsqrt_seed: Option<f32>,
) -> Result<[f32; 3], VelocityPhysicsError> {
    let magnitude = squared_magnitude(vector);
    if ucomiss_equal_or_unordered(magnitude, 1.0) {
        return Ok(vector);
    }
    if !comiss_at_least(magnitude, KINDA_SMALL_NUMBER) {
        return Ok([0.0; 3]);
    }
    let seed = rsqrt_seed.ok_or(VelocityPhysicsError::MissingRsqrtSeed)?;
    let scale = refined_rsqrt(magnitude, seed);
    Ok(vector.map(|component| component * scale))
}

fn refined_rsqrt(magnitude: f32, seed: f32) -> f32 {
    let half = magnitude * 0.5;
    let first = seed + seed * (0.5 - half * (seed * seed));
    first + first * (0.5 - half * (first * first))
}

fn squared_magnitude(vector: [f32; 3]) -> f32 {
    vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]
}

fn comiss_at_least(left: f32, right: f32) -> bool {
    left >= right
}

fn ucomiss_equal_or_unordered(left: f32, right: f32) -> bool {
    left == right || left.is_nan() || right.is_nan()
}

fn sse_min(destination: f32, source: f32) -> f32 {
    if destination < source {
        destination
    } else {
        source
    }
}

fn sse_max(destination: f32, source: f32) -> f32 {
    if destination > source {
        destination
    } else {
        source
    }
}
