//! The opening cartoon: a penguin reads that he cannot fly, and does not take it well.
//!
//! The original runs for 1331 frames (`Intro.as:14`). The cuts here follow the bars of its new
//! music, which is just as long.
use super::motion::{
    Pose, Sheet, Timeline, TimelineSystems, appear, during, ease, jitter, linear, mix, motion,
    smooth,
};
use crate::kit::{Art, Clicked, Cue, Director, Scene, Sound, at, z};
use bevy::{ecs::hierarchy::ChildSpawnerCommands, prelude::*};

/// Ticks per bar, at 108 beats per minute.
const BAR: f32 = 4.0 * 60.0 / 108.0 * 30.0;
const END: f32 = 1331.0;

const ROOM: f32 = 2.0 * BAR;
const READING: f32 = 4.0 * BAR;
const PAGE: f32 = 5.0 * BAR;
/// The music turns sad.
const SHOCK: f32 = 8.0 * BAR;
const SULK: f32 = 9.0 * BAR;
/// And then sly.
const ANGER: f32 = 12.0 * BAR;
const SCHEME: f32 = 13.0 * BAR;
/// Full band: the door goes.
const OUTSIDE: f32 = 15.5 * BAR;
const KICK: f32 = 16.0 * BAR;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Scene::Intro), enter).add_systems(
        Update,
        run.after(TimelineSystems).run_if(in_state(Scene::Intro)),
    );
}

/// Sounds that go with the picture.
const NOISES: [(f32, Cue, f32); 3] = [
    (PAGE + BAR * 1.5, Cue::ButtonOver, 0.8),
    (KICK, Cue::IcebergCrash, 0.55),
    (KICK + 24.0, Cue::Jump, 0.4),
];

fn enter(mut commands: Commands, art: Res<Art>, mut sound: Sound) {
    let here = DespawnOnExit(Scene::Intro);
    let shots: [(f32, f32, fn(&mut ChildSpawnerCommands, &Art)); 9] = [
        (0.0, ROOM, igloo_at_night),
        (ROOM, READING, room_calm),
        (READING, PAGE, face_calm),
        (PAGE, SHOCK, page),
        (SHOCK, SULK, face_shock),
        (SULK, ANGER, room_sulk),
        (ANGER, SCHEME, face_angry),
        (SCHEME, OUTSIDE, room_scheme),
        (OUTSIDE, f32::INFINITY, breakout),
    ];
    for (from, to, build) in shots {
        commands
            .spawn((
                Transform::default(),
                motion(move |t, pose| pose.hide_unless(during(t, from, to))),
                here.clone(),
            ))
            .with_children(|shot| build(shot, &art));
    }
    // Black at the start, and a blink between the big cuts.
    commands.spawn((
        Sprite::from_color(Color::BLACK, Vec2::new(644.0, 484.0)),
        Transform::from_translation(at(320.0, 240.0, z::UI - 1.0)),
        motion(|t, pose| {
            let blink = |cut: f32| 1.0 - (t - cut).abs() / 7.0;
            pose.alpha = (1.0 - linear(t, 4.0, 34.0))
                .max(blink(ROOM))
                .max(blink(OUTSIDE))
                .max(0.0);
        }),
        here.clone(),
    ));
    let keys = [KeyCode::Escape, KeyCode::Enter, KeyCode::Space];
    commands
        .spawn((
            art.button_with_keys("common/button-skip", 586.0, 456.0, z::UI, &keys),
            here,
        ))
        .observe(|_: On<Clicked>, mut director: Director, mut sound: Sound| {
            sound.stop_all();
            director.enter(Scene::MainMenu);
        });
    sound.music(Cue::Intro);
}

fn run(timeline: Res<Timeline>, mut before: Local<f32>, mut director: Director, mut sound: Sound) {
    let now = timeline.now();
    for (time, cue, volume) in NOISES {
        if (*before..now).contains(&time) {
            sound.play_at(cue, volume);
        }
    }
    // Once only: asked again as the fade ends, the director would fade a second time.
    let over = (*before..now).contains(&END);
    *before = now;
    if over {
        director.go(Scene::MainMenu);
    }
}

