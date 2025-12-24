use crate::components::Direction;
use specs::Entity;
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub struct DamageQueue(pub Vec<(Entity, i32)>);

pub enum MovementCommand {
    Stop,
    Move(Direction),
}

pub struct GameState {
    pub running: bool,
}

impl Default for GameState {
    fn default() -> Self {
        return GameState { running: true };
    }
}
