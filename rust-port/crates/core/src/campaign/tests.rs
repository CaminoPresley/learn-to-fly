use super::*;

/// A game past its first day, in the shop.
fn in_shop(cash: i64) -> Campaign {
    let mut save = SaveGame {
        day: 5,
        cash,
        ..SaveGame::default()
    };
    save.boards_read[0] = true;
    let mut campaign = Campaign::new(save);
    assert_eq!(campaign.play(), Screen::Shop);
    campaign.take_save();
    campaign
}

fn finished_flight(campaign: &mut Campaign) -> Flight {
    let mut rng = Rng::new(1);
    let mut flight = campaign.start_flight(&mut rng);
    while flight.result().is_none() {
        flight.tick(Default::default(), &mut rng);
    }
    flight
}

#[test]
fn buying() {
    let mut campaign = in_shop(100);
    assert_eq!(campaign.buy(Item::RampHeight, 2), Ok(10));
    assert_eq!(
        campaign.buy(Item::RampHeight, 2),
        Err(Refusal::NotAnUpgrade)
    );
    // Skipping to level 4 costs 50, not 30 + 50.
    assert_eq!(campaign.buy(Item::RampHeight, 4), Ok(50));
    assert_eq!(campaign.state().cash, 40);
    assert_eq!(campaign.state().loadout.ramp_height, 4);
    assert_eq!(
        campaign.buy(Item::Glider, 2),
        Err(Refusal::TooExpensive { price: 50 })
    );
    assert_eq!(
        campaign.quote(Item::RampHeight, 12),
        Err(Refusal::UnknownLevel)
    );
}

#[test]
fn fuel_needs_a_rocket() {
    let mut campaign = in_shop(300);
    assert_eq!(
        campaign.quote(Item::FuelCapacity, 2),
        Err(Refusal::NeedsRocket)
    );
    assert_eq!(campaign.buy(Item::Rocket, 2), Ok(250));
    // Exactly enough is enough.
    assert_eq!(campaign.buy(Item::FuelCapacity, 2), Ok(50));
    assert_eq!(campaign.state().cash, 0);
}

#[test]
fn new_game_skips_the_shop() {
    let mut campaign = Campaign::new(SaveGame::default());
    assert_eq!(campaign.play(), Screen::DayIntro);
    let options = Options::default();
    assert_eq!(
        campaign.begin_day(&options),
        DayStart::Board(InfoBoard::Welcome)
    );
    assert_eq!(campaign.state().day, 1);
    assert_eq!(
        campaign.dismiss_board(InfoBoard::Welcome, Dismiss::Key),
        None
    );
    assert!(campaign.state().can_continue());
    // Leaving before the first shop visit loses it all.
    assert_eq!(campaign.quit_to_menu(None), Screen::MainMenu);
    assert_eq!(campaign.play(), Screen::DayIntro);
    assert_eq!(campaign.state(), &SaveGame::default());
}

#[test]
fn purchases_are_saved_at_the_next_shop_visit() {
    let mut campaign = in_shop(100);
    assert!(!campaign.has_unsaved_purchases());
    campaign.buy(Item::Glider, 2).unwrap();
    assert!(campaign.has_unsaved_purchases());
    assert_eq!(campaign.take_save(), None);
    campaign.quit_to_menu(None);
    campaign.play();
    assert_eq!(campaign.state().cash, 100);
    assert_eq!(campaign.take_save().unwrap().loadout.glider, 1);
}

#[test]
fn payday() {
    let mut campaign = in_shop(100);
    assert_eq!(campaign.choose_stage(Stage::Ft10), Err(2));
    assert_eq!(campaign.choose_stage(Stage::Ft5), Ok(Screen::DayIntro));
    let mut unfinished = campaign.start_flight(&mut Rng::new(1));
    assert_eq!(campaign.collect(&mut unfinished), None);

    let mut flight = finished_flight(&mut campaign);
    let settlement = campaign.collect(&mut flight).unwrap();
    assert_eq!(settlement.earned, []);
    assert_eq!(settlement.next, Screen::Shop);
    assert_eq!(campaign.state().cash, 100 + settlement.payout);
    assert_eq!(campaign.collect(&mut flight), None);
    assert_eq!(campaign.take_save().unwrap(), *campaign.state());
}

