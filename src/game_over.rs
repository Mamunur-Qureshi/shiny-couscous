use specs::prelude::*;

use crate::{components::*, resources::GameState};

pub struct GameOver;

impl<'a> System<'a> for GameOver {
    type SystemData = (ReadStorage<'a, Health>, Write<'a, GameState>);

    fn run(&mut self, (healths, mut game_state): Self::SystemData) {
        let health = &healths.join().next().unwrap();
        if health.0 <= 0 {
            game_state.running = false;
        }
    }
}
