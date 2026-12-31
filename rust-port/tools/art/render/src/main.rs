//! Renders SVG files to PNG at twice their size.
//! Usage: `art-render <out-root> <svg-root> <fonts-dir>... -- <relative/name.svg>...`
use resvg::{tiny_skia, usvg};
use std::{
    fs,
    io::BufWriter,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
};

/// PNG pixels per Flash stage pixel.
const SCALE: f32 = 2.0;

fn render(svg: &Path, out: &Path, fonts: &Arc<usvg::fontdb::Database>) {
    let data = fs::read(svg).expect("read svg");
    let db = fonts.clone();
    let font = usvg::FontdbResolver::new(move || db);
    let options = usvg::Options {
        // Absolute, because composed scenes link to the PNGs they place.
        resources_dir: svg.canonicalize().unwrap().parent().map(PathBuf::from),
        ..Default::default()
    };
    let resolvers = usvg::Resolvers {
        font: &font,
        ..Default::default()
    };
    let tree = usvg::Tree::from_data(&data, &options, &resolvers)
        .unwrap_or_else(|e| panic!("{}: {e}", svg.display()));
    let (w, h) = (tree.size().width() * SCALE, tree.size().height() * SCALE);
    let mut pixmap =
        tiny_skia::Pixmap::new(w.round() as u32, h.round() as u32).expect("non-empty svg");
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(SCALE, SCALE),
        &mut pixmap.as_mut(),
    );

    fs::create_dir_all(out.parent().unwrap()).expect("create output directory");
    let file = BufWriter::new(fs::File::create(out).expect("create png"));
    let mut encoder = png::Encoder::new(file, pixmap.width(), pixmap.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_compression(png::Compression::High);
    let pixels: Vec<u8> = pixmap
        .pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect();
    let mut writer = encoder.write_header().expect("png header");
    writer.write_image_data(&pixels).expect("png data");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let split = args
        .iter()
        .position(|a| a == "--")
        .expect("`--` before the svg names");
    let (dirs, names) = (&args[..split], &args[split + 1..]);
    let (out_root, svg_root) = (Path::new(&dirs[0]), Path::new(&dirs[1]));
    let mut db = usvg::fontdb::Database::new();
    for dir in &dirs[2..] {
        db.load_fonts_dir(dir);
    }
    let fonts = Arc::new(db);

    let next = AtomicUsize::new(0);
    let workers = thread::available_parallelism().map_or(4, |n| n.get());
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some(name) = names.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let out = out_root.join(name).with_extension("png");
                    render(&svg_root.join(name), &out, &fonts);
                }
            });
        }
    });
}
