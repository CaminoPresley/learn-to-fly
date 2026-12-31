//! The instruments that come with each glider, and the hints after the jump.
use super::{Run, scenery::shown};
use crate::kit::{Art, Game, Label, STAGE, Scene, at, write, z};
use bevy::prelude::*;
use game_core::{Hint, HudKind, hint_sequence};

/// The panel; everything on it is a child, placed from the panel's top left corner.
#[derive(Component)]
pub struct Panel {
    /// Stage position of that corner at rest.
    rest: Vec2,
    height: f32,
}

#[derive(Component, Clone, Copy)]
pub enum Needle {
    Speed,
    Altitude,
    /// The altimeter's hands: 100 and 1000 ft per turn.
    LongHand,
    ShortHand,
}

#[derive(Component, Clone, Copy)]
pub enum Figure {
    Speed,
    Altitude,
    Distance,
    Resistance,
}

/// `mph` or `ft`, right behind the number of its figure.
#[derive(Component)]
pub struct Unit {
    figure: Entity,
    start: f32,
    digit_width: f32,
}

#[derive(Component)]
pub struct SpeedBar;
#[derive(Component)]
pub struct WindArrow(f32);
#[derive(Component)]
pub struct HintSprite {
    /// Ticks after the jump.
    start: f32,
    length: f32,
}

/// `HUD Container` comes in over 36 frames and leaves over 24.
const IN: f32 = 36.0;
const OUT: f32 = 24.0;
/// Low enough to leave the penguin in view when it skims the water.
const HINT_Y: f32 = 441.0;

pub fn spawn(mut commands: Commands, art: Res<Art>, game: Res<Game>) {
    let Some(flight) = &game.flight else { return };
    let here = DespawnOnExit(Scene::Flight);
    let loadout = flight.setup().loadout;
    if game.options.show_controls {
        let mut start = 0.0;
        for (hint, length) in hint_sequence(&loadout) {
            let name = match hint {
                Hint::Tilt => "hints/tilt",
                Hint::Glide => "hints/glide",
                Hint::Rocket => "hints/rocket",
            };
            let length = length as f32;
            commands.spawn((
                art.placed(name, z::UI),
                HintSprite { start, length },
                Visibility::Hidden,
                here.clone(),
            ));
            start += length;
        }
    }

    let name = match HudKind::for_glider(loadout.glider) {
        HudKind::None => return,
        HudKind::Basic => "hud/basic-panel",
        HudKind::Altimeter => "hud/altimeter-panel",
        HudKind::Digital => "hud/digital-panel",
    };
    let panel = art.get(name);
    let on_panel = |name: &str, place: Vec2, z: f32| art.sprite(name, place.x, place.y, z);
    let mut root = commands.spawn((
        Panel {
            rest: panel.origin(),
            height: panel.size.y,
        },
        Transform::from_translation(at(0.0, -1000.0, z::UI + 10.0)),
        Visibility::default(),
        here,
    ));
    root.with_children(|root| {
        root.spawn(on_panel(name, panel.anchor, 0.0));
        match name {
            "hud/basic-panel" => {
                for (needle, hub) in [
                    (Needle::Speed, "hubs.speed"),
                    (Needle::Altitude, "hubs.altitude"),
                ] {
                    root.spawn((on_panel("hud/basic-needle", panel.point(hub), 1.0), needle));
                }
            }
            "hud/altimeter-panel" => {
                let (speed, altitude) = (panel.point("hubs.speed"), panel.point("hubs.altitude"));
                for (needle, picture, hub, z) in [
                    (Needle::Speed, "hud/altimeter-needle", speed, 1.0),
                    (Needle::ShortHand, "hud/altimeter-short-hand", altitude, 1.0),
                    (Needle::LongHand, "hud/altimeter-long-hand", altitude, 2.0),
                ] {
                    root.spawn((on_panel(picture, hub, z), needle));
                }
            }
            _ => spawn_digital(root, &art),
        }
    });
}

fn spawn_digital(root: &mut ChildSpawnerCommands, art: &Art) {
    let panel = art.get("hud/digital-panel");
    let bar = art.get("hud/digital-speed-bar");
    let place = bar.origin() - panel.origin();
    root.spawn((
        SpeedBar,
        bar.cropped(Rect::new(0.0, 0.0, 1.0, bar.size.y)),
        Transform::from_translation(at(place.x, place.y, 1.0)),
    ));
    for (figure, name, unit) in [
        (Figure::Speed, "speed", "mph"),
        (Figure::Altitude, "altitude", "ft"),
        (Figure::Distance, "distance", "ft"),
        (Figure::Resistance, "resistance", ""),
    ] {
        let slot = panel.slot(name);
        let place = Transform::from_translation(at(slot.at.x, slot.at.y, 1.0));
        let size = slot.label.size;
        let unit_label = Label {
            text: unit.into(),
            size: size * 0.5,
            ..slot.label.clone()
        };
        let figure = root.spawn((figure, slot.label, place)).id();
        root.spawn((
            Unit {
                figure,
                start: slot.at.x,
                // Every character of Share Tech Mono is 0.54 em wide.
                digit_width: size * 0.54,
            },
            unit_label,
            place,
        ));
    }
    for i in 0..3 {
        root.spawn((
            WindArrow(i as f32 * 20.0),
            art.sprite("hud/wind-arrow", 290.0, 76.0, 1.0),
        ));
    }
}

