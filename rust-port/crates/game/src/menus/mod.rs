//! Every screen except the flight.
//!
//! Movement that the player does not steer is a [`motion`]: a function from the scene's time to a
//! pose. Whatever answers to the player lives in the screen's own systems.
mod awards;
mod clouds;
mod cutout;
mod day;
mod ending;
mod erase;
mod flyer;
mod intro;
mod motion;
mod options;
mod shop;
mod stage_select;
mod title;
mod widgets;

use bevy::prelude::*;

pub struct MenusPlugin;

impl Plugin for MenusPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            motion::plugin,
            widgets::plugin,
            options::plugin,
            intro::plugin,
            title::plugin,
            erase::plugin,
            shop::plugin,
            stage_select::plugin,
            day::plugin,
            awards::plugin,
            ending::plugin,
        ));
    }
}
