#![forbid(unsafe_code)]

use std::error::Error;
use std::fmt::{self, Display, Formatter};

pub const MIN_TICK_TIME: f32 = f32::from_bits(0x3586_37bd);
pub const DELTA_ZERO_THRESHOLD: f32 = f32::from_bits(0x38d1_b717);
pub const NORMALIZE_MIN_SQUARED_MAGNITUDE: f32 = f32::from_bits(0x322b_cc77);
pub const MAX_FLOOR_DIST: f32 = f32::from_bits(0x4019_999a);
pub const GROUND_FLOOR_SWEEP_BASE: f32 = f32::from_bits(0x4019_9b3d);
pub const FALLING_FLOOR_SWEEP_BASE: f32 = f32::from_bits(0xc019_999a);
pub const RAMP_NORMAL_Z_LIMIT: f32 = f32::from_bits(0x3f7f_f972);
pub const UNWALKABLE_FLOOR_Z: f32 = f32::from_bits(0x4000_0000);
pub const MIN_PERCH_RADIUS: f32 = f32::from_bits(0x3de1_47ae);
pub const LANDING_MIN_PERCH_RADIUS_SETTING: f32 = f32::from_bits(0x3e19_999a);
pub const EDGE_TOLERANCE_RADIUS_SHRINK: f32 = f32::from_bits(0x3e19_999a);
pub const MIN_EDGE_TOLERANCE: f32 = f32::from_bits(0x3e19_b3d1);
pub const FIRST_CAPSULE_SWEEP_OFFSET_SCALE: f32 = f32::from_bits(0x3dcc_ccd0);
pub const RETRY_CAPSULE_SWEEP_OFFSET_SCALE: f32 = f32::from_bits(0x3f66_6666);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Capsule {
    pub scale: Vec3,
    pub radius: f32,
    pub half_height: f32,
}

impl Capsule {
    pub fn scaled_radius(self) -> f32 {
        min_ss(self.scale.y, self.scale.x) * self.radius
    }