/// A first ramp flight that earns something, just collected.
fn award_day() -> (Campaign, Settlement) {
    let mut save = in_shop(0).state().clone();
    save.loadout = crate::Loadout {
        ramp_height: 6,
        ramp_acceleration: 6,
        air_resistance: 6,
        glider: 2,
        ..Default::default()
    };
    let mut campaign = Campaign::new(save);
    campaign.play();
    campaign.take_save();
    let mut flight = finished_flight(&mut campaign);
    let settlement = campaign.collect(&mut flight).unwrap();
    assert_eq!(settlement.next, Screen::Achievements);
    (campaign, settlement)
}

#[test]
fn leaving_the_award_screen_loses_nothing() {
    let (mut campaign, settlement) = award_day();
    let total = settlement.payout + 25 * settlement.earned.len() as i64;
    // Closed before a single plaque was taken.
    let written = campaign.take_save().unwrap();
    assert_eq!(written.cash, total);
    let mut reopened = Campaign::new(written);
    assert_eq!(reopened.play(), Screen::Shop);
    assert_eq!(reopened.state().cash, total);

    // Back to the menu after one of them.
    let mut screen = campaign.awards();
    while campaign.claim_award(&mut screen).is_none() {
        screen.tick();
    }
    campaign.quit_to_menu(None);
    assert_eq!(campaign.play(), Screen::Shop);
    assert_eq!(campaign.state().cash, total);
    campaign.finish_awards();
    assert_eq!(campaign.state().cash, total);
}

#[test]
fn clearing_a_played_game_starts_afresh() {
    let (mut campaign, _) = award_day();
    campaign.take_save();
    campaign.clear_data();
    assert_eq!(campaign.take_save(), Some(SaveGame::default()));
    assert_eq!(campaign.play(), Screen::DayIntro);
    assert_eq!(campaign.state(), &SaveGame::default());
    let flight = campaign.start_flight(&mut Rng::new(1));
    assert_eq!(flight.setup().carried_speed, 0.0);
    assert_eq!(flight.setup().loadout, crate::Loadout::default());
}

#[test]
fn speed_carries_over_from_a_flight_left_through_the_menu() {
    let mut campaign = in_shop(0);
    let mut rng = Rng::new(1);
    let mut flight = campaign.start_flight(&mut rng);
    for _ in 0..20 {
        flight.tick(Default::default(), &mut rng);
    }
    assert!(flight.speed() > 5.0);
    campaign.quit_to_menu(Some(&flight));
    assert_eq!(campaign.play(), Screen::Shop);
    let next = campaign.start_flight(&mut rng);
    assert_eq!(next.setup().carried_speed, flight.speed());
}

#[test]
fn achievements_pay_once_through_the_award_screen() {
    let (mut campaign, settlement) = award_day();
    assert!(settlement.earned.contains(&Achievement::Speed));
    let mut screen = campaign.awards();
    while !screen.is_done() {
        screen.tick();
        campaign.claim_award(&mut screen);
    }
    let rewards = 25 * settlement.earned.len() as i64;
    assert_eq!(campaign.state().cash, settlement.payout + rewards);
    assert_eq!(campaign.finish_awards(), Screen::Shop);

    let mut flight = finished_flight(&mut campaign);
    assert_eq!(campaign.collect(&mut flight).unwrap().earned, []);
}

fn equipped(glider: u8, rocket: u8) -> Campaign {
    let mut save = in_shop(0).state().clone();
    save.loadout.glider = glider;
    save.loadout.rocket = rocket;
    let mut campaign = Campaign::new(save);
    campaign.play();
    campaign
}

#[test]
fn notices_follow_purchases() {
    let options = Options::default();
    assert_eq!(equipped(1, 1).begin_day(&options), DayStart::Sign);
    assert_eq!(
        equipped(1, 2).begin_day(&options),
        DayStart::Board(InfoBoard::Rocket)
    );
    let mut both = equipped(2, 2);
    assert_eq!(both.begin_day(&options), DayStart::Board(InfoBoard::Glider));
    assert_eq!(
        both.dismiss_board(InfoBoard::Glider, Dismiss::Mouse),
        Some(InfoBoard::Rocket)
    );
    // A key marks the wrong notice, so the rocket one returns.
    assert_eq!(both.dismiss_board(InfoBoard::Rocket, Dismiss::Key), None);
    assert_eq!(both.begin_day(&options), DayStart::Board(InfoBoard::Rocket));
    both.dismiss_board(InfoBoard::Rocket, Dismiss::Mouse);
    assert_eq!(both.begin_day(&options), DayStart::Sign);
}

