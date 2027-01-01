//! The flight: ramp, air, water, results.
//!
//! [`Run`] steps the rules 30 times per second and keeps the last two states. Everything is drawn
//! from a [`View`] between them, so motion is smooth at any refresh rate.

mod hud;
mod pause;
mod results;
mod rig;
mod scenery;

use crate::kit::{Cue, Director, Game, KitSystems, Paused, Pointer, Scene, Sound};
use bevy::prelude::*;
use game_core::{Flight, FlightEvent, FlightResult, Input, Phase, Vec2 as Point};

pub struct FlightPlugin;

/// Depths between `z::WORLD` and `z::UI`, back to front.
mod layer {
    use crate::kit::z::WORLD;
    pub const SKY: f32 = 0.0;
    pub const STARS: f32 = 10.0;
    pub const WIND: f32 = 20.0;
    pub const CLOUDS: f32 = 30.0;
    pub const SEA_BACK: f32 = WORLD;
    pub const RAMP: f32 = WORLD + 10.0;
    pub const SPRAY: f32 = WORLD + 20.0;
    pub const PLAYER: f32 = WORLD + 30.0;
    pub const SEA_FRONT: f32 = WORLD + 40.0;
    pub const SPLASH: f32 = WORLD + 50.0;
}

impl Plugin for FlightPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Controls>()
            .add_systems(
                OnEnter(Scene::Flight),
                (
                    begin,
                    (scenery::spawn, rig::spawn, hud::spawn, results::spawn),
                )
                    .chain(),
            )
            .add_systems(OnExit(Scene::Flight), end)
            .add_systems(
                PreUpdate,
                read_controls
                    .after(KitSystems::Buttons)
                    .run_if(in_state(Scene::Flight)),
            )
            .add_systems(FixedUpdate, tick.run_if(in_state(Scene::Flight)))
            .add_systems(
                Update,
                (
                    interpolate,
                    (
                        scenery::draw_sky,
                        scenery::draw_wind,
                        scenery::draw_clouds,
                        scenery::draw_sea,
                        scenery::draw_ramp,
                        scenery::draw_splash,
                        rig::draw,
                        rig::draw_flames,
                        rig::draw_spray,
                        hud::slide_panel,
                        hud::turn_needles,
                        hud::write_figures,
                        hud::draw_wind_arrows,
                        hud::show_hints,
                        results::draw,
                    ),
                )
                    .chain()
                    .run_if(in_state(Scene::Flight)),
            )
            .add_plugins(pause::plugin);
    }
}

/// What the picture needs of a [`Flight`] at one moment.
#[derive(Clone, Copy, Debug)]
struct View {
    /// World pixels.
    player: Point,
    /// Degrees clockwise.
    rotation: f64,
    /// Add to world pixels for the stage.
    camera: Point,
    clouds: [Point; 6],
    height: f64,
    speed: f64,
    speed_frame: f64,
    altitude_frame: f64,
}

impl View {
    fn of(flight: &Flight) -> Self {
        Self {
            player: flight.position(),
            rotation: flight.rotation(),
            camera: flight.camera().offset,
            clouds: flight.clouds().map(|c| c.position),
            height: flight.height(),
            speed: flight.speed(),
            speed_frame: flight.gauges().speed_frame.into(),
            altitude_frame: flight.gauges().altitude_frame.into(),
        }
    }

    fn between(before: &Self, now: &Self, part: f64) -> Self {
        let mix = |a: f64, b: f64| a + (b - a) * part;
        let mix_points = |a: Point, b: Point| Point::new(mix(a.x, b.x), mix(a.y, b.y));
        // The short way round: in the water the angle can step from 270 to -90.
        let turn = (now.rotation - before.rotation + 180.0).rem_euclid(360.0) - 180.0;
        let moved = Point::new(
            now.camera.x - before.camera.x,
            now.camera.y - before.camera.y,
        );
        Self {
            player: mix_points(before.player, now.player),
            rotation: before.rotation + turn * part,
            camera: mix_points(before.camera, now.camera),
            clouds: std::array::from_fn(|i| {
                let (a, b) = (before.clouds[i], now.clouds[i]);
                // Clouds move with the camera and one pixel to the left. Anything else is a cloud
                // put back at the other side, which must not sweep across the stage.
                let drift = (b.x - a.x - moved.x + 1.0).abs() + (b.y - a.y - moved.y).abs();
                if drift > 0.01 { b } else { mix_points(a, b) }
            }),
            height: mix(before.height, now.height),
            speed: mix(before.speed, now.speed),
            speed_frame: mix(before.speed_frame, now.speed_frame),
            altitude_frame: mix(before.altitude_frame, now.altitude_frame),
        }
    }

