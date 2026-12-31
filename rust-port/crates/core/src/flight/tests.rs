use super::*;

fn setup(stage: Stage, loadout: Loadout) -> FlightSetup {
    FlightSetup {
        stage,
        loadout,
        game_finished: false,
        keep_playing: false,
        carried_speed: 0.0,
    }
}

fn flight(loadout: Loadout) -> Flight {
    Flight::new(setup(Stage::Ft5, loadout), &mut Rng::new(1))
}

/// In the air, 1000 px above the sea and well past the ramp.
fn airborne(loadout: Loadout) -> Flight {
    let mut flight = flight(loadout);
    flight.phase = Phase::Air;
    flight.position = Vec2::new(5000.0, flight.sea_y - 1000.0);
    flight.distance = flight.distance_now();
    flight
}

fn tick(flight: &mut Flight, input: Input) -> Vec<FlightEvent> {
    flight.started = true;
    flight.tick(input, &mut Rng::new(1))
}

#[track_caller]
fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-5,
        "{actual} should be {expected}"
    );
}

#[test]
fn first_slide_tick() {
    let mut flight = flight(Loadout::default());
    let events = flight.tick(Input::default(), &mut Rng::new(1));
    assert_eq!(events, [FlightEvent::SlideStarted]);
    // X moves by the starting speed of 5. The ground there is 201.3, met at 201.5 in half
    // pixel steps; 40 px on it is 205.3, met at 205.5. The drop of 4 adds 4 * 0.015.
    assert_eq!(flight.position(), Vec2::new(5.0, 201.5));
    close(flight.thrust, 5.06);
    close(flight.heading(), 5.710593); // atan(4 / 40)
    close(flight.speed(), 5.220153); // hypot(5, 1.5)
}

#[test]
fn slope_accelerates_by_forty_times_slide() {
    let mut flight = flight(Loadout {
        ramp_acceleration: 3,
        ..Loadout::default()
    });
    flight.position = Vec2::new(150.0, 295.0);
    flight.heading = std::f64::consts::FRAC_PI_4;
    flight.thrust = 10.0;
    tick(&mut flight, Input::default());
    close(flight.position().x, 157.071068);
    close(flight.position().y, 233.0 + 157.071068 - 88.0);
    close(flight.thrust, 10.0 + 40.0 * 0.04);
    close(flight.rotation(), 135.0);
}

#[test]
fn lip_adds_the_flat_rate() {
    let mut flight = flight(Loadout::default());
    let x = flight.ramp.end_x() - 100.0;
    flight.position = Vec2::new(x, flight.ramp.surface_y(x).unwrap());
    flight.heading = 0.0;
    tick(&mut flight, Input::default());
    // Uphill: 20 * 0.015 whatever the slope.
    close(flight.thrust, 5.3);
    assert!((-16.0..-14.0).contains(&flight.heading()));
}

#[test]
fn jump_happens_forty_pixels_early() {
    let mut flight = flight(Loadout {
        glider: 2,
        ..Loadout::default()
    });
    let end = flight.ramp.end_x();
    flight.position = Vec2::new(end - 61.5, 520.0);
    flight.heading = (-15.0f64).to_radians();
    flight.thrust = 20.0;
    flight.speed = 80.0;
    assert_eq!(tick(&mut flight, Input::default()), []);
    assert_eq!(flight.phase(), Phase::Slide);

    flight.position.x = end - 60.0;
    flight.heading = (-15.0f64).to_radians();
    flight.thrust = 20.0;
    flight.speed = 80.0;
    // 80 / 2 - 15 = 25
    let events = tick(&mut flight, Input::default());
    assert_eq!(events, [FlightEvent::Jumped { volume: 25.0 }]);
    assert_eq!(flight.phase(), Phase::Air);
    close(flight.velocity.x, 19.318517); // 20 cos 15
    close(flight.velocity.y, -5.176381); // -20 sin 15
    close(flight.heading(), -15.0 + 4.763642); // plus atan(1 / 12)
}

