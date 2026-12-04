//! Keep original JPEG bytes and saved crop coordinates in camera-raster space. UI pictures
//! and landmarks use the upright coordinate system declared by the camera.
use crate::PageCorners;
use anyhow::{Context, Result, ensure};
use image::{ImageDecoder, ImageFormat, ImageReader, metadata::Orientation};
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn read(path: &Path) -> Result<Orientation> {
    let reader = ImageReader::open(path)?.with_guessed_format()?;
    if reader.format() == Some(ImageFormat::Jpeg) {
        Ok(reader.into_decoder()?.orientation()?)
    } else {
        Ok(Orientation::NoTransforms)
    }
}

/// A clockwise set of corners selected on the upright page in the raw raster's reading
/// order. Coordinates measure distances from pixel edges, in the range 0..width/height.
pub fn raster_corners(
    corners: PageCorners,
    width: u32,
    height: u32,
    orientation: Orientation,
) -> PageCorners {
    use Orientation::*;
    let (w, h) = (f64::from(width), f64::from(height));
    let order = match orientation {
        NoTransforms => return corners,
        FlipHorizontal => [1, 0, 3, 2],
        Rotate180 => [2, 3, 0, 1],
        FlipVertical => [3, 2, 1, 0],
        Rotate90FlipH => [0, 3, 2, 1],
        Rotate90 => [1, 2, 3, 0],
        Rotate270FlipH => [2, 1, 0, 3],
        Rotate270 => [3, 0, 1, 2],
    };
    PageCorners {
        points: order.map(|i| {
            let [x, y] = corners.points[i];
            match orientation {
                NoTransforms => [x, y],
                FlipHorizontal => [w - x, y],
                Rotate180 => [w - x, h - y],
                FlipVertical => [x, h - y],
                Rotate90FlipH => [y, x],
                Rotate90 => [y, w - x],
                Rotate270FlipH => [h - y, w - x],
                Rotate270 => [h - y, x],
            }
        }),
    }
}

/// Return an orientation-normalized display file when the decoder needs one. The input
/// can be the original or a raw-space crop. Its name includes all rendering inputs.
pub(crate) fn display(root: &Path, source: &Path, orientation: Orientation) -> Result<PathBuf> {
    if orientation == Orientation::NoTransforms {
        return Ok(source.to_owned());
    }
    let dir = root.join("media/oriented");
    fs::create_dir_all(&dir)?;
    ensure!(
        dir.symlink_metadata()?.is_dir(),
        "Invalid oriented-photo directory"
    );
    let stem = source
        .file_stem()
        .and_then(|s| s.to_str())
        .context("Missing photo cache key")?;
    let path = dir.join(format!("{stem}-upright.png"));
    if path
        .symlink_metadata()
        .is_ok_and(|m| m.is_file() && m.len() > 0)
    {
        return Ok(path);
    }
    let mut picture = ImageReader::open(source)?.with_guessed_format()?.decode()?;
    picture.apply_orientation(orientation);
    let mut temp = tempfile::Builder::new()
        .prefix(".upright-")
        .tempfile_in(&dir)?;
    picture.write_to(temp.as_file_mut(), ImageFormat::Png)?;
    match temp.persist_noclobber(&path) {
        Ok(_) => {}
        Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => {
            ensure!(path.symlink_metadata()?.is_file(), "Invalid oriented photo");
        }
        Err(e) => return Err(e.error.into()),
    }
    Ok(path)
}

/// Match only the file stems the studio itself uses for original images and crops.
pub(crate) fn cache_source_exists(root: &Path, stem: &str) -> Option<bool> {
    let hex = |text: &str, len| {
        text.len() == len
            && text
                .bytes()
                .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
    };
    if hex(stem, 64) {
        Some(
            ["jpg", "png"]
                .into_iter()
                .any(|ext| root.join(format!("media/{stem}.{ext}")).is_file()),
        )
    } else if let Some((digest, key)) = stem.split_once('-')
        && hex(digest, 64)
        && hex(key, 16)
    {
        Some(
            root.join(format!("media/straightened/{stem}.jpg"))
                .is_file(),
        )
    } else {
        None
    }
}

pub(crate) fn reconcile(root: &Path) -> Result<()> {
    let dir = root.join("media/oriented");
    if !dir.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let dead = if let Some(suffix) = name.strip_prefix(".upright-") {
            suffix.len() == 6 && suffix.bytes().all(|c| c.is_ascii_alphanumeric())
        } else {
            name.strip_suffix("-upright.png")
                .and_then(|key| cache_source_exists(root, key))
                == Some(false)
        };
        if dead {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}
