//! The small window a second copy of the game shows instead of starting.
use crate::embedded::EmbeddedAssetsPlugin;
use bevy::{
    audio::AudioPlugin,
    prelude::*,
    window::{EnabledButtons, WindowResolution},
};

pub fn already_running(in_background: bool) {
    println!("Learn to Fly is already running.");
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Learn to Fly".into(),
                        name: Some("learn-to-fly".into()),
                        resolution: WindowResolution::new(420, 150),
                        resizable: false,
                        enabled_buttons: EnabledButtons {
                            maximize: false,
                            ..default()
                        },
                        focused: !in_background,
                        ..default()
                    }),
                    ..default()
                })
                .disable::<AudioPlugin>(),
        )
        .add_plugins(EmbeddedAssetsPlugin)
        .insert_resource(ClearColor(Color::srgb(0.047, 0.141, 0.22)))
        .add_systems(Startup, show)
        .add_systems(Update, close)
        .run();
}

fn show(mut commands: Commands, assets: Res<AssetServer>) {
    let font = assets.load("embedded://fonts/ArchivoBlack-Regular.ttf");
    let line = |text: &str, size: f32, y: f32| {
        (
            Text2d::new(text),
            TextFont::from_font_size(size).with_font(font.clone()),
            Transform::from_xyz(0.0, y, 0.0),
        )
    };
    commands.spawn(Camera2d);
    commands.spawn(line("Learn to Fly is already running", 21.0, 14.0));
    commands.spawn(line("Click to close this window", 13.0, -20.0));
}

fn close(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut exit: MessageWriter<AppExit>,
) {
    if mouse.just_released(MouseButton::Left)
        || keys.any_just_pressed([KeyCode::Escape, KeyCode::Enter, KeyCode::Space])
    {
        exit.write(AppExit::Success);
    }
}
