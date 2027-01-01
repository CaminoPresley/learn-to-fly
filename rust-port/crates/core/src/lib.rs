//! Rules of Learn to Fly, ported from the ActionScript in `scripts/`. No engine code lives here.
//!
//! One [`Flight::tick`] is one frame of the original 30 fps timeline. Positions are Flash pixels
//! on a 640x480 stage with Y pointing down; 50 px are one displayed foot.
//!
//! - [`Campaign`] moves the player between screens and owns cash, upgrades and saving.
//! - [`Flight`] is one day's run, from the slide to the stop in the water.
//! - [`Ramp`] is the ground profile, plus where to draw the pieces.
//! - [`ResultsBoard`], [`AwardScreen`], [`CashCounter`] and [`Gauges`] are the display logic that
//!   depends on game values.
//!
//! One known difference: Flash stores clip positions in steps of 1/20 px and cuts off the rest.
//! Positions here keep full precision, so a flight can drift from the original by a pixel or so
//! per second.
//!
//! Line references such as `main:418` mean `scripts/Main timeline.as`, line 418.

mod awards;
mod campaign;
mod flight;
mod hud;
mod math;
mod options;
mod ramp;
mod results;
mod rng;
mod save;
mod scenery;
mod shop;
mod stage;

pub use awards::{AwardScreen, Plaque};
pub use campaign::{
    Campaign, DayStart, Dismiss, EndingChoice, InfoBoard, Screen, Settlement, ending_rating,
};
pub use flight::{ENDING_DISTANCE, Flight, FlightEvent, FlightSetup, Input, Phase};
pub use hud::{Gauges, Hint, HudKind, hint_sequence};
pub use math::{Vec2, round};
pub use options::{Options, Quality};
pub use ramp::{ImagePlacement, Ramp, Segment};
pub use results::{FlightResult, ResultsBoard};
pub use rng::Rng;
pub use save::{Loadout, SaveGame};
pub use scenery::{Camera, Cloud, Splash};
pub use shop::{CashCounter, Item, Refusal};
pub use stage::{Achievement, AchievementFlags, Stage};

pub const STAGE_WIDTH: f64 = 640.0;
pub const STAGE_HEIGHT: f64 = 480.0;
pub const TICKS_PER_SECOND: u32 = 30;
pub const PIXELS_PER_FOOT: f64 = 50.0;

/// Length in ticks of the shared transitions, from the last frame of each clip in `!System`.
/// The ending's fade keeps the flight running underneath until it completes.
pub const FADE_OUT_TICKS: u32 = 40;
pub const FADE_IN_TICKS: u32 = 44;
pub const ENDING_FADE_TICKS: u32 = 371;
