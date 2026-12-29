#![forbid(unsafe_code)]

use crate::movement_dispatch::ServerMovePackedEvent;
use crate::movement_runtime::{
    ControllerDecision, CorrectionSnapshot, MovementBackend, MovementBackendError, MovementRuntime,
    MovementRuntimeConfig, MovementRuntimeError, MovementSlot, PositionBackendDecision,
    PositionRequest, PreTimestampGate, Reconciliation, TimeSmoothingConfig, WorldClock,
};
use crate::movement_validation::{
    MovementValidator, OverprimeState, PendingResponse, ResponseState, TimestampState,
};
use crate::pawn::PawnSpawnPlan;
use crate::unreal::{NetObjectReference, ServerAcknowledgePossessionParams};
use std::fmt;

pub const OP_TIMESTAMP_RESET_WINDOW: f32 = f32::from_bits(0x4370_0000);
pub const OP_MIN_ACK_INTERVAL: f32 = f32::from_bits(0x3d75_c28f);
pub const OP_MIN_CORRECTION_INTERVAL: f32 = f32::from_bits(0x3d75_c28f);
pub const OP_MAX_CORRECTION_INTERVAL: f32 = f32::from_bits(0x3cf5_c28f);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameNetworkMovementConfig {
    pub max_move_delta_time: f32,
    pub smoothing: TimeSmoothingConfig,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeCharacterMovementConfig {
    pub timestamp_window: f32,
    pub min_ack_interval: f32,
    pub min_correction_interval: f32,
    pub max_correction_interval: f32,
}

pub const fn op_native_character_movement_config() -> NativeCharacterMovementConfig {
    NativeCharacterMovementConfig {
        timestamp_window: OP_TIMESTAMP_RESET_WINDOW,
        min_ack_interval: OP_MIN_ACK_INTERVAL,
        min_correction_interval: OP_MIN_CORRECTION_INTERVAL,
        max_correction_interval: OP_MAX_CORRECTION_INTERVAL,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionConfigError {
    MissingIniKey(&'static str),
    InvalidFloat {
        line: usize,
        key: &'static str,
        value: String,
    },
    InvalidBool {
        line: usize,
        key: &'static str,
        value: String,
    },
}

impl fmt::Display for SessionConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingIniKey(key) => write!(formatter, "missing movement INI key {key}"),
            Self::InvalidFloat { line, key, value } => write!(
                formatter,
                "invalid float for {key} at INI line {line}: {value}"
            ),
            Self::InvalidBool { line, key, value } => write!(
                formatter,
                "invalid boolean for {key} at INI line {line}: {value}"
            ),
        }
    }
}

impl std::error::Error for SessionConfigError {}

#[derive(Default)]
struct GameNetworkIniBuilder {
    max_move_delta_time: Option<f32>,
    enabled: Option<bool>,
    allow_fixed: Option<bool>,
    threshold: Option<f32>,
    floor: Option<f32>,
    ratio: Option<f32>,
    decay: Option<f32>,
    force_position_error: Option<bool>,
}

impl GameNetworkIniBuilder {
    fn apply(&mut self, text: &str) -> Result<(), SessionConfigError> {
        let mut in_game_network_manager = false;
        for (index, raw_line) in text.lines().enumerate() {
            let line_number = index + 1;
            let line = raw_line.split(';').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                in_game_network_manager =
                    line.eq_ignore_ascii_case("[/Script/Engine.GameNetworkManager]");
                continue;
            }
            if !in_game_network_manager {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim();
            let value = value.trim();
            match key {
                "MaxMoveDeltaTime" => {
                    self.max_move_delta_time =
                        Some(parse_ini_float(line_number, "MaxMoveDeltaTime", value)?);
                }
                "bMovementTimeDiscrepancyDetection" => {
                    self.enabled = Some(parse_ini_bool(
                        line_number,
                        "bMovementTimeDiscrepancyDetection",
                        value,
                    )?);
                }
                "bMovementTimeDiscrepancyResolution" => {
                    self.allow_fixed = Some(parse_ini_bool(
                        line_number,
                        "bMovementTimeDiscrepancyResolution",
                        value,
                    )?);
                }
                "MovementTimeDiscrepancyMaxTimeMargin" => {
                    self.threshold = Some(parse_ini_float(
                        line_number,
                        "MovementTimeDiscrepancyMaxTimeMargin",
                        value,
                    )?);
                }
                "MovementTimeDiscrepancyMinTimeMargin" => {
                    self.floor = Some(parse_ini_float(
                        line_number,
                        "MovementTimeDiscrepancyMinTimeMargin",
                        value,
                    )?);
                }
                "MovementTimeDiscrepancyResolutionRate" => {
                    self.ratio = Some(parse_ini_float(
                        line_number,
                        "MovementTimeDiscrepancyResolutionRate",
                        value,
                    )?);
                }
                "MovementTimeDiscrepancyDriftAllowance" => {
                    self.decay = Some(parse_ini_float(
                        line_number,
                        "MovementTimeDiscrepancyDriftAllowance",
                        value,
                    )?);
                }
                "bMovementTimeDiscrepancyForceCorrectionsDuringResolution" => {
                    self.force_position_error = Some(parse_ini_bool(
                        line_number,
                        "bMovementTimeDiscrepancyForceCorrectionsDuringResolution",
                        value,
                    )?);
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn finish(self) -> Result<GameNetworkMovementConfig, SessionConfigError> {
        Ok(GameNetworkMovementConfig {
            max_move_delta_time: self
                .max_move_delta_time
                .ok_or(SessionConfigError::MissingIniKey("MaxMoveDeltaTime"))?,
            smoothing: TimeSmoothingConfig {
                enabled_2ac: self.enabled.ok_or(SessionConfigError::MissingIniKey(
                    "bMovementTimeDiscrepancyDetection",
                ))?,
                allow_fixed_2ad: self.allow_fixed.ok_or(SessionConfigError::MissingIniKey(
                    "bMovementTimeDiscrepancyResolution",
                ))?,
                threshold_2b0: self.threshold.ok_or(SessionConfigError::MissingIniKey(
                    "MovementTimeDiscrepancyMaxTimeMargin",
                ))?,
                floor_2b4: self.floor.ok_or(SessionConfigError::MissingIniKey(
                    "MovementTimeDiscrepancyMinTimeMargin",
                ))?,
                ratio_2b8: self.ratio.ok_or(SessionConfigError::MissingIniKey(
                    "MovementTimeDiscrepancyResolutionRate",
                ))?,
                decay_2bc: self.decay.ok_or(SessionConfigError::MissingIniKey(
                    "MovementTimeDiscrepancyDriftAllowance",
                ))?,
                force_position_error_2c0: self.force_position_error.ok_or(
                    SessionConfigError::MissingIniKey(
                        "bMovementTimeDiscrepancyForceCorrectionsDuringResolution",
                    ),
                )?,
            },
        })
    }
}

pub fn load_game_network_movement_config(
    base_game: &str,
    default_game: &str,
    dedicated_overrides: Option<&str>,
) -> Result<GameNetworkMovementConfig, SessionConfigError> {
    let mut builder = GameNetworkIniBuilder::default();
    builder.apply(base_game)?;
    builder.apply(default_game)?;
    if let Some(overrides) = dedicated_overrides {
        builder.apply(overrides)?;
    }
    builder.finish()
}

fn parse_ini_float(line: usize, key: &'static str, value: &str) -> Result<f32, SessionConfigError> {
    let number = value
        .strip_suffix('f')
        .or_else(|| value.strip_suffix('F'))
        .unwrap_or(value)
        .trim();
    number
        .parse::<f32>()
        .map_err(|_| SessionConfigError::InvalidFloat {
            line,
            key,
            value: value.to_string(),
        })
}

fn parse_ini_bool(line: usize, key: &'static str, value: &str) -> Result<bool, SessionConfigError> {
    if value.eq_ignore_ascii_case("true") {
        Ok(true)
    } else if value.eq_ignore_ascii_case("false") {
        Ok(false)
    } else {
        Err(SessionConfigError::InvalidBool {
            line,
            key,
            value: value.to_string(),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SessionMovementConfig {
    pub runtime: MovementRuntimeConfig,
    pub smoothing: TimeSmoothingConfig,
    pub max_move_delta_time: f32,
}

impl SessionMovementConfig {
    pub const fn from_parts(
        runtime: MovementRuntimeConfig,
        smoothing: TimeSmoothingConfig,
        max_move_delta_time: f32,
    ) -> Self {
        Self {
            runtime,
            smoothing,
            max_move_delta_time,
        }
    }

    pub fn from_packaged_ini(
        base_game: &str,
        default_game: &str,
        dedicated_overrides: Option<&str>,
        initial_use_min_correction_interval: bool,
    ) -> Result<Self, SessionConfigError> {
        let network =
            load_game_network_movement_config(base_game, default_game, dedicated_overrides)?;
        let character = op_native_character_movement_config();
        Ok(Self {
            runtime: MovementRuntimeConfig {
                timestamp_window: character.timestamp_window,
                min_ack_interval: character.min_ack_interval,
                min_correction_interval: character.min_correction_interval,
                max_correction_interval: character.max_correction_interval,
                use_min_correction_interval: initial_use_min_correction_interval,
            },
            smoothing: network.smoothing,
            max_move_delta_time: network.max_move_delta_time,
        })
    }

    pub fn build_runtime(
        self,
        channel_index: u32,
        initial: SessionPredictionInit,
    ) -> Result<SessionRuntime, MovementRuntimeError> {
        let validator = MovementValidator {
            timestamp: TimestampState {
                current_timestamp: 0.0,
                previous_timestamp: initial.previous_timestamp,
                is_old_move: Some(false),
                last_drift_reset_server_time: 0.0,
            },
            overprime: OverprimeState {
                position_error_gate_count: 0,
                position_error_gate_until: 0.0,
                forced_position_error_count: 0,
                local_reconciliation_override_count: 0,
                last_packed_timestamp: 0.0,
                packed_acceleration_z_is_one_or_unordered: false,
            },
            response: ResponseState {
                pending: PendingResponse::None,
                last_ack_server_time: -1.0,
                last_correction_server_time: -1.0,
            },
        };
        let prediction = crate::movement_runtime::PredictionState {
            accumulated_delta_seconds: 0.0,
            last_server_time: initial.world_server_time,
            last_smoothing_server_time: 0.0,
            time_scale: self.max_move_delta_time,
            force_position_error: false,
            smoothing_total_84: 0.0,
            smoothing_average_88: 0.0,
            fixed_delta: None,
            smoothing_accumulator_94: 0.0,
        };
        Ok(SessionRuntime {
            runtime: MovementRuntime::new(channel_index, self.runtime, validator, prediction)?,
            smoothing: self.smoothing,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SessionPredictionInit {
    pub world_server_time: f32,
    pub previous_timestamp: Option<f32>,
}

#[derive(Clone, Debug)]
pub struct SessionRuntime {
    pub runtime: MovementRuntime,
    pub smoothing: TimeSmoothingConfig,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionOwnershipError {
    MissingPawnPlan,
    InvalidPawnNetGuid(u32),
    InvalidPawnChannel(u32),
    MissingAck66,
    Ack66PawnMismatch { expected: u32, actual: Option<u32> },
}

impl fmt::Display for SessionOwnershipError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingPawnPlan => formatter.write_str("session movement requires a Pawn plan"),
            Self::InvalidPawnNetGuid(guid) => {
                write!(
                    formatter,
                    "session movement has invalid Pawn NetGUID {guid}"
                )
            }
            Self::InvalidPawnChannel(channel) => write!(
                formatter,
                "session movement Pawn channel {channel} is outside 1..=1023"
            ),
            Self::MissingAck66 => formatter
                .write_str("session ownership is acknowledged but ACK66 parameters are absent"),
            Self::Ack66PawnMismatch { expected, actual } => write!(
                formatter,
                "ACK66 Pawn {actual:?} does not match planned Pawn {expected}"
            ),
        }
    }
}

impl std::error::Error for SessionOwnershipError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SessionOwnership {
    pub pawn_net_guid: u32,
    pub pawn_channel: u32,
    pub acknowledged: bool,
}

impl SessionOwnership {
    pub fn from_parts(
        pawn_net_guid: u32,
        pawn_channel: u32,
        acknowledged: bool,
    ) -> Result<Self, SessionOwnershipError> {
        if pawn_net_guid < 2 || pawn_net_guid & 1 != 0 {
            return Err(SessionOwnershipError::InvalidPawnNetGuid(pawn_net_guid));
        }
        if pawn_channel == 0 || pawn_channel >= 1024 {
            return Err(SessionOwnershipError::InvalidPawnChannel(pawn_channel));
        }
        Ok(Self {
            pawn_net_guid,
            pawn_channel,
            acknowledged,
        })
    }

    pub fn from_session_apis(
        plan: Option<&PawnSpawnPlan>,
        acknowledged: bool,
        ack66: Option<&ServerAcknowledgePossessionParams>,
    ) -> Result<Self, SessionOwnershipError> {
        let plan = plan.ok_or(SessionOwnershipError::MissingPawnPlan)?;
        let ownership = Self::from_parts(
            plan.config.actor_net_guid,
            plan.config.pawn_channel,
            acknowledged,
        )?;
        if acknowledged {
            let ack66 = ack66.ok_or(SessionOwnershipError::MissingAck66)?;
            let expected = NetObjectReference::mapped(plan.config.actor_net_guid);
            if ack66.pawn.as_ref() != Some(&expected) {
                return Err(SessionOwnershipError::Ack66PawnMismatch {
                    expected: plan.config.actor_net_guid,
                    actual: ack66.pawn.as_ref().map(|pawn| pawn.net_guid),
                });
            }
        }
        Ok(ownership)
    }

    fn owns_event(&self, event: &ServerMovePackedEvent) -> bool {
        self.acknowledged && event.channel_index == self.pawn_channel
    }

    fn unavailable(&self, event: &ServerMovePackedEvent) -> MovementBackendError {
        if event.channel_index != self.pawn_channel {
            MovementBackendError::Unavailable("session_ownership_channel")
        } else {
            MovementBackendError::Unavailable("session_ownership_ack66")
        }
    }
}

pub trait SessionClockBackend {
    fn world_clock(
        &mut self,
        event: &ServerMovePackedEvent,
    ) -> Result<WorldClock, MovementBackendError>;

    fn response_server_time(&mut self) -> Result<f32, MovementBackendError>;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SessionClockState {
    pub world_clock: Option<WorldClock>,
    pub response_server_time: Option<f32>,
}

impl SessionClockBackend for SessionClockState {
    fn world_clock(
        &mut self,
        _event: &ServerMovePackedEvent,
    ) -> Result<WorldClock, MovementBackendError> {
        self.world_clock
            .ok_or(MovementBackendError::Unavailable("session_world_clock"))
    }

    fn response_server_time(&mut self) -> Result<f32, MovementBackendError> {
        self.response_server_time
            .ok_or(MovementBackendError::Unavailable(
                "session_response_server_time",
            ))
    }
}

pub trait SessionControllerBackend {
    fn controller_decision(
        &mut self,
        event: &ServerMovePackedEvent,
        slot: MovementSlot,
        timestamp: f32,
    ) -> Result<ControllerDecision, MovementBackendError>;
}

pub trait SessionSimulationBackend {
    fn pre_timestamp_gate(
        &mut self,
        event: &ServerMovePackedEvent,
        slot: MovementSlot,
    ) -> Result<PreTimestampGate, MovementBackendError>;

    fn simulation_allowed(
        &mut self,
        event: &ServerMovePackedEvent,
        slot: MovementSlot,
        timestamp: f32,
    ) -> Result<bool, MovementBackendError>;

    fn simulate(
        &mut self,
        event: &ServerMovePackedEvent,
        slot: MovementSlot,
        timestamp: f32,
        delta: f32,
        acceleration: [f32; 3],
    ) -> Result<(), MovementBackendError>;
}

pub trait SessionPositionBackend {
    fn position_decision(
        &mut self,
        event: &ServerMovePackedEvent,
        request: PositionRequest,
    ) -> Result<PositionBackendDecision, MovementBackendError>;

    fn reconcile(
        &mut self,
        event: &ServerMovePackedEvent,
        request: PositionRequest,
    ) -> Result<Reconciliation, MovementBackendError>;

    fn correction_snapshot(
        &mut self,
        event: &ServerMovePackedEvent,
        timestamp: f32,
    ) -> Result<CorrectionSnapshot, MovementBackendError>;
}

pub struct SessionMovementBackend<'a, 'b, 'c, 'd> {
    ownership: SessionOwnership,
    smoothing: TimeSmoothingConfig,
    clock: &'a mut dyn SessionClockBackend,
    controller: &'b mut dyn SessionControllerBackend,
    simulation: &'c mut dyn SessionSimulationBackend,
    position: &'d mut dyn SessionPositionBackend,
}

impl<'a, 'b, 'c, 'd> SessionMovementBackend<'a, 'b, 'c, 'd> {
    pub fn new(
        ownership: SessionOwnership,
        smoothing: TimeSmoothingConfig,
        clock: &'a mut dyn SessionClockBackend,
        controller: &'b mut dyn SessionControllerBackend,
        simulation: &'c mut dyn SessionSimulationBackend,
        position: &'d mut dyn SessionPositionBackend,
    ) -> Self {
        Self {
            ownership,
            smoothing,
            clock,
            controller,
            simulation,
            position,
        }
    }
}

impl MovementBackend for SessionMovementBackend<'_, '_, '_, '_> {
    fn pre_timestamp_gate(
        &mut self,
        event: &ServerMovePackedEvent,
        slot: MovementSlot,
    ) -> Result<PreTimestampGate, MovementBackendError> {
        self.simulation.pre_timestamp_gate(event, slot)
    }

    fn world_clock(
        &mut self,
        event: &ServerMovePackedEvent,
    ) -> Result<WorldClock, MovementBackendError> {
        self.clock.world_clock(event)
    }

    fn time_smoothing_config(
        &mut self,
    ) -> Result<Option<TimeSmoothingConfig>, MovementBackendError> {
        Ok(Some(self.smoothing))
    }

    fn controller_decision(
        &mut self,
        event: &ServerMovePackedEvent,
        slot: MovementSlot,
        timestamp: f32,
    ) -> Result<ControllerDecision, MovementBackendError> {
        if !self.ownership.owns_event(event) {
            return Ok(ControllerDecision::Rejected);
        }
        self.controller.controller_decision(event, slot, timestamp)
    }

    fn simulation_allowed(
        &mut self,
        event: &ServerMovePackedEvent,
        slot: MovementSlot,
        timestamp: f32,
    ) -> Result<bool, MovementBackendError> {
        if !self.ownership.owns_event(event) {
            return Ok(false);
        }
        self.simulation.simulation_allowed(event, slot, timestamp)
    }

    fn simulate(
        &mut self,
        event: &ServerMovePackedEvent,
        slot: MovementSlot,
        timestamp: f32,
        delta: f32,
        acceleration: [f32; 3],
    ) -> Result<(), MovementBackendError> {
        if !self.ownership.owns_event(event) {
            return Err(self.ownership.unavailable(event));
        }
        self.simulation
            .simulate(event, slot, timestamp, delta, acceleration)
    }

    fn position_decision(
        &mut self,
        event: &ServerMovePackedEvent,
        request: PositionRequest,
    ) -> Result<PositionBackendDecision, MovementBackendError> {
        if !self.ownership.owns_event(event) {
            return Ok(PositionBackendDecision::Skip);
        }
        self.position.position_decision(event, request)
    }

    fn reconcile(
        &mut self,
        event: &ServerMovePackedEvent,
        request: PositionRequest,
    ) -> Result<Reconciliation, MovementBackendError> {
        if !self.ownership.owns_event(event) {
            return Err(self.ownership.unavailable(event));
        }
        self.position.reconcile(event, request)
    }

    fn correction_snapshot(
        &mut self,
        event: &ServerMovePackedEvent,
        timestamp: f32,
    ) -> Result<CorrectionSnapshot, MovementBackendError> {
        if !self.ownership.owns_event(event) {
            return Err(self.ownership.unavailable(event));
        }
        self.position.correction_snapshot(event, timestamp)
    }

    fn response_server_time(&mut self) -> Result<f32, MovementBackendError> {
        self.clock.response_server_time()
    }
}
