use bevy::prelude::*;

use crate::game::components::{Food, GridPosition};
use crate::game::constants::{cell_sprite_size, grid_to_world, FOOD_COLOR};
use crate::game::resources::GridConfig;

pub fn spawn_food(
    commands: &mut Commands,
    grid: &GridConfig,
    occupied: &[(i32, i32)],
    score: u32,
    segment_count: usize,
) {
    let (x, y) = find_free_cell(grid, occupied, score, segment_count);

    commands.spawn((
        Food,
        GridPosition { x, y },
        Sprite {
            color: FOOD_COLOR,
            custom_size: Some(cell_sprite_size(grid)),
            ..default()
        },
        Transform::from_translation(grid_to_world(x, y, grid)),
    ));
}

fn find_free_cell(
    grid: &GridConfig,
    occupied: &[(i32, i32)],
    score: u32,
    segment_count: usize,
) -> (i32, i32) {
    let total_cells = (grid.width * grid.height) as usize;

    for attempt in 0..total_cells {
        let x = (attempt as i32 * 7 + score as i32 * 3 + 1).rem_euclid(grid.width);
        let y = (attempt as i32 * 11 + segment_count as i32 * 5 + 2).rem_euclid(grid.height);

        if !occupied.contains(&(x, y)) {
            return (x, y);
        }
    }

    (0, 0)
}
