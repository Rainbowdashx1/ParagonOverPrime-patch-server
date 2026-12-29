//! Modelo std de selección `FirstSpawn` para los puntos de `LV_Agolith_P`.
//!
//! La mezcla y las reglas 0/1 usan [`RandomSource`]. La regla 2 tiene su propio
//! selector porque consume el orden y las asignaciones del `SpawnerManager`.
//! El ajuste final exige una implementación externa de [`FinalAdjustment`].

use std::error::Error;
use std::fmt::{self, Display, Formatter};

pub const SPAWN_SWEEP_CANDIDATE_COUNT: usize = 25;
pub const SPAWN_SWEEP_CELL_SIZE: f32 = 100.0;
pub const SPAWN_SWEEP_GRID_RADIUS: i32 = 2;
pub const SPAWN_SWEEP_Z_OFFSET: f32 = 500.0;
pub const SPAWN_SWEEP_OBJECT_MASK: u32 = 0x20005;
pub const SPAWN_NAVIGATION_EXTENT: Vec3 = Vec3::new(50.0, 50.0, 100.0);
const RAND_MAX_F32: f32 = 32767.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rotator {
    pub pitch: f32,
    pub yaw: f32,
    pub roll: f32,
}

impl Rotator {
    pub const fn new(pitch: f32, yaw: f32, roll: f32) -> Self {
        Self { pitch, yaw, roll }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpawnTransform {
    pub location: Vec3,
    pub rotation: Rotator,
}

impl SpawnTransform {
    pub const fn new(location: Vec3, rotation: Rotator) -> Self {
        Self { location, rotation }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpawnPoint {
    pub name: &'static str,
    pub team_num: u8,
    pub root: SpawnTransform,
}

impl SpawnPoint {
    pub const fn new(name: &'static str, team_num: u8, location: Vec3, rotation: Rotator) -> Self {
        Self {
            name,
            team_num,
            root: SpawnTransform::new(location, rotation),
        }
    }
}

pub const SPAWN_POINTS: [SpawnPoint; 10] = [
    SpawnPoint::new(
        "Point_PlayerSpawn1",
        1,
        Vec3::new(-830.5717, 15898.364, 2100.0),
        Rotator::new(0.0, -90.00005, 0.0),
    ),
    SpawnPoint::new(
        "Point_PlayerSpawn2",
        1,
        Vec3::new(-488.74457, 16020.224, 2100.0),
        Rotator::new(0.10740918, -90.00004, 5.0025882e-8),
    ),
    SpawnPoint::new(
        "Point_PlayerSpawn3",
        1,
        Vec3::new(-121.90947, 16066.299, 2100.0),
        Rotator::new(-0.015904516, -90.00002, 1.6008332e-7),
    ),
    SpawnPoint::new(
        "Point_PlayerSpawn4",
        1,
        Vec3::new(243.02809, 16008.045, 2100.0),
        Rotator::new(-0.015904516, -90.00002, 1.6008332e-7),
    ),
    SpawnPoint::new(
        "Point_PlayerSpawn5",
        1,
        Vec3::new(582.8567, 15893.595, 2100.0),
        Rotator::new(-0.17673796, -90.00004, 1.6008332e-7),
    ),
    SpawnPoint::new(
        "Point_PlayerSpawn6",
        2,
        Vec3::new(628.3101, -15891.615, 2100.0),
        Rotator::new(0.0, 90.000114, 0.0),
    ),
    SpawnPoint::new(
        "Point_PlayerSpawn7",
        2,
        Vec3::new(250.09706, -16036.684, 2100.0),
        Rotator::new(0.0, 90.000114, 0.0),
    ),
    SpawnPoint::new(
        "Point_PlayerSpawn8",
        2,
        Vec3::new(-104.267334, -16170.063, 2100.0),
        Rotator::new(0.0, 90.000114, 0.0),
    ),
    SpawnPoint::new(
        "Point_PlayerSpawn9",
        2,
        Vec3::new(-480.0, -16037.404, 2100.0),
        Rotator::new(0.0, 90.000114, 0.0),
    ),
    SpawnPoint::new(
        "Point_PlayerSpawn10",
        2,
        Vec3::new(-835.04663, -15892.336, 2100.0),
        Rotator::new(0.0, 90.000114, 0.0),
    ),
];

pub fn spawn_points() -> &'static [SpawnPoint; 10] {
    &SPAWN_POINTS
}

pub fn spawn_point_by_name(name: &str) -> Option<&'static SpawnPoint> {
    SPAWN_POINTS.iter().find(|point| point.name == name)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SelectionRule {
    TeamFiltered = 0,
    IgnoreTeam = 1,
    SpawnerAssignment = 2,
}

impl TryFrom<u8> for SelectionRule {
    type Error = SpawnError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::TeamFiltered),
            1 => Ok(Self::IgnoreTeam),
            2 => Ok(Self::SpawnerAssignment),
            other => Err(SpawnError::UnknownRule(other)),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpawnError {
    UnknownRule(u8),
    Rule2RequiresSpawnerSelector,
}

impl Display for SpawnError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownRule(rule) => write!(formatter, "unknown spawn selection rule {rule}"),
            Self::Rule2RequiresSpawnerSelector => formatter
                .write_str("rule 2 requires select_rule2 with ordered SpawnerManager assignments"),
        }
    }
}