fn igloo(shot: &mut ChildSpawnerCommands, art: &Art) {
    shot.spawn(art.placed("intro/igloo", 0.0));
}

fn igloo_at_night(shot: &mut ChildSpawnerCommands, art: &Art) {
    shot.spawn((
        Transform::default(),
        motion(|t, pose| pose.zoom_on(320.0, 330.0, 1.0 + 0.35 * smooth(t, 20.0, ROOM + 20.0))),
    ))
    .with_children(|shot| {
        igloo(shot, art);
        shot.spawn(art.placed("intro/door", 1.0));
        snowfall(shot, art);
    });
}

/// Slow flakes, unlike the storm between the screens.
fn snowfall(shot: &mut ChildSpawnerCommands, art: &Art) {
    for i in 0..36 {
        let i = i as f32;
        // Spread evenly without a pattern that shows.
        let (x, y) = ((i * 0.618).fract() * 660.0, (i * 0.755).fract() * 500.0);
        let size = 0.12 + 0.2 * (i * 0.33).fract();
        shot.spawn((
            art.sprite("common/snowflake", x, y, 3.0),
            motion(move |t, pose| {
                pose.x =
                    -10.0 + (x - t * size * 1.2 + 6.0 * (t * 0.03 + i).sin()).rem_euclid(660.0);
                pose.y = -10.0 + (y + t * size * 5.0).rem_euclid(500.0);
                pose.scale = Vec2::splat(size);
                pose.alpha = 0.85;
            }),
        ));
    }
}

/// The room, with the camera closing in on the stool between two times.
fn room(
    shot: &mut ChildSpawnerCommands,
    art: &Art,
    (from, to): (f32, f32),
    zoom: (f32, f32),
    fill: impl FnOnce(&mut ChildSpawnerCommands),
) {
    shot.spawn((
        Transform::default(),
        motion(move |t, pose| {
            pose.zoom_on(400.0, 330.0, mix(zoom.0, zoom.1, smooth(t, from, to)));
        }),
    ))
    .with_children(|shot| {
        shot.spawn(art.placed("intro/room", 0.0));
        fill(shot);
    });
}

fn room_calm(shot: &mut ChildSpawnerCommands, art: &Art) {
    room(shot, art, (ROOM, READING), (1.0, 1.15), |shot| {
        shot.spawn((
            art.placed("intro/penguin-calm", 1.0),
            // Nods along while he reads.
            motion(|t, pose| {
                pose.turn = 1.5 * (t * 0.09).sin();
                pose.scale.y = 1.0 + 0.012 * (t * 0.19).sin();
            }),
        ));
    });
}

fn face_calm(shot: &mut ChildSpawnerCommands, art: &Art) {
    shot.spawn((art.placed("intro/face-calm", 0.0), motion(lean_in)));
}

/// He leans towards the screen, once and slowly: the whole face moves, so anything that starts over
/// looks like a stutter.
fn lean_in(t: f32, pose: &mut Pose) {
    pose.zoom_on(320.0, 240.0, mix(1.04, 1.16, linear(t, READING, PAGE)));
}

fn page(shot: &mut ChildSpawnerCommands, art: &Art) {
    let found = PAGE + BAR * 1.5;
    shot.spawn((
        Transform::default(),
        motion(move |t, pose| {
            let close = ease(t, PAGE + BAR * 0.75, found + 20.0, EaseFunction::CubicInOut);
            let creep = 0.15 * linear(t, found + 20.0, SHOCK);
            pose.zoom_on(200.0, 178.0, 1.0 + 1.6 * close + creep);
            // Brings the word to the middle as it grows.
            pose.x += 110.0 * close;
            pose.y += 50.0 * close;
        }),
    ))
    .with_children(|shot| {
        shot.spawn(art.placed("intro/screen", 0.0));
        let marker = art.get("intro/highlight");
        let place = marker.place.unwrap_or_default();
        shot.spawn((
            marker.sprite(),
            Transform::from_translation(at(place.x, place.y, 1.0)),
            motion(move |t, pose| {
                let drawn = linear(t, found, found + 14.0);
                pose.hide_unless(drawn > 0.0);
                pose.scale.x = drawn.max(0.01);
            }),
        ));
    });
}

