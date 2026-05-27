mod systems;

use bevy::prelude::*;

use crate::schedule::UiSet;

use systems::{setup_ui, update_game_over_ui, update_score_text};

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_ui)
            .add_systems(
                Update,
                (update_score_text, update_game_over_ui).in_set(UiSet),
            );
    }
}