    pub fn scaled_half_height(self) -> f32 {
        self.scale.z * self.half_height
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TraceHit {
    pub time: f32,
    pub location: Vec3,
    pub impact_point: Vec3,
    pub normal: Vec3,
    pub impact_normal: Vec3,
    pub blocking_hit: bool,
    pub start_penetrating: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RsqrtOperation {
    GroundMovementDelta,
    HorizontalGroundVelocity,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WalkingPhysicsError {
    MissingRsqrtSeed(RsqrtOperation),
}

impl Display for WalkingPhysicsError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingRsqrtSeed(operation) => {
                write!(formatter, "missing RSQRTSS seed for {operation:?}")
            }
        }
    }
}

impl Error for WalkingPhysicsError {}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WalkableSlopeOverride {
    pub mode: u8,
    pub cached_walkable_floor_z: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapsuleFloorAttempt {
    First,
    Retry,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CapsuleFloorTrace {
    pub start: Vec3,
    pub end: Vec3,
    pub radius: f32,
    pub half_height: f32,
    pub trace_length: f32,
    pub shape_offset: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloorSweepSetup {
    pub sweep_distance: f32,
    pub scaled_radius: f32,
    pub scaled_half_height: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineFloorTrace {
    pub start: Vec3,
    pub end: Vec3,
    pub trace_length: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloorHitSample {
    pub floor_dist: f32,
    pub walkable_floor: bool,
}

pub fn simulation_time_step(
    remaining_time: f32,
    next_iteration: i32,
    max_iterations: i32,
    max_simulation_time_step: f32,
) -> f32 {
    let mut time_tick = remaining_time;
    if remaining_time > max_simulation_time_step && next_iteration < max_iterations {
        time_tick = min_ss(remaining_time * 0.5, max_simulation_time_step);
    }
    max_ss(time_tick, MIN_TICK_TIME)
}

pub fn walking_delta(velocity: Vec3, time_tick: f32) -> Vec3 {
    Vec3::new(
        velocity.x * time_tick,
        velocity.y * time_tick,
        velocity.z * time_tick,
    )
}

pub fn is_zero_walking_delta(delta: Vec3) -> bool {
    [delta.x, delta.y, delta.z]
        .into_iter()
        .all(|component| !(abs_bits(component) > DELTA_ZERO_THRESHOLD))
}

pub fn check_ledge_direction<E>(
    active: bool,
    delta: Vec3,
    mut step_up: impl FnMut(Vec3) -> Result<bool, E>,
) -> Result<Vec3, E> {
    if !active || is_zero_or_unordered_vector(delta) {
        return Ok(Vec3::ZERO);
    }
    let side_step = Vec3::new(delta.y, negate_bits(delta.x), 0.0);
    if step_up(side_step)? {
        return Ok(side_step);
    }
    let opposite = side_step.map(|component| component * -1.0);
    if step_up(opposite)? {
        return Ok(opposite);
    }
    Ok(Vec3::ZERO)
}

impl Vec3 {
    fn map(self, mut map: impl FnMut(f32) -> f32) -> Self {
        Self::new(map(self.x), map(self.y), map(self.z))
    }
}

pub fn recover_remaining_time_after_fall(
    remaining_time: f32,
    time_tick: f32,
    delta: Vec3,
    old_location: Vec3,
    current_location: Vec3,
) -> f32 {
    let delta_length = (delta.y * delta.y + delta.x * delta.x + delta.z * delta.z).sqrt();
    if !(delta_length > DELTA_ZERO_THRESHOLD) {
        return remaining_time;
    }
    let current_x = current_location.x - old_location.x;
    let current_y = current_location.y - old_location.y;
    let horizontal_distance = (current_y * current_y + current_x * current_x).sqrt();
    let fraction = min_ss(horizontal_distance * (1.0 / delta_length), 1.0);
    remaining_time + (1.0 - fraction) * time_tick
}

pub fn ledge_transition_remaining_time(
    remaining_time: f32,
    time_tick: f32,
    delta: Vec3,
    old_location: Vec3,
    current_location: Vec3,
) -> f32 {
    let delta_length = (delta.x * delta.x + delta.y * delta.y + delta.z * delta.z).sqrt();
    if !(delta_length >= DELTA_ZERO_THRESHOLD) {
        return 0.0;
    }
    let current_x = current_location.x - old_location.x;
    let current_y = current_location.y - old_location.y;
    let horizontal_distance = (current_x * current_x + current_y * current_y).sqrt();
    let fraction = min_ss(horizontal_distance * (1.0 / delta_length), 1.0);
    remaining_time + (1.0 - fraction) * time_tick
}

pub fn velocity_from_displacement(
    old_location: Vec3,
    current_location: Vec3,
    time_tick: f32,
) -> Option<Vec3> {
    if !(time_tick >= MIN_TICK_TIME) {
        return None;
    }
    let scale = 1.0 / time_tick;
    Some(Vec3::new(
        (current_location.x - old_location.x) * scale,
        (current_location.y - old_location.y) * scale,
        (current_location.z - old_location.z) * scale,
    ))
}

pub fn ledge_adjustment_velocity(adjustment: Vec3, time_tick: f32) -> Vec3 {
    let scale = 1.0 / time_tick;
    Vec3::new(
        adjustment.x * scale,
        adjustment.y * scale,
        adjustment.z * scale,
    )
}

pub fn maintain_horizontal_ground_velocity(
    velocity: Vec3,
    component_387_bit0: bool,
    rsqrt_seed: Option<f32>,
) -> Result<Vec3, WalkingPhysicsError> {
    if ucomiss_equal_or_unordered(0.0, velocity.z) {
        return Ok(velocity);
    }
    if component_387_bit0 {
        return Ok(Vec3::new(velocity.x, velocity.y, 0.0));
    }

    let mut x = velocity.x;
    let mut y = velocity.y;
    let mut z = velocity.z;
    let xy_squared = x * x + y * y;
    let magnitude = (z * z + xy_squared).sqrt();

    if ucomiss_equal_or_unordered(xy_squared, 1.0) {
        if !ucomiss_equal_or_unordered(z, 0.0) {
            z = 0.0;
        }
    } else if xy_squared >= NORMALIZE_MIN_SQUARED_MAGNITUDE {
        let seed = rsqrt_seed.ok_or(WalkingPhysicsError::MissingRsqrtSeed(
            RsqrtOperation::HorizontalGroundVelocity,
        ))?;
        let refined = refine_rsqrt(xy_squared, seed);
        x *= refined;
        y *= refined;
        z = 0.0;
    } else {
        x = 0.0;
        y = 0.0;
        z = 0.0;
    }

    Ok(Vec3::new(x * magnitude, y * magnitude, z * magnitude))
}

pub fn compute_ground_movement_delta(
    delta: Vec3,
    ramp_hit: &TraceHit,
    floor_is_line_trace: bool,
    ramp_hit_is_walkable: bool,
    component_387_bit0: bool,
    rsqrt_seed: Option<f32>,
) -> Result<Vec3, WalkingPhysicsError> {
    let impact_normal = ramp_hit.impact_normal;
    if !(impact_normal.z < RAMP_NORMAL_Z_LIMIT)
        || !(impact_normal.z > DELTA_ZERO_THRESHOLD)
        || !(ramp_hit.normal.z > DELTA_ZERO_THRESHOLD)
        || floor_is_line_trace
        || !ramp_hit_is_walkable
    {
        return Ok(delta);
    }

    let projected_z = negate_bits(
        (delta.x * impact_normal.x + delta.y * impact_normal.y + delta.z * impact_normal.z)
            / impact_normal.z,
    );
    let mut x = delta.x;
    let mut y = delta.y;
    let mut z = projected_z;
    if component_387_bit0 {
        return Ok(Vec3::new(x, y, z));
    }

    let xy_squared = y * y + x * x;
    let projected_squared = z * z + xy_squared;
    let magnitude = (delta.z * delta.z + xy_squared).sqrt();
    if !ucomiss_equal_or_unordered(projected_squared, 1.0) {
        if projected_squared >= NORMALIZE_MIN_SQUARED_MAGNITUDE {
            let seed = rsqrt_seed.ok_or(WalkingPhysicsError::MissingRsqrtSeed(
                RsqrtOperation::GroundMovementDelta,
            ))?;
            let refined = refine_rsqrt(projected_squared, seed);
            x *= refined;
            y *= refined;
            z *= refined;
        } else {
            x = 0.0;
            y = 0.0;
            z = 0.0;
        }
    }

    Ok(Vec3::new(x * magnitude, y * magnitude, z * magnitude))
}

pub fn effective_walkable_floor_z(
    default_walkable_floor_z: f32,
    slope_override: Option<WalkableSlopeOverride>,
) -> f32 {
    match slope_override {
        Some(value) if value.mode == 1 => {
            min_ss(value.cached_walkable_floor_z, default_walkable_floor_z)
        }
        Some(value) if value.mode == 2 => {
            max_ss(value.cached_walkable_floor_z, default_walkable_floor_z)
        }
        Some(value) if value.mode == 3 => UNWALKABLE_FLOOR_Z,
        _ => default_walkable_floor_z,
    }
}

pub fn perch_radius_threshold(
    character_owner_present: bool,
    capsule: Capsule,
    perch_radius_setting: f32,
) -> f32 {
    if !character_owner_present {
        return 0.0;
    }
    let radius = capsule.scaled_radius();
    let setting = max_ss(perch_radius_setting, 0.0);
    let candidate = radius - setting;
    if !(candidate >= MIN_PERCH_RADIUS) {
        return MIN_PERCH_RADIUS;
    }
    min_ss(candidate, radius)
}

pub fn is_valid_landing_spot(
    hit: &TraceHit,
    perch_radius_setting: f32,
    check_perched: bool,
    character_owner_present: bool,
    capsule: Capsule,
) -> bool {
    if !hit.blocking_hit || hit.start_penetrating {
        return false;
    }
    let setting = max_ss(perch_radius_setting, 0.0);
    if !(setting > LANDING_MIN_PERCH_RADIUS_SETTING) {
        return false;
    }
    if !check_perched {
        return true;
    }
    let dx = hit.impact_point.x - hit.location.x;
    let dy = hit.impact_point.y - hit.location.y;
    let radius = perch_radius_threshold(character_owner_present, capsule, perch_radius_setting);
    dy * dy + dx * dx > radius * radius
}

pub fn is_walkable_hit(hit: &TraceHit, effective_walkable_floor_z: f32) -> bool {
    if !hit.blocking_hit || hit.start_penetrating {
        return false;
    }
    if DELTA_ZERO_THRESHOLD > hit.impact_normal.z {
        return false;
    }
    !(effective_walkable_floor_z > hit.impact_normal.z)
}

pub fn floor_sweep_setup(
    moving_on_ground: bool,
    max_step_height: f32,
    capsule: Capsule,
) -> Option<FloorSweepSetup> {
    let base = if moving_on_ground {
        GROUND_FLOOR_SWEEP_BASE
    } else {
        FALLING_FLOOR_SWEEP_BASE
    };
    let sweep_distance = max_ss(base + max_step_height, MAX_FLOOR_DIST);
    if !(sweep_distance > 0.0) {
        return None;
    }
    Some(FloorSweepSetup {
        sweep_distance,
        scaled_radius: capsule.scaled_radius(),
        scaled_half_height: capsule.scaled_half_height(),
    })
}

pub fn is_within_edge_tolerance(location: Vec3, impact_point: Vec3, sweep_radius: f32) -> bool {
    let tolerance = max_ss(
        sweep_radius - EDGE_TOLERANCE_RADIUS_SHRINK,
        MIN_EDGE_TOLERANCE,
    );
    let dx = impact_point.x - location.x;
    let dy = impact_point.y - location.y;
    tolerance * tolerance > dy * dy + dx * dx
}

pub fn capsule_floor_trace(
    location: Vec3,
    full_scaled_radius: f32,
    scaled_half_height: f32,
    sweep_radius: f32,
    max_sweep_distance: f32,
    attempt: CapsuleFloorAttempt,
) -> CapsuleFloorTrace {
    let (radius, offset_scale) = match attempt {
        CapsuleFloorAttempt::First => (sweep_radius, FIRST_CAPSULE_SWEEP_OFFSET_SCALE),
        CapsuleFloorAttempt::Retry => (
            max_ss(
                (sweep_radius - EDGE_TOLERANCE_RADIUS_SHRINK) - DELTA_ZERO_THRESHOLD,
                0.0,
            ),
            RETRY_CAPSULE_SWEEP_OFFSET_SCALE,
        ),
    };
    let shape_offset = (scaled_half_height - full_scaled_radius) * offset_scale;
    let trace_length = shape_offset + max_sweep_distance;
    let half_height = match attempt {
        CapsuleFloorAttempt::First => scaled_half_height - shape_offset,
        CapsuleFloorAttempt::Retry => max_ss(radius, scaled_half_height - shape_offset),
    };
    CapsuleFloorTrace {
        start: location,
        end: Vec3::new(location.x, location.y, location.z - trace_length),
        radius,
        half_height,
        trace_length,
        shape_offset,
    }
}

pub fn line_floor_trace(
    location: Vec3,
    scaled_half_height: f32,
    line_distance: f32,
) -> LineFloorTrace {
    let trace_length = scaled_half_height + line_distance;
    LineFloorTrace {
        start: location,
        end: Vec3::new(
            location.x,
            location.y,
            location.z + negate_bits(trace_length),
        ),
        trace_length,
    }
}

pub fn line_floor_hit_sample(
    hit: &TraceHit,
    scaled_half_height: f32,
    line_distance: f32,
    full_scaled_radius: f32,
    hit_is_walkable: bool,
) -> Option<FloorHitSample> {
    if !(hit.time > 0.0) {
        return None;
    }
    let trace_length = scaled_half_height + line_distance;
    let floor_dist = clamp_floor_dist(
        hit.time * trace_length - scaled_half_height,
        full_scaled_radius,
    );
    Some(FloorHitSample {
        floor_dist,
        walkable_floor: !(floor_dist > line_distance) && hit_is_walkable,
    })
}

pub fn capsule_floor_hit_sample(
    hit: &TraceHit,
    trace_length: f32,
    shape_offset: f32,
    max_sweep_distance: f32,
    full_scaled_radius: f32,
    hit_is_walkable: bool,
) -> FloorHitSample {
    let floor_dist = clamp_floor_dist(hit.time * trace_length - shape_offset, full_scaled_radius);
    FloorHitSample {
        floor_dist,
        walkable_floor: hit.blocking_hit
            && !hit.start_penetrating
            && hit_is_walkable
            && !(max_sweep_distance < floor_dist),
    }
}

fn clamp_floor_dist(floor_dist: f32, full_scaled_radius: f32) -> f32 {
    let minimum = negate_bits(max_ss(full_scaled_radius, MAX_FLOOR_DIST));
    max_ss(minimum, floor_dist)
}

fn refine_rsqrt(squared_magnitude: f32, seed: f32) -> f32 {
    let half = squared_magnitude * 0.5;
    let first = seed + seed * (0.5 - half * (seed * seed));
    first + first * (0.5 - half * (first * first))
}

fn is_zero_or_unordered_vector(vector: Vec3) -> bool {
    ucomiss_equal_or_unordered(vector.x, 0.0)
        && ucomiss_equal_or_unordered(vector.y, 0.0)
        && ucomiss_equal_or_unordered(vector.z, 0.0)
}

fn abs_bits(value: f32) -> f32 {
    f32::from_bits(value.to_bits() & 0x7fff_ffff)
}

fn negate_bits(value: f32) -> f32 {
    f32::from_bits(value.to_bits() ^ 0x8000_0000)
}

fn min_ss(left: f32, right: f32) -> f32 {
    if left < right { left } else { right }
}

fn max_ss(left: f32, right: f32) -> f32 {
    if left > right { left } else { right }
}

fn ucomiss_equal_or_unordered(left: f32, right: f32) -> bool {
    left == right || left.is_nan() || right.is_nan()
}
