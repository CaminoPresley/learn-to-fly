//! Animation as a function of time.
//!
//! ```ignore
//! commands.spawn((
//!     art.sprite("title/logo-fly", 0.0, 0.0, z::WORLD),
//!     motion(|t, pose| pose.x += 640.0 * (1.0 - ease(t, 40.0, 62.0, EaseFunction::BackOut))),
//! ));
//! ```
use crate::kit::{Clock, Label, Picture, Scene, at};
use bevy::prelude::*;

/// How something looks at one moment. X and Y count from its parent, Y down.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub x: f32,
    pub y: f32,
    pub scale: Vec2,
    /// Degrees, clockwise.
    pub turn: f32,
    /// Sprites and labels only; at 0 the children disappear as well.
    pub alpha: f32,
    /// For [`Sheet`]s.
    pub frame: u32,
}

impl Pose {
    pub fn hide_unless(&mut self, shown: bool) {
        if !shown {
            self.alpha = 0.0;
        }
    }

    pub fn zoom(&mut self, factor: f32) {
        self.scale *= factor;
    }

    /// For the parent of a whole picture: zooms with one point of the stage staying put.
    pub fn zoom_on(&mut self, x: f32, y: f32, factor: f32) {
        self.scale = Vec2::splat(factor);
        self.x = x * (1.0 - factor);
        self.y = y * (1.0 - factor);
    }
}

type Run = Box<dyn Fn(f32, &mut Pose) + Send + Sync>;

/// Moves its entity along a function of the scene's time in ticks. The pose it gets is always the
/// one the entity was spawned with.
#[derive(Component)]
#[require(Transform, Visibility)]
pub struct Motion {
    start: Option<Pose>,
    run: Run,
}

pub fn motion(run: impl Fn(f32, &mut Pose) + Send + Sync + 'static) -> Motion {
    Motion {
        start: None,
        run: Box::new(run),
    }
}

/// The picture whose frames [`Pose::frame`] picks from.
#[derive(Component)]
pub struct Sheet(pub Picture);

/// Removes the entity at this time of the scene.
#[derive(Component)]
pub struct Until(pub f32);

/// The scene's time, which the player can hurry along where a screen allows it.
#[derive(Resource, Default, Debug)]
pub struct Timeline {
    now: f32,
    skipped: f32,
}

impl Timeline {
    /// Ticks since the scene began, with fractions.
    pub fn now(&self) -> f32 {
        self.now
    }

    pub fn skip_to(&mut self, tick: f32) {
        let ahead = (tick - self.now).max(0.0);
        self.skipped += ahead;
        self.now += ahead;
    }
}

/// Runs before the screens' own `Update` systems.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct TimelineSystems;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Timeline>()
        .add_systems(Update, run_timeline.in_set(TimelineSystems))
        .add_systems(
            PostUpdate,
            (remove_expired, animate)
                .chain()
                .before(TransformSystems::Propagate),
        );
}

