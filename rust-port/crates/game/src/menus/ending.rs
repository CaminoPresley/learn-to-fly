//! The ending in three parts: past the sound barrier, over the sea, into the iceberg. The
//! newspaper then asks where to go on (`!Outro/`).
use super::{
    flyer::{CLOSE_UP, dress},
    motion::{
        Sheet, Timeline, TimelineSystems, appear, during, ease, jitter, linear, mix, motion, smooth,
    },
    widgets::{dimmer, in_slot},
};
use crate::kit::{Art, Clicked, Cue, Director, Game, Scene, Sound, at, z};
use bevy::{ecs::hierarchy::ChildSpawnerCommands, prelude::*};
use game_core::{EndingChoice, Loadout, Rng, ending_rating};

/// Lengths of `Outro1` and `Outro2`, and the frame of `outro3anim` at which the iceberg breaks.
/// The music has its great chord there.
const SEA: f32 = 265.0;
const ICEBERG: f32 = SEA + 113.0;
const HIT: f32 = ICEBERG + 61.0;
/// Debris flies until frame 77 (`outro3anim.as:34`).
const DEBRIS_TICKS: u32 = 16;
/// `outro3anim` stands still from frame 251: the iceberg is gone.
const SUNK: f32 = ICEBERG + 251.0;
const PAPER: f32 = SUNK + 130.0;
/// `Outro1.as:5`
const SHAKE_FROM: f32 = 100.0;

const SEA_LINE: f32 = 420.0;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Scene::Ending), enter).add_systems(
        Update,
        play_noises
            .after(TimelineSystems)
            .run_if(in_state(Scene::Ending)),
    );
}

const NOISES: [(f32, Cue, f32); 5] = [
    (SHAKE_FROM, Cue::Jump, 0.9),
    (HIT, Cue::IcebergCrash, 1.0),
    (HIT + 95.0, Cue::Splash, 0.9),
    (SUNK + 8.0, Cue::Splash, 0.4),
    (PAPER, Cue::Jump, 0.35),
];

fn play_noises(timeline: Res<Timeline>, mut before: Local<f32>, mut sound: Sound) {
    let now = timeline.now();
    for (time, cue, volume) in NOISES {
        if (*before..now).contains(&time) {
            sound.play_at(cue, volume);
        }
    }
    *before = now;
}

fn enter(mut commands: Commands, art: Res<Art>, mut game: ResMut<Game>, mut sound: Sound) {
    game.campaign.show_ending();
    let here = DespawnOnExit(Scene::Ending);
    let days = game.campaign.state().day;
    let loadout = game.campaign.state().loadout;
    let mut part = |from: f32, to: f32, build: &mut dyn FnMut(&mut ChildSpawnerCommands)| {
        commands
            .spawn((
                Transform::default(),
                motion(move |t, pose| pose.hide_unless(during(t, from, to))),
                here.clone(),
            ))
            .with_children(|parent| build(parent));
    };
    part(0.0, SEA, &mut |parent| {
        sound_barrier(parent, &art, &loadout)
    });
    part(SEA, ICEBERG, &mut |parent| {
        over_the_sea(parent, &art, &loadout, &mut game.rng)
    });
    part(ICEBERG, f32::INFINITY, &mut |parent| {
        iceberg(parent, &art, &loadout, &mut game.rng);
        newspaper(parent, &art, days);
    });
    // Flashes over the cuts and the hit.
    commands.spawn((
        Sprite::from_color(Color::WHITE, Vec2::new(644.0, 484.0)),
        Transform::from_translation(at(320.0, 240.0, z::UI + 100.0)),
        motion(|t, pose| {
            let flash = |at: f32, rise: f32, fall: f32| {
                linear(t, at - rise, at).min(1.0 - linear(t, at, at + fall))
            };
            pose.alpha = flash(SEA, 10.0, 12.0)
                .max(flash(ICEBERG, 5.0, 10.0))
                .max(0.95 * flash(HIT, 1.0, 9.0))
                .max(0.5 * flash(SHAKE_FROM, 2.0, 8.0));
        }),
        here,
    ));
    sound.music(Cue::Outro);
}

