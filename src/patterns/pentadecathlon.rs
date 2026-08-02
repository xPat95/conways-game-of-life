use super::place_pattern;

pub fn add_pentadecathlon(cells: &mut Vec<(usize, usize)>, origin_x: usize, origin_y: usize) {
    place_pattern(
        cells,
        origin_x,
        origin_y,
        &[
            ".#.", "###", "...", "###", "...", "#.#", "#.#", "...", "###", "...", "###", ".#.",
        ],
    );
}
