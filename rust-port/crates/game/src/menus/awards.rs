//! The award screen (`Main timeline.as:1060`): one plaque at a time, each paid by a click.
use super::{
    motion::{TimelineSystems, ease, linear, mix, motion},
    widgets::grouped,
};
use crate::kit::{Art, Cue, Director, Game, Label, Pointer, Scene, Sound, at, hex, write, z};
use bevy::{ecs::hierarchy::ChildSpawnerCommands, prelude::*};
use game_core::{Achievement, AwardScreen, Plaque};

/// The plaque's frame at which it waits for the click.
const WAITING: u32 = 15;
/// The cash panel's height while it is off the stage.
const HIDDEN_Y: f32 = -50.0;

#[derive(Resource)]
struct Awards {
    screen: AwardScreen,
    /// The way to the shop has begun.
    left: bool,
    /// Ticks the present plaque has been waiting, for the icon that lights up.
    waited: u32,
    /// Height of the cash panel a tick ago.
    panel_before: f32,
    /// Ticks since the panel came out, for its slide (`achcash`).
    panel_age: u32,
}

#[derive(Component)]
struct PlaqueParent(Achievement);

/// The icon before and after it lights up.
#[derive(Component)]
struct Icon {
    achievement: Achievement,
    earned: bool,
}

#[derive(Component)]
struct CashPanel;

#[derive(Component)]
struct Cash;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Scene::Achievements), enter)
        .add_systems(FixedUpdate, tick.run_if(in_state(Scene::Achievements)))
        .add_systems(
            Update,
            (collect, draw)
                .chain()
                .after(TimelineSystems)
                .run_if(in_state(Scene::Achievements)),
        );
}

fn name(achievement: Achievement) -> &'static str {
    match achievement {
        Achievement::Distance => "distance",
        Achievement::Altitude => "altitude",
        Achievement::Speed => "speed",
        Achievement::Duration => "duration",
    }
}

fn enter(mut commands: Commands, art: Res<Art>, mut game: ResMut<Game>, mut sound: Sound) {
    let here = DespawnOnExit(Scene::Achievements);
    let screen = game.campaign.awards();
    let reward = format!("{} $", grouped(screen.reward()));
    sound.stop_music();
    commands.spawn((art.placed("awards/background", z::BACKDROP), here.clone()));
    commands
        .spawn((Transform::default(), Visibility::default(), here.clone()))
        .with_children(|parent| spawn_confetti(parent, &mut game));
    for achievement in Achievement::ALL {
        let picture = art.get(&format!("awards/plaque-{}", name(achievement)));
        let place = picture.place.unwrap_or_default();
        commands
            .spawn((
                PlaqueParent(achievement),
                picture.sprite(),
                Transform::from_translation(at(place.x, place.y, z::WORLD + 50.0)),
                Visibility::Hidden,
                here.clone(),
            ))
            .with_children(|plaque| {
                plaque.spawn(super::widgets::in_slot(picture, "reward", &reward, 1.0));
                let icon = picture.numbers("icon");
                let center =
                    Vec2::new(icon[0] + icon[2] / 2.0, icon[1] + icon[3] / 2.0) - picture.anchor;
                for earned in [false, true] {
                    let state = if earned { "earned" } else { "pending" };
                    let image =
                        art.get(&format!("achievement-icons/{}-{state}", name(achievement)));
                    let (mut sprite, anchor) = image.sprite();
                    sprite.custom_size = Some(Vec2::new(icon[2], icon[3]));
                    plaque.spawn((
                        Icon {
                            achievement,
                            earned,
                        },
                        sprite,
                        anchor,
                        Transform::from_translation(at(center.x, center.y, 1.0)),
                    ));
                }
            });
    }
    let panel = art.get("awards/cash-panel");
    commands
        .spawn((
            CashPanel,
            panel.sprite(),
            Transform::from_translation(at(320.0, HIDDEN_Y, z::UI)),
            here,
        ))
        .with_children(|parent| {
            parent.spawn((Cash, super::widgets::in_slot(panel, "cash", "", 1.0)));
        });
    commands.insert_resource(Awards {
        screen,
        left: false,
        waited: 0,
        panel_before: HIDDEN_Y,
        panel_age: 0,
    });
}

/// Paper over the crowd, falling for as long as the screen lasts.
fn spawn_confetti(parent: &mut ChildSpawnerCommands, game: &mut Game) {
    const COLORS: [&str; 6] = [
        "#e60000", "#00cfe8", "#ffaa00", "#1f8a2c", "#8e44ad", "#ffffff",
    ];
    let mut random = || game.rng.next_f64() as f32;
    for i in 0..70 {
        let (x, start) = (random() * 660.0 - 10.0, random() * 520.0);
        let (fall, sway, spin) = (
            1.6 + random() * 2.2,
            8.0 + random() * 16.0,
            random() * 6.0 - 3.0,
        );
        let size = Vec2::new(5.0 + random() * 4.0, 3.0 + random() * 3.0);
        let behind = i % 3 != 0;
        let depth = z::WORLD + if behind { 1.0 } else { 80.0 };
        parent.spawn((
            Sprite::from_color(hex(COLORS[i % COLORS.len()]), size),
            Transform::from_translation(at(x, -20.0, depth)),
            motion(move |t, pose| {
                // Thrown up once the screen has cleared.
                let t = t - 20.0;
                let y = fall * t - start;
                pose.hide_unless(y > 0.0);
                pose.y = -10.0 + y.rem_euclid(500.0);
                pose.x += sway * (t * 0.07 + start).sin();
                pose.turn = spin * t * 3.0;
                pose.scale.y = (t * 0.2 + start).cos();
            }),
        ));
    }
}

