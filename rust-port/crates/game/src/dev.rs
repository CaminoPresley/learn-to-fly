//! Developer switches, read from the environment:
//!
//! - `LTF_SCENE=shop` starts at a screen: `intro`, `title`, `erase`, `shop`, `stage`, `day`,
//!   `flight`, `awards` or `ending`.
//! - `LTF_SAVE='{"loadout":{"glider":4}}'` changes fields of the demo save, and
//!   `LTF_OPTIONS='{"show_controls":false}'` its options.
//! - `LTF_KEYS='20:+Right 60:-Right 90:Space 120:@320,424 125:click@320,424'` feeds input at ticks
//!   after the scene starts: `+` holds, `-` lets go, a bare name taps, `@` moves the pointer.
//!   See `key_named` for the keys.
//! - `LTF_SHOT=out.png` saves a picture after `LTF_SHOT_FRAMES` frames of 1/60 s (default 60) and
//!   quits. `LTF_SHOT_FRAMES=30,60,90` saves `out-30.png` and so on. This runs without a window or
//!   sound, at a fixed time step, as fast as it can. `LTF_SIZE=1920x1080` sets the picture size.
//! - `LTF_SHOT_WINDOW=1` with `LTF_SHOT` takes the picture from the ordinary window instead, with
//!   sound on. The install tests use it to see the game start as it does for a player.
//! - `LTF_SILENT=1` opens a normal window, but without sound and in the background.
//! - `LTF_DATA=folder` keeps the save and the options there.
//!
//! With any of these but the last the game plays a demo save, and the player's own is neither read
//! nor written. With `LTF_DATA` it plays what is in that folder.
use crate::kit::{
    Game, KitSystems, Scene, ScriptedPointer, StageCamera, Storage, TICKS_PER_SECOND,
};
use bevy::{
    camera::{ImageRenderTarget, RenderTarget},
    input::InputSystems,
    prelude::*,
    render::{
        render_resource::TextureFormat,
        view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
    },
    time::TimeUpdateStrategy,
};
use game_core::{Achievement, Input, Options, SaveGame, Stage};
use std::{path::PathBuf, time::Duration};

