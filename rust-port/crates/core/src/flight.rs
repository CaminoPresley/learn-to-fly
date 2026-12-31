use crate::{
    PIXELS_PER_FOOT,
    hud::Gauges,
    math::{Vec2, round},
    ramp::Ramp,
    results::FlightResult,
    rng::Rng,
    save::Loadout,
    scenery::{Camera, Cloud, Clouds, Splash},
    stage::Stage,
};

/// Feet that finish the game (`main:419`).
pub const ENDING_DISTANCE: f64 = 6000.0;

const DEGREE: f64 = std::f64::consts::PI / 180.0;
/// How far ahead the slope is sampled.
const LOOK_AHEAD: f64 = 40.0;
const GRAVITY: f64 = 0.4;
const SPIN: f64 = 1.0;
const GLIDE_ADJUST: f64 = 0.05;
const BOUNCE_SPEED: f64 = 20.0;
const BOUNCE_ANGLES: std::ops::RangeInclusive<f64> = 75.0..=105.0;
const BOUNCE_FRICTION: f64 = 0.8;
const BOUNCE_POWER: f64 = -0.18;
const MAX_BOUNCE: f64 = -18.0;
const SEA_FRICTION: f64 = 0.91;
const SEA_GRAVITY: f64 = -0.9;
const SCENERY_WRAP: f64 = 2000.0;

/// Held controls: left or A, right or D, space.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Input {
    pub pitch_up: bool,
    pub pitch_down: bool,
    pub rocket: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Slide,
    Air,
    Water,
    /// Stopped. A click or key now takes the results.
    Finished,
}

/// Something that began on this tick. Volumes are percent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FlightEvent {
    /// First tick: start `slide3`. If [`Phase::Slide`] is still on after 3.15 s, switch to
    /// `slide3_loop`. Keep the volume at [`Flight::slide_volume`].
    SlideStarted,
    /// Left the ramp: stop the slide sound, play `jump`, start the flight music, and show the
    /// hints if the option is on.
    Jumped {
        volume: f64,
    },
    /// Start looping `jet`.
    RocketOn {
        volume: f64,
    },
    RocketOff,
    /// Skipped off the surface.
    Bounced,
    /// Went in for good.
    Splashed,
    /// Hide the HUD, bring up the results board and stop the music.
    Finished,
    /// Passed 6,000 ft. Stop the music and start the ending's fade; the penguin flies straight
    /// on without control underneath it. The rocket keeps burning if it was, as in the original.
    EndingReached,
}

/// What a flight starts from. [`Campaign::start_flight`](crate::Campaign::start_flight) fills
/// this in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlightSetup {
    pub stage: Stage,
    pub loadout: Loadout,
    pub game_finished: bool,
    pub keep_playing: bool,
    /// `_root.speed` is never reset between flights, so the last measured speed of the previous
    /// flight counts towards this one's top speed (`main:971`). It is normally under 1, except
    /// after the ending or a flight left through the menu.
    pub carried_speed: f64,
}

/// One flight. Positions are world pixels; add [`Camera::offset`] for the stage.
#[derive(Clone, Debug)]
pub struct Flight {
    setup: FlightSetup,
    ramp: Ramp,
    sea_y: f64,
    phase: Phase,
    ending: bool,
    started: bool,
    pub(crate) collected: bool,

    position: Vec2,
    /// Sprite rotation in degrees; 90 is level.
    rotation: f64,
    /// Ballistic velocity, `vx` and `vy`.
    velocity: Vec2,
    /// Heading `vdir`: radians on the ramp, degrees after the jump.
    heading: f64,
    /// Speed along the heading, `vmag`.
    thrust: f64,
    glide: f64,
    drag: f64,
    fuel: u32,
    fuel_frame: u32,
    rocket_on: bool,

    speed: f64,
    height: f64,
    distance: f64,
    duration: f64,
    max_altitude: f64,
    max_speed: f64,
    max_depth: f64,

    camera: Camera,
    clouds: Clouds,
    splash: Option<Splash>,
    sea_x: f64,
    wind_x: f64,
    wind_alpha: f64,
    sky_frame: u32,
    gauges: Gauges,
}

impl Flight {
    /// `main:833`
    pub fn new(setup: FlightSetup, rng: &mut Rng) -> Self {
        let ramp = Ramp::new(setup.stage);
        let sea_y = ramp.sea_y(setup.loadout.ramp_height_px());
        Self {
            ramp,
            sea_y,
            phase: Phase::Slide,
            ending: false,
            started: false,
            collected: false,
            position: Vec2::new(0.0, 200.0),
            rotation: 90.0,
            velocity: Vec2::default(),
            heading: 0.0,
            thrust: 5.0,
            glide: 0.0,
            drag: 0.0,
            fuel: setup.loadout.fuel_capacity(),
            fuel_frame: 1,
            rocket_on: false,
            speed: setup.carried_speed,
            height: (sea_y - 200.0) / PIXELS_PER_FOOT,
            distance: 0.0,
            duration: 9.5,
            max_altitude: 0.0,
            max_speed: 0.0,
            max_depth: 0.0,
            camera: Camera::default(),
            clouds: Clouds::new(sea_y, rng),
            splash: None,
            sea_x: ramp.segments()[0].x,
            wind_x: 0.0,
            wind_alpha: 0.0,
            sky_frame: 1,
            gauges: Gauges::default(),
            setup,
        }
    }

