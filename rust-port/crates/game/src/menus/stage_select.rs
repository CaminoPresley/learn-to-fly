//! Picking a ramp (`Main timeline.as:634`). Pointing at a button shows its ramp; clicking it goes.
use super::{
    clouds::Cloud,
    cutout::Cutouts,
    motion::{Timeline, TimelineSystems, jitter, linear},
};
use crate::kit::{
    Align, Art, ButtonState, Clicked, Director, Game, Label, Scene, Sound, at, hex, z,
};
use bevy::{ecs::hierarchy::ChildSpawnerCommands, prelude::*, sprite::Anchor};
use game_core::{Achievement, Rng, Stage};

/// Top edge of the preview under the buttons.
const PREVIEW_TOP: f32 = 98.5;
const SHAKE: f32 = 12.0;
/// Right of the middle, clear of the goals.
const LOCK_X: f32 = 410.0;

/// The white cover hides the change from one ramp to the next.
#[derive(Clone, Copy, PartialEq)]
enum Change {
    Covering,
    Clearing,
    Done,
}

#[derive(Resource)]
struct Selection {
    shown: Stage,
    wanted: Stage,
    change: Change,
    /// Opacity of the cover in percent, now and a tick ago.
    cover: f32,
    before: f32,
    /// When a locked ramp was last asked for.
    refused: f32,
}

#[derive(Component)]
struct Page;

#[derive(Component)]
struct Cover;

#[derive(Component)]
struct Glow(Stage);

#[derive(Component)]
struct StageButton(Stage);

#[derive(Component)]
struct Padlock;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Cutouts>()
        .add_systems(OnEnter(Scene::StageSelect), enter)
        .add_systems(
            FixedUpdate,
            change_page.run_if(in_state(Scene::StageSelect)),
        )
        .add_systems(
            Update,
            (point, press_keys, draw)
                .chain()
                .after(TimelineSystems)
                .run_if(in_state(Scene::StageSelect)),
        );
}

fn enter(
    mut commands: Commands,
    art: Res<Art>,
    mut game: ResMut<Game>,
    mut cutouts: ResMut<Cutouts>,
    mut images: ResMut<Assets<Image>>,
) {
    let here = DespawnOnExit(Scene::StageSelect);
    commands.insert_resource(Selection {
        shown: Stage::Ft5,
        wanted: Stage::Ft5,
        change: Change::Clearing,
        cover: 100.0,
        before: 100.0,
        refused: -100.0,
    });
    let ramp = ramp(&art, &mut cutouts, &mut images, Stage::Ft5);
    spawn_page(&mut commands, &art, &mut game, ramp, Stage::Ft5, 0.0);
    commands.spawn((
        Cover,
        Sprite::from_color(Color::WHITE, Vec2::new(640.0, 480.0 - PREVIEW_TOP)),
        Anchor::TOP_LEFT,
        Transform::from_translation(at(0.0, PREVIEW_TOP, z::WORLD + 90.0)),
        here.clone(),
    ));
    commands.spawn((art.placed("stage/top-bar", z::UI), here.clone()));
    let flags = game.campaign.state().achievements;
    for stage in Stage::ALL {
        let name = format!("stage/button-{}", stage.feet());
        let place = art.get(&format!("{name}-up")).place.unwrap_or_default();
        commands.spawn((
            Glow(stage),
            art.sprite("stage/button-glow", place.x, place.y, z::UI + 1.0),
            here.clone(),
        ));
        commands
            .spawn((
                StageButton(stage),
                art.button(&name, place.x, place.y, z::UI + 2.0),
                here.clone(),
            ))
            .observe(click)
            .with_children(|button| {
                if !flags.is_unlocked(stage) {
                    button.spawn(art.sprite("stage/button-locked", 0.0, 0.0, 0.5));
                }
            });
    }
}

fn ramp(
    art: &Art,
    cutouts: &mut Cutouts,
    images: &mut Assets<Image>,
    stage: Stage,
) -> Handle<Image> {
    let crop = art.get(&preview(stage)).numbers("crop");
    let [x, y, width, height] = [0, 1, 2, 3].map(|i| crop[i] as u32);
    cutouts.get(images, stage, UVec2::new(x, y), UVec2::new(width, height))
}

fn preview(stage: Stage) -> String {
    format!("stage-select/ramp-{}-ft", stage.feet())
}

