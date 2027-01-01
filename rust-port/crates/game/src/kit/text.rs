//! Text placed by its baseline.
use super::StageView;
use bevy::{
    prelude::*,
    sprite::{Anchor, Text2d},
    text::{FontSize, LineHeight},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Face {
    /// Archivo Black: the interface.
    #[default]
    Block,
    /// Gloria Hallelujah: the chalkboard.
    Hand,
    /// Share Tech Mono: digital instruments.
    Mono,
    /// Old Standard: the newspaper.
    Paper,
}

impl Face {
    /// The face for a font name in `index.json`.
    pub fn named(name: &str) -> Self {
        match name {
            "Gloria Hallelujah" => Self::Hand,
            "Share Tech Mono" => Self::Mono,
            "Old Standard TT" => Self::Paper,
            _ => Self::Block,
        }
    }

    /// Ascent and descent from the font's `hhea` table, in font sizes.
    fn metrics(self) -> (f32, f32) {
        match self {
            Self::Block => (0.878, 0.21),
            Self::Hand => (1.405, 0.577),
            Self::Mono => (0.885, 0.242),
            Self::Paper => (0.762, 0.238),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

/// Colour from `#rrggbb`.
pub fn hex(code: &str) -> Color {
    Srgba::hex(code).expect("a hex colour").into()
}

/// Text on the stage. The entity's translation is the baseline of the first line, at its left end,
/// middle or right end. Change the fields freely; `\n` starts a new line.
///
/// The transform's scale belongs to the label: use [`zoom`](Self::zoom) to resize it on the go.
#[derive(Component, Clone, Debug, PartialEq)]
#[require(Text2d, Transform, LineHeight = LineHeight::RelativeToFont(LINE))]
pub struct Label {
    pub text: String,
    pub face: Face,
    /// Stage pixels.
    pub size: f32,
    pub color: Color,
    pub align: Align,
    pub zoom: f32,
}

const LINE: f32 = 1.35;

impl Label {
    pub fn new(text: impl Into<String>, size: f32) -> Self {
        Self {
            text: text.into(),
            face: Face::default(),
            size,
            color: Color::WHITE,
            align: Align::default(),
            zoom: 1.0,
        }
    }

    pub fn face(self, face: Face) -> Self {
        Self { face, ..self }
    }

    pub fn color(self, color: impl Into<Color>) -> Self {
        Self {
            color: color.into(),
            ..self
        }
    }

    pub fn align(self, align: Align) -> Self {
        Self { align, ..self }
    }

    /// Shape of the anchor that puts the first baseline on the entity.
    fn anchor(&self) -> Anchor {
        let (ascent, descent) = self.face.metrics();
        let baseline = (LINE - ascent - descent) / 2.0 + ascent;
        let lines = self.text.split('\n').count() as f32;
        let x = match self.align {
            Align::Left => -0.5,
            Align::Center => 0.0,
            Align::Right => 0.5,
        };
        Anchor(Vec2::new(x, 0.5 - baseline / (LINE * lines)))
    }
}

/// Changes a label's text only if it differs, so unchanged text is not laid out again.
pub fn write(label: &mut Mut<Label>, text: impl AsRef<str>) {
    if label.text != text.as_ref() {
        label.text = text.as_ref().to_owned();
    }
}

#[derive(Resource)]
struct Fonts([Handle<Font>; 4]);

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        PreStartup,
        |assets: Res<AssetServer>, mut commands: Commands| {
            commands.insert_resource(Fonts(
                [
                    "ArchivoBlack-Regular",
                    "GloriaHallelujah",
                    "ShareTechMono-Regular",
                    "OldStandard-Bold",
                ]
                .map(|name| assets.load(format!("embedded://fonts/{name}.ttf"))),
            ));
        },
    )
    .add_systems(PostUpdate, set_labels.before(TransformSystems::Propagate));
}

type LabelParts<'a> = (
    Ref<'a, Label>,
    &'a mut Text2d,
    &'a mut TextFont,
    &'a mut TextColor,
    &'a mut TextLayout,
    &'a mut Anchor,
    &'a mut Transform,
);

/// Text is drawn at the size it has on screen, then shrunk back to stage pixels.
fn set_labels(
    fonts: Res<Fonts>,
    view: Res<StageView>,
    mut labels: Query<LabelParts>,
    mut drawn_scale: Local<f32>,
) {
    // In steps, or dragging the window's edge would fill the font atlas.
    let sharpness = (view.scale * 4.0).ceil() / 4.0 / view.dpi;
    let resized = *drawn_scale != sharpness;
    *drawn_scale = sharpness;
    for (label, mut text, mut font, mut color, mut layout, mut anchor, mut transform) in &mut labels
    {
        if !resized && !label.is_changed() {
            continue;
        }
        if text.0 != label.text {
            text.0.clone_from(&label.text);
        }
        let wanted = TextFont {
            font: fonts.0[label.face as usize].clone().into(),
            font_size: FontSize::Px(label.size * sharpness),
            ..default()
        };
        font.set_if_neq(wanted);
        color.set_if_neq(TextColor(label.color));
        let justify = match label.align {
            Align::Left => Justify::Left,
            Align::Center => Justify::Center,
            Align::Right => Justify::Right,
        };
        if layout.justify != justify {
            layout.justify = justify;
        }
        anchor.set_if_neq(label.anchor());
        transform.scale = Vec3::splat(label.zoom / sharpness);
    }
}
