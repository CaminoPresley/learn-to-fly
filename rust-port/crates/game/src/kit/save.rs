//! The save and options files in the user's data folder.
use game_core::{Options, SaveGame};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    fs, io,
    io::Write as _,
    path::{Path, PathBuf},
    time::Duration,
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

/// Why a file could not be used at the start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// It made no sense, and lies next to the new one as `*.damaged`.
    SetAside,
    /// A newer version of the game wrote it.
    Newer,
    /// It is there, but the system does not let the game read it or move it.
    Unreadable,
}

impl Trouble {
    /// The file may be as good as new, so this session must not write over it.
    pub fn is_untouchable(self) -> bool {
        self != Self::SetAside
    }
}

/// The contents of a file, or a fresh start.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Loaded<T> {
    pub data: T,
    pub trouble: Option<Trouble>,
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

    pub fn at(folder: impl Into<PathBuf>) -> Self {
        Self {
            folder: folder.into(),
        }
    }

    pub fn folder(&self) -> &Path {
        &self.folder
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

    pub fn load_game(&self) -> Loaded<SaveGame> {
        self.load("save.json", |data| serde_json::from_value(data).ok())
    }

    pub fn load_options(&self) -> Loaded<Options> {
        self.load("options.json", |data| Some(read_options(data)))
    }

    pub fn store_game(&self, save: &SaveGame) -> io::Result<()> {
        self.store("save.json", save)
    }

    pub fn store_options(&self, options: &Options) -> io::Result<()> {
        self.store("options.json", options)
    }

    /// The file's contents, or the default if there is none.
    fn load<T: Default>(&self, name: &str, parse: impl Fn(Value) -> Option<T>) -> Loaded<T> {
        let path = self.folder.join(name);
        let start_afresh = |trouble| {
            bevy::log::warn!("{} is not used: {trouble:?}", path.display());
            Loaded {
                data: T::default(),
                trouble: Some(trouble),
            }
        };
        let bytes = match read_patiently(&path) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => return Loaded::default(),
            Err(error) => {
                bevy::log::warn!("cannot read {}: {error}", path.display());
                return start_afresh(Trouble::Unreadable);
            }
        };
        let file = serde_json::from_slice::<Versioned<Value>>(&bytes).ok();
        if file.as_ref().is_some_and(|file| file.version > VERSION) {
            return start_afresh(Trouble::Newer);
        }
        let data = file.map(|file| file.data).filter(Value::is_object);
        match data.and_then(parse) {
            Some(data) => Loaded {
                data,
                trouble: None,
            },
            None if set_aside(&path) => start_afresh(Trouble::SetAside),
            None => start_afresh(Trouble::Unreadable),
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

/// A virus scanner or a backup may hold the file for a moment. `None` if there is no file.
fn read_patiently(path: &Path) -> io::Result<Option<Vec<u8>>> {
    let mut tries = 0;
    loop {
        tries += 1;
        match fs::read(path) {
            Ok(bytes) => return Ok(Some(bytes)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) if tries == 5 => return Err(error),
            Err(_) => std::thread::sleep(Duration::from_millis(100)),
        }
    }
}

/// Takes every field that makes sense, as the save does, so that one damaged value does not cost
/// the rest.
fn read_options(data: Value) -> Options {
    let mut options = Options::default();
    let Value::Object(fields) = data else {
        return options;
    };
    for (key, value) in fields {
        let Ok(mut changed) = serde_json::to_value(options) else {
            continue;
        };
        changed[&key] = value;
        match serde_json::from_value(changed) {
            Ok(good) => options = good,
            Err(error) => bevy::log::warn!("the option {key} is not used: {error}"),
        }
    }
    options
}

/// `save.json` becomes `save.json.damaged`, or `.damaged-2` and so on if that is taken. Whether
/// the way is free now.
fn set_aside(path: &Path) -> bool {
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
    let Some(free) = (1..1000).map(name).find(|p| !p.exists()) else {
        return false;
    };
    fs::rename(path, &free)
        .inspect_err(|error| bevy::log::warn!("cannot set {} aside: {error}", path.display()))
        .is_ok()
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
        assert_eq!(storage.load_game(), Loaded::default());
        let mut save = SaveGame {
            day: 7,
            cash: 320,
            ..SaveGame::default()
        };
        save.loadout.glider = 3;
        storage.store_game(&save).unwrap();
        storage.store_game(&save).unwrap();
        assert_eq!(
            (storage.load_game().data, storage.load_game().trouble),
            (save, None)
        );
        let options = Options {
            mute: true,
            ..Options::default()
        };
        storage.store_options(&options).unwrap();
        assert_eq!(storage.load_options().data, options);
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
        let bad: [&[u8]; 5] = [
            b"",
            b"{\"version\":1,\"da",
            b"\xff\xfe\x00",
            b"{\"version\":\"new\",\"data\":{}}",
            b"{\"version\":1,\"data\":[]}",
        ];
        for (i, bytes) in bad.into_iter().enumerate() {
            fs::write(&path, bytes).unwrap();
            let loaded = storage.load_game();
            assert_eq!(loaded.data, SaveGame::default());
            assert_eq!(loaded.trouble, Some(Trouble::SetAside));
            assert!(!path.exists());
            assert_eq!(fs::read_dir(&storage.folder).unwrap().count(), i + 1);
        }
        assert_eq!(
            fs::read(storage.folder.join("save.json.damaged")).unwrap(),
            b""
        );
        fs::remove_dir_all(&storage.folder).unwrap();
    }

    #[test]
    fn a_newer_file_is_left_alone() {
        let storage = storage("newer");
        fs::create_dir_all(&storage.folder).unwrap();
        let path = storage.folder.join("save.json");
        let text = r#"{"version":2,"data":["something","else"]}"#;
        fs::write(&path, text).unwrap();
        assert_eq!(storage.load_game().trouble, Some(Trouble::Newer));
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
        assert_eq!(fs::read_dir(&storage.folder).unwrap().count(), 1);
        fs::remove_dir_all(&storage.folder).unwrap();
    }

    #[test]
    fn a_file_that_cannot_be_read_is_left_alone() {
        let storage = storage("unreadable");
        // A folder in its place fails to read on every system.
        let path = storage.folder.join("save.json");
        fs::create_dir_all(&path).unwrap();
        let loaded = storage.load_game();
        assert_eq!(loaded.trouble, Some(Trouble::Unreadable));
        assert!(loaded.trouble.unwrap().is_untouchable());
        assert!(path.exists());
        fs::remove_dir_all(&storage.folder).unwrap();
    }

    #[test]
    fn a_damaged_option_costs_only_itself() {
        let data = serde_json::json!({
            "mute": true, "quality": "Ultra", "skip_cutscenes": 1, "show_controls": false, "new": 5
        });
        let expected = Options {
            mute: true,
            show_controls: false,
            ..Options::default()
        };
        assert_eq!(read_options(data), expected);
    }
}
