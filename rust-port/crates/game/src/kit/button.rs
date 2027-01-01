//! Buttons with up, over and down pictures. As in Flash, a button fires when the mouse is
//! released over it.
use super::{Art, Cue, Director, KitSystems, Pointer, Sound, at, stage::StageCamera};
use bevy::{
    prelude::*,
    window::{CursorIcon, PrimaryWindow, SystemCursorIcon, WindowFocused},
};

/// A part of the stage that takes the mouse. Whatever lies below it (lower Z) does not see the
/// pointer, so a panel that covers buttons needs one too.
#[derive(Component, Clone, Copy, Debug)]
#[require(Transform, Visibility)]
pub struct HitArea {
    /// Stage pixels from the entity's position, Y down.
    pub rect: Rect,
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonState {
    #[default]
    Up,
    Over,
    Down,
}

/// Observe [`Clicked`] on the entity. Without pictures, react to [`ButtonState`] instead.
#[derive(Component, Clone, Debug)]
#[require(ButtonState)]
pub struct Button {
    /// Up, over and down.
    pub pictures: Option<[Handle<Image>; 3]>,
    /// Keys that press it as well.
    pub keys: Vec<KeyCode>,
    pub enabled: bool,
    /// Play the button sounds.
    pub audible: bool,
}

impl Default for Button {
    fn default() -> Self {
        Self {
            pictures: None,
            keys: Vec::new(),
            enabled: true,
            audible: true,
        }
    }
}

/// A question or a panel over the screen. While it is shown, keys press only the buttons inside it
/// and nothing behind it hears them.
#[derive(Component)]
#[require(Visibility)]
pub struct Modal;

/// Sent to a [`Button`] when it is pressed and let go, or one of its keys is pressed.
#[derive(EntityEvent, Clone, Copy, Debug)]
pub struct Clicked {
    pub entity: Entity,
}

impl Art {
    /// A button from the pictures `<name>-up`, `-over` and `-down`, with its registration point at
    /// a stage position.
    pub fn button(&self, name: &str, x: f32, y: f32, z: f32) -> impl Bundle + use<> {
        self.button_with_keys(name, x, y, z, &[])
    }

    pub fn button_with_keys(
        &self,
        name: &str,
        x: f32,
        y: f32,
        z: f32,
        keys: &[KeyCode],
    ) -> impl Bundle + use<> {
        let states = ["up", "over", "down"].map(|state| self.get(&format!("{name}-{state}")));
        let up = states[0];
        (
            up.sprite(),
            Transform::from_translation(at(x, y, z)),
            HitArea {
                rect: Rect::from_corners(-up.anchor, up.size - up.anchor),
            },
            Button {
                pictures: Some(states.map(|p| p.image.clone())),
                keys: keys.into(),
                ..default()
            },
        )
    }
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        PreUpdate,
        (wait_for_the_stage, find_hovered, press, show_state)
            .chain()
            .in_set(KitSystems::Buttons),
    );
}

/// Nothing can be pressed while snow covers the stage, nor on the black bars beside it. Held keys
/// stay held, so the player can already steer when a flight comes into view.
fn wait_for_the_stage(
    director: Director,
    pointer: Res<Pointer>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
) {
    if director.is_covered() {
        mouse.clear();
        keys.clear();
    } else if pointer.position.is_none() {
        mouse.clear_just_pressed(MouseButton::Left);
    }
}

fn find_hovered(
    mut pointer: ResMut<Pointer>,
    areas: Query<(Entity, &HitArea, &GlobalTransform, &InheritedVisibility)>,
) {
    let position = pointer.position;
    let hit = position.and_then(|point| {
        areas
            .iter()
            .filter(|(.., visible)| visible.get())
            .filter(|(_, area, transform, _)| {
                let local = transform
                    .affine()
                    .inverse()
                    .transform_point3(at(point.x, point.y, 0.0));
                area.rect.contains(Vec2::new(local.x, -local.y))
            })
            .max_by(|a, b| a.2.translation().z.total_cmp(&b.2.translation().z))
            .map(|(entity, ..)| entity)
    });
    pointer.over = hit;
}