impl Error for SpawnError {}

/// Estado runtime de un candidato. `assigned_team` representa `Point+0x23c`
/// y sólo lo modifica la regla 2; `team_num` del punto representa `Point+0x248`.
#[derive(Clone, Copy, Debug)]
pub struct SpawnCandidate<'a> {
    pub point: &'a SpawnPoint,
    pub valid: bool,
    pub assigned_team: u8,
}

impl<'a> SpawnCandidate<'a> {
    pub const fn new(point: &'a SpawnPoint) -> Self {
        Self {
            point,
            valid: true,
            assigned_team: 0,
        }
    }

    pub const fn with_state(point: &'a SpawnPoint, valid: bool, assigned_team: u8) -> Self {
        Self {
            point,
            valid,
            assigned_team,
        }
    }
}

/// Fuente inyectada de resultados CRT `rand()`. El modelo aplica `& 0x7fff`;
/// no impone una semilla ni un algoritmo generador.
pub trait RandomSource {
    fn next_rand(&mut self) -> u32;
}

impl<F> RandomSource for F
where
    F: FnMut() -> u32,
{
    fn next_rand(&mut self) -> u32 {
        self()
    }
}

#[derive(Clone, Debug)]
pub struct ScoredSelection<'a> {
    pub point: &'a SpawnPoint,
    pub candidate_index: usize,
    /// `None` reproduce el flag nativo de lista de actores vacía.
    pub score_xy: Option<f32>,
}

#[derive(Clone, Debug)]
pub struct ShuffledScoredSelection<'a> {
    /// Índices de la entrada original en el orden producido por la mezcla.
    pub order: Vec<usize>,
    pub selection: Option<ScoredSelection<'a>>,
}

#[derive(Clone, Debug)]
pub struct Rule2Selection<'a> {
    pub point: &'a SpawnPoint,
    pub candidate_index: usize,
    /// Índice dentro de la sublista libre; `None` si no hubo selección aleatoria.
    pub random_index: Option<usize>,
}

/// Introsort aleatorio de `0x141a41050`; heap sort sólo actúa como fallback.
pub fn shuffle_initial<T>(values: &mut [T], rng: &mut dyn RandomSource) {
    random_intro_sort(values, rng);
}

fn random_heap_sort<T>(values: &mut [T], rng: &mut dyn RandomSource) {
    let len = values.len();
    if len <= 1 {
        return;
    }

    let mut outer = (len as i32 - 2) / 2;
    while outer >= 0 {
        let mut root = outer as usize;
        loop {
            let left = root * 2 + 1;
            if left >= len {
                break;
            }
            let right = left + 1;
            let mut child = left;
            if right < len {
                child = right;
                if random_less(rng) {
                    child = left;
                }
            }
            if !random_less(rng) {
                break;
            }
            values.swap(root, child);
            root = child;
        }
        outer -= 1;
    }

    for end in (1..len).rev() {
        values.swap(0, end);
        if end <= 1 {
            continue;
        }
        let mut root = 0_usize;
        loop {
            let left = root * 2 + 1;
            let right = left + 1;
            let mut child = left;
            if right < end {
                child = right;
                if random_less(rng) {
                    child = left;
                }
            }
            if !random_less(rng) {
                break;
            }
            values.swap(root, child);
            root = child;
            if root * 2 + 1 >= end {
                break;
            }
        }
    }
}

