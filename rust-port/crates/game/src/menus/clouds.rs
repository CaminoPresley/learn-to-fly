//! Clouds that drift to the left and come round again.
use super::motion::{Motion, motion};
use crate::kit::Art;
use bevy::prelude::*;

pub struct Cloud {
    /// 1 to 3.
    pub shape: u32,
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    /// Stage pixels per tick.
    pub speed: f32,
}

impl Cloud {
    /// A cloud that vanishes at `left` and comes back at `right`, both of its centre.
    pub fn drifting(&self, art: &Art, z: f32, (left, right): (f32, f32)) -> impl Bundle + use<> {
        let (x, speed) = (self.x, self.speed);
        (
            art.sprite(&format!("clouds/cloud-{}", self.shape), x, self.y, z),
            self.motion(move |t| left + (x - left - speed * t).rem_euclid(right - left)),
        )
    }

    fn motion(&self, x: impl Fn(f32) -> f32 + Send + Sync + 'static) -> Motion {
        let scale = self.scale;
        motion(move |t, pose| {
            pose.x = x(t);
            pose.scale = Vec2::splat(scale);
        })
    }
}

/// The six clouds of the day intro, whose speeds come from `intro.as:60`; also over the title.
pub fn day_sky(art: &Art, z: f32) -> [impl Bundle + use<>; 6] {
    [
        (1, 60.0, 74.0, 0.62, 1.0),
        (2, 214.0, 40.0, 0.7, 0.8),
        (3, 390.0, 92.0, 0.42, 0.5),
        (1, 520.0, 52.0, 0.55, 1.2),
        (2, 640.0, 112.0, 0.5, 1.0),
        (3, -90.0, 118.0, 0.5, 0.95),
    ]
    .map(|(shape, x, y, scale, speed)| {
        let cloud = Cloud {
            shape,
            x,
            y,
            scale,
            speed,
        };
        cloud.drifting(art, z, (-200.0, 740.0))
    })
}
