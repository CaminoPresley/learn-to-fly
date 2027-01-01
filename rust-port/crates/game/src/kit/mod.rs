//! The layer every screen is built on.
//!
//! ```ignore
//! app.add_systems(OnEnter(Scene::Shop), enter)
//!     .add_systems(FixedUpdate, tick.run_if(in_state(Scene::Shop)))
//!     .add_systems(Update, draw.run_if(in_state(Scene::Shop)));
//!
//! fn enter(mut commands: Commands, art: Res<Art>, mut sound: Sound) {
//!     let here = DespawnOnExit(Scene::Shop);
//!     commands.spawn((art.placed("shop/background", z::BACKDROP), here.clone()));
//!     commands
//!         .spawn((art.button("shop/ready", 467.0, 20.0, z::UI), here))
//!         .observe(|_: On<Clicked>, game: Res<Game>, mut director: Director| {
//!             director.go(game.campaign.leave_shop());
//!         });
//!     sound.music(Cue::Shop);
//! }
//! ```
//!
//! - **Stage** ([`at`], [`StageView`], [`Pointer`]): 640x480 with Y down. World units are stage
//!   pixels; `at(x, y, z)` turns a stage point into a translation. Children of an entity use the
//!   same function for offsets.
//! - **Art** ([`Art`]): pictures by the name in `assets/art/index.json`, without `art/` and
//!   `.png`. Those of a scene are loaded before it starts; `needs` in `art.rs` lists them.
//! - **Text** ([`Label`]): placed by the baseline, sharp at any window size.
//! - **Buttons** ([`Button`], [`Clicked`], [`HitArea`]), and [`Modal`] for what lies over a screen
//!   and keeps the keyboard to itself.
//! - **Sound** ([`Sound`], [`Cue`]).
//! - **Scenes** ([`Scene`], [`Director`], [`Clock`]): the snow fade between screens.
//! - **Game** ([`Game`], [`Disk`]): the campaign, the options, and saving, which is automatic.
//! - **Updates** ([`Updates`]): new versions of the game.
//!
//! Rules run in `FixedUpdate`, 30 times per second. Draw in `Update`, using [`Clock::time`] or
//! `Time<Fixed>::overstep_fraction` to stay smooth on fast displays.

mod art;
mod button;
mod game;
mod icon;
mod save;
mod scene;
mod sound;
mod stage;
mod text;
mod updates;
mod warning;

pub use art::{Art, Picture};
pub use button::{Button, ButtonState, Clicked, HitArea, Modal};
pub use game::{Disk, Game};
pub use save::{Claim, Storage};
pub use scene::{Clock, Director, Paused, Scene};
pub use sound::{Cue, Mixer, Sound};
pub use stage::{Pointer, STAGE, ScriptedPointer, StageCamera, StageView, TICKS_PER_SECOND, at, z};
pub use text::{Align, Face, Label, hex, write};
pub use updates::Updates;

use bevy::{input::InputSystems, prelude::*};

/// Order of the kit's work in `PreUpdate`. Scripted input goes before `Pointer`.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub enum KitSystems {
    Pointer,
    Buttons,
}

pub struct KitPlugin;

impl Plugin for KitPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            PreUpdate,
            (KitSystems::Pointer, KitSystems::Buttons)
                .chain()
                .after(InputSystems),
        )
        .add_plugins((
            stage::plugin,
            art::plugin,
            text::plugin,
            button::plugin,
            sound::plugin,
            scene::plugin,
            game::plugin,
            icon::plugin,
            updates::plugin,
            warning::plugin,
        ));
    }
}
