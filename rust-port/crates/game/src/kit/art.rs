//! Pictures from `assets/art/index.json`.
//!
//! Only those of the present scene, and of the one being called for, are kept: all of them would
//! take about 350 MB. [`needs`] says which scene draws what.
use super::{Align, Face, Label, Scene, at, hex, scene::Curtain};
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
    mpsc::{Receiver, SyncSender, sync_channel},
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

/// Starts of the names of the pictures a scene draws. In debug builds [`Art::get`] panics on any
/// other, so a scripted run through a scene shows what is missing here.
fn needs(scene: Scene) -> &'static [&'static str] {
    match scene {
        Scene::Boot => &["player/penguin"],
        Scene::Intro => &["intro/", "day/penguin-walk", "effects/dust"],
        Scene::MainMenu => &[
            "title/background",
            "title/button-",
            "title/logo-",
            "clouds/",
        ],
        Scene::EraseData => &["erase/", "title/background", "clouds/"],
        Scene::Shop => &["shop/", "shop-icons/", "effects/dust"],
        Scene::StageSelect => &["stage/", "stage-select/", "achievement-icons/", "clouds/"],
        Scene::DayIntro => &["day/", "clouds/"],
        Scene::Flight => &[
            "sky/",
            "clouds/",
            "sea/",
            "ramps/top",
            "ramps/slope",
            "ramps/run-out",
            "effects/splash",
            "effects/jet-",
            "effects/slide-spray",
            "player/",
            "gliders/",
            "rockets/",
            "hud/",
            "hints/",
            "results/",
        ],
        Scene::Achievements => &["awards/", "achievement-icons/"],
        Scene::Ending => &[
            "outro/",
            "ending/iceberg-debris-",
            "sky/sky-0-ground",
            "sky/wind-streaks",
            "clouds/",
            "sea/",
            "effects/splash",
            "effects/jet-",
            "effects/dust",
            "player/",
            "gliders/",
            "rockets/",
        ],
    }
}

/// The options, their questions and the snow are never far.
const ALWAYS: [&str; 2] = ["options/", "common/"];

/// What probably follows, loaded while the player watches a scene that he can leave at once.
fn ahead(scene: Scene) -> Option<Scene> {
    match scene {
        Scene::Intro => Some(Scene::MainMenu),
        Scene::DayIntro => Some(Scene::Flight),
        _ => None,
    }
}

/// The present scene, the one called for, and the one after.
type Scenes = [Option<Scene>; 3];

