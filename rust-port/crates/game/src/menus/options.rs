//! The options drawer. A tab at the bottom left of every screen but the cartoon; it slides up
//! while pointed at (`Main timeline.as:1187`), and Escape keeps it open.
use super::{
    motion::smooth,
    widgets::{Paint, drawer, panel, text_button},
};
use crate::kit::{
    Align, Art, Button, ButtonState, Clicked, Director, Disk, Game, HitArea, Label, Modal, Pointer,
    Scene, Sound, Updates, at, hex, write, z,
};
use bevy::{
    ecs::hierarchy::ChildSpawnerCommands,
    prelude::*,
    window::{PrimaryWindow, WindowMode},
};
use game_core::Quality;

const LEFT: f32 = 8.0;
/// The picture is 214 high; four more rows and the button need this.
const HEIGHT: f32 = 338.0;
const TAB: f32 = 25.0;
/// Ticks from closed to open.
const TRAVEL: u32 = 14;

#[derive(Component, Default)]
struct Drawer {
    /// 0 closed to `TRAVEL` open, now and a tick ago.
    count: u32,
    before: u32,
    /// Opened with Escape.
    pinned: bool,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Row {
    Quality,
    SkipCutscenes,
    ShowHints,
    Mute,
    Fullscreen,
    AutoUpdate,
    Update,
    Erase,
}

impl Row {
    const ALL: [Self; 8] = [
        Self::Quality,
        Self::SkipCutscenes,
        Self::ShowHints,
        Self::Mute,
        Self::Fullscreen,
        Self::AutoUpdate,
        Self::Update,
        Self::Erase,
    ];

    fn top(self) -> f32 {
        38.0 + 30.0 * self as u32 as f32
    }
}

/// The checkbox or the quality of a row.
#[derive(Component)]
struct Value(Row);

/// Tells how the update goes.
#[derive(Component)]
struct UpdateLine;

/// The light behind a row under the pointer.
#[derive(Component)]
struct Highlight;

/// What the player is asked to confirm.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Question {
    #[default]
    None,
    Leave,
    Erase,
    Quit,
}

#[derive(Component)]
struct QuestionTitle;

#[derive(Component)]
struct QuestionDetail;

/// Leads back to the title, or out of the program.
#[derive(Component, Clone, Copy, Debug)]
enum Exit {
    Menu,
    /// Beside the way to the title.
    Program,
    /// With the whole row to itself, on the title.
    ProgramOnly,
}

impl Exit {
    /// On the way into the ending there is no way out: it comes only once.
    fn is_shown(self, scene: Scene, ending: bool) -> bool {
        let at_title = scene == Scene::MainMenu;
        match self {
            Self::Menu | Self::Program => !at_title && !ending,
            Self::ProgramOnly => at_title,
        }
    }
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn)
        .add_systems(FixedUpdate, slide)
        .add_systems(
            Update,
            (
                (
                    press_escape,
                    place,
                    show_values,
                    show_update,
                    highlight,
                    show_question,
                )
                    .chain(),
                show_for_scene.run_if(state_changed::<Scene>),
                show_exits,
            ),
        );
}

fn spawn(mut commands: Commands, art: Res<Art>) {
    commands
        .spawn((
            Drawer::default(),
            Question::default(),
            HitArea {
                rect: Rect::new(0.0, TAB, 214.0, HEIGHT),
            },
            Transform::from_translation(at(LEFT, 480.0, z::OPTIONS)),
            Visibility::Hidden,
        ))
        .with_children(|parent| {
            drawer(parent, &art, HEIGHT, 0.0);
            parent.spawn(HitArea {
                rect: Rect::new(0.0, 0.0, 86.0, TAB + 1.0),
            });
            for row in Row::ALL {
                spawn_row(parent, &art, row);
            }
            let y = HEIGHT - 32.0;
            for (exit, words, x, width, question) in [
                (Exit::Menu, "MAIN MENU", 69.0, 116.0, Question::Leave),
                (Exit::Program, "EXIT", 167.0, 72.0, Question::Quit),
                (Exit::ProgramOnly, "EXIT GAME", 107.0, 170.0, Question::Quit),
            ] {
                text_button(parent, &art, words, (x, y), width, 2.0, Paint::Blue)
                    .insert(exit)
                    .observe(ask(question));
            }
            spawn_question(parent, &art);
        });
}

