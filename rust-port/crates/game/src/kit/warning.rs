//! One line at the top of the stage when something is wrong with the player's files, or a new
//! version is there.
use super::{Align, Disk, Label, STAGE, Scene, Updates, at, write, z};
use bevy::prelude::*;

#[derive(Component)]
struct Warning;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn).add_systems(Update, show);
}

fn spawn(mut commands: Commands) {
    commands
        .spawn((
            Warning,
            Sprite::from_color(Color::BLACK.with_alpha(0.75), Vec2::new(STAGE.x, 18.0)),
            Transform::from_translation(at(STAGE.x / 2.0, 9.0, z::OPTIONS + 90.0)),
            Visibility::Hidden,
        ))
        .with_child((
            Label::new("", 11.0).align(Align::Center),
            Transform::from_translation(at(0.0, 4.0, 1.0)),
        ));
}

fn show(
    disk: Res<Disk>,
    updates: Res<Updates>,
    scene: Res<State<Scene>>,
    mut bar: Single<(&mut Visibility, &Children), With<Warning>>,
    mut labels: Query<&mut Label>,
) {
    let (visibility, children) = &mut *bar;
    let warning = disk.warning(*scene.get()).map(str::to_owned).or_else(|| {
        let at_title = *scene.get() == Scene::MainMenu;
        at_title.then(|| updates.status().notice()).flatten()
    });
    visibility.set_if_neq(match warning {
        Some(_) => Visibility::Inherited,
        None => Visibility::Hidden,
    });
    if let (Some(text), Ok(mut label)) = (warning, labels.get_mut(children[0])) {
        write(&mut label, &text);
    }
}
