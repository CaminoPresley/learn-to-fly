//! The save and options files in the user's data folder.
use game_core::{Options, SaveGame};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    fs, io,
    io::Write as _,
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize)]
struct Versioned<T> {
    version: u32,
    data: T,
}

const VERSION: u32 = 1;

/// Answer to [`Storage::claim`].
#[derive(Debug)]
pub enum Claim {
    /// Keep the file open for as long as the game runs.
    Ours(fs::File),
    /// Another copy of the game is running.
    Taken,
    /// The folder is read-only or cannot lock files. Play anyway.
    Unavailable,
}

/// Where the game keeps its files.
#[derive(Clone, Debug)]
pub struct Storage {
    folder: PathBuf,
}

impl Storage {
    /// For example `~/Library/Application Support/learn-to-fly`. `None` without a home folder.
    pub fn for_user() -> Option<Self> {
        let folder = directories::ProjectDirs::from("", "", "learn-to-fly")?;
        Some(Self {
            folder: folder.data_dir().into(),
        })
    }

    /// Keeps a second copy of the game from writing over this one's save. The lock ends with the
    /// file handle, so also when the game crashes.
    pub fn claim(&self) -> Claim {
        let file = fs::create_dir_all(&self.folder).and_then(|()| {
            // Not emptied: Windows may refuse that while the other copy holds the lock.
            fs::OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(false)
                .open(self.folder.join("running.lock"))
        });
        match file {
            Ok(file) => match file.try_lock() {
                Ok(()) => Claim::Ours(file),
                Err(fs::TryLockError::WouldBlock) => Claim::Taken,
                Err(fs::TryLockError::Error(error)) => {
                    bevy::log::warn!("no lock on the save folder: {error}");
                    Claim::Unavailable
                }
            },
            Err(error) => {
                bevy::log::warn!("cannot write to {}: {error}", self.folder.display());
                Claim::Unavailable
            }
        }
    }

    pub fn load_game(&self) -> SaveGame {
        self.load("save.json")
    }

    pub fn load_options(&self) -> Options {
        self.load("options.json")
    }

    pub fn store_game(&self, save: &SaveGame) -> io::Result<()> {
        self.store("save.json", save)
    }

    pub fn store_options(&self, options: &Options) -> io::Result<()> {
        self.store("options.json", options)
    }

    /// The file's contents, or the default if there is none. A file that cannot be understood is
    /// renamed out of the way.
    fn load<T: DeserializeOwned + Default>(&self, name: &str) -> T {
        let path = self.folder.join(name);
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) => {
                if error.kind() != io::ErrorKind::NotFound {
                    bevy::log::warn!("cannot read {}: {error}", path.display());
                    set_aside(&path);
                }
                return T::default();
            }
        };
        match serde_json::from_slice::<Versioned<T>>(&bytes) {
            Ok(file) if file.version == VERSION => file.data,
            Ok(file) => {
                bevy::log::warn!("{} has unknown version {}", path.display(), file.version);
                set_aside(&path);
                T::default()
            }
            Err(error) => {
                bevy::log::warn!("{} is damaged: {error}", path.display());
                set_aside(&path);
                T::default()
            }
        }
    }

    /// Writes a new file next to the old one and swaps them, so a crash leaves one of the two.
    fn store<T: Serialize>(&self, name: &str, data: &T) -> io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        let text = serde_json::to_vec_pretty(&Versioned {
            version: VERSION,
            data,
        })?;
        let fresh = self.folder.join(format!("{name}.new"));
        let mut file = fs::File::create(&fresh)?;
        file.write_all(&text)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&fresh, self.folder.join(name))
    }
}

/// `save.json` becomes `save.json.damaged`, or `.damaged-2` and so on if that is taken.
fn set_aside(path: &Path) {
    let name = |n: u32| {
        let ending = if n == 1 {
            ".damaged".into()
        } else {
            format!(".damaged-{n}")
        };
        let mut name = path.as_os_str().to_owned();
        name.push(ending);
        PathBuf::from(name)
    };
    let free = (1..1000).map(name).find(|p| !p.exists());
    if let Some(free) = free
        && let Err(error) = fs::rename(path, &free)
    {
        bevy::log::warn!("cannot set {} aside: {error}", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn storage(name: &str) -> Storage {
        let folder = std::env::temp_dir().join(format!("ltf-{name}-{}", std::process::id()));
        fs::remove_dir_all(&folder).ok();
        Storage { folder }
    }

    #[test]
    fn comes_back_as_it_was_written() {
        let storage = storage("round-trip");
        assert_eq!(storage.load_game(), SaveGame::default());
        let mut save = SaveGame {
            day: 7,
            cash: 320,
            ..SaveGame::default()
        };
        save.loadout.glider = 3;
        storage.store_game(&save).unwrap();
        storage.store_game(&save).unwrap();
        assert_eq!(storage.load_game(), save);
        let options = Options {
            mute: true,
            ..Options::default()
        };
        storage.store_options(&options).unwrap();
        assert_eq!(storage.load_options(), options);
        assert_eq!(fs::read_dir(&storage.folder).unwrap().count(), 2);
        fs::remove_dir_all(&storage.folder).unwrap();
    }

    #[test]
    fn only_one_copy_gets_the_folder() {
        let storage = storage("claim");
        let first = storage.claim();
        assert!(matches!(first, Claim::Ours(_)));
        assert!(matches!(storage.claim(), Claim::Taken));
        drop(first);
        assert!(matches!(storage.claim(), Claim::Ours(_)));
        fs::remove_dir_all(&storage.folder).unwrap();
    }

    #[test]
    fn damaged_files_are_kept_aside() {
        let storage = storage("damaged");
        fs::create_dir_all(&storage.folder).unwrap();
        let path = storage.folder.join("save.json");
        let bad: [&[u8]; 4] = [
            b"",
            b"{\"version\":1,\"da",
            b"\xff\xfe\x00",
            b"{\"version\":99,\"data\":{}}",
        ];
        for (i, bytes) in bad.into_iter().enumerate() {
            fs::write(&path, bytes).unwrap();
            assert_eq!(storage.load_game(), SaveGame::default());
            assert!(!path.exists());
            assert_eq!(fs::read_dir(&storage.folder).unwrap().count(), i + 1);
        }
        assert_eq!(
            fs::read(storage.folder.join("save.json.damaged")).unwrap(),
            b""
        );
        fs::remove_dir_all(&storage.folder).unwrap();
    }
}
