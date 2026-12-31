//! Asks before it clears the saved game (`Cleardata/clear.as`).
use super::{
    clouds,
    motion::{ease, motion},
};
use crate::kit::{Art, Clicked, Director, Game, Scene, z};
use bevy::prelude::*;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Scene::EraseData), enter);
}

fn enter(mut commands: Commands, art: Res<Art>) {
    let here = DespawnOnExit(Scene::EraseData);
    commands.spawn((art.placed("title/background", z::BACKDROP), here.clone()));
    for cloud in clouds::day_sky(&art, z::BACKDROP + 1.0) {
        commands.spawn((cloud, here.clone()));
    }
    let panel = art.get("erase/panel");
    let (yes, no) = (panel.point("buttons.yes"), panel.point("buttons.no"));
    let corner = panel.origin();
    commands
        .spawn((
            Transform::default(),
            Visibility::default(),
            motion(|t, pose| {
                let size = 0.8 + 0.2 * ease(t, 8.0, 28.0, EaseFunction::BackOut);
                pose.zoom_on(320.0, 236.0, size);
            }),
            here,
        ))
        .with_children(|parent| {
            parent.spawn(art.placed("erase/panel", z::WORLD));
            let (x, y) = (corner + yes).into();
            parent
                .spawn(art.button("common/button-yes", x, y, z::UI))
                .observe(
                    |_: On<Clicked>, mut game: ResMut<Game>, mut director: Director| {
                        game.campaign.clear_data();
                        director.go(Scene::MainMenu);
                    },
                );
            let (x, y) = (corner + no).into();
            let keys = [KeyCode::Escape];
            parent
                .spawn(art.button_with_keys("common/button-no", x, y, z::UI, &keys))
                .observe(|_: On<Clicked>, mut director: Director| director.go(Scene::MainMenu));
        });
}
