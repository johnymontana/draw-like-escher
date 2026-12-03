//! Render lesson-art SVG sources to opaque RGB PNG files beside them.
//!
//! ```sh
//! cargo run --release --offline --locked --manifest-path tools/render-art/Cargo.toml -- \
//!     --width 4000 content/studio/mug/art/*.svg
//! ```
//!
//! The mug, marks and line-weight rasters are drawn 4000 px wide. Full screen on a
//! 2560 by 1440 point display at 2x, the lesson stage gives the art about 1994 points, or
//! 3988 device pixels, so a 4000 px raster is never enlarged there.
//!
//! Each `name.svg` is drawn at the given pixel width, its height following the SVG's own
//! aspect ratio, and written to `name.png` in the same folder. Text uses the host's system
//! fonts; the lesson art names `sans-serif`, which resolves to Arial or a metric-compatible
//! face such as Liberation Sans.

use std::{fs, path::PathBuf, process::ExitCode};

use resvg::{tiny_skia, usvg};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let mut width: Option<u32> = None;
    let mut sources = Vec::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--width" => width = args.next().and_then(|w| w.parse().ok()),
            _ => sources.push(PathBuf::from(arg)),
        }
    }
    let Some(width) = width.filter(|&w| w > 0) else {
        eprintln!("usage: render-art --width <pixels> <art.svg>...");
        return ExitCode::from(2);
    };
    if sources.is_empty() {
        eprintln!("usage: render-art --width <pixels> <art.svg>...");
        return ExitCode::from(2);
    }

    let mut options = usvg::Options::default();
    options.fontdb_mut().load_system_fonts();

    let mut failed = false;
    for source in sources {
        match render(&source, width, &mut options) {
            Ok(line) => println!("{line}"),
            Err(err) => {
                eprintln!("{}: {err}", source.display());
                failed = true;
            }
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn render(source: &PathBuf, width: u32, options: &mut usvg::Options) -> Result<String, String> {
    if source.extension().and_then(|e| e.to_str()) != Some("svg") {
        return Err("expected an .svg file".into());
    }
    let data = fs::read(source).map_err(|e| e.to_string())?;
    options.resources_dir = source.parent().map(PathBuf::from);
    let tree = usvg::Tree::from_data(&data, options).map_err(|e| e.to_string())?;
    let size = tree.size();
    let scale = width as f32 / size.width();
    let height = (size.height() * scale).round() as u32;
    let mut pixmap = tiny_skia::Pixmap::new(width, height).ok_or("empty image size")?;
    // Paper white under the drawing, so any uncovered edge pixel is opaque.
    pixmap.fill(tiny_skia::Color::WHITE);
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );

    let rgb: Vec<u8> = pixmap
        .pixels()
        .iter()
        .flat_map(|p| [p.red(), p.green(), p.blue()])
        .collect();
    let target = source.with_extension("png");
    let file = fs::File::create(&target).map_err(|e| e.to_string())?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Best);
    encoder.set_adaptive_filter(png::AdaptiveFilterType::Adaptive);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(&rgb).map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())?;
    let bytes = fs::metadata(&target).map_err(|e| e.to_string())?.len();
    Ok(format!(
        "{} -> {} ({width}x{height}, {bytes} bytes)",
        source.display(),
        target.display()
    ))
}
