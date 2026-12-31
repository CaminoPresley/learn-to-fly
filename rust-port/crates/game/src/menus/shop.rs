//! The chalkboard shop (`!Shop/!Board/Board.as`).
use super::{
    motion::{Sheet, Timeline, TimelineSystems, Until, ease, jitter, linear, motion},
    widgets::grouped,
};
use crate::kit::{
    Align, Art, Clicked, Cue, Director, Face, Game, HitArea, Label, Pointer, Scene, Sound, at, hex,
    write, z,
};
use bevy::{ecs::hierarchy::ChildSpawnerCommands, prelude::*};
use game_core::{CashCounter, Item, Refusal};

const CELL: f32 = 25.0;
const CARD: f32 = 90.0;
/// How long the price shakes when it is too high.
const SHAKE: f32 = 12.0;

#[derive(Resource)]
struct Shop {
    counter: CashCounter,
    /// The upgrade under the pointer.
    choice: Option<(Item, u8)>,
    /// When the last purchase was refused.
    refused: f32,
}

/// Everything written or drawn on the board, in stage coordinates.
#[derive(Component)]
struct Board;

/// The part of the board that sells an item.
#[derive(Component)]
struct Row(Item);

#[derive(Component, Clone, Copy, PartialEq)]
enum BarKind {
    Affordable,
    Hover,
    Owned,
}

#[derive(Component)]
struct Bar(Item, BarKind);

#[derive(Component)]
struct Icon(Item, u8);

#[derive(Component)]
struct Frame(Item, u8, FrameKind);

#[derive(Clone, Copy, PartialEq)]
enum FrameKind {
    Hover,
    Owned,
}

/// Covered up until there is a rocket to fuel (`rpblock`).
#[derive(Component)]
struct FuelRow;

#[derive(Component, Clone, Copy)]
enum Line {
    Funds,
    Cost,
    Hint,
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Scene::Shop), enter)
        .add_systems(
            FixedUpdate,
            (|mut shop: ResMut<Shop>| shop.counter.tick()).run_if(in_state(Scene::Shop)),
        )
        .add_systems(
            Update,
            (choose, buy, (show_bars, show_cards, show_lines))
                .chain()
                .after(TimelineSystems)
                .run_if(in_state(Scene::Shop)),
        );
}

/// Name in the index, and whether the item is sold by the card.
fn key(item: Item) -> (&'static str, bool) {
    match item {
        Item::RampHeight => ("ramp_height", false),
        Item::RampAcceleration => ("ramp_acceleration", false),
        Item::AirResistance => ("air_resistance", false),
        Item::FuelCapacity => ("fuel_capacity", false),
        Item::Glider => ("glider", true),
        Item::Rocket => ("rocket", true),
    }
}

/// Stage area of an item on the board.
fn area(art: &Art, item: Item) -> Rect {
    let board = art.get("shop/board");
    let (name, card) = key(item);
    let list = if card { "cards" } else { "bars" };
    let numbers = board.numbers(&format!("{list}.{name}"));
    let corner = board.origin() + Vec2::new(numbers[0], numbers[1]);
    Rect::from_corners(corner, corner + Vec2::new(numbers[2], numbers[3]))
}

fn enter(mut commands: Commands, art: Res<Art>, game: Res<Game>, mut sound: Sound) {
    let here = DespawnOnExit(Scene::Shop);
    let state = game.campaign.state();
    commands.insert_resource(Shop {
        counter: CashCounter::new(state.cash),
        choice: None,
        refused: -100.0,
    });
    commands.spawn((art.placed("shop/background", z::BACKDROP), here.clone()));
    commands
        .spawn((
            Board,
            Transform::from_translation(at(0.0, 0.0, z::WORLD)),
            motion(|t, pose| pose.y = -490.0 * (1.0 - ease(t, 10.0, 36.0, EaseFunction::CubicOut))),
            here,
        ))
        .with_children(|board| {
            board.spawn(art.placed("shop/board", 0.0));
            board.spawn((art.placed("shop/fuel-row", 1.0), FuelRow));
            for item in Item::ALL {
                if key(item).1 {
                    spawn_cards(board, &art, item);
                } else {
                    spawn_bars(board, &art, item);
                }
            }
            for (slot, line) in [
                ("funds", Line::Funds),
                ("cost", Line::Cost),
                ("hint", Line::Hint),
            ] {
                board.spawn((art.slot("shop/board", slot, "", 5.0), line));
            }
            let day = (state.day + 1).to_string();
            board.spawn(art.slot("shop/board", "day", &day, 5.0));
            let ready = art.get("shop/ready-up").place.unwrap_or_default();
            let keys = [KeyCode::Enter];
            board
                .spawn(art.button_with_keys("shop/ready", ready.x, ready.y, 6.0, &keys))
                .observe(|_: On<Clicked>, game: Res<Game>, mut director: Director| {
                    director.go(game.campaign.leave_shop());
                });
        });
    sound.music(Cue::Shop);
}

