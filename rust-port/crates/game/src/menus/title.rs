//! The title screen and its credits.
use super::{
    clouds,
    motion::{Timeline, TimelineSystems, ease, linear, motion, smooth},
    widgets::{Paint, dimmer, panel, text_button},
};
use crate::kit::{
    Align, Art, Button, Clicked, Cue, Director, Game, Label, Modal, Scene, Sound, at, hex, z,
};
use bevy::prelude::*;

/// `titlescreen.as:46`
const MUSIC_START: f32 = 62.0;
/// The buttons are in. The original takes 150 ticks and cannot be hurried.
const READY: f32 = 112.0;

#[derive(Resource)]
struct Title {
    music: bool,
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Scene::MainMenu), enter)
        .add_systems(
            Update,
            (start_music, hurry)
                .after(TimelineSystems)
                .run_if(in_state(Scene::MainMenu)),
        );
}

fn enter(mut commands: Commands, art: Res<Art>) {
    let here = DespawnOnExit(Scene::MainMenu);
    commands.insert_resource(Title { music: false });
    commands.spawn((art.placed("title/background", z::BACKDROP), here.clone()));
    for cloud in clouds::day_sky(&art, z::BACKDROP + 1.0) {
        commands.spawn((cloud, here.clone()));
    }
    let piece = |name: &str, z: f32| art.sprite(&format!("title/logo-{name}"), 0.0, 0.0, z);
    commands.spawn((
        piece("ground", z::WORLD),
        motion(|t, pose| pose.alpha = smooth(t, 26.0, 70.0)),
        here.clone(),
    ));
    commands.spawn((
        piece("learn", z::WORLD + 1.0),
        motion(|t, pose| pose.y = -330.0 * (1.0 - ease(t, 12.0, 40.0, EaseFunction::BounceOut))),
        here.clone(),
    ));
    commands.spawn((
        piece("to", z::WORLD + 2.0),
        motion(|t, pose| pose.x = -330.0 * (1.0 - ease(t, 28.0, 50.0, EaseFunction::CubicOut))),
        here.clone(),
    ));
    commands.spawn((
        piece("fly", z::WORLD + 3.0),
        motion(|t, pose| {
            // Swoops in and lands on the beat that starts the music.
            let left = 1.0 - ease(t, 38.0, MUSIC_START, EaseFunction::CubicOut);
            pose.x = 520.0 * left;
            pose.y = -180.0 * left * left + 60.0 * (left * std::f32::consts::PI).sin();
        }),
        here.clone(),
    ));
    commands
        .spawn((
            art.button_with_keys(
                "title/button-play",
                320.0,
                424.0,
                z::UI,
                &[KeyCode::Enter, KeyCode::Space],
            ),
            motion(|t, pose| {
                pose.hide_unless(t > 84.0);
                let breath = 0.015 * (t * 0.12).sin() * linear(t, READY, READY + 20.0);
                pose.zoom(ease(t, 84.0, 104.0, EaseFunction::BackOut) + breath);
            }),
            here.clone(),
        ))
        .observe(play);
    commands
        .spawn((
            art.button("title/button-erase", 564.0, 456.0, z::UI),
            motion(|t, pose| pose.y += 50.0 * (1.0 - smooth(t, 92.0, READY))),
            here.clone(),
        ))
        .observe(|_: On<Clicked>, mut director: Director, mut sound: Sound| {
            sound.fade_music(0.4);
            director.go(Scene::EraseData);
        });
    commands
        .spawn((
            Transform::default(),
            motion(|t, pose| pose.y += 50.0 * (1.0 - smooth(t, 92.0, READY))),
            here,
        ))
        .with_children(|parent| {
            text_button(
                parent,
                &art,
                "CREDITS",
                (152.0, 456.0),
                96.0,
                z::UI,
                Paint::Grey,
            )
            .observe(open_credits);
            text_button(
                parent,
                &art,
                "EXIT",
                (451.0, 456.0),
                76.0,
                z::UI,
                Paint::Grey,
            )
            .observe(|_: On<Clicked>, mut exit: MessageWriter<AppExit>| {
                exit.write(AppExit::Success);
            });
        });
}

fn play(_: On<Clicked>, mut game: ResMut<Game>, mut director: Director, mut sound: Sound) {
    sound.fade_music(0.4);
    let screen = game.campaign.play();
    director.go(screen);
}

fn start_music(timeline: Res<Timeline>, mut title: ResMut<Title>, mut sound: Sound) {
    if !title.music && timeline.now() >= MUSIC_START {
        title.music = true;
        sound.music(Cue::Shop);
    }
}

/// A click or a key ends the entrance.
fn hurry(
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut timeline: ResMut<Timeline>,
) {
    let early = timeline.now() < READY && timeline.now() > 5.0;
    if early && (mouse.just_pressed(MouseButton::Left) || keys.get_just_pressed().len() > 0) {
        timeline.skip_to(READY);
    }
}

const CREDITS: [(f32, f32, &str, &str); 11] = [
    (40.0, 24.0, "#ffffff", "Learn to Fly"),
    (66.0, 13.0, "#6cc7f2", "A game by Light Bringer Games"),
    (100.0, 13.0, "#ffffff", "This is an unofficial port."),
    (
        118.0,
        11.0,
        "#bfe3f5",
        "Light Bringer Games did not make or endorse it.",
    ),
    (152.0, 13.0, "#ffffff", "Source: LBG-NCNC License v1.0"),
    (
        170.0,
        11.0,
        "#bfe3f5",
        "Copyright \u{a9} 2026 Light Bringer Games",
    ),
    (
        187.0,
        11.0,
        "#bfe3f5",
        "Non-commercial, non-compete, no warranty.",
    ),
    (
        221.0,
        11.0,
        "#ffffff",
        "Gear, ramps and icons from the author's art pack.",
    ),
    (
        238.0,
        11.0,
        "#ffffff",
        "Other art, sound and music made for this port.",
    ),
    (
        255.0,
        11.0,
        "#bfe3f5",
        "Fonts: Archivo Black, Gloria Hallelujah,",
    ),
    (
        271.0,
        11.0,
        "#bfe3f5",
        "Share Tech Mono, Old Standard TT (OFL 1.1)",
    ),
];

#[derive(Component)]
struct Credits;

fn open_credits(_: On<Clicked>, mut commands: Commands, art: Res<Art>) {
    let depth = z::OPTIONS + 50.0;
    commands
        .spawn((
            Credits,
            Modal,
            dimmer(0.55, depth),
            DespawnOnExit(Scene::MainMenu),
        ))
        .with_children(|parent| {
            let area = Rect::from_center_size(Vec2::new(320.0, 232.0), Vec2::new(400.0, 344.0));
            panel(parent, &art, area, 1.0);
            for (y, size, color, text) in CREDITS {
                parent.spawn((
                    Label::new(text, size)
                        .align(Align::Center)
                        .color(hex(color)),
                    Transform::from_translation(at(320.0, area.min.y + y, 2.0)),
                ));
            }
            text_button(
                parent,
                &art,
                "CLOSE",
                (320.0, area.max.y - 32.0),
                110.0,
                2.0,
                Paint::Blue,
            )
            .insert(Button {
                keys: vec![KeyCode::Escape, KeyCode::Enter],
                ..default()
            })
            .observe(
                |_: On<Clicked>, mut commands: Commands, open: Single<Entity, With<Credits>>| {
                    commands.entity(*open).despawn();
                },
            );
        });
}
