#![forbid(unsafe_code)]

pub const MIN_TIMESTAMP_INCREMENT: f32 = f32::from_bits(0x3586_37bd);
pub const SAVED_MOVE_TIMESTAMP_SENTINEL: f32 = f32::from_bits(0xff7f_c99e);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimestampState {
    pub current_timestamp: f32,
    pub previous_timestamp: Option<f32>,
    pub is_old_move: Option<bool>,
    pub last_drift_reset_server_time: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimestampRuntime {
    pub timestamp_window: f32,
    pub server_time: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TimestampDecision {
    Drop,
    ProceedWithTimeSmoothing,
    ProceedAfterDriftReset { saved_move_subtract: f32 },
}

impl TimestampState {
    pub fn check(&mut self, timestamp: f32, runtime: TimestampRuntime) -> TimestampDecision {
        let mut is_old_move = Some(false);
        let decision;

        if !(timestamp > 0.0) || !timestamp.is_finite() {
            is_old_move = self
                .previous_timestamp
                .map(|previous| comiss_below_or_unordered(timestamp, previous));
            decision = TimestampDecision::Drop;
        } else {
            let delta = timestamp - self.current_timestamp;
            let half_window = runtime.timestamp_window * 0.5;
            let absolute_delta = f32::from_bits(delta.to_bits() & 0x7fff_ffff);

            if !(absolute_delta > half_window) {
                if timestamp > self.current_timestamp && delta >= MIN_TIMESTAMP_INCREMENT {
                    decision = TimestampDecision::ProceedWithTimeSmoothing;
                } else {
                    is_old_move = self
                        .previous_timestamp
                        .map(|previous| comiss_below_or_unordered(timestamp, previous));
                    decision = TimestampDecision::Drop;
                }
            } else if delta < 0.0
                && runtime.server_time - self.last_drift_reset_server_time >= half_window
            {
                self.last_drift_reset_server_time = runtime.server_time;
                self.current_timestamp -= runtime.timestamp_window;
                decision = TimestampDecision::ProceedAfterDriftReset {
                    saved_move_subtract: runtime.timestamp_window,
                };
            } else {
                decision = TimestampDecision::Drop;
            }
        }

        self.is_old_move = is_old_move;
        self.previous_timestamp = Some(timestamp);
        decision
    }

    pub fn commit_packed_current_timestamp(&mut self, timestamp: f32, delta: f32) -> bool {
        if delta > 0.0 {
            self.current_timestamp = timestamp;
            true
        } else {
            false
        }
    }
}

pub fn adjust_saved_move_timestamps(timestamps: &mut [f32], subtract: f32) {
    for timestamp in timestamps {
        if !ucomiss_equal_or_unordered(*timestamp, SAVED_MOVE_TIMESTAMP_SENTINEL) {
            *timestamp -= subtract;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OverprimeState {
    pub position_error_gate_count: i32,
    pub position_error_gate_until: f32,
    pub forced_position_error_count: i32,
    pub local_reconciliation_override_count: i32,
    pub last_packed_timestamp: f32,
    pub packed_acceleration_z_is_one_or_unordered: bool,
}

impl OverprimeState {
    pub fn observe_packed_submovement(&mut self, timestamp: f32, acceleration_z: f32) {
        self.last_packed_timestamp = timestamp;
        self.packed_acceleration_z_is_one_or_unordered =
            ucomiss_equal_or_unordered(acceleration_z, 1.0);
    }

    pub fn position_error(
        &mut self,
        base_position_error: bool,
        acceleration_z: f32,
        server_time: f32,
    ) -> bool {
        if self.forced_position_error_count > 0 {
            self.forced_position_error_count = 0;
            return true;
        }
        if !base_position_error {
            return false;
        }
        if self.position_error_gate_until > 0.0 {
            if self.position_error_gate_until > server_time {
                return false;
            }
            self.position_error_gate_until = 0.0;
        }
        if self.position_error_gate_count > 0
            || ucomiss_equal_or_unordered(acceleration_z, 1.0)
            || ucomiss_equal_or_unordered(acceleration_z, -1.0)
        {
            return false;
        }
        true
    }

    pub fn local_reconciliation(&self, base_local_reconciliation: bool) -> bool {
        base_local_reconciliation || self.local_reconciliation_override_count > 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PendingResponse {
    None,
    Ack { timestamp: f32 },
    Correction { timestamp: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResponseState {
    pub pending: PendingResponse,
    pub last_ack_server_time: f32,
    pub last_correction_server_time: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PositionRuntime {
    pub force_position_error: bool,
    pub base_position_error: bool,
    pub base_local_reconciliation: bool,
    pub acceleration_z: f32,
    pub client_location: [f32; 3],
    pub packed_movement_rpcs: bool,
    pub server_time: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PositionDisposition {
    ClientErrorAndQueueCorrection,
    ReconcileAndQueueAck,
    NoResponseChange,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResponseProtocol {
    Packed,
    Legacy,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ResponseAction {
    None,
    Ack {
        timestamp: f32,
        protocol: ResponseProtocol,
    },
    CorrectionRequired {
        timestamp: f32,
        protocol: ResponseProtocol,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResponseRuntime {
    pub server_time: f32,
    pub min_ack_interval: f32,
    pub min_correction_interval: f32,
    pub max_correction_interval: f32,
    pub use_min_correction_interval: bool,
    pub packed_movement_rpcs: bool,
}

impl ResponseState {
    pub fn pump(&mut self, runtime: ResponseRuntime) -> ResponseAction {
        let pending = self.pending;
        self.pending = PendingResponse::None;
        let protocol = if runtime.packed_movement_rpcs {
            ResponseProtocol::Packed
        } else {
            ResponseProtocol::Legacy
        };

        match pending {
            PendingResponse::None => ResponseAction::None,
            PendingResponse::Ack { timestamp } => {
                let elapsed = runtime.server_time - self.last_ack_server_time;
                if elapsed > runtime.min_ack_interval {
                    self.last_ack_server_time = runtime.server_time;
                    ResponseAction::Ack {
                        timestamp,
                        protocol,
                    }
                } else {
                    ResponseAction::None
                }
            }
            PendingResponse::Correction { timestamp } => {
                let interval = if runtime.use_min_correction_interval {
                    sse_min(
                        runtime.max_correction_interval,
                        runtime.min_correction_interval,
                    )
                } else {
                    sse_max(
                        runtime.max_correction_interval,
                        runtime.min_correction_interval,
                    )
                };
                let elapsed = runtime.server_time - self.last_correction_server_time;
                if elapsed > interval {
                    self.last_correction_server_time = runtime.server_time;
                    ResponseAction::CorrectionRequired {
                        timestamp,
                        protocol,
                    }
                } else {
                    ResponseAction::None
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovementValidator {
    pub timestamp: TimestampState,
    pub overprime: OverprimeState,
    pub response: ResponseState,
}

impl MovementValidator {
    pub fn check_packed_submovement(
        &mut self,
        timestamp: f32,
        acceleration_z: f32,
        runtime: TimestampRuntime,
    ) -> TimestampDecision {
        self.overprime
            .observe_packed_submovement(timestamp, acceleration_z);
        self.timestamp.check(timestamp, runtime)
    }

    pub fn resolve_position(
        &mut self,
        timestamp: f32,
        runtime: PositionRuntime,
    ) -> PositionDisposition {
        if !runtime.packed_movement_rpcs
            && ucomiss_equal_or_unordered(runtime.client_location[0], 1.0)
            && ucomiss_equal_or_unordered(runtime.client_location[1], 2.0)
            && ucomiss_equal_or_unordered(runtime.client_location[2], 3.0)
        {
            return PositionDisposition::NoResponseChange;
        }
        if runtime.force_position_error
            || self.overprime.position_error(
                runtime.base_position_error,
                runtime.acceleration_z,
                runtime.server_time,
            )
        {
            self.response.pending = PendingResponse::Correction { timestamp };
            return PositionDisposition::ClientErrorAndQueueCorrection;
        }
        if self
            .overprime
            .local_reconciliation(runtime.base_local_reconciliation)
        {
            self.response.pending = PendingResponse::Ack { timestamp };
            return PositionDisposition::ReconcileAndQueueAck;
        }
        PositionDisposition::NoResponseChange
    }

    pub fn pump_response(&mut self, runtime: ResponseRuntime) -> ResponseAction {
        self.response.pump(runtime)
    }
}

fn comiss_below_or_unordered(left: f32, right: f32) -> bool {
    !(left > right)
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
