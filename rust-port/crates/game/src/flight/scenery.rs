//! Sky, wind, clouds, sea, ramp and splash.
use super::{Run, View, layer};
use crate::kit::{Art, Game, STAGE, Scene, at};
use bevy::{prelude::*, sprite::Anchor};
use game_core::{Flight, Quality, Ramp, Splash, Vec2 as Point};

/// The pictures of the sky, each with the `sky` frame that shows it alone.
#[derive(Component)]
pub struct Sky {
    frame: f32,
    /// The frame of the picture above.
    next: f32,
}
#[derive(Component)]
pub struct Stars;
#[derive(Component)]
pub struct Wind;
#[derive(Component)]
pub struct CloudSprite(usize);
#[derive(Component)]
pub struct Sea;
/// Part of the ramp, by the world position of its anchor.
#[derive(Component)]
pub struct RampPart(Point);
#[derive(Component)]
pub struct SplashSprite;

const SKIES: [&str; 6] = [
    "sky/sky-0-ground",
    "sky/sky-1-low",
    "sky/sky-2-high",
    "sky/sky-3-thin-air",
    "sky/sky-4-edge",
    "sky/sky-5-space",
];
const CLOUDS: [&str; 3] = ["clouds/cloud-1", "clouds/cloud-2", "clouds/cloud-3"];
/// The solid ice under the ramp pictures.
const ICE: Color = Color::srgb(0.847, 0.941, 0.949);
/// Rows of the slope picture repeat every so many pixels, down and right.
const SLOPE_STEP: f64 = 500.0;
/// The snow of the lip hangs over; the ice in the picture ends here.
const LIP_ICE: f32 = 415.1;

pub fn spawn(mut commands: Commands, art: Res<Art>, game: Res<Game>) {
    let Some(flight) = &game.flight else { return };
    let here = DespawnOnExit(Scene::Flight);
    let frames = SKIES.map(|name| art.get(name).number("sky_frame"));
    for (i, name) in SKIES.into_iter().enumerate() {
        let sky = Sky {
            frame: frames[i],
            next: frames.get(i + 1).copied().unwrap_or(f32::INFINITY),
        };
        let z = layer::SKY + i as f32;
        commands.spawn((art.sprite(name, 0.0, 0.0, z), sky, here.clone()));
    }
    let stars = art.get("sky/stars").repeated(STAGE.x * 2.0);
    commands.spawn((stars, Stars, Transform::default(), here.clone()));
    let wind = art.get("sky/wind-streaks");
    let sprite = wind.repeated(STAGE.x + wind.size.x);
    commands.spawn((sprite, Wind, Transform::default(), here.clone()));
    for (i, cloud) in flight.clouds().iter().enumerate() {
        let (x, y) = (cloud.position.x as f32, cloud.position.y as f32);
        commands.spawn((
            art.sprite(CLOUDS[i % 3], x, y, layer::CLOUDS + i as f32),
            CloudSprite(i),
            here.clone(),
        ));
    }
    for (name, z) in [
        ("sea/sea-back", layer::SEA_BACK),
        ("sea/sea-front", layer::SEA_FRONT),
    ] {
        let sea = art.get(name);
        let sprite = sea.repeated(STAGE.x + sea.size.x);
        let place = Transform::from_translation(at(0.0, 0.0, z));
        commands.spawn((sprite, Sea, place, here.clone()));
    }
    spawn_ramp(&mut commands, &art, flight.ramp(), &here);
    commands.spawn((
        art.sprite("effects/splash", 0.0, 0.0, layer::SPLASH),
        SplashSprite,
        Visibility::Hidden,
        here,
    ));
}

fn spawn_ramp(commands: &mut Commands, art: &Art, ramp: &Ramp, here: &DespawnOnExit<Scene>) {
    let bottom = ramp.bottom();
    let [flat, slope, dip, _] = ramp.segments();
    let slope_right = dip.x;
    let mut part = |sprite: (Sprite, Anchor), place: Point, z: f32| {
        commands.spawn((
            sprite,
            RampPart(place),
            Transform::from_translation(at(0.0, 0.0, layer::RAMP + z)),
            here.clone(),
        ));
    };
    // The pictures end below the snow; solid ice goes on from there. It starts a little higher so
    // that no gap can show.
    let mut piece = |name: &str, place: Point, width: f32, z: f32, ice_width: f32| {
        let picture = art.get(name);
        let part_shown = Rect::new(0.0, 0.0, width, picture.size.y);
        let top_left = Point::new(
            place.x - f64::from(picture.anchor.x),
            place.y - f64::from(picture.anchor.y),
        );
        part(picture.cropped(part_shown), top_left, z);
        let ice_top = top_left.y + f64::from(picture.size.y) - 2.0;
        let size = Vec2::new(ice_width, (bottom - ice_top) as f32);
        let ice = (Sprite::from_color(ICE, size), Anchor::TOP_LEFT);
        part(ice, Point::new(top_left.x, ice_top), z - 1.0);
    };
    let flat_top = Point::new(flat.x, 200.0);
    let width = art.get("ramps/top").size.x.min((slope.x - flat.x) as f32);
    piece("ramps/top", flat_top, width, 1.0, width);
    let mut along = 0.0;
    while slope.x + along < slope_right {
        let place = Point::new(slope.x + along, ramp.slope_top() + along);
        let width = (slope_right - place.x).min(SLOPE_STEP) as f32;
        piece("ramps/slope", place, width, 1.0, width);
        along += SLOPE_STEP;
    }
    let joint = Point::new(dip.x, ramp.slope_top() + dip.x - slope.x);
    piece(
        "ramps/run-out",
        joint,
        art.get("ramps/run-out").size.x,
        2.0,
        LIP_ICE,
    );
}

