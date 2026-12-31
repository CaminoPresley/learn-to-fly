//! Plays the whole game through the public API, from a new save to the 6,000 ft ending.
//!
//! The bot holds a fixed climb and glide angle, much like a person would, and buys the cheapest
//! upgrade it can afford. It never looks ahead or tries a flight twice.
use game_core::*;

/// Angles in degrees below the horizon.
struct Plan {
    climb: f64,
    glide: f64,
}

/// Flies for one goal: high for altitude, diving for speed, flat for duration.
fn plan(goal: Achievement) -> Plan {
    let (climb, glide) = match goal {
        Achievement::Distance => (-20.0, 3.0),
        Achievement::Altitude => (-45.0, 3.0),
        Achievement::Speed => (-45.0, 45.0),
        Achievement::Duration => (-30.0, 0.0),
    };
    Plan { climb, glide }
}

fn steer(flight: &Flight, plan: &Plan) -> Input {
    if flight.phase() != Phase::Air {
        return Input::default();
    }
    let burning = flight.setup().loadout.rocket > 1 && flight.fuel() > 0;
    let target = if burning {
        plan.climb
    } else if flight.height() < 4.0 {
        // Level out to skip across the water.
        -1.0
    } else {
        plan.glide
    };
    Input {
        pitch_up: flight.heading() > target + 1.5,
        pitch_down: flight.heading() < target - 1.5,
        rocket: burning,
    }
}

/// The lowest open stage with something left to earn. All 16 goals of the first four stages are
/// needed to open the last one.
fn next_goal(save: &SaveGame) -> (Stage, Achievement) {
    for stage in Stage::ALL {
        if stage == Stage::Ft50 || !save.achievements.is_unlocked(stage) {
            continue;
        }
        let mut open = Achievement::ALL
            .into_iter()
            .filter(|a| !save.achievements.get(stage, *a));
        // Alternate between the open goals, or between the last one and a long flight for cash.
        match open.clone().count() {
            0 => {}
            1 if save.day % 2 == 1 => return (stage, Achievement::Distance),
            count => return (stage, open.nth(save.day as usize % count).unwrap()),
        }
    }
    (Stage::Ft50, Achievement::Distance)
}

fn go_shopping(campaign: &mut Campaign) {
    loop {
        let cheapest = Item::ALL
            .into_iter()
            .filter_map(|item| {
                let level = campaign.state().loadout.level(item) + 1;
                Some((campaign.quote(item, level).ok()?, item, level))
            })
            .min_by_key(|(price, ..)| *price);
        let Some((price, item, level)) = cheapest else {
            return;
        };
        assert_eq!(campaign.buy(item, level), Ok(price));
    }
}

struct Log {
    days: u32,
    stage_opened: [Option<u32>; 5],
}

fn play_through(seed: u64) -> Log {
    let options = Options::default();
    let mut rng = Rng::new(seed);
    let mut campaign = Campaign::new(SaveGame::default());
    let mut goal = Achievement::Distance;
    let mut flight = None;
    let mut log = Log {
        days: 0,
        stage_opened: [None; 5],
    };
    let mut screen = campaign.play();
    assert_eq!(screen, Screen::DayIntro);
    loop {
        assert!(campaign.state().day < 200, "the bot is stuck");
        screen = match screen {
            Screen::DayIntro => {
                let mut start = campaign.begin_day(&options);
                while let DayStart::Board(board) = start {
                    start = match campaign.dismiss_board(board, Dismiss::Mouse) {
                        Some(next) => DayStart::Board(next),
                        None => DayStart::Sign,
                    };
                }
                Screen::Flight
            }
            Screen::Flight => {
                let current = flight.insert(campaign.start_flight(&mut rng));
                let plan = plan(goal);
                let mut ticks = 0;
                while current.phase() != Phase::Finished {
                    ticks += 1;
                    assert!(ticks < 20_000, "the flight never ends");
                    let events = current.tick(steer(current, &plan), &mut rng);
                    if events.contains(&FlightEvent::EndingReached) {
                        campaign.reach_ending();
                        assert_eq!(
                            campaign.choose_ending(EndingChoice::Shop, current),
                            Screen::Shop
                        );
                        log.days = campaign.state().day;
                        return log;
                    }
                }
                let settlement = campaign.collect(current).unwrap();
                println!(
                    "day {:3} {:?} {goal:?}: {:5.0} ft, {:5.1} ft up, {:4.0} mph, ${} {:?}",
                    campaign.state().day,
                    settlement.result.stage,
                    settlement.result.distance,
                    settlement.result.altitude,
                    settlement.result.top_speed,
                    settlement.payout,
                    settlement.earned,
                );
                settlement.next
            }
            Screen::Achievements => {
                let mut awards = campaign.awards();
                let mut ticks = 0;
                while !awards.is_done() {
                    ticks += 1;
                    assert!(ticks < 2_000, "the awards never end");
                    awards.tick();
                    campaign.claim_award(&mut awards);
                }
                campaign.finish_awards()
            }
            Screen::Shop => {
                // Every visit survives closing and reopening the game.
                let saved = serde_json::to_string(&campaign.take_save().unwrap()).unwrap();
                let restored = serde_json::from_str(&saved).unwrap();
                assert_eq!(&restored, campaign.state());
                campaign = Campaign::new(restored);
                assert_eq!(campaign.play(), Screen::Shop);
                go_shopping(&mut campaign);
                campaign.leave_shop()
            }
            Screen::StageSelect => {
                let save = campaign.state();
                for stage in Stage::ALL {
                    if save.achievements.is_unlocked(stage) {
                        log.stage_opened[stage.index()].get_or_insert(save.day);
                    }
                }
                let stage;
                (stage, goal) = next_goal(save);
                campaign.choose_stage(stage).unwrap()
            }
            Screen::MainMenu => unreachable!(),
        };
    }
}

#[test]
fn a_plain_player_reaches_the_ending_in_a_believable_number_of_days() {
    let log = play_through(2009);
    println!(
        "ending on day {}, stages opened on {:?}",
        log.days, log.stage_opened
    );
    // The ending's own comments run from "15 days or fewer" to "more than 50".
    assert!((25..=50).contains(&log.days), "took {} days", log.days);
    let opened: Vec<u32> = log.stage_opened.iter().map(|day| day.unwrap()).collect();
    assert!(opened.is_sorted_by(|a, b| a < b), "{opened:?}");
    // The first ramp holds a player for a few days, not one and not twenty.
    assert!((4..=12).contains(&opened[1]), "{opened:?}");
}

#[test]
fn scenery_randomness_does_not_change_the_campaign() {
    let (a, b) = (play_through(1), play_through(2));
    assert_eq!((a.days, a.stage_opened), (b.days, b.stage_opened));
}
