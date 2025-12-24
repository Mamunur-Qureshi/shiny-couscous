use crate::{components::*, resources::DamageQueue};
use specs::prelude::*;

pub struct CollisionSystem;

impl<'a> System<'a> for CollisionSystem {
    type SystemData = (
        ReadStorage<'a, Position>,
        ReadStorage<'a, Collider>,
        Entities<'a>,
        Write<'a, DamageQueue>,
    );

    fn run(&mut self, (positions, colliders, entities, mut damage_queue): Self::SystemData) {
        for (e_main, pos_main, col_main) in (&entities, &positions, &colliders).join() {
            for (e_sec, pos_sec, _) in (&entities, &positions, &colliders).join() {
                if e_main != e_sec {
                    let dx = (pos_main.0.x - pos_sec.0.x) as f32;
                    let dy = (pos_main.0.y - pos_sec.0.y) as f32;
                    let distance = (dx * dx + dy * dy).sqrt();
                    if distance < col_main.0 {
                        damage_queue.0.push((e_main, 10));
                    }
                }
            }
        }
    }
}