/// How much of a layer shows that fades in from one frame to another.
fn fade(frame: f32, from: f32, to: f32) -> f32 {
    ((frame - from) / (to - from)).clamp(0.0, 1.0)
}

/// Sky frame for a height, as in the rules but without steps (`main:969`).
fn sky_frame(height: f64) -> f32 {
    (height * 0.75 - 50.0).max(1.0) as f32
}

pub fn draw_sky(
    run: Res<Run>,
    mut skies: Query<(&Sky, &mut Sprite, &mut Visibility), Without<Stars>>,
    stars: Single<(&mut Sprite, &mut Transform, &mut Visibility), With<Stars>>,
    all: Query<&Sky>,
) {
    let frame = sky_frame(run.view.height);
    for (sky, mut sprite, mut visibility) in &mut skies {
        let below = all
            .iter()
            .map(|s| s.frame)
            .filter(|f| *f < sky.frame)
            .fold(f32::NEG_INFINITY, f32::max);
        let alpha = if below.is_finite() {
            fade(frame, below, sky.frame)
        } else {
            1.0
        };
        sprite.color.set_alpha(alpha);
        visibility.set_if_neq(shown(alpha > 0.0 && frame < sky.next));
    }
    let (mut sprite, mut transform, mut visibility) = stars.into_inner();
    let alpha = fade(frame, 260.0, 400.0);
    sprite.color.set_alpha(alpha);
    visibility.set_if_neq(shown(alpha > 0.0));
    let x = (run.view.camera.x * 0.01).rem_euclid(STAGE.x.into()) as f32;
    transform.translation = at(x - STAGE.x, 0.0, layer::STARS);
}

pub fn shown(on: bool) -> Visibility {
    if on {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// Left edge of a strip that repeats every `period` pixels and moves with the camera.
fn strip_x(view: &View, period: f64) -> f32 {
    (view.camera.x.rem_euclid(period) - period) as f32
}

/// `skybg`: streaks level with the penguin that show with speed (`main:966`).
pub fn draw_wind(run: Res<Run>, wind: Single<(&mut Sprite, &mut Transform), With<Wind>>) {
    let (mut sprite, mut transform) = wind.into_inner();
    let y = run.view.on_stage(run.view.player).y;
    transform.translation = at(strip_x(&run.view, 1000.0), y, layer::WIND);
    let alpha = (run.view.speed / 200.0).clamp(0.0, 1.0) as f32;
    sprite.color.set_alpha(alpha);
}

pub fn draw_clouds(
    game: Res<Game>,
    run: Res<Run>,
    mut clouds: Query<(&CloudSprite, &mut Sprite, &mut Transform)>,
) {
    let Some(flight) = &game.flight else { return };
    for (cloud, mut sprite, mut transform) in &mut clouds {
        let state = flight.clouds()[cloud.0];
        let position = run.view.clouds[cloud.0];
        let z = transform.translation.z;
        transform.translation = at(position.x as f32, position.y as f32, z);
        transform.scale = Vec3::splat(state.scale as f32 / 100.0);
        sprite
            .color
            .set_alpha((state.alpha as f32 / 100.0).min(1.0));
    }
}

pub fn draw_sea(game: Res<Game>, run: Res<Run>, mut sea: Query<&mut Transform, With<Sea>>) {
    let Some(flight) = &game.flight else { return };
    let y = run.view.on_stage(Point::new(0.0, flight.sea_y())).y;
    for mut transform in &mut sea {
        let z = transform.translation.z;
        transform.translation = at(strip_x(&run.view, 500.0), y, z);
    }
}

pub fn draw_ramp(run: Res<Run>, mut parts: Query<(&RampPart, &mut Transform)>) {
    for (part, mut transform) in &mut parts {
        let place = run.view.on_stage(part.0);
        let z = transform.translation.z;
        transform.translation = at(place.x, place.y, z);
    }
}

pub fn draw_splash(
    game: Res<Game>,
    art: Res<Art>,
    run: Res<Run>,
    splash: Single<(&mut Sprite, &mut Transform, &mut Visibility), With<SplashSprite>>,
) {
    let (mut sprite, mut transform, mut visibility) = splash.into_inner();
    let state = game
        .flight
        .as_ref()
        .and_then(Flight::splash)
        .filter(|s| s.frame < Splash::FRAMES);
    visibility.set_if_neq(shown(state.is_some()));
    if let Some(state) = state {
        let place = run.view.on_stage(state.position);
        transform.translation = at(place.x, place.y, layer::SPLASH);
        transform.scale = Vec3::new(
            state.scale.x as f32 / 100.0,
            state.scale.y as f32 / 100.0,
            1.0,
        );
        sprite.rect = Some(art.get("effects/splash").frame(state.frame - 1));
    }
}

/// Decoration that low quality leaves out.
pub fn has_extras(game: &Game) -> bool {
    game.options.quality != Quality::Low
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sky_leaves_the_ground_at_68_feet() {
        assert_eq!(sky_frame(0.0), 1.0);
        assert_eq!(sky_frame(68.0), 1.0);
        assert_eq!(sky_frame(200.0), 100.0);
        assert_eq!(fade(205.0, 150.0, 260.0), 0.5);
    }
}
