//! Keeps the game up to date, or leaves that to the player, as the options say.
use super::Game;
use crate::dev::Dev;
use bevy::prelude::*;
use updater::{App as Release, Updater};

#[derive(Resource, Deref)]
pub struct Updates(Updater);

pub(super) fn plugin(app: &mut App) {
    // Only a game with the player's own save looks for updates.
    let updater = match app.world().resource::<Dev>().storage() {
        Some(_) => Updater::new(Release {
            repository: "CaminoPresley/learn-to-fly",
            bin: "learn-to-fly",
            title: "Learn to Fly",
            version: env!("CARGO_PKG_VERSION"),
        }),
        None => Updater::off(),
    };
    app.insert_resource(Updates(updater))
        .add_systems(Update, look_by_itself);
}

/// At the start, and when the player turns automatic updates on. Turning them off also ends what has
/// begun.
fn look_by_itself(game: Res<Game>, updates: Res<Updates>, mut was_on: Local<bool>) {
    let on = game.options.auto_update;
    if on && !*was_on {
        updates.start();
    } else if *was_on && !on {
        updates.stop();
    }
    *was_on = on;
}
