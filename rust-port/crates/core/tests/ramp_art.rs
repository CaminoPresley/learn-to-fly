//! Measures the author's ramp drawings and checks the ground profile against them.
use game_core::{Ramp, Stage};
use std::{fs::File, io::BufReader, path::Path};

struct Image {
    width: usize,
    height: usize,
    /// RGBA
    pixels: Vec<u8>,
}

impl Image {
    fn load(name: &str) -> Self {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets")
            .join(name);
        let file = BufReader::new(File::open(&path).unwrap());
        let mut reader = png::Decoder::new(file).read_info().unwrap();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut pixels).unwrap();
        assert_eq!(info.color_type, png::ColorType::Rgba);
        assert_eq!(info.bit_depth, png::BitDepth::Eight);
        Self {
            width: info.width as usize,
            height: info.height as usize,
            pixels,
        }
    }

    fn at(&self, x: usize, y: usize) -> [f64; 4] {
        let i = (y * self.width + x) * 4;
        std::array::from_fn(|c| f64::from(self.pixels[i + c]))
    }
}

/// Game pixels per image pixel, for the ramp drawings and for the two smallest stage drawings.
const SCALE: f64 = 2.875;

#[test]
fn slope_lengths_match_the_drawings() {
    for stage in Stage::ALL {
        let ramp = Ramp::new(stage);
        let image = Image::load(ramp.image().path);
        // Width of the ice, counting partly covered columns by their alpha.
        let row = 900;
        let columns: f64 = (0..image.width).map(|x| image.at(x, row)[3] / 255.0).sum();
        let width = columns * SCALE;
        let expected = Ramp::slope_length(stage);
        println!("{stage:?}: {width:.0} px drawn, {expected} px used");
        assert!(
            (width - expected).abs() < expected * 0.006 + 1.0,
            "{stage:?}: {width} px drawn, {expected} px used"
        );
    }
}

#[test]
fn placed_drawings_follow_the_ground() {
    for stage in Stage::ALL {
        let ramp = Ramp::new(stage);
        let place = ramp.image();
        let image = Image::load(place.path);
        assert_eq!(place.size, image.width as f64 * place.scale);
        let slope = ramp.segments()[1];
        let mut total = 0.0;
        let mut count = 0.0;
        for column in 0..image.width {
            let x = place.top_left.x + (column as f64 + 0.5) * place.scale;
            if x < slope.x + 3.0 || x > slope.right() - 3.0 {
                continue;
            }
            let top = (0..image.height)
                .find(|y| image.at(column, *y)[3] > 128.0)
                .unwrap();
            let drawn = place.top_left.y + top as f64 * place.scale;
            let gap = drawn - ramp.surface_y(x).unwrap();
            // Lumps of snow stand out by up to a foot.
            assert!(gap.abs() < 50.0, "{stage:?} is {gap} px off at {x}");
            total += gap;
            count += 1.0;
        }
        let mean: f64 = total / count;
        println!("{stage:?}: snow {mean:.1} px off the ground on average");
        assert!(mean.abs() < 10.0, "{stage:?} is {mean} px off on average");
    }
}

/// First row of solid snow under the sky, with the blended row above counted by its share.
fn snow_line(image: &Image, x: usize) -> Option<f64> {
    let snow = |y: usize| image.at(x, y)[..3].iter().all(|c| *c >= 251.0);
    let y = (266..712).find(|y| (0..3).all(|i| snow(y + i)))?;
    let sky = image.at(x, y - 3);
    // Skips the columns where the penguin stands in front.
    let clear = sky[0] < 240.0 && sky[2] > 250.0;
    clear.then(|| y as f64 - (image.at(x, y - 1)[0] - sky[0]) / (255.0 - sky[0]))
}

#[test]
fn curves_match_the_stage_drawings() {
    for (stage, name) in [
        (Stage::Ft5, "art/stage-select/ramp-5-ft.png"),
        (Stage::Ft10, "art/stage-select/ramp-10-ft.png"),
    ] {
        let image = Image::load(name);
        let mut line: Vec<(f64, f64)> = (396..920)
            .filter_map(|x| Some((x as f64 + 0.5, snow_line(&image, x)?)))
            .collect();
        // The ramp starts flat. Anything above that is the penguin's belly.
        let flat = line[5].1;
        line.retain(|p| p.1 > flat - 0.5);
        // The drawn slope is a hair longer or shorter than the game's, so the two ends are
        // lined up separately: by the flat top and by the lowest point of the dip.
        let middle = line[line.len() / 2];
        let dip = line
            .iter()
            .filter(|p| p.0 > middle.0)
            .map(|p| p.1)
            .fold(0.0, f64::max);
        let offset = middle.1 - middle.0;
        let ramp = Ramp::new(stage);
        let slope = ramp.segments()[1];
        let ground_dip = (0..4000)
            .filter_map(|i| ramp.surface_y(slope.right() + f64::from(i) * 0.1))
            .fold(0.0, f64::max);
        // Where the 45 degree line meets the flat, and the level of the dip.
        let flat_corner = slope.x - (ramp.slope_top() - 200.0);
        let dip_corner = slope.x + (ground_dip - ramp.slope_top());
        let mut checked = 0;
        let mut worst: f64 = 0.0;
        for (x, y) in line {
            let (ground_x, drawn_y) = if x < middle.0 {
                (
                    flat_corner + (x - (flat - offset)) * SCALE,
                    200.0 + (y - flat) * SCALE,
                )
            } else {
                (
                    dip_corner + (x - (dip - offset)) * SCALE,
                    ground_dip + (y - dip) * SCALE,
                )
            };
            // The outermost columns blend into the ice wall.
            let Some(ground) = ramp
                .surface_y(ground_x + 8.0)
                .and(ramp.surface_y(ground_x))
                .filter(|_| ground_x > -290.0)
            else {
                continue;
            };
            worst = worst.max((ground - drawn_y).abs());
            checked += 1;
        }
        assert!(checked > 300, "{stage:?}: only {checked} columns read");
        println!("{stage:?}: {checked} columns, at most {worst:.2} px apart");
        assert!(worst < 3.0, "{stage:?} is off by {worst} px");
    }
}
