use bevy::prelude::Event;
use crate::common::enums::PlayerDeathKind;

#[derive(Event)]
pub struct PlayerDiedEvent {
    pub(crate) kind: PlayerDeathKind
}

#[derive(Event)]
pub struct CheckpointSaveEvent;