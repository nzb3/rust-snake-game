use bevy::prelude::*;

use super::food::spawn_food;
use crate::game::constants::{
    cell_sprite_size, game_camera_offset, grid_to_world, field_pixel_size, BODY_COLOR,
    BORDER_COLOR, BORDER_THICKNESS, HEAD_COLOR, PLAYFIELD_COLOR,
};
use crate::game::components::{Border, Direction, Food, GridPosition, SnakeHead, SnakeSegment};
use crate::game::resources::{GameState, GridConfig, MoveTimer, Score, SnakeSegments};

pub fn setup_game(
    mut commands: Commands,
    mut score: ResMut<Score>,
    mut segments: ResMut<SnakeSegments>,
    mut game_state: ResMut<GameState>,
    mut move_timer: ResMut<MoveTimer>,
    grid: Res<GridConfig>,
) {
    commands.spawn((
        Camera2d,
        Transform::from_translation(game_camera_offset()),
    ));

    spawn_border(&mut commands, &grid);

    reset_state(&mut score, &mut game_state, &mut segments, &mut move_timer);
    spawn_initial_snake(&mut commands, &grid, &mut segments);
    spawn_food_for_snake(&mut commands, &grid, &segments, score.value);
}

pub fn restart_game(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    snake_query: Query<Entity, With<SnakeSegment>>,
    food_query: Query<Entity, With<Food>>,
    mut score: ResMut<Score>,
    mut segments: ResMut<SnakeSegments>,
    mut game_state: ResMut<GameState>,
    mut move_timer: ResMut<MoveTimer>,
    grid: Res<GridConfig>,
) {
    if *game_state != GameState::GameOver || !keyboard.just_pressed(KeyCode::KeyR) {
        return;
    }

    for entity in &snake_query {
        commands.entity(entity).despawn();
    }
    for entity in &food_query {
        commands.entity(entity).despawn();
    }

    reset_state(&mut score, &mut game_state, &mut segments, &mut move_timer);
    spawn_initial_snake(&mut commands, &grid, &mut segments);
    spawn_food_for_snake(&mut commands, &grid, &segments, score.value);
}

fn reset_state(
    score: &mut Score,
    game_state: &mut GameState,
    segments: &mut SnakeSegments,
    move_timer: &mut MoveTimer,
) {
    *score = Score::default();
    *game_state = GameState::Playing;
    segments.segments.clear();
    move_timer.0 = Timer::from_seconds(0.15, TimerMode::Repeating);
}

fn spawn_initial_snake(commands: &mut Commands, grid: &GridConfig, segments: &mut SnakeSegments) {
    let start_x = grid.width / 2;
    let start_y = grid.height / 2;
    let initial_direction = Direction::Right;

    let head = spawn_snake_segment(
        commands,
        grid,
        start_x,
        start_y,
        HEAD_COLOR,
        true,
        initial_direction,
    );
    segments.segments.push(head);

    for offset in 1..=2 {
        let segment = spawn_snake_segment(
            commands,
            grid,
            start_x - offset,
            start_y,
            BODY_COLOR,
            false,
            initial_direction,
        );
        segments.segments.push(segment);
    }
}

fn spawn_snake_segment(
    commands: &mut Commands,
    grid: &GridConfig,
    x: i32,
    y: i32,
    color: Color,
    is_head: bool,
    direction: Direction,
) -> Entity {
    let mut entity = commands.spawn((
        GridPosition { x, y },
        Sprite {
            color,
            custom_size: Some(cell_sprite_size(grid)),
            ..default()
        },
        Transform::from_translation(grid_to_world(x, y, grid)),
        SnakeSegment,
    ));

    if is_head {
        entity.insert(SnakeHead { direction });
    }

    entity.id()
}

fn spawn_food_for_snake(
    commands: &mut Commands,
    grid: &GridConfig,
    segments: &SnakeSegments,
    score: u32,
) {
    let start_x = grid.width / 2;
    let start_y = grid.height / 2;
    let occupied: Vec<(i32, i32)> = (0..segments.segments.len())
        .map(|index| (start_x - index as i32, start_y))
        .collect();

    spawn_food(
        commands,
        grid,
        &occupied,
        score,
        segments.segments.len(),
    );
}

fn spawn_border(commands: &mut Commands, grid: &GridConfig) {
    let field = field_pixel_size(grid);
    let width = field.x;
    let height = field.y;
    let thickness = BORDER_THICKNESS;

    commands.spawn((
        Border,
        Sprite {
            color: PLAYFIELD_COLOR,
            custom_size: Some(Vec2::new(width, height)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, -2.0),
    ));

    let bars = [
        (
            Vec3::new(0.0, height / 2.0 + thickness / 2.0, -1.0),
            Vec2::new(width + thickness * 2.0, thickness),
        ),
        (
            Vec3::new(0.0, -height / 2.0 - thickness / 2.0, -1.0),
            Vec2::new(width + thickness * 2.0, thickness),
        ),
        (
            Vec3::new(-width / 2.0 - thickness / 2.0, 0.0, -1.0),
            Vec2::new(thickness, height),
        ),
        (
            Vec3::new(width / 2.0 + thickness / 2.0, 0.0, -1.0),
            Vec2::new(thickness, height),
        ),
    ];

    for (position, size) in bars {
        commands.spawn((
            Border,
            Sprite {
                color: BORDER_COLOR,
                custom_size: Some(size),
                ..default()
            },
            Transform::from_translation(position),
        ));
    }
}
