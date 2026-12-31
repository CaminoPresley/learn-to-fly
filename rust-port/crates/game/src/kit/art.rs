//! Pictures from `assets/art/index.json`.
use super::{Align, Face, Label, at, hex};
use crate::embedded::ASSETS;
use bevy::{
    asset::RenderAssetUsages,
    image::{
        CompressedImageFormats, ImageAddressMode, ImageFilterMode, ImageSampler,
        ImageSamplerDescriptor, ImageType, TextureError,
    },
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    sprite::Anchor,
};
use serde_json::Value;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
    mpsc::{Receiver, channel},
};

/// One picture, or a sheet of animation frames. Sizes and points are in stage pixels.
#[derive(Clone, Debug)]
pub struct Picture {
    pub image: Handle<Image>,
    /// Size of one frame.
    pub size: Vec2,
    /// Registration point from the frame's top left.
    pub anchor: Vec2,
    /// Suggested stage position of the anchor.
    pub place: Option<Vec2>,
    /// Number of frames; 1 for a plain picture.
    pub frames: u32,
    /// Frames per second a sheet is drawn for; 0 means the game picks the frame.
    pub fps: f32,
    columns: u32,
    /// Image pixels of one frame.
    pixels: Vec2,
    info: Value,
}

/// A place for text inside a picture.
#[derive(Clone, Debug)]
pub struct Slot {
    /// Baseline from the picture's top left.
    pub at: Vec2,
    pub label: Label,
}

impl Picture {
    /// Part of the image that holds a frame, counted from 0. Assign it to [`Sprite::rect`].
    pub fn frame(&self, index: u32) -> Rect {
        let index = index.min(self.frames - 1);
        let cell = UVec2::new(index % self.columns, index / self.columns).as_vec2();
        Rect::from_corners(cell * self.pixels, (cell + 1.0) * self.pixels)
    }

    /// Stage position of the picture's top left corner when it sits at its `place`.
    pub fn origin(&self) -> Vec2 {
        self.place.unwrap_or_default() - self.anchor
    }

    /// Any other list of numbers from the index, such as `icon` or, with a dot, `hubs.speed`.
    pub fn numbers(&self, key: &str) -> Vec<f32> {
        let value = key.split('.').fold(&self.info, |value, part| &value[part]);
        let list = value
            .as_array()
            .unwrap_or_else(|| panic!("no numbers under {key} in {}", self.info["path"]));
        list.iter()
            .filter_map(|n| n.as_f64().map(|n| n as f32))
            .collect()
    }

    /// A single number from the index, such as `sky_frame`.
    pub fn number(&self, key: &str) -> f32 {
        let number = self.info[key].as_f64();
        number.unwrap_or_else(|| panic!("no {key} in {}", self.info["path"])) as f32
    }

    /// A pair of numbers from the index.
    pub fn point(&self, key: &str) -> Vec2 {
        Vec2::from_slice(&self.numbers(key))
    }

    /// A list of lines from the index, such as the shop's `hints`.
    pub fn lines(&self, key: &str) -> Vec<String> {
        self.info[key]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|line| line.as_str().map(Into::into))
            .collect()
    }

    pub fn slot(&self, name: &str) -> Slot {
        let slot = &self.info["slots"][name];
        let text = |key: &str| slot[key].as_str().unwrap_or_default();
        Slot {
            at: self.point(&format!("slots.{name}.at")),
            label: Label::new("", slot["size"].as_f64().unwrap_or(16.0) as f32)
                .face(Face::named(text("font")))
                .color(hex(text("color")))
                .align(match text("align") {
                    "right" => Align::Right,
                    "center" => Align::Center,
                    _ => Align::Left,
                }),
        }
    }

    /// The sprite, with its registration point on the entity. Sheets show their first frame.
    pub fn sprite(&self) -> (Sprite, Anchor) {
        let anchor = self.anchor / self.size;
        (
            Sprite {
                image: self.image.clone(),
                custom_size: Some(self.size),
                rect: (self.frames > 1).then(|| self.frame(0)),
                ..default()
            },
            Anchor(Vec2::new(anchor.x - 0.5, 0.5 - anchor.y)),
        )
    }

    /// The picture repeated to the right up to a width, for those the index marks as `tile`. The
    /// entity stands at the left end of the registration line.
    pub fn repeated(&self, width: f32) -> (Sprite, Anchor) {
        let (sprite, anchor) = self.sprite();
        let size = Vec2::new(width, self.size.y);
        let rect = Rect::from_corners(Vec2::ZERO, size * self.pixels / self.size);
        (
            Sprite {
                custom_size: Some(size),
                rect: Some(rect),
                ..sprite
            },
            Anchor(Vec2::new(-0.5, anchor.0.y)),
        )
    }

    /// Crops the sprite to a part of the picture, in stage pixels from its top left, and keeps
    /// what is left where it was. The entity then stands at the picture's top left corner.
    pub fn cropped(&self, part: Rect) -> (Sprite, Anchor) {
        let density = self.pixels / self.size;
        let anchor = -part.min / part.size();
        (
            Sprite {
                image: self.image.clone(),
                custom_size: Some(part.size()),
                rect: Some(Rect {
                    min: part.min * density,
                    max: part.max * density,
                }),
                ..default()
            },
            Anchor(Vec2::new(anchor.x - 0.5, 0.5 - anchor.y)),
        )
    }
}

