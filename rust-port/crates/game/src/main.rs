// Windows release builds must not open a console window next to the game.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod crash;
mod dev;
mod embedded;
mod flight;
mod kit;
mod menus;
mod notice;

use bevy::{
    app::ScheduleRunnerPlugin,
    audio::AudioPlugin,
    prelude::*,
    render::{
        RenderPlugin,
        settings::{MemoryHints, WgpuSettings},
    },
    window::WindowResolution,
    winit::WinitPlugin,
};
use dev::Dev;
use kit::{Align, Art, Claim, Director, Game, Label, STAGE, Scene, TICKS_PER_SECOND, at, hex, z};
use std::time::Duration;

/// Held until the process ends, so that a second copy knows.
#[derive(Resource)]
struct Running {
    _lock: std::fs::File,
}

fn main() {
    if updater::answers_for_its_version(env!("CARGO_PKG_VERSION")) {
        return;
    }
    let dev = Dev::from_env();
    // Demo runs leave the player's folder alone.
    let storage = dev.storage();
    crash::install(storage.as_ref().map(|s| s.folder().into()), dev.silent);
    let claim = storage.map_or(Claim::Unavailable, |storage| storage.claim());
    if matches!(claim, Claim::Taken) {
        notice::already_running(dev.silent);
        return;
    }
    let window = Window {
        title: "Learn to Fly".into(),
        // Matches `StartupWMClass` in the Linux desktop entry.
        name: Some("learn-to-fly".into()),
        resolution: WindowResolution::new(960, 720),
        resize_constraints: WindowResizeConstraints {
            min_width: 320.0,
            min_height: 240.0,
            ..default()
        },
        focused: !dev.silent,
        ..default()
    };
    let headless = dev.headless.is_some();
    let mut plugins = DefaultPlugins.set(WindowPlugin {
        primary_window: (!headless).then_some(window),
        exit_condition: if headless {
            bevy::window::ExitCondition::DontExit
        } else {
            bevy::window::ExitCondition::OnAllClosed
        },
        ..default()
    });
    // Without this, memory on Windows and Linux is claimed in blocks of 128 MB.
    plugins = plugins.set(RenderPlugin {
        render_creation: WgpuSettings {
            memory_hints: MemoryHints::MemoryUsage,
            ..default()
        }
        .into(),
        ..default()
    });
    if headless {
        plugins = plugins
            .disable::<WinitPlugin>()
            .add(ScheduleRunnerPlugin::run_loop(Duration::ZERO));
    }
    if dev.silent {
        plugins = plugins.disable::<AudioPlugin>();
    }

    let mut app = App::new();
    app.add_plugins(plugins)
        .insert_resource(dev)
        .insert_resource(Time::<Fixed>::from_hz(TICKS_PER_SECOND))
        .add_plugins((
            embedded::EmbeddedAssetsPlugin,
            kit::KitPlugin,
            dev::DevPlugin,
            menus::MenusPlugin,
            flight::FlightPlugin,
        ))
        .add_systems(Startup, begin);
    if let Claim::Ours(lock) = claim {
        app.insert_resource(Running { _lock: lock });
    }
    // After a stall, carry on where the game was instead of catching up.
    app.world_mut()
        .resource_mut::<Time<Virtual>>()
        .set_max_delta(Duration::from_millis(100));
    app.run();
}

/// Shows something at once, and calls for the first scene, which starts when its pictures are there.
fn begin(
    mut commands: Commands,
    art: Res<Art>,
    dev: Res<Dev>,
    game: Res<Game>,
    mut director: Director,
) {
    let here = DespawnOnExit(Scene::Boot);
    let middle = STAGE / 2.0;
    commands.spawn((
        Sprite::from_color(hex("#0c2438"), STAGE),
        Transform::from_translation(at(middle.x, middle.y, z::BACKDROP)),
        here.clone(),
    ));
    commands.spawn((
        art.sprite("player/penguin", middle.x, middle.y - 20.0, z::WORLD),
        here.clone(),
    ));
    commands.spawn((
        Label::new("Loading...", 16.0).align(Align::Center),
        Transform::from_translation(at(middle.x, middle.y + 60.0, z::WORLD)),
        here,
    ));
    director.swap(dev.scene.unwrap_or(if game.options.skip_cutscenes {
        Scene::MainMenu
    } else {
        Scene::Intro
    }));
}