fn spawn_page(
    commands: &mut Commands,
    art: &Art,
    game: &mut Game,
    ramp: Handle<Image>,
    stage: Stage,
    now: f32,
) {
    let state = game.campaign.state();
    let flags = state.achievements;
    let finished = state.game_finished;
    commands
        .spawn((
            Page,
            Transform::from_translation(at(0.0, 0.0, z::WORLD)),
            Visibility::default(),
            DespawnOnExit(Scene::StageSelect),
        ))
        .with_children(|page| {
            // Clouds, at 1 to 1.05, pass between the sky and the ramp.
            let whole = art.get(&preview(stage)).image.clone();
            for (image, z) in [(whole, 0.0), (ramp, 1.5)] {
                page.spawn((
                    Sprite {
                        custom_size: Some(Vec2::new(640.0, 480.0 - PREVIEW_TOP)),
                        ..Sprite::from_image(image)
                    },
                    Anchor::TOP_LEFT,
                    Transform::from_translation(at(0.0, PREVIEW_TOP, z)),
                ));
            }
            spawn_clouds(page, art, &mut game.rng, stage, now);
            for (i, achievement) in Achievement::ALL.into_iter().enumerate() {
                let y = 122.0 + 62.0 * i as f32;
                spawn_goal(
                    page,
                    art,
                    stage,
                    achievement,
                    flags.get(stage, achievement),
                    y,
                );
            }
            page.spawn((
                Label::new(format!("( {} / 4 )", flags.in_stage(stage)), 13.0)
                    .color(hex("#1d5a86")),
                Transform::from_translation(at(70.0, 365.0, 2.0)),
            ));
            if stage == Stage::Ft50 && finished {
                page.spawn(art.placed("stage/ending-earned", 2.0));
            }
            let missing = flags.missing_for(stage);
            if missing > 0 {
                spawn_lock(page, art, missing);
            }
        });
}

fn spawn_goal(
    page: &mut ChildSpawnerCommands,
    art: &Art,
    stage: Stage,
    achievement: Achievement,
    earned: bool,
    y: f32,
) {
    let name = match achievement {
        Achievement::Distance => "distance",
        Achievement::Altitude => "altitude",
        Achievement::Speed => "speed",
        Achievement::Duration => "duration",
    };
    let state = if earned { "earned" } else { "pending" };
    let icon = format!("achievement-icons/{name}-{state}");
    page.spawn(art.sprite(&icon, 38.0, y + 15.5, 2.0));
    page.spawn((
        Label::new(stage.goal_text(achievement), 13.0).color(hex("#2b2b2b")),
        Transform::from_translation(at(70.0, y + 12.5, 2.0)),
    ));
    if earned {
        page.spawn(art.sprite("stage/completed", 70.0, y + 14.0, 2.0));
    } else {
        page.spawn((
            Label::new(format!("( {}$ )", stage.reward()), 12.0).color(hex("#666666")),
            Transform::from_translation(at(70.0, y + 28.0, 2.0)),
        ));
    }
}

/// `stagemc.as:11`: six clouds, smaller the higher the ramp.
fn spawn_clouds(page: &mut ChildSpawnerCommands, art: &Art, rng: &mut Rng, stage: Stage, now: f32) {
    let smallest = [70.0, 70.0, 60.0, 50.0, 40.0][stage.index()];
    let mut random = || rng.next_f64() as f32;
    for i in 0..6 {
        let shape = 1 + i % 3;
        let scale = (smallest + random() * 40.0) / 100.0;
        let half = art.get(&format!("clouds/cloud-{shape}")).size.x * scale / 2.0;
        let speed = 0.4 + random() * 1.4;
        let cloud = Cloud {
            shape,
            x: random() * 1000.0 + speed * now,
            y: PREVIEW_TOP + 20.0 + random() * 230.0,
            scale,
            speed,
        };
        page.spawn(cloud.drifting(art, 1.0 + 0.01 * i as f32, (-half, 850.0 + half)));
    }
}

fn spawn_lock(page: &mut ChildSpawnerCommands, art: &Art, missing: usize) {
    page.spawn((
        Sprite::from_color(
            Color::BLACK.with_alpha(0.7),
            Vec2::new(640.0, 480.0 - PREVIEW_TOP),
        ),
        Anchor::TOP_LEFT,
        Transform::from_translation(at(0.0, PREVIEW_TOP, 3.0)),
    ));
    let lock = art.get("stage/padlock").place.unwrap_or_default();
    page.spawn((Padlock, art.sprite("stage/padlock", LOCK_X, lock.y, 4.0)));
    let things = if missing == 1 {
        "achievement"
    } else {
        "achievements"
    };
    page.spawn((
        Label::new(format!("( Complete {missing} {things} to unlock )"), 15.0).align(Align::Center),
        Transform::from_translation(at(LOCK_X, 340.0, 4.0)),
    ));
}

fn point(
    buttons: Query<(&StageButton, &ButtonState), Changed<ButtonState>>,
    mut selection: ResMut<Selection>,
) {
    for (StageButton(stage), state) in &buttons {
        if *state != ButtonState::Up {
            select(&mut selection, *stage);
        }
    }
}

fn select(selection: &mut Selection, stage: Stage) {
    if selection.wanted != stage {
        selection.wanted = stage;
        selection.change = Change::Covering;
    }
}

