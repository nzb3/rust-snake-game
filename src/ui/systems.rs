use bevy::prelude::*;

use crate::game::constants::UI_HEADER_HEIGHT;
use crate::game::{GameState, Score};

#[derive(Component)]
pub struct ScoreText;

#[derive(Component)]
pub struct GameOverText;

pub fn setup_ui(mut commands: Commands) {
    commands
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            ..default()
        })
        .with_children(|parent| {
            parent
                .spawn(Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(UI_HEADER_HEIGHT),
                    padding: UiRect::horizontal(Val::Px(16.0)),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|header| {
                    header.spawn((
                        ScoreText,
                        Text::new("Score: 0"),
                        TextFont {
                            font_size: 24.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.1, 0.1, 0.15)),
                    ));
                });

            parent
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_grow: 1.0,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|play_area| {
                    play_area.spawn((
                        GameOverText,
                        Text::new("Game Over\nPress R to restart"),
                        TextFont {
                            font_size: 32.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.85, 0.15, 0.15)),
                        Node {
                            display: Display::None,
                            ..default()
                        },
                    ));
                });
        });
}

pub fn update_score_text(score: Res<Score>, mut query: Query<&mut Text, With<ScoreText>>) {
    if !score.is_changed() {
        return;
    }

    let Ok(mut text) = query.get_single_mut() else {
        return;
    };

    **text = format!("Score: {}", score.value);
}

pub fn update_game_over_ui(
    game_state: Res<GameState>,
    mut query: Query<&mut Node, With<GameOverText>>,
) {
    if !game_state.is_changed() {
        return;
    }

    let Ok(mut node) = query.get_single_mut() else {
        return;
    };

    node.display = if *game_state == GameState::GameOver {
        Display::Flex
    } else {
        Display::None
    };
}
