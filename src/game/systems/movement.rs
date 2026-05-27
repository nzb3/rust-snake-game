use bevy::prelude::*;

use crate::game::components::{Direction, Food, GridPosition, SnakeHead, SnakeSegment};
use crate::game::constants::{cell_sprite_size, grid_to_world, BODY_COLOR};
use crate::game::resources::{GameState, GridConfig, MoveTimer, Score, SnakeSegments};

use super::food::spawn_food;

pub fn handle_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    game_state: Res<GameState>,
    mut heads: Query<&mut SnakeHead>,
) {
    if *game_state != GameState::Playing {
        return;
    }

    let Ok(mut head) = heads.get_single_mut() else {
        return;
    };

    let current = head.direction;

    if (keyboard.just_pressed(KeyCode::ArrowUp) || keyboard.just_pressed(KeyCode::KeyW))
        && current != Direction::Down
    {
        head.direction = Direction::Up;
    } else if (keyboard.just_pressed(KeyCode::ArrowDown) || keyboard.just_pressed(KeyCode::KeyS))
        && current != Direction::Up
    {
        head.direction = Direction::Down;
    } else if (keyboard.just_pressed(KeyCode::ArrowLeft) || keyboard.just_pressed(KeyCode::KeyA))
        && current != Direction::Right
    {
        head.direction = Direction::Left;
    } else if (keyboard.just_pressed(KeyCode::ArrowRight) || keyboard.just_pressed(KeyCode::KeyD))
        && current != Direction::Left
    {
        head.direction = Direction::Right;
    }
}

pub fn move_snake(
    time: Res<Time>,
    mut timer: ResMut<MoveTimer>,
    mut game_state: ResMut<GameState>,
    mut segments: ResMut<SnakeSegments>,
    mut score: ResMut<Score>,
    grid: Res<GridConfig>,
    mut commands: Commands,
    heads: Query<&SnakeHead>,
    mut queries: ParamSet<(
        Query<(Entity, &GridPosition), With<Food>>,
        Query<(&mut GridPosition, &mut Transform), With<SnakeSegment>>,
    )>,
) {
    if *game_state != GameState::Playing {
        return;
    }

    if !timer.0.tick(time.delta()).just_finished() {
        return;
    }

    let Ok(head) = heads.get_single() else {
        return;
    };

    let old_positions: Vec<GridPosition> = segments
        .segments
        .iter()
        .map(|entity| *queries.p1().get(*entity).expect("segment missing").0)
        .collect();

    let (dx, dy) = head.direction.delta();
    let new_head = GridPosition {
        x: old_positions[0].x + dx,
        y: old_positions[0].y + dy,
    };

    if new_head.x < 0
        || new_head.y < 0
        || new_head.x >= grid.width
        || new_head.y >= grid.height
    {
        *game_state = GameState::GameOver;
        return;
    }

    let eating = queries
        .p0()
        .iter()
        .any(|(_, food_pos)| food_pos.x == new_head.x && food_pos.y == new_head.y);

    let collision_len = if eating {
        old_positions.len()
    } else {
        old_positions.len().saturating_sub(1)
    };

    for pos in old_positions.iter().take(collision_len) {
        if *pos == new_head {
            *game_state = GameState::GameOver;
            return;
        }
    }

    let mut parts = queries.p1();
    for (index, entity) in segments.segments.iter().enumerate() {
        let next_pos = if index == 0 {
            new_head
        } else {
            old_positions[index - 1]
        };

        let (mut grid_pos, mut transform) = parts.get_mut(*entity).unwrap();
        *grid_pos = next_pos;
        transform.translation = grid_to_world(next_pos.x, next_pos.y, &grid);
    }
    drop(parts);

    if !eating {
        return;
    }

    score.value += 1;

    for (food_entity, food_pos) in queries.p0().iter() {
        if food_pos.x == new_head.x && food_pos.y == new_head.y {
            commands.entity(food_entity).despawn();
            break;
        }
    }

    let tail_pos = *old_positions.last().expect("snake has a tail");
    let new_segment = commands
        .spawn((
            SnakeSegment,
            tail_pos,
            Sprite {
                color: BODY_COLOR,
                custom_size: Some(cell_sprite_size(&grid)),
                ..default()
            },
            Transform::from_translation(grid_to_world(tail_pos.x, tail_pos.y, &grid)),
        ))
        .id();

    segments.segments.push(new_segment);

    let occupied: Vec<(i32, i32)> = segments
        .segments
        .iter()
        .filter_map(|entity| {
            queries
                .p1()
                .get(*entity)
                .ok()
                .map(|(pos, _)| (pos.x, pos.y))
        })
        .collect();

    spawn_food(
        &mut commands,
        &grid,
        &occupied,
        score.value,
        segments.segments.len(),
    );
}
