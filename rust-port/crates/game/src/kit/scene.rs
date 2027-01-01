//! The screens, and the snow that blows across when one replaces another. The stage stays covered
//! until the pictures of the next scene are there.
use super::{Art, Game, STAGE, at, z};
use bevy::{ecs::system::SystemParam, prelude::*, state::state::StateTransitionSystems};
use game_core::{ENDING_FADE_TICKS, FADE_IN_TICKS, FADE_OUT_TICKS, Rng, Screen};

/// Every screen of the game. The rules answer with a [`Screen`]; it converts into one of these.
#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Scene {
    /// Pictures are being unpacked.
    #[default]
    Boot,
    Intro,
    MainMenu,
    EraseData,
    Shop,
    StageSelect,
    DayIntro,
    Flight,
    Achievements,
    Ending,
}

impl From<Screen> for Scene {
    fn from(screen: Screen) -> Self {
        match screen {
            Screen::MainMenu => Self::MainMenu,
            Screen::Shop => Self::Shop,
            Screen::StageSelect => Self::StageSelect,
            Screen::DayIntro => Self::DayIntro,
            Screen::Flight => Self::Flight,
            Screen::Achievements => Self::Achievements,
        }
    }
}

/// Moves between scenes.
#[derive(SystemParam)]
pub struct Director<'w> {
    curtain: ResMut<'w, Curtain>,
    next: ResMut<'w, NextState<Scene>>,
}

impl Director<'_> {
    /// Snow fades the old scene out and the new one in (`fade(true, true, ...)`). The old scene
    /// keeps running for 40 ticks; ignore input there while [`is_leaving`](Self::is_leaving).
    pub fn go(&mut self, scene: impl Into<Scene>) {
        if !self.is_leaving() {
            *self.curtain = Curtain::new(Phase::Closing, FADE_OUT_TICKS, Some(scene.into()));
        }
    }

    /// Turns white at once and fades in, as Skip and "Back to menu" do (`fade(false, true, ...)`).
    pub fn enter(&mut self, scene: impl Into<Scene>) {
        if !self.is_leaving() {
            *self.curtain = Curtain {
                tick: FADE_OUT_TICKS,
                ..Curtain::new(Phase::Closing, FADE_OUT_TICKS, Some(scene.into()))
            };
        }
    }

    /// Leaves the present scene in view until the next is ready, and changes without a fade.
    pub fn swap(&mut self, scene: impl Into<Scene>) {
        if !self.is_leaving() {
            *self.curtain = Curtain::new(Phase::Waiting, 0, Some(scene.into()));
        }
    }

    /// The slow fade to white before the ending.
    pub fn go_to_ending(&mut self) {
        if !self.is_leaving() {
            *self.curtain = Curtain::new(Phase::Whiteout, ENDING_FADE_TICKS, Some(Scene::Ending));
        }
    }

    /// Another scene has already been called for. Still true in the frame between the end of the
    /// fade and the change of the state.
    pub fn is_leaving(&self) -> bool {
        self.curtain.is_closing() || !matches!(*self.next, NextState::Unchanged)
    }

    /// Too little of the stage can be seen to press anything on it.
    pub fn is_covered(&self) -> bool {
        self.is_leaving() || self.curtain.hides_the_stage()
    }

    /// Drops a fade that has begun, for leaving during the whiteout.
    pub fn cancel(&mut self) {
        *self.curtain = Curtain::default();
        *self.next = NextState::Unchanged;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Open,
    Closing,
    Opening,
    Whiteout,
    /// Until the pictures are there, without a cover.
    Waiting,
}

#[derive(Clone, Copy, Debug)]
struct Flake {
    position: Vec2,
    velocity: Vec2,
    size: f32,
}

/// State of the fade.
#[derive(Resource, Default, Debug)]
pub(super) struct Curtain {
    phase: Phase,
    tick: u32,
    length: u32,
    next: Option<Scene>,
    flakes: Vec<Flake>,
    /// Flakes made in this fade (`scount`).
    made: u32,
}

impl Curtain {
    fn new(phase: Phase, length: u32, next: Option<Scene>) -> Self {
        Self {
            phase,
            length,
            next,
            ..default()
        }
    }

    /// The old scene is on its way out. The whiteout does not count until its last second: the
    /// flight goes on underneath, and the player may still leave through the options.
    fn is_closing(&self) -> bool {
        match self.phase {
            Phase::Closing | Phase::Waiting => true,
            Phase::Whiteout => self.tick + 30 >= self.length,
            Phase::Open | Phase::Opening => false,
        }
    }

    fn hides_the_stage(&self) -> bool {
        self.phase == Phase::Opening && self.whiteness(self.tick as f32) > 0.3
    }

    /// The scene that is being called for.
    pub(super) fn next(&self) -> Option<Scene> {
        self.next
    }

