//! The board that drops in when the penguin stops, and its counting figures.
use super::{Run, scenery::shown};
use crate::kit::{Art, Label, Scene, at, write, z};
use bevy::prelude::*;
use game_core::ResultsBoard;

#[derive(Component)]
pub struct Board;

/// Hides "Click or press any key", which is part of the picture, until it is true.
#[derive(Component)]
pub struct Cover;

#[derive(Component, Clone, Copy)]
pub enum Line {
    Distance,
    Altitude,
    Duration,
    Total,
}

/// Ticks after the stop at which the total appears: frame 84 of the clip.
pub const TOTAL_SHOWN: u32 = 83;
/// The board is in view by then and can be answered. In the original a key still held from steering
/// skipped it unseen.
pub const READY: u32 = 15;
/// It has landed when the first counter starts on frame 20.
const DROP: f32 = 18.0;

pub fn spawn(mut commands: Commands, art: Res<Art>) {
    let picture = art.get("results/board");
    commands
        .spawn((
            Board,
            art.placed("results/board", z::UI + 20.0),
            Visibility::Hidden,
            DespawnOnExit(Scene::Flight),
        ))
        .with_children(|board| {
            // A clean strip just above the words, stretched over them.
            let words = Rect::new(66.0, 275.0, 278.0, 292.0);
            let (mut sprite, _) = picture.cropped(Rect::new(66.0, 267.0, 278.0, 275.0));
            sprite.custom_size = Some(words.size());
            let place = words.center() - picture.anchor;
            board.spawn((
                Cover,
                sprite,
                Transform::from_translation(at(place.x, place.y, 0.5)),
            ));
            for (line, name) in [
                (Line::Distance, "distance"),
                (Line::Altitude, "altitude"),
                (Line::Duration, "duration"),
                (Line::Total, "total"),
            ] {
                let slot = picture.slot(name);
                let place = slot.at - picture.anchor;
                board.spawn((
                    line,
                    slot.label,
                    Transform::from_translation(at(place.x, place.y, 1.0)),
                ));
            }
        });
}

/// Falls past its place and settles.
fn drop_in(time: f32) -> f32 {
    let t = (time / DROP).min(1.0) - 1.0;
    1.0 + 2.7 * t.powi(3) + 1.7 * t.powi(2)
}

pub fn draw(
    art: Res<Art>,
    run: Res<Run>,
    board: Single<(&mut Transform, &mut Visibility), With<Board>>,
    mut cover: Single<&mut Visibility, (With<Cover>, Without<Board>)>,
    mut lines: Query<(&Line, &mut Label)>,
) {
    let (mut transform, mut visibility) = board.into_inner();
    visibility.set_if_neq(shown(run.finished.is_some()));
    let Some((stopped, result)) = run.finished else {
        return;
    };
    let picture = art.get("results/board");
    let rest = picture.place.unwrap_or_default();
    let above = -picture.size.y / 2.0 - 10.0;
    let time = run.since(stopped);
    let y = above + (rest.y - above) * drop_in(time);
    transform.translation = at(rest.x, y, z::UI + 20.0);

    cover.set_if_neq(if run.ticks - stopped < READY {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    let board = ResultsBoard::at(&result, run.ticks - stopped);
    for (line, mut label) in &mut lines {
        let text = match line {
            Line::Distance => &board.distance,
            Line::Altitude => &board.altitude,
            Line::Duration => &board.multiplier,
            Line::Total => &board.total,
        };
        write(&mut label, text);
        // The total lands with a thump.
        let zoom = match line {
            Line::Total => {
                let since = (time - TOTAL_SHOWN as f32) / 10.0;
                1.0 + 0.5 * (1.0 - since).clamp(0.0, 1.0) * f32::from(since >= 0.0)
            }
            _ => 1.0,
        };
        if label.zoom != zoom {
            label.zoom = zoom;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_starts_above_and_ends_in_place() {
        assert!(drop_in(0.0).abs() < 1e-6);
        assert!(drop_in(12.0) > 1.0);
        assert_eq!(drop_in(DROP), 1.0);
        assert_eq!(drop_in(100.0), 1.0);
    }
}
