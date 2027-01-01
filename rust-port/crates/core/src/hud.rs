use crate::{math::round, rng::Rng, save::Loadout};

/// The instrument panel, which comes with the glider (`main:942`).
///
/// The container is sent to frame `glider + 1` and holds three panels. They are matched up by
/// their altitude scale: `HUD1` and `HUD2` read `sgl4`, where 60 and 500 ft suit levels 2 and 3,
/// and `HUD3` has printed figures instead. That leaves level 1, whose scale is a dummy 1 ft,
/// without a panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HudKind {
    None,
    /// `HUD1`: speed dial and a 60 ft altitude dial.
    Basic,
    /// `HUD2`: speed dial and a 500 ft altimeter.
    Altimeter,
    /// `HUD3`: speed dial plus speed, altitude, distance and resistance in figures.
    Digital,
}

impl HudKind {
    pub fn for_glider(level: u8) -> Self {
        match level {
            0 | 1 => Self::None,
            2 => Self::Basic,
            3 => Self::Altimeter,
            _ => Self::Digital,
        }
    }
}

/// Live instrument values. They freeze when the penguin stops.
#[derive(Clone, Debug, PartialEq)]
pub struct Gauges {
    /// Whole mph.
    pub speed: i64,
    /// Feet with one decimal, such as `12.0`.
    pub altitude: String,
    /// Whole feet.
    pub distance: i64,
    /// Percent text, such as `4%`. Never below zero.
    pub resistance: String,
    /// Speed dial frame. 200 is the glider's speed limit; the stops are 203 (jittering), 208 and
    /// 225 for the three panels.
    pub speed_frame: u32,
    /// Altitude dial frame, up to 200 on [`HudKind::Basic`] and 600 on [`HudKind::Altimeter`].
    pub altitude_frame: u32,
}

impl Default for Gauges {
    fn default() -> Self {
        Self {
            speed: 0,
            altitude: "0".into(),
            distance: 0,
            resistance: "0%".into(),
            speed_frame: 1,
            altitude_frame: 1,
        }
    }
}

impl Gauges {
    /// `main:1026`
    pub(crate) fn measure(&mut self, speed: f64, height: f64, distance: f64, drag: f64) {
        self.speed = round(speed) as i64;
        self.altitude = format!("{:.1}", round(height * 10.0) / 10.0);
        self.distance = round(distance) as i64;
        self.resistance = format!("{}%", round(drag.max(0.0) * 99.5));
    }

    /// `HUD1.as`, `HUD2.as` and `HUD3.as`
    pub(crate) fn turn_needles(&mut self, glider: u8, speed: f64, height: f64, rng: &mut Rng) {
        let loadout = Loadout {
            glider,
            ..Loadout::default()
        };
        let reading = 200.0 * speed / loadout.speed_threshold();
        let kind = HudKind::for_glider(glider);
        let speed_frame = match kind {
            HudKind::None => return,
            HudKind::Basic if reading > 200.0 => 200.0 + rng.next_f64() * 3.0,
            HudKind::Basic => reading,
            HudKind::Altimeter => reading.min(208.0),
            HudKind::Digital => reading.min(225.0),
        };
        self.speed_frame = round(speed_frame).max(1.0) as u32;
        let full_scale = match kind {
            HudKind::Basic => 200.0,
            HudKind::Altimeter => 600.0,
            _ => return,
        };
        let altitude = round(full_scale * height / loadout.altimeter_scale());
        self.altitude_frame = altitude.clamp(1.0, full_scale) as u32;
    }
}

/// Control hints shown after the jump when the option is on (`main:389`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hint {
    /// `hint1`: tilting without a glider.
    Tilt,
    /// `hint2`: steering the glider.
    Glide,
    /// `hint3`: the rocket key.
    Rocket,
}

/// The hints for a loadout with their lengths in ticks, played one after the other. Lengths come
/// from the clip's stop frames, 138, 275 and 441.
pub fn hint_sequence(loadout: &Loadout) -> Vec<(Hint, u32)> {
    let first = if loadout.glider == 1 {
        Hint::Tilt
    } else {
        Hint::Glide
    };
    let mut hints = vec![(first, 137)];
    if loadout.rocket > 1 {
        hints.push((Hint::Rocket, 166));
    }
    hints
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn figures_are_formatted_like_the_original() {
        let mut gauges = Gauges::default();
        gauges.measure(54.5, 12.04, 99.4, 0.042);
        assert_eq!((gauges.speed, gauges.distance), (55, 99));
        assert_eq!(gauges.altitude, "12.0");
        // 0.042 * 99.5 = 4.179
        assert_eq!(gauges.resistance, "4%");
        gauges.measure(0.0, -0.01, -0.2, -0.3);
        assert_eq!(gauges.altitude, "0.0");
        assert_eq!((gauges.distance, gauges.resistance.as_str()), (0, "0%"));
    }

    #[test]
    fn needles_by_hand() {
        let mut rng = Rng::new(1);
        let mut gauges = Gauges::default();
        // 200 * 27.5 / 55 = 100; 200 * 15 / 60 = 50.
        gauges.turn_needles(2, 27.5, 15.0, &mut rng);
        assert_eq!((gauges.speed_frame, gauges.altitude_frame), (100, 50));
        gauges.turn_needles(2, 90.0, 90.0, &mut rng);
        assert!((200..=203).contains(&gauges.speed_frame));
        assert_eq!(gauges.altitude_frame, 200);
        // 600 * 250 / 500 = 300.
        gauges.turn_needles(3, 150.0, 250.0, &mut rng);
        assert_eq!((gauges.speed_frame, gauges.altitude_frame), (208, 300));
        gauges.turn_needles(4, 500.0, 0.0, &mut rng);
        assert_eq!(gauges.speed_frame, 225);
    }

    #[test]
    fn hints_follow_the_equipment() {
        let mut loadout = Loadout::default();
        assert_eq!(hint_sequence(&loadout), [(Hint::Tilt, 137)]);
        loadout.glider = 2;
        loadout.rocket = 2;
        let hints: Vec<Hint> = hint_sequence(&loadout).iter().map(|h| h.0).collect();
        assert_eq!(hints, [Hint::Glide, Hint::Rocket]);
    }
}
