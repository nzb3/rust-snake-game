use bevy::prelude::*;

use super::resources::GridConfig;

pub const HEAD_COLOR: Color = Color::srgb(0.2, 0.8, 0.3);
pub const BODY_COLOR: Color = Color::srgb(0.15, 0.6, 0.25);
pub const FOOD_COLOR: Color = Color::srgb(0.9, 0.2, 0.2);
pub const BACKGROUND_COLOR: Color = Color::srgb(1.0, 1.0, 1.0);
pub const PLAYFIELD_COLOR: Color = Color::srgb(0.94, 0.94, 0.96);
pub const BORDER_COLOR: Color = Color::srgb(0.12, 0.12, 0.18);
pub const BORDER_THICKNESS: f32 = 4.0;
pub const UI_HEADER_HEIGHT: f32 = 56.0;

pub fn field_pixel_size(grid: &GridConfig) -> Vec2 {
    Vec2::new(
        grid.width as f32 * grid.cell_size,
        grid.height as f32 * grid.cell_size,
    )
}

pub fn game_camera_offset() -> Vec3 {
    Vec3::new(0.0, UI_HEADER_HEIGHT / 2.0, 0.0)
}

pub fn grid_to_world(x: i32, y: i32, grid: &GridConfig) -> Vec3 {
    let center_x = (grid.width - 1) as f32 / 2.0;
    let center_y = (grid.height - 1) as f32 / 2.0;

    Vec3::new(
        (x as f32 - center_x) * grid.cell_size,
        (y as f32 - center_y) * grid.cell_size,
        0.0,
    )
}

pub fn cell_sprite_size(grid: &GridConfig) -> Vec2 {
    Vec2::splat(grid.cell_size - 2.0)
}
