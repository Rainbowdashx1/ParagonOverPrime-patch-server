#![forbid(unsafe_code)]

use std::fmt;

pub const ACCELERATION_EPSILON: f32 = f32::from_bits(0x38d1_b717);
pub const ACCELERATION_NOTIFICATION_STARTED: u8 = 0;
pub const ACCELERATION_NOTIFICATION_STOPPED: u8 = 1;
pub const ACCELERATION_NOTIFICATION_UNCHANGED: u8 = 2;
pub const ANALOGUE_MIN_MAX_ACCELERATION: f32 = f32::from_bits(0x322b_cc77);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MovementPhysicsError {
    MissingSocketWorldLocation,
}

impl fmt::Display for MovementPhysicsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingSocketWorldLocation => {
                formatter.write_str("existing movement socket has no world transform result")
            }
        }
    }
}

impl std::error::Error for MovementPhysicsError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClientLocationContext {
    pub character_movement_present: bool,
    pub world_origin_global: i32,
    pub world_origin: [i32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BasedBoneState {
    pub name_is_none: bool,
    pub number: i32,
    pub socket_exists: bool,
    pub socket_world_location: Option<[f32; 3]>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ClientMovementBase {
    Missing,
    NonMovementBase,
    MovementBase {
        actor_location: [f32; 3],
        bone: BasedBoneState,
    },
}

pub const fn is_movement_base(scene_component_type: Option<u8>) -> bool {
    matches!(scene_component_type, Some(2))
}

pub fn resolve_client_location(
    client_location: [f32; 3],
    context: ClientLocationContext,
    base: ClientMovementBase,
) -> Result<[f32; 3], MovementPhysicsError> {
    match base {
        ClientMovementBase::MovementBase {
            actor_location,
            bone,
        } => {
            let anchor = based_anchor_location(actor_location, bone)?;
            Ok(add_vectors(client_location, anchor))
        }
        ClientMovementBase::Missing | ClientMovementBase::NonMovementBase => {
            Ok(resolve_unbased_client_location(client_location, context))
        }
    }
}

pub fn resolve_unbased_client_location(
    client_location: [f32; 3],
    context: ClientLocationContext,
) -> [f32; 3] {
    if !context.character_movement_present
        || context.world_origin_global <= 0
        || context.world_origin == [0; 3]
    {
        return client_location;
    }
    [
        client_location[0] - context.world_origin[0] as f32,
        client_location[1] - context.world_origin[1] as f32,
        client_location[2] - context.world_origin[2] as f32,
    ]
}

pub fn based_anchor_location(
    actor_location: [f32; 3],
    bone: BasedBoneState,
) -> Result<[f32; 3], MovementPhysicsError> {
    if bone.number == 0 && bone.name_is_none {
        return Ok(actor_location);
    }
    if !bone.socket_exists {
        return Ok(actor_location);
    }
    bone.socket_world_location
        .ok_or(MovementPhysicsError::MissingSocketWorldLocation)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ServerAccelerationPreparation {
    pub raw_acceleration: [f32; 3],
    pub nonzero_acceleration: bool,
    pub notification_kind: u8,
    pub acceleration: [f32; 3],
}

pub fn prepare_server_acceleration(
    acceleration: [f32; 3],
    previous_nonzero: bool,
    virtual_570: bool,
    virtual_568: bool,
) -> ServerAccelerationPreparation {
    let nonzero_acceleration = acceleration
        .iter()
        .any(|component| f32::from_bits(component.to_bits() & 0x7fff_ffff) > ACCELERATION_EPSILON);
    let notification_kind = if previous_nonzero == nonzero_acceleration {
        ACCELERATION_NOTIFICATION_UNCHANGED
    } else {
        u8::from(nonzero_acceleration) ^ 1
    };
    let filtered =
        if ucomiss_equal_or_unordered(0.0, acceleration[2]) || !(virtual_570 || virtual_568) {
            acceleration
        } else {
            [acceleration[0], acceleration[1], 0.0]
        };
    ServerAccelerationPreparation {
        raw_acceleration: acceleration,
        nonzero_acceleration,
        notification_kind,
        acceleration: filtered,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MovementGroundState {
    pub moving_on_ground_570: bool,
    pub falling_568: bool,
}

pub const fn movement_ground_state(
    movement_mode: u8,
    updated_component_present: bool,
) -> MovementGroundState {
    MovementGroundState {
        moving_on_ground_570: updated_component_present && movement_mode.wrapping_sub(1) < 2,
        falling_568: updated_component_present && movement_mode == 3,
    }
}

pub fn prepare_server_acceleration_for_mode(
    acceleration: [f32; 3],
    previous_nonzero: bool,
    movement_mode: u8,
    updated_component_present: bool,
) -> ServerAccelerationPreparation {
    let ground = movement_ground_state(movement_mode, updated_component_present);
    prepare_server_acceleration(
        acceleration,
        previous_nonzero,
        ground.moving_on_ground_570,
        ground.falling_568,
    )
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AccelerationClamp {
    pub acceleration: [f32; 3],
    pub max_acceleration: f32,
    pub squared_magnitude: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AccelerationLimit {
    Zero,
    Preserve([f32; 3]),
    Clamp(AccelerationClamp),
}

pub fn limit_acceleration(acceleration: [f32; 3], max_acceleration: f32) -> AccelerationLimit {
    if !comiss_at_least(max_acceleration, ACCELERATION_EPSILON) {
        return AccelerationLimit::Zero;
    }
    let squared_magnitude = squared_magnitude(acceleration);
    let squared_limit = max_acceleration * max_acceleration;
    if !(squared_magnitude > squared_limit) {
        return AccelerationLimit::Preserve(acceleration);
    }
    AccelerationLimit::Clamp(AccelerationClamp {
        acceleration,
        max_acceleration,
        squared_magnitude,
    })
}

pub fn apply_acceleration_clamp(clamp: AccelerationClamp, rsqrt_seed: f32) -> [f32; 3] {
    let half_magnitude = clamp.squared_magnitude * 0.5;
    let first = rsqrt_seed + rsqrt_seed * (0.5 - half_magnitude * (rsqrt_seed * rsqrt_seed));
    let refined = first + first * (0.5 - half_magnitude * (first * first));
    let scale = refined * clamp.max_acceleration;
    clamp.acceleration.map(|component| component * scale)
}

pub fn analogue_input(acceleration: [f32; 3], max_acceleration: f32) -> f32 {
    let magnitude = squared_magnitude(acceleration);
    if !(magnitude > 0.0) || !(max_acceleration > ANALOGUE_MIN_MAX_ACCELERATION) {
        return 0.0;
    }
    let input = magnitude.sqrt() * (1.0 / max_acceleration);
    if !(input >= 0.0) {
        return 0.0;
    }
    if input < 1.0 { input } else { 1.0 }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OpPerformMovementCall {
    Skip,
    Call([f32; 3]),
}

pub fn op_perform_movement_call(
    suppression_count: i32,
    world_gate: bool,
    op_gate: bool,
    acceleration: [f32; 3],
) -> OpPerformMovementCall {
    if suppression_count >= 1 {
        return OpPerformMovementCall::Skip;
    }
    if !op_gate || (world_gate && !ucomiss_equal_or_unordered(0.0, acceleration[2])) {
        OpPerformMovementCall::Call([0.0, 0.0, acceleration[2]])
    } else {
        OpPerformMovementCall::Call(acceleration)
    }
}

fn squared_magnitude(vector: [f32; 3]) -> f32 {
    vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]
}

fn add_vectors(left: [f32; 3], right: [f32; 3]) -> [f32; 3] {
    [left[0] + right[0], left[1] + right[1], left[2] + right[2]]
}

fn comiss_at_least(left: f32, right: f32) -> bool {
    left >= right
}

fn ucomiss_equal_or_unordered(left: f32, right: f32) -> bool {
    left == right || left.is_nan() || right.is_nan()
}
