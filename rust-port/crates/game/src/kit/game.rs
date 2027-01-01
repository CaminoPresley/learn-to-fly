//! The game in progress. Changes that the original would save are written to disk by themselves.
use super::{Scene, Storage, save::Trouble};
use crate::dev::Dev;
use bevy::prelude::*;
use game_core::{Campaign, Flight, Options, Rng, SaveGame};
use std::{
    io,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

#[derive(Resource)]
pub struct Game {
    pub campaign: Campaign,
    /// Written whenever they change. The original forgot them; this port remembers.
    pub options: Options,
    /// For anything random on screen.
    pub rng: Rng,
    /// The current or latest flight. The ending needs the one that led to it.
    pub flight: Option<Flight>,
}

impl Game {
    /// The last flight is on its way into the ending.
    pub fn is_ending(&self) -> bool {
        self.flight.as_ref().is_some_and(Flight::is_ending)
    }

    /// What going back to the menu costs during a flight.
    pub fn lost_with_the_flight(&self) -> &'static str {
        if self.campaign.has_unsaved_purchases() {
            "This flight will not count, and\ntoday's shopping will be undone."
        } else {
            "This flight will not count."
        }
    }
}

/// One file, and what still has to go into it.
struct File<T> {
    waiting: Option<T>,
    trouble: Option<Trouble>,
}

impl<T> File<T> {
    fn new(trouble: Option<Trouble>) -> Self {
        Self {
            waiting: None,
            trouble,
        }
    }

    fn is_untouchable(&self) -> bool {
        self.trouble.is_some_and(Trouble::is_untouchable)
    }

    fn write(&mut self, store: impl Fn(&T) -> io::Result<()>) -> io::Result<()> {
        if self.is_untouchable() {
            self.waiting = None;
        }
        if let Some(data) = &self.waiting {
            store(data)?;
            self.waiting = None;
        }
        Ok(())
    }
}

/// The player's files.
#[derive(Resource)]
pub struct Disk {
    /// `None` in demo runs.
    storage: Option<Storage>,
    save: File<SaveGame>,
    options: File<Options>,
    /// The options as they are on disk or on the way there.
    known_options: Options,
    /// When to try again after a failure.
    retry: Option<Duration>,
}

const RETRY_AFTER: Duration = Duration::from_secs(3);

impl Disk {
    fn new(storage: Option<Storage>) -> (Self, SaveGame, Options) {
        let (save, mut options) = storage
            .as_ref()
            .map(|s| (s.load_game(), s.load_options()))
            .unwrap_or_default();
        let known_options = options.data;
        if options.trouble.is_some() {
            // The file may have them off, and then the game must not go online by itself.
            options.data.auto_update = false;
        }
        let disk = Self {
            storage,
            save: File::new(save.trouble),
            options: File::new(options.trouble),
            known_options,
            retry: None,
        };
        (disk, save.data, options.data)
    }

    /// Takes over what has changed.
    fn collect(&mut self, game: &mut Game) {
        if let Some(save) = game.campaign.take_save() {
            self.save.waiting = Some(save);
            self.retry = None;
        }
        if game.options != self.known_options {
            self.known_options = game.options;
            self.options.waiting = Some(game.options);
            self.retry = None;
        }
    }

    /// Writes what is waiting; at the end of the game there is no next time, so it insists.
    fn write(&mut self, now: Duration, at_the_end: bool) {
        let waiting = self.save.waiting.is_some() || self.options.waiting.is_some();
        let too_early = self.retry.is_some_and(|retry| now < retry) && !at_the_end;
        if !waiting || too_early {
            return;
        }
        let Some(storage) = &self.storage else {
            (self.save.waiting, self.options.waiting) = (None, None);
            return;
        };
        for tries_left in (0..if at_the_end { 5 } else { 1 }).rev() {
            let save = self.save.write(|save| storage.store_game(save));
            let options = self.options.write(|options| storage.store_options(options));
            let Some(error) = save.and(options).err() else {
                self.retry = None;
                return;
            };
            if self.retry.is_none() {
                error!("could not save, will try again: {error}");
            }
            self.retry = Some(now + RETRY_AFTER);
            if tries_left > 0 {
                std::thread::sleep(Duration::from_millis(200));
            }
        }
    }

    /// The line under "Quit the game?" and "Back to the main menu?".
    pub fn status(&self) -> &'static str {
        if self.save.is_untouchable() || self.storage.is_none() {
            "This session is not being saved."
        } else if self.save.waiting.is_some() {
            "Your latest progress is not saved yet!"
        } else {
            "Your progress is saved."
        }
    }

    /// What the player should know without asking.
    pub fn warning(&self, scene: Scene) -> Option<&'static str> {
        if self.retry.is_some() {
            return Some(if self.save.waiting.is_some() {
                "Your progress could not be saved. Trying again..."
            } else {
                "Your options could not be saved. Trying again..."
            });
        }
        if scene != Scene::MainMenu {
            return None;
        }
        match (self.save.trouble, self.options.trouble) {
            (Some(Trouble::Newer), _) => Some(
                "Your save is from a newer version of the game. This session will not be saved.",
            ),
            (Some(Trouble::Unreadable), _) => Some(
                "Your save cannot be read. It is left alone, and this session will not be saved.",
            ),
            (Some(Trouble::SetAside), _) => {
                Some("Your save was damaged. It now lies beside the new one as save.json.damaged.")
            }
            (None, Some(trouble)) if trouble.is_untouchable() => {
                Some("Your options cannot be read. Changes to them will not be kept.")
            }
            (None, Some(_)) => {
                Some("Your options were damaged, so they start afresh. Automatic updates are off.")
            }
            (None, None) => None,
        }
    }
}

