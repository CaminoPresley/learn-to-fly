use crate::math::round;

/// The six things the shop sells, in the order the board checks them (`Board.as:87`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Item {
    RampHeight,
    RampAcceleration,
    AirResistance,
    Glider,
    FuelCapacity,
    Rocket,
}

/// Why a purchase does not go through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The level is not above the one already owned.
    NotAnUpgrade,
    /// No such level.
    UnknownLevel,
    /// Fuel upgrades stay covered up until a rocket is bought.
    NeedsRocket,
    TooExpensive {
        price: i64,
    },
}

impl Item {
    pub const ALL: [Self; 6] = [
        Self::RampHeight,
        Self::RampAcceleration,
        Self::AirResistance,
        Self::Glider,
        Self::FuelCapacity,
        Self::Rocket,
    ];

    fn prices(self) -> &'static [i64] {
        match self {
            Self::RampHeight => &[10, 30, 50, 90, 175, 300, 600, 1000, 2000, 4000],
            Self::RampAcceleration => &[15, 45, 80, 150, 400, 750, 1500, 3500, 6000, 10000],
            Self::AirResistance => &[10, 30, 50, 100, 175, 375, 800, 2000, 4000, 6500],
            Self::Glider => &[50, 1000, 5000],
            Self::FuelCapacity => &[50, 100, 150, 300, 600, 1000, 2000, 3500, 6000, 10000],
            Self::Rocket => &[250, 2000, 10000],
        }
    }

    /// Highest level; level 1 is what a new game starts with.
    pub fn max_level(self) -> u8 {
        self.prices().len() as u8 + 1
    }

    /// Price of a level. Skipping levels costs nothing extra: only the chosen level is paid.
    pub fn price(self, level: u8) -> Option<i64> {
        self.prices()
            .get(usize::from(level).checked_sub(2)?)
            .copied()
    }

    /// Highest level the cash would buy, or 1. The board lights its bars up to here.
    pub fn affordable_level(self, cash: i64) -> u8 {
        let mut best = 1;
        for level in 2..=self.max_level() {
            if self.price(level).is_some_and(|price| price <= cash) {
                best = level;
            }
        }
        best
    }

    /// Level under the pointer, `x` px from the left of the item's row (`Board.as:147`).
    /// Upgrade bars are 25 px wide, glider and rocket cards 90 px.
    pub fn level_at(self, x: f64) -> u8 {
        let width = match self {
            Self::Glider | Self::Rocket => 90.0,
            _ => 25.0,
        };
        let slot = round(x / width + 0.5).clamp(1.0, f64::from(self.max_level() - 1));
        slot as u8 + 1
    }
}

/// The cash figure on the shop board, which runs down after a purchase (`Board.as:44`).
#[derive(Clone, Copy, Debug)]
pub struct CashCounter {
    shown: f64,
    target: i64,
    step: f64,
}

impl CashCounter {
    pub fn new(cash: i64) -> Self {
        Self {
            shown: cash as f64,
            target: cash,
            step: 0.0,
        }
    }

    pub fn shown(&self) -> i64 {
        self.shown as i64
    }

    /// Call after a purchase with the cash that is left.
    pub fn spend_to(&mut self, cash: i64) {
        self.target = cash;
        self.step = (self.shown - cash as f64) / 18.0;
    }

    pub fn tick(&mut self) {
        let target = self.target as f64;
        if self.shown != target {
            self.shown = round((self.shown - self.step).max(target));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prices_belong_to_the_level_bought() {
        assert_eq!(Item::RampHeight.price(1), None);
        assert_eq!(Item::RampHeight.price(2), Some(10));
        assert_eq!(Item::RampHeight.price(11), Some(4000));
        assert_eq!(Item::RampHeight.price(12), None);
        assert_eq!(Item::Rocket.price(4), Some(10000));
        assert_eq!(Item::Glider.max_level(), 4);
    }

    /// `main:46` to `main:55`
    #[test]
    fn every_price_matches_the_script() {
        let prices = |item: Item| -> Vec<i64> {
            (2..=item.max_level())
                .map(|level| item.price(level).unwrap())
                .collect()
        };
        assert_eq!(
            prices(Item::RampHeight),
            [10, 30, 50, 90, 175, 300, 600, 1000, 2000, 4000]
        );
        assert_eq!(
            prices(Item::RampAcceleration),
            [15, 45, 80, 150, 400, 750, 1500, 3500, 6000, 10000]
        );
        assert_eq!(
            prices(Item::AirResistance),
            [10, 30, 50, 100, 175, 375, 800, 2000, 4000, 6500]
        );
        assert_eq!(
            prices(Item::FuelCapacity),
            [50, 100, 150, 300, 600, 1000, 2000, 3500, 6000, 10000]
        );
        assert_eq!(prices(Item::Glider), [50, 1000, 5000]);
        assert_eq!(prices(Item::Rocket), [250, 2000, 10000]);
    }

    #[test]
    fn affordable_level_is_the_dearest_in_reach() {
        assert_eq!(Item::AirResistance.affordable_level(9), 1);
        assert_eq!(Item::AirResistance.affordable_level(99), 4);
        assert_eq!(Item::AirResistance.affordable_level(100), 5);
        assert_eq!(Item::Glider.affordable_level(1_000_000), 4);
    }

    #[test]
    fn pointer_position_picks_a_level() {
        // round(24/25 + 0.5) = round(1.46) = 1, the first bar, which sells level 2.
        assert_eq!(Item::RampHeight.level_at(24.0), 2);
        assert_eq!(Item::RampHeight.level_at(26.0), 3);
        assert_eq!(Item::RampHeight.level_at(249.0), 11);
        assert_eq!(Item::Rocket.level_at(181.0), 4);
    }

    #[test]
    fn cash_runs_down_in_eighteen_steps() {
        let mut counter = CashCounter::new(200);
        counter.spend_to(20);
        counter.tick();
        assert_eq!(counter.shown(), 190);
        for _ in 0..17 {
            counter.tick();
        }
        assert_eq!(counter.shown(), 20);
        counter.tick();
        assert_eq!(counter.shown(), 20);
    }
}
