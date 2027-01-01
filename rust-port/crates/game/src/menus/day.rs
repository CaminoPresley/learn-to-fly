//! The start of a day: notices, then the penguin walks past the sign (`!Day Intro/`).
use super::{
    clouds,
    motion::{Sheet, Timeline, TimelineSystems, ease, linear},
};
use crate::kit::{Art, Cue, Director, Game, Pointer, Scene, Sound, at, z};
use bevy::prelude::*;
use game_core::{DayStart, Dismiss, InfoBoard, Screen};

/// Frames of `infoboard.as`: a notice takes 34 to come down and 13 to go up.
const LOWER: f32 = 34.0;
const LIFT: f32 = 13.0;
/// `intro.as`: he walks from frame 50 to 87, looks for 10, and the fade starts at 98.
const ARRIVE: f32 = 37.0;
const LEAVE: f32 = ARRIVE + 10.0;
const FADE: f32 = LEAVE + 10.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    /// The fade to this screen comes first.
    Settle,
    Lower(InfoBoard),
    Read(InfoBoard),
    Lift(Option<InfoBoard>),
    Walk,
    /// The fade to the flight has begun; he keeps walking.
    Gone,
}

#[derive(Resource)]
struct Day {
    step: Step,
    /// When the step began.
    since: f32,
    steps_heard: u32,
}

impl Day {
    fn begin(&mut self, step: Step, now: f32) {
        self.step = step;
        self.since = now;
    }
}

#[derive(Component)]
struct Board;

#[derive(Component)]
struct Walker;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Scene::DayIntro), enter)
        .add_systems(
            Update,
            (dismiss, advance, draw)
                .chain()
                .after(TimelineSystems)
                .run_if(in_state(Scene::DayIntro)),
        );
}

fn enter(
    mut commands: Commands,
    art: Res<Art>,
    mut game: ResMut<Game>,
    mut director: Director,
    mut sound: Sound,
) {
    sound.stop_music();
    let options = game.options;
    let step = match game.campaign.begin_day(&options) {
        DayStart::Skip => {
            director.enter(Screen::Flight);
            Step::Settle
        }
        DayStart::Board(board) => Step::Lower(board),
        DayStart::Sign => Step::Settle,
    };
    commands.insert_resource(Day {
        step,
        since: 0.0,
        steps_heard: 0,
    });
    let here = DespawnOnExit(Scene::DayIntro);
    commands.spawn((art.placed("day/background", z::BACKDROP), here.clone()));
    for cloud in clouds::day_sky(&art, z::BACKDROP + 1.0) {
        commands.spawn((cloud, here.clone()));
    }
    let text = format!("Day {}", game.campaign.state().day);
    commands.spawn((art.placed("day/sign", z::WORLD), here.clone()));
    commands.spawn((
        art.slot("day/sign", "day", &text, z::WORLD + 1.0),
        here.clone(),
    ));
    commands.spawn((
        Walker,
        art.sprite("day/penguin-walk", -60.0, 424.0, z::WORLD + 2.0),
        Sheet(art.get("day/penguin-walk").clone()),
        here.clone(),
    ));
    commands.spawn((
        Board,
        art.sprite(picture(InfoBoard::Welcome), 320.0, -450.0, z::UI),
        here,
    ));
}

fn picture(board: InfoBoard) -> &'static str {
    match board {
        InfoBoard::Welcome => "day/board-1-basics",
        InfoBoard::Glider => "day/board-2-glider",
        InfoBoard::Rocket => "day/board-3-rocket",
    }
}

fn dismiss(
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    pointer: Res<Pointer>,
    timeline: Res<Timeline>,
    mut day: ResMut<Day>,
    mut game: ResMut<Game>,
    mut sound: Sound,
) {
    let Step::Read(board) = day.step else { return };
    // Clicks on the options drawer, the only other thing here, are not for the notice.
    let how = if mouse.just_pressed(MouseButton::Left) && pointer.over.is_none() {
        Dismiss::Mouse
    } else if keys.get_just_pressed().any(|key| is_free(*key)) {
        Dismiss::Key
    } else {
        return;
    };
    let next = game.campaign.dismiss_board(board, how);
    sound.play(Cue::Button);
    day.begin(Step::Lift(next), timeline.now());
}