/// All pictures, by name: `art.get("hud/basic-panel")`.
#[derive(Resource)]
pub struct Art {
    pictures: HashMap<String, Picture>,
    total: usize,
    loaded: usize,
}

impl Art {
    /// Panics on an unknown name, which `tests::every_name_in_the_code_exists` catches.
    pub fn get(&self, name: &str) -> &Picture {
        self.pictures
            .get(name)
            .unwrap_or_else(|| panic!("no picture called {name}"))
    }

    /// The picture with its registration point at a stage position.
    pub fn sprite(&self, name: &str, x: f32, y: f32, z: f32) -> impl Bundle + use<> {
        let picture = self.get(name).sprite();
        (picture, Transform::from_translation(at(x, y, z)))
    }

    /// The picture at the place the index suggests.
    pub fn placed(&self, name: &str, z: f32) -> impl Bundle + use<> {
        let place = self.get(name).place.unwrap_or_default();
        self.sprite(name, place.x, place.y, z)
    }

    /// Text in one of the picture's slots, when the picture is at its `place`.
    pub fn slot(&self, name: &str, slot: &str, text: &str, z: f32) -> impl Bundle + use<> {
        let picture = self.get(name);
        let slot = picture.slot(slot);
        let position = picture.origin() + slot.at;
        (
            Label {
                text: text.into(),
                ..slot.label
            },
            Transform::from_translation(at(position.x, position.y, z)),
        )
    }

    pub fn is_loaded(&self) -> bool {
        self.loaded == self.total
    }
}

fn file(path: &str) -> &'static [u8] {
    ASSETS
        .iter()
        .find(|(name, _)| *name == path)
        .unwrap_or_else(|| panic!("{path} is not embedded"))
        .1
}

/// What to do with a file once it is decoded.
#[derive(Clone)]
struct Job {
    path: String,
    handle: Handle<Image>,
    crop: Option<[usize; 4]>,
    /// Largest useful width in pixels.
    max_width: usize,
    /// Repeats across, and down.
    tiled: [bool; 2],
}

/// Images at this many pixels per stage pixel look sharp in a 2560 px wide window.
const PACK_DENSITY: f32 = 4.0;
/// Each level halves the picture, so small windows do not shimmer.
const MIP_LEVELS: u32 = 3;

fn parse(index: &str, images: &Assets<Image>) -> (HashMap<String, Picture>, Vec<Job>) {
    let index: Value = serde_json::from_str(index).expect("index.json is valid");
    let mut pictures = HashMap::default();
    let mut jobs = Vec::new();
    for info in index["images"].as_array().expect("a list of images") {
        let path = info["path"].as_str().expect("a path");
        let pair = |key: &str| {
            let list = info[key].as_array()?;
            Some(Vec2::new(
                list[0].as_f64()? as f32,
                list[1].as_f64()? as f32,
            ))
        };
        let mut size = pair("size").expect("a size");
        let handle = images.reserve_handle();
        let mut job = Job {
            path: path.into(),
            handle: handle.clone(),
            crop: None,
            max_width: usize::MAX,
            tiled: [
                info["tile"] == "x" || info["tile"] == "xy",
                info["tile"] == "xy",
            ],
        };
        let mut pixels = size * 2.0;
        if info["pack"] == true {
            let crop: Vec<usize> = info["crop"]
                .as_array()
                .expect("a crop")
                .iter()
                .map(|n| n.as_u64().unwrap_or_default() as usize)
                .collect();
            let drawing = Vec2::new(crop[2] as f32, crop[3] as f32);
            // The sizes in the index are rounded; keep the drawing's shape.
            size = drawing * (size / drawing).min_element();
            job.crop = crop.try_into().ok();
            job.max_width = (size.x * PACK_DENSITY).round() as usize;
            pixels = if drawing.x > size.x * PACK_DENSITY {
                (size * PACK_DENSITY).round()
            } else {
                drawing
            };
        }
        let sheet = &info["frames"];
        let number = |key: &str, default: f64| sheet[key].as_f64().unwrap_or(default);
        let name = path
            .trim_start_matches("art/")
            .trim_end_matches(".png")
            .to_owned();
        pictures.insert(
            name,
            Picture {
                image: handle,
                size,
                anchor: pair("anchor").unwrap_or(size / 2.0),
                place: pair("place"),
                frames: number("count", 1.0) as u32,
                fps: number("fps", 0.0) as f32,
                columns: number("cols", 1.0) as u32,
                pixels,
                info: info.clone(),
            },
        );
        jobs.push(job);
    }
    (pictures, jobs)
}

