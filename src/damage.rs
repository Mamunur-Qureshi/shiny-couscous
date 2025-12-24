use crate::components::*;
use crate::resources::DamageQueue;
use specs::prelude::*;

pub struct DamageSystem;

impl<'a> System<'a> for DamageSystem {
    type SystemData = (WriteStorage<'a, Health>, Write<'a, DamageQueue>);

    fn run(&mut self, (mut healths, mut damage_queue): Self::SystemData) {
        for (entity, dmg) in damage_queue.0.drain(..) {
            if let Some(h) = healths.get_mut(entity) {
                h.0 -= dmg;
                println!(
                    "Entity {:?} took {} damage! Current health {}",
                    entity, dmg, h.0
                );
            }
        }
    }
}
