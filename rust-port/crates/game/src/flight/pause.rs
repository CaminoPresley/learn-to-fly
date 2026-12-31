//! Pausing with Escape or P, or by leaving the window. The original could not be paused.
use super::Run;
use crate::kit::{
    Align, Art, Button, Clicked, Director, Game, HitArea, Label, Mixer, Paused, STAGE, Scene, at,
    hex, z,
};
use bevy::{prelude::*, window::WindowFocused};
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
    .add_systems(OnExit(Scene::Flight), resume);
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
    run: Res<Run>,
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
    } else if lost_focus && flying && run.ticks > 0 && !paused.0 {
        paused.0 = true;
    }
}

fn show(
    mut commands: Commands,
    art: Res<Art>,
    paused: Res<Paused>,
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
                text("This flight will not count.", 12.0, 92.0, "#bfe4f7"),
            ],
        ))
        .observe(|_: On<Clicked>, mut paused: ResMut<Paused>| paused.0 = false)
        .with_children(|overlay| {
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
