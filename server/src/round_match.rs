use crate::draft_state::{DraftRosterEntry, DraftStateInfo, initial_vs_ai_draft_state_from_roster};
use crate::round_handler::{
    RoundHandler, RoundHandlerDependency, RoundHandlerError, RoundHandlerOutput,
    RoundHandlerReplicationFields, RoundStatus,
};
use std::error::Error;
use std::fmt::{self, Display, Formatter};

#[derive(Clone, Debug, PartialEq)]
pub enum RoundMatchOutput {
    Round(RoundHandlerOutput),
    SyncDraftState(DraftStateInfo),
}

#[derive(Clone, Debug, PartialEq)]
pub enum RoundMatchError {
    Round(RoundHandlerError),
    EmptyRoster,
    RosterAlreadySynchronized,
    Roster(String),
}

impl Display for RoundMatchError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Round(error) => Display::fmt(error, formatter),
            Self::EmptyRoster => {
                formatter.write_str("VS_AI draft synchronization requires a roster")
            }
            Self::RosterAlreadySynchronized => {
                formatter.write_str("VS_AI roster cannot change after SyncDraftState21")
            }
            Self::Roster(error) => formatter.write_str(error),
        }
    }
}

impl Error for RoundMatchError {}

impl From<RoundHandlerError> for RoundMatchError {
    fn from(error: RoundHandlerError) -> Self {
        Self::Round(error)
    }
}

#[derive(Clone, Debug)]
pub struct RoundMatch {
    handler: RoundHandler,
    roster: Vec<DraftRosterEntry>,
    draft_state: Option<DraftStateInfo>,
}

impl RoundMatch {
    pub fn new_vs_ai(
        started_at_seconds: f64,
        roster: Vec<DraftRosterEntry>,
        game_mode: crate::round_handler::SelectedGameModeType,
    ) -> Result<(Self, Vec<RoundMatchOutput>), RoundMatchError> {
        let (handler, outputs) = RoundHandler::new_vs_ai(started_at_seconds, game_mode)?;
        Ok((
            Self {
                handler,
                roster,
                draft_state: None,
            },
            wrap_outputs(outputs),
        ))
    }

    pub const fn status(&self) -> RoundStatus {
        self.handler.status()
    }

    pub const fn countdown(&self) -> i32 {
        self.handler.countdown()
    }

    pub fn roster(&self) -> &[DraftRosterEntry] {
        &self.roster
    }

    pub fn draft_state(&self) -> Option<&DraftStateInfo> {
        self.draft_state.as_ref()
    }

    pub const fn replication_fields(&self) -> RoundHandlerReplicationFields {
        RoundHandlerReplicationFields::phase(self.handler.status(), self.handler.countdown())
    }

    pub fn snapshot(&self) -> Vec<RoundMatchOutput> {
        let mut outputs = Vec::new();
        if self.handler.status() != RoundStatus::Waiting {
            outputs.push(RoundMatchOutput::Round(RoundHandlerOutput::Rpc(
                crate::round_handler::RoundHandlerRpc::SyncGameModeType(self.handler.game_mode()),
            )));
        }
        if let Some(state) = &self.draft_state {
            outputs.push(RoundMatchOutput::SyncDraftState(state.clone()));
        }
        outputs.push(RoundMatchOutput::Round(RoundHandlerOutput::Properties(
            self.replication_fields(),
        )));
        outputs
    }

    pub fn set_roster(&mut self, roster: Vec<DraftRosterEntry>) -> Result<(), RoundMatchError> {
        if self.handler.draft_state_synchronized() {
            return Err(RoundMatchError::RosterAlreadySynchronized);
        }
        self.roster = roster;
        Ok(())
    }

    pub fn tick(&mut self, now_seconds: f64) -> Result<Vec<RoundMatchOutput>, RoundMatchError> {
        let mut outputs = match self.handler.tick(now_seconds) {
            Ok(outputs) => wrap_outputs(outputs),
            Err(RoundHandlerError::DraftStateSynchronizationRequired) => Vec::new(),
            Err(error) => return Err(error.into()),
        };
        if self.handler.pending_dependency() == Some(RoundHandlerDependency::SyncDraftState21)
            && !self.handler.draft_state_synchronized()
        {
            outputs.extend(self.synchronize_draft(now_seconds)?);
        }
        Ok(outputs)
    }

    pub fn synchronize_draft(
        &mut self,
        now_seconds: f64,
    ) -> Result<Vec<RoundMatchOutput>, RoundMatchError> {
        if self.handler.draft_state_synchronized() {
            return Ok(Vec::new());
        }
        if self.roster.is_empty() {
            return Err(RoundMatchError::EmptyRoster);
        }
        let state =
            initial_vs_ai_draft_state_from_roster(&self.roster).map_err(RoundMatchError::Roster)?;
        let outputs = self
            .handler
            .set_draft_state_synchronized(now_seconds, true)?;
        self.draft_state = Some(state.clone());
        let mut result = vec![RoundMatchOutput::SyncDraftState(state)];
        result.extend(wrap_outputs(outputs));
        Ok(result)
    }

    pub fn set_all_locked(
        &mut self,
        now_seconds: f64,
        all_locked: bool,
    ) -> Result<Vec<RoundMatchOutput>, RoundMatchError> {
        Ok(wrap_outputs(
            self.handler.set_all_locked(now_seconds, all_locked)?,
        ))
    }

    pub fn set_join_queue_pending(
        &mut self,
        now_seconds: f64,
        pending: bool,
    ) -> Result<Vec<RoundMatchOutput>, RoundMatchError> {
        Ok(wrap_outputs(
            self.handler.set_join_queue_pending(now_seconds, pending)?,
        ))
    }
}

fn wrap_outputs(outputs: Vec<RoundHandlerOutput>) -> Vec<RoundMatchOutput> {
    outputs.into_iter().map(RoundMatchOutput::Round).collect()
}
