use bevy::prelude::*;

use super::constants::BACKGROUND_COLOR;
use super::resources::{GameState, GridConfig, MoveTimer, Score, SnakeSegments};
use crate::game::systems::{handle_input, move_snake, restart_game, setup_game};
use crate::schedule::GameSet;

pub struct SnakePlugin;

impl Plugin for SnakePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(BACKGROUND_COLOR))
            .init_resource::<Score>()
            .init_resource::<GridConfig>()
            .init_resource::<SnakeSegments>()
            .init_resource::<MoveTimer>()
            .init_resource::<GameState>()
            .add_systems(Startup, setup_game)
            .add_systems(
                Update,
                (handle_input, move_snake, restart_game)
                    .chain()
                    .in_set(GameSet),
            );
    }
}
