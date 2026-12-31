//! Buttons with up, over and down pictures. As in Flash, a button fires when the mouse is
//! released over it.
use super::{Art, Cue, Director, KitSystems, Pointer, Sound, at, stage::StageCamera};
use bevy::{
    prelude::*,
    window::{CursorIcon, PrimaryWindow, SystemCursorIcon},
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
        (find_hovered, press, show_state)
            .chain()
            .in_set(KitSystems::Buttons),
    );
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
    mut held: Local<Option<Entity>>,
    mut sound: Sound,
) {
    if mouse.just_pressed(MouseButton::Left) {
        *held = pointer.over;
    }
    for (entity, button, mut state, visible) in &mut buttons {
        let active = button.enabled && visible.get() && !director.is_leaving();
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
        // Used up here, so that the next scene, which may start in this frame, does not answer the
        // same key.
        let by_key = active && button.keys.iter().any(|key| keys.clear_just_pressed(*key));
        if clicked || by_key {
            if button.audible {
                sound.play(Cue::Button);
            }
            commands.trigger(Clicked { entity });
        }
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
