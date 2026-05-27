mod game;
mod schedule;
mod ui;

use bevy::prelude::*;

use game::SnakePlugin;
use schedule::{GameSet, UiSet};
use ui::UiPlugin;

fn main() {
    App::new()
        .configure_sets(Update, (GameSet, UiSet).chain())
        .add_plugins((DefaultPlugins, SnakePlugin, UiPlugin))
        .run();
}
