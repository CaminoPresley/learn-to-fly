use crate::{
    math::round,
    stage::{Achievement, Stage},
};

/// What one flight achieved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlightResult {
    pub stage: Stage,
    /// Feet from the ramp, including the drift in the water.
    pub distance: f64,
    /// Highest point in feet.
    pub altitude: f64,
    pub top_speed: f64,
    /// Internal time units: 9.5 at launch, plus 0.02 per air tick, rounded on landing.
    pub duration: f64,
    /// Whole feet reached under water. The original records it but never shows it.
    pub depth: f64,
}

impl FlightResult {
    /// High flights count for up to double (`main:554`).
    fn altitude_bonus(&self) -> f64 {
        (1.0 + self.altitude / 50.0).min(2.0)
    }

    /// Dollars for distance, before rounding.
    pub fn distance_cash(&self) -> f64 {
        self.distance * 0.4
    }

    /// Dollars for altitude, before rounding.
    pub fn altitude_cash(&self) -> f64 {
        self.altitude * 2.0 * self.altitude_bonus()
    }

    /// Dollars paid for the day (`main:1045`). Unlike the board, the time multiplier has no cap.
    pub fn payout(&self) -> i64 {
        let base = round(self.distance_cash()) + round(self.altitude_cash());
        round(base * round(self.duration) / 10.0) as i64
    }

    /// Whether the flight meets a goal of its stage (`main:995`).
    pub fn meets(&self, achievement: Achievement) -> bool {
        let reached = match achievement {
            Achievement::Distance => self.distance,
            // Compared after the bonus, so 10 ft is met from about 8.5.
            Achievement::Altitude => self.altitude_cash() / 2.0,
            Achievement::Speed => self.top_speed,
            Achievement::Duration => (self.duration - 9.5) / 0.6,
        };
        reached >= f64::from(self.stage.goal(achievement))
    }
}

/// The figures on the results board as it plays (`finishboard.as`).
#[derive(Clone, Debug, PartialEq)]
pub struct ResultsBoard {
    /// Frame of the board clip, 1 to 161.
    pub frame: u32,
    pub distance: String,
    pub altitude: String,
    pub multiplier: String,
    pub total: String,
}

impl ResultsBoard {
    pub const LAST_FRAME: u32 = 161;

    /// The board `ticks` after [`FlightEvent::Finished`](crate::FlightEvent::Finished).
    ///
    /// The multiplier stops at X3.0 here and the total uses it, so a flight longer than about
    /// 35 seconds is paid more than the board says.
    pub fn at(result: &FlightResult, ticks: u32) -> Self {
        let frame = ticks.saturating_add(1).min(Self::LAST_FRAME);
        let count = |start: u32, amount: f64| {
            let steps = f64::from(frame.saturating_sub(start).min(19));
            round(amount * steps / 19.0)
        };
        let distance = count(20, result.distance_cash());
        let altitude = count(41, result.altitude_cash());
        let multiplier = round(result.duration.min(30.0)) / 10.0;
        // The multiplier was meant to count up as well, but its counter is looked up in the wrong
        // clip and turns into NaN, which passes the "is it done" test at once.
        let multiplier_text = if frame > 61 {
            format!("X{multiplier:.1}")
        } else {
            "0.00".into()
        };
        let total = if frame >= 84 {
            round((distance + altitude) * multiplier)
        } else {
            0.0
        };
        Self {
            frame,
            distance: format!("${distance}"),
            altitude: format!("${altitude}"),
            multiplier: multiplier_text,
            total: format!("${total}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result() -> FlightResult {
        FlightResult {
            stage: Stage::Ft5,
            distance: 101.0,
            altitude: 20.0,
            top_speed: 45.0,
            duration: 13.0,
            depth: 3.0,
        }
    }

    #[test]
    fn payout_by_hand() {
        // 0.4 * 101 = 40.4 -> 40. 20 * 2 * (1 + 20/50) = 56. (40 + 56) * 13 / 10 = 124.8 -> 125.
        assert_eq!(result().payout(), 125);
        // Above 50 ft the bonus is 2: 100 * 2 * 2 = 400. (40 + 400) * 45 / 10 = 1980.
        let long = FlightResult {
            altitude: 100.0,
            duration: 45.0,
            ..result()
        };
        assert_eq!(long.payout(), 1980);
        // The board caps the multiplier at 3: 440 * 3 = 1320.
        assert_eq!(ResultsBoard::at(&long, 200).total, "$1320");
    }

    #[test]
    fn goals_at_their_edges() {
        let meets = |result: FlightResult| Achievement::ALL.map(|a| result.meets(a));
        // 13 units: 3.5 / 0.6 = 5.83 s. Altitude counts as 20 * 1.4 = 28 ft.
        assert_eq!(meets(result()), [true; 4]);
        let short = FlightResult {
            distance: 39.99,
            altitude: 8.5,
            top_speed: 44.9,
            duration: 12.0,
            ..result()
        };
        // 8.5 * 1.17 = 9.945 ft; 2.5 / 0.6 = 4.17 s.
        assert_eq!(meets(short), [false; 4]);
        let altitude = FlightResult {
            altitude: 8.6, // 8.6 * 1.172 = 10.08
            ..short
        };
        assert!(altitude.meets(Achievement::Altitude));
    }

    #[test]
    fn board_counts_up_in_turn() {
        let at = |frame: u32| ResultsBoard::at(&result(), frame - 1);
        assert_eq!(at(20).distance, "$0");
        // 40.4 / 19 = 2.126 after one step.
        assert_eq!(at(21).distance, "$2");
        assert_eq!(at(39).distance, "$40");
        assert_eq!(at(41).altitude, "$0");
        assert_eq!(at(60).altitude, "$56");
        assert_eq!(at(61).multiplier, "0.00");
        assert_eq!(at(62).multiplier, "X1.3");
        assert_eq!(at(83).total, "$0");
        assert_eq!(at(84).total, "$125");
    }
}