fn press(
    mut commands: Commands,
    pointer: Res<Pointer>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    director: Director,
    mut buttons: Query<(Entity, &Button, &mut ButtonState, &InheritedVisibility)>,
    modals: Query<(Entity, &InheritedVisibility), With<Modal>>,
    parents: Query<&ChildOf>,
    mut held: Local<Option<Entity>>,
    mut focus: MessageReader<WindowFocused>,
    mut sound: Sound,
) {
    // Who lets go in another window has not clicked here.
    if focus.read().filter(|event| !event.focused).count() > 0 {
        *held = None;
    }
    if mouse.just_pressed(MouseButton::Left) {
        *held = pointer.over;
    }
    let open: Vec<Entity> = modals
        .iter()
        .filter(|(_, visible)| visible.get())
        .map(|(modal, _)| modal)
        .collect();
    for (entity, button, mut state, visible) in &mut buttons {
        let active = button.enabled && visible.get() && !director.is_covered();
        let over = active && pointer.over == Some(entity);
        let holding = *held == Some(entity);
        let fresh = match (over, mouse.pressed(MouseButton::Left)) {
            (true, true) if holding => ButtonState::Down,
            // Dragging in from elsewhere does not light a button.
            (true, true) => ButtonState::Up,
            (true, false) => ButtonState::Over,
            (false, _) => ButtonState::Up,
        };
        if fresh == ButtonState::Over && *state == ButtonState::Up && button.audible {
            sound.play(Cue::ButtonOver);
        }
        state.set_if_neq(fresh);
        let clicked = over && holding && mouse.just_released(MouseButton::Left);
        let hears_keys = active
            && !button.keys.is_empty()
            && (open.is_empty() || parents.iter_ancestors(entity).any(|e| open.contains(&e)));
        // Used up here, so that the next scene, which may start in this frame, does not answer the
        // same key.
        let by_key = hears_keys && button.keys.iter().any(|key| keys.clear_just_pressed(*key));
        if clicked || by_key {
            if button.audible {
                sound.play(Cue::Button);
            }
            commands.trigger(Clicked { entity });
        }
    }
    if !open.is_empty() {
        keys.clear();
    }
    if !mouse.pressed(MouseButton::Left) {
        *held = None;
    }
}

fn show_state(
    mut commands: Commands,
    mut buttons: Query<(Ref<Button>, Ref<ButtonState>, &mut Sprite)>,
    states: Query<(&Button, &ButtonState)>,
    window: Option<Single<Entity, (With<PrimaryWindow>, Without<StageCamera>)>>,
    mut hand: Local<bool>,
) {
    for (button, state, mut sprite) in &mut buttons {
        if let Some(pictures) = &button.pictures
            && (state.is_changed() || button.is_changed())
        {
            sprite.image = pictures[*state as usize].clone();
        }
    }
    let over_button = states
        .iter()
        .any(|(button, state)| button.enabled && *state != ButtonState::Up);
    if let Some(window) = window
        && *hand != over_button
    {
        *hand = over_button;
        let icon = if over_button {
            SystemCursorIcon::Pointer
        } else {
            SystemCursorIcon::Default
        };
        commands.entity(*window).insert(CursorIcon::System(icon));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::{Mixer, Scene, scene::Curtain};

    #[derive(Resource, Default)]
    struct Pressed(Vec<&'static str>);

    /// Enough of the game to press buttons by key, without a window.
    fn app() -> App {
        let mut app = App::new();
        app.init_resource::<Pointer>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Curtain>()
            .init_resource::<NextState<Scene>>()
            .init_resource::<Mixer>()
            .init_resource::<Pressed>()
            .add_message::<WindowFocused>()
            .add_systems(PreUpdate, (wait_for_the_stage, press).chain());
        app
    }

    fn button(key: KeyCode) -> Button {
        Button {
            keys: vec![key],
            ..default()
        }
    }

    fn tap(app: &mut App, key: KeyCode) -> Vec<&'static str> {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        keys.press(key);
        app.update();
        std::mem::take(&mut app.world_mut().resource_mut::<Pressed>().0)
    }

    #[test]
    fn a_dialog_owns_the_keyboard() {
        let mut app = app();
        let world = app.world_mut();
        let note = |name: &'static str| {
            move |_: On<Clicked>, mut pressed: ResMut<Pressed>| pressed.0.push(name)
        };
        world
            .spawn((button(KeyCode::Enter), InheritedVisibility::VISIBLE))
            .observe(note("ready"));
        let modal = world.spawn((Modal, InheritedVisibility::HIDDEN)).id();
        world
            .spawn((
                button(KeyCode::Escape),
                InheritedVisibility::VISIBLE,
                ChildOf(modal),
            ))
            .observe(note("no"));
        assert_eq!(tap(&mut app, KeyCode::Enter), ["ready"]);

        app.world_mut()
            .entity_mut(modal)
            .insert(InheritedVisibility::VISIBLE);
        assert!(tap(&mut app, KeyCode::Enter).is_empty());
        let keys = app.world().resource::<ButtonInput<KeyCode>>();
        assert_eq!(
            keys.get_just_pressed().len(),
            0,
            "the screen behind hears nothing"
        );
        assert_eq!(tap(&mut app, KeyCode::Escape), ["no"]);
    }

    #[test]
    fn a_press_ends_with_the_focus() {
        for loses_focus in [false, true] {
            let mut app = app();
            let world = app.world_mut();
            let entity = world
                .spawn((Button::default(), InheritedVisibility::VISIBLE))
                .observe(|_: On<Clicked>, mut pressed: ResMut<Pressed>| pressed.0.push("erase"))
                .id();
            *world.resource_mut::<Pointer>() = Pointer {
                position: Some(Vec2::splat(50.0)),
                over: Some(entity),
            };
            world
                .resource_mut::<ButtonInput<MouseButton>>()
                .press(MouseButton::Left);
            app.update();
            if loses_focus {
                app.world_mut().write_message(WindowFocused {
                    window: entity,
                    focused: false,
                });
            }
            let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
            mouse.clear();
            mouse.release(MouseButton::Left);
            app.update();
            let clicks = app.world().resource::<Pressed>().0.len();
            assert_eq!(clicks, usize::from(!loses_focus));
        }
    }
}
