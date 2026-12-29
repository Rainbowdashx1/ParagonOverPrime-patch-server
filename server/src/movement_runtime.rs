#![forbid(unsafe_code)]

use crate::movement_dispatch::ServerMovePackedEvent;
use crate::movement_rpc::{ClientMoveCorrection, ClientMoveResponsePacked, MovementCommon};
use crate::movement_validation::{
    MIN_TIMESTAMP_INCREMENT, MovementValidator, PendingResponse, PositionDisposition,
    PositionRuntime, ResponseAction, ResponseProtocol, ResponseRuntime, TimestampDecision,
    TimestampRuntime, adjust_saved_move_timestamps,
};
use crate::replicated_movement::ReplicatedMovement;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldClock {
    pub server_time: f32,
    pub game_state_delta_seconds: f32,
    pub owner_time_dilation: f32,
}

impl WorldClock {
    pub fn character_delta_seconds(self) -> f32 {
        self.game_state_delta_seconds * self.owner_time_dilation
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PredictionState {
    pub accumulated_delta_seconds: f64,
    pub last_server_time: f32,
    pub last_smoothing_server_time: f32,
    pub time_scale: f32,
    pub force_position_error: bool,
    pub smoothing_total_84: f32,
    pub smoothing_average_88: f32,
    pub fixed_delta: Option<f32>,
    pub smoothing_accumulator_94: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimeSmoothingConfig {
    pub enabled_2ac: bool,
    pub allow_fixed_2ad: bool,
    pub threshold_2b0: f32,
    pub floor_2b4: f32,
    pub ratio_2b8: f32,
    pub decay_2bc: f32,
    pub force_position_error_2c0: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MovementSlot {
    Old,
    Pending,
    Current,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControllerDecision {
    Absent,
    Accepted,
    Rejected,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PositionRequest {
    pub timestamp: f32,
    pub delta: f32,
    pub acceleration: [f32; 3],
    pub force_position_error: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PositionEvaluation {
    pub base_position_error: bool,
    pub base_local_reconciliation: bool,
    pub use_min_correction_interval: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PositionBackendDecision {
    Skip,
    Evaluate(PositionEvaluation),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AuthoritativeMovement {
    pub world_location: [f32; 3],
    pub replicated_movement: ReplicatedMovement,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reconciliation {
    pub applied: bool,
    pub authoritative: AuthoritativeMovement,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CorrectionSnapshot {
    pub correction: ClientMoveCorrection,
    pub authoritative: AuthoritativeMovement,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MovementBackendError {
    Unavailable(&'static str),
    Failed(String),
}

impl fmt::Display for MovementBackendError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(name) => write!(formatter, "movement backend unavailable: {name}"),
            Self::Failed(message) => write!(formatter, "movement backend failed: {message}"),
        }
    }
}

impl std::error::Error for MovementBackendError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreTimestampGate {
    Open,
    Closed,
}

pub trait MovementBackend {
    fn pre_timestamp_gate(
        &mut self,
        event: &ServerMovePackedEvent,
        slot: MovementSlot,
    ) -> Result<PreTimestampGate, MovementBackendError>;

    fn world_clock(
        &mut self,
        event: &ServerMovePackedEvent,
    ) -> Result<WorldClock, MovementBackendError>;

    fn time_smoothing_config(
        &mut self,
    ) -> Result<Option<TimeSmoothingConfig>, MovementBackendError>;

    fn controller_decision(
        &mut self,
        event: &ServerMovePackedEvent,
        slot: MovementSlot,
        timestamp: f32,
    ) -> Result<ControllerDecision, MovementBackendError>;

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

    fn response_server_time(&mut self) -> Result<f32, MovementBackendError>;
}

pub trait SavedMoveBackend {
    fn subtract_timestamps(&mut self, subtract: f32) -> Result<(), MovementBackendError>;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SavedMoveTimestampStore {
    pub first: Vec<f32>,
    pub second: Vec<f32>,
}

impl SavedMoveBackend for SavedMoveTimestampStore {
    fn subtract_timestamps(&mut self, subtract: f32) -> Result<(), MovementBackendError> {
        adjust_saved_move_timestamps(&mut self.first, subtract);
        adjust_saved_move_timestamps(&mut self.second, subtract);
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovementRuntimeConfig {
    pub timestamp_window: f32,
    pub min_ack_interval: f32,
    pub min_correction_interval: f32,
    pub max_correction_interval: f32,
    pub use_min_correction_interval: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubmovementDisposition {
    PreTimestampGateClosed,
    Dropped,
    Processed,
    ControllerRejected,
    PositionSkipped,
    NoResponse,
    CorrectionPending,
    Accepted,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SubmovementResult {
    pub slot: MovementSlot,
    pub timestamp: f32,
    pub pre_timestamp_gate: PreTimestampGate,
    pub timestamp_decision: Option<TimestampDecision>,
    pub delta: Option<f32>,
    pub controller: Option<ControllerDecision>,
    pub simulated: bool,
    pub disposition: SubmovementDisposition,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AcceptedMovement {
    pub timestamp: f32,
    pub reconciliation_applied: bool,
    pub authoritative: AuthoritativeMovement,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MovementRuntimeResponse {
    pub response: ClientMoveResponsePacked,
    pub authoritative: AuthoritativeMovement,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MovementRuntimeOutcome {
    pub submovements: Vec<SubmovementResult>,
    pub accepted: Option<AcceptedMovement>,
    pub response: Option<MovementRuntimeResponse>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MovementRuntimeError {
    InvalidChannel(u32),
    UnexpectedChannel {
        expected: u32,
        actual: u32,
    },
    Backend {
        operation: &'static str,
        error: MovementBackendError,
    },
    MissingReconciliation {
        timestamp_bits: u32,
    },
    CorrectionTimestampMismatch {
        expected_bits: u32,
        actual_bits: u32,
    },
    UnexpectedLegacyResponse,
}

impl fmt::Display for MovementRuntimeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidChannel(channel) => {
                write!(
                    formatter,
                    "movement runtime channel {channel} is outside 1..=1023"
                )
            }
            Self::UnexpectedChannel { expected, actual } => write!(
                formatter,
                "movement event arrived on channel {actual}, expected {expected}"
            ),
            Self::Backend { operation, error } => {
                write!(formatter, "movement backend {operation} failed: {error}")
            }
            Self::MissingReconciliation { timestamp_bits } => write!(
                formatter,
                "movement ACK {timestamp_bits:#010x} has no validated reconciliation"
            ),
            Self::CorrectionTimestampMismatch {
                expected_bits,
                actual_bits,
            } => write!(
                formatter,
                "movement correction timestamp {actual_bits:#010x} does not match {expected_bits:#010x}"
            ),
            Self::UnexpectedLegacyResponse => {
                formatter.write_str("packed movement runtime produced a legacy response")
            }
        }
    }
}

impl std::error::Error for MovementRuntimeError {}

#[derive(Clone, Debug)]
pub struct MovementRuntime {
    channel_index: u32,
    config: MovementRuntimeConfig,
    use_min_correction_interval: bool,
    validator: MovementValidator,
    prediction: PredictionState,
    ack_authoritative: Option<AuthoritativeMovement>,
}

impl MovementRuntime {
    pub fn new(
        channel_index: u32,
        config: MovementRuntimeConfig,
        validator: MovementValidator,
        prediction: PredictionState,
    ) -> Result<Self, MovementRuntimeError> {
        if channel_index == 0 || channel_index >= 1024 {
            return Err(MovementRuntimeError::InvalidChannel(channel_index));
        }
        Ok(Self {
            channel_index,
            config,
            use_min_correction_interval: config.use_min_correction_interval,
            validator,
            prediction,
            ack_authoritative: None,
        })
    }

    pub fn validator(&self) -> &MovementValidator {
        &self.validator
    }

    pub fn prediction(&self) -> &PredictionState {
        &self.prediction
    }

    pub fn use_min_correction_interval(&self) -> bool {
        self.use_min_correction_interval
    }

    pub fn process_event<B: MovementBackend, S: SavedMoveBackend>(
        &mut self,
        event: &ServerMovePackedEvent,
        backend: &mut B,
        saved_moves: &mut S,
    ) -> Result<MovementRuntimeOutcome, MovementRuntimeError> {
        if event.channel_index != self.channel_index {
            return Err(MovementRuntimeError::UnexpectedChannel {
                expected: self.channel_index,
                actual: event.channel_index,
            });
        }
        let mut clock = None;
        let stages = [
            (MovementSlot::Old, event.movement.old.as_ref()),
            (
                MovementSlot::Pending,
                event
                    .movement
                    .pending
                    .as_ref()
                    .map(|pending| &pending.movement),
            ),
            (MovementSlot::Current, Some(&event.movement.current.common)),
        ];
        let mut submovements = Vec::new();
        let mut accepted = None;
        for (slot, common) in stages {
            let Some(common) = common else {
                continue;
            };
            let gate = map_backend(
                "pre_timestamp_gate",
                backend.pre_timestamp_gate(event, slot),
            )?;
            if gate == PreTimestampGate::Closed {
                submovements.push(SubmovementResult {
                    slot,
                    timestamp: common.timestamp,
                    pre_timestamp_gate: gate,
                    timestamp_decision: None,
                    delta: None,
                    controller: None,
                    simulated: false,
                    disposition: SubmovementDisposition::PreTimestampGateClosed,
                });
                continue;
            }
            let stage_clock = match clock {
                Some(clock) => clock,
                None => {
                    let value = map_backend("world_clock", backend.world_clock(event))?;
                    clock = Some(value);
                    value
                }
            };
            submovements.push(self.process_submovement(
                event,
                slot,
                common,
                stage_clock,
                backend,
                saved_moves,
                &mut accepted,
            )?);
        }
        let response = self.pump_response(event, backend)?;
        Ok(MovementRuntimeOutcome {
            submovements,
            accepted,
            response,
        })
    }

    fn process_submovement<B: MovementBackend, S: SavedMoveBackend>(
        &mut self,
        event: &ServerMovePackedEvent,
        slot: MovementSlot,
        common: &MovementCommon,
        clock: WorldClock,
        backend: &mut B,
        saved_moves: &mut S,
        accepted: &mut Option<AcceptedMovement>,
    ) -> Result<SubmovementResult, MovementRuntimeError> {
        let timestamp = common.timestamp;
        let timestamp_decision = self.validator.check_packed_submovement(
            timestamp,
            common.acceleration[2],
            TimestampRuntime {
                timestamp_window: self.config.timestamp_window,
                server_time: clock.server_time,
            },
        );
        let mut result = SubmovementResult {
            slot,
            timestamp,
            pre_timestamp_gate: PreTimestampGate::Open,
            timestamp_decision: Some(timestamp_decision),
            delta: None,
            controller: None,
            simulated: false,
            disposition: SubmovementDisposition::Dropped,
        };
        if timestamp_decision == TimestampDecision::Drop {
            return Ok(result);
        }

        match timestamp_decision {
            TimestampDecision::Drop => unreachable!(),
            TimestampDecision::ProceedWithTimeSmoothing => {
                if !ucomiss_equal_or_unordered(0.0, self.prediction.last_smoothing_server_time) {
                    let config =
                        map_backend("time_smoothing_config", backend.time_smoothing_config())?;
                    if let Some(config) = config {
                        apply_native_time_smoothing(
                            timestamp,
                            self.validator.timestamp.current_timestamp,
                            clock,
                            config,
                            &mut self.prediction,
                        );
                    }
                }
            }
            TimestampDecision::ProceedAfterDriftReset {
                saved_move_subtract,
            } => {
                map_backend(
                    "saved_move_drift_reset",
                    saved_moves.subtract_timestamps(saved_move_subtract),
                )?;
            }
        }

        let controller = map_backend(
            "controller_decision",
            backend.controller_decision(event, slot, timestamp),
        )?;
        result.controller = Some(controller);
        let acceleration = if controller == ControllerDecision::Rejected {
            [0.0; 3]
        } else {
            common.acceleration
        };
        let delta = self.packed_delta(timestamp, clock);
        result.delta = Some(delta);

        if self
            .validator
            .timestamp
            .commit_packed_current_timestamp(timestamp, delta)
        {
            self.prediction.accumulated_delta_seconds += f64::from(delta);
            self.prediction.last_server_time = clock.server_time;
            self.prediction.last_smoothing_server_time = clock.server_time;
        }

        if controller == ControllerDecision::Rejected && delta > 0.0 {
            result.disposition = SubmovementDisposition::ControllerRejected;
            return Ok(result);
        }

        if delta > 0.0 {
            let allowed = map_backend(
                "simulation_allowed",
                backend.simulation_allowed(event, slot, timestamp),
            )?;
            if allowed {
                map_backend(
                    "simulate",
                    backend.simulate(event, slot, timestamp, delta, acceleration),
                )?;
                result.simulated = true;
            }
        }

        if slot != MovementSlot::Current {
            result.disposition = SubmovementDisposition::Processed;
            return Ok(result);
        }

        let request = PositionRequest {
            timestamp,
            delta,
            acceleration,
            force_position_error: self.prediction.force_position_error,
        };
        let decision = map_backend(
            "position_decision",
            backend.position_decision(event, request),
        )?;
        let PositionBackendDecision::Evaluate(evaluation) = decision else {
            result.disposition = SubmovementDisposition::PositionSkipped;
            return Ok(result);
        };
        self.use_min_correction_interval = evaluation.use_min_correction_interval;
        let disposition = self.validator.resolve_position(
            timestamp,
            PositionRuntime {
                force_position_error: request.force_position_error,
                base_position_error: evaluation.base_position_error,
                base_local_reconciliation: evaluation.base_local_reconciliation,
                acceleration_z: acceleration[2],
                client_location: common.location,
                packed_movement_rpcs: true,
                server_time: clock.server_time,
            },
        );
        self.prediction.force_position_error = false;

        match disposition {
            PositionDisposition::ClientErrorAndQueueCorrection => {
                self.ack_authoritative = None;
                result.disposition = SubmovementDisposition::CorrectionPending;
            }
            PositionDisposition::NoResponseChange => {
                result.disposition = SubmovementDisposition::NoResponse;
            }
            PositionDisposition::ReconcileAndQueueAck => {
                let reconciliation =
                    match map_backend("reconcile", backend.reconcile(event, request)) {
                        Ok(reconciliation) => reconciliation,
                        Err(error) => {
                            self.validator.response.pending = PendingResponse::None;
                            self.ack_authoritative = None;
                            return Err(error);
                        }
                    };
                self.ack_authoritative = Some(reconciliation.authoritative);
                *accepted = Some(AcceptedMovement {
                    timestamp,
                    reconciliation_applied: reconciliation.applied,
                    authoritative: reconciliation.authoritative,
                });
                result.disposition = SubmovementDisposition::Accepted;
            }
        }
        Ok(result)
    }

    fn packed_delta(&self, timestamp: f32, clock: WorldClock) -> f32 {
        if let Some(fixed_delta) = self.prediction.fixed_delta {
            return fixed_delta;
        }
        let timestamp_delta = timestamp - self.validator.timestamp.current_timestamp;
        let world_delta = clock.character_delta_seconds() * self.prediction.time_scale;
        sse_min(timestamp_delta, world_delta)
    }

    fn pump_response<B: MovementBackend>(
        &mut self,
        event: &ServerMovePackedEvent,
        backend: &mut B,
    ) -> Result<Option<MovementRuntimeResponse>, MovementRuntimeError> {
        if self.validator.response.pending == PendingResponse::None {
            return Ok(None);
        }
        let server_time = map_backend("response_server_time", backend.response_server_time())?;
        let action = self.validator.pump_response(ResponseRuntime {
            server_time,
            min_ack_interval: self.config.min_ack_interval,
            min_correction_interval: self.config.min_correction_interval,
            max_correction_interval: self.config.max_correction_interval,
            use_min_correction_interval: self.use_min_correction_interval,
            packed_movement_rpcs: true,
        });
        match action {
            ResponseAction::None => {
                self.ack_authoritative = None;
                Ok(None)
            }
            ResponseAction::Ack {
                timestamp,
                protocol: ResponseProtocol::Packed,
            } => {
                let authoritative = self.ack_authoritative.take().ok_or(
                    MovementRuntimeError::MissingReconciliation {
                        timestamp_bits: timestamp.to_bits(),
                    },
                )?;
                Ok(Some(MovementRuntimeResponse {
                    response: ClientMoveResponsePacked::Ack { timestamp },
                    authoritative,
                }))
            }
            ResponseAction::CorrectionRequired {
                timestamp,
                protocol: ResponseProtocol::Packed,
            } => {
                self.ack_authoritative = None;
                let snapshot = map_backend(
                    "correction_snapshot",
                    backend.correction_snapshot(event, timestamp),
                )?;
                if snapshot.correction.timestamp.to_bits() != timestamp.to_bits() {
                    return Err(MovementRuntimeError::CorrectionTimestampMismatch {
                        expected_bits: timestamp.to_bits(),
                        actual_bits: snapshot.correction.timestamp.to_bits(),
                    });
                }
                Ok(Some(MovementRuntimeResponse {
                    response: ClientMoveResponsePacked::Correction(snapshot.correction),
                    authoritative: snapshot.authoritative,
                }))
            }
            ResponseAction::Ack {
                protocol: ResponseProtocol::Legacy,
                ..
            }
            | ResponseAction::CorrectionRequired {
                protocol: ResponseProtocol::Legacy,
                ..
            } => Err(MovementRuntimeError::UnexpectedLegacyResponse),
        }
    }
}

pub fn apply_native_time_smoothing(
    timestamp: f32,
    current_timestamp: f32,
    clock: WorldClock,
    config: TimeSmoothingConfig,
    state: &mut PredictionState,
) {
    if !config.enabled_2ac || ucomiss_equal_or_unordered(0.0, state.last_smoothing_server_time) {
        return;
    }

    let old_average = state.smoothing_average_88;
    let mut real_delta = clock.server_time - state.last_server_time;
    real_delta *= clock.owner_time_dilation;
    let mut error = timestamp - current_timestamp;
    error -= real_delta;
    let average = old_average + error;
    let total_error = error + state.smoothing_total_84;
    state.smoothing_total_84 = total_error;

    let mut x1 = average;
    let x0;
    let mut x2 = error;
    if config.decay_2bc > 0.0 {
        let decay = config.decay_2bc * real_delta;
        if average > 0.0 {
            x1 = sse_max(average - decay, 0.0);
            x1 = sse_max(x1, config.floor_2b4);
            x0 = x1;
            x2 = (x1 / average) * error;
        } else {
            x1 = sse_min(decay + average, 0.0);
            x0 = sse_max(config.floor_2b4, x1);
            x1 = x0;
            if !ucomiss_equal_or_unordered(average, 0.0) {
                x2 = (x1 / average) * error;
            }
        }
    } else {
        x0 = sse_max(config.floor_2b4, x1);
        x1 = x0;
        if !ucomiss_equal_or_unordered(average, 0.0) {
            x2 = (x1 / average) * error;
        }
    }

    if state.fixed_delta.is_none() || !(old_average > 0.0) {
        state.fixed_delta = None;
        if !(x0 > config.threshold_2b0) {
            state.smoothing_average_88 = x0;
            return;
        }
        if !config.allow_fixed_2ad {
            state.smoothing_average_88 = 0.0;
            return;
        }
        x1 = x0 - x2;
        state.smoothing_average_88 = x1;
        state.fixed_delta = Some(0.0);
    }

    if config.force_position_error_2c0 {
        state.force_position_error = true;
    }

    let positive_real_delta = real_delta > 0.0;
    let mut max_delta = clock.character_delta_seconds();
    max_delta *= state.time_scale;
    let raw_timestamp_delta = timestamp - current_timestamp;
    max_delta = sse_min(max_delta, raw_timestamp_delta);
    let mut accumulator = state.smoothing_accumulator_94;
    if !positive_real_delta {
        accumulator += max_delta;
        state.smoothing_accumulator_94 = accumulator;
    }
    accumulator += max_delta;
    accumulator = sse_min(accumulator, real_delta);
    if !(accumulator >= 0.0) {
        accumulator = 0.0;
    }
    if positive_real_delta {
        state.smoothing_accumulator_94 = 0.0;
    }

    let mut ratio = 0.0;
    if config.ratio_2b8 >= 0.0 {
        ratio = sse_min(config.ratio_2b8, 1.0);
    }
    let average_before = state.smoothing_average_88;
    let mut adjustment = ratio * accumulator;
    adjustment = sse_min(adjustment, average_before);
    let mut fixed_delta = accumulator - adjustment;
    if !(fixed_delta >= MIN_TIMESTAMP_INCREMENT) {
        fixed_delta = MIN_TIMESTAMP_INCREMENT;
    }
    state.fixed_delta = Some(fixed_delta);
    state.smoothing_average_88 = average_before - (accumulator - fixed_delta);
}

fn map_backend<T>(
    operation: &'static str,
    result: Result<T, MovementBackendError>,
) -> Result<T, MovementRuntimeError> {
    result.map_err(|error| MovementRuntimeError::Backend { operation, error })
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
