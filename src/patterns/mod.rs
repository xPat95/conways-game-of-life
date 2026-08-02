mod beacon;
mod beehive;
mod blinker;
mod block;
mod boat;
mod flower;
mod glider;
mod lightweight_spaceship;
mod loaf;
mod middleweight_spaceship;
mod pentadecathlon;
mod pulsar;
mod shield;
mod toad;
mod tub;

use beacon::add_beacon;
use beehive::add_beehive;
use blinker::add_blinker;
use block::add_block;
use boat::add_boat;
use flower::add_flower;
use glider::add_glider;
use lightweight_spaceship::add_lightweight_spaceship;
use loaf::add_loaf;
use middleweight_spaceship::add_middleweight_spaceship;
use pentadecathlon::add_pentadecathlon;
use pulsar::add_pulsar;
use shield::{add_barca_shield, shield_height, shield_width};
use toad::add_toad;
use tub::add_tub;

pub(super) fn set_alive(cells: &mut Vec<(usize, usize)>, x: usize, y: usize) {
    cells.push((x, y));
}

pub(super) fn place_pattern(
    cells: &mut Vec<(usize, usize)>,
    origin_x: usize,
    origin_y: usize,
    pattern: &[&str],
) {
    for (y, row) in pattern.iter().enumerate() {
        for (x, value) in row.chars().enumerate() {
            if value == '#' {
                set_alive(cells, origin_x + x, origin_y + y);
            }
        }
    }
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
    add_pentadecathlon(cells, 84, 34);
    add_glider(cells, 74, 18);
    add_lightweight_spaceship(cells, 8, 28);
}

fn add_extra_fillers(cells: &mut Vec<(usize, usize)>) {
    add_glider(cells, 90, 6);
    add_beacon(cells, 6, 62);
    add_blinker(cells, 45, 88);
    add_boat(cells, 61, 84);
    add_beehive(cells, 88, 56);
    add_middleweight_spaceship(cells, 58, 4);
    add_flower(cells, 3, 42);
    add_pentadecathlon(cells, 30, 84);
    add_toad(cells, 81, 83);
}

pub fn add_initial_composition(
    cells: &mut Vec<(usize, usize)>,
    framebuffer_width: usize,
    framebuffer_height: usize,
) {
    add_classic_organisms(cells);
    add_extra_fillers(cells);

    let shield_x = (framebuffer_width - shield_width()) / 2;
    let shield_y = (framebuffer_height - shield_height()) / 2;
    add_barca_shield(cells, shield_x, shield_y);
}
