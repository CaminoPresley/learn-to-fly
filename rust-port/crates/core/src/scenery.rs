//! Camera, clouds and splash: state that never feeds back into the flight.
use crate::{math::Vec2, rng::Rng};
use std::f64::consts::PI;

/// Follows the player (`movecam`, `main:234`). A world point is drawn at `point + offset`.
///
/// The original moves the scenery instead of a camera, so its "screen" coordinates are these
/// world coordinates plus the offset.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Camera {
    pub offset: Vec2,
    velocity: Vec2,
}

impl Camera {
    /// `player` and `sea_y` are in world pixels.
    pub(crate) fn tick(&mut self, player: Vec2, sea_y: f64) {
        const RIGHT: f64 = 220.0;
        const BUFFER: f64 = 2.5;
        const SPEED: f64 = 0.7;
        const FRICTION: f64 = 0.6;
        let settle = |v: &mut f64| {
            if *v > -0.1 && *v < 0.1 {
                *v = 0.0;
            }
        };
        let screen = player + self.offset;
        self.velocity.x *= FRICTION;
        self.velocity.y *= FRICTION;
        if screen.x > RIGHT {
            self.velocity.x -= SPEED * (screen.x - RIGHT) / BUFFER;
        } else {
            settle(&mut self.velocity.x);
        }
        if screen.y > 250.0 && sea_y + self.offset.y > 400.0 {
            self.velocity.y -= SPEED * (screen.y - 250.0) / BUFFER;
        } else if screen.y < 150.0 {
            self.velocity.y += SPEED * (150.0 - screen.y) / BUFFER;
        } else {
            settle(&mut self.velocity.y);
        }
        self.offset = self.offset + self.velocity;
    }

    pub fn velocity(&self) -> Vec2 {
        self.velocity
    }
}

/// A cloud, in stage pixels (already on screen coordinates).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cloud {
    pub position: Vec2,
    /// Percent. The original goes up to 110; anything over 100 is opaque.
    pub alpha: f64,
    /// Percent of the drawn size.
    pub scale: f64,
}

#[derive(Clone, Debug)]
pub(crate) struct Clouds {
    pub clouds: [Cloud; 6],
    next: usize,
}

impl Clouds {
    /// `main:920`
    pub fn new(sea_y: f64, rng: &mut Rng) -> Self {
        let clouds = std::array::from_fn(|_| {
            let x = rng.next_f64() * 900.0 - 300.0;
            let mut y = rng.next_f64() * 1000.0 - 600.0;
            let alpha = 40.0 + rng.next_f64() * 70.0;
            if y > sea_y {
                y = sea_y + rng.next_f64() * 600.0 + 50.0;
            }
            Cloud {
                position: Vec2::new(x, y),
                alpha,
                scale: 100.0,
            }
        });
        Self { clouds, next: 0 }
    }

    /// Checks one cloud per tick and, if the player has left it 1000 px behind, puts it back
    /// 700 px from the centre of the stage, ahead of the motion (`getCloud`, `main:212`).
    /// `player` and `sea_y` are on screen.
    pub fn recycle(&mut self, player: Vec2, motion: Vec2, sea_y: f64, rng: &mut Rng) {
        let heading = motion.y.atan2(motion.x) / (PI / 180.0) - 90.0;
        let cloud = &mut self.clouds[self.next];
        let away = Vec2::new(cloud.position.x - player.x, cloud.position.y - player.y);
        if away.x.hypot(away.y) > 1000.0 {
            // The two draws are independent, so the point is not quite on the circle.
            let mut spread = || (heading + rng.next_f64() * 90.0 - 45.0) * (PI / 180.0);
            cloud.position.x = 320.0 + 700.0 * (-spread()).sin();
            cloud.position.y = 240.0 + 700.0 * spread().cos();
            let size = rng.next_f64();
            cloud.alpha = 40.0 + size * 70.0;
            cloud.scale = 90.0 + size * 45.0;
            if cloud.position.y + 100.0 > sea_y {
                // Out of sight, below the surface.
                cloud.position.y = sea_y + rng.next_f64() * 380.0 + 100.0;
            }
        }
        self.next = (self.next + 1) % self.clouds.len();
    }

    pub fn drift(&mut self, camera_velocity: Vec2) {
        for cloud in &mut self.clouds {
            cloud.position = cloud.position + camera_velocity + Vec2::new(-1.0, 0.0);
        }
    }
}

/// The latest splash. It plays its 25 frames once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Splash {
    /// World pixels, on the surface.
    pub position: Vec2,
    /// Percent of the drawn size; a dive is as tall as it was fast.
    pub scale: Vec2,
    /// 1 to 25.
    pub frame: u32,
}

impl Splash {
    pub const FRAMES: u32 = 25;

    pub fn is_over(&self) -> bool {
        self.frame >= Self::FRAMES
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_first_step_by_hand() {
        let mut camera = Camera::default();
        // 0.7 * (270 - 220) / 2.5 = 14 left; 0.7 * (300 - 250) / 2.5 = 14 up.
        camera.tick(Vec2::new(270.0, 300.0), 500.0);
        assert!((camera.offset.x + 14.0).abs() < 1e-9);
        assert!((camera.offset.y + 14.0).abs() < 1e-9);
        // Then 14 * 0.6 = 8.4, plus 0.28 * (256 - 220) = 10.08.
        camera.tick(Vec2::new(270.0, 300.0), 500.0);
        assert!((camera.offset.x + 14.0 + 18.48).abs() < 1e-9);
    }

    #[test]
    fn camera_stops_following_down_near_the_sea() {
        let mut camera = Camera::default();
        camera.tick(Vec2::new(0.0, 300.0), 400.0);
        assert_eq!(camera.offset, Vec2::default());
    }

    #[test]
    fn camera_follows_up_even_near_the_sea() {
        let mut camera = Camera::default();
        // 0.7 * (150 - 100) / 2.5 = 14 down.
        camera.tick(Vec2::new(0.0, 100.0), 300.0);
        assert_eq!(camera.offset.x, 0.0);
        assert!((camera.offset.y - 14.0).abs() < 1e-9);
        // Then 14 * 0.6 = 8.4, plus 0.28 * (150 - 114) = 10.08.
        camera.tick(Vec2::new(0.0, 100.0), 300.0);
        assert!((camera.offset.y - 14.0 - 18.48).abs() < 1e-9);
    }

    #[test]
    fn far_clouds_come_back_ahead_of_the_player() {
        let mut rng = Rng::new(3);
        let mut clouds = Clouds::new(5000.0, &mut rng);
        clouds.clouds[0].position = Vec2::new(-900.0, 240.0);
        clouds.recycle(
            Vec2::new(320.0, 240.0),
            Vec2::new(30.0, 0.0),
            5000.0,
            &mut rng,
        );
        let cloud = clouds.clouds[0];
        // Flying right: within 45 degrees of straight ahead, off the 640 px stage.
        assert!(cloud.position.x >= 320.0 + 700.0 * 0.707);
        assert!((90.0..135.0).contains(&cloud.scale));
    }
}
