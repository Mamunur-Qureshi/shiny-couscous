use crate::components::*;
use sdl2::{
    pixels::Color,
    rect::{Point, Rect},
    render::{Texture, TextureCreator, WindowCanvas},
    video::WindowContext,
};
use specs::prelude::*;

pub type SystemData<'a> = (
    WriteStorage<'a, Position>,
    ReadStorage<'a, Sprite>,
    ReadStorage<'a, Health>,
);

pub fn render<'ttf>(
    canvas: &mut WindowCanvas,
    background: Color,
    spritesheets: &[Texture],
    font: &sdl2::ttf::Font<'ttf, 'static>,
    texture_creator: &TextureCreator<WindowContext>,
    data: SystemData,
) -> Result<(), String> {
    canvas.set_draw_color(background);
    canvas.clear();

    let health = &data.2.join().next();

    if let Some(health) = health {
        let text = format!("HP:{}", health.0.to_string());

        let surface = font
            .render(&text)
            .blended(Color::RGBA(255, 255, 255, 128))
            .map_err(|e| e.to_string())?;

        let texture = texture_creator
            .create_texture_from_surface(&surface)
            .map_err(|e| e.to_string())?;

        let target = Rect::new(10 as i32, 0 as i32, 350 as u32, 100 as u32);
        canvas.copy(&texture, None, Some(target))?;
    }

    let (width, height) = canvas.output_size().expect("Cannot get output size");

    for (pos, sprite) in (&data.0, &data.1).join() {
        let current_position = sprite.region;

        let screen_position = pos.0 + Point::new(width as i32 / 2, height as i32 / 2);
        let screen_rect = Rect::from_center(
            screen_position,
            current_position.width(),
            current_position.height(),
        );
        canvas.copy(
            &spritesheets[sprite.spritesheet],
            current_position,
            screen_rect,
        )?;
    }

    canvas.present();

    Ok(())
}
