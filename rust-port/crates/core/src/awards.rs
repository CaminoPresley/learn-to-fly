use crate::{
    math::round,
    stage::{Achievement, Stage},
};

/// The plaque on show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plaque {
    pub achievement: Achievement,
    /// 1 to 15 while sliding in, 15 while waiting for the click, 16 to 30 while leaving.
    pub frame: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum CashPanel {
    Hidden,
    Start,
    Counting,
    Holding(u32),
    Leaving { speed: f64 },
}

/// The achievement screen: one plaque at a time, each paid by a mouse click (`main:1060`).
/// Get it from [`Campaign::awards`](crate::Campaign::awards), draw it, call
/// [`tick`](Self::tick) once per frame, and pay through
/// [`Campaign::claim_award`](crate::Campaign::claim_award).
#[derive(Clone, Debug)]
pub struct AwardScreen {
    stage: Stage,
    pending: [bool; 4],
    plaque: Option<Plaque>,
    timer: u32,
    idle: bool,
    done: bool,
    panel: CashPanel,
    panel_y: f64,
    cash: f64,
    shown: f64,
    step: f64,
}

impl AwardScreen {
    const HIDDEN_Y: f64 = -50.0;
    const WAITING: u32 = 15;

    pub(crate) fn new(stage: Stage, pending: [bool; 4], cash: i64) -> Self {
        Self {
            stage,
            pending,
            plaque: None,
            timer: 40,
            idle: true,
            done: false,
            panel: CashPanel::Hidden,
            panel_y: Self::HIDDEN_Y,
            cash: cash as f64,
            shown: 0.0,
            step: 0.0,
        }
    }

    pub fn plaque(&self) -> Option<Plaque> {
        self.plaque
    }

    /// Dollars for the plaque on show.
    pub fn reward(&self) -> i64 {
        self.stage.reward()
    }

    /// Stage Y of the cash panel; off screen at -50.
    pub fn panel_y(&self) -> f64 {
        self.panel_y
    }

    /// The counting figure on the panel.
    pub fn shown_cash(&self) -> i64 {
        round(self.shown) as i64
    }

    /// Every plaque is paid and counted: fade out and go to the shop.
    pub fn is_done(&self) -> bool {
        self.done
    }

    /// A click takes the plaque once it has slid in.
    pub(crate) fn click(&mut self) -> Option<Achievement> {
        let plaque = self.plaque.as_mut().filter(|p| p.frame == Self::WAITING)?;
        plaque.frame += 1;
        let achievement = plaque.achievement;
        self.pending[achievement as usize] = false;
        self.timer = 4;
        self.cash += self.stage.reward() as f64;
        self.panel = CashPanel::Start;
        Some(achievement)
    }

    pub fn tick(&mut self) {
        self.move_panel();
        if let Some(plaque) = &mut self.plaque
            && plaque.frame != Self::WAITING
        {
            plaque.frame += 1;
            if plaque.frame >= 30 {
                self.plaque = None;
            }
        }
        if self.done {
            return;
        }
        if self.timer > 0 {
            self.timer -= 1;
        } else if self.idle {
            let next = Achievement::ALL
                .into_iter()
                .find(|a| self.pending[*a as usize]);
            if let Some(achievement) = next {
                self.plaque = Some(Plaque {
                    achievement,
                    frame: 1,
                });
                self.idle = false;
            } else {
                self.done = true;
            }
        }
    }

    fn move_panel(&mut self) {
        match &mut self.panel {
            CashPanel::Hidden => {}
            CashPanel::Start => {
                let reward = self.stage.reward() as f64;
                self.shown = self.cash - reward;
                self.step = reward / 25.0;
                self.panel_y = 6.0;
                self.panel = CashPanel::Counting;
            }
            CashPanel::Counting => {
                self.shown += self.step;
                if self.shown >= self.cash {
                    self.shown = self.cash;
                    self.idle = true;
                    self.panel = CashPanel::Holding(40);
                }
            }
            CashPanel::Holding(left) => {
                *left -= 1;
                if *left == 0 {
                    self.panel = CashPanel::Leaving { speed: 0.0 };
                }
            }
            CashPanel::Leaving { speed } => {
                *speed += 0.4;
                self.panel_y -= *speed;
                if self.panel_y <= Self::HIDDEN_Y {
                    self.panel_y = Self::HIDDEN_Y;
                    self.panel = CashPanel::Hidden;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pays_in_order_and_waits_for_clicks() {
        // Distance and speed earned.
        let mut screen = AwardScreen::new(Stage::Ft10, [true, false, true, false], 1000);
        let mut paid = Vec::new();
        let mut ticks = 0;
        while !screen.is_done() {
            screen.tick();
            ticks += 1;
            if ticks < 41 {
                assert_eq!(screen.plaque(), None);
            }
            if ticks == 45 {
                assert_eq!(screen.click(), None, "still sliding in");
            }
            if ticks > 60 {
                paid.extend(screen.click());
            }
            assert!(ticks < 1000);
        }
        assert_eq!(paid, [Achievement::Distance, Achievement::Speed]);
        assert_eq!(screen.shown_cash(), 1200);
    }

    #[test]
    fn nothing_moves_on_without_a_click() {
        let mut screen = AwardScreen::new(Stage::Ft5, [false, false, false, true], 0);
        for _ in 0..500 {
            screen.tick();
        }
        assert_eq!(
            screen.plaque(),
            Some(Plaque {
                achievement: Achievement::Duration,
                frame: 15
            })
        );
        assert!(!screen.is_done());
    }
}