#[test]
fn ground_search_gives_up_after_251_steps() {
    let flight = flight(Loadout::default());
    let ground = flight.ramp.surface_y(0.0).unwrap();
    assert_eq!(
        flight.find_ground(0.0, ground - 200.0),
        ground - 200.0 + 125.5
    );
    assert_eq!(
        flight.find_ground(0.0, ground + 200.0),
        ground + 200.0 - 125.5
    );
}

#[test]
fn falling_without_a_glider() {
    let mut flight = airborne(Loadout::default());
    let start = flight.position;
    flight.velocity = Vec2::new(20.0, -3.0);
    flight.thrust = 20.0;
    flight.heading = -10.0;
    tick(&mut flight, Input::default());
    // drag = 10 / 90; thrust = 20 - 0.4 * 0.11111
    close(flight.drag, 0.111111);
    close(flight.thrust, 19.955556);
    assert_eq!(flight.glide(), 0.0);
    // vx is above the thrust, so it takes the full friction: 20 * 0.935.
    close(flight.position.x - start.x, 18.7);
    // (-3 + 0.4) * (1 - 0.065 / 15)
    close(flight.position.y - start.y, -2.588733);
    close(flight.duration, 9.52);
    close(flight.height(), 20.0 + 2.588733 / 50.0);
}

#[test]
fn gliding() {
    let mut flight = airborne(Loadout {
        glider: 2,
        ..Loadout::default()
    });
    let start = flight.position;
    flight.velocity = Vec2::new(10.0, 1.0);
    flight.thrust = 20.0;
    flight.glide = 0.5;
    flight.heading = 30.0;
    flight.speed = 66.0;
    tick(&mut flight, Input::default());
    // (4.763642 - 30) / 90 = -0.280404, plus 1.5 * (66 - 55) / 55 = 0.3.
    close(flight.drag, 0.019596);
    // 20 * (1 - 0.065 * 0.019596 * 0.5) - 0.4 * 0.019596
    close(flight.thrust, 19.979425);
    // The target is far above 1, so glide moves one step.
    close(flight.glide(), 0.55);
    // vy = 1.4 * (1 - 0.055) * 0.995667 = 1.317267; vx = 10 * 0.9935 = 9.935
    // dx = cos 30 * 19.979425 * 0.55 + 9.935 * 0.45
    close(flight.position.x - start.x, 13.987229);
    // dy = sin 30 * 19.979425 * 0.55 + 1.317267
    close(flight.position.y - start.y, 6.811609);
}

#[test]
fn turns_are_wider_when_slow_and_can_pass_the_limit() {
    let mut flight = airborne(Loadout::default());
    let up = Input {
        pitch_up: true,
        ..Input::default()
    };
    flight.thrust = 10.0;
    tick(&mut flight, up);
    // 1 + 1.5 - 3 * 10 / 50
    close(flight.heading(), -1.9);
    close(flight.rotation(), 88.1);
    flight.thrust = 100.0;
    flight.heading = -84.5;
    tick(&mut flight, up);
    close(flight.heading(), -85.5);
    tick(&mut flight, up);
    close(flight.heading(), -85.5);

    let both = Input {
        pitch_down: true,
        ..up
    };
    flight.heading = 0.0;
    tick(&mut flight, both);
    close(flight.heading(), 0.0);
}

#[test]
fn rocket_burns_until_empty() {
    let mut flight = airborne(Loadout {
        rocket: 3,
        ..Loadout::default()
    });
    flight.fuel = 2;
    flight.thrust = 10.0;
    let burn = Input {
        rocket: true,
        ..Input::default()
    };
    // 40 + 3 * 15
    let events = tick(&mut flight, burn);
    assert_eq!(events, [FlightEvent::RocketOn { volume: 85.0 }]);
    close(flight.thrust, 10.9);
    // 50 - round(2 / 30 * 50 - 0.5) = 50 - 3
    assert_eq!((flight.fuel(), flight.fuel_frame()), (1, 47));
    assert_eq!(tick(&mut flight, burn), []);
    assert!(flight.rocket_on());
    assert_eq!(tick(&mut flight, burn), [FlightEvent::RocketOff]);
    assert!(!flight.rocket_on());
}

