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
fn saves_only_in_the_shop() {
    let mut campaign = in_shop(100);
    campaign.buy(Item::Glider, 2).unwrap();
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

#[test]
fn achievements_pay_once_through_the_award_screen() {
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
    let mut flight = finished_flight(&mut campaign);
    let settlement = campaign.collect(&mut flight).unwrap();
    assert_eq!(settlement.next, Screen::Achievements);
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
    // A game begun like this is never marked as begun.
    let mut campaign = Campaign::new(SaveGame::default());
    campaign.play();
    assert_eq!(campaign.begin_day(&silent), DayStart::Skip);
    assert!(!campaign.state().can_continue());
}

#[test]
fn ending_and_after() {
    let mut campaign = in_shop(500);
    let flight = campaign.start_flight(&mut Rng::new(1));
    campaign.reach_ending();
    assert_eq!(campaign.state().cash, 10_500);

    let mut to_menu = campaign.clone();
    let menu = to_menu.choose_ending(EndingChoice::MainMenu, &flight);
    assert_eq!(menu, Screen::MainMenu);
    to_menu.play();
    assert_eq!(to_menu.state().cash, 500);
    assert!(!to_menu.state().game_finished);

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
