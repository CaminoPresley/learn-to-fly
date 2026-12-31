use crate::{
    shop::Item,
    stage::{AchievementFlags, Stage},
};
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

/// Owned upgrade levels. Level 1 is the starting state of every item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Loadout {
    pub ramp_height: u8,
    pub ramp_acceleration: u8,
    pub air_resistance: u8,
    pub glider: u8,
    pub fuel_capacity: u8,
    pub rocket: u8,
}

impl Default for Loadout {
    fn default() -> Self {
        Self {
            ramp_height: 1,
            ramp_acceleration: 1,
            air_resistance: 1,
            glider: 1,
            fuel_capacity: 1,
            rocket: 1,
        }
    }
}

fn stat<T: Copy>(table: &[T], level: u8) -> T {
    table[usize::from(level.max(1) - 1).min(table.len() - 1)]
}

/// The stat tables, `main:40`.
impl Loadout {
    pub fn level(&self, item: Item) -> u8 {
        match item {
            Item::RampHeight => self.ramp_height,
            Item::RampAcceleration => self.ramp_acceleration,
            Item::AirResistance => self.air_resistance,
            Item::Glider => self.glider,
            Item::FuelCapacity => self.fuel_capacity,
            Item::Rocket => self.rocket,
        }
    }

    pub(crate) fn level_mut(&mut self, item: Item) -> &mut u8 {
        match item {
            Item::RampHeight => &mut self.ramp_height,
            Item::RampAcceleration => &mut self.ramp_acceleration,
            Item::AirResistance => &mut self.air_resistance,
            Item::Glider => &mut self.glider,
            Item::FuelCapacity => &mut self.fuel_capacity,
            Item::Rocket => &mut self.rocket,
        }
    }

    /// Extra height above the sea in pixels.
    pub fn ramp_height_px(&self) -> f64 {
        let table = [
            25.0, 75.0, 125.0, 175.0, 250.0, 350.0, 500.0, 700.0, 1000.0, 1400.0, 2000.0,
        ];
        stat(&table, self.ramp_height)
    }

    /// Speed gained per pixel of drop.
    pub fn slide(&self) -> f64 {
        let table = [
            0.015, 0.025, 0.04, 0.05, 0.06, 0.07, 0.08, 0.09, 0.1, 0.11, 0.12,
        ];
        stat(&table, self.ramp_acceleration)
    }

    pub fn air_friction(&self) -> f64 {
        let table = [
            0.065, 0.061, 0.057, 0.053, 0.049, 0.046, 0.043, 0.040, 0.038, 0.036, 0.034,
        ];
        stat(&table, self.air_resistance)
    }

    /// Ticks of burn.
    pub fn fuel_capacity(&self) -> u32 {
        let table = [30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 175];
        stat(&table, self.fuel_capacity)
    }

    pub fn rocket_power(&self) -> f64 {
        stat(&[0.0, 0.45, 0.9, 1.5], self.rocket)
    }

    /// Degrees below the horizon at which the glider neither gains nor loses speed.
    pub(crate) fn sink(&self) -> f64 {
        let ratio: f64 = stat(&[0.0, 1.0 / 12.0, 1.0 / 24.0, 1.0 / 36.0], self.glider);
        ratio.atan() / (PI / 180.0)
    }

    /// Speeds at which the glider carries nothing and everything.
    pub(crate) fn glide_speeds(&self) -> (f64, f64) {
        stat(
            &[(1000.0, 1000.0), (0.0, 5.0), (0.0, 6.0), (0.0, 7.0)],
            self.glider,
        )
    }

    /// Speed above which drag climbs. Full scale on the speed dial.
    pub fn speed_threshold(&self) -> f64 {
        stat(&[50.0, 55.0, 100.0, 200.0], self.glider)
    }

    /// Feet at full scale on the altitude dial.
    pub fn altimeter_scale(&self) -> f64 {
        stat(&[1.0, 60.0, 500.0, 200.0], self.glider)
    }
}

