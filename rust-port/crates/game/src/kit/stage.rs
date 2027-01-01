//! The 640x480 stage, scaled to the window with black bars, and the pointer on it.
use super::{Game, KitSystems};
use bevy::{
    camera::{CompositingSpace, ScalingMode, Viewport},
    prelude::*,
    window::{PrimaryWindow, WindowMode},
};
use game_core::Quality;

/// The original ran on a 640x480 Flash stage at 30 frames per second.
pub const STAGE: Vec2 = Vec2::new(640.0, 480.0);
pub const TICKS_PER_SECOND: f64 = 30.0;

/// Depths. Higher is nearer; use the numbers in between freely.
pub mod z {
    pub const BACKDROP: f32 = 0.0;
    pub const WORLD: f32 = 100.0;
    pub const UI: f32 = 400.0;
    /// The options drawer, over every screen.
    pub const OPTIONS: f32 = 700.0;
    /// The snow fade.
    pub const CURTAIN: f32 = 900.0;
}

/// Translation of a stage point: X right, Y down from the top left corner.
pub fn at(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, -y, z)
}

/// The one camera.
#[derive(Component)]
pub struct StageCamera;

/// How the stage sits in the window.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct StageView {
    /// Physical pixels per stage pixel.
    pub scale: f32,
    /// Physical pixels per logical pixel.
    pub dpi: f32,
    /// Top left corner of the stage in physical pixels.
    pub origin: Vec2,
}

impl Default for StageView {
    fn default() -> Self {
        Self {
            scale: 2.0,
            dpi: 1.0,
            origin: Vec2::ZERO,
        }
    }
}

/// The mouse on the stage.
#[derive(Resource, Default, Debug)]
pub struct Pointer {
    /// Stage pixels, or `None` outside the window and on the black bars.
    pub position: Option<Vec2>,
    /// The nearest [`HitArea`](super::HitArea) under the pointer.
    pub over: Option<Entity>,
}

/// Overrides the mouse position in scripted runs.
#[derive(Resource, Default)]
pub struct ScriptedPointer(pub Option<Vec2>);

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<StageView>()
        .init_resource::<Pointer>()
        .init_resource::<ScriptedPointer>()
        .insert_resource(ClearColor(Color::BLACK))
        .add_systems(First, (fit_stage, set_quality))
        .add_systems(
            PreUpdate,
            (move_pointer, toggle_fullscreen).in_set(KitSystems::Pointer),
        );
}

/// The camera to spawn once at startup; it draws the stage into whatever its target is.
impl StageCamera {
    pub fn bundle() -> impl Bundle {
        (
            StageCamera,
            Camera2d,
            // The art was drawn for blending like Flash and every browser do it.
            CompositingSpace::Srgb,
            Projection::Orthographic(OrthographicProjection {
                scaling_mode: ScalingMode::Fixed {
                    width: STAGE.x,
                    height: STAGE.y,
                },
                ..OrthographicProjection::default_2d()
            }),
            Transform::from_translation(at(STAGE.x / 2.0, STAGE.y / 2.0, 0.0)),
        )
    }
}

fn fit(target: UVec2) -> (f32, UVec2, UVec2) {
    let size = target.as_vec2();
    let scale = (size / STAGE).min_element();
    let shown = (STAGE * scale).round().as_uvec2().max(UVec2::ONE);
    let shown = shown.min(target);
    (scale, (target - shown) / 2, shown)
}

fn fit_stage(mut camera: Single<&mut Camera, With<StageCamera>>, mut view: ResMut<StageView>) {
    let (Some(target), Some(dpi)) = (
        camera.physical_target_size(),
        camera.target_scaling_factor(),
    ) else {
        return;
    };
    // A minimised window has no area.
    if target.min_element() == 0 {
        return;
    }
    let (scale, position, size) = fit(target);
    let fresh = StageView {
        scale,
        dpi,
        origin: position.as_vec2(),
    };
    let old_size = camera.viewport.as_ref().map(|v| v.physical_size);
    if *view != fresh || old_size != Some(size) {
        *view = fresh;
        camera.viewport = Some(Viewport {
            physical_position: position,
            physical_size: size,
            ..default()
        });
    }
}

/// Flash's low and medium quality smooth edges less.
fn set_quality(
    game: Res<Game>,
    camera: Single<(Entity, &Msaa), With<StageCamera>>,
    mut commands: Commands,
) {
    let wanted = match game.options.quality {
        // Not every GPU can do 2 samples.
        Quality::Low | Quality::Medium => Msaa::Off,
        Quality::High => Msaa::Sample4,
    };
    let (entity, current) = *camera;
    if *current != wanted {
        commands.entity(entity).insert(wanted);
    }
}

fn move_pointer(
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    scripted: Res<ScriptedPointer>,
    view: Res<StageView>,
    mut pointer: ResMut<Pointer>,
) {
    let real = window
        .and_then(|w| w.physical_cursor_position())
        .map(|p| (p - view.origin) / view.scale);
    let stage = Rect::from_corners(Vec2::ZERO, STAGE);
    pointer.position = scripted.0.or(real).filter(|p| stage.contains(*p));
}

/// F11, or Alt and Enter. Comes before the buttons and keeps the keys from them.
fn toggle_fullscreen(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    window: Option<Single<&mut Window, With<PrimaryWindow>>>,
) {
    let alt = keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    if keys.clear_just_pressed(KeyCode::F11) || (alt && keys.clear_just_pressed(KeyCode::Enter)) {
        let Some(mut window) = window else { return };
        window.mode = match window.mode {
            WindowMode::Windowed => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            _ => WindowMode::Windowed,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn alt_and_enter_only_change_the_window() {
        let mut world = World::new();
        let window = world.spawn((Window::default(), PrimaryWindow)).id();
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::AltLeft);
        keys.press(KeyCode::Enter);
        world.insert_resource(keys);
        world.run_system_once(toggle_fullscreen).unwrap();
        let mode = world.get::<Window>(window).unwrap().mode;
        assert!(matches!(mode, WindowMode::BorderlessFullscreen(_)));
        let keys = world.resource::<ButtonInput<KeyCode>>();
        assert!(!keys.just_pressed(KeyCode::Enter));
    }

    #[test]
    fn the_black_bars_are_not_the_stage() {
        let mut world = World::new();
        world.init_resource::<StageView>();
        world.init_resource::<Pointer>();
        for (point, on_stage) in [
            ((1.0, 479.0), true),
            ((-3.0, 200.0), false),
            ((9.0, 481.0), false),
        ] {
            world.insert_resource(ScriptedPointer(Some(point.into())));
            world.run_system_once(move_pointer).unwrap();
            assert_eq!(world.resource::<Pointer>().position.is_some(), on_stage);
        }
    }

    #[test]
    fn stage_is_centred_and_keeps_its_shape() {
        assert_eq!(
            fit(UVec2::new(1280, 960)),
            (2.0, UVec2::ZERO, UVec2::new(1280, 960))
        );
        // 1080 / 480 = 2.25; 640 * 2.25 = 1440; (1920 - 1440) / 2 = 240.
        assert_eq!(
            fit(UVec2::new(1920, 1080)),
            (2.25, UVec2::new(240, 0), UVec2::new(1440, 1080))
        );
        assert_eq!(fit(UVec2::new(640, 1000)).1, UVec2::new(0, 260));
    }
}