fn ask(question: Question) -> impl Fn(On<Clicked>, Single<&mut Question>) {
    move |_, mut asked| **asked = question
}

fn spawn_row(parent: &mut ChildSpawnerCommands, art: &Art, row: Row) {
    let top = row.top();
    let mut button = parent.spawn((
        row,
        Transform::from_translation(at(8.0, top, 1.0)),
        HitArea {
            rect: Rect::new(0.0, 0.0, 198.0, 28.0),
        },
        Button::default(),
    ));
    button.observe(change).with_children(|button| {
        button.spawn((
            Highlight,
            art.sprite("options/row-highlight", 0.0, 0.0, 0.1),
            Visibility::Hidden,
        ));
        let picture = match row {
            Row::Quality => "options/quality-high",
            _ => "options/check-off",
        };
        if !matches!(row, Row::Update | Row::Erase) {
            button.spawn((Value(row), art.sprite(picture, 192.0, 14.0, 0.3)));
        }
        // The other rows are lettered on the picture.
        let words = match row {
            Row::Fullscreen => "Fullscreen",
            Row::AutoUpdate => "Automatic updates",
            Row::Update => "",
            Row::Erase => "Erase saved game",
            _ => return,
        };
        let color = if row == Row::Erase {
            "#ff9d8f"
        } else {
            "#ffffff"
        };
        let size = if row == Row::Update { 11.0 } else { 13.0 };
        let mut label = button.spawn((
            Label::new(words, size).color(hex(color)),
            Transform::from_translation(at(8.0, 17.5, 0.2)),
        ));
        if row == Row::Update {
            label.insert(UpdateLine);
        }
        button.spawn((
            Sprite::from_color(hex("#2b5876"), Vec2::new(190.0, 1.0)),
            Transform::from_translation(at(99.0, 28.0, 0.2)),
        ));
    });
}

fn spawn_question(parent: &mut ChildSpawnerCommands, art: &Art) {
    let area = Rect::new(0.0, 0.0, 214.0, 114.0);
    parent
        .spawn((
            QuestionPanel,
            Modal,
            HitArea { rect: area },
            Transform::from_translation(at(0.0, HEIGHT - 114.0, 10.0)),
            Visibility::Hidden,
        ))
        .with_children(|parent| {
            panel(parent, art, area, 0.0);
            let line = |size: f32, color: &str| {
                Label::new("", size).align(Align::Center).color(hex(color))
            };
            parent.spawn((
                QuestionTitle,
                line(13.0, "#ffffff"),
                Transform::from_translation(at(107.0, 27.0, 1.0)),
            ));
            parent.spawn((
                QuestionDetail,
                line(10.0, "#bfe3f5"),
                Transform::from_translation(at(107.0, 42.0, 1.0)),
            ));
            parent
                .spawn(art.button("common/button-yes", 58.0, 82.0, 2.0))
                .observe(confirm);
            parent
                .spawn(art.button_with_keys(
                    "common/button-no",
                    156.0,
                    82.0,
                    2.0,
                    &[KeyCode::Escape],
                ))
                .observe(ask(Question::None));
        });
}

#[derive(Component)]
struct QuestionPanel;

/// The cartoon has its own Skip button, as in the original, where the options come later.
fn show_for_scene(
    scene: Res<State<Scene>>,
    mut drawer: Single<(&mut Drawer, &mut Question, &mut Visibility)>,
) {
    let (state, question, visibility) = &mut *drawer;
    let shown = !matches!(scene.get(), Scene::Boot | Scene::Intro);
    **visibility = visible(shown);
    state.pinned = false;
    **question = Question::None;
}

fn show_exits(
    scene: Res<State<Scene>>,
    game: Res<Game>,
    mut question: Single<&mut Question>,
    mut exits: Query<(&Exit, &mut Visibility)>,
) {
    let ending = flies_into_the_ending(*scene.get(), &game);
    if ending && matches!(**question, Question::Leave | Question::Quit) {
        **question = Question::None;
    }
    for (exit, mut visibility) in &mut exits {
        visibility.set_if_neq(visible(exit.is_shown(*scene.get(), ending)));
    }
}

