use crate::replicated_movement::ReplicatedMovement;
use crate::spawn::{
    AdjustmentError, CharacterData, ClassifiedHit, FinalAdjustment, TraceRequest, Vec3,
};
use std::error::Error;
use std::fmt::{self, Display, Formatter};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldCharacter {
    pub player_id: u32,
    pub hero_id: u32,
    pub base_skin_id: u32,
    pub pawn_net_guid: u32,
    pub team: u8,
    pub character: Option<CharacterData>,
    pub location: Vec3,
    pub replicated_movement: Option<ReplicatedMovement>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorldCharacterError {
    DuplicatePlayer(u32),
    DuplicatePawn(u32),
    InvalidPawnNetGuid(u32),
    UnknownPlayer(u32),
}

impl Display for WorldCharacterError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicatePlayer(player_id) => {
                write!(formatter, "duplicate world player {player_id}")
            }
            Self::DuplicatePawn(net_guid) => {
                write!(formatter, "duplicate world Pawn NetGUID {net_guid}")
            }
            Self::InvalidPawnNetGuid(net_guid) => {
                write!(formatter, "invalid world Pawn NetGUID {net_guid}")
            }
            Self::UnknownPlayer(player_id) => write!(formatter, "unknown world player {player_id}"),
        }
    }
}

impl Error for WorldCharacterError {}

#[derive(Clone, Debug, Default)]
pub struct WorldCharacters {
    entries: Vec<WorldCharacter>,
}

impl WorldCharacters {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, character: WorldCharacter) -> Result<(), WorldCharacterError> {
        if character.pawn_net_guid < 2 || character.pawn_net_guid & 1 != 0 {
            return Err(WorldCharacterError::InvalidPawnNetGuid(
                character.pawn_net_guid,
            ));
        }
        if self
            .entries
            .iter()
            .any(|entry| entry.player_id == character.player_id)
        {
            return Err(WorldCharacterError::DuplicatePlayer(character.player_id));
        }
        if self
            .entries
            .iter()
            .any(|entry| entry.pawn_net_guid == character.pawn_net_guid)
        {
            return Err(WorldCharacterError::DuplicatePawn(character.pawn_net_guid));
        }
        self.entries.push(character);
        Ok(())
    }

    pub fn remove(&mut self, player_id: u32) -> Option<WorldCharacter> {
        let index = self
            .entries
            .iter()
            .position(|entry| entry.player_id == player_id)?;
        Some(self.entries.remove(index))
    }

    pub fn set_location(
        &mut self,
        player_id: u32,
        location: Vec3,
    ) -> Result<(), WorldCharacterError> {
        let entry = self
            .entries
            .iter_mut()
            .find(|entry| entry.player_id == player_id)
            .ok_or(WorldCharacterError::UnknownPlayer(player_id))?;
        entry.location = location;
        Ok(())
    }

    pub fn set_replicated_movement(
        &mut self,
        player_id: u32,
        movement: ReplicatedMovement,
    ) -> Result<(), WorldCharacterError> {
        let entry = self
            .entries
            .iter_mut()
            .find(|entry| entry.player_id == player_id)
            .ok_or(WorldCharacterError::UnknownPlayer(player_id))?;
        entry.location = Vec3::new(
            movement.location[0],
            movement.location[1],
            movement.location[2],
        );
        entry.replicated_movement = Some(movement);
        Ok(())
    }

    pub fn set_movement_state(
        &mut self,
        player_id: u32,
        world_location: Vec3,
        replicated_movement: ReplicatedMovement,
    ) -> Result<(), WorldCharacterError> {
        let entry = self
            .entries
            .iter_mut()
            .find(|entry| entry.player_id == player_id)
            .ok_or(WorldCharacterError::UnknownPlayer(player_id))?;
        entry.location = world_location;
        entry.replicated_movement = Some(replicated_movement);
        Ok(())
    }

    pub fn replicated_movement(&self, player_id: u32) -> Option<&ReplicatedMovement> {
        self.get(player_id)?.replicated_movement.as_ref()
    }

    pub fn get(&self, player_id: u32) -> Option<&WorldCharacter> {
        self.entries
            .iter()
            .find(|entry| entry.player_id == player_id)
    }

    pub fn first(&self) -> Option<&WorldCharacter> {
        self.entries.first()
    }

    pub fn positions(&self) -> Vec<Vec3> {
        self.entries.iter().map(|entry| entry.location).collect()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

pub trait ClassifiedTrace {
    fn classified_hits(
        &mut self,
        request: &TraceRequest,
    ) -> Result<Vec<ClassifiedHit>, AdjustmentError>;
}

impl<F> ClassifiedTrace for F
where
    F: FnMut(&TraceRequest) -> Result<Vec<ClassifiedHit>, AdjustmentError>,
{
    fn classified_hits(
        &mut self,
        request: &TraceRequest,
    ) -> Result<Vec<ClassifiedHit>, AdjustmentError> {
        self(request)
    }
}

pub struct WorldAdjustment<'a> {
    characters: &'a WorldCharacters,
    trace: &'a mut dyn ClassifiedTrace,
}

impl<'a> WorldAdjustment<'a> {
    pub fn new(characters: &'a WorldCharacters, trace: &'a mut dyn ClassifiedTrace) -> Self {
        Self { characters, trace }
    }
}

impl FinalAdjustment for WorldAdjustment<'_> {
    fn automatic_character(&mut self) -> Result<Option<CharacterData>, AdjustmentError> {
        let Some(entry) = self.characters.first() else {
            return Ok(None);
        };
        entry
            .character
            .map(Some)
            .ok_or(AdjustmentError::MissingCharacterData)
    }

    fn classified_hits(
        &mut self,
        request: &TraceRequest,
    ) -> Result<Vec<ClassifiedHit>, AdjustmentError> {
        self.trace.classified_hits(request)
    }
}
