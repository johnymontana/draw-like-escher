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
//! aspect ratio, and written to `name.png` in the same folder, or to the file named by
//! `--output` when one source is given. `--transparent` keeps the SVG's transparency and
//! writes RGBA, for the app icon; lesson art stays opaque RGB on white. Text uses the host's system
//! fonts; the lesson art names `sans-serif`, which resolves to Arial or a metric-compatible
//! face such as Liberation Sans.

use std::{fs, path::PathBuf, process::ExitCode};

use resvg::{tiny_skia, usvg};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let mut width: Option<u32> = None;
    let mut output: Option<PathBuf> = None;
    let mut transparent = false;
    let mut sources = Vec::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--width" => width = args.next().and_then(|w| w.parse().ok()),
            "--output" => output = args.next().map(PathBuf::from),
            "--transparent" => transparent = true,
            _ => sources.push(PathBuf::from(arg)),
        }
    }
    let usage =
        "usage: render-art --width <pixels> [--transparent] [--output <file.png>] <art.svg>...";
    let Some(width) = width.filter(|&w| w > 0) else {
        eprintln!("{usage}");
        return ExitCode::from(2);
    };
    if sources.is_empty() || (output.is_some() && sources.len() != 1) {
        eprintln!("{usage}");
        return ExitCode::from(2);
    }

    let mut options = usvg::Options::default();
    options.fontdb_mut().load_system_fonts();

    let mut failed = false;
    for source in sources {
        let target = output
            .clone()
            .unwrap_or_else(|| source.with_extension("png"));
        match render(&source, &target, width, transparent, &mut options) {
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

fn render(
    source: &PathBuf,
    target: &PathBuf,
    width: u32,
    transparent: bool,
    options: &mut usvg::Options,
) -> Result<String, String> {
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
    if !transparent {
        // Paper white under the drawing, so any uncovered edge pixel is opaque.
        pixmap.fill(tiny_skia::Color::WHITE);
    }
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );

    let (data, color): (Vec<u8>, _) = if transparent {
        let rgba = pixmap
            .pixels()
            .iter()
            .flat_map(|p| {
                let c = p.demultiply();
                [c.red(), c.green(), c.blue(), c.alpha()]
            })
            .collect();
        (rgba, png::ColorType::Rgba)
    } else {
        let rgb = pixmap
            .pixels()
            .iter()
            .flat_map(|p| [p.red(), p.green(), p.blue()])
            .collect();
        (rgb, png::ColorType::Rgb)
    };
    let file = fs::File::create(target).map_err(|e| e.to_string())?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    encoder.set_color(color);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Best);
    encoder.set_adaptive_filter(png::AdaptiveFilterType::Adaptive);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(&data).map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())?;
    let bytes = fs::metadata(target).map_err(|e| e.to_string())?.len();
    Ok(format!(
        "{} -> {} ({width}x{height}, {bytes} bytes)",
        source.display(),
        target.display()
    ))
}