    /// Advances one frame (`main:964`). `rng` only moves clouds and the gauge needle.
    pub fn tick(&mut self, input: Input, rng: &mut Rng) -> Vec<FlightEvent> {
        let mut events = Vec::new();
        if !self.started {
            self.started = true;
            events.push(FlightEvent::SlideStarted);
        }
        if let Some(splash) = &mut self.splash {
            splash.frame = (splash.frame + 1).min(Splash::FRAMES);
        }
        self.wind_alpha = 100.0 * self.speed / 200.0;
        let old = self.position;
        self.height = self.height_now();
        self.sky_frame = (round(self.height * 0.75) - 50.0).max(1.0) as u32;
        self.max_speed = self.max_speed.max(self.speed);

        match self.phase {
            Phase::Slide => self.slide(&mut events),
            Phase::Air => {
                self.fly(input, &mut events);
                self.distance = self.distance_now();
                self.max_altitude = self.max_altitude.max(self.height);
            }
            Phase::Water => self.float(&mut events),
            Phase::Finished => {}
        }

        let motion = Vec2::new(self.position.x - old.x, self.position.y - old.y);
        let sea_on_screen = self.sea_y + self.camera.offset.y;
        self.clouds
            .recycle(self.screen_position(), motion, sea_on_screen, rng);
        if self.phase != Phase::Finished {
            self.speed = motion.x.hypot(motion.y);
            self.gauges
                .measure(self.speed, self.height, self.distance, self.drag);
        }
        self.gauges
            .turn_needles(self.setup.loadout.glider, self.speed, self.height, rng);

        self.camera.tick(self.position, self.sea_y);
        let moved = self.camera.velocity();
        for x in [&mut self.sea_x, &mut self.wind_x] {
            *x += moved.x;
            if *x < -SCENERY_WRAP {
                *x += SCENERY_WRAP;
            }
        }
        self.clouds.drift(moved);
        events
    }

    /// `getRamp`, `main:296`
    fn slide(&mut self, events: &mut Vec<FlightEvent>) {
        self.position.x += self.heading.cos() * self.thrust;
        let x = self.position.x;
        self.position.y = match self.ramp.segment_at(x) {
            Some(1) => self.ramp.surface_y(x).unwrap_or(self.position.y),
            _ => self.find_ground(x, self.position.y),
        };

        let ahead = x + LOOK_AHEAD;
        if self.ramp.segment_at(ahead).is_some() {
            let drop = self.find_ground(ahead, self.position.y) - self.position.y;
            self.heading = (drop / LOOK_AHEAD).atan();
            let push = if drop > 0.0 { drop } else { 20.0 };
            self.thrust += push * self.setup.loadout.slide();
            self.rotation = self.heading / DEGREE + 90.0;
        } else {
            self.velocity = Vec2::new(
                self.heading.cos() * self.thrust,
                self.heading.sin() * self.thrust,
            );
            self.heading = self.heading / DEGREE + self.setup.loadout.sink();
            self.phase = Phase::Air;
            events.push(FlightEvent::Jumped {
                volume: (self.speed / 2.0 - 15.0).clamp(0.0, 65.0),
            });
        }
    }

    /// Steps up or down half a pixel at a time until the hit test changes. It gives up after 251
    /// steps, so a very fast slide can be left up to a few pixels off the ground (`main:321`).
    fn find_ground(&self, x: f64, from: f64) -> f64 {
        let Some(surface) = self.ramp.surface_y(x) else {
            return from;
        };
        let inside = from >= surface;
        let step = if inside { -0.5 } else { 0.5 };
        let mut y = from;
        for _ in 0..251 {
            if (y >= surface) != inside {
                break;
            }
            y += step;
        }
        y
    }

    /// Glide along the heading blended with the ballistic velocity (`main:514`).
    fn advance(&mut self) {
        let (sin, cos) = (self.heading * DEGREE).sin_cos();
        self.position.x += cos * self.thrust * self.glide + self.velocity.x * (1.0 - self.glide);
        // Not a typo here: vy is added in full, whatever the glide (`main:517`).
        self.position.y += sin * self.thrust * self.glide + self.velocity.y;
    }