fn face_shock(shot: &mut ChildSpawnerCommands, art: &Art) {
    shot.spawn((
        art.placed("intro/face-shock", 0.0),
        motion(|t, pose| {
            let jolt = 1.0 - linear(t, SHOCK, SHOCK + 18.0);
            let near = ease(t, SHOCK, SHOCK + 12.0, EaseFunction::BackOut);
            pose.zoom_on(
                320.0,
                250.0,
                1.03 + 0.15 * near + 0.05 * linear(t, SHOCK, SULK),
            );
            let shake = jitter(t, 0.0) * 9.0 * jolt;
            pose.x += shake.x;
            pose.y += shake.y;
        }),
    ));
}

fn room_sulk(shot: &mut ChildSpawnerCommands, art: &Art) {
    room(shot, art, (SULK, ANGER), (1.35, 1.0), |shot| {
        shot.spawn((
            art.placed("intro/penguin-shock", 1.0),
            motion(|t, pose| pose.hide_unless(t < SULK + BAR)),
        ));
        shot.spawn((
            art.placed("intro/penguin-calm", 1.0),
            // Sinks into himself, sighing.
            motion(|t, pose| {
                pose.hide_unless(t >= SULK + BAR);
                let sunk = smooth(t, SULK + BAR, SULK + BAR * 1.6);
                let sigh = 0.015 * (t * 0.08).sin();
                pose.scale = Vec2::new(1.0 + 0.04 * sunk, 1.0 - 0.1 * sunk + sigh);
                pose.turn = 7.0 * sunk;
            }),
        ));
        thought(shot, art, SULK + BAR * 1.6, ANGER - 12.0);
    });
}

/// He pictures himself in the air. The bubble grows from its tail.
fn thought(shot: &mut ChildSpawnerCommands, art: &Art, from: f32, to: f32) {
    shot.spawn((
        art.sprite("intro/thought", 344.0, 258.0, 2.0),
        motion(move |t, pose| {
            pose.hide_unless(during(t, from, to));
            let grown = ease(t, from, from + 14.0, EaseFunction::BackOut);
            let burst = ease(t, to - 6.0, to, EaseFunction::CubicIn);
            pose.zoom(grown + 0.25 * burst);
            pose.alpha *= 1.0 - burst;
            pose.y += 3.0 * (t * 0.1).sin();
        }),
    ));
}

fn face_angry(shot: &mut ChildSpawnerCommands, art: &Art) {
    shot.spawn((
        art.placed("intro/face-angry", 0.0),
        motion(|t, pose| {
            pose.zoom_on(320.0, 240.0, 1.04 + 0.22 * linear(t, ANGER, SCHEME));
            let shake = jitter(t, 2.0) * 2.5 * linear(t, ANGER + 25.0, SCHEME);
            pose.x += shake.x;
            pose.y += shake.y;
        }),
    ));
}

fn room_scheme(shot: &mut ChildSpawnerCommands, art: &Art) {
    let off = OUTSIDE - 30.0;
    room(shot, art, (SCHEME, OUTSIDE), (1.0, 1.12), |shot| {
        shot.spawn((
            art.placed("intro/penguin-angry", 1.0),
            motion(move |t, pose| {
                // Hops on the stool, harder and harder, then jumps off to the left.
                let beat = ((t - SCHEME) / (BAR / 4.0)).fract();
                let heat = 0.4 + 0.6 * linear(t, SCHEME, off);
                let hop = (beat * std::f32::consts::PI).sin();
                pose.y -= 14.0 * heat * hop;
                pose.scale = Vec2::new(1.0 - 0.03 * heat * hop, 1.0 + 0.04 * heat * hop);
                let gone = linear(t, off, OUTSIDE);
                pose.x -= 420.0 * gone * gone;
                pose.y -= 70.0 * (gone * std::f32::consts::PI).sin();
                if gone > 0.0 {
                    pose.scale.x = -1.0;
                }
            }),
        ));
        thought(shot, art, SCHEME + 16.0, off - 4.0);
    });
}

