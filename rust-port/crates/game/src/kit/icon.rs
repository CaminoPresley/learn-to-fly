//! The window icon on Windows and X11. macOS and Wayland take theirs from the installed app.
use super::art::scaled_rgba;
use bevy::{ecs::system::NonSendMarker, prelude::*, window::PrimaryWindow, winit::WINIT_WINDOWS};
use winit::window::Icon;

static ICON: &[u8] = include_bytes!("../../../../packaging/icons/icon.png");
/// Enough for a taskbar at 200%.
const SIZE: usize = 128;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, set_icon);
}

fn set_icon(
    window: Option<Single<Entity, With<PrimaryWindow>>>,
    mut done: Local<bool>,
    // Windows may only be touched from the main thread.
    _: NonSendMarker,
) {
    let Some(window) = window.filter(|_| !*done) else {
        return;
    };
    WINIT_WINDOWS.with_borrow(|windows| {
        if let Some(window) = windows.get_window(*window) {
            *done = true;
            window.set_window_icon(icon());
        }
    });
}

fn icon() -> Option<Icon> {
    Icon::from_rgba(scaled_rgba(ICON, SIZE), SIZE as u32, SIZE as u32)
        .inspect_err(|error| warn!("the window icon is not usable: {error}"))
        .ok()
}

#[cfg(test)]
mod tests {
    #[test]
    fn icon_is_a_picture() {
        assert!(super::icon().is_some());
    }
}
