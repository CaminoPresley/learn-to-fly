// Windows release builds must not open a console window next to the game.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod dev;
mod embedded;
mod flight;
mod kit;
mod menus;
mod notice;

use bevy::{
    app::ScheduleRunnerPlugin, audio::AudioPlugin, prelude::*, window::WindowResolution,
    winit::WinitPlugin,
};
use dev::Dev;
use kit::{Art, Claim, Scene, Storage, TICKS_PER_SECOND};
use std::time::Duration;

/// Held until the process ends, so that a second copy knows.
#[derive(Resource)]
struct Running {
    _lock: std::fs::File,
}

fn main() {
    let dev = Dev::from_env();
    // Demo runs leave the player's folder alone.
    let claim = match dev.demo_save() {
        Some(_) => Claim::Unavailable,
        None => Storage::for_user().map_or(Claim::Unavailable, |storage| storage.claim()),
    };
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
        .add_systems(Update, finish_loading.run_if(in_state(Scene::Boot)));
    if let Claim::Ours(lock) = claim {
        app.insert_resource(Running { _lock: lock });
    }
    // After a stall, carry on where the game was instead of catching up.
    app.world_mut()
        .resource_mut::<Time<Virtual>>()
        .set_max_delta(Duration::from_millis(100));
    app.run();
}

fn finish_loading(art: Res<Art>, dev: Res<Dev>, mut next: ResMut<NextState<Scene>>) {
    if art.is_loaded() {
        next.set(dev.scene.unwrap_or(Scene::Intro));
    }
}
