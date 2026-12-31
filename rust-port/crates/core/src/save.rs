use crate::{
    shop::Item,
    stage::{AchievementFlags, Stage},
};
use serde::{Deserialize, Deserializer, Serialize, de::IgnoredAny};
use std::f64::consts::PI;

/// Reads a field, or takes its default if the value makes no sense, so that one damaged value
/// does not cost the player the rest of the save.
pub(crate) fn lenient<'de, D: Deserializer<'de>, T: Deserialize<'de> + Default>(
    deserializer: D,
) -> Result<T, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Field<T> {
        Good(T),
        Bad(IgnoredAny),
    }
    Ok(match Field::deserialize(deserializer)? {
        Field::Good(value) => value,
        Field::Bad(_) => T::default(),
    })
}

/// Owned upgrade levels. Level 1 is the starting state of every item; a damaged level reads as 0
/// until [`SaveGame::repair`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Loadout {
    #[serde(deserialize_with = "lenient")]
    pub ramp_height: u8,
    #[serde(deserialize_with = "lenient")]
    pub ramp_acceleration: u8,
    #[serde(deserialize_with = "lenient")]
    pub air_resistance: u8,
    #[serde(deserialize_with = "lenient")]
    pub glider: u8,
    #[serde(deserialize_with = "lenient")]
    pub fuel_capacity: u8,
    #[serde(deserialize_with = "lenient")]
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
    #[serde(deserialize_with = "lenient")]
    pub day: u32,
    #[serde(deserialize_with = "lenient")]
    pub cash: i64,
    /// Ramp chosen last (`lvlramp`).
    #[serde(deserialize_with = "lenient")]
    pub stage: Stage,
    #[serde(deserialize_with = "lenient")]
    pub loadout: Loadout,
    #[serde(deserialize_with = "lenient")]
    pub achievements: AchievementFlags,
    /// Reached 6,000 ft.
    #[serde(deserialize_with = "lenient")]
    pub game_finished: bool,
    /// Chose to go on after the ending.
    #[serde(deserialize_with = "lenient")]
    pub keep_playing: bool,
    /// Notice boards already read: the introduction, the glider, the rocket.
    #[serde(deserialize_with = "lenient")]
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
        *self != Self::default()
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
        // The two only differ while the ending plays: with one alone, the penguin would coast for
        // good or never reach the ending.
        self.keep_playing = self.game_finished;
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
    fn a_damaged_field_costs_only_itself() {
        let text = r#"{"day":-3,"cash":250,"stage":"Ft99","boards_read":[true,true],
            "loadout":{"glider":"two","rocket":3,"ramp_height":300},"game_finished":1,
            "achievements":[[true,true,true,true],[true,false,false,false],[false,false,false,false],
            [false,false,false,false],[false,false,false,false]],"unknown":{}}"#;
        let mut save: SaveGame = serde_json::from_str(text).unwrap();
        save.repair();
        assert_eq!((save.day, save.cash, save.stage), (0, 250, Stage::Ft5));
        assert_eq!(
            save.loadout,
            Loadout {
                rocket: 3,
                ..Loadout::default()
            }
        );
        assert_eq!(save.achievements.total(), 5);
        assert!(!save.game_finished && save.can_continue());
        let save: SaveGame = serde_json::from_str(r#"{"cash":7,"loadout":null}"#).unwrap();
        assert_eq!((save.cash, save.loadout), (7, Loadout::default()));
        let text = r#"{"achievements":[[true,true,true,true],[true,null,true,true],[true,true,true,true],
            [true,true,true,true],[true,true,true,true]]}"#;
        let save: SaveGame = serde_json::from_str(text).unwrap();
        assert_eq!(save.achievements.total(), 19);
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
        // Alone it would keep the ending from ever starting.
        save.game_finished = false;
        save.repair();
        assert!(!save.keep_playing);
    }

    /// The numbers of `var name:Array = new Array(...)` in the original script.
    fn table(name: &str) -> Vec<f64> {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../scripts/Main timeline.as"
        );
        let script = std::fs::read(path).unwrap();
        let script = String::from_utf8_lossy(&script);
        let start = format!("var {name}:Array = new Array(");
        let (_, rest) = script.split_once(&start).unwrap();
        let (numbers, _) = rest.split_once(')').unwrap();
        let number = |text: &str| match text.trim().split_once('/') {
            Some((a, b)) => a.parse::<f64>().unwrap() / b.parse::<f64>().unwrap(),
            None => text.trim().parse().unwrap(),
        };
        numbers.split(',').map(number).collect()
    }

    #[test]
    fn stats_match_the_script() {
        let check = |name: &str, item: Item, stat: fn(&Loadout) -> f64| {
            let expected = table(name);
            assert_eq!(expected.len(), usize::from(item.max_level()), "{name}");
            for (level, expected) in (1..).zip(expected) {
                let mut loadout = Loadout::default();
                *loadout.level_mut(item) = level;
                let actual = stat(&loadout);
                assert!(
                    (actual - expected).abs() < 1e-12,
                    "{name} {level}: {actual}"
                );
            }
        };
        check("srh", Item::RampHeight, Loadout::ramp_height_px);
        check("srf", Item::RampAcceleration, Loadout::slide);
        check("sre", Item::AirResistance, Loadout::air_friction);
        check("srp", Item::FuelCapacity, |l| l.fuel_capacity().into());
        check("sro", Item::Rocket, Loadout::rocket_power);
        check("sgl", Item::Glider, |l| l.sink().to_radians().tan());
        check("sgl1", Item::Glider, |l| l.glide_speeds().0);
        check("sgl2", Item::Glider, |l| l.glide_speeds().1);
        check("sgl3", Item::Glider, Loadout::speed_threshold);
        check("sgl4", Item::Glider, Loadout::altimeter_scale);
    }
}