    /// How white the stage is, `time` ticks into the fade.
    fn whiteness(&self, time: f32) -> f32 {
        let done = (time / self.length.max(1) as f32).clamp(0.0, 1.0);
        match self.phase {
            Phase::Open | Phase::Waiting => 0.0,
            Phase::Closing => smoothstep(0.2, 0.95, done),
            Phase::Opening => 1.0 - smoothstep(0.0, 0.7, done),
            Phase::Whiteout => done.powi(2),
        }
    }

    fn move_snow(&mut self) {
        for flake in &mut self.flakes {
            flake.position += flake.velocity;
        }
        self.flakes.retain(|f| f.position.x > -40.0);
    }

    /// Adds this tick's snow (`fadeout.as:22`, `fadein.as:14`).
    fn blow(&mut self, rng: &mut Rng) {
        let made = self.made as f32;
        let (limit, last) = match self.phase {
            Phase::Closing => (150, 2.0 * made / 40.0 + 1.0),
            Phase::Opening => (60, 3.0 - 2.5 * made / 30.0),
            Phase::Open | Phase::Whiteout | Phase::Waiting => return,
        };
        let mut random = || rng.next_f64() as f32;
        let mut j = 0.0;
        while j <= last && self.made < limit {
            // Leaving, the snow rises from the bottom right corner until it fills the height.
            let reach = match self.phase {
                Phase::Closing => STAGE.y * self.made as f32 / 80.0,
                _ => STAGE.y,
            };
            self.flakes.push(Flake {
                position: Vec2::new(640.0 + random() * 100.0, STAGE.y - random() * reach),
                velocity: Vec2::new(-40.0 - random() * 20.0, -(random() - 0.5) * 5.0),
                size: 0.3 + random() * 0.9,
            });
            self.made += 1;
            j += 1.0;
        }
    }
}