    fn on_stage(&self, world: Point) -> Vec2 {
        let point = world + self.camera;
        Vec2::new(point.x as f32, point.y as f32)
    }
}

/// The flight under way, besides the rules.
#[derive(Resource)]
struct Run {
    before: View,
    now: View,
    /// Between the two, for this frame.
    view: View,
    /// Ticks flown, with the fraction for this frame. Stands still in a pause.
    ticks: u32,
    time: f32,
    jumped: Option<u32>,
    /// Whether to show the hints, as the options had it at the jump (`main:389`).
    hints: bool,
    splashed: Option<u32>,
    finished: Option<(u32, FlightResult)>,
    /// How far the penguin lies above the point the rules move, 1 on the ramp and 0 in the air.
    raised: f64,
    slide: Option<Entity>,
    jet: Option<Entity>,
}

impl Run {
    /// Ticks since something happened, for this frame.
    fn since(&self, tick: u32) -> f32 {
        (self.time - tick as f32).max(0.0)
    }
}

/// Key presses since the last tick, so that a quick tap between two ticks still counts.
#[derive(Resource, Default)]
struct Controls {
    held: Input,
    tapped: Input,
    /// A click or a key, for the results.
    go_on: bool,
}

const LEFT: [KeyCode; 2] = [KeyCode::ArrowLeft, KeyCode::KeyA];
const RIGHT: [KeyCode; 2] = [KeyCode::ArrowRight, KeyCode::KeyD];
/// Keys that do not mean "continue".
const RESERVED: [KeyCode; 12] = [
    KeyCode::Escape,
    KeyCode::KeyP,
    KeyCode::F11,
    KeyCode::AltLeft,
    KeyCode::AltRight,
    KeyCode::ControlLeft,
    KeyCode::ControlRight,
    KeyCode::ShiftLeft,
    KeyCode::ShiftRight,
    KeyCode::SuperLeft,
    KeyCode::SuperRight,
    KeyCode::CapsLock,
];

fn read_controls(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    pointer: Res<Pointer>,
    paused: Res<Paused>,
    mut controls: ResMut<Controls>,
) {
    if paused.0 {
        *controls = Controls::default();
        return;
    }
    controls.held = Input {
        pitch_up: keys.any_pressed(LEFT),
        pitch_down: keys.any_pressed(RIGHT),
        rocket: keys.pressed(KeyCode::Space),
    };
    controls.tapped.pitch_up |= keys.any_just_pressed(LEFT);
    controls.tapped.pitch_down |= keys.any_just_pressed(RIGHT);
    controls.tapped.rocket |= keys.just_pressed(KeyCode::Space);
    let clicked = mouse.just_pressed(MouseButton::Left) && pointer.over.is_none();
    controls.go_on |= clicked || keys.get_just_pressed().any(|key| !RESERVED.contains(key));
}

fn begin(mut commands: Commands, mut game: ResMut<Game>, mut controls: ResMut<Controls>) {
    let game = &mut *game;
    let flight = game.campaign.start_flight(&mut game.rng);
    let view = View::of(&flight);
    game.flight = Some(flight);
    *controls = Controls::default();
    commands.insert_resource(Run {
        before: view,
        now: view,
        view,
        ticks: 0,
        time: 0.0,
        jumped: None,
        hints: false,
        splashed: None,
        finished: None,
        raised: 1.0,
        slide: None,
        jet: None,
    });
}

fn end(mut commands: Commands, mut sound: Sound) {
    sound.stop_all();
    commands.remove_resource::<Run>();
}

/// The original's loop starts again at 3.15 s (`main:955`), which is this many ticks.
const SLIDE_LOOP_AFTER: u32 = 94;