/// `Outro1`: a close-up, with everything rattling.
fn sound_barrier(parent: &mut ChildSpawnerCommands, art: &Art, loadout: &Loadout) {
    parent.spawn((
        art.placed("outro/rush", z::BACKDROP),
        motion(|t, pose| {
            // `Outro1.as:8`: up by 0.5 per frame to 15, then down by 0.6.
            let age = t - SHAKE_FROM;
            let strength = (age * 0.5).min(15.5 - (age - 31.0) * 0.6).max(0.0);
            let shake = jitter(t * 1.4, 0.0) * strength / 2.0;
            pose.x += shake.x;
            pose.y += shake.y;
        }),
    ));
    for i in 0..2 {
        let first = 1000.0 * i as f32;
        for (depth, speed, y) in [(1.0, 58.0, 300.0), (60.0, 83.0, 140.0)] {
            parent.spawn((
                art.sprite("sky/wind-streaks", 0.0, y, z::BACKDROP + depth),
                motion(move |t, pose| {
                    pose.x = (first - speed * t).rem_euclid(2000.0) - 1000.0;
                    pose.alpha = 0.35 + 0.55 * linear(t, 20.0, SHAKE_FROM);
                }),
            ));
        }
    }
    let flight = |t: f32| {
        // Falls behind a little until the bang, then tears away.
        let bang = ease(
            t,
            SHAKE_FROM - 4.0,
            SHAKE_FROM + 14.0,
            EaseFunction::BackOut,
        );
        let away = ease(t, SEA - 34.0, SEA, EaseFunction::CubicIn);
        let shake = jitter(t * 1.7, 5.0) * (1.0 + 3.0 * appear(t, 60.0, 170.0, 40.0));
        let x = mix(-330.0, 262.0, ease(t, 0.0, 46.0, EaseFunction::CubicOut));
        let x = x + 36.0 * bang + 700.0 * away;
        Vec2::new(x, 268.0 + 9.0 * (t * 0.06).sin()) + shake
    };
    parent.spawn((
        art.sprite("outro/shock-cone", 0.0, 0.0, z::WORLD + 1.0),
        motion(move |t, pose| {
            let place = flight(t) + Vec2::new(212.0, 0.0);
            (pose.x, pose.y) = place.into();
            let formed = linear(t, SHAKE_FROM - 34.0, SHAKE_FROM);
            let burst = linear(t, SHAKE_FROM, SHAKE_FROM + 10.0);
            pose.alpha = 0.75 * formed * (1.0 - 0.55 * burst) * (0.85 + 0.15 * (t * 1.9).sin());
            pose.zoom(1.25 + 0.3 * formed + 0.5 * burst);
        }),
    ));
    parent
        .spawn((
            Transform::from_translation(at(0.0, 0.0, z::WORLD)),
            motion(move |t, pose| {
                (pose.x, pose.y) = flight(t).into();
                pose.turn = 90.0 - 4.0 * (t * 0.06).cos();
                pose.zoom(CLOSE_UP);
            }),
        ))
        .with_children(|hero| dress(hero, art, loadout, true));
    parent.spawn((
        art.sprite("outro/heat-glow", 0.0, 0.0, z::WORLD + 2.0),
        motion(move |t, pose| {
            (pose.x, pose.y) = (flight(t) + Vec2::new(118.0, 10.0)).into();
            pose.alpha = (0.15 + 0.6 * smooth(t, SHAKE_FROM, SEA)) * linear(t, 40.0, SHAKE_FROM);
            pose.zoom(1.0 + 0.06 * (t * 1.3).sin());
        }),
    ));
}

fn sea(parent: &mut ChildSpawnerCommands, art: &Art, line: f32, speed: f32) {
    for (name, depth) in [("sea/sea-back", 20.0), ("sea/sea-front", 60.0)] {
        for i in 0..3 {
            let first = 500.0 * i as f32;
            parent.spawn((
                art.sprite(name, 0.0, line, z::WORLD + depth),
                motion(move |t, pose| {
                    pose.x = (first - speed * t).rem_euclid(1500.0) - 500.0;
                }),
            ));
        }
    }
}