pub(super) fn plugin(app: &mut App) {
    let dev = app.world().resource::<Dev>();
    let (mut disk, mut save, mut options) = Disk::new(dev.storage());
    if let Some(demo) = dev.demo_save() {
        (save, options) = demo;
        disk.known_options = options;
    }
    let seed = match disk.storage {
        Some(_) => SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |t| t.as_nanos() as u64),
        None => 1,
    };
    app.insert_resource(disk)
        .insert_resource(Game {
            campaign: Campaign::new(save),
            options,
            rng: Rng::new(seed),
            flight: None,
        })
        .add_systems(Last, write_saves);
}

fn write_saves(
    mut game: ResMut<Game>,
    mut disk: ResMut<Disk>,
    time: Res<Time<Real>>,
    mut exits: MessageReader<AppExit>,
) {
    disk.collect(game.bypass_change_detection());
    disk.write(time.elapsed(), exits.read().count() > 0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn game() -> Game {
        Game {
            campaign: Campaign::new(SaveGame::default()),
            options: Options::default(),
            rng: Rng::new(1),
            flight: None,
        }
    }

    #[test]
    fn a_failed_write_is_tried_again() {
        let folder = std::env::temp_dir().join(format!("ltf-retry-{}", std::process::id()));
        fs::remove_dir_all(&folder).ok();
        // A file where the folder should be.
        fs::write(&folder, "").unwrap();
        let (mut disk, ..) = Disk::new(Some(Storage::at(folder.join("data"))));
        // Neither could it be read: on this system or another, start without trouble.
        disk.save.trouble = None;
        disk.options.trouble = None;
        let mut game = game();
        game.campaign.clear_data();
        game.options.mute = true;
        disk.collect(&mut game);
        disk.write(Duration::ZERO, false);
        assert_eq!(disk.status(), "Your latest progress is not saved yet!");
        assert!(disk.warning(Scene::Shop).is_some());

        fs::remove_file(&folder).unwrap();
        disk.collect(&mut game);
        disk.write(Duration::from_secs(1), false);
        assert!(disk.save.waiting.is_some(), "it waits a little first");
        disk.write(Duration::from_secs(3), false);
        assert_eq!(disk.status(), "Your progress is saved.");
        assert_eq!(disk.warning(Scene::Shop), None);
        let saved = Storage::at(folder.join("data"));
        assert!(saved.load_options().data.mute);
        assert!(folder.join("data/save.json").exists());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn leaving_the_game_does_not_wait_for_the_next_try() {
        let folder = std::env::temp_dir().join(format!("ltf-leave-{}", std::process::id()));
        let (mut disk, ..) = Disk::new(Some(Storage::at(&folder)));
        disk.options.waiting = Some(Options::default());
        disk.retry = Some(Duration::from_secs(99));
        disk.write(Duration::ZERO, true);
        assert!(folder.join("options.json").exists());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_save_from_a_newer_version_is_never_written_over() {
        let folder = std::env::temp_dir().join(format!("ltf-keep-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("save.json");
        fs::write(&path, r#"{"version":7,"data":{}}"#).unwrap();
        let (mut disk, ..) = Disk::new(Some(Storage::at(&folder)));
        let mut game = game();
        game.campaign.play();
        disk.collect(&mut game);
        disk.write(Duration::ZERO, false);
        disk.write(Duration::ZERO, true);
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            r#"{"version":7,"data":{}}"#
        );
        assert_eq!(disk.status(), "This session is not being saved.");
        assert!(disk.warning(Scene::MainMenu).unwrap().contains("newer"));
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn options_that_cannot_be_read_keep_the_game_offline() {
        let folder = std::env::temp_dir().join(format!("ltf-offline-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let load = || Disk::new(Some(Storage::at(&folder))).2;
        assert!(load().auto_update);
        fs::write(
            folder.join("options.json"),
            r#"{"version":7,"data":{"auto_update":false}}"#,
        )
        .unwrap();
        assert!(!load().auto_update);

        // A damaged file is replaced, and the new one says so for the next time.
        fs::write(folder.join("options.json"), r#"{"version":1,"da"#).unwrap();
        let (mut disk, _, options) = Disk::new(Some(Storage::at(&folder)));
        let mut game = game();
        game.options = options;
        disk.collect(&mut game);
        disk.write(Duration::ZERO, true);
        assert!(folder.join("options.json").exists());
        assert!(!load().auto_update);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn without_a_folder_it_does_not_claim_to_save() {
        let (disk, ..) = Disk::new(None);
        assert_eq!(disk.status(), "This session is not being saved.");
    }
}
