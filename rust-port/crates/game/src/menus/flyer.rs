//! The penguin with his gear, for the cutscenes.
use super::motion::{Sheet, motion};
use crate::kit::{Art, at};
use bevy::{ecs::hierarchy::ChildSpawnerCommands, prelude::*};
use game_core::Loadout;

/// How much larger the close-up in `outro/hero` is than the penguin in play.
pub const CLOSE_UP: f32 = 236.0 / 56.0;

/// Spawns penguin, rocket, flame, straps and glider around the parent's origin, upright. Turn the
/// parent by the flight angle + 90 degrees. Positions are the index's `player_rig`.
pub fn dress(parent: &mut ChildSpawnerCommands, art: &Art, loadout: &Loadout, close_up: bool) {
    if loadout.rocket > 1 {
        let rocket = art.get(&format!("rockets/rocket-level-{}", loadout.rocket));
        let nozzle = rocket.size.y / 2.0 - 4.0;
        let (flame, offsets): (_, &[f32]) = match loadout.rocket {
            4 => ("effects/jet-big", &[0.0]),
            3 => ("effects/jet-small", &[-3.4, 3.4]),
            _ => ("effects/jet-small", &[0.0]),
        };
        for (i, offset) in offsets.iter().enumerate() {
            parent.spawn((
                art.sprite(flame, -24.0 + offset, nozzle, 0.1),
                Sheet(art.get(flame).clone()),
                motion(move |t, pose| {
                    pose.frame = (t / 2.0) as u32 % 4;
                    let flicker = (t * 2.3 + i as f32 * 2.0).sin() / 2.0 + 0.5;
                    pose.scale = Vec2::new(0.9 + 0.2 * flicker, 0.9 + 0.3 * flicker);
                }),
            ));
        }
        parent.spawn((
            rocket.sprite(),
            Transform::from_translation(at(-24.0, -2.0, 0.2)),
        ));
    }
    if close_up {
        parent.spawn((
            art.get("outro/hero").sprite(),
            Transform::from_translation(at(0.0, 0.0, 0.3))
                .with_rotation(Quat::from_rotation_z(90f32.to_radians()))
                .with_scale(Vec3::splat(1.0 / CLOSE_UP)),
        ));
    } else {
        parent.spawn(art.sprite("player/penguin", 0.0, 0.0, 0.3));
    }
    if loadout.glider > 1 {
        let glider = art.get(&format!("gliders/glider-level-{}", loadout.glider));
        parent.spawn(art.sprite("player/harness", 1.0, 7.0, 0.4));
        parent.spawn((
            glider.sprite(),
            Transform::from_translation(at(-34.0 + glider.size.x / 2.0, 0.0, 0.5)),
        ));
    }
}