/// `Outro2`: he races over the water, and something white comes up ahead.
fn over_the_sea(parent: &mut ChildSpawnerCommands, art: &Art, loadout: &Loadout, rng: &mut Rng) {
    parent.spawn(art.sprite("sky/sky-0-ground", 0.0, 0.0, z::BACKDROP));
    sea(parent, art, 400.0, 46.0);
    parent.spawn((
        art.sprite("outro/iceberg-far", 540.0, 404.0, z::WORLD + 10.0),
        motion(|t, pose| {
            let near = linear(t, SEA, ICEBERG);
            pose.zoom(0.25 + 1.5 * near.powi(3) + 0.3 * near);
            pose.x += 20.0 * near;
        }),
    ));
    let mut random = || rng.next_f64() as f32;
    for i in 0..6 {
        // `Outro2.as:12`
        let shape = 1 + i % 3;
        let scale = 0.4 + random() * 0.7;
        let half = art.get(&format!("clouds/cloud-{shape}")).size.x * scale / 2.0;
        let (x, y, speed) = (random() * 1000.0, random() * 330.0, 75.0 + random() * 50.0);
        let depth = if i % 2 == 0 { 5.0 } else { 70.0 };
        parent.spawn((
            art.sprite(&format!("clouds/cloud-{shape}"), x, y, z::WORLD + depth),
            motion(move |t, pose| {
                let span = 900.0 + 2.0 * half;
                pose.x = (x - speed * (t - SEA)).rem_euclid(span) - half;
                // Drawn out by the speed.
                pose.scale = Vec2::new(scale * 1.7, scale * 0.8);
                pose.alpha = 0.9;
            }),
        ));
    }
    parent
        .spawn((
            Transform::from_translation(at(0.0, 0.0, z::WORLD + 40.0)),
            motion(|t, pose| {
                let age = t - SEA;
                pose.x = mix(
                    -60.0,
                    180.0,
                    ease(t, SEA, SEA + 26.0, EaseFunction::CubicOut),
                ) + 520.0 * ease(t, ICEBERG - 24.0, ICEBERG, EaseFunction::CubicIn);
                pose.y = 232.0 + 14.0 * (age * 0.09).sin() + jitter(t * 1.5, 1.0).y;
                pose.turn = 90.0 + 5.0 * (age * 0.09).cos();
                pose.zoom(1.25);
            }),
        ))
        .with_children(|hero| dress(hero, art, loadout, false));
}

/// How far the iceberg has gone down, from 0 to 1.
fn sinking(t: f32) -> f32 {
    ease(t, HIT + 40.0, SUNK, EaseFunction::QuadraticIn)
}