/// Just above the water and about to touch it.
fn landing(speed: f64, rotation: f64) -> Flight {
    let mut flight = airborne(Loadout::default());
    flight.position.y = flight.sea_y - 1.0;
    flight.velocity = Vec2::new(30.0, 10.0);
    flight.thrust = 30.0;
    flight.speed = speed;
    flight.rotation = rotation;
    flight.heading = 0.0;
    flight
}

#[test]
fn flat_and_fast_bounces() {
    let mut flight = landing(20.0, 75.0);
    assert_eq!(tick(&mut flight, Input::default()), [FlightEvent::Bounced]);
    assert_eq!(flight.phase(), Phase::Air);
    assert_eq!(flight.position.y, flight.sea_y);
    // No drag at heading 0. vx = 30 * 0.9935 * 0.8 = 23.844, thrust = 30 * 0.8 = 24.
    close(flight.velocity.x, 23.844);
    close(flight.velocity.y, -0.18 * (23.844 + 24.0) / 2.0);
    assert_eq!((flight.rotation(), flight.heading()), (70.0, -20.0));
    let splash = flight.splash().unwrap();
    close(splash.scale.x, 100.0 + 20.0 / 3.0);
    assert_eq!(splash.scale.x, splash.scale.y);

    let mut fast = landing(300.0, 90.0);
    fast.velocity.x = 300.0;
    fast.thrust = 300.0;
    tick(&mut fast, Input::default());
    assert_eq!(fast.velocity.y, -18.0);
}

#[test]
fn slow_or_steep_goes_in() {
    for (speed, rotation) in [(19.9, 90.0), (50.0, 74.9), (50.0, 105.1)] {
        let mut flight = landing(speed, rotation);
        let events = tick(&mut flight, Input::default());
        assert_eq!(events, [FlightEvent::Splashed], "{speed} at {rotation}");
        assert_eq!(flight.splash().unwrap().scale.y, speed);
        // 9.52 - 0.5 rounds to 9.
        assert_eq!(flight.duration, 9.0);
        assert_eq!(flight.result(), None);
    }
}

#[test]
fn landing_puts_the_rocket_out_first() {
    let mut flight = landing(10.0, 90.0);
    flight.setup.loadout.rocket = 2;
    flight.rocket_on = true;
    let burn = Input {
        rocket: true,
        ..Input::default()
    };
    let events = tick(&mut flight, burn);
    assert_eq!(events, [FlightEvent::RocketOff, FlightEvent::Splashed]);
    assert!(!flight.rocket_on());
}

#[test]
fn the_sea_wraps_and_the_sky_darkens() {
    let mut flight = airborne(Loadout::default());
    flight.camera.offset = Vec2::new(220.0 - flight.position.x, 200.0 - flight.position.y);
    flight.velocity.x = 40.0;
    flight.sea_x = -1999.0;
    tick(&mut flight, Input::default());
    assert!((-10.0..0.0).contains(&flight.sea_x()), "{}", flight.sea_x());

    for (feet, frame) in [(0.0, 1), (68.0, 1), (70.0, 3), (100.0, 25)] {
        flight.position.y = flight.sea_y - feet * PIXELS_PER_FOOT;
        tick(&mut flight, Input::default());
        assert_eq!(flight.sky_frame(), frame, "{feet} ft");
    }
}

#[test]
fn landing_mixes_glide_into_the_water_speed() {
    let mut flight = landing(10.0, 90.0);
    flight.glide = 0.25;
    flight.touch_water(&mut Vec::new());
    // thrust 21; vx = 30 * 0.75 + 21 * 0.25; vy = 10 * 0.75
    close(flight.velocity.x, 27.75);
    close(flight.velocity.y, 7.5);
}

