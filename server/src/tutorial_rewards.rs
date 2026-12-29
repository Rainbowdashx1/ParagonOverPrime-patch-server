use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub const GOLD_POINT_FIELD: &str = "gold_point";
pub const PHASE_REWARD_ITEM_ID: i32 = 10000201;
pub const PHASE_REWARD_ITEM_TYPE_ID: i32 = 201;
pub const PHASE_REWARD_VALUE: i32 = 100;
pub const PHASE_CURRENCY_MAX: i32 = 999_999_999;
pub const ONBOARDING_CHECKPOINT_GROUP_ID: i64 = 1;
pub const ONBOARDING_CHECKPOINT_STEP: i64 = 2;
pub const ONBOARDING_REWARD_GROUP_ID: &str = "Reward_UserCheckPoint_NewUser_Tutorial1st";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TutorialPhase {
    pub stage: u8,
    pub row_name: u16,
    pub clear_threshold: i64,
    pub enable_threshold: i64,
    pub reward_item_id: i32,
    pub reward_item_type_id: i32,
    pub reward_value: i32,
}

pub const TUTORIAL_PHASES: [TutorialPhase; 4] = [
    TutorialPhase {
        stage: 1,
        row_name: 101,
        clear_threshold: 1,
        enable_threshold: 0,
        reward_item_id: PHASE_REWARD_ITEM_ID,
        reward_item_type_id: PHASE_REWARD_ITEM_TYPE_ID,
        reward_value: PHASE_REWARD_VALUE,
    },
    TutorialPhase {
        stage: 2,
        row_name: 102,
        clear_threshold: 2,
        enable_threshold: 1,
        reward_item_id: PHASE_REWARD_ITEM_ID,
        reward_item_type_id: PHASE_REWARD_ITEM_TYPE_ID,
        reward_value: PHASE_REWARD_VALUE,
    },
    TutorialPhase {
        stage: 3,
        row_name: 103,
        clear_threshold: 3,
        enable_threshold: 2,
        reward_item_id: PHASE_REWARD_ITEM_ID,
        reward_item_type_id: PHASE_REWARD_ITEM_TYPE_ID,
        reward_value: PHASE_REWARD_VALUE,
    },
    TutorialPhase {
        stage: 4,
        row_name: 104,
        clear_threshold: 4,
        enable_threshold: 3,
        reward_item_id: PHASE_REWARD_ITEM_ID,
        reward_item_type_id: PHASE_REWARD_ITEM_TYPE_ID,
        reward_value: PHASE_REWARD_VALUE,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OnboardingReward {
    pub sequence: u8,
    pub item_id: i32,
    pub amount: i32,
    pub hero_id: i32,
}

pub const ONBOARDING_REWARDS: [OnboardingReward; 5] = [
    OnboardingReward {
        sequence: 1,
        item_id: 20001020,
        amount: 1,
        hero_id: 1020,
    },
    OnboardingReward {
        sequence: 2,
        item_id: 20001023,
        amount: 1,
        hero_id: 1023,
    },
    OnboardingReward {
        sequence: 3,
        item_id: 20001012,
        amount: 1,
        hero_id: 1012,
    },
    OnboardingReward {
        sequence: 4,
        item_id: 20001002,
        amount: 1,
        hero_id: 1002,
    },
    OnboardingReward {
        sequence: 5,
        item_id: 20001003,
        amount: 1,
        hero_id: 1003,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhaseStatus {
    Locked,
    Available,
    Completed,
}

pub fn tutorial_phase(stage: i64) -> Result<&'static TutorialPhase, TutorialRewardError> {
    TUTORIAL_PHASES
        .iter()
        .find(|phase| i64::from(phase.stage) == stage)
        .ok_or(TutorialRewardError::UnknownStage(stage))
}

pub fn phase_status(stage: i64, cleared_stage: i64) -> Result<PhaseStatus, TutorialRewardError> {
    let phase = tutorial_phase(stage)?;
    if cleared_stage >= phase.clear_threshold {
        Ok(PhaseStatus::Completed)
    } else if cleared_stage >= phase.enable_threshold {
        Ok(PhaseStatus::Available)
    } else {
        Ok(PhaseStatus::Locked)
    }
}

pub fn is_onboarding_reward_checkpoint(group_id: i64, step: i64) -> bool {
    group_id == ONBOARDING_CHECKPOINT_GROUP_ID && step == ONBOARDING_CHECKPOINT_STEP
}

pub fn checkpoint_set_ack(pid: i64, group_id: i64, step: i64) -> String {
    format!(
        "{{\"Protocol\":\"checkpoint_set_ack\",\"ack\":{pid},\"error_code\":0,\"group_id\":{group_id},\"step\":{step}}}"
    )
}

pub fn onboarding_checkpoint_set_ack(
    pid: i64,
    hero_info: &[[i32; 4]; ONBOARDING_REWARDS.len()],
) -> Result<String, TutorialRewardError> {
    for (index, (entry, reward)) in hero_info.iter().zip(ONBOARDING_REWARDS.iter()).enumerate() {
        if entry[0] != reward.hero_id {
            return Err(TutorialRewardError::HeroInfoMismatch {
                index,
                expected: reward.hero_id,
                actual: entry[0],
            });
        }
    }
    let hero_info = hero_info
        .iter()
        .map(|entry| format!("[{},{},{},{}]", entry[0], entry[1], entry[2], entry[3]))
        .collect::<Vec<_>>()
        .join(",");
    Ok(format!(
        "{{\"Protocol\":\"checkpoint_set_ack\",\"ack\":{pid},\"error_code\":0,\"group_id\":{ONBOARDING_CHECKPOINT_GROUP_ID},\"step\":{ONBOARDING_CHECKPOINT_STEP},\"reward_group_id\":\"{ONBOARDING_REWARD_GROUP_ID}\",\"hero_info\":[{hero_info}]}}"
    ))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhaseGoldGrant {
    pub stage: u8,
    pub previous_gold: i32,
    pub gold_point: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TutorialRewardLedger {
    completed_stages: BTreeSet<u8>,
    granted_stages: BTreeSet<u8>,
    onboarding_checkpoint_seen: bool,
    onboarding_granted: bool,
}

impl TutorialRewardLedger {
    pub fn from_parts(
        completed_stages: BTreeSet<u8>,
        granted_stages: BTreeSet<u8>,
        onboarding_checkpoint_seen: bool,
        onboarding_granted: bool,
    ) -> Result<Self, TutorialRewardError> {
        for &stage in completed_stages.union(&granted_stages) {
            tutorial_phase(i64::from(stage))?;
        }
        for &stage in &granted_stages {
            if !completed_stages.contains(&stage) {
                return Err(TutorialRewardError::GrantedPhaseNotCompleted(stage));
            }
        }
        if onboarding_granted && !onboarding_checkpoint_seen {
            return Err(TutorialRewardError::OnboardingGrantWithoutCheckpoint);
        }
        Ok(Self {
            completed_stages,
            granted_stages,
            onboarding_checkpoint_seen,
            onboarding_granted,
        })
    }

    pub fn observe_tutorial_state(
        &mut self,
        stage: i64,
        is_clear: bool,
    ) -> Result<bool, TutorialRewardError> {
        let phase = tutorial_phase(stage)?;
        Ok(is_clear && self.completed_stages.insert(phase.stage))
    }

    pub fn observe_checkpoint(&mut self, group_id: i64, step: i64) -> bool {
        if !is_onboarding_reward_checkpoint(group_id, step) {
            return false;
        }
        let is_new = !self.onboarding_checkpoint_seen;
        self.onboarding_checkpoint_seen = true;
        is_new
    }

    pub fn pending_phase_grants(&self) -> Vec<&'static TutorialPhase> {
        TUTORIAL_PHASES
            .iter()
            .filter(|phase| {
                self.completed_stages.contains(&phase.stage)
                    && !self.granted_stages.contains(&phase.stage)
            })
            .collect()
    }

    pub fn phase_gold_grant(
        &self,
        stage: i64,
        current_gold: Option<i32>,
    ) -> Result<Option<PhaseGoldGrant>, TutorialRewardError> {
        let phase = tutorial_phase(stage)?;
        if self.granted_stages.contains(&phase.stage) {
            return Ok(None);
        }
        if !self.completed_stages.contains(&phase.stage) {
            return Err(TutorialRewardError::PhaseClearNotObserved(phase.stage));
        }
        let current_gold =
            current_gold.ok_or(TutorialRewardError::AbsoluteGoldRequired { stage: phase.stage })?;
        let gold_point = current_gold.checked_add(phase.reward_value).ok_or(
            TutorialRewardError::GoldBalanceOverflow {
                stage: phase.stage,
                current_gold,
            },
        )?;
        if gold_point > PHASE_CURRENCY_MAX {
            return Err(TutorialRewardError::GoldBalanceExceedsMaximum {
                stage: phase.stage,
                current_gold,
                gold_point,
                maximum: PHASE_CURRENCY_MAX,
            });
        }
        Ok(Some(PhaseGoldGrant {
            stage: phase.stage,
            previous_gold: current_gold,
            gold_point,
        }))
    }

    pub fn mark_phase_granted(&mut self, stage: i64) -> Result<bool, TutorialRewardError> {
        let phase = tutorial_phase(stage)?;
        if !self.completed_stages.contains(&phase.stage) {
            return Err(TutorialRewardError::PhaseClearNotObserved(phase.stage));
        }
        Ok(self.granted_stages.insert(phase.stage))
    }

    pub fn mark_onboarding_granted(&mut self) -> Result<bool, TutorialRewardError> {
        if !self.onboarding_checkpoint_seen {
            return Err(TutorialRewardError::OnboardingCheckpointNotObserved);
        }
        let is_new = !self.onboarding_granted;
        self.onboarding_granted = true;
        Ok(is_new)
    }

    pub fn completed_stages(&self) -> &BTreeSet<u8> {
        &self.completed_stages
    }

    pub fn granted_stages(&self) -> &BTreeSet<u8> {
        &self.granted_stages
    }

    pub fn onboarding_checkpoint_seen(&self) -> bool {
        self.onboarding_checkpoint_seen
    }

    pub fn onboarding_granted(&self) -> bool {
        self.onboarding_granted
    }
}

pub fn observe_legacy_tutorial_progress(
    ledger: &mut TutorialRewardLedger,
    stage: i64,
    is_clear: bool,
    checkpoints: &BTreeMap<i64, i64>,
) -> Result<(), TutorialRewardError> {
    if is_clear {
        ledger.observe_tutorial_state(stage, true)?;
    }
    for (&group_id, &step) in checkpoints {
        ledger.observe_checkpoint(group_id, step);
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TutorialRewardError {
    UnknownStage(i64),
    GrantedPhaseNotCompleted(u8),
    PhaseClearNotObserved(u8),
    OnboardingCheckpointNotObserved,
    OnboardingGrantWithoutCheckpoint,
    AbsoluteGoldRequired {
        stage: u8,
    },
    GoldBalanceOverflow {
        stage: u8,
        current_gold: i32,
    },
    GoldBalanceExceedsMaximum {
        stage: u8,
        current_gold: i32,
        gold_point: i32,
        maximum: i32,
    },
    HeroInfoMismatch {
        index: usize,
        expected: i32,
        actual: i32,
    },
}

impl fmt::Display for TutorialRewardError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownStage(stage) => {
                write!(
                    formatter,
                    "unknown tutorial stage {stage}; expected 1, 2, 3 or 4"
                )
            }
            Self::GrantedPhaseNotCompleted(stage) => write!(
                formatter,
                "tutorial stage {stage} has a grant without an observed clear"
            ),
            Self::PhaseClearNotObserved(stage) => write!(
                formatter,
                "tutorial stage {stage} cannot be granted before its clear is observed"
            ),
            Self::OnboardingCheckpointNotObserved => write!(
                formatter,
                "onboarding reward cannot be granted before checkpoint 1:2 is observed"
            ),
            Self::OnboardingGrantWithoutCheckpoint => write!(
                formatter,
                "onboarding grant ledger is inconsistent: checkpoint 1:2 was not observed"
            ),
            Self::AbsoluteGoldRequired { stage } => write!(
                formatter,
                "tutorial stage {stage} requires the persisted absolute gold balance; no initial balance is assumed"
            ),
            Self::GoldBalanceOverflow {
                stage,
                current_gold,
            } => write!(
                formatter,
                "tutorial stage {stage} gold grant overflows i32 from balance {current_gold}"
            ),
            Self::GoldBalanceExceedsMaximum {
                stage,
                current_gold,
                gold_point,
                maximum,
            } => write!(
                formatter,
                "tutorial stage {stage} gold grant from {current_gold} produces {gold_point}, above item maximum {maximum}; overflow policy is undetermined"
            ),
            Self::HeroInfoMismatch {
                index,
                expected,
                actual,
            } => write!(
                formatter,
                "onboarding hero_info entry {index} has hero ID {actual}; expected {expected}"
            ),
        }
    }
}

impl std::error::Error for TutorialRewardError {}