pub fn slide_panel(run: Res<Run>, panel: Option<Single<(&Panel, &mut Transform)>>) {
    let Some(panel) = panel else { return };
    let (panel, mut transform) = panel.into_inner();
    let hidden = match run.finished {
        Some((stopped, _)) => (run.since(stopped) / OUT).min(1.0).powi(2),
        None => (1.0 - run.time / IN).max(0.0).powi(3),
    };
    let lift = hidden * (panel.rest.y + panel.height + 4.0);
    transform.translation = at(panel.rest.x, panel.rest.y - lift, z::UI + 10.0);
}

/// Dial angle for a needle's frame; 200 is full scale.
fn dial(frame: f64) -> f64 {
    -130.0 + 260.0 * frame / 200.0
}

pub fn turn_needles(run: Res<Run>, mut needles: Query<(&Needle, &mut Transform)>) {
    for (needle, mut transform) in &mut needles {
        let degrees = match needle {
            Needle::Speed => dial(run.view.speed_frame),
            Needle::Altitude => dial(run.view.altitude_frame),
            // 600 frames are 500 ft.
            Needle::LongHand => run.view.altitude_frame * 3.0,
            Needle::ShortHand => run.view.altitude_frame * 0.3,
        };
        transform.rotation = Quat::from_rotation_z(-degrees.to_radians() as f32);
    }
}

pub fn write_figures(
    game: Res<Game>,
    art: Res<Art>,
    run: Res<Run>,
    mut figures: Query<(&Figure, &mut Label), Without<Unit>>,
    mut units: Query<(&Unit, &mut Transform)>,
    bar: Option<Single<&mut Sprite, With<SpeedBar>>>,
) {
    let Some(flight) = &game.flight else { return };
    let gauges = flight.gauges();
    for (figure, mut label) in &mut figures {
        match figure {
            Figure::Speed => write(&mut label, gauges.speed.to_string()),
            Figure::Altitude => write(&mut label, &gauges.altitude),
            // Behind the lip until the jump.
            Figure::Distance => write(&mut label, gauges.distance.max(0).to_string()),
            Figure::Resistance => write(&mut label, &gauges.resistance),
        }
    }
    for (unit, mut transform) in &mut units {
        if let Ok((_, label)) = figures.get(unit.figure) {
            transform.translation.x = unit.start + label.text.len() as f32 * unit.digit_width + 2.0;
        }
    }
    if let Some(mut sprite) = bar {
        let bar = art.get("hud/digital-speed-bar");
        let width = bar.size.x * (run.view.speed_frame as f32 / 225.0).clamp(0.005, 1.0);
        sprite.clone_from(&bar.cropped(Rect::new(0.0, 0.0, width, bar.size.y)).0);
    }
}

/// `Drag Wind`: three arrows a third of their loop apart, stronger with more resistance.
pub fn draw_wind_arrows(
    game: Res<Game>,
    run: Res<Run>,
    mut arrows: Query<(&WindArrow, &mut Sprite, &mut Transform)>,
) {
    let drag = game.flight.as_ref().map_or(0.0, |f| f.drag()) as f32;
    let strength = (drag * 4.0).clamp(0.0, 1.0);
    for (arrow, mut sprite, mut transform) in &mut arrows {
        let done = ((run.time + arrow.0) / 60.0).fract();
        transform.translation.x = 304.0 - done * 34.0;
        let edge = (done.min(1.0 - done) * 4.0).min(1.0);
        sprite.color.set_alpha(strength * edge);
    }
}

pub fn show_hints(
    run: Res<Run>,
    mut hints: Query<(&HintSprite, &mut Sprite, &mut Visibility, &mut Transform)>,
) {
    for (hint, mut sprite, mut visibility, mut transform) in &mut hints {
        let time = run.jumped.map_or(-1.0, |tick| run.time - tick as f32) - hint.start;
        let ends = [
            time / 12.0,
            (hint.length - time) / 12.0,
            1.0 - run.splashed.map_or(0.0, |tick| run.since(tick) / 8.0),
        ];
        let alpha = ends.into_iter().fold(1.0, f32::min).max(0.0);
        visibility.set_if_neq(shown(alpha > 0.0));
        sprite.color.set_alpha(alpha);
        let rise = (1.0 - alpha) * 14.0;
        transform.translation = at(STAGE.x / 2.0, HINT_Y + rise, z::UI);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dials_by_hand() {
        assert_eq!(dial(0.0), -130.0);
        assert_eq!(dial(100.0), 0.0);
        assert_eq!(dial(200.0), 130.0);
        // 100 ft is frame 120 on the altimeter: one full turn of the long hand.
        assert_eq!(120.0 * 3.0, 360.0);
    }
}