#[test]
fn skipping_cutscenes() {
    let skip = Options {
        skip_cutscenes: true,
        ..Options::default()
    };
    assert_eq!(equipped(1, 1).begin_day(&skip), DayStart::Skip);
    assert_eq!(
        equipped(2, 1).begin_day(&skip),
        DayStart::Board(InfoBoard::Glider)
    );
    let silent = Options {
        show_controls: false,
        ..skip
    };
    assert_eq!(equipped(2, 2).begin_day(&silent), DayStart::Skip);
}

#[test]
fn a_game_begun_without_the_welcome_notice_is_kept() {
    let silent = Options {
        skip_cutscenes: true,
        show_controls: false,
        ..Options::default()
    };
    let mut campaign = Campaign::new(SaveGame::default());
    assert_eq!(campaign.play(), Screen::DayIntro);
    assert_eq!(campaign.begin_day(&silent), DayStart::Skip);
    let mut flight = finished_flight(&mut campaign);
    campaign.collect(&mut flight).unwrap();
    campaign.finish_awards();
    let saved = campaign.take_save().unwrap();
    assert!(saved.cash > 0 && !saved.boards_read[0]);

    let mut reopened = Campaign::new(saved.clone());
    assert_eq!(reopened.play(), Screen::Shop);
    assert_eq!(reopened.state(), &saved);
    // The notice is still there for a player who turns the hints back on.
    assert_eq!(
        reopened.begin_day(&Options::default()),
        DayStart::Board(InfoBoard::Welcome)
    );
}

#[test]
fn ending_and_after() {
    let mut campaign = in_shop(500);
    let flight = campaign.start_flight(&mut Rng::new(1));
    campaign.reach_ending();
    assert_eq!(campaign.state().cash, 10_500);

    // Closing the window before the ending plays leaves it to be reached again; after that, it is kept.
    assert_eq!(campaign.take_save(), None);
    campaign.show_ending();
    let written = campaign.take_save().unwrap();
    assert!(written.game_finished && written.keep_playing);
    assert_eq!(written.cash, 10_500);

    let mut to_menu = campaign.clone();
    let menu = to_menu.choose_ending(EndingChoice::MainMenu, &flight);
    assert_eq!(menu, Screen::MainMenu);
    assert_eq!(to_menu.take_save().unwrap(), written);
    assert_eq!(to_menu.play(), Screen::Shop);
    assert_eq!(to_menu.state(), &written);

    let shop = campaign.choose_ending(EndingChoice::Shop, &flight);
    assert_eq!(shop, Screen::Shop);
    let saved = campaign.take_save().unwrap();
    assert!(saved.game_finished && saved.keep_playing);
    assert_eq!(saved.cash, 10_500);
    let next = campaign.start_flight(&mut Rng::new(1));
    assert!(next.setup().keep_playing);
}

#[test]
fn ratings() {
    let days = [15, 16, 20, 21, 25, 26, 50, 51];
    assert_eq!(days.map(ending_rating), [5, 4, 4, 3, 3, 2, 2, 1]);
}

#[test]
fn damaged_levels_are_repaired() {
    let mut save = SaveGame::default();
    save.loadout.glider = 0;
    save.loadout.ramp_height = 99;
    let loadout = Campaign::new(save).state().loadout;
    assert_eq!((loadout.glider, loadout.ramp_height), (1, 11));
}

#[test]
fn nothing_is_paid_twice_or_lost() {
    let mut campaign = Campaign::new(SaveGame::default());
    campaign.unpaid = [true, true, false, false];
    let (mut first, mut second) = (campaign.awards(), campaign.awards());
    for _ in 0..60 {
        first.tick();
        second.tick();
    }
    assert!(campaign.claim_award(&mut first).is_some());
    assert_eq!(campaign.claim_award(&mut second), None);
    assert_eq!(campaign.state().cash, 25);
    // The altitude plaque was never clicked.
    campaign.finish_awards();
    assert_eq!(campaign.state().cash, 50);
    campaign.finish_awards();
    assert_eq!(campaign.state().cash, 50);

    campaign.reach_ending();
    campaign.reach_ending();
    assert_eq!(campaign.state().cash, 10_050);
}
