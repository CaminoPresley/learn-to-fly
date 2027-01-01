//! The ramp of a stage preview without its sky, so that clouds can pass behind it.
use crate::embedded::ASSETS;
use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension},
};
use game_core::Stage;

/// Cut-outs made so far, by stage.
#[derive(Resource, Default)]
pub struct Cutouts([Option<Handle<Image>>; 5]);

impl Cutouts {
    /// Lies exactly over the stretch of the preview picture from `corner`, `size` pixels large.
    pub fn get(
        &mut self,
        images: &mut Assets<Image>,
        stage: Stage,
        corner: UVec2,
        size: UVec2,
    ) -> Handle<Image> {
        self.0[stage.index()]
            .get_or_insert_with(|| images.add(cut(stage, corner, size)))
            .clone()
    }
}

fn cut(stage: Stage, corner: UVec2, size: UVec2) -> Image {
    let path = format!("art/stage-select/ramp-{}-ft.png", stage.feet());
    let png = ASSETS.iter().find(|(name, _)| *name == path);
    let picture = Image::from_buffer(
        png.expect("an embedded preview").1,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::Default,
        RenderAssetUsages::RENDER_WORLD,
    )
    .expect("a readable preview");
    let stride = picture.width() as usize * 4;
    let source = picture.data.as_deref().unwrap_or_default();
    let row = |y: u32| &source[(corner.y + y) as usize * stride + corner.x as usize * 4..];
    // The sky only changes from left to right, up to where the ramps begin.
    let (sky, open) = (row(size.y * 2 / 5), size.x * 7 / 20);
    let data = (0..size.y)
        .flat_map(|y| {
            let row = row(y);
            (0..size.x).flat_map(move |x| {
                let pixel = &row[x as usize * 4..][..4];
                let behind = &sky[x.min(open) as usize * 4..][..4];
                let differs = (0..3).map(|i| pixel[i].abs_diff(behind[i])).max();
                // The ice, 14 levels from the sky, is the closest thing to keep.
                let alpha = differs.unwrap_or_default().saturating_sub(2).min(10) * 25;
                [
                    pixel[0],
                    pixel[1],
                    pixel[2],
                    alpha.saturating_add(alpha / 50),
                ]
            })
        })
        .collect();
    let mut cut = Image::new(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        picture.texture_descriptor.format,
        RenderAssetUsages::RENDER_WORLD,
    );
    cut.sampler = ImageSampler::linear();
    cut
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_ramp_and_drops_the_sky() {
        for stage in Stage::ALL {
            let y = if stage == Stage::Ft50 { 261 } else { 264 };
            let image = cut(stage, UVec2::new(96, y), UVec2::new(832, 496));
            let data = image.data.unwrap();
            assert_eq!(data.len(), 832 * 496 * 4);
            let alpha = |x: usize, y: usize| data[(y * 832 + x) * 4 + 3];
            assert_eq!([alpha(40, 200), alpha(200, 100), alpha(700, 200)], [0; 3]);
            assert_eq!([alpha(400, 430), alpha(600, 480)], [255; 2], "{stage:?}");
        }
    }
}
