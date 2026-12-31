//! The penguin with harness, glider, rocket, fuel meter and flame, and the snow behind it.
use super::{
    Run, layer,
    scenery::{has_extras, shown},
};
use crate::kit::{Art, Game, Scene, TICKS_PER_SECOND, at};
use bevy::prelude::*;
use game_core::Phase;
use std::f64::consts::PI;

#[derive(Component)]
pub struct Penguin;
#[derive(Component)]
pub struct Fuel;
/// One jet, with the scale it flickers to on this tick.
#[derive(Component)]
pub struct Flame {
    big: bool,
}
#[derive(Component)]
pub struct Spray;

/// Centre of the rocket on the upright penguin.
const ROCKET: Vec2 = Vec2::new(-24.0, -2.0);
/// Half the penguin's thickness. The rules slide its centre along the snow, so on the ramp it is
/// drawn this much higher, on its belly.
const BELLY: f64 = 19.0;

pub fn spawn(mut commands: Commands, art: Res<Art>, game: Res<Game>) {
    let Some(flight) = &game.flight else { return };
    let here = DespawnOnExit(Scene::Flight);
    let loadout = flight.setup().loadout;
    let part = |name: &str, centre: Vec2, z: f32| art.sprite(name, centre.x, centre.y, z);

    let penguin = commands
        .spawn((
            Penguin,
            Transform::default(),
            Visibility::default(),
            here.clone(),
        ))
        .id();
    commands.entity(penguin).with_children(|rig| {
        rig.spawn(part("player/penguin", Vec2::ZERO, 3.0));
        if loadout.glider > 1 {
            let harness = art.get("player/harness").size / 2.0 + Vec2::new(-21.0, -15.0);
            rig.spawn(part("player/harness", harness, 4.0));
            let name = format!("gliders/glider-level-{}", loadout.glider);
            let glider = art.get(&name).size / 2.0 + Vec2::new(-34.0, -52.0);
            rig.spawn(part(&name, glider, 5.0));
        }
        if loadout.rocket > 1 {
            let name = format!("rockets/rocket-level-{}", loadout.rocket);
            let size = art.get(&name).size;
            rig.spawn(part(&name, ROCKET, 6.0));
            let meter = Vec2::new(ROCKET.x - size.x / 2.0 - 2.5, ROCKET.y);
            rig.spawn((Fuel, part("hud/fuel-meter", meter, 7.0)));
            let big = loadout.rocket == 4;
            let nozzles: &[f32] = if loadout.rocket == 3 {
                &[-3.4, 3.4]
            } else {
                &[0.0]
            };
            for x in nozzles {
                let nozzle = Vec2::new(ROCKET.x + x, size.y / 2.0 - 4.0);
                let jet = if big {
                    "effects/jet-big"
                } else {
                    "effects/jet-small"
                };
                rig.spawn((Flame { big }, part(jet, nozzle, 5.5), Visibility::Hidden));
            }
        }
    });
    commands.spawn((
        Spray,
        art.sprite("effects/slide-spray", 0.0, 0.0, layer::SPRAY),
        Visibility::Hidden,
        here,
    ));
}

pub fn draw(
    game: Res<Game>,
    art: Res<Art>,
    run: Res<Run>,
    mut penguin: Single<&mut Transform, With<Penguin>>,
    fuel: Option<Single<&mut Sprite, With<Fuel>>>,
) {
    let Some(flight) = &game.flight else { return };
    let mut place = run.view.on_stage(run.view.player);
    // Up from the snow, at a right angle to the way it points.
    let up = (run.view.rotation - 90.0) * PI / 180.0;
    let raised = run.raised * BELLY;
    place += Vec2::new((up.sin() * raised) as f32, (-up.cos() * raised) as f32);
    if let Some((stopped, _)) = run.finished {
        // Bobs on the waves; the original lay still.
        let time = run.since(stopped);
        place.y += (time * 0.09).sin() * 2.0 * (time / 40.0).min(1.0);
    }
    penguin.translation = at(place.x, place.y, layer::PLAYER);
    penguin.rotation = Quat::from_rotation_z(-run.view.rotation.to_radians() as f32);
    if let Some(mut fuel) = fuel {
        let frame = art.get("hud/fuel-meter").frame(flight.fuel_frame() - 1);
        if fuel.rect != Some(frame) {
            fuel.rect = Some(frame);
        }
    }
}

pub fn draw_flames(
    mut game: ResMut<Game>,
    art: Res<Art>,
    run: Res<Run>,
    mut flames: Query<(&Flame, &mut Sprite, &mut Transform, &mut Visibility)>,
    mut last: Local<u32>,
) {
    let burning = game.flight.as_ref().is_some_and(|f| f.rocket_on());
    let new_tick = *last != run.ticks;
    *last = run.ticks;
    let rng = &mut game.bypass_change_detection().rng;
    for (flame, mut sprite, mut transform, mut visibility) in &mut flames {
        visibility.set_if_neq(shown(burning));
        if !burning || !new_tick {
            continue;
        }
        let jet = art.get(if flame.big {
            "effects/jet-big"
        } else {
            "effects/jet-small"
        });
        let frame = (run.ticks as f32 / TICKS_PER_SECOND as f32 * jet.fps) as u32 % jet.frames;
        sprite.rect = Some(jet.frame(frame));
        let mut flicker = |least: f32, spread: f32| least + spread * rng.next_f64() as f32;
        transform.scale = Vec3::new(flicker(0.9, 0.2), flicker(0.9, 0.3), 1.0);
    }
}

pub fn draw_spray(
    game: Res<Game>,
    art: Res<Art>,
    run: Res<Run>,
    spray: Single<(&mut Sprite, &mut Transform, &mut Visibility), With<Spray>>,
) {
    let (mut sprite, mut transform, mut visibility) = spray.into_inner();
    let sliding = game
        .flight
        .as_ref()
        .is_some_and(|f| f.phase() == Phase::Slide);
    visibility.set_if_neq(shown(sliding && has_extras(&game)));
    if !sliding {
        return;
    }
    let place = run.view.on_stage(run.view.player);
    let slope = run.view.rotation - 90.0;
    transform.translation = at(place.x, place.y, layer::SPRAY);
    transform.rotation = Quat::from_rotation_z(-slope.to_radians() as f32);
    // Hardly any at a crawl, a thick plume at speed.
    let strength = ((run.view.speed as f32 - 4.0) / 30.0).clamp(0.0, 1.0);
    transform.scale = Vec3::splat(0.5 + strength);
    sprite.color.set_alpha(strength.sqrt());
    let picture = art.get("effects/slide-spray");
    let frame = (run.time / TICKS_PER_SECOND as f32 * picture.fps) as u32;
    sprite.rect = Some(picture.frame(frame % picture.frames));
}
