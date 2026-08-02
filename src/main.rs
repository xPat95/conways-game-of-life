mod framebuffer;
mod point;

use framebuffer::Framebuffer;
use point::Point;
use raylib::prelude::*;

const WINDOW_WIDTH: i32 = 800;
const WINDOW_HEIGHT: i32 = 800;
const FRAMEBUFFER_WIDTH: i32 = 100;
const FRAMEBUFFER_HEIGHT: i32 = 100;

const ALIVE_COLOR: Color = Color::new(170, 0, 40, 255);
const DEAD_COLOR: Color = Color::new(20, 40, 120, 255);

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .title("Conway's Game of Life")
        .build();

    rl.set_target_fps(60);

    let mut framebuffer = Framebuffer::new(FRAMEBUFFER_WIDTH, FRAMEBUFFER_HEIGHT, DEAD_COLOR);
    framebuffer.point(Point::new(50, 50), ALIVE_COLOR);

    let mut texture = rl
        .load_texture_from_image(&thread, framebuffer.image())
        .expect("No se pudo crear la textura del framebuffer");

    while !rl.window_should_close() {
        framebuffer.update_texture(&mut texture);

        let mut draw = rl.begin_drawing(&thread);
        framebuffer.draw_scaled(&mut draw, &texture);
    }
}