#[test]
fn water_stops_the_penguin_at_the_surface() {
    let mut flight = airborne(Loadout::default());
    flight.phase = Phase::Water;
    flight.position.y = flight.sea_y + 10.0;
    flight.velocity = Vec2::new(0.7, 5.0);
    assert_eq!(tick(&mut flight, Input::default()), []);
    close(flight.velocity.x, 0.637);
    close(flight.velocity.y, 3.65); // 5 * 0.91 - 0.9
    let mut ticks = 1;
    while flight.phase() == Phase::Water {
        tick(&mut flight, Input::default());
        ticks += 1;
    }
    assert!(ticks > 5);
    assert_eq!(flight.position.y, flight.sea_y);
    assert_eq!(flight.result().unwrap().depth, 0.0); // 10 to 19 px is under half a foot
    let (speed, gauges) = (flight.speed(), flight.gauges().clone());
    tick(&mut flight, Input::default());
    assert_eq!(flight.speed(), speed);
    assert_eq!(flight.gauges(), &gauges);
}

#[test]
fn ending_starts_the_tick_after_six_thousand_feet() {
    let near = |finished: bool| {
        let mut flight = airborne(Loadout::default());
        flight.setup.game_finished = finished;
        flight.setup.keep_playing = finished;
        flight.position.x = flight.ramp.end_x() + 6000.0 * 50.0 - 10.0;
        flight.distance = flight.distance_now();
        flight.velocity.x = 20.0;
        flight
    };
    let mut flight = near(false);
    let left = Input {
        pitch_up: true,
        ..Input::default()
    };
    assert_eq!(tick(&mut flight, Input::default()), []);
    assert!(flight.distance() > 6000.0);
    assert_eq!(tick(&mut flight, left), [FlightEvent::EndingReached]);
    // From here nothing but the last velocity counts.
    let (velocity, start) = (flight.velocity, flight.position);
    assert_eq!(tick(&mut flight, left), []);
    assert_eq!(flight.position, start + velocity);
    assert_eq!(flight.velocity, velocity);

    let mut again = near(true);
    for _ in 0..3 {
        assert_eq!(tick(&mut again, Input::default()), []);
    }
}

#[test]
fn ending_starts_at_exactly_six_thousand_feet() {
    for (distance, expected) in [(5999.999, None), (6000.0, Some(FlightEvent::EndingReached))] {
        let mut flight = airborne(Loadout::default());
        flight.distance = distance;
        assert_eq!(
            tick(&mut flight, Input::default()).first(),
            expected.as_ref()
        );
    }
}

#[test]
fn speed_left_over_from_the_last_flight_counts() {
    let mut start = setup(Stage::Ft5, Loadout::default());
    start.carried_speed = 180.0;
    let mut flight = Flight::new(start, &mut Rng::new(1));
    flight.tick(Input::default(), &mut Rng::new(1));
    assert_eq!(flight.max_speed(), 180.0);
    assert!(flight.speed() < 6.0);
}

#[test]
fn first_day_untouched_controls() {
    let mut flight = flight(Loadout::default());
    let mut rng = Rng::new(1);
    let mut events = Vec::new();
    let mut ticks = 0;
    while flight.phase() != Phase::Finished {
        events.extend(flight.tick(Input::default(), &mut rng));
        ticks += 1;
        assert!(ticks < 600);
    }
    assert!(matches!(events[0], FlightEvent::SlideStarted));
    assert!(matches!(events[1], FlightEvent::Jumped { .. }));
    assert_eq!(events[events.len() - 2], FlightEvent::Splashed);
    assert_eq!(events[events.len() - 1], FlightEvent::Finished);
    let result = flight.result().unwrap();
    // Short of every first goal, but not by an order of magnitude.
    assert!((15.0..40.0).contains(&result.distance));
    assert!((10..40).contains(&result.payout()));
    // The camera kept up.
    assert!((0.0..640.0).contains(&flight.screen_position().x));
    assert!((0.0..480.0).contains(&flight.screen_position().y));
}