/// What the environment asks for.
#[derive(Resource, Clone, Debug, Default)]
pub struct Dev {
    pub scene: Option<Scene>,
    /// No window: draw into a picture of this size.
    pub headless: Option<UVec2>,
    pub silent: bool,
    shots: Vec<(u32, PathBuf)>,
    script: Vec<Step>,
    demo: Option<(SaveGame, Options)>,
    folder: Option<PathBuf>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Step {
    tick: u32,
    action: Action,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Action {
    Hold(KeyCode),
    Release(KeyCode),
    Tap(KeyCode),
    Point(Vec2),
    Click(Vec2),
}

/// Any of these keeps the game away from the player's save.
const DEMO: [&str; 7] = [
    "LTF_SCENE",
    "LTF_SAVE",
    "LTF_OPTIONS",
    "LTF_KEYS",
    "LTF_SHOT",
    "LTF_SHOT_WINDOW",
    "LTF_SILENT",
];

fn is_demo(is_set: impl Fn(&str) -> bool) -> bool {
    !is_set("LTF_DATA") && DEMO.iter().any(|name| is_set(name))
}

fn var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

impl Dev {
    pub fn from_env() -> Self {
        let scene = var("LTF_SCENE").map(|name| {
            scene_named(&name).unwrap_or_else(|| panic!("LTF_SCENE={name} is not a screen"))
        });
        let shot = var("LTF_SHOT").map(PathBuf::from);
        let frames: Vec<u32> = var("LTF_SHOT_FRAMES")
            .unwrap_or("60".into())
            .split(',')
            .map(|n| n.trim().parse().expect("LTF_SHOT_FRAMES holds numbers"))
            .collect();
        let shots = shot.iter().flat_map(|path| {
            frames.iter().map(|frame| {
                let path = if frames.len() == 1 {
                    path.clone()
                } else {
                    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
                    path.with_file_name(format!("{stem}-{frame}.png"))
                };
                (*frame, path)
            })
        });
        let shots: Vec<_> = shots.collect();
        let size = var("LTF_SIZE").map_or(UVec2::new(1280, 960), |size| {
            let (w, h) = size.split_once('x').expect("LTF_SIZE is like 1280x960");
            UVec2::new(w.parse().expect("a width"), h.parse().expect("a height"))
        });
        let headless = (!shots.is_empty() && var("LTF_SHOT_WINDOW").is_none()).then_some(size);
        let folder = var("LTF_DATA").map(PathBuf::from);
        let demo = is_demo(|name| var(name).is_some());
        Self {
            scene,
            headless,
            silent: headless.is_some() || var("LTF_SILENT").is_some(),
            shots,
            script: var("LTF_KEYS")
                .map(|s| parse_script(&s))
                .unwrap_or_default(),
            folder,
            demo: demo.then(|| {
                let options = var("LTF_OPTIONS").unwrap_or("{}".into());
                (
                    demo_save(var("LTF_SAVE").as_deref()),
                    serde_json::from_str(&options).expect("LTF_OPTIONS holds options"),
                )
            }),
        }
    }

    /// Where the save is, or `None` for a demo run.
    pub fn storage(&self) -> Option<Storage> {
        match (&self.demo, &self.folder) {
            (Some(_), _) => None,
            (None, Some(folder)) => Some(Storage::at(folder)),
            (None, None) => Storage::for_user(),
        }
    }

    /// Save and options to play with instead of the player's own.
    pub fn demo_save(&self) -> Option<(SaveGame, Options)> {
        self.demo.clone()
    }
}

fn scene_named(name: &str) -> Option<Scene> {
    Some(match name {
        "intro" => Scene::Intro,
        "title" => Scene::MainMenu,
        "erase" => Scene::EraseData,
        "shop" => Scene::Shop,
        "stage" => Scene::StageSelect,
        "day" => Scene::DayIntro,
        "flight" => Scene::Flight,
        "awards" => Scene::Achievements,
        "ending" => Scene::Ending,
        _ => return None,
    })
}

/// A game in full swing, with fields replaced from JSON.
fn demo_save(changes: Option<&str>) -> SaveGame {
    let mut save = SaveGame {
        day: 11,
        cash: 640,
        stage: Stage::Ft10,
        boards_read: [true; 3],
        ..SaveGame::default()
    };
    for (stage, achievement) in [
        (Stage::Ft5, Achievement::Distance),
        (Stage::Ft5, Achievement::Altitude),
        (Stage::Ft5, Achievement::Speed),
    ] {
        save.achievements.earn(stage, achievement);
    }
    let upgrades = &mut save.loadout;
    upgrades.ramp_height = 5;
    upgrades.ramp_acceleration = 4;
    upgrades.air_resistance = 3;
    upgrades.glider = 2;
    upgrades.fuel_capacity = 3;
    upgrades.rocket = 2;
    let Some(changes) = changes else { return save };
    let mut value = serde_json::to_value(&save).expect("a save is valid JSON");
    let changes = serde_json::from_str(changes).expect("LTF_SAVE holds JSON");
    merge(&mut value, changes);
    serde_json::from_value(value).expect("LTF_SAVE holds fields of a save")
}

fn merge(into: &mut serde_json::Value, from: serde_json::Value) {
    match (into, from) {
        (serde_json::Value::Object(into), serde_json::Value::Object(from)) => {
            for (key, value) in from {
                merge(into.entry(key).or_insert(serde_json::Value::Null), value);
            }
        }
        (into, from) => *into = from,
    }
}

fn key_named(name: &str) -> KeyCode {
    match name {
        "Left" => KeyCode::ArrowLeft,
        "Right" => KeyCode::ArrowRight,
        "Up" => KeyCode::ArrowUp,
        "Down" => KeyCode::ArrowDown,
        "Space" => KeyCode::Space,
        "Enter" => KeyCode::Enter,
        "Escape" => KeyCode::Escape,
        "Tab" => KeyCode::Tab,
        "a" => KeyCode::KeyA,
        "d" => KeyCode::KeyD,
        "p" => KeyCode::KeyP,
        "Alt" => KeyCode::AltLeft,
        _ => panic!("LTF_KEYS does not know the key {name}"),
    }
}

fn parse_script(script: &str) -> Vec<Step> {
    let point = |text: &str| {
        let (x, y) = text.split_once(',').expect("a point like 320,240");
        Vec2::new(x.parse().expect("an X"), y.parse().expect("a Y"))
    };
    let mut steps: Vec<Step> = script
        .split_whitespace()
        .map(|step| {
            let (tick, action) = step.split_once(':').expect("a step like 20:Space");
            let action = if let Some(at) = action.strip_prefix("click@") {
                Action::Click(point(at))
            } else if let Some(at) = action.strip_prefix('@') {
                Action::Point(point(at))
            } else if let Some(key) = action.strip_prefix('+') {
                Action::Hold(key_named(key))
            } else if let Some(key) = action.strip_prefix('-') {
                Action::Release(key_named(key))
            } else {
                Action::Tap(key_named(action))
            };
            Step {
                tick: tick.parse().expect("a tick number"),
                action,
            }
        })
        .collect();
    steps.sort_by_key(|s| s.tick);
    steps
}

/// Frames drawn since the first scene after loading.
#[derive(Resource, Default)]
struct Frame(u32);

pub struct DevPlugin;

impl Plugin for DevPlugin {
    fn build(&self, app: &mut App) {
        let dev = app.world().resource::<Dev>().clone();
        app.init_resource::<Frame>()
            .add_systems(First, count_frames.run_if(not(in_state(Scene::Boot))))
            .add_systems(Startup, spawn_camera);
        if !dev.script.is_empty() {
            app.add_systems(
                PreUpdate,
                play_script
                    .after(InputSystems)
                    .before(KitSystems::Pointer)
                    .run_if(not(in_state(Scene::Boot))),
            );
        }
        if dev.headless.is_some() {
            let step = Duration::from_secs_f64(1.0 / 60.0);
            app.insert_resource(TimeUpdateStrategy::ManualDuration(step));
        }
        if !dev.shots.is_empty() {
            app.add_systems(Last, shoot);
        }
        if let Some(scene) = dev.scene {
            app.add_systems(OnExit(Scene::Boot), move |mut game: ResMut<Game>| {
                prepare(&mut game, scene);
            });
        }
    }
}

/// Plays through what has to happen before a screen makes sense.
fn prepare(game: &mut Game, scene: Scene) {
    let game = &mut *game;
    if !matches!(scene, Scene::Achievements | Scene::Ending) {
        return;
    }
    let mut flight = game.campaign.start_flight(&mut game.rng);
    if scene == Scene::Ending {
        game.campaign.reach_ending();
    } else {
        for tick in 0..20_000 {
            let input = Input {
                pitch_up: flight.heading() > 0.0,
                rocket: tick > 60,
                ..default()
            };
            flight.tick(input, &mut game.rng);
            if game.campaign.collect(&mut flight).is_some() {
                break;
            }
        }
    }
    game.flight = Some(flight);
}

fn spawn_camera(mut commands: Commands, dev: Res<Dev>, mut images: ResMut<Assets<Image>>) {
    let mut camera = commands.spawn(StageCamera::bundle());
    if let Some(size) = dev.headless {
        let target = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
        camera.insert(RenderTarget::Image(ImageRenderTarget {
            handle: images.add(target),
            scale_factor: 1.0,
        }));
    }
}

fn count_frames(mut frame: ResMut<Frame>) {
    frame.0 += 1;
}

fn play_script(
    dev: Res<Dev>,
    frame: Res<Frame>,
    time: Res<Time>,
    mut elapsed: Local<f64>,
    mut done: Local<usize>,
    mut release: Local<Vec<KeyCode>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut pointer: ResMut<ScriptedPointer>,
) {
    if frame.0 > 1 {
        *elapsed += time.delta_secs_f64();
    }
    for key in release.drain(..) {
        keys.release(key);
    }
    mouse.release(MouseButton::Left);
    while let Some(step) = dev.script.get(*done)
        && f64::from(step.tick) <= *elapsed * TICKS_PER_SECOND
    {
        *done += 1;
        match step.action {
            Action::Hold(key) => keys.press(key),
            Action::Release(key) => keys.release(key),
            Action::Tap(key) => {
                keys.press(key);
                release.push(key);
            }
            Action::Point(position) => pointer.0 = Some(position),
            Action::Click(position) => {
                pointer.0 = Some(position);
                mouse.press(MouseButton::Left);
            }
        }
    }
}

fn shoot(
    mut commands: Commands,
    dev: Res<Dev>,
    frame: Res<Frame>,
    camera: Single<&RenderTarget, With<StageCamera>>,
    mut left: Local<Option<usize>>,
) {
    let left = left.get_or_insert(dev.shots.len());
    for (_, path) in dev.shots.iter().filter(|(at, _)| *at == frame.0) {
        *left -= 1;
        let last = *left == 0;
        commands
            .spawn(Screenshot(camera.clone()))
            .observe(save_to_disk(path.clone()))
            .observe(
                move |_: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                    if last {
                        exit.write(AppExit::Success);
                    }
                },
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scripts_are_read_in_order() {
        let steps = parse_script("60:-Right 20:+Right 90:Space 120:click@320,424 5:@1,2 7:a");
        let ticks: Vec<u32> = steps.iter().map(|s| s.tick).collect();
        assert_eq!(ticks, [5, 7, 20, 60, 90, 120]);
        assert_eq!(steps[1].action, Action::Tap(KeyCode::KeyA));
        assert_eq!(steps[2].action, Action::Hold(KeyCode::ArrowRight));
        assert_eq!(steps[5].action, Action::Click(Vec2::new(320.0, 424.0)));
    }

    #[test]
    fn any_switch_keeps_the_game_away_from_the_save() {
        let demo = |set: &[&str]| is_demo(|name| set.contains(&name));
        assert!(!demo(&[]));
        for name in DEMO {
            assert!(demo(&[name]), "{name}");
        }
        assert!(!demo(&["LTF_SHOT", "LTF_DATA"]), "it has its own folder");
    }

    #[test]
    fn demo_save_takes_changes() {
        let save = demo_save(Some(r#"{"cash":7,"loadout":{"glider":4}}"#));
        assert_eq!((save.cash, save.loadout.glider), (7, 4));
        assert_eq!(save.loadout.rocket, 2);
        assert!(save.can_continue());
    }
}
