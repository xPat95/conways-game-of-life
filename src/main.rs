mod framebuffer;
mod point;

use framebuffer::Framebuffer;
use point::Point;
use raylib::prelude::*;

use std::time::{Duration, Instant};

const WINDOW_WIDTH: i32 = 800;
const WINDOW_HEIGHT: i32 = 800;
const FRAMEBUFFER_WIDTH: i32 = 100;
const FRAMEBUFFER_HEIGHT: i32 = 100;
const GENERATION_TIME: Duration = Duration::from_millis(120);

const ALIVE_COLOR: Color = Color::new(170, 0, 40, 255);
const DEAD_COLOR: Color = Color::new(20, 40, 120, 255);

const BARCA_SHIELD: [&str; 32] = [
    ".........##.......##............",
    "..#######..###.###..#######.....",
    ".#.......##...#...#........#....",
    "..#.....###.....#.#.#.#...#.....",
    "..#.....###.....#.#.#.#...#.....",
    "...#....###.....#.#.#.#..#......",
    "...#.#########..#.#.#.#..#......",
    "...#.#########..#.#.#.#..#......",
    "...#.#########..#.#.#.#..#......",
    "...#....###.....#.#.#.#..#......",
    "..#.....###.....#.#.#.#...#.....",
    "..#.....###.....#.#.#.#...#.....",
    ".##......###.###.###......##....",
    ".#.......#...#...#.#.......#....",
    "#........##..#...###........#...",
    ".#.......#...#...#.#.......#....",
    ".#.......#...###.###.......#....",
    ".#.###....###...#......###.#....",
    ".#.###...###.###.###...###.#....",
    ".#.###...##.#####.##...###.#....",
    ".#.###...##.#####.##...###.#....",
    "..#.##...##.#####.##...##.#.....",
    "...#.#...###.###.###...#.#......",
    "....#....####...####....#.......",
    ".....#...####...####...#........",
    "......#...............#.........",
    ".......#####.....#####..........",
    "............##.##...............",
    "..............#.................",
    "................................",
    "................................",
    "................................",
];

fn set_alive(cells: &mut Vec<(usize, usize)>, x: usize, y: usize) {
    cells.push((x, y));
}

fn add_barca_shield(cells: &mut Vec<(usize, usize)>, origin_x: usize, origin_y: usize) {
    for (y, row) in BARCA_SHIELD.iter().enumerate() {
        for (x, value) in row.chars().enumerate() {
            if value == '#' {
                set_alive(cells, origin_x + x, origin_y + y);
            }
        }
    }
}

fn add_block(cells: &mut Vec<(usize, usize)>, origin_x: usize, origin_y: usize) {
    set_alive(cells, origin_x, origin_y);
    set_alive(cells, origin_x + 1, origin_y);
    set_alive(cells, origin_x, origin_y + 1);
    set_alive(cells, origin_x + 1, origin_y + 1);
}

fn add_blinker(cells: &mut Vec<(usize, usize)>, origin_x: usize, origin_y: usize) {
    set_alive(cells, origin_x, origin_y);
    set_alive(cells, origin_x + 1, origin_y);
    set_alive(cells, origin_x + 2, origin_y);
}

fn add_beehive(cells: &mut Vec<(usize, usize)>, origin_x: usize, origin_y: usize) {
    set_alive(cells, origin_x + 1, origin_y);
    set_alive(cells, origin_x + 2, origin_y);
    set_alive(cells, origin_x, origin_y + 1);
    set_alive(cells, origin_x + 3, origin_y + 1);
    set_alive(cells, origin_x + 1, origin_y + 2);
    set_alive(cells, origin_x + 2, origin_y + 2);
}

fn add_loaf(cells: &mut Vec<(usize, usize)>, origin_x: usize, origin_y: usize) {
    set_alive(cells, origin_x + 1, origin_y);
    set_alive(cells, origin_x + 2, origin_y);
    set_alive(cells, origin_x, origin_y + 1);
    set_alive(cells, origin_x + 3, origin_y + 1);
    set_alive(cells, origin_x + 1, origin_y + 2);
    set_alive(cells, origin_x + 3, origin_y + 2);
    set_alive(cells, origin_x + 2, origin_y + 3);
}

fn add_boat(cells: &mut Vec<(usize, usize)>, origin_x: usize, origin_y: usize) {
    set_alive(cells, origin_x, origin_y);
    set_alive(cells, origin_x + 1, origin_y);
    set_alive(cells, origin_x, origin_y + 1);
    set_alive(cells, origin_x + 2, origin_y + 1);
    set_alive(cells, origin_x + 1, origin_y + 2);
}

fn add_tub(cells: &mut Vec<(usize, usize)>, origin_x: usize, origin_y: usize) {
    set_alive(cells, origin_x + 1, origin_y);
    set_alive(cells, origin_x, origin_y + 1);
    set_alive(cells, origin_x + 2, origin_y + 1);
    set_alive(cells, origin_x + 1, origin_y + 2);
}

