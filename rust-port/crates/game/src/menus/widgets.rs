//! Panels and buttons in any size, cut from finished pictures.
use crate::kit::{Align, Art, Button, ButtonState, HitArea, Label, Picture, at, hex};
use bevy::{
    ecs::{hierarchy::ChildSpawnerCommands, system::EntityCommands},
    prelude::*,
    sprite::Anchor,
};

/// A piece of a picture, stretched over an area. Both count from the top left corner.
fn piece(picture: &Picture, from: Rect, to: Rect, z: f32) -> impl Bundle + use<> {
    let (mut sprite, _) = picture.cropped(from);
    sprite.custom_size = Some(to.size());
    (
        sprite,
        Anchor::TOP_LEFT,
        Transform::from_translation(at(to.min.x, to.min.y, z)),
    )
}

/// Cuts a picture along two lines per axis and stretches the middle to fill `area`. The last
/// number of each axis is where the picture ends.
fn stretch(
    parent: &mut ChildSpawnerCommands,
    picture: &Picture,
    columns: [[f32; 2]; 3],
    rows: [[f32; 2]; 3],
    area: Rect,
    z: f32,
) {
    let spans = |cuts: [[f32; 2]; 3], from: f32, to: f32| {
        let (first, last) = (cuts[0][1] - cuts[0][0], cuts[2][1] - cuts[2][0]);
        [
            [from, from + first],
            [from + first, to - last],
            [to - last, to],
        ]
    };
    let across = spans(columns, area.min.x, area.max.x);
    let down = spans(rows, area.min.y, area.max.y);
    for (column, x) in columns.into_iter().zip(across) {
        for (row, y) in rows.into_iter().zip(down) {
            let from = Rect::new(column[0], row[0], column[1], row[1]);
            if !from.is_empty() {
                parent.spawn(piece(picture, from, Rect::new(x[0], y[0], x[1], y[1]), z));
            }
        }
    }
}

/// An empty dark panel with a light rim, like the options'.
pub fn panel(parent: &mut ChildSpawnerCommands, art: &Art, area: Rect, z: f32) {
    let columns = [[0.0, 14.0], [14.0, 200.0], [200.0, 214.0]];
    // The lettering of the picture lies between these rows.
    let rows = [[0.0, 14.0], [62.0, 96.0], [98.0, 112.0]];
    stretch(parent, art.get("options/confirm"), columns, rows, area, z);
}

/// The options drawer with room for `height` instead of its own 214 pixels.
pub fn drawer(parent: &mut ChildSpawnerCommands, art: &Art, height: f32, z: f32) {
    let picture = art.get("options/panel");
    let top = Rect::new(0.0, 0.0, 214.0, 162.0);
    parent.spawn(piece(picture, top, top, z));
    let rest = Rect::new(0.0, 162.0, 214.0, 200.0);
    let below = Rect::new(0.0, 162.0, 214.0, height);
    parent.spawn(piece(picture, rest, below, z));
}

/// Shown only while the button above it is in this state.
#[derive(Component)]
struct ShownWhen(ButtonState);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Paint {
    Grey,
    Blue,
}

/// A button like the title's, with any words on it. Its position is its centre.
pub fn text_button<'a>(
    parent: &'a mut ChildSpawnerCommands,
    art: &Art,
    words: &str,
    (x, y): (f32, f32),
    width: f32,
    z: f32,
    paint: Paint,
) -> EntityCommands<'a> {
    // The words on the pictures begin 19 px from the left or later.
    let (name, size, rim) = match paint {
        Paint::Grey => ("title/button-erase", Vec2::new(132.0, 32.0), "#46545f"),
        Paint::Blue => ("options/button-back", Vec2::new(170.0, 34.0), "#0f4f86"),
    };
    let columns = [[0.0, 12.0], [12.0, 18.0], [size.x - 12.0, size.x]];
    let half = size.y / 2.0;
    let rows = [[0.0, half], [half, half], [half, size.y]];
    let area = Rect::from_center_size(Vec2::ZERO, Vec2::new(width, size.y));
    let mut button = parent.spawn((
        Transform::from_translation(at(x, y, z)),
        HitArea { rect: area },
        Button::default(),
    ));
    button.with_children(|button| {
        let states = [
            ("up", ButtonState::Up),
            ("over", ButtonState::Over),
            ("down", ButtonState::Down),
        ];
        for (suffix, state) in states {
            let shown = ShownWhen(state);
            button
                .spawn((Transform::default(), Visibility::Hidden, shown))
                .with_children(|face| {
                    let picture = art.get(&format!("{name}-{suffix}"));
                    stretch(face, picture, columns, rows, area, 0.0);
                    let sunk = if state == ButtonState::Down { 1.5 } else { 0.0 };
                    outlined(face, words, 13.0, (0.0, 4.0 + sunk), 0.1, rim);
                });
        }
    });
    button
}

/// White words with a rim, centred, like those drawn on the buttons.
pub fn outlined(
    parent: &mut ChildSpawnerCommands,
    words: &str,
    size: f32,
    (x, y): (f32, f32),
    z: f32,
    rim: &str,
) {
    let label = |color: Color| Label::new(words, size).align(Align::Center).color(color);
    let reach = size * 0.085;
    for i in 0..8 {
        let side = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4) * reach;
        let position = Transform::from_translation(at(x + side.x, y + side.y, z));
        parent.spawn((label(hex(rim)), position));
    }
    let position = Transform::from_translation(at(x, y, z + 0.1));
    parent.spawn((label(Color::WHITE), position));
}

/// A sheet that dims the stage and keeps the pointer from what is behind it.
pub fn dimmer(alpha: f32, z: f32) -> impl Bundle {
    let stage = Rect::new(0.0, 0.0, 640.0, 480.0);
    (
        Sprite::from_color(hex("#001a2c").with_alpha(alpha), stage.size()),
        Anchor::TOP_LEFT,
        Transform::from_translation(at(0.0, 0.0, z)),
        HitArea { rect: stage },
    )
}

/// Text in one of a picture's slots, for a child of the entity that carries the picture.
pub fn in_slot(picture: &Picture, slot: &str, text: &str, z: f32) -> impl Bundle + use<> {
    let slot = picture.slot(slot);
    let position = slot.at - picture.anchor;
    (
        Label {
            text: text.into(),
            ..slot.label
        },
        Transform::from_translation(at(position.x, position.y, z)),
    )
}

/// Something that lies over the screen and takes the Escape key.
#[derive(Component)]
pub struct Modal;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, show_faces);
}

fn show_faces(
    buttons: Query<(&ButtonState, &Children), Changed<ButtonState>>,
    mut faces: Query<(&ShownWhen, &mut Visibility)>,
) {
    for (state, children) in &buttons {
        for child in children {
            if let Ok((shown, mut visibility)) = faces.get_mut(*child) {
                *visibility = if shown.0 == *state {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
        }
    }
}

/// 1234567 becomes "1,234,567".
pub fn grouped(number: i64) -> String {
    let digits = number.unsigned_abs().to_string();
    let mut text = String::from(if number < 0 { "-" } else { "" });
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thousands_are_grouped() {
        let texts = [0, 999, 1000, 12_480, 1_234_567, -4500].map(grouped);
        assert_eq!(
            texts,
            ["0", "999", "1,000", "12,480", "1,234,567", "-4,500"]
        );
    }
}