fn spawn_bars(board: &mut ChildSpawnerCommands, art: &Art, item: Item) {
    let area = area(art, item);
    let corner = at(area.min.x, area.min.y, 0.0);
    board.spawn((
        Row(item),
        HitArea {
            rect: Rect::from_corners(Vec2::ZERO, area.size()),
        },
        Transform::from_translation(corner),
    ));
    for (kind, name, z) in [
        (BarKind::Affordable, "shop/bar-affordable", 2.0),
        (BarKind::Hover, "shop/bar-hover", 2.1),
        (BarKind::Owned, "shop/bar-owned", 2.2),
    ] {
        board.spawn((
            Bar(item, kind),
            art.sprite(name, area.min.x, area.min.y, z),
            Visibility::Hidden,
        ));
    }
}

fn spawn_cards(board: &mut ChildSpawnerCommands, art: &Art, item: Item) {
    let area = area(art, item);
    board.spawn((
        Row(item),
        HitArea {
            rect: Rect::from_corners(Vec2::ZERO, area.size()),
        },
        Transform::from_translation(at(area.min.x, area.min.y, 0.0)),
    ));
    for level in 2..=item.max_level() {
        let x = area.min.x + CARD * f32::from(level - 2);
        let (name, _) = key(item);
        let icon = format!("shop-icons/{name}-level-{level}");
        // The icon sits in the middle 62 x 62 of the card's drawing.
        board.spawn((
            Icon(item, level),
            art.sprite(&icon, x + 45.0, area.min.y + 37.0, 2.0),
            Visibility::Hidden,
        ));
        for (kind, picture, z) in [
            (FrameKind::Owned, "shop/card-owned", 2.1),
            (FrameKind::Hover, "shop/card-hover", 2.2),
        ] {
            board.spawn((
                Frame(item, level, kind),
                art.sprite(picture, x, area.min.y, z),
                Visibility::Hidden,
            ));
        }
    }
}

/// Finds the upgrade under the pointer (`Board.as:135`).
fn choose(
    pointer: Res<Pointer>,
    rows: Query<(&Row, &GlobalTransform)>,
    game: Res<Game>,
    director: Director,
    mut shop: ResMut<Shop>,
) {
    if director.is_leaving() {
        return;
    }
    shop.choice = pointer
        .position
        .zip(pointer.over)
        .and_then(|(point, over)| {
            let (Row(item), place) = rows.get(over).ok()?;
            let level = item.level_at(f64::from(point.x - place.translation().x));
            match game.campaign.quote(*item, level) {
                Ok(_) | Err(Refusal::TooExpensive { .. }) => Some((*item, level)),
                Err(Refusal::NotAnUpgrade | Refusal::UnknownLevel | Refusal::NeedsRocket) => None,
            }
        });
}

/// Unlike a button, the board sells when the mouse goes down (`Board.as:84`).
fn buy(
    mut commands: Commands,
    mouse: Res<ButtonInput<MouseButton>>,
    art: Res<Art>,
    timeline: Res<Timeline>,
    board: Single<Entity, With<Board>>,
    director: Director,
    mut game: ResMut<Game>,
    mut shop: ResMut<Shop>,
    mut sound: Sound,
) {
    if !mouse.just_pressed(MouseButton::Left) || director.is_leaving() {
        return;
    }
    let Some((item, level)) = shop.choice else {
        return;
    };
    let now = timeline.now();
    let Ok(price) = game.campaign.buy(item, level) else {
        shop.refused = now;
        return;
    };
    shop.counter.spend_to(game.campaign.state().cash);
    shop.choice = None;
    sound.play(Cue::Cash);

    let area = area(&art, item);
    let slot = f32::from(level - 2);
    let (x, size) = if key(item).1 {
        (area.min.x + CARD * slot + 45.0, 0.75)
    } else {
        (area.min.x + CELL * (slot + 0.5), 0.45)
    };
    let funds = art.get("shop/board");
    let paid = funds.origin() + funds.slot("funds").at;
    commands.entity(*board).with_children(|board| {
        board.spawn((
            art.sprite("effects/dust", x, area.center().y, 7.0),
            Sheet(art.get("effects/dust").clone()),
            motion(move |t, pose| {
                pose.frame = ((t - now) / 2.0) as u32;
                pose.scale = Vec2::splat(size);
                pose.alpha = 0.8;
            }),
            Until(now + 24.0),
        ));
        board.spawn((
            Label::new(format!("-${}", grouped(price)), 13.0)
                .face(Face::Hand)
                .align(Align::Right)
                .color(hex("#ffe28a")),
            // Above the funds, short of the line beside the Ready button.
            Transform::from_translation(at(paid.x + 116.0, paid.y - 14.0, 7.0)),
            motion(move |t, pose| {
                let age = linear(t, now, now + 30.0);
                pose.y -= 6.0 * age;
                pose.alpha = 1.0 - age * age;
            }),
            Until(now + 30.0),
        ));
    });
}