fn tick(
    mut awards: ResMut<Awards>,
    mut game: ResMut<Game>,
    mut director: Director,
    mut sound: Sound,
) {
    let had_plaque = awards.screen.plaque().is_some();
    awards.panel_before = awards.screen.panel_y() as f32;
    awards.screen.tick();
    awards.panel_age = if awards.screen.panel_y() as f32 > HIDDEN_Y {
        awards.panel_age + 1
    } else {
        0
    };
    match awards.screen.plaque() {
        Some(_) if !had_plaque => {
            awards.waited = 0;
            sound.play(Cue::Achievement);
        }
        Some(Plaque { frame: WAITING, .. }) => awards.waited += 1,
        _ => {}
    }
    if awards.screen.is_done() && !awards.left {
        awards.left = true;
        director.go(game.campaign.finish_awards());
    }
}

fn collect(
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    pointer: Res<Pointer>,
    mut awards: ResMut<Awards>,
    mut game: ResMut<Game>,
    mut sound: Sound,
) {
    // Only the options drawer takes the pointer here.
    let click = mouse.just_pressed(MouseButton::Left) && pointer.over.is_none();
    if (click || keys.any_just_pressed([KeyCode::Enter, KeyCode::Space]))
        && game.campaign.claim_award(&mut awards.screen).is_some()
    {
        sound.play(Cue::Cash);
    }
}

type Icons<'w, 's> = Query<
    'w,
    's,
    (
        &'static Icon,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    (Without<PlaqueParent>, Without<CashPanel>),
>;

fn draw(
    awards: Res<Awards>,
    fixed: Res<Time<Fixed>>,
    mut plaques: Query<(&PlaqueParent, &mut Transform, &mut Visibility), Without<CashPanel>>,
    mut icons: Icons,
    mut panel: Single<&mut Transform, With<CashPanel>>,
    mut cash: Single<&mut Label, With<Cash>>,
) {
    let part = fixed.overstep_fraction();
    let plaque = awards.screen.plaque();
    for (PlaqueParent(achievement), mut transform, mut visibility) in &mut plaques {
        let shown = plaque.filter(|p| p.achievement == *achievement);
        visibility.set_if_neq(if shown.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        let Some(plaque) = shown else { continue };
        let (offset, scale) = pose(plaque.frame, part);
        transform.translation.x = 320.0 + offset;
        transform.scale = Vec3::new(scale, scale, 1.0);
        // The icon turns gold with a flip after 9 ticks.
        let lit = linear(awards.waited as f32, 6.0, 12.0);
        for (icon, mut transform, mut visibility) in &mut icons {
            if icon.achievement == *achievement {
                visibility.set_if_neq(if icon.earned == (lit >= 0.5) {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
                transform.scale.x = (lit * std::f32::consts::PI).cos().abs().max(0.02);
            }
        }
    }
    let y = awards.screen.panel_y() as f32;
    let y = if awards.panel_age < 10 {
        let age = awards.panel_age as f32 - 1.0 + part;
        mix(HIDDEN_Y, y, ease(age, 0.0, 9.0, EaseFunction::BackOut))
    } else {
        mix(awards.panel_before, y, part)
    };
    panel.translation.y = -y;
    write(
        &mut cash,
        format!("{} $", grouped(awards.screen.shown_cash())),
    );
}

/// How far the plaque is from its place, and its size, in a frame of its clip.
fn pose(frame: u32, part: f32) -> (f32, f32) {
    if frame <= WAITING {
        // Drawn one tick late, so that it comes to rest exactly where it waits.
        let t = linear(frame as f32 - 1.0 + part, 0.0, WAITING as f32 - 1.0);
        let left = 1.0 - EaseFunction::BackOut.sample_clamped(t);
        (560.0 * left, 1.0)
    } else {
        let t = linear(frame as f32 + part, 16.0, 30.0);
        (-600.0 * t * t, 1.0 + 0.08 * (1.0 - t))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plaque_rests_while_it_waits() {
        for part in [0.0, 0.5, 0.99] {
            assert_eq!(pose(WAITING, part), (0.0, 1.0));
        }
        assert!(pose(1, 0.0).0 > 500.0);
        assert!(pose(30, 0.0).0 < -530.0);
    }
}
