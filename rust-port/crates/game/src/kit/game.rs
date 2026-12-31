//! The game in progress. Changes that the original would save are written to disk by themselves.
use super::Storage;
use crate::dev::Dev;
use bevy::prelude::*;
use game_core::{Campaign, Flight, Options, Rng};
use std::time::{SystemTime, UNIX_EPOCH};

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

/// Where to save, or `None` in demo runs.
#[derive(Resource)]
struct Disk {
    storage: Option<Storage>,
    options: Options,
}

pub(super) fn plugin(app: &mut App) {
    let dev = app.world().resource::<Dev>();
    let (storage, save, options) = match dev.demo_save() {
        Some((save, options)) => (None, save, options),
        None => {
            let storage = Storage::for_user();
            let (save, options) = storage
                .as_ref()
                .map(|s| (s.load_game(), s.load_options()))
                .unwrap_or_default();
            (storage, save, options)
        }
    };
    let seed = match storage {
        Some(_) => SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |t| t.as_nanos() as u64),
        None => 1,
    };
    app.insert_resource(Disk { storage, options })
        .insert_resource(Game {
            campaign: Campaign::new(save),
            options,
            rng: Rng::new(seed),
            flight: None,
        })
        .add_systems(Last, write_saves);
}

fn write_saves(mut game: ResMut<Game>, mut disk: ResMut<Disk>) {
    let game = game.bypass_change_detection();
    let options = (game.options != disk.options).then_some(game.options);
    let save = game.campaign.take_save();
    let Some(storage) = &disk.storage else { return };
    if let Some(save) = save
        && let Err(error) = storage.store_game(&save)
    {
        error!("the game could not be saved: {error}");
    }
    if let Some(options) = options {
        if let Err(error) = storage.store_options(&options) {
            error!("the options could not be saved: {error}");
        }
        disk.options = options;
    }
}
