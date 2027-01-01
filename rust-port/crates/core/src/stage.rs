use crate::save::lenient;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Stage {
    #[default]
    Ft5,
    Ft10,
    Ft20,
    Ft35,
    Ft50,
}

/// The four goals of a stage, in the order the award screen pays them (`main:1119`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Achievement {
    Distance,
    Altitude,
    Speed,
    Duration,
}

impl Achievement {
    pub const ALL: [Self; 4] = [Self::Distance, Self::Altitude, Self::Speed, Self::Duration];
}

impl Stage {
    pub const ALL: [Self; 5] = [Self::Ft5, Self::Ft10, Self::Ft20, Self::Ft35, Self::Ft50];

    /// 0 to 4; the original numbers stages from 1.
    pub fn index(self) -> usize {
        self as usize
    }

    /// The ramp height in the stage's name.
    pub fn feet(self) -> u32 {
        [5, 10, 20, 35, 50][self.index()]
    }

    /// Achievements needed, counted over all stages.
    pub fn unlock_count(self) -> usize {
        [0, 2, 6, 10, 16][self.index()]
    }

    /// Goal in feet, feet, mph or seconds.
    pub fn goal(self, achievement: Achievement) -> u32 {
        let goals = match achievement {
            Achievement::Distance => [40, 200, 650, 1500, 4000],
            Achievement::Altitude => [10, 25, 45, 100, 225],
            Achievement::Speed => [45, 70, 100, 150, 225],
            Achievement::Duration => [5, 8, 15, 25, 35],
        };
        goals[self.index()]
    }

    /// Dollars for each of the stage's achievements.
    pub fn reward(self) -> i64 {
        [25, 100, 500, 2000, 5000][self.index()]
    }

    /// Goal text as written on the stage select screen (`main:736`).
    pub fn goal_text(self, achievement: Achievement) -> String {
        let goal = self.goal(achievement);
        match achievement {
            Achievement::Distance => format!("Travel {goal} feet"),
            Achievement::Altitude => format!("Fly up to {goal} feet"),
            Achievement::Speed => format!("Reach {goal} mph"),
            Achievement::Duration => format!("Glide for {goal} seconds"),
        }
    }
}

/// Which achievements have been earned. Each pays once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "[[Flag; 4]; 5]")]
pub struct AchievementFlags([[bool; 4]; 5]);

/// One flag of a save. A damaged one counts as not earned and leaves the others alone.
#[derive(Deserialize)]
struct Flag(#[serde(deserialize_with = "lenient")] bool);

impl From<[[Flag; 4]; 5]> for AchievementFlags {
    fn from(flags: [[Flag; 4]; 5]) -> Self {
        Self(flags.map(|stage| stage.map(|flag| flag.0)))
    }
}

impl AchievementFlags {
    pub fn get(&self, stage: Stage, achievement: Achievement) -> bool {
        self.0[stage.index()][achievement as usize]
    }

    pub fn earn(&mut self, stage: Stage, achievement: Achievement) {
        self.0[stage.index()][achievement as usize] = true;
    }

    pub fn in_stage(&self, stage: Stage) -> usize {
        self.0[stage.index()].iter().filter(|e| **e).count()
    }

    pub fn total(&self) -> usize {
        Stage::ALL.iter().map(|s| self.in_stage(*s)).sum()
    }

    /// How many more achievements open the stage; 0 when it is open.
    pub fn missing_for(&self, stage: Stage) -> usize {
        stage.unlock_count().saturating_sub(self.total())
    }

    pub fn is_unlocked(&self, stage: Stage) -> bool {
        self.missing_for(stage) == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unlocks_count_achievements_from_every_stage() {
        let mut flags = AchievementFlags::default();
        assert!(flags.is_unlocked(Stage::Ft5));
        assert_eq!(flags.missing_for(Stage::Ft10), 2);
        flags.earn(Stage::Ft5, Achievement::Speed);
        flags.earn(Stage::Ft5, Achievement::Speed);
        assert_eq!(flags.missing_for(Stage::Ft10), 1);
        flags.earn(Stage::Ft50, Achievement::Distance);
        assert!(flags.is_unlocked(Stage::Ft10));
        assert_eq!(flags.missing_for(Stage::Ft50), 14);
        assert_eq!(flags.in_stage(Stage::Ft5), 1);
    }

    /// `main:68` to `main:117`
    #[test]
    fn unlocks_and_rewards_match_the_script() {
        assert_eq!(Stage::ALL.map(|s| s.unlock_count()), [0, 2, 6, 10, 16]);
        assert_eq!(Stage::ALL.map(|s| s.reward()), [25, 100, 500, 2000, 5000]);
    }

    #[test]
    fn goals_match_the_stage_table() {
        let row = |stage: Stage| Achievement::ALL.map(|a| stage.goal(a));
        assert_eq!(row(Stage::Ft5), [40, 10, 45, 5]);
        assert_eq!(row(Stage::Ft10), [200, 25, 70, 8]);
        assert_eq!(row(Stage::Ft20), [650, 45, 100, 15]);
        assert_eq!(row(Stage::Ft35), [1500, 100, 150, 25]);
        assert_eq!(row(Stage::Ft50), [4000, 225, 225, 35]);
        assert_eq!(
            Stage::Ft35.goal_text(Achievement::Duration),
            "Glide for 25 seconds"
        );
    }
}