fn breakout(shot: &mut ChildSpawnerCommands, art: &Art) {
    shot.spawn((
        Transform::default(),
        motion(|t, pose| {
            pose.zoom_on(
                320.0,
                330.0,
                1.35 - 0.3 * ease(t, KICK, KICK + 30.0, EaseFunction::CubicOut),
            );
            let shake = jitter(t, 4.0) * 10.0 * (1.0 - linear(t, KICK, KICK + 26.0));
            if t >= KICK {
                pose.x += shake.x;
                pose.y += shake.y;
            }
        }),
    ))
    .with_children(|shot| {
        igloo(shot, art);
        snowfall(shot, art);
        // Someone is kicking it from behind.
        shot.spawn((
            art.placed("intro/door", 1.0),
            motion(|t, pose| {
                pose.hide_unless(t < KICK);
                let thump = [OUTSIDE + 8.0, OUTSIDE + 20.0]
                    .map(|at| appear(t, at, at + 6.0, 2.0))
                    .into_iter()
                    .fold(0.0, f32::max);
                pose.zoom(1.0 + 0.05 * thump);
                pose.turn = 3.0 * thump;
            }),
        ));
        shot.spawn((
            art.sprite("intro/door-broken", 320.0, 341.0, 4.0),
            motion(|t, pose| {
                let age = t - KICK;
                pose.hide_unless((0.0..34.0).contains(&age));
                pose.x -= 7.0 * age;
                pose.y += -9.0 * age + 0.42 * age * age;
                pose.turn = -13.0 * age;
                pose.zoom(1.0 + 0.075 * age);
            }),
        ));
        let dust = art.get("effects/dust");
        for (i, (x, y, size)) in [
            (320.0, 352.0, 1.5),
            (268.0, 372.0, 1.1),
            (376.0, 370.0, 1.2),
        ]
        .into_iter()
        .enumerate()
        {
            let start = KICK + 3.0 * i as f32;
            shot.spawn((
                art.sprite("effects/dust", x, y, 3.0),
                Sheet(dust.clone()),
                motion(move |t, pose| {
                    let age = t - start;
                    pose.hide_unless((0.0..36.0).contains(&age));
                    pose.frame = (age.max(0.0) / 3.0) as u32;
                    pose.zoom(size * (1.0 + 0.01 * age));
                    pose.y -= 0.6 * age;
                }),
            ));
        }
        shot.spawn((
            art.sprite("day/penguin-walk", 320.0, 392.0, 2.0),
            Sheet(art.get("day/penguin-walk").clone()),
            motion(|t, pose| {
                let age = t - KICK - 16.0;
                pose.hide_unless(age > 0.0);
                // Stands in the doorway a moment, then marches off to learn how.
                let steps = (age - 34.0).max(0.0);
                pose.x += 1.9 * steps;
                pose.y += 14.0 * linear(steps, 0.0, 30.0);
                pose.frame = if steps > 0.0 {
                    (steps / 2.0) as u32 % 8
                } else {
                    0
                };
                pose.zoom(1.0 + 0.15 * linear(steps, 0.0, 30.0));
            }),
        ));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shots_follow_each_other_to_the_end() {
        let cuts = [
            0.0, ROOM, READING, PAGE, SHOCK, SULK, ANGER, SCHEME, OUTSIDE, KICK, END,
        ];
        assert!(cuts.is_sorted_by(|a, b| a < b), "{cuts:?}");
        assert!(NOISES.iter().all(|(time, ..)| *time < END));
    }

    #[test]
    fn the_reading_face_moves_once() {
        let start = Pose {
            x: 0.0,
            y: 0.0,
            scale: Vec2::ONE,
            turn: 0.0,
            alpha: 1.0,
            frame: 0,
        };
        let poses: Vec<Pose> = (READING as u32..=PAGE as u32)
            .map(|t| {
                let mut pose = start;
                lean_in(t as f32, &mut pose);
                pose
            })
            .collect();
        for pair in poses.windows(2) {
            let step = pair[0].x - pair[1].x;
            assert!((0.0..1.5).contains(&step), "{pair:?}");
            assert!(pair[0].scale.x <= pair[1].scale.x, "{pair:?}");
        }
        assert!(poses[poses.len() - 1].scale.x > poses[0].scale.x + 0.1);
    }
}
