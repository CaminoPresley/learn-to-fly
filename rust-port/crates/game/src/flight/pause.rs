//! Pausing with Escape or P, or by leaving the window. The original could not be paused.
use crate::kit::{
    Align, Art, Button, Clicked, Director, Game, HitArea, Label, Mixer, Paused, STAGE, Scene, at,
    hex, z,
};
use bevy::{
    prelude::*,
    window::{PrimaryWindow, WindowFocused},
};
use game_core::Phase;

#[derive(Component)]
struct Overlay;

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (toggle, show.run_if(resource_changed::<Paused>))
            .chain()
            .run_if(in_state(Scene::Flight)),
    )
    .add_systems(OnEnter(Scene::Flight), wait_for_the_player)
    .add_systems(OnExit(Scene::Flight), resume);
}

/// The window may have lost its focus on the way here, where nothing pauses.
fn wait_for_the_player(
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    mut paused: ResMut<Paused>,
) {
    if window.is_some_and(|window| !window.focused) {
        paused.0 = true;
    }
}

fn resume(mut paused: ResMut<Paused>, mut mixer: ResMut<Mixer>) {
    paused.0 = false;
    mixer.held = false;
}

fn toggle(
    keys: Res<ButtonInput<KeyCode>>,
    mut focus: MessageReader<WindowFocused>,
    director: Director,
    game: Res<Game>,
    mut paused: ResMut<Paused>,
) {
    let lost_focus = focus.read().any(|event| !event.focused);
    if director.is_leaving() {
        return;
    }
    // Nothing is lost by looking away from the results.
    let flying = game
        .flight
        .as_ref()
        .is_some_and(|f| f.phase() != Phase::Finished);
    if keys.any_just_pressed([KeyCode::Escape, KeyCode::KeyP]) {
        paused.0 = !paused.0;
    } else if paused.0 && keys.just_pressed(KeyCode::Enter) {
        paused.0 = false;
    } else if lost_focus && flying && !paused.0 {
        paused.0 = true;
    }
}

fn show(
    mut commands: Commands,
    art: Res<Art>,
    paused: Res<Paused>,
    game: Res<Game>,
    mut mixer: ResMut<Mixer>,
    overlay: Query<Entity, With<Overlay>>,
) {
    mixer.held = paused.0;
    for entity in &overlay {
        commands.entity(entity).despawn();
    }
    if !paused.0 {
        return;
    }
    let text = |text: &str, size: f32, y: f32, color: &str| {
        (
            Label::new(text, size)
                .align(Align::Center)
                .color(hex(color)),
            Transform::from_translation(at(0.0, y, 2.0)),
        )
    };
    // Below the options drawer, which works as usual. A click anywhere else flies on.
    commands
        .spawn((
            Overlay,
            Sprite::from_color(hex("#0c2438").with_alpha(0.72), STAGE + 4.0),
            Transform::from_translation(at(STAGE.x / 2.0, STAGE.y / 2.0, z::OPTIONS - 50.0)),
            HitArea {
                rect: Rect::from_center_size(Vec2::ZERO, STAGE),
            },
            Button {
                audible: false,
                ..default()
            },
            DespawnOnExit(Scene::Flight),
            children![
                text("PAUSED", 46.0, -40.0, "#ffffff"),
                text("Click or press Esc to fly on", 16.0, -8.0, "#bfe4f7"),
            ],
        ))
        .observe(|_: On<Clicked>, mut paused: ResMut<Paused>| paused.0 = false)
        .with_children(|overlay| {
            if game.is_ending() {
                return;
            }
            overlay.spawn(text(game.lost_with_the_flight(), 12.0, 92.0, "#bfe4f7"));
            overlay
                .spawn(art.button("options/button-back", 0.0, 56.0, 2.0))
                .observe(
                    |_: On<Clicked>, mut game: ResMut<Game>, mut director: Director| {
                        let game = &mut *game;
                        let menu = game.campaign.quit_to_menu(game.flight.as_ref());
                        director.enter(menu);
                    },
                );
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn a_flight_waits_for_a_player_who_looked_away() {
        for focused in [true, false] {
            let mut world = World::new();
            world.init_resource::<Paused>();
            let window = Window {
                focused,
                ..default()
            };
            world.spawn((window, PrimaryWindow));
            world.run_system_once(wait_for_the_player).unwrap();
            assert_eq!(world.resource::<Paused>().0, !focused);
        }
    }
}
