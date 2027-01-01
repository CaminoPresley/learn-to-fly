//! Sound cues from `assets/audio/`. See `cues.json` there for what each one is and when it plays.
use super::Game;
use bevy::{
    audio::{AudioPlugin, AudioSinkPlayback, PlaybackMode, Volume},
    ecs::system::SystemParam,
    prelude::*,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cue {
    /// Music of the title and the shop.
    Shop,
    /// Music of the flight.
    Beat,
    Intro,
    Outro,
    Slide,
    SlideLoop,
    Jump,
    Jet,
    Splash,
    Skip,
    Cash,
    Button,
    ButtonOver,
    Achievement,
    IcebergCrash,
}

impl Cue {
    const ALL: [Self; 15] = [
        Self::Shop,
        Self::Beat,
        Self::Intro,
        Self::Outro,
        Self::Slide,
        Self::SlideLoop,
        Self::Jump,
        Self::Jet,
        Self::Splash,
        Self::Skip,
        Self::Cash,
        Self::Button,
        Self::ButtonOver,
        Self::Achievement,
        Self::IcebergCrash,
    ];

    /// File, normal volume, and whether it loops.
    fn info(self) -> (&'static str, f32, bool) {
        match self {
            Self::Shop => ("shop", 1.0, true),
            Self::Beat => ("beat", 1.0, true),
            Self::Intro => ("intro", 1.0, false),
            Self::Outro => ("outro", 1.0, false),
            Self::Slide => ("slide3", 0.4, false),
            Self::SlideLoop => ("slide3_loop", 0.4, true),
            Self::Jump => ("jump", 0.65, false),
            Self::Jet => ("jet", 0.55, true),
            Self::Splash => ("splash", 0.9, false),
            Self::Skip => ("skip", 0.8, false),
            Self::Cash => ("Cash", 1.0, false),
            Self::Button => ("button", 1.0, false),
            Self::ButtonOver => ("button_over", 1.0, false),
            Self::Achievement => ("achievement", 1.0, false),
            Self::IcebergCrash => ("iceberg_crash", 1.0, false),
        }
    }
}

/// Overall levels. The options menu's mute is applied on top.
#[derive(Resource, Debug)]
pub struct Mixer {
    pub music: f32,
    pub sfx: f32,
    /// Holds everything that is playing, for the pause screen. What starts from then on is the
    /// pause screen's own and plays as usual.
    pub held: bool,
    /// Follows the options.
    muted: bool,
}

impl Default for Mixer {
    fn default() -> Self {
        Self {
            music: 0.8,
            sfx: 1.0,
            held: false,
            muted: false,
        }
    }
}

impl Mixer {
    fn level(&self, music: bool) -> f32 {
        match (self.muted, music) {
            (true, _) => 0.0,
            (_, true) => self.music,
            (_, false) => self.sfx,
        }
    }
}

/// A sound that is playing.
#[derive(Component)]
struct Voice {
    volume: f32,
    music: bool,
    /// Volume lost per second, for a fade out.
    fading: f32,
    held: bool,
    /// Started on the pause screen.
    unheld: bool,
}

impl Voice {
    fn fade(&mut self, seconds: f32) {
        self.fading = self.volume.max(0.01) / seconds;
    }
}

/// Plays sounds. Silent runs accept every call and do nothing.
#[derive(SystemParam)]
pub struct Sound<'w, 's> {
    commands: Commands<'w, 's>,
    bank: Option<Res<'w, Bank>>,
    mixer: Res<'w, Mixer>,
    voices: Query<'w, 's, (Entity, &'static mut Voice)>,
}

impl Sound<'_, '_> {
    /// Plays a cue once at its normal volume.
    pub fn play(&mut self, cue: Cue) {
        self.start(cue, cue.info().1);
    }

    /// Plays a cue once, at a volume from 0 to 1.
    pub fn play_at(&mut self, cue: Cue, volume: f32) {
        self.start(cue, volume);
    }

    /// Starts a cue, looping if it is a loop, and returns it for [`set_volume`](Self::set_volume)
    /// and [`stop`](Self::stop). `None` when silent.
    pub fn start(&mut self, cue: Cue, volume: f32) -> Option<Entity> {
        self.spawn(cue, volume, false)
    }

    pub fn set_volume(&mut self, voice: Option<Entity>, volume: f32) {
        if let Some((_, mut voice)) = voice.and_then(|v| self.voices.get_mut(v).ok()) {
            voice.volume = volume;
        }
    }

    /// Stops with a very short fade, so it does not click.
    pub fn stop(&mut self, voice: Option<Entity>) {
        self.fade(voice, 0.05);
    }

    /// Fades out over some seconds.
    pub fn fade(&mut self, voice: Option<Entity>, seconds: f32) {
        let Some(entity) = voice else { return };
        if let Ok((_, mut voice)) = self.voices.get_mut(entity) {
            voice.fade(seconds);
        } else {
            // Called for in this very tick, so not there yet. Nobody has heard it.
            self.commands.queue(move |world: &mut World| {
                if let Ok(voice) = world.get_entity_mut(entity) {
                    voice.despawn();
                }
            });
        }
    }

    /// Plays this music from the top, in place of what was playing.
    pub fn music(&mut self, cue: Cue) {
        self.fade_music(0.2);
        self.spawn(cue, cue.info().1, true);
    }

    pub fn stop_music(&mut self) {
        self.fade_music(0.05);
    }

    pub fn fade_music(&mut self, seconds: f32) {
        for (_, mut voice) in &mut self.voices {
            if voice.music {
                voice.fade(seconds);
            }
        }
    }

    /// Stops all sound effects and music, for leaving a screen at once.
    pub fn stop_all(&mut self) {
        for (_, mut voice) in &mut self.voices {
            voice.fade(0.1);
        }
    }

    fn spawn(&mut self, cue: Cue, volume: f32, music: bool) -> Option<Entity> {
        let bank = self.bank.as_ref()?;
        let looped = cue.info().2;
        let settings = PlaybackSettings {
            mode: if looped {
                PlaybackMode::Loop
            } else {
                PlaybackMode::Despawn
            },
            volume: Volume::Linear(volume * self.mixer.level(music)),
            ..default()
        };
        let voice = Voice {
            volume,
            music,
            fading: 0.0,
            held: false,
            unheld: self.mixer.held,
        };
        let player = AudioPlayer::new(bank.0[cue as usize].clone());
        Some(self.commands.spawn((player, settings, voice)).id())
    }
}

#[derive(Resource)]
struct Bank([Handle<AudioSource>; Cue::ALL.len()]);

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Mixer>();
    if app.is_plugin_added::<AudioPlugin>() {
        app.add_systems(PreStartup, load).add_systems(Last, mix);
    }
}

fn load(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(Bank(
        Cue::ALL.map(|cue| assets.load(format!("embedded://audio/{}.ogg", cue.info().0))),
    ));
}

fn mix(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut mixer: ResMut<Mixer>,
    game: Res<Game>,
    mut voices: Query<(Entity, &mut Voice, Option<&mut AudioSink>)>,
) {
    mixer.muted = game.options.mute;
    for (entity, mut voice, sink) in &mut voices {
        if voice.fading > 0.0 {
            voice.volume -= voice.fading * time.delta_secs();
            if voice.volume <= 0.0 {
                commands.entity(entity).despawn();
                continue;
            }
        }
        let Some(mut sink) = sink else { continue };
        sink.set_volume(Volume::Linear(voice.volume * mixer.level(voice.music)));
        let held = mixer.held && !voice.unheld;
        if voice.held != held {
            voice.held = held;
            if held {
                sink.pause();
            } else {
                sink.play();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::embedded::ASSETS;
    use bevy::{audio::Decodable, ecs::system::RunSystemOnce};

    #[test]
    fn cues_match_the_files() {
        let cues = ASSETS.iter().find(|a| a.0 == "audio/cues.json").unwrap().1;
        let cues: serde_json::Value = serde_json::from_slice(cues).unwrap();
        for (i, cue) in Cue::ALL.into_iter().enumerate() {
            assert_eq!(cue as usize, i);
            let (file, volume, looped) = cue.info();
            let entry = cues["cues"]
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["cue"] == file)
                .unwrap_or_else(|| panic!("{file} is not in cues.json"));
            assert_eq!(entry["volume"].as_f64().unwrap() as f32, volume);
            assert_eq!(entry["loop"].as_bool().unwrap(), looped, "{file}");
        }
    }

    fn world() -> World {
        let mut world = World::new();
        world.init_resource::<Mixer>();
        world.insert_resource(Bank(Cue::ALL.map(|_| Handle::default())));
        world
    }

    /// A tap on the rocket in the last tick of a flight.
    #[test]
    fn a_sound_can_be_stopped_in_the_tick_it_starts() {
        let mut world = world();
        let tap = |mut sound: Sound| {
            let jet = sound.start(Cue::Jet, 1.0);
            sound.stop(jet);
        };
        world.run_system_once(tap).unwrap();
        assert_eq!(world.query::<&Voice>().iter(&world).count(), 0);
    }

    #[test]
    fn the_pause_screen_is_not_held_by_its_own_pause() {
        let mut world = world();
        let start = |mut sound: Sound| sound.play(Cue::Button);
        world.run_system_once(start).unwrap();
        world.resource_mut::<Mixer>().held = true;
        world.run_system_once(start).unwrap();
        let mut voices: Vec<bool> = world
            .query::<&Voice>()
            .iter(&world)
            .map(|v| v.unheld)
            .collect();
        voices.sort_unstable();
        assert_eq!(voices, [false, true]);
    }

    #[test]
    fn every_cue_can_be_heard() {
        for cue in Cue::ALL {
            let (file, ..) = cue.info();
            let path = format!("audio/{file}.ogg");
            let bytes = ASSETS.iter().find(|a| a.0 == path).unwrap().1;
            let source = AudioSource {
                bytes: bytes.into(),
            };
            let loudest = source.decoder().map(f32::abs).fold(0.0, f32::max);
            assert!(loudest > 0.05, "{file} peaks at {loudest}");
        }
    }
}