fn random_intro_sort<T>(values: &mut [T], rng: &mut dyn RandomSource) {
    if values.len() <= 1 {
        return;
    }

    let depth = (values.len() as f32).ln();
    let initial_depth = (depth + depth) as i32;
    let mut stack = vec![(0_usize, values.len() - 1, initial_depth)];
    while let Some((mut first, mut last, mut depth)) = stack.pop() {
        loop {
            let len = last - first + 1;
            if depth == 0 {
                random_heap_sort(&mut values[first..=last], rng);
                break;
            }
            if len <= 8 {
                random_selection_sort(&mut values[first..=last], rng);
                break;
            }

            values.swap(first, first + len / 2);
            let mut forward = first;
            let mut backward = last + 1;
            loop {
                loop {
                    forward += 1;
                    if forward > last || random_less(rng) {
                        break;
                    }
                }
                loop {
                    backward -= 1;
                    if backward <= first || random_less(rng) {
                        break;
                    }
                }
                if forward > backward {
                    break;
                }
                if forward != backward {
                    values.swap(forward, backward);
                }
            }

            if backward != first {
                values.swap(first, backward);
            }
            depth -= 1;
            let left_len = backward - first;
            let right_len = last.saturating_sub(forward) + usize::from(forward <= last);
            if left_len < right_len {
                if forward < last {
                    stack.push((forward, last, depth));
                }
                if backward <= first + 1 {
                    break;
                }
                last = backward - 1;
            } else {
                if first + 1 < backward {
                    stack.push((first, backward - 1, depth));
                }
                if forward >= last {
                    break;
                }
                first = forward;
            }
        }
    }
}

fn random_selection_sort<T>(values: &mut [T], rng: &mut dyn RandomSource) {
    if values.len() <= 1 {
        return;
    }

    let mut last = values.len() - 1;
    while last > 0 {
        let mut selected = 0;
        for index in 1..=last {
            if random_less(rng) {
                selected = index;
            }
        }
        if selected != last {
            values.swap(selected, last);
        }
        last -= 1;
    }
}

pub fn shuffled_indices(len: usize, rng: &mut dyn RandomSource) -> Vec<usize> {
    let mut indices: Vec<usize> = (0..len).collect();
    shuffle_initial(&mut indices, rng);
    indices
}

/// Distancia al actor más cercano usando únicamente XY y comparación estricta.
pub fn nearest_xy_score(point: &SpawnPoint, actors: &[Vec3]) -> Option<f32> {
    let mut nearest: Option<f32> = None;
    for actor in actors {
        let dx = actor.x - point.root.location.x;
        let dy = actor.y - point.root.location.y;
        let distance = (dy * dy + dx * dx).sqrt();
        if nearest.is_none() || distance < nearest.unwrap() {
            nearest = Some(distance);
        }
    }
    nearest
}

/// Selecciona reglas 0/1 con los candidatos ya colocados en orden mezclado.
/// Sin actores, cada candidato válido sustituye al anterior. Con actores,
/// conserva el mayor score y los empates no sustituyen al primero.
pub fn select_scored_from_order<'a>(
    candidates: &[SpawnCandidate<'a>],
    team: u8,
    rule: SelectionRule,
    actors: &[Vec3],
) -> Result<Option<ScoredSelection<'a>>, SpawnError> {
    ensure_scored_rule(rule)?;
    let order: Vec<usize> = (0..candidates.len()).collect();
    Ok(select_scored_indices(
        candidates, &order, team, rule, actors,
    ))
}

/// Mezcla índices y selecciona reglas 0/1, conservando el orden para auditoría.
pub fn select_scored_with_shuffle<'a>(
    candidates: &[SpawnCandidate<'a>],
    team: u8,
    rule: SelectionRule,
    actors: &[Vec3],
    rng: &mut dyn RandomSource,
) -> Result<ShuffledScoredSelection<'a>, SpawnError> {
    ensure_scored_rule(rule)?;
    let order = shuffled_indices(candidates.len(), rng);
    let selection = select_scored_indices(candidates, &order, team, rule, actors);
    Ok(ShuffledScoredSelection { order, selection })
}

