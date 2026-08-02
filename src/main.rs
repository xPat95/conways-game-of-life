mod framebuffer;
mod patterns;
mod point;

use framebuffer::Framebuffer;
use patterns::add_initial_composition;
use point::Point;
use raylib::prelude::*;

use std::time::{Duration, Instant};

const WINDOW_WIDTH: i32 = 800;
const WINDOW_HEIGHT: i32 = 800;
const FRAMEBUFFER_WIDTH: i32 = 100;
const FRAMEBUFFER_HEIGHT: i32 = 100;
const GENERATION_TIME: Duration = Duration::from_millis(250);

const ALIVE_COLOR: Color = Color::new(170, 0, 40, 255);
const DEAD_COLOR: Color = Color::new(20, 40, 120, 255);

fn draw_cells(framebuffer: &mut Framebuffer, cells: &[(usize, usize)]) {
    framebuffer.clear(DEAD_COLOR);

    for &(x, y) in cells {
        framebuffer.point(Point::new(x as i32, y as i32), ALIVE_COLOR);
    }
}

fn is_alive(framebuffer: &Framebuffer, x: i32, y: i32) -> bool {
    framebuffer.get_color(Point::new(x, y)) == Some(ALIVE_COLOR)
}

fn count_alive_neighbors(framebuffer: &Framebuffer, x: i32, y: i32) -> u8 {
    let mut total = 0;

    for offset_y in -1..=1 {
        for offset_x in -1..=1 {
            if offset_x == 0 && offset_y == 0 {
                continue;
            }

            if is_alive(framebuffer, x + offset_x, y + offset_y) {
                total += 1;
            }
        }
    }

    total
}

fn next_generation(framebuffer: &Framebuffer) -> Vec<(usize, usize)> {
    let mut next_cells = Vec::new();

    for y in 0..framebuffer.height {
        for x in 0..framebuffer.width {
            let alive = is_alive(framebuffer, x, y);
            let neighbors = count_alive_neighbors(framebuffer, x, y);

            if neighbors == 3 || (alive && neighbors == 2) {
                next_cells.push((x as usize, y as usize));
            }
        }
    }

    next_cells
}

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .title("Conway's Game of Life")
        .build();

    rl.set_target_fps(60);

    let mut framebuffer = Framebuffer::new(FRAMEBUFFER_WIDTH, FRAMEBUFFER_HEIGHT, DEAD_COLOR);
    let mut cells = Vec::new();
    add_initial_composition(
        &mut cells,
        FRAMEBUFFER_WIDTH as usize,
        FRAMEBUFFER_HEIGHT as usize,
    );
    draw_cells(&mut framebuffer, &cells);

    let mut texture = rl
        .load_texture_from_image(&thread, framebuffer.image())
        .expect("No se pudo crear la textura del framebuffer");
    let mut last_generation = Instant::now();

    while !rl.window_should_close() {
        if last_generation.elapsed() >= GENERATION_TIME {
            cells = next_generation(&framebuffer);
            draw_cells(&mut framebuffer, &cells);
            last_generation = Instant::now();
        }

        framebuffer.update_texture(&mut texture);

        let mut draw = rl.begin_drawing(&thread);
        framebuffer.draw_scaled(&mut draw, &texture);
    }
}