    /// `getAir`, `main:418`
    fn fly(&mut self, input: Input, events: &mut Vec<FlightEvent>) {
        let setup = self.setup;
        if self.distance >= ENDING_DISTANCE
            && !self.ending
            && !setup.game_finished
            && !setup.keep_playing
        {
            self.ending = true;
            events.push(FlightEvent::EndingReached);
        }
        if self.ending || (setup.game_finished && !setup.keep_playing) {
            self.advance();
            return;
        }

        self.duration += 0.02;
        self.steer(input, events);

        let friction = setup.loadout.air_friction();
        let threshold = setup.loadout.speed_threshold();
        self.drag = (setup.loadout.sink() - self.heading) / 90.0;
        if self.speed > threshold {
            self.drag += (self.speed - threshold) / threshold * 1.5;
        }
        self.thrust *= 1.0 - friction * self.drag * self.glide;
        self.thrust -= GRAVITY * self.drag;

        // Without a glider both speeds are 1000: this divides by zero and the infinity is then
        // cut to one step, which keeps the glide at 0.
        let (fall, glide) = setup.loadout.glide_speeds();
        let target = (self.thrust - fall) / (glide - fall) - self.glide;
        self.glide += target.clamp(-GLIDE_ADJUST, GLIDE_ADJUST);
        self.glide = self.glide.clamp(0.0, 1.0);

        self.velocity.y += GRAVITY;
        self.velocity.y *= 1.0 - 0.1 * self.glide;
        self.velocity.y *= 1.0 - friction / 15.0;
        self.velocity.x *= if self.velocity.x > self.thrust {
            1.0 - friction
        } else {
            1.0 - friction / 10.0
        };
        self.advance();

        self.height = self.height_now();
        if self.height <= 0.0 {
            self.touch_water(events);
        }
    }

    fn steer(&mut self, input: Input, events: &mut Vec<FlightEvent>) {
        let loadout = self.setup.loadout;
        // Slow flight turns faster.
        let turn = SPIN + (1.5 - 3.0 * self.thrust / loadout.speed_threshold()).max(0.0);
        if input.pitch_up && self.heading > -85.0 {
            self.rotation -= turn;
            self.heading -= turn;
        }
        if input.pitch_down && self.heading < 85.0 {
            self.rotation += turn;
            self.heading += turn;
        }
        if input.rocket && self.fuel > 0 {
            let left = f64::from(self.fuel) / f64::from(loadout.fuel_capacity());
            self.fuel_frame = (50.0 - round(left * 50.0 - 0.5)).max(1.0) as u32;
            if !self.rocket_on {
                self.rocket_on = true;
                events.push(FlightEvent::RocketOn {
                    volume: 40.0 + f64::from(loadout.rocket) * 15.0,
                });
            }
            let power = loadout.rocket_power();
            let (sin, cos) = (self.heading * DEGREE).sin_cos();
            self.thrust += power;
            self.velocity.x += cos * power;
            self.velocity.y += sin * power;
            self.fuel -= 1;
        } else {
            self.stop_rocket(events);
        }
    }

    fn stop_rocket(&mut self, events: &mut Vec<FlightEvent>) {
        if self.rocket_on {
            self.rocket_on = false;
            events.push(FlightEvent::RocketOff);
        }
    }

    /// `main:519`
    fn touch_water(&mut self, events: &mut Vec<FlightEvent>) {
        let width = 100.0 + self.speed / 3.0;
        let skips = self.speed >= BOUNCE_SPEED && BOUNCE_ANGLES.contains(&self.rotation);
        self.splash = Some(Splash {
            position: Vec2::new(self.position.x, self.sea_y),
            scale: Vec2::new(width, if skips { width } else { self.speed }),
            frame: 1,
        });
        if skips {
            self.position.y = self.sea_y;
            self.velocity.x *= BOUNCE_FRICTION;
            self.thrust *= BOUNCE_FRICTION;
            let lift = (self.velocity.x + self.thrust) / 2.0 * BOUNCE_POWER;
            self.velocity.y = lift.max(MAX_BOUNCE);
            self.rotation = 70.0;
            self.heading = -20.0;
            events.push(FlightEvent::Bounced);
        } else {
            self.stop_rocket(events);
            self.duration = round(self.duration - 0.5);
            // The original also works out a distance bonus here (`main:546`), but the frame loop
            // overwrites the distance straight afterwards.
            self.thrust *= 0.7;
            let (sin, cos) = (self.heading * DEGREE).sin_cos();
            let mix = |ballistic: f64, gliding: f64| {
                ballistic * (1.0 - self.glide) + gliding * self.thrust * self.glide
            };
            self.velocity = Vec2::new(mix(self.velocity.x, cos), mix(self.velocity.y, sin));
            self.phase = Phase::Water;
            events.push(FlightEvent::Splashed);
        }
    }