/// RGBA pixels, not premultiplied.
struct Pixels {
    width: usize,
    height: usize,
    data: Vec<u8>,
}

impl Pixels {
    fn cropped(self, [x, y, width, height]: [usize; 4]) -> Self {
        let data = (y..y + height)
            .flat_map(|row| {
                let start = (row * self.width + x) * 4;
                self.data[start..start + width * 4].iter().copied()
            })
            .collect();
        Self {
            width,
            height,
            data,
        }
    }

    /// Averages the area under each new pixel, weighted by opacity.
    fn shrunk(&self, width: usize, height: usize) -> Self {
        let spans = |from: usize, to: usize| -> Vec<Vec<(usize, f32)>> {
            let step = from as f32 / to as f32;
            (0..to)
                .map(|i| {
                    let (start, end) = (i as f32 * step, (i + 1) as f32 * step);
                    (start as usize..(end.ceil() as usize).min(from))
                        .map(|p| (p, end.min(p as f32 + 1.0) - start.max(p as f32)))
                        .filter(|(_, weight)| *weight > 1e-4)
                        .collect()
                })
                .collect()
        };
        let columns = spans(self.width, width);
        let mut data = Vec::with_capacity(width * height * 4);
        for rows in spans(self.height, height) {
            for column in &columns {
                let (mut color, mut alpha, mut area) = ([0.0f32; 3], 0.0, 0.0);
                for (y, wy) in &rows {
                    for (x, wx) in column {
                        let pixel = &self.data[(y * self.width + x) * 4..][..4];
                        let weight = wx * wy;
                        let opacity = weight * f32::from(pixel[3]);
                        // The tiny floor keeps the colour of fully clear areas.
                        for (sum, value) in color.iter_mut().zip(pixel) {
                            *sum += (opacity + weight * 1e-3) * f32::from(*value);
                        }
                        alpha += opacity;
                        area += weight;
                    }
                }
                let total = alpha + area * 1e-3;
                data.extend(color.map(|sum| (sum / total).round() as u8));
                data.push((alpha / area).round() as u8);
            }
        }
        Self {
            width,
            height,
            data,
        }
    }

    /// Gives clear pixels the colour of their neighbours. They are black in the files, which
    /// would show as a dark rim once the edge is filtered.
    fn bleed(&mut self) {
        for _ in 0..2 {
            let before = self.data.clone();
            let colored = |i: usize| before[i + 3] > 0 || before[i..i + 3].iter().any(|c| *c > 0);
            for y in 0..self.height {
                for x in 0..self.width {
                    let here = (y * self.width + x) * 4;
                    if colored(here) {
                        continue;
                    }
                    let (mut sum, mut count) = ([0u32; 3], 0);
                    for ny in y.saturating_sub(1)..(y + 2).min(self.height) {
                        for nx in x.saturating_sub(1)..(x + 2).min(self.width) {
                            let there = (ny * self.width + nx) * 4;
                            if colored(there) {
                                for (sum, value) in sum.iter_mut().zip(&before[there..]) {
                                    *sum += u32::from(*value);
                                }
                                count += 1;
                            }
                        }
                    }
                    for (i, sum) in sum.iter().enumerate() {
                        if let Some(mean) = sum.checked_div(count) {
                            self.data[here + i] = mean as u8;
                        }
                    }
                }
            }
        }
    }

    fn into_image(self, tiled: [bool; 2]) -> Image {
        let levels = MIP_LEVELS.min(self.width.min(self.height).ilog2() + 1);
        let size = Extent3d {
            width: self.width as u32,
            height: self.height as u32,
            depth_or_array_layers: 1,
        };
        let mut chain = vec![self];
        for _ in 1..levels {
            let last = &chain[chain.len() - 1];
            chain.push(last.shrunk(last.width / 2, last.height / 2));
        }
        let mut image = Image::new_uninit(
            size,
            TextureDimension::D2,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        image.data = Some(chain.into_iter().flat_map(|level| level.data).collect());
        image.texture_descriptor.mip_level_count = levels;
        let [across, down] = tiled.map(|tiled| {
            if tiled {
                ImageAddressMode::Repeat
            } else {
                ImageAddressMode::ClampToEdge
            }
        });
        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: across,
            address_mode_v: down,
            mag_filter: ImageFilterMode::Linear,
            min_filter: ImageFilterMode::Linear,
            mipmap_filter: ImageFilterMode::Linear,
            ..default()
        });
        image
    }
}