/// Selector `0x141735ad0`. No filtra `valid`: reproduce la lista ya mantenida
/// por `SpawnerManager+0xd0` y muta `assigned_team` al elegir un punto libre.
pub fn select_rule2<'a>(
    candidates: &mut [SpawnCandidate<'a>],
    team: u8,
    rng: &mut dyn RandomSource,
) -> Option<Rule2Selection<'a>> {
    let mut unassigned = Vec::new();
    for (index, candidate) in candidates.iter().enumerate() {
        if candidate.assigned_team == team {
            return Some(Rule2Selection {
                point: candidate.point,
                candidate_index: index,
                random_index: None,
            });
        }
        if candidate.assigned_team == 0 {
            unassigned.push(index);
        }
    }

    if !unassigned.is_empty() {
        let count = unassigned.len();
        let random = (rng.next_rand() & 0x7fff) as f32;
        let value = (random * count as f32) * (1.0_f32 / RAND_MAX_F32);
        let random_index = (value as i32).min(count as i32 - 1) as usize;
        let candidate_index = unassigned[random_index];
        candidates[candidate_index].assigned_team = team;
        return Some(Rule2Selection {
            point: candidates[candidate_index].point,
            candidate_index,
            random_index: Some(random_index),
        });
    }

    candidates.first().map(|candidate| Rule2Selection {
        point: candidate.point,
        candidate_index: 0,
        random_index: None,
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CharacterData {
    /// Escala del `CapsuleComponent` en `+0x1e0/+0x1e4/+0x1e8`.
    pub capsule_scale: Vec3,
    /// Valor runtime de `CapsuleComponent+0x46c`.
    pub capsule_radius: f32,
    /// Valor runtime de `CapsuleComponent+0x468`.
    pub capsule_half_height: f32,
}

impl CharacterData {
    pub fn capsule_dimensions(&self) -> CapsuleDimensions {
        let xy_scale = if self.capsule_scale.x <= self.capsule_scale.y {
            self.capsule_scale.x
        } else {
            self.capsule_scale.y
        };
        CapsuleDimensions {
            radius: xy_scale * self.capsule_radius,
            half_height: self.capsule_scale.z * self.capsule_half_height,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CapsuleDimensions {
    pub radius: f32,
    pub half_height: f32,
}

/// Uno de los 25 `SweepMultiByObjectType`; ya no representa `ROOT -> ROOT+Z150`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TraceRequest {
    pub point_name: &'static str,
    pub root_location: Vec3,
    pub order_index: usize,
    pub i: i32,
    pub j: i32,
    pub base: Vec3,
    pub start: Vec3,
    pub end: Vec3,
    pub capsule: CapsuleDimensions,
    pub object_mask: u32,
    pub trace_against_all_objects: bool,
    pub ignore_actor: bool,
    pub navigation_extent: Vec3,
}

impl TraceRequest {
    pub fn for_point(
        point: &SpawnPoint,
        capsule: CapsuleDimensions,
        rng: &mut dyn RandomSource,
    ) -> Vec<Self> {
        let root = point.root.location;
        let mut requests = Vec::with_capacity(SPAWN_SWEEP_CANDIDATE_COUNT);
        for i in -SPAWN_SWEEP_GRID_RADIUS..=SPAWN_SWEEP_GRID_RADIUS {
            for j in -SPAWN_SWEEP_GRID_RADIUS..=SPAWN_SWEEP_GRID_RADIUS {
                let base = Vec3::new(
                    root.x + SPAWN_SWEEP_CELL_SIZE * i as f32,
                    root.y + SPAWN_SWEEP_CELL_SIZE * j as f32,
                    root.z,
                );
                requests.push(Self {
                    point_name: point.name,
                    root_location: root,
                    order_index: 0,
                    i,
                    j,
                    base,
                    start: Vec3::new(base.x, base.y, base.z + SPAWN_SWEEP_Z_OFFSET),
                    end: Vec3::new(base.x, base.y, base.z - SPAWN_SWEEP_Z_OFFSET),
                    capsule,
                    object_mask: SPAWN_SWEEP_OBJECT_MASK,
                    trace_against_all_objects: false,
                    ignore_actor: false,
                    navigation_extent: SPAWN_NAVIGATION_EXTENT,
                });
            }
        }
        random_intro_sort(&mut requests, rng);
        for (index, request) in requests.iter_mut().enumerate() {
            request.order_index = index;
        }
        requests
    }
}

/// Hit ya clasificado por `0x141460dd0`, conservando los bytes nativos sin
/// asignar nombres a estados que el análisis no resolvió.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClassifiedHit {
    pub location: Vec3,
    pub impact_point: Vec3,
    pub class_byte: u8,
    pub nav_byte: u8,
}

impl ClassifiedHit {
    pub const fn new(location: Vec3, impact_point: Vec3, class_byte: u8, nav_byte: u8) -> Self {
        Self {
            location,
            impact_point,
            class_byte,
            nav_byte,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AcceptedHit {
    pub request: TraceRequest,
    pub hit_index: usize,
    pub hit: ClassifiedHit,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AdjustmentOutcome {
    /// No hay `OP_Character` elegible; `0x141733c20` no fue llamado.
    NoCharacter,
    /// Hubo personaje, los 25 candidatos terminaron sin aceptar y `found=false`.
    CharacterNoAcceptedHit { candidates_checked: usize },
    /// Primer hit con navegación aceptada en el orden real; `found=true`.
    AcceptedHit(AcceptedHit),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedAdjustment {
    pub transform: SpawnTransform,
    pub outcome: AdjustmentOutcome,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AdjustmentError {
    MissingCharacterData,
    MissingTraceData,
    Backend(String),
}

impl Display for AdjustmentError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingCharacterData => {
                formatter.write_str("missing UnitManager character data for spawn adjustment")
            }
            Self::MissingTraceData => formatter.write_str(
                "missing classified world trace or navigation data for spawn adjustment",
            ),
            Self::Backend(message) => formatter.write_str(message),
        }
    }
}

impl Error for AdjustmentError {}

/// Backend de la ruta automática de `0x141603e30`. `None` significa ausencia
/// confirmada de `OP_Character`; los datos no disponibles deben devolver error.
pub trait FinalAdjustment {
    fn automatic_character(&mut self) -> Result<Option<CharacterData>, AdjustmentError>;

    /// Devuelve hits clasificados y con navegación consultada, en el orden del
    /// motor, para este candidato. La rotación del barrido es la identidad.
    fn classified_hits(
        &mut self,
        request: &TraceRequest,
    ) -> Result<Vec<ClassifiedHit>, AdjustmentError>;
}

/// Reproduce selección y filtrado de `0x141733c20`; el llamador puede auditar
/// la rama aunque el transform de las dos rutas sin hit aceptado sea ROOT.
pub fn resolve_adjustment(
    point: &SpawnPoint,
    adjustment: &mut dyn FinalAdjustment,
    rng: &mut dyn RandomSource,
) -> Result<ResolvedAdjustment, AdjustmentError> {
    let Some(character) = adjustment.automatic_character()? else {
        return Ok(ResolvedAdjustment {
            transform: point.root,
            outcome: AdjustmentOutcome::NoCharacter,
        });
    };

    let requests = TraceRequest::for_point(point, character.capsule_dimensions(), rng);
    for request in requests {
        let hits = adjustment.classified_hits(&request)?;
        for (hit_index, hit) in hits.into_iter().enumerate() {
            if hit.class_byte == 8 || hit.class_byte == 9 {
                continue;
            }
            if hit.class_byte == 3 {
                break;
            }
            if hit.nav_byte == 1 {
                let location = hit.location;
                return Ok(ResolvedAdjustment {
                    transform: SpawnTransform {
                        location,
                        rotation: point.root.rotation,
                    },
                    outcome: AdjustmentOutcome::AcceptedHit(AcceptedHit {
                        request,
                        hit_index,
                        hit,
                    }),
                });
            }
        }
    }

    Ok(ResolvedAdjustment {
        transform: point.root,
        outcome: AdjustmentOutcome::CharacterNoAcceptedHit {
            candidates_checked: SPAWN_SWEEP_CANDIDATE_COUNT,
        },
    })
}

/// Variante para el llamador que, como `0x141603e30`, ignora el booleano interno.
pub fn resolve_final_transform(
    point: &SpawnPoint,
    adjustment: &mut dyn FinalAdjustment,
    rng: &mut dyn RandomSource,
) -> Result<SpawnTransform, AdjustmentError> {
    Ok(resolve_adjustment(point, adjustment, rng)?.transform)
}

fn ensure_scored_rule(rule: SelectionRule) -> Result<(), SpawnError> {
    if rule == SelectionRule::SpawnerAssignment {
        Err(SpawnError::Rule2RequiresSpawnerSelector)
    } else {
        Ok(())
    }
}

fn random_less(rng: &mut dyn RandomSource) -> bool {
    (rng.next_rand() & 0x7fff) < 0x4000
}

fn select_scored_indices<'a>(
    candidates: &[SpawnCandidate<'a>],
    order: &[usize],
    team: u8,
    rule: SelectionRule,
    actors: &[Vec3],
) -> Option<ScoredSelection<'a>> {
    let mut best: Option<ScoredSelection<'a>> = None;
    for &index in order {
        let candidate = &candidates[index];
        if !candidate.valid {
            continue;
        }
        if rule == SelectionRule::TeamFiltered && candidate.point.team_num != team {
            continue;
        }

        let score = nearest_xy_score(candidate.point, actors);
        match score {
            Some(score) => {
                if let Some(previous) = &best {
                    if previous.score_xy.is_some() && score <= previous.score_xy.unwrap() {
                        continue;
                    }
                }
                best = Some(ScoredSelection {
                    point: candidate.point,
                    candidate_index: index,
                    score_xy: Some(score),
                });
            }
            None => {
                best = Some(ScoredSelection {
                    point: candidate.point,
                    candidate_index: index,
                    score_xy: None,
                });
            }
        }
    }
    best
}