fn smoothstep(from: f32, to: f32, value: f32) -> f32 {
    let t = ((value - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Ticks since the scene was entered.
#[derive(Resource, Default, Debug)]
pub struct Clock {
    pub ticks: u32,
    part: f32,
}

impl Clock {
    /// Ticks with the fraction of the one under way, for drawing.
    pub fn time(&self) -> f32 {
        self.ticks as f32 + self.part
    }
}

/// Set by the pause screen of the flight. Nothing outside the flight looks at it.
#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub struct Paused(pub bool);

#[derive(Component)]
struct Sheet;

#[derive(Component)]
struct FlakeSprite(usize);

pub(super) fn plugin(app: &mut App) {
    app.init_state::<Scene>()
        .init_resource::<Curtain>()
        .init_resource::<Clock>()
        .init_resource::<Paused>()
        .add_systems(Startup, spawn_curtain)
        .add_systems(
            StateTransition,
            restart_clock.after(StateTransitionSystems::EnterSchedules),
        )
        .add_systems(FixedFirst, |mut clock: ResMut<Clock>| clock.ticks += 1)
        .add_systems(FixedPostUpdate, run_curtain)
        .add_systems(PreUpdate, |mut clock: ResMut<Clock>| clock.part = 0.0)
        .add_systems(
            RunFixedMainLoop,
            (|mut clock: ResMut<Clock>, time: Res<Time<Fixed>>| {
                clock.part = time.overstep_fraction();
            })
            .in_set(RunFixedMainLoopSystems::AfterFixedMainLoop),
        )
        .add_systems(PostUpdate, draw_curtain.before(TransformSystems::Propagate));
}

fn restart_clock(
    mut entered: MessageReader<StateTransitionEvent<Scene>>,
    mut clock: ResMut<Clock>,
) {
    if entered.read().count() > 0 {
        *clock = Clock::default();
    }
}

const MOST_FLAKES: usize = 160;

fn spawn_curtain(mut commands: Commands, art: Res<Art>) {
    commands.spawn((
        Sheet,
        Sprite::from_color(Color::WHITE, STAGE + 4.0),
        Transform::from_translation(at(STAGE.x / 2.0, STAGE.y / 2.0, z::CURTAIN)),
        Visibility::Hidden,
    ));
    for i in 0..MOST_FLAKES {
        commands.spawn((
            FlakeSprite(i),
            art.sprite("common/snowflake", 0.0, 0.0, z::CURTAIN + 1.0),
            Visibility::Hidden,
        ));
    }
}

fn run_curtain(
    mut curtain: ResMut<Curtain>,
    mut next: ResMut<NextState<Scene>>,
    mut game: ResMut<Game>,
    paused: Res<Paused>,
    art: Res<Art>,
) {
    if curtain.phase == Phase::Open || (curtain.phase == Phase::Whiteout && paused.0) {
        return;
    }
    curtain.move_snow();
    if curtain.tick < curtain.length {
        curtain.tick += 1;
        curtain.blow(&mut game.bypass_change_detection().rng);
        if curtain.tick < curtain.length {
            return;
        }
    }
    let Some(scene) = curtain.next else {
        *curtain = Curtain::default();
        return;
    };
    if !art.is_ready_for(scene) {
        return;
    }
    next.set(scene);
    let old = std::mem::take(&mut *curtain);
    if old.phase != Phase::Waiting {
        *curtain = Curtain {
            // Snow already in the air keeps blowing.
            flakes: old.flakes,
            // The ending comes out of plain white: all its flakes count as made.
            made: if old.phase == Phase::Whiteout { 60 } else { 0 },
            ..Curtain::new(Phase::Opening, FADE_IN_TICKS, None)
        };
    }
}

fn draw_curtain(
    curtain: Res<Curtain>,
    time: Res<Time<Fixed>>,
    mut sheet: Single<(&mut Sprite, &mut Visibility), With<Sheet>>,
    mut sprites: Query<(&FlakeSprite, &mut Transform, &mut Visibility), Without<Sheet>>,
) {
    let part = time.overstep_fraction();
    let whiteness = curtain.whiteness(curtain.tick as f32 + part);
    let shown = |on: bool| {
        if on {
            Visibility::Visible
        } else {
            Visibility::Hidden
        }
    };
    sheet.0.color = Color::srgba(1.0, 1.0, 1.0, whiteness);
    sheet.1.set_if_neq(shown(whiteness > 0.0));
    for (flake, mut transform, mut visibility) in &mut sprites {
        let flake = curtain.flakes.get(flake.0);
        visibility.set_if_neq(shown(flake.is_some()));
        if let Some(flake) = flake {
            let position = flake.position + flake.velocity * (part - 1.0);
            transform.translation = at(position.x, position.y, z::CURTAIN + 1.0);
            transform.scale = Vec3::splat(flake.size);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use game_core::{Campaign, Options, SaveGame};

    #[test]
    fn fade_goes_to_white_and_back() {
        let mut curtain = Curtain::new(Phase::Closing, FADE_OUT_TICKS, Some(Scene::Shop));
        assert_eq!(curtain.whiteness(0.0), 0.0);
        assert_eq!(curtain.whiteness(40.0), 1.0);
        let mut rng = Rng::new(1);
        for _ in 0..40 {
            curtain.move_snow();
            curtain.blow(&mut rng);
            assert!(curtain.flakes.len() <= MOST_FLAKES);
        }
        assert_eq!(curtain.made, 150);
        let opening = Curtain::new(Phase::Opening, FADE_IN_TICKS, None);
        assert_eq!(
            (opening.whiteness(0.0), opening.whiteness(44.0)),
            (1.0, 0.0)
        );
    }

    #[test]
    fn nothing_else_is_called_for_until_the_scene_has_changed() {
        let mut world = World::new();
        world.init_resource::<NextState<Scene>>();
        world.init_resource::<Paused>();
        world.insert_resource(Art::without_pictures());
        world.insert_resource(Game {
            campaign: Campaign::new(SaveGame::default()),
            options: Options::default(),
            rng: Rng::new(1),
            flight: None,
        });
        world.insert_resource(Curtain {
            tick: FADE_OUT_TICKS - 1,
            ..Curtain::new(Phase::Closing, FADE_OUT_TICKS, Some(Scene::Flight))
        });
        world.run_system_once(run_curtain).unwrap();
        // Covered until the pictures are there.
        let held = world.resource::<Curtain>();
        assert_eq!((held.phase, held.whiteness(40.5)), (Phase::Closing, 1.0));
        let next = world.resource::<NextState<Scene>>();
        assert!(matches!(next, NextState::Unchanged));
        world.resource_mut::<Art>().pretend_to_have_all();
        world.run_system_once(run_curtain).unwrap();
        // The fade in has begun, but the state changes only in the next frame.
        assert_eq!(world.resource::<Curtain>().phase, Phase::Opening);
        let call_again = |mut director: Director| {
            assert!(director.is_leaving());
            director.go(Scene::Shop);
            director.enter(Scene::Shop);
        };
        world.run_system_once(call_again).unwrap();
        assert_eq!(world.resource::<Curtain>().phase, Phase::Opening);
        let next = world.resource::<NextState<Scene>>();
        assert!(matches!(next, NextState::Pending(Scene::Flight)));
        let leave_through_the_options = |mut director: Director| {
            director.cancel();
            assert!(!director.is_leaving());
            director.enter(Scene::MainMenu);
        };
        world.run_system_once(leave_through_the_options).unwrap();
        world.run_system_once(run_curtain).unwrap();
        let next = world.resource::<NextState<Scene>>();
        assert!(matches!(next, NextState::Pending(Scene::MainMenu)));
    }

    #[test]
    fn the_stage_is_covered_for_the_first_half_of_the_fade_in() {
        let covered = |tick| {
            let opening = Curtain::new(Phase::Opening, FADE_IN_TICKS, None);
            Curtain { tick, ..opening }.hides_the_stage()
        };
        assert_eq!([0, 15, 21, 44].map(covered), [true, true, false, false]);
    }

    #[test]
    fn whiteout_lets_the_player_leave_until_the_end() {
        let mut curtain = Curtain::new(Phase::Whiteout, ENDING_FADE_TICKS, Some(Scene::Ending));
        assert!(!curtain.is_closing());
        curtain.tick = 350;
        assert!(curtain.is_closing());
    }
}