    /// `getSea`, `main:410`, and the finish check, `main:984`
    fn float(&mut self, events: &mut Vec<FlightEvent>) {
        self.velocity.x *= SEA_FRICTION;
        self.velocity.y = self.velocity.y * SEA_FRICTION + SEA_GRAVITY;
        self.position = self.position + self.velocity;
        self.rotation = self.velocity.y.atan2(self.velocity.x) / DEGREE + 90.0;

        // `height` is still the value from before this tick's move, so surfacing shows up one
        // tick late.
        self.max_depth = self.max_depth.min(self.height);
        self.distance = self.distance_now();
        if self.height >= 0.0 {
            self.position.y = self.sea_y;
            if self.velocity.x <= 0.7 {
                self.phase = Phase::Finished;
                events.push(FlightEvent::Finished);
            }
        }
    }

    fn height_now(&self) -> f64 {
        (self.sea_y - self.position.y) / PIXELS_PER_FOOT
    }

    fn distance_now(&self) -> f64 {
        (self.position.x - self.ramp.end_x()) / PIXELS_PER_FOOT
    }

    pub fn setup(&self) -> &FlightSetup {
        &self.setup
    }

    pub fn ramp(&self) -> &Ramp {
        &self.ramp
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// The 6,000 ft ending has begun.
    pub fn is_ending(&self) -> bool {
        self.ending
    }

    pub fn position(&self) -> Vec2 {
        self.position
    }

    pub fn screen_position(&self) -> Vec2 {
        self.position + self.camera.offset
    }

    /// Clockwise degrees for the player sprite; 0 is upright and 90 is flying level.
    pub fn rotation(&self) -> f64 {
        self.rotation
    }

    /// Steering direction in degrees below the horizon. On the ramp, its slope.
    pub fn heading(&self) -> f64 {
        if self.phase == Phase::Slide {
            self.heading / DEGREE
        } else {
            self.heading
        }
    }

    /// 0 when falling like a stone, 1 when fully carried by the glider.
    pub fn glide(&self) -> f64 {
        self.glide
    }

    /// Resistance as a fraction, as on the digital instruments. Negative while it helps.
    pub fn drag(&self) -> f64 {
        self.drag
    }

    /// Burning, so the flare shows and the jet sounds.
    pub fn rocket_on(&self) -> bool {
        self.rocket_on
    }

    pub fn fuel(&self) -> u32 {
        self.fuel
    }

    /// Frame of the fuel meter on the penguin's back: 1 is full, 50 empty. It only moves while
    /// burning. The meter is hidden without a rocket.
    pub fn fuel_frame(&self) -> u32 {
        self.fuel_frame
    }

    /// Pixels moved in the last tick, shown as mph.
    pub fn speed(&self) -> f64 {
        self.speed
    }

    /// Feet above the sea.
    pub fn height(&self) -> f64 {
        self.height
    }

    /// Feet from the end of the ramp.
    pub fn distance(&self) -> f64 {
        self.distance
    }

    pub fn max_altitude(&self) -> f64 {
        self.max_altitude
    }

    pub fn max_speed(&self) -> f64 {
        self.max_speed
    }

    /// Volume of the slide sound (`main:297`).
    pub fn slide_volume(&self) -> f64 {
        (self.speed / 2.0 + 40.0).min(100.0)
    }

    pub fn gauges(&self) -> &Gauges {
        &self.gauges
    }

    pub fn camera(&self) -> &Camera {
        &self.camera
    }

    pub fn clouds(&self) -> &[Cloud; 6] {
        &self.clouds.clouds
    }

    pub fn splash(&self) -> Option<&Splash> {
        self.splash.as_ref()
    }

    /// Sea level in world pixels.
    pub fn sea_y(&self) -> f64 {
        self.sea_y
    }

    /// Stage X of the sea strip's left edge. It wraps every 2000 px, so the strip must repeat
    /// with that period and reach 2640 px to the right.
    pub fn sea_x(&self) -> f64 {
        self.sea_x
    }

    /// The streaks behind the player: stage X (wrapping like the sea) and alpha in percent.
    /// Their Y is the player's.
    pub fn wind(&self) -> (f64, f64) {
        (self.wind_x, self.wind_alpha)
    }

    /// Frame of the sky colour ramp. It leaves frame 1 at 68 ft.
    pub fn sky_frame(&self) -> u32 {
        self.sky_frame
    }

    /// The figures the day is paid on, once the penguin has stopped.
    pub fn result(&self) -> Option<FlightResult> {
        (self.phase == Phase::Finished).then(|| FlightResult {
            stage: self.setup.stage,
            distance: self.distance,
            altitude: self.max_altitude,
            top_speed: self.max_speed,
            duration: self.duration,
            depth: round(self.max_depth.abs()),
        })
    }
}

#[cfg(test)]
mod tests;