/// Everything the original kept in its shared object (`main:569`). The default is a new game.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SaveGame {
    /// Days begun.
    pub day: u32,
    pub cash: i64,
    /// Ramp chosen last (`lvlramp`).
    pub stage: Stage,
    pub loadout: Loadout,
    pub achievements: AchievementFlags,
    /// Reached 6,000 ft.
    pub game_finished: bool,
    /// Chose to go on after the ending.
    pub keep_playing: bool,
    /// Notice boards already read: the introduction, the glider, the rocket.
    pub boards_read: [bool; 3],
}

impl SaveGame {
    /// `resetVars`, `main:142`
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Whether Play resumes this save (`titlescreen.as:35`).
    ///
    /// Original bug, fixed: it only asked whether the welcome notice had been closed. With "skip
    /// cutscenes" on and "show controls" off that notice never appears, so Play wiped the save.
    pub fn can_continue(&self) -> bool {
        self.boards_read[0] || self.day > 0
    }

    /// Pulls values from a damaged or edited save back to ones the game can reach.
    pub(crate) fn repair(&mut self) {
        /// Far beyond any real game, and small enough that adding rewards cannot overflow.
        const MOST_CASH: i64 = 1_000_000_000_000;
        const MOST_DAYS: u32 = 1_000_000;
        for item in Item::ALL {
            let level = self.loadout.level_mut(item);
            *level = (*level).clamp(1, item.max_level());
        }
        self.cash = self.cash.clamp(0, MOST_CASH);
        self.day = self.day.min(MOST_DAYS);
        // Between the two the penguin coasts towards the ending for good, and the original never
        // saves there.
        self.keep_playing |= self.game_finished;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stage::Achievement;

    #[test]
    fn survives_json_and_resets() {
        let mut save = SaveGame {
            day: 12,
            cash: 345,
            stage: Stage::Ft20,
            game_finished: true,
            boards_read: [true, true, false],
            ..SaveGame::default()
        };
        save.loadout.rocket = 3;
        save.achievements.earn(Stage::Ft10, Achievement::Speed);
        let json = serde_json::to_string(&save).unwrap();
        assert_eq!(serde_json::from_str::<SaveGame>(&json).unwrap(), save);
        save.reset();
        assert_eq!(save, SaveGame::default());
        assert_eq!(save.loadout.rocket, 1);
        assert!(!save.can_continue());
    }

    #[test]
    fn missing_fields_take_new_game_values() {
        let save: SaveGame = serde_json::from_str(r#"{"cash":5,"loadout":{"glider":2}}"#).unwrap();
        assert_eq!((save.cash, save.day), (5, 0));
        assert_eq!((save.loadout.glider, save.loadout.rocket), (2, 1));
    }

    #[test]
    fn damaged_values_are_repaired() {
        let mut save = SaveGame {
            day: u32::MAX,
            cash: i64::MAX,
            game_finished: true,
            ..SaveGame::default()
        };
        save.loadout.glider = 200;
        save.loadout.rocket = 0;
        save.repair();
        assert_eq!((save.day, save.cash), (1_000_000, 1_000_000_000_000));
        assert!(save.keep_playing);
        assert_eq!((save.loadout.glider, save.loadout.rocket), (4, 1));
    }

    #[test]
    fn stats_at_both_ends() {
        let mut loadout = Loadout::default();
        assert_eq!(loadout.slide(), 0.015);
        assert_eq!(loadout.fuel_capacity(), 30);
        assert_eq!(loadout.sink(), 0.0);
        loadout.ramp_height = 11;
        loadout.glider = 2;
        assert_eq!(loadout.ramp_height_px(), 2000.0);
        // atan(1 / 12) = 4.7636 degrees
        assert!((loadout.sink() - 4.7636).abs() < 1e-4);
    }
}