fn tick(
    mut game: ResMut<Game>,
    mut run: ResMut<Run>,
    mut controls: ResMut<Controls>,
    paused: Res<Paused>,
    mut sound: Sound,
    mut director: Director,
) {
    let (game, run) = (&mut *game, &mut *run);
    let Some(flight) = &mut game.flight else {
        return;
    };
    run.before = run.now;
    if paused.0 {
        return;
    }
    let Controls {
        held,
        tapped,
        go_on,
    } = std::mem::take(&mut *controls);
    let input = Input {
        pitch_up: held.pitch_up || tapped.pitch_up,
        pitch_down: held.pitch_down || tapped.pitch_down,
        rocket: held.rocket || tapped.rocket,
    };
    controls.held = held;
    let events = flight.tick(input, &mut game.rng);
    run.ticks += 1;
    run.now = View::of(flight);
    run.raised = match flight.phase() {
        Phase::Slide => 1.0,
        _ => (run.raised - 0.1).max(0.0),
    };

    for event in events {
        match event {
            FlightEvent::SlideStarted => {
                run.slide = sound.start(Cue::Slide, flight.slide_volume() as f32 / 100.0);
            }
            FlightEvent::Jumped { volume } => {
                run.jumped = Some(run.ticks);
                run.hints = game.options.show_controls;
                sound.stop(run.slide.take());
                sound.play_at(Cue::Jump, volume as f32 / 100.0);
                sound.music(Cue::Beat);
            }
            FlightEvent::RocketOn { volume } => {
                run.jet = sound.start(Cue::Jet, volume as f32 / 100.0);
            }
            FlightEvent::RocketOff => sound.stop(run.jet.take()),
            FlightEvent::Bounced => sound.play(Cue::Skip),
            FlightEvent::Splashed => {
                run.splashed = Some(run.ticks);
                let volume = (0.4 + flight.speed() / 100.0).min(0.9);
                sound.play_at(Cue::Splash, volume as f32);
            }
            FlightEvent::Finished => {
                run.finished = flight.result().map(|result| (run.ticks, result));
                sound.fade_music(0.6);
            }
            FlightEvent::EndingReached => {
                game.campaign.reach_ending();
                sound.fade_music(2.0);
                // The rocket is never told to stop (see `EndingReached`), so its sound fades.
                sound.fade(run.jet.take(), 6.0);
                director.go_to_ending();
            }
        }
    }

    if flight.phase() == Phase::Slide {
        if run.ticks == SLIDE_LOOP_AFTER {
            sound.stop(run.slide.take());
            run.slide = sound.start(Cue::SlideLoop, 0.4);
        }
        sound.set_volume(run.slide, flight.slide_volume() as f32 / 100.0);
    }

    if let Some((stopped, _)) = run.finished {
        if run.ticks - stopped == results::TOTAL_SHOWN {
            sound.play_at(Cue::Cash, 0.5);
        }
        if go_on
            && run.ticks - stopped >= results::READY
            && !director.is_leaving()
            && let Some(settlement) = game.campaign.collect(flight)
        {
            director.go(settlement.next);
        }
    }
}

fn interpolate(mut run: ResMut<Run>, time: Res<Time<Fixed>>, paused: Res<Paused>) {
    let part = time.overstep_fraction();
    run.view = View::between(&run.before, &run.now, part.into());
    run.time = run.ticks as f32 + if paused.0 { 0.0 } else { part };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view() -> View {
        View {
            player: Point::new(100.0, 200.0),
            rotation: 260.0,
            camera: Point::new(-50.0, 0.0),
            clouds: [Point::new(10.0, 10.0); 6],
            height: 1.0,
            speed: 2.0,
            speed_frame: 3.0,
            altitude_frame: 4.0,
        }
    }

    #[test]
    fn halfway_between_two_ticks() {
        let mut after = view();
        after.player.x = 120.0;
        after.rotation = -80.0; // 20 degrees further
        after.camera.x = -60.0;
        after.clouds[0] = Point::new(-1.0, 10.0); // the camera's 10 px and its own 1
        after.clouds[1] = Point::new(900.0, 100.0); // put back on the other side
        let middle = View::between(&view(), &after, 0.5);
        assert_eq!(middle.player.x, 110.0);
        assert_eq!(middle.rotation, 270.0);
        assert_eq!(middle.clouds[0].x, 4.5);
        assert_eq!(middle.clouds[1].x, 900.0);
        assert_eq!(middle.on_stage(middle.player), Vec2::new(55.0, 200.0));
    }
}