fn decode(png: &[u8]) -> Result<Pixels, TextureError> {
    let image = Image::from_buffer(
        png,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::Default,
        RenderAssetUsages::RENDER_WORLD,
    )?;
    let size = image.size();
    let image = match image.texture_descriptor.format {
        TextureFormat::Rgba8UnormSrgb => image,
        // 16 bits per colour; the high byte is enough.
        TextureFormat::Rgba16Unorm => {
            let data = image.data.unwrap_or_default();
            return Ok(Pixels {
                width: size.x as usize,
                height: size.y as usize,
                data: data
                    .chunks_exact(2)
                    .map(|c| u16::from_ne_bytes([c[0], c[1]]).to_be_bytes()[0])
                    .collect(),
            });
        }
        _ => Image::from_dynamic(
            image.try_into_dynamic().map_err(|_| {
                TextureError::UnsupportedTextureFormat("not a plain picture".into())
            })?,
            true,
            RenderAssetUsages::RENDER_WORLD,
        ),
    };
    Ok(Pixels {
        width: size.x as usize,
        height: size.y as usize,
        data: image.data.unwrap_or_default(),
    })
}

/// A square PNG as RGBA bytes at another size.
pub(super) fn scaled_rgba(png: &[u8], size: usize) -> Vec<u8> {
    let pixels = decode(png).expect("an embedded picture");
    pixels.shrunk(size, size).data
}

fn load(job: &Job) -> Image {
    let mut pixels =
        decode(file(&job.path)).unwrap_or_else(|error| panic!("{}: {error}", job.path));
    if let Some(crop) = job.crop {
        pixels = pixels.cropped(crop);
    }
    pixels.bleed();
    if pixels.width > job.max_width {
        let height = pixels.height * job.max_width / pixels.width;
        pixels = pixels.shrunk(job.max_width, height.max(1));
    }
    pixels.into_image(job.tiled)
}

#[derive(Resource)]
struct Incoming(Mutex<Receiver<(Handle<Image>, Image)>>);

pub(super) fn plugin(app: &mut App) {
    app.add_systems(PreStartup, start_loading)
        .add_systems(PreUpdate, receive.run_if(resource_exists::<Incoming>));
}

fn start_loading(mut commands: Commands, images: Res<Assets<Image>>) {
    let index = std::str::from_utf8(file("art/index.json")).expect("index.json is text");
    let (pictures, jobs) = parse(index, &images);
    commands.insert_resource(Art {
        pictures,
        total: jobs.len(),
        loaded: 0,
    });
    let (sender, receiver) = channel();
    let (jobs, next) = (Arc::new(jobs), Arc::new(AtomicUsize::new(0)));
    let workers = std::thread::available_parallelism().map_or(2, |n| n.get().min(8));
    for _ in 0..workers {
        let (jobs, next, sender) = (jobs.clone(), next.clone(), sender.clone());
        std::thread::spawn(move || {
            while let Some(job) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                if sender.send((job.handle.clone(), load(job))).is_err() {
                    break;
                }
            }
        });
    }
    commands.insert_resource(Incoming(Mutex::new(receiver)));
}

fn receive(
    mut commands: Commands,
    incoming: Res<Incoming>,
    mut art: ResMut<Art>,
    mut images: ResMut<Assets<Image>>,
) {
    let receiver = incoming.0.lock().expect("no one panics with this lock");
    while let Ok((handle, image)) = receiver.try_recv() {
        // The handle came from `reserve_handle`, so its slot is free.
        images.insert(&handle, image).ok();
        art.loaded += 1;
    }
    if art.is_loaded() {
        commands.remove_resource::<Incoming>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_and_files_agree() {
        let text = std::str::from_utf8(file("art/index.json")).unwrap();
        let (pictures, jobs) = parse(text, &Assets::default());
        assert_eq!(pictures.len(), jobs.len());
        for job in &jobs {
            file(&job.path);
        }
        let splash = &pictures["effects/splash"];
        assert_eq!(splash.frames, 25);
        // Sixth frame: second row, first column of 480x400 px cells.
        assert_eq!(splash.frame(5), Rect::new(0.0, 400.0, 480.0, 800.0));
        let slot = pictures["results/board"].slot("total");
        assert_eq!((slot.at, slot.label.size), (Vec2::new(312.0, 261.0), 28.0));
    }

    #[test]
    fn shrinking_ignores_the_colour_of_clear_pixels() {
        let pixels = Pixels {
            width: 2,
            height: 1,
            data: vec![200, 100, 50, 255, 0, 0, 0, 0],
        };
        let small = pixels.shrunk(1, 1);
        assert_eq!(small.data, [200, 100, 50, 128]);
    }
}