/// Keys that mean something else everywhere.
fn is_free(key: KeyCode) -> bool {
    !matches!(
        key,
        KeyCode::Escape
            | KeyCode::F11
            | KeyCode::AltLeft
            | KeyCode::AltRight
            | KeyCode::SuperLeft
            | KeyCode::SuperRight
            | KeyCode::ControlLeft
            | KeyCode::ControlRight
    )
}

fn advance(
    timeline: Res<Timeline>,
    mut day: ResMut<Day>,
    mut director: Director,
    mut sound: Sound,
) {
    let now = timeline.now();
    let age = now - day.since;
    match day.step {
        // `intro.as:7`
        Step::Settle if age >= 48.0 => day.begin(Step::Walk, now),
        Step::Lower(board) if age >= LOWER => day.begin(Step::Read(board), now),
        Step::Lift(Some(board)) if age >= LIFT => day.begin(Step::Lower(board), now),
        Step::Lift(None) if age >= LIFT => day.begin(Step::Walk, now),
        Step::Walk | Step::Gone => {
            // Little flippers pattering over the snow.
            let steps = (stride(age) / 38.0) as u32;
            if steps > day.steps_heard {
                day.steps_heard = steps;
                sound.play_at(Cue::ButtonOver, 0.35);
            }
            if age >= FADE && day.step == Step::Walk {
                // Once only: asked again as the fade ends, the director would fade a second time.
                day.step = Step::Gone;
                director.go(Screen::Flight);
            }
        }
        _ => {}
    }
}

/// Stage pixels walked since he set off.
fn stride(age: f32) -> f32 {
    let speed = 296.0 / ARRIVE;
    speed * (age.min(ARRIVE) + (age - LEAVE).max(0.0))
}

fn draw(
    art: Res<Art>,
    timeline: Res<Timeline>,
    day: Res<Day>,
    mut board: Single<(&mut Transform, &mut Sprite), (With<Board>, Without<Walker>)>,
    mut walker: Single<(&mut Transform, &mut Sprite, &Sheet), With<Walker>>,
) {
    let age = timeline.now() - day.since;
    let (transform, sprite) = &mut *board;
    let (shown, height) = match day.step {
        Step::Lower(board) => (
            Some(board),
            -450.0 * (1.0 - ease(age, 0.0, LOWER, EaseFunction::BounceOut)),
        ),
        Step::Read(board) => (Some(board), 0.0),
        Step::Lift(_) => (None, -450.0 * ease(age, 0.0, LIFT, EaseFunction::CubicIn)),
        Step::Settle | Step::Walk | Step::Gone => (None, -450.0),
    };
    if let Some(shown) = shown {
        let image = &art.get(picture(shown)).image;
        if sprite.image != *image {
            sprite.image = image.clone();
        }
    }
    transform.translation.y = -height;

    let age = if matches!(day.step, Step::Walk | Step::Gone) {
        age
    } else {
        0.0
    };
    let (transform, sprite, Sheet(sheet)) = &mut *walker;
    let walked = stride(age);
    let looking = (ARRIVE..LEAVE).contains(&age);
    // A small hop when he sees what day it is.
    let hop = (linear(age, ARRIVE + 1.0, LEAVE - 1.0) * std::f32::consts::PI).sin() * 12.0;
    let z = transform.translation.z;
    transform.translation = at(-60.0 + walked, 424.0 - hop, z);
    let frame = if looking {
        0
    } else {
        (walked / 19.0) as u32 % 8
    };
    let rect = Some(sheet.frame(frame));
    if sprite.rect != rect {
        sprite.rect = rect;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn he_pauses_at_the_sign() {
        assert_eq!(stride(0.0), 0.0);
        assert_eq!(stride(ARRIVE), stride(LEAVE));
        assert!(stride(FADE + 40.0) > 640.0, "gone before the scene ends");
    }
}