fn show_bars(
    art: Res<Art>,
    game: Res<Game>,
    shop: Res<Shop>,
    mut bars: Query<(&Bar, &mut Sprite, &mut Visibility), Without<FuelRow>>,
    mut fuel_row: Single<&mut Visibility, With<FuelRow>>,
) {
    let state = game.campaign.state();
    let has_rocket = state.loadout.rocket > 1;
    fuel_row.set_if_neq(shown(has_rocket));
    for (Bar(item, kind), mut sprite, mut visibility) in &mut bars {
        let level = match kind {
            BarKind::Affordable if *item == Item::FuelCapacity && !has_rocket => 1,
            BarKind::Affordable => item.affordable_level(state.cash),
            BarKind::Hover => match shop.choice {
                Some((chosen, level)) if chosen == *item => level,
                _ => 1,
            },
            BarKind::Owned => state.loadout.level(*item),
        };
        visibility.set_if_neq(shown(level > 1));
        let width = CELL * f32::from(level - 1);
        if level > 1 && sprite.custom_size.is_none_or(|size| size.x != width) {
            let name = match kind {
                BarKind::Affordable => "shop/bar-affordable",
                BarKind::Hover => "shop/bar-hover",
                BarKind::Owned => "shop/bar-owned",
            };
            let bar = art.get(name);
            *sprite = bar.cropped(Rect::new(0.0, 0.0, width, bar.size.y)).0;
        }
    }
}

fn shown(on: bool) -> Visibility {
    if on {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

fn show_cards(
    game: Res<Game>,
    shop: Res<Shop>,
    mut icons: Query<(&Icon, &mut Sprite, &mut Visibility)>,
    mut frames: Query<(&Frame, &mut Visibility), Without<Icon>>,
) {
    let state = game.campaign.state();
    for (Icon(item, level), mut sprite, mut visibility) in &mut icons {
        let strength = if *level <= state.loadout.level(*item) {
            1.0
        } else if shop.choice == Some((*item, *level)) {
            0.75
        } else if *level <= item.affordable_level(state.cash) {
            0.3
        } else {
            0.0
        };
        visibility.set_if_neq(shown(strength > 0.0));
        if sprite.color.alpha() != strength {
            sprite.color.set_alpha(strength);
        }
    }
    for (Frame(item, level, kind), mut visibility) in &mut frames {
        visibility.set_if_neq(shown(match kind {
            FrameKind::Owned => *level <= state.loadout.level(*item),
            FrameKind::Hover => shop.choice == Some((*item, *level)),
        }));
    }
}

/// The hint's place in the index's list, which is the original's `hint` clip from frame 1.
fn hint(choice: Option<(Item, u8)>) -> usize {
    match choice {
        Some((Item::RampHeight, _)) => 0,
        Some((Item::RampAcceleration, _)) => 1,
        Some((Item::AirResistance, _)) => 2,
        Some((Item::Glider, level)) => usize::from(level) + 1,
        Some((Item::Rocket, level)) => usize::from(level) + 4,
        Some((Item::FuelCapacity, _)) => 9,
        None => 10,
    }
}

fn show_lines(
    art: Res<Art>,
    game: Res<Game>,
    shop: Res<Shop>,
    timeline: Res<Timeline>,
    mut lines: Query<(&Line, &mut Label, &mut Transform)>,
) {
    let board = art.get("shop/board");
    let price = shop
        .choice
        .and_then(|(item, level)| item.price(level))
        .unwrap_or(0);
    let too_much = price > game.campaign.state().cash;
    for (line, mut label, mut transform) in &mut lines {
        match line {
            Line::Funds => write(&mut label, format!("${}", grouped(shop.counter.shown()))),
            Line::Hint => write(&mut label, &board.lines("hints")[hint(shop.choice)]),
            Line::Cost => {
                write(&mut label, format!("${}", grouped(price)));
                let color = hex(if too_much { "#ff9d8f" } else { "#ffffff" });
                if label.color != color {
                    label.color = color;
                }
                let left = 1.0 - linear(timeline.now(), shop.refused, shop.refused + SHAKE);
                let place = board.origin() + board.slot("cost").at;
                let x = place.x + 6.0 * left * jitter(timeline.now() * 1.5, 0.0).x;
                transform.translation = at(x, place.y, transform.translation.z);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_follow_the_original_frames() {
        // `Board.as:148`: gliders show frame 3 + n and rockets 6 + n, for card n from 1.
        assert_eq!(hint(Some((Item::Glider, 2))), 4 - 1);
        assert_eq!(hint(Some((Item::Glider, 4))), 6 - 1);
        assert_eq!(hint(Some((Item::Rocket, 2))), 7 - 1);
        assert_eq!(hint(Some((Item::Rocket, 4))), 9 - 1);
        assert_eq!(hint(Some((Item::FuelCapacity, 5))), 10 - 1);
        assert_eq!(hint(None), 11 - 1);
    }
}
