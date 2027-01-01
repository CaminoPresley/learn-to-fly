use crate::{
    awards::AwardScreen,
    flight::{Flight, FlightSetup},
    options::Options,
    results::FlightResult,
    rng::Rng,
    save::SaveGame,
    shop::{Item, Refusal},
    stage::{Achievement, Stage},
};

/// Cash for reaching the ending (`main:420`).
const ENDING_CASH: i64 = 10_000;

/// Where the player goes next. Move there under the snow fade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    MainMenu,
    Shop,
    StageSelect,
    /// Call [`Campaign::begin_day`] on entry.
    DayIntro,
    /// Call [`Campaign::start_flight`] on entry.
    Flight,
    /// Call [`Campaign::awards`] on entry.
    Achievements,
}

/// Notices shown in the day intro: how to play, then one each for the first glider and rocket.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InfoBoard {
    Welcome,
    Glider,
    Rocket,
}

/// How a notice was closed; see [`Campaign::dismiss_board`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dismiss {
    Mouse,
    Key,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DayStart {
    /// Cutscenes are skipped: go straight to the flight, without a fade.
    Skip,
    /// Show the notice, then the day sign.
    Board(InfoBoard),
    /// Play the day sign, then fade to the flight.
    Sign,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndingChoice {
    MainMenu,
    Shop,
}

/// Outcome of taking the results.
#[derive(Clone, Debug, PartialEq)]
pub struct Settlement {
    pub result: FlightResult,
    pub payout: i64,
    /// Newly earned, in the order they will be paid.
    pub earned: Vec<Achievement>,
    pub next: Screen,
}

/// The game between flights.
///
/// The original writes its save when the shop opens and when progress is cleared. This port also
/// writes it when a day is paid and when the ending is reached, so closing the game on the award
/// screen or under the ending loses nothing. [`take_save`](Self::take_save) hands over what to
/// write; call it after every method that takes `&mut self`. Play always reloads the last written
/// save, so leaving a flight through the menu loses that day.
#[derive(Clone, Debug)]
pub struct Campaign {
    state: SaveGame,
    stored: SaveGame,
    unwritten: bool,
    /// Earned but not yet paid (`_root.achdis` and friends).
    unpaid: [bool; 4],
    last_speed: f64,
}

impl Campaign {
    /// Starts at the main menu with the save from disk, or the default without one.
    pub fn new(mut stored: SaveGame) -> Self {
        stored.repair();
        Self {
            state: stored.clone(),
            stored,
            unwritten: false,
            unpaid: [false; 4],
            last_speed: 0.0,
        }
    }

    /// Current progress, including what is not written yet.
    pub fn state(&self) -> &SaveGame {
        &self.state
    }

    /// The save to write to disk, if it changed since the last call.
    pub fn take_save(&mut self) -> Option<SaveGame> {
        std::mem::take(&mut self.unwritten).then(|| self.stored.clone())
    }

    /// Stores the progress as it will be once everything owed is paid and the ending is over.
    fn save(&mut self) {
        self.stored = self.state.clone();
        let owed = self.unpaid.iter().filter(|unpaid| **unpaid).count() as i64;
        self.stored.cash += owed * self.state.stage.reward();
        self.stored.keep_playing = self.state.game_finished;
        self.unwritten = true;
    }

    fn open_shop(&mut self) -> Screen {
        self.save();
        Screen::Shop
    }

    /// The Play button (`titlescreen.as:23`).
    ///
    /// A new game goes straight to day 1 on the first ramp.
    pub fn play(&mut self) -> Screen {
        self.state = self.stored.clone();
        self.unpaid = [false; 4];
        if self.state.can_continue() {
            self.open_shop()
        } else {
            self.clear_data();
            Screen::DayIntro
        }
    }

    /// Yes on the clear data screen. The options are not touched.
    pub fn clear_data(&mut self) {
        self.state.reset();
        self.unpaid = [false; 4];
        self.last_speed = 0.0;
        self.save();
    }

    /// What a level would cost, or why it cannot be bought (`Board.as:84` and `Board.as:135`).
    pub fn quote(&self, item: Item, level: u8) -> Result<i64, Refusal> {
        if item == Item::FuelCapacity && self.state.loadout.rocket == 1 {
            return Err(Refusal::NeedsRocket);
        }
        if level <= self.state.loadout.level(item) {
            return Err(Refusal::NotAnUpgrade);
        }
        let price = item.price(level).ok_or(Refusal::UnknownLevel)?;
        if price > self.state.cash {
            return Err(Refusal::TooExpensive { price });
        }
        Ok(price)
    }

    pub fn buy(&mut self, item: Item, level: u8) -> Result<i64, Refusal> {
        let price = self.quote(item, level)?;
        self.state.cash -= price;
        *self.state.loadout.level_mut(item) = level;
        Ok(price)
    }

    /// Whether going back to the menu now would undo something bought in this visit.
    pub fn has_unsaved_purchases(&self) -> bool {
        self.state.loadout != self.stored.loadout
    }

    /// The Ready button. Nothing is written here, so purchases last only once the next shop
    /// visit has begun.
    pub fn leave_shop(&self) -> Screen {
        Screen::StageSelect
    }

    /// Picks the ramp, or says how many achievements are missing.
    pub fn choose_stage(&mut self, stage: Stage) -> Result<Screen, usize> {
        match self.state.achievements.missing_for(stage) {
            0 => {
                self.state.stage = stage;
                Ok(Screen::DayIntro)
            }
            missing => Err(missing),
        }
    }

    /// Entry to the day intro: counts the day and says what to show (`infoboard.as:3`).
    pub fn begin_day(&mut self, options: &Options) -> DayStart {
        self.state.day += 1;
        if options.skip_cutscenes && !options.show_controls {
            return DayStart::Skip;
        }
        let board = if self.state.boards_read[0] {
            self.glider_board().or_else(|| self.rocket_board())
        } else {
            Some(InfoBoard::Welcome)
        };
        match board {
            Some(board) => DayStart::Board(board),
            None if options.skip_cutscenes => DayStart::Skip,
            None => DayStart::Sign,
        }
    }

    fn glider_board(&self) -> Option<InfoBoard> {
        let unread = self.state.loadout.glider > 1 && !self.state.boards_read[1];
        unread.then_some(InfoBoard::Glider)
    }

    fn rocket_board(&self) -> Option<InfoBoard> {
        let unread = self.state.loadout.rocket > 1 && !self.state.boards_read[2];
        unread.then_some(InfoBoard::Rocket)
    }

    /// Closes a notice and returns the one behind it, if any; otherwise the day sign follows.
    ///
    /// Original bug, kept: a key press marks the welcome notice as read whichever one was open,
    /// so a glider or rocket notice closed that way is back the next day (`infoboard.as:66`).
    pub fn dismiss_board(&mut self, board: InfoBoard, how: Dismiss) -> Option<InfoBoard> {
        let read = match how {
            Dismiss::Mouse => board,
            Dismiss::Key => InfoBoard::Welcome,
        };
        self.state.boards_read[read as usize] = true;
        match board {
            // The clip only asks about the glider here (`infoboard.as:49`).
            InfoBoard::Welcome => self.glider_board(),
            InfoBoard::Glider => self.rocket_board(),
            InfoBoard::Rocket => None,
        }
    }

    pub fn start_flight(&mut self, rng: &mut Rng) -> Flight {
        self.unpaid = [false; 4];
        let setup = FlightSetup {
            stage: self.state.stage,
            loadout: self.state.loadout,
            game_finished: self.state.game_finished,
            keep_playing: self.state.keep_playing,
            carried_speed: self.last_speed,
        };
        Flight::new(setup, rng)
    }

    /// A click or key press once the flight has [finished](crate::Phase::Finished): pays the day
    /// and marks the achievements. `None` before that, and the second time.
    pub fn collect(&mut self, flight: &mut Flight) -> Option<Settlement> {
        let result = flight.result().filter(|_| !flight.collected)?;
        flight.collected = true;
        self.last_speed = flight.speed();
        let payout = result.payout();
        self.state.cash += payout;
        let earned: Vec<Achievement> = Achievement::ALL
            .into_iter()
            .filter(|a| !self.state.achievements.get(result.stage, *a) && result.meets(*a))
            .collect();
        for achievement in &earned {
            self.state.achievements.earn(result.stage, *achievement);
            self.unpaid[*achievement as usize] = true;
        }
        self.save();
        let next = if earned.is_empty() {
            Screen::Shop
        } else {
            Screen::Achievements
        };
        Some(Settlement {
            result,
            payout,
            earned,
            next,
        })
    }

    pub fn awards(&self) -> AwardScreen {
        AwardScreen::new(self.state.stage, self.unpaid, self.state.cash)
    }

    /// A mouse click on the award screen. Pays the plaque if it is ready to be taken.
    pub fn claim_award(&mut self, screen: &mut AwardScreen) -> Option<Achievement> {
        let achievement = screen.click()?;
        self.pay(achievement).then_some(achievement)
    }

    /// Pays an achievement once.
    fn pay(&mut self, achievement: Achievement) -> bool {
        let unpaid = std::mem::take(&mut self.unpaid[achievement as usize]);
        if unpaid {
            self.state.cash += self.state.stage.reward();
        }
        unpaid
    }

    /// Call when [`AwardScreen::is_done`]. Leaving early still pays everything that was earned.
    pub fn finish_awards(&mut self) -> Screen {
        for achievement in Achievement::ALL {
            self.pay(achievement);
        }
        self.open_shop()
    }

    /// Call on [`FlightEvent::EndingReached`](crate::FlightEvent::EndingReached). The ending
    /// follows after [`ENDING_FADE_TICKS`](crate::ENDING_FADE_TICKS). The day itself pays
    /// nothing. Nothing is saved before [`Self::show_ending`]: it plays only once, so closing the
    /// window in between must not count as having seen it.
    pub fn reach_ending(&mut self) {
        if self.state.game_finished {
            return;
        }
        self.state.cash += ENDING_CASH;
        self.state.game_finished = true;
    }

    /// Call when the ending begins to play. From here on, closing the window keeps it.
    pub fn show_ending(&mut self) {
        self.save();
    }

    /// The buttons under the ending. Both go on with the game.
    ///
    /// Original bug, fixed: only the shop wrote the save, so going to the main menu instead lost
    /// the ending, its $10,000 and that day.
    pub fn choose_ending(&mut self, choice: EndingChoice, flight: &Flight) -> Screen {
        self.last_speed = flight.speed();
        self.state.keep_playing = true;
        self.save();
        match choice {
            EndingChoice::MainMenu => Screen::MainMenu,
            EndingChoice::Shop => Screen::Shop,
        }
    }

    /// "Back to menu" in the options, from any screen. Pass the flight if there is one.
    pub fn quit_to_menu(&mut self, flight: Option<&Flight>) -> Screen {
        if let Some(flight) = flight {
            self.last_speed = flight.speed();
        }
        Screen::MainMenu
    }
}

/// Which of the five comments the ending gives for a number of days: 1 for the slowest, 5 for the
/// fastest (`gameoverboard.as:20`).
///
/// The board starts with slightly different thresholds and swaps to these within a second.
pub fn ending_rating(days: u32) -> u8 {
    match days {
        51.. => 1,
        26..=50 => 2,
        21..=25 => 3,
        16..=20 => 4,
        _ => 5,
    }
}

#[cfg(test)]
mod tests;