/// Place in `scenes` of the first that draws this picture.
fn wanted(scenes: &Scenes, name: &str) -> Option<usize> {
    let starts = |list: &[&str]| list.iter().any(|start| name.starts_with(start));
    if starts(&ALWAYS) {
        return Some(0);
    }
    scenes
        .iter()
        .position(|scene| scene.is_some_and(|scene| starts(needs(scene))))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stored {
    No,
    Coming,
    Yes,
}

struct File {
    job: Arc<Job>,
    stored: Stored,
}

/// The pictures, by name: `art.get("hud/basic-panel")`.
#[derive(Resource)]
pub struct Art {
    pictures: HashMap<String, Picture>,
    files: HashMap<String, File>,
    scenes: Scenes,
    sender: SyncSender<(String, Image)>,
}

impl Art {
    pub fn get(&self, name: &str) -> &Picture {
        debug_assert!(
            wanted(&self.scenes, name).is_some(),
            "{name} is missing from the needs of {:?}",
            self.scenes
        );
        self.pictures
            .get(name)
            .unwrap_or_else(|| panic!("no picture called {name}"))
    }

    /// Whether everything a scene draws is there.
    pub fn is_ready_for(&self, scene: Scene) -> bool {
        let scenes = [Some(scene), None, None];
        self.files
            .iter()
            .all(|(name, file)| file.stored == Stored::Yes || wanted(&scenes, name).is_none())
    }

    /// Fetches what these scenes need and throws out the rest.
    fn arrange(&mut self, scenes: Scenes, images: &mut Assets<Image>) {
        self.scenes = scenes;
        let mut missing = Vec::new();
        for (name, file) in &mut self.files {
            match (wanted(&scenes, name), file.stored) {
                (Some(rank), Stored::No) => {
                    file.stored = Stored::Coming;
                    missing.push((rank, file.job.clone()));
                }
                (None, Stored::Yes) => {
                    file.stored = Stored::No;
                    // Removing it would leave it on the graphics card for as long as there is a
                    // handle (`extract_render_asset`), so a single pixel takes its place.
                    images.insert(&file.job.handle, Image::transparent()).ok();
                }
                _ => {}
            }
        }
        // What is waited for comes first.
        missing.sort_by(|a, b| (a.0, &a.1.path).cmp(&(b.0, &b.1.path)));
        fetch(
            missing.into_iter().map(|(_, job)| job).collect(),
            &self.sender,
        );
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
}

fn file(path: &str) -> &'static [u8] {
    ASSETS
        .iter()
        .find(|(name, _)| *name == path)
        .unwrap_or_else(|| panic!("{path} is not embedded"))
        .1
}

/// What to do with a file once it is decoded.
struct Job {
    name: String,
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
/// These only change from top to bottom, so one column of each is kept: 38 MB less.
const SKIES: &str = "sky/sky-";
/// Each level halves the picture, so small windows do not shimmer.
const MIP_LEVELS: u32 = 3;

fn parse(index: &str, images: &Assets<Image>) -> (HashMap<String, Picture>, HashMap<String, File>) {
    let index: Value = serde_json::from_str(index).expect("index.json is valid");
    let mut pictures = HashMap::default();
    let mut files = HashMap::default();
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
        let name = path
            .trim_start_matches("art/")
            .trim_end_matches(".png")
            .to_owned();
        let handle = images.reserve_handle();
        let mut job = Job {
            name: name.clone(),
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
        } else if name.starts_with(SKIES) {
            pixels.x = 1.0;
            job.crop = Some([0, 0, 1, pixels.y as usize]);
        }
        let sheet = &info["frames"];
        let number = |key: &str, default: f64| sheet[key].as_f64().unwrap_or(default);
        pictures.insert(
            name.clone(),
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
        let file = File {
            job: Arc::new(job),
            stored: Stored::No,
        };
        files.insert(name, file);
    }
    (pictures, files)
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

    /// Gives clear pixels the colour of a neighbour up to two pixels away. They are black in the
    /// files, which would show as a dark rim once the edge is filtered.
    fn bleed(&mut self) {
        let (pixels, _) = self.data.as_chunks_mut::<4>();
        if !pixels.contains(&[0; 4]) {
            return;
        }
        for row in pixels.chunks_exact_mut(self.width) {
            let mut ahead = Trail::default();
            row.iter_mut().for_each(|pixel| ahead.pass(pixel));
            let mut back = Trail::default();
            row.iter_mut().rev().for_each(|pixel| back.pass(pixel));
        }
        let mut down = vec![Trail::default(); self.width];
        for row in pixels.chunks_exact_mut(self.width) {
            row.iter_mut().zip(&mut down).for_each(|(p, t)| t.pass(p));
        }
        let mut up = vec![Trail::default(); self.width];
        for row in pixels.chunks_exact_mut(self.width).rev() {
            row.iter_mut().zip(&mut up).for_each(|(p, t)| t.pass(p));
        }
    }

    /// Appends half-sized copies, each made from the one before. Returns how many levels there
    /// are now.
    fn add_levels(&mut self, levels: u32) -> u32 {
        let levels = levels.min(self.width.min(self.height).ilog2() + 1);
        self.data.reserve_exact(self.data.len() / 3 + 64);
        let (mut width, mut height, mut start) = (self.width, self.height, 0);
        for _ in 1..levels {
            let end = start + width * height * 4;
            for y in 0..height / 2 {
                for x in 0..width / 2 {
                    let first = start + (y * 2 * width + x * 2) * 4;
                    let pixel = |at: usize| -> [u8; 4] {
                        [0, 1, 2, 3].map(|channel| self.data[at + channel])
                    };
                    let below = first + width * 4;
                    let four = [first, first + 4, below, below + 4].map(pixel);
                    self.data.extend(average(four));
                }
            }
            (width, height, start) = (width / 2, height / 2, end);
        }
        levels
    }

    fn into_image(mut self, tiled: [bool; 2]) -> Image {
        let levels = self.add_levels(MIP_LEVELS);
        let size = Extent3d {
            width: self.width as u32,
            height: self.height as u32,
            depth_or_array_layers: 1,
        };
        let mut image = Image::new_uninit(
            size,
            TextureDimension::D2,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        image.data = Some(self.data);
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

/// The last colour met on a walk over pixels, for [`Pixels::bleed`].
#[derive(Clone, Copy, Default)]
struct Trail {
    color: [u8; 3],
    /// How many more clear pixels it may be given to.
    reach: u8,
}

impl Trail {
    fn pass(&mut self, pixel: &mut [u8; 4]) {
        if pixel[3] > 0 {
            *self = Self {
                color: [pixel[0], pixel[1], pixel[2]],
                reach: 2,
            };
        } else if *pixel == [0; 4] {
            if self.reach > 0 {
                self.reach -= 1;
                pixel[..3].copy_from_slice(&self.color);
            }
        } else {
            // Coloured on an earlier walk. Passing that on fills the corners.
            *self = Self {
                color: [pixel[0], pixel[1], pixel[2]],
                reach: 1,
            };
        }
    }
}

/// Mean of four pixels, weighted by opacity. Clear ones count just enough to pass on the colour
/// of fully clear areas.
fn average(four: [[u8; 4]; 4]) -> [u8; 4] {
    let sum = |value: &dyn Fn(&[u8; 4]) -> u32| four.iter().map(value).sum::<u32>();
    let alpha = sum(&|p| p[3].into());
    if alpha == 4 * 255 {
        return [0, 1, 2, 3].map(|i| ((sum(&|p| p[i].into()) + 2) / 4) as u8);
    }
    let weight = |p: &[u8; 4]| u32::from(p[3]) * 256 + u32::from(*p != [0; 4]);
    let total = sum(&weight).max(1);
    let channel = |i: usize| ((sum(&|p| weight(p) * u32::from(p[i])) + total / 2) / total) as u8;
    [channel(0), channel(1), channel(2), ((alpha + 2) / 4) as u8]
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
struct Incoming(Mutex<Receiver<(String, Image)>>);

pub(super) fn plugin(app: &mut App) {
    app.add_systems(PreStartup, open)
        .add_systems(PreUpdate, (arrange, receive).chain());
}

fn open(mut commands: Commands, images: Res<Assets<Image>>) {
    let index = std::str::from_utf8(file("art/index.json")).expect("index.json is text");
    let (pictures, files) = parse(index, &images);
    let (sender, receiver) = sync_channel(FINISHED);
    commands.insert_resource(Art {
        pictures,
        files,
        scenes: [Some(Scene::Boot), None, None],
        sender,
    });
    commands.insert_resource(Incoming(Mutex::new(receiver)));
}

fn arrange(
    scene: Res<State<Scene>>,
    next: Res<NextState<Scene>>,
    curtain: Res<Curtain>,
    mut art: ResMut<Art>,
    mut images: ResMut<Assets<Image>>,
    mut begun: Local<bool>,
) {
    let scene = *scene.get();
    // The curtain lets go of the next scene a frame before it begins.
    let next = match *next {
        NextState::Pending(next) => Some(next),
        _ => curtain.next(),
    };
    let scenes = [Some(scene), next, ahead(scene)];
    if art.scenes != scenes || !*begun {
        *begun = true;
        art.arrange(scenes, &mut images);
    }
}

/// Each picture takes up to three times its size while it is unpacked, so only a few at once.
const WORKERS: usize = 4;
/// Finished pictures that may wait for their turn; the threads stop until there is room.
const FINISHED: usize = 2;

/// Unpacks pictures on other threads.
fn fetch(jobs: Vec<Arc<Job>>, sender: &SyncSender<(String, Image)>) {
    let next = Arc::new(AtomicUsize::new(0));
    let cores = std::thread::available_parallelism().map_or(2, |n| n.get());
    let jobs = Arc::new(jobs);
    for _ in 0..WORKERS.min(cores).min(jobs.len()) {
        let (jobs, next, sender) = (jobs.clone(), next.clone(), sender.clone());
        std::thread::spawn(move || {
            while let Some(job) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                if sender.send((job.name.clone(), load(job))).is_err() {
                    break;
                }
            }
        });
    }
}

/// Bytes handed to the GPU in one frame, so that loading ahead does not make the picture stutter.
const PER_FRAME: usize = 8 << 20;

fn receive(incoming: Res<Incoming>, mut art: ResMut<Art>, mut images: ResMut<Assets<Image>>) {
    let receiver = incoming.0.lock().expect("no one panics with this lock");
    let mut bytes = 0;
    while bytes < PER_FRAME
        && let Ok((name, image)) = receiver.try_recv()
    {
        bytes += image.data.as_ref().map_or(0, Vec::len);
        let wanted = wanted(&art.scenes, &name).is_some();
        let Some(file) = art.files.get_mut(&name) else {
            continue;
        };
        // The player may have turned back in the meantime.
        file.stored = if wanted { Stored::Yes } else { Stored::No };
        if wanted {
            // The handle came from `reserve_handle` and lives on in the picture.
            images.insert(&file.job.handle, image).ok();
        }
    }
}

#[cfg(test)]
impl Art {
    pub fn without_pictures() -> Self {
        let index = std::str::from_utf8(file("art/index.json")).unwrap();
        let (pictures, files) = parse(index, &Assets::default());
        Self {
            pictures,
            files,
            scenes: [None; 3],
            sender: sync_channel(1).0,
        }
    }

    pub fn pretend_to_have_all(&mut self) {
        let files = self.files.values_mut();
        files.for_each(|file| file.stored = Stored::Yes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_and_files_agree() {
        let Art {
            pictures, files, ..
        } = Art::without_pictures();
        assert_eq!(pictures.len(), files.len());
        for stored in files.values() {
            file(&stored.job.path);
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
        let red = [200, 100, 50, 255];
        assert_eq!(average([red, [0; 4], red, [0; 4]]), [200, 100, 50, 128]);
        assert_eq!(average([red, red, [0, 0, 0, 255], red]), [150, 75, 38, 255]);
        assert_eq!(average([[0; 4]; 4]), [0; 4]);
        // The colour given to clear pixels is passed on.
        assert_eq!(
            average([[9, 8, 7, 0], [0; 4], [0; 4], [0; 4]]),
            [9, 8, 7, 0]
        );
    }

    #[test]
    fn colour_bleeds_two_pixels() {
        let size = 7;
        let mut pixels = Pixels {
            width: size,
            height: size,
            data: vec![0; size * size * 4],
        };
        let middle = (3 * size + 3) * 4;
        pixels.data[middle..middle + 4].copy_from_slice(&[10, 20, 30, 255]);
        pixels.bleed();
        for y in 0..size {
            for x in 0..size {
                let (dx, dy) = (x.abs_diff(3), y.abs_diff(3));
                let pixel = &pixels.data[(y * size + x) * 4..][..4];
                match (dx, dy) {
                    (0, 0) => assert_eq!(pixel, [10, 20, 30, 255]),
                    _ if dx <= 1 && dy <= 1 || dx * dy == 0 && dx + dy == 2 => {
                        assert_eq!(pixel, [10, 20, 30, 0], "{x} {y}");
                    }
                    _ if dx > 2 || dy > 2 => assert_eq!(pixel, [0; 4], "{x} {y}"),
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn levels_halve_the_picture() {
        let mut pixels = Pixels {
            width: 5,
            height: 4,
            data: [[1, 2, 3, 255]; 20].concat(),
        };
        assert_eq!(pixels.add_levels(3), 3);
        assert_eq!(pixels.data, [[1, 2, 3, 255]; 20 + 4 + 1].concat());
    }

    #[test]
    fn one_column_of_a_sky_is_enough() {
        let index = Art::without_pictures();
        let skies = index.files.keys().filter(|name| name.starts_with(SKIES));
        let mut count = 0;
        for name in skies {
            let sky = decode(file(&format!("art/{name}.png"))).unwrap();
            let (pixels, _) = sky.data.as_chunks::<4>();
            for row in pixels.chunks_exact(sky.width) {
                assert!(row.iter().all(|pixel| *pixel == row[0]), "{name}");
            }
            count += 1;
        }
        assert_eq!(count, 6);
    }

    #[test]
    fn needs_name_real_pictures() {
        let index = Art::without_pictures();
        let all = [
            Scene::Boot,
            Scene::Intro,
            Scene::MainMenu,
            Scene::EraseData,
            Scene::Shop,
            Scene::StageSelect,
            Scene::DayIntro,
            Scene::Flight,
            Scene::Achievements,
            Scene::Ending,
        ];
        for scene in all {
            for start in needs(scene).iter().chain(&ALWAYS) {
                let known = index.files.keys().any(|name| name.starts_with(start));
                assert!(known, "{scene:?} needs unknown {start}");
            }
        }
    }
}
