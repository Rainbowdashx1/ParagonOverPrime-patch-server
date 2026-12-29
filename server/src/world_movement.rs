#![forbid(unsafe_code)]

use crate::movement_dispatch::ServerMovePackedEvent;
use crate::movement_rpc::ClientMoveCorrection;
use crate::movement_runtime::{
    AuthoritativeMovement, ControllerDecision, CorrectionSnapshot, MovementBackendError,
    MovementSlot, PositionBackendDecision, PositionEvaluation, PositionRequest, PreTimestampGate,
    Reconciliation, WorldClock,
};
use crate::session_movement::{
    SessionClockBackend, SessionControllerBackend, SessionPositionBackend, SessionSimulationBackend,
};
use crate::spawn::Vec3;
use crate::unreal::{NetObjectReference, NetworkName};
use crate::world_state::WorldCharacters;
use std::cell::{RefCell, RefMut};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldTick {
    pub server_time: f32,
    pub game_state_delta_seconds: f32,
    pub owner_time_dilation: f32,
}

impl WorldTick {
    pub const fn world_clock(self) -> WorldClock {
        WorldClock {
            server_time: self.server_time,
            game_state_delta_seconds: self.game_state_delta_seconds,
            owner_time_dilation: self.owner_time_dilation,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldControllerVerdict {
    pub content_index: usize,
    pub slot: MovementSlot,
    pub timestamp: f32,
    pub accepted: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum WorldControllerState {
    Absent,
    Present(Vec<WorldControllerVerdict>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldPreTimestampGate {
    pub content_index: usize,
    pub slot: MovementSlot,
    pub virtual_5e0: bool,
    pub movement_8a: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldSimulationStep {
    pub content_index: usize,
    pub slot: MovementSlot,
    pub timestamp: f32,
    pub delta: f32,
    pub acceleration: [f32; 3],
    pub allowed: bool,
    pub authoritative: Option<AuthoritativeMovement>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WorldPositionFrame {
    pub content_index: usize,
    pub timestamp: f32,
    pub delta: f32,
    pub acceleration: [f32; 3],
    pub resolved_client_location: [f32; 3],
    pub client_error_check_disabled: bool,
    pub network_position_error: bool,
    pub base_local_reconciliation: bool,
    pub server_movement_mode: u8,
    pub large_correction: bool,
    pub server_base: Option<NetObjectReference>,
    pub server_bone: Option<NetworkName>,
    pub transformed: Option<AuthoritativeMovement>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum WorldPositionSnapshot {
    Skip {
        content_index: usize,
        timestamp: f32,
    },
    Evaluate(WorldPositionFrame),
}

#[derive(Clone, Debug, PartialEq)]
pub struct WorldCorrectionSnapshot {
    pub content_index: usize,
    pub timestamp: f32,
    pub correction: ClientMoveCorrection,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WorldMoveEventState {
    pub tick: WorldTick,
    pub controller: WorldControllerState,
    pub pre_timestamp_gates: Vec<WorldPreTimestampGate>,
    pub simulation: Vec<WorldSimulationStep>,
    pub position: WorldPositionSnapshot,
    pub correction: Option<WorldCorrectionSnapshot>,
}

pub struct WorldMovement<'a> {
    player_id: u32,
    characters: &'a mut WorldCharacters,
    event: Option<WorldMoveEventState>,
    pending_simulation: Option<WorldSimulationStep>,
    pending_position: Option<WorldPositionFrame>,
}

impl<'a> WorldMovement<'a> {
    pub fn new(player_id: u32, characters: &'a mut WorldCharacters) -> Self {
        Self {
            player_id,
            characters,
            event: None,
            pending_simulation: None,
            pending_position: None,
        }
    }

    pub const fn player_id(&self) -> u32 {
        self.player_id
    }

    pub fn prepare_event(&mut self, event: WorldMoveEventState) {
        self.event = Some(event);
        self.pending_simulation = None;
        self.pending_position = None;
    }

    pub fn clear_event(&mut self) {
        self.event = None;
        self.pending_simulation = None;
        self.pending_position = None;
    }

    pub fn backends(shared: &RefCell<Self>) -> WorldMovementBackends<'_, 'a> {
        WorldMovementBackends {
            clock: WorldSessionClock { state: shared },
            controller: WorldSessionController { state: shared },
            simulation: WorldSessionSimulation { state: shared },
            position: WorldSessionPosition { state: shared },
        }
    }

    fn event(&self) -> Result<&WorldMoveEventState, MovementBackendError> {
        self.event
            .as_ref()
            .ok_or(MovementBackendError::Unavailable("world_movement_event"))
    }

    fn event_mut(&mut self) -> Result<&mut WorldMoveEventState, MovementBackendError> {
        self.event
            .as_mut()
            .ok_or(MovementBackendError::Unavailable("world_movement_event"))
    }

    fn world_location(&self) -> Result<[f32; 3], MovementBackendError> {
        let character = self
            .characters
            .get(self.player_id)
            .ok_or(MovementBackendError::Unavailable("world_character"))?;
        Ok([
            character.location.x,
            character.location.y,
            character.location.z,
        ])
    }

    fn authoritative(&self) -> Result<AuthoritativeMovement, MovementBackendError> {
        let character = self
            .characters
            .get(self.player_id)
            .ok_or(MovementBackendError::Unavailable("world_character"))?;
        let replicated_movement =
            character
                .replicated_movement
                .ok_or(MovementBackendError::Unavailable(
                    "world_replicated_movement",
                ))?;
        let authoritative = AuthoritativeMovement {
            world_location: [
                character.location.x,
                character.location.y,
                character.location.z,
            ],
            replicated_movement,
        };
        Ok(authoritative)
    }

    fn commit(
        &mut self,
        authoritative: AuthoritativeMovement,
    ) -> Result<AuthoritativeMovement, MovementBackendError> {
        self.characters
            .set_movement_state(
                self.player_id,
                Vec3::new(
                    authoritative.world_location[0],
                    authoritative.world_location[1],
                    authoritative.world_location[2],
                ),
                authoritative.replicated_movement,
            )
            .map_err(|_| MovementBackendError::Unavailable("world_character"))?;
        Ok(authoritative)
    }
}

pub struct WorldMovementBackends<'a, 'world> {
    pub clock: WorldSessionClock<'a, 'world>,
    pub controller: WorldSessionController<'a, 'world>,
    pub simulation: WorldSessionSimulation<'a, 'world>,
    pub position: WorldSessionPosition<'a, 'world>,
}

pub struct WorldSessionClock<'a, 'world> {
    state: &'a RefCell<WorldMovement<'world>>,
}

pub struct WorldSessionController<'a, 'world> {
    state: &'a RefCell<WorldMovement<'world>>,
}

pub struct WorldSessionSimulation<'a, 'world> {
    state: &'a RefCell<WorldMovement<'world>>,
}

pub struct WorldSessionPosition<'a, 'world> {
    state: &'a RefCell<WorldMovement<'world>>,
}

impl SessionClockBackend for WorldSessionClock<'_, '_> {
    fn world_clock(
        &mut self,
        _event: &ServerMovePackedEvent,
    ) -> Result<WorldClock, MovementBackendError> {
        let state = borrow_state(self.state)?;
        Ok(state.event()?.tick.world_clock())
    }

    fn response_server_time(&mut self) -> Result<f32, MovementBackendError> {
        let state = borrow_state(self.state)?;
        Ok(state.event()?.tick.server_time)
    }
}

impl SessionControllerBackend for WorldSessionController<'_, '_> {
    fn controller_decision(
        &mut self,
        event: &ServerMovePackedEvent,
        slot: MovementSlot,
        timestamp: f32,
    ) -> Result<ControllerDecision, MovementBackendError> {
        let mut state = borrow_state(self.state)?;
        let verdicts = match &mut state.event_mut()?.controller {
            WorldControllerState::Absent => return Ok(ControllerDecision::Absent),
            WorldControllerState::Present(verdicts) => verdicts,
        };
        let index = verdicts
            .iter()
            .position(|verdict| {
                verdict.content_index == event.content_index
                    && verdict.slot == slot
                    && same_float(verdict.timestamp, timestamp)
            })
            .ok_or(MovementBackendError::Unavailable("world_controller_d20"))?;
        if verdicts.remove(index).accepted {
            Ok(ControllerDecision::Accepted)
        } else {
            Ok(ControllerDecision::Rejected)
        }
    }
}

impl SessionSimulationBackend for WorldSessionSimulation<'_, '_> {
    fn pre_timestamp_gate(
        &mut self,
        event: &ServerMovePackedEvent,
        slot: MovementSlot,
    ) -> Result<PreTimestampGate, MovementBackendError> {
        let mut state = borrow_state(self.state)?;
        let index = state
            .event()?
            .pre_timestamp_gates
            .iter()
            .position(|gate| gate.content_index == event.content_index && gate.slot == slot)
            .ok_or(MovementBackendError::Unavailable(
                "world_pre_timestamp_gate",
            ))?;
        let gate = state.event_mut()?.pre_timestamp_gates.remove(index);
        if gate.virtual_5e0 && gate.movement_8a {
            Ok(PreTimestampGate::Open)
        } else {
            Ok(PreTimestampGate::Closed)
        }
    }

    fn simulation_allowed(
        &mut self,
        event: &ServerMovePackedEvent,
        slot: MovementSlot,
        timestamp: f32,
    ) -> Result<bool, MovementBackendError> {
        let mut state = borrow_state(self.state)?;
        if state
            .pending_simulation
            .as_ref()
            .is_some_and(|pending| pending.allowed)
        {
            return Err(MovementBackendError::Failed(
                "world simulation gate replaced an uncommitted physics step".into(),
            ));
        }
        let index = state
            .event()?
            .simulation
            .iter()
            .position(|step| {
                step.content_index == event.content_index
                    && step.slot == slot
                    && same_float(step.timestamp, timestamp)
            })
            .ok_or(MovementBackendError::Unavailable("world_simulation_gate"))?;
        let step = state.event_mut()?.simulation.remove(index);
        let allowed = step.allowed;
        state.pending_simulation = Some(step);
        Ok(allowed)
    }

    fn simulate(
        &mut self,
        event: &ServerMovePackedEvent,
        slot: MovementSlot,
        timestamp: f32,
        delta: f32,
        acceleration: [f32; 3],
    ) -> Result<(), MovementBackendError> {
        let mut state = borrow_state(self.state)?;
        let step = state
            .pending_simulation
            .take()
            .ok_or(MovementBackendError::Unavailable("world_simulation_step"))?;
        if !simulation_request_matches(&step, event, slot, timestamp, delta, acceleration) {
            return Err(MovementBackendError::Failed(
                "world simulation step does not match the runtime request".into(),
            ));
        }
        if !step.allowed {
            return Err(MovementBackendError::Failed(
                "world simulation was requested after a closed gate".into(),
            ));
        }
        let authoritative = step.authoritative.ok_or(MovementBackendError::Unavailable(
            "world_simulation_authoritative",
        ))?;
        state.commit(authoritative)?;
        Ok(())
    }
}

impl SessionPositionBackend for WorldSessionPosition<'_, '_> {
    fn position_decision(
        &mut self,
        event: &ServerMovePackedEvent,
        request: PositionRequest,
    ) -> Result<PositionBackendDecision, MovementBackendError> {
        let mut state = borrow_state(self.state)?;
        let snapshot = state.event()?.position.clone();
        match snapshot {
            WorldPositionSnapshot::Skip {
                content_index,
                timestamp,
            } => {
                if content_index != event.content_index || !same_float(timestamp, request.timestamp)
                {
                    return Err(position_mismatch());
                }
                state.pending_position = None;
                Ok(PositionBackendDecision::Skip)
            }
            WorldPositionSnapshot::Evaluate(frame) => {
                if !position_request_matches(&frame, event, request) {
                    return Err(position_mismatch());
                }
                let evaluation = position_evaluation(
                    &frame,
                    event.movement.current.movement_mode,
                    request.force_position_error,
                );
                state.pending_position = Some(frame);
                Ok(PositionBackendDecision::Evaluate(evaluation))
            }
        }
    }

    fn reconcile(
        &mut self,
        event: &ServerMovePackedEvent,
        request: PositionRequest,
    ) -> Result<Reconciliation, MovementBackendError> {
        let mut state = borrow_state(self.state)?;
        let frame = state
            .pending_position
            .take()
            .ok_or(MovementBackendError::Unavailable(
                "world_reconciliation_frame",
            ))?;
        if !position_request_matches(&frame, event, request) {
            return Err(position_mismatch());
        }

        let server_location = state.world_location()?;
        let (effective_base, effective_bone) =
            if event.movement.current.base.is_none() && event.movement.current.movement_mode == 1 {
                (frame.server_base.clone(), frame.server_bone.clone())
            } else {
                (
                    event.movement.current.base.clone(),
                    event.movement.current.bone.clone(),
                )
            };
        let position_equal =
            (0..3).all(|axis| server_location[axis] - frame.resolved_client_location[axis] == 0.0);
        let no_op = position_equal
            && frame.server_movement_mode == event.movement.current.movement_mode
            && frame.server_base == effective_base
            && frame.server_bone == effective_bone;
        if no_op {
            return Ok(Reconciliation {
                applied: false,
                authoritative: state.authoritative()?,
            });
        }

        let authoritative = frame.transformed.ok_or(MovementBackendError::Unavailable(
            "world_reconciliation_transform",
        ))?;
        let authoritative = state.commit(authoritative)?;
        Ok(Reconciliation {
            applied: true,
            authoritative,
        })
    }

    fn correction_snapshot(
        &mut self,
        event: &ServerMovePackedEvent,
        timestamp: f32,
    ) -> Result<CorrectionSnapshot, MovementBackendError> {
        let mut state = borrow_state(self.state)?;
        let snapshot =
            state
                .event_mut()?
                .correction
                .take()
                .ok_or(MovementBackendError::Unavailable(
                    "world_correction_snapshot",
                ))?;
        if snapshot.content_index != event.content_index
            || !same_float(snapshot.timestamp, timestamp)
            || !same_float(snapshot.correction.timestamp, timestamp)
        {
            return Err(MovementBackendError::Failed(
                "world correction snapshot does not match the pending timestamp".into(),
            ));
        }
        let authoritative = state.authoritative()?;
        if !same_vector(snapshot.correction.location, authoritative.world_location) {
            return Err(MovementBackendError::Failed(
                "world correction location does not match authoritative state".into(),
            ));
        }
        if !same_vector(
            snapshot.correction.velocity,
            authoritative.replicated_movement.linear_velocity,
        ) {
            return Err(MovementBackendError::Failed(
                "world correction velocity does not match ReplicatedMovement".into(),
            ));
        }
        Ok(CorrectionSnapshot {
            correction: snapshot.correction,
            authoritative,
        })
    }
}

fn borrow_state<'a, 'world>(
    state: &'a RefCell<WorldMovement<'world>>,
) -> Result<RefMut<'a, WorldMovement<'world>>, MovementBackendError> {
    state.try_borrow_mut().map_err(|_| {
        MovementBackendError::Failed("world movement state is already borrowed".into())
    })
}

fn simulation_request_matches(
    step: &WorldSimulationStep,
    event: &ServerMovePackedEvent,
    slot: MovementSlot,
    timestamp: f32,
    delta: f32,
    acceleration: [f32; 3],
) -> bool {
    step.content_index == event.content_index
        && step.slot == slot
        && same_float(step.timestamp, timestamp)
        && same_float(step.delta, delta)
        && same_vector(step.acceleration, acceleration)
}

fn position_request_matches(
    frame: &WorldPositionFrame,
    event: &ServerMovePackedEvent,
    request: PositionRequest,
) -> bool {
    frame.content_index == event.content_index
        && same_float(frame.timestamp, request.timestamp)
        && same_float(frame.delta, request.delta)
        && same_vector(frame.acceleration, request.acceleration)
}

fn position_evaluation(
    frame: &WorldPositionFrame,
    received_movement_mode: u8,
    force_position_error: bool,
) -> PositionEvaluation {
    let mode_mismatch = frame.server_movement_mode != received_movement_mode;
    let base_position_error =
        !frame.client_error_check_disabled && (mode_mismatch || frame.network_position_error);
    let use_min_correction_interval =
        force_position_error || (base_position_error && (mode_mismatch || frame.large_correction));
    PositionEvaluation {
        base_position_error,
        base_local_reconciliation: frame.base_local_reconciliation,
        use_min_correction_interval,
    }
}

fn position_mismatch() -> MovementBackendError {
    MovementBackendError::Failed(
        "world position snapshot does not match the runtime request".into(),
    )
}

fn same_float(left: f32, right: f32) -> bool {
    left.to_bits() == right.to_bits()
}

fn same_vector(left: [f32; 3], right: [f32; 3]) -> bool {
    (0..3).all(|axis| same_float(left[axis], right[axis]))
}