/// `Outro3`
fn iceberg(parent: &mut ChildSpawnerCommands, art: &Art, loadout: &Loadout, rng: &mut Rng) {
    let place = art.get("outro/iceberg-whole").place.unwrap_or_default();
    parent.spawn(art.sprite("sky/sky-0-ground", 0.0, 0.0, z::BACKDROP));
    // `outro3anim.as:42`
    for (shape, x, y, scale, speed) in [
        (1, 90.0, 70.0, 0.7, 0.2),
        (1, 520.0, 60.0, 0.5, 0.85),
        (1, 300.0, 130.0, 0.45, 0.4),
        (2, 690.0, 110.0, 0.6, 0.9),
        (2, 210.0, 190.0, 0.5, 0.6),
        (3, 420.0, 30.0, 0.5, 0.4),
    ] {
        parent.spawn((
            art.sprite(&format!("clouds/cloud-{shape}"), x, y, z::BACKDROP + 1.0),
            motion(move |t, pose| {
                pose.x = -200.0 + (x + 200.0 - speed * (t - ICEBERG)).rem_euclid(1000.0);
                pose.zoom(scale);
            }),
        ));
    }
    sea(parent, art, SEA_LINE, 1.0);

    let tremble = |t: f32| {
        let force = linear(t, HIT, HIT + 2.0) * (1.0 - linear(t, HIT + 4.0, HIT + 44.0));
        jitter(t * 1.5, 7.0) * 6.0 * force
    };
    parent.spawn((
        art.placed("outro/iceberg-whole", z::WORLD + 30.0),
        motion(move |t, pose| {
            pose.hide_unless(t < HIT + 26.0);
            pose.x += tremble(t).x;
            pose.y += tremble(t).y;
        }),
    ));
    parent.spawn((
        art.placed("outro/iceberg-cracks", z::WORLD + 31.0),
        Sheet(art.get("outro/iceberg-cracks").clone()),
        motion(move |t, pose| {
            pose.hide_unless(during(t, HIT + 2.0, HIT + 26.0));
            pose.frame = ((t - HIT - 2.0).max(0.0) / 4.0) as u32;
            pose.x += tremble(t).x;
            pose.y += tremble(t).y;
        }),
    ));
    parent.spawn((
        art.placed("outro/iceberg-bottom", z::WORLD + 30.0),
        motion(move |t, pose| {
            pose.hide_unless(during(t, HIT + 26.0, SUNK));
            pose.x += tremble(t).x;
            pose.y += 330.0 * sinking(t) + 14.0 * smooth(t, HIT + 26.0, HIT + 60.0);
            pose.turn = -3.0 * smooth(t, HIT + 40.0, SUNK);
        }),
    ));
    parent.spawn((
        art.placed("outro/iceberg-top", z::WORLD + 31.0),
        motion(move |t, pose| {
            pose.hide_unless(during(t, HIT + 26.0, SUNK));
            // Tips over backwards and slides off the lower half.
            let fall = ease(t, HIT + 26.0, HIT + 120.0, EaseFunction::QuadraticIn);
            pose.turn = 34.0 * fall;
            pose.x += 190.0 * fall + tremble(t).x;
            pose.y += 420.0 * fall * fall;
        }),
    ));
    for (x, start, size) in [(560.0, HIT + 95.0, 1.9), (470.0, HIT + 118.0, 1.4)] {
        splash(parent, art, x, start, size);
    }
    spawn_debris(parent, art, rng, place);

    parent.spawn((
        art.placed("outro/impact", z::WORLD + 45.0),
        motion(|t, pose| {
            pose.hide_unless(during(t, HIT, HIT + 6.0));
            pose.zoom(0.7 + 0.25 * (t - HIT));
            pose.turn = 11.0 * (t - HIT);
        }),
    ));
    let dust = art.get("effects/dust");
    for (i, (x, y, size)) in [(0.0, 0.0, 1.5), (20.0, -70.0, 1.0), (14.0, 74.0, 1.1)]
        .into_iter()
        .enumerate()
    {
        let start = HIT + 2.0 + 4.0 * i as f32;
        parent.spawn((
            art.sprite("effects/dust", place.x + x, place.y + y, z::WORLD + 46.0),
            Sheet(dust.clone()),
            motion(move |t, pose| {
                let age = t - start;
                pose.hide_unless((0.0..48.0).contains(&age));
                pose.frame = (age.max(0.0) / 4.0) as u32;
                pose.zoom(size * (1.0 + 0.012 * age));
                pose.x -= 0.5 * age;
            }),
        ));
    }
    parent
        .spawn((
            Transform::from_translation(at(0.0, 0.0, z::WORLD + 44.0)),
            motion(move |t, pose| {
                pose.hide_unless(t < HIT);
                let flown = linear(t, HIT - 26.0, HIT);
                pose.x = mix(-70.0, place.x - 14.0, flown);
                pose.y = mix(place.y - 46.0, place.y, flown);
                pose.turn = 96.0;
                pose.zoom(1.25);
            }),
        ))
        .with_children(|hero| dress(hero, art, loadout, false));
    survivor(parent, art);

    parent.spawn((
        art.sprite("outro/the-end", 320.0, 150.0, z::UI),
        motion(|t, pose| {
            pose.alpha = appear(t, SUNK + 34.0, PAPER + 14.0, 12.0);
            pose.zoom(0.8 + 0.2 * ease(t, SUNK + 34.0, SUNK + 54.0, EaseFunction::BackOut));
        }),
    ));
}

fn splash(parent: &mut ChildSpawnerCommands, art: &Art, x: f32, start: f32, size: f32) {
    parent.spawn((
        art.sprite("effects/splash", x, SEA_LINE + 4.0, z::WORLD + 59.0),
        Sheet(art.get("effects/splash").clone()),
        motion(move |t, pose| {
            pose.hide_unless(during(t, start, start + 25.0));
            pose.frame = (t - start).max(0.0) as u32;
            pose.zoom(size);
        }),
    ));
}

