use crate::spawn::{
    AdjustmentError, FinalAdjustment, RandomSource, ResolvedAdjustment, ScoredSelection,
    SelectionRule, SpawnCandidate, SpawnError, SpawnPoint, SpawnTransform, Vec3,
    resolve_adjustment, select_scored_with_shuffle,
};
use crate::unreal::{
    ActorSpawnRotator, ActorSpawnVector, ActorSpawnVectorEncoding, ActorSpawnVectorValue,
    DynamicActorSpawnTransform,
};
use crate::world_state::{ClassifiedTrace, WorldAdjustment, WorldCharacters};
use std::error::Error;
use std::fmt::{self, Display, Formatter};

#[derive(Clone, Debug)]
pub struct FirstSpawnSelection<'a> {
    pub selection: ScoredSelection<'a>,
    pub order: Vec<usize>,
    pub adjustment: ResolvedAdjustment,
}

impl FirstSpawnSelection<'_> {
    pub fn network_transform(&self) -> DynamicActorSpawnTransform {
        network_transform(self.adjustment.transform)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FirstSpawnError {
    Selection(SpawnError),
    NoAvailablePoint,
    Adjustment(AdjustmentError),
}

impl Display for FirstSpawnError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Selection(error) => Display::fmt(error, formatter),
            Self::NoAvailablePoint => {
                formatter.write_str("FirstSpawn has no available spawn point")
            }
            Self::Adjustment(error) => Display::fmt(error, formatter),
        }
    }
}

impl Error for FirstSpawnError {}

impl From<SpawnError> for FirstSpawnError {
    fn from(error: SpawnError) -> Self {
        Self::Selection(error)
    }
}

impl From<AdjustmentError> for FirstSpawnError {
    fn from(error: AdjustmentError) -> Self {
        Self::Adjustment(error)
    }
}

pub fn select_first_spawn<'a>(
    candidates: &[SpawnCandidate<'a>],
    team: u8,
    rule: SelectionRule,
    actors: &[Vec3],
    rng: &mut dyn RandomSource,
    adjustment: &mut dyn FinalAdjustment,
) -> Result<FirstSpawnSelection<'a>, FirstSpawnError> {
    let shuffled = select_scored_with_shuffle(candidates, team, rule, actors, rng)?;
    let selection = shuffled
        .selection
        .ok_or(FirstSpawnError::NoAvailablePoint)?;
    let resolved = resolve_adjustment(selection.point, adjustment, rng)?;
    Ok(FirstSpawnSelection {
        selection,
        order: shuffled.order,
        adjustment: resolved,
    })
}

pub fn select_world_first_spawn<'a>(
    candidates: &[SpawnCandidate<'a>],
    team: u8,
    rule: SelectionRule,
    world: &WorldCharacters,
    rng: &mut dyn RandomSource,
    trace: &mut dyn ClassifiedTrace,
) -> Result<FirstSpawnSelection<'a>, FirstSpawnError> {
    let actors = world.positions();
    let mut adjustment = WorldAdjustment::new(world, trace);
    select_first_spawn(candidates, team, rule, &actors, rng, &mut adjustment)
}

pub fn point_candidates(points: &[&'static SpawnPoint]) -> Vec<SpawnCandidate<'static>> {
    points
        .iter()
        .map(|point| SpawnCandidate::new(point))
        .collect()
}

pub fn network_transform(transform: SpawnTransform) -> DynamicActorSpawnTransform {
    DynamicActorSpawnTransform {
        location: Some(ActorSpawnVectorValue::new(
            ActorSpawnVector::new(
                transform.location.x,
                transform.location.y,
                transform.location.z,
            ),
            ActorSpawnVectorEncoding::Quantized,
        )),
        rotation: Some(ActorSpawnRotator::new(
            transform.rotation.pitch,
            transform.rotation.yaw,
            transform.rotation.roll,
        )),
        scale: None,
        velocity: None,
    }
}
