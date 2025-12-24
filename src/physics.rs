use crate::{SCREEN_HEIGHT, SCREEN_WIDTH, components::*};
use specs::prelude::*;

pub struct Physics;

impl<'a> System<'a> for Physics {
    type SystemData = (
        WriteStorage<'a, Position>,
        ReadStorage<'a, Velocity>,
        ReadStorage<'a, Sprite>,
    );

    fn run(&mut self, mut data: Self::SystemData) {
        use self::Direction::*;
        for (pos, vel, sprite) in (&mut data.0, &data.1, &data.2).join() {
            let width_boundary = (SCREEN_WIDTH / 2) - sprite.region.w;
            let height_boundary = (SCREEN_HEIGHT / 2) - sprite.region.h;
            match vel.direction {
                Left => {
                    if pos.0.x > -width_boundary {
                        pos.0 = pos.0.offset(-vel.speed, 0)
                    }
                }
                Right => {
                    if pos.0.x < width_boundary {
                        pos.0 = pos.0.offset(vel.speed, 0);
                    }
                }
                Up => {
                    if pos.0.y > -height_boundary {
                        pos.0 = pos.0.offset(0, -vel.speed);
                    }
                }
                Down => {
                    if pos.0.y < height_boundary {
                        pos.0 = pos.0.offset(0, vel.speed);
                    }
                }
            }
        }
    }
}