fn add_toad(cells: &mut Vec<(usize, usize)>, origin_x: usize, origin_y: usize) {
    set_alive(cells, origin_x + 1, origin_y);
    set_alive(cells, origin_x + 2, origin_y);
    set_alive(cells, origin_x + 3, origin_y);
    set_alive(cells, origin_x, origin_y + 1);
    set_alive(cells, origin_x + 1, origin_y + 1);
    set_alive(cells, origin_x + 2, origin_y + 1);
}

fn add_beacon(cells: &mut Vec<(usize, usize)>, origin_x: usize, origin_y: usize) {
    set_alive(cells, origin_x, origin_y);
    set_alive(cells, origin_x + 1, origin_y);
    set_alive(cells, origin_x, origin_y + 1);
    set_alive(cells, origin_x + 3, origin_y + 2);
    set_alive(cells, origin_x + 2, origin_y + 3);
    set_alive(cells, origin_x + 3, origin_y + 3);
}

fn add_pulsar(cells: &mut Vec<(usize, usize)>, origin_x: usize, origin_y: usize) {
    let points = [
        (2, 0),
        (3, 0),
        (4, 0),
        (8, 0),
        (9, 0),
        (10, 0),
        (0, 2),
        (5, 2),
        (7, 2),
        (12, 2),
        (0, 3),
        (5, 3),
        (7, 3),
        (12, 3),
        (0, 4),
        (5, 4),
        (7, 4),
        (12, 4),
        (2, 5),
        (3, 5),
        (4, 5),
        (8, 5),
        (9, 5),
        (10, 5),
        (2, 7),
        (3, 7),
        (4, 7),
        (8, 7),
        (9, 7),
        (10, 7),
        (0, 8),
        (5, 8),
        (7, 8),
        (12, 8),
        (0, 9),
        (5, 9),
        (7, 9),
        (12, 9),
        (0, 10),
        (5, 10),
        (7, 10),
        (12, 10),
        (2, 12),
        (3, 12),
        (4, 12),
        (8, 12),
        (9, 12),
        (10, 12),
    ];

    for (x, y) in points {
        set_alive(cells, origin_x + x, origin_y + y);
    }
}

fn add_pentadecathlon(cells: &mut Vec<(usize, usize)>, origin_x: usize, origin_y: usize) {
    for y in 0..8 {
        set_alive(cells, origin_x + 1, origin_y + y);
        set_alive(cells, origin_x + 2, origin_y + y);
    }

    set_alive(cells, origin_x, origin_y + 1);
    set_alive(cells, origin_x + 3, origin_y + 1);
    set_alive(cells, origin_x, origin_y + 6);
    set_alive(cells, origin_x + 3, origin_y + 6);
}

fn add_glider(cells: &mut Vec<(usize, usize)>, origin_x: usize, origin_y: usize) {
    set_alive(cells, origin_x + 1, origin_y);
    set_alive(cells, origin_x + 2, origin_y + 1);
    set_alive(cells, origin_x, origin_y + 2);
    set_alive(cells, origin_x + 1, origin_y + 2);
    set_alive(cells, origin_x + 2, origin_y + 2);
}

fn add_lightweight_spaceship(cells: &mut Vec<(usize, usize)>, origin_x: usize, origin_y: usize) {
    set_alive(cells, origin_x + 1, origin_y);
    set_alive(cells, origin_x + 4, origin_y);
    set_alive(cells, origin_x, origin_y + 1);
    set_alive(cells, origin_x, origin_y + 2);
    set_alive(cells, origin_x + 4, origin_y + 2);
    set_alive(cells, origin_x, origin_y + 3);
    set_alive(cells, origin_x + 1, origin_y + 3);
    set_alive(cells, origin_x + 2, origin_y + 3);
    set_alive(cells, origin_x + 3, origin_y + 3);
}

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

fn add_classic_organisms(cells: &mut Vec<(usize, usize)>) {
    add_block(cells, 8, 8);
    add_beehive(cells, 22, 8);
    add_loaf(cells, 38, 8);
    add_boat(cells, 56, 10);
    add_tub(cells, 78, 10);
    add_blinker(cells, 12, 48);
    add_toad(cells, 22, 72);
    add_beacon(cells, 72, 70);
    add_pulsar(cells, 6, 78);
    add_pentadecathlon(cells, 84, 36);
    add_glider(cells, 74, 18);
    add_lightweight_spaceship(cells, 8, 28);
}

fn add_initial_composition(cells: &mut Vec<(usize, usize)>) {
    add_classic_organisms(cells);

    let shield_x = (FRAMEBUFFER_WIDTH as usize - BARCA_SHIELD[0].len()) / 2;
    let shield_y = (FRAMEBUFFER_HEIGHT as usize - BARCA_SHIELD.len()) / 2;
    add_barca_shield(cells, shield_x, shield_y);
}

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .title("Conway's Game of Life")
        .build();

    rl.set_target_fps(60);

    let mut framebuffer = Framebuffer::new(FRAMEBUFFER_WIDTH, FRAMEBUFFER_HEIGHT, DEAD_COLOR);
    let mut cells = Vec::new();
    add_initial_composition(&mut cells);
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