fn remove_expired(mut commands: Commands, timeline: Res<Timeline>, ends: Query<(Entity, &Until)>) {
    for (entity, until) in &ends {
        if timeline.now >= until.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn run_timeline(clock: Res<Clock>, scene: Res<State<Scene>>, mut timeline: ResMut<Timeline>) {
    if scene.is_changed() {
        timeline.skipped = 0.0;
    }
    timeline.now = clock.time() + timeline.skipped;
}

type Moving<'a> = (
    &'a mut Motion,
    &'a mut Transform,
    &'a mut Visibility,
    Option<&'a mut Sprite>,
    Option<&'a mut Label>,
    Option<&'a Sheet>,
);

fn animate(timeline: Res<Timeline>, mut moving: Query<Moving>) {
    for (mut motion, mut transform, mut visibility, sprite, label, sheet) in &mut moving {
        let start = *motion.start.get_or_insert_with(|| Pose {
            x: transform.translation.x,
            y: -transform.translation.y,
            scale: match &label {
                Some(label) => Vec2::splat(label.zoom),
                None => transform.scale.truncate(),
            },
            turn: -transform.rotation.to_euler(EulerRot::XYZ).2.to_degrees(),
            alpha: match (&sprite, &label) {
                (Some(sprite), _) => sprite.color.alpha(),
                (_, Some(label)) => label.color.alpha(),
                _ => 1.0,
            },
            frame: 0,
        });
        let mut pose = start;
        (motion.run)(timeline.now, &mut pose);
        visibility.set_if_neq(if pose.alpha > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if pose.alpha <= 0.0 {
            continue;
        }
        let alpha = pose.alpha.min(1.0);
        transform.translation = at(pose.x, pose.y, transform.translation.z);
        transform.rotation = Quat::from_rotation_z(-pose.turn.to_radians());
        if let Some(mut label) = label {
            if label.zoom != pose.scale.x || label.color.alpha() != alpha {
                label.zoom = pose.scale.x;
                label.color.set_alpha(alpha);
            }
        } else {
            transform.scale = pose.scale.extend(1.0);
        }
        if let Some(mut sprite) = sprite {
            if sprite.color.alpha() != alpha {
                sprite.color.set_alpha(alpha);
            }
            if let Some(Sheet(picture)) = sheet {
                let rect = Some(picture.frame(pose.frame));
                if sprite.rect != rect {
                    sprite.rect = rect;
                }
            }
        }
    }
}

/// 0 before `from`, 1 after `to`, straight in between.
pub fn linear(t: f32, from: f32, to: f32) -> f32 {
    ((t - from) / (to - from)).clamp(0.0, 1.0)
}

/// 0 before `from`, 1 after `to`, eased in between.
pub fn ease(t: f32, from: f32, to: f32, curve: EaseFunction) -> f32 {
    curve.sample_clamped(linear(t, from, to))
}

pub fn smooth(t: f32, from: f32, to: f32) -> f32 {
    ease(t, from, to, EaseFunction::SmoothStep)
}

pub fn mix(a: f32, b: f32, share: f32) -> f32 {
    a + (b - a) * share
}

/// Whether `t` lies in `from..to`.
pub fn during(t: f32, from: f32, to: f32) -> bool {
    (from..to).contains(&t)
}

/// Fades in over `fade` ticks after `from` and out over as many before `to`.
pub fn appear(t: f32, from: f32, to: f32, fade: f32) -> f32 {
    linear(t, from, from + fade).min(1.0 - linear(t, to - fade, to))
}

/// Shake that never repeats itself visibly: -1 to 1 on both axes, for a time and a seed.
pub fn jitter(t: f32, seed: f32) -> Vec2 {
    let wave = |a: f32, b: f32| ((t * a + seed).sin() + (t * b + seed * 1.7).sin()) / 2.0;
    Vec2::new(wave(2.9, 4.7), wave(3.7, 5.3))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curves_hold_their_ends() {
        assert_eq!(linear(5.0, 10.0, 20.0), 0.0);
        assert_eq!(linear(15.0, 10.0, 20.0), 0.5);
        assert_eq!(ease(99.0, 10.0, 20.0, EaseFunction::BackOut), 1.0);
        assert_eq!(appear(12.0, 10.0, 30.0, 4.0), 0.5);
        assert_eq!(appear(29.0, 10.0, 30.0, 4.0), 0.25);
        assert_eq!(appear(40.0, 10.0, 30.0, 4.0), 0.0);
    }

    #[test]
    fn hurrying_never_goes_back() {
        let mut timeline = Timeline {
            now: 50.0,
            skipped: 0.0,
        };
        timeline.skip_to(20.0);
        assert_eq!(timeline.now(), 50.0);
        timeline.skip_to(80.0);
        assert_eq!((timeline.now(), timeline.skipped), (80.0, 30.0));
    }

    #[test]
    fn zoom_keeps_its_focus() {
        let mut pose = Pose {
            x: 0.0,
            y: 0.0,
            scale: Vec2::ONE,
            turn: 0.0,
            alpha: 1.0,
            frame: 0,
        };
        pose.zoom_on(200.0, 178.0, 3.0);
        assert_eq!(pose.x + 200.0 * pose.scale.x, 200.0);
        assert_eq!(pose.y + 178.0 * pose.scale.y, 178.0);
    }
}