/// Three pieces per tick (`outro3anim.as:9`).
fn spawn_debris(parent: &mut ChildSpawnerCommands, art: &Art, rng: &mut Rng, from: Vec2) {
    let mut random = || rng.next_f64() as f32;
    for i in 0..DEBRIS_TICKS * 3 {
        let start = HIT + (i / 3) as f32;
        let shape = 1 + (random() * 5.0) as u32;
        let scale = Vec2::new(0.3 + random() * 0.8, 0.3 + random() * 0.8);
        let speed = Vec2::new(-10.0 - random() * 50.0, (random() - 0.8) * 40.0);
        let spin = (random() - 0.2) * 50.0;
        parent.spawn((
            art.sprite(
                &format!("ending/iceberg-debris-{}", shape.min(5)),
                from.x,
                from.y,
                z::WORLD + 47.0,
            ),
            motion(move |t, pose| {
                let age = t - start;
                // Sum of `vx *= 0.99` and `vy++` over the ticks so far.
                let fallen = speed.y * age + age * (age - 1.0) / 2.0;
                pose.hide_unless(age >= 0.0 && from.y + fallen < 500.0);
                pose.x += speed.x * (1.0 - 0.99f32.powf(age.max(0.0))) / 0.01;
                pose.y += fallen;
                pose.scale = scale;
                pose.turn = spin * age;
            }),
        ));
    }
}

/// He bobs up where the iceberg was, none the worse for it.
fn survivor(parent: &mut ChildSpawnerCommands, art: &Art) {
    let up = SUNK + 8.0;
    splash(parent, art, 330.0, up, 0.8);
    parent.spawn((
        art.sprite("player/penguin", 330.0, SEA_LINE, z::WORLD + 58.0),
        motion(move |t, pose| {
            pose.hide_unless(t >= up);
            let risen = ease(t, up, up + 20.0, EaseFunction::BackOut);
            pose.y += 60.0 - 72.0 * risen + 3.5 * ((t - up) * 0.1).sin();
            pose.turn = 6.0 * ((t - up) * 0.07).sin();
            pose.zoom(1.25);
        }),
    ));
}

/// `gameoverboard` and the two buttons of `endgametxt`.
fn newspaper(parent: &mut ChildSpawnerCommands, art: &Art, days: u32) {
    parent.spawn((
        dimmer(0.45, z::UI + 1.0),
        motion(|t, pose| pose.alpha *= linear(t, PAPER, PAPER + 20.0)),
    ));
    let paper = art.get("outro/newspaper");
    let place = paper.place.unwrap_or_default();
    parent
        .spawn((
            paper.sprite(),
            Transform::from_translation(at(place.x, place.y, z::UI + 2.0)),
            motion(|t, pose| {
                let near = ease(t, PAPER, PAPER + 23.0, EaseFunction::CubicOut);
                pose.hide_unless(near > 0.0);
                pose.zoom(near);
                pose.turn = -720.0 * (1.0 - near);
            }),
        ))
        .with_children(|page| {
            page.spawn(in_slot(paper, "days", &format!("{days} Days"), 1.0));
            let comment = &paper.lines("comments")[usize::from(ending_rating(days)) - 1];
            page.spawn(in_slot(paper, "comment", comment, 1.0));
        });
    for (name, x, choice) in [
        ("outro/button-menu", 222.0, EndingChoice::MainMenu),
        ("outro/button-continue", 418.0, EndingChoice::Shop),
    ] {
        parent
            .spawn((
                art.button(name, x, 448.0, z::UI + 3.0),
                motion(|t, pose| {
                    let risen = ease(t, PAPER + 30.0, PAPER + 46.0, EaseFunction::BackOut);
                    pose.hide_unless(t > PAPER + 30.0);
                    pose.y += 70.0 * (1.0 - risen);
                }),
            ))
            .observe(
                move |_: On<Clicked>,
                      mut game: ResMut<Game>,
                      mut director: Director,
                      mut sound: Sound| {
                    let game = &mut *game;
                    let flight = game.flight.as_ref().expect("a flight led here");
                    director.go(game.campaign.choose_ending(choice, flight));
                    sound.fade_music(0.8);
                },
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_have_the_original_lengths() {
        // 265 + 113 + 61, where the music's ninth bar starts.
        assert_eq!(HIT, 439.0);
        const { assert!(HIT + 120.0 < SUNK && SUNK < PAPER) };
        // Music ends at frame 1179; the buttons are up long before.
        const { assert!(PAPER + 46.0 < 900.0) };
    }
}
