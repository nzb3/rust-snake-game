use bevy::prelude::*;

#[derive(Resource, Default)]
pub struct Score {
    pub value: u32,
}

#[derive(Resource)]
pub struct GridConfig {
    pub width: i32,
    pub height: i32,
    pub cell_size: f32,
}

impl Default for GridConfig {
    fn default() -> Self {
        Self {
            width: 20,
            height: 20,
            cell_size: 20.0,
        }
    }
}

#[derive(Resource)]
pub struct MoveTimer(pub Timer);

impl Default for MoveTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(0.15, TimerMode::Repeating))
    }
}

#[derive(Resource, Default, PartialEq, Eq)]
pub enum GameState {
    #[default]
    Playing,
    GameOver,
}

#[derive(Resource, Default)]
pub struct SnakeSegments {
    pub segments: Vec<Entity>,
}