fn flies_into_the_ending(scene: Scene, game: &Game) -> bool {
    scene == Scene::Flight && game.is_ending()
}

fn visible(shown: bool) -> Visibility {
    if shown {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// Stage Y of the drawer's top edge.
fn top(openness: f32) -> f32 {
    480.0 - TAB - (HEIGHT - TAB) * openness
}

fn slide(pointer: Res<Pointer>, mut drawer: Single<(&mut Drawer, &mut Question, &Visibility)>) {
    let (drawer, question, visibility) = &mut *drawer;
    let edge = top(drawer.count as f32 / TRAVEL as f32);
    let pointed = **visibility != Visibility::Hidden
        && pointer.position.is_some_and(|p| {
            let (x, y) = (p.x - LEFT, p.y - edge);
            Rect::new(0.0, 0.0, 86.0, TAB).contains(Vec2::new(x, y))
                || Rect::new(0.0, TAB, 214.0, 600.0).contains(Vec2::new(x, y))
        });
    drawer.before = drawer.count;
    if pointed || drawer.pinned {
        drawer.count = (drawer.count + 1).min(TRAVEL);
    } else if drawer.count > 0 {
        drawer.count -= 1;
        question.set_if_neq(Question::None);
    }
}

fn press_escape(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    pointer: Res<Pointer>,
    scene: Res<State<Scene>>,
    areas: Query<&ChildOf>,
    mut drawer: Single<(Entity, &mut Drawer)>,
) {
    let (entity, drawer) = &mut *drawer;
    if drawer.pinned && mouse.just_pressed(MouseButton::Left) {
        let inside = pointer.over.is_some_and(|over| {
            over == *entity || areas.iter_ancestors(over).any(|above| above == *entity)
        });
        drawer.pinned = inside;
    }
    // The flight answers Escape with its pause, the erase screen with No.
    let taken = matches!(
        scene.get(),
        Scene::Boot | Scene::Intro | Scene::EraseData | Scene::Flight
    );
    if keys.just_pressed(KeyCode::Escape) && !taken {
        drawer.pinned = !drawer.pinned;
    }
}

fn place(time: Res<Time<Fixed>>, mut drawer: Single<(&Drawer, &mut Transform)>) {
    let (drawer, transform) = &mut *drawer;
    let count = (drawer.before as f32).lerp(drawer.count as f32, time.overstep_fraction());
    transform.translation.y = -top(smooth(count, 0.0, TRAVEL as f32));
}

fn change(
    click: On<Clicked>,
    rows: Query<&Row>,
    mut game: ResMut<Game>,
    updates: Res<Updates>,
    mut question: Single<&mut Question>,
    window: Option<Single<&mut Window, With<PrimaryWindow>>>,
) {
    let Ok(row) = rows.get(click.entity) else {
        return;
    };
    let options = &mut game.options;
    match row {
        Row::Quality => options.quality = options.quality.next(),
        Row::SkipCutscenes => options.skip_cutscenes = !options.skip_cutscenes,
        Row::ShowHints => options.show_controls = !options.show_controls,
        Row::Mute => options.mute = !options.mute,
        Row::Fullscreen => {
            if let Some(mut window) = window {
                window.mode = match window.mode {
                    WindowMode::Windowed => {
                        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
                    }
                    _ => WindowMode::Windowed,
                };
            }
        }
        Row::AutoUpdate => options.auto_update = !options.auto_update,
        Row::Update => updates.start(),
        Row::Erase => **question = Question::Erase,
    }
}

fn show_values(
    art: Res<Art>,
    game: Res<Game>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    mut values: Query<(&Value, &mut Sprite)>,
) {
    let full = window.is_some_and(|w| w.mode != WindowMode::Windowed);
    let options = &game.options;
    for (value, mut sprite) in &mut values {
        let on = match value.0 {
            Row::Quality | Row::Update | Row::Erase => false,
            Row::SkipCutscenes => options.skip_cutscenes,
            Row::ShowHints => options.show_controls,
            Row::Mute => options.mute,
            Row::Fullscreen => full,
            Row::AutoUpdate => options.auto_update,
        };
        let name = match (value.0, options.quality) {
            (Row::Quality, Quality::Low) => "options/quality-low",
            (Row::Quality, Quality::Medium) => "options/quality-medium",
            (Row::Quality, Quality::High) => "options/quality-high",
            _ if on => "options/check-on",
            _ => "options/check-off",
        };
        let image = &art.get(name).image;
        if sprite.image != *image {
            sprite.image = image.clone();
        }
    }
}

fn show_update(updates: Res<Updates>, mut line: Single<&mut Label, With<UpdateLine>>) {
    write(&mut line, updates.status().line());
}

fn highlight(
    rows: Query<(&ButtonState, &Children), (With<Row>, Changed<ButtonState>)>,
    mut lights: Query<&mut Visibility, With<Highlight>>,
) {
    for (state, children) in &rows {
        for child in children {
            if let Ok(mut visibility) = lights.get_mut(*child) {
                *visibility = visible(*state != ButtonState::Up);
            }
        }
    }
}

type TitleLine<'w, 's> =
    Single<'w, 's, &'static mut Label, (With<QuestionTitle>, Without<QuestionDetail>)>;

fn show_question(
    question: Single<&Question>,
    scene: Res<State<Scene>>,
    game: Res<Game>,
    disk: Res<Disk>,
    mut panel: Single<&mut Visibility, With<QuestionPanel>>,
    mut title: TitleLine,
    mut detail: Single<&mut Label, With<QuestionDetail>>,
) {
    panel.set_if_neq(visible(**question != Question::None));
    let (line, small) = match **question {
        Question::None => return,
        Question::Leave => (
            "Back to the main menu?",
            what_is_lost(*scene.get(), &game, &disk),
        ),
        Question::Erase => ("Erase everything?", "Upgrades, money, achievements."),
        Question::Quit => ("Exit the game?", what_is_lost(*scene.get(), &game, &disk)),
    };
    write(&mut title, line);
    write(&mut detail, small);
}

/// Leaving undoes whatever the campaign has not saved yet.
fn what_is_lost(scene: Scene, game: &Game, disk: &Disk) -> &'static str {
    match scene {
        Scene::Flight => game.lost_with_the_flight(),
        _ if game.campaign.has_unsaved_purchases() => "Today's shopping will be undone.",
        _ => disk.status(),
    }
}

fn confirm(
    _: On<Clicked>,
    mut question: Single<&mut Question>,
    scene: Res<State<Scene>>,
    mut game: ResMut<Game>,
    mut director: Director,
    mut sound: Sound,
    mut exit: MessageWriter<AppExit>,
) {
    let game = &mut *game;
    match **question {
        Question::None => return,
        Question::Quit => {
            exit.write(AppExit::Success);
            return;
        }
        Question::Erase => game.campaign.clear_data(),
        Question::Leave if flies_into_the_ending(*scene.get(), game) => return,
        Question::Leave => {}
    }
    let flying = matches!(scene.get(), Scene::Flight | Scene::Ending);
    let flight = game.flight.as_ref().filter(|_| flying);
    let screen = game.campaign.quit_to_menu(flight);
    **question = Question::None;
    sound.stop_all();
    // A slow fade to the ending may be under way.
    director.cancel();
    director.enter(screen);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_screen_has_one_way_out_of_the_program() {
        for scene in [
            Scene::MainMenu,
            Scene::Shop,
            Scene::Flight,
            Scene::Achievements,
            Scene::Ending,
        ] {
            let ways = [Exit::Program, Exit::ProgramOnly]
                .into_iter()
                .filter(|exit| exit.is_shown(scene, false))
                .count();
            assert_eq!(ways, 1, "{scene:?}");
            assert_eq!(
                Exit::Menu.is_shown(scene, false),
                scene != Scene::MainMenu,
                "{scene:?}"
            );
        }
        for exit in [Exit::Menu, Exit::Program, Exit::ProgramOnly] {
            assert!(!exit.is_shown(Scene::Flight, true), "{exit:?}");
        }
    }
}