fn press_keys(
    keys: Res<ButtonInput<KeyCode>>,
    timeline: Res<Timeline>,
    mut selection: ResMut<Selection>,
    mut game: ResMut<Game>,
    mut director: Director,
    mut sound: Sound,
) {
    if director.is_leaving() {
        return;
    }
    let step = i32::from(keys.just_pressed(KeyCode::ArrowRight))
        - i32::from(keys.just_pressed(KeyCode::ArrowLeft));
    let index = (selection.wanted.index() as i32 + step).clamp(0, 4);
    select(&mut selection, Stage::ALL[index as usize]);
    if keys.any_just_pressed([KeyCode::Enter, KeyCode::Space]) {
        let stage = selection.wanted;
        go(
            stage,
            timeline.now(),
            &mut selection,
            &mut game,
            &mut director,
            &mut sound,
        );
    }
}

fn click(
    click: On<Clicked>,
    buttons: Query<&StageButton>,
    timeline: Res<Timeline>,
    mut selection: ResMut<Selection>,
    mut game: ResMut<Game>,
    mut director: Director,
    mut sound: Sound,
) {
    if let Ok(StageButton(stage)) = buttons.get(click.entity) {
        select(&mut selection, *stage);
        go(
            *stage,
            timeline.now(),
            &mut selection,
            &mut game,
            &mut director,
            &mut sound,
        );
    }
}

fn go(
    stage: Stage,
    now: f32,
    selection: &mut Selection,
    game: &mut Game,
    director: &mut Director,
    sound: &mut Sound,
) {
    match game.campaign.choose_stage(stage) {
        Ok(screen) => {
            sound.fade_music(0.4);
            director.go(screen);
        }
        Err(_) => selection.refused = now,
    }
}

/// `Main timeline.as:759`
fn change_page(
    mut commands: Commands,
    art: Res<Art>,
    timeline: Res<Timeline>,
    pages: Query<Entity, With<Page>>,
    mut selection: ResMut<Selection>,
    mut game: ResMut<Game>,
    mut cutouts: ResMut<Cutouts>,
    mut images: ResMut<Assets<Image>>,
) {
    selection.before = selection.cover;
    match selection.change {
        Change::Covering if selection.cover < 100.0 => selection.cover += 50.0,
        Change::Covering => {
            for page in &pages {
                commands.entity(page).despawn();
            }
            let stage = selection.wanted;
            let ramp = ramp(&art, &mut cutouts, &mut images, stage);
            spawn_page(&mut commands, &art, &mut game, ramp, stage, timeline.now());
            selection.shown = stage;
            selection.cover = 80.0;
            selection.change = Change::Clearing;
        }
        Change::Clearing if selection.cover > 0.0 => selection.cover -= 10.0,
        Change::Clearing => selection.change = Change::Done,
        Change::Done => {}
    }
}

#[expect(
    clippy::type_complexity,
    reason = "one small system draws all moving parts"
)]
fn draw(
    selection: Res<Selection>,
    timeline: Res<Timeline>,
    fixed: Res<Time<Fixed>>,
    time: Res<Time>,
    pointer: Res<crate::kit::Pointer>,
    mut cover: Single<&mut Sprite, (With<Cover>, Without<Glow>)>,
    mut glows: Query<(&Glow, &mut Sprite, &Transform)>,
    mut buttons: Query<(&StageButton, &mut Transform), Without<Glow>>,
    mut padlocks: Query<&mut Transform, (With<Padlock>, Without<StageButton>, Without<Glow>)>,
) {
    let white = selection
        .before
        .lerp(selection.cover, fixed.overstep_fraction());
    cover.color.set_alpha((white / 100.0).clamp(0.0, 1.0));
    // The light follows the pointer along the bar.
    let near = pointer.position.filter(|p| p.y < 100.0).map(|p| p.x);
    for (Glow(stage), mut sprite, transform) in &mut glows {
        let alpha = if *stage == selection.wanted {
            1.0
        } else {
            near.map_or(0.0, |x| {
                (1.2 - (transform.translation.x - x).abs() / 100.0).clamp(0.0, 1.0)
            })
        };
        if sprite.color.alpha() != alpha {
            sprite.color.set_alpha(alpha);
        }
    }
    for (StageButton(stage), mut transform) in &mut buttons {
        let goal = if *stage == selection.wanted {
            1.06
        } else {
            1.0
        };
        let step = 1.0 - (-time.delta_secs() * 14.0).exp();
        let scale = transform.scale.x.lerp(goal, step);
        transform.scale = Vec3::new(scale, scale, 1.0);
    }
    for mut transform in &mut padlocks {
        let left = 1.0 - linear(timeline.now(), selection.refused, selection.refused + SHAKE);
        let turn = 12.0 * left * jitter(timeline.now() * 1.2, 1.0).x;
        transform.rotation = Quat::from_rotation_z(turn.to_radians());
    }
}
