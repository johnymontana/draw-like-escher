//! True-ratio previews of imported drawings, cached beside the originals.
//! A preview is derived data: it is rebuilt from its original whenever it is
//! missing, a backup omits it, and no import or open fails because of it.
use crate::{MediaRef, media_path};
use anyhow::{Context, Result, ensure};
use image::codecs::jpeg::JpegEncoder;
use image::{ColorType, DynamicImage, GenericImageView, ImageReader, RgbImage};
use std::fs;
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

/// Longest side of a preview in pixels. Smaller originals keep their size.
pub const THUMBNAIL_MAX_SIDE: u32 = 640;
const QUALITY: u8 = 85;

fn dir(root: &Path) -> Result<PathBuf> {
    let dir = root.join("media").join("thumbnails");
    fs::create_dir_all(&dir)?;
    ensure!(
        dir.symlink_metadata()?.is_dir(),
        "The learner thumbnail directory must be a directory inside the library"
    );
    Ok(dir)
}

fn file_name(digest: &str) -> String {
    format!("{digest}.jpg")
}

/// Scale to fit the preview box without changing the aspect ratio, then lay any
/// transparency on white paper so the preview encodes as an opaque JPEG.
fn preview(picture: &DynamicImage) -> DynamicImage {
    let (width, height) = picture.dimensions();
    let small = if width.max(height) > THUMBNAIL_MAX_SIDE {
        picture.thumbnail(THUMBNAIL_MAX_SIDE, THUMBNAIL_MAX_SIDE)
    } else {
        picture.clone()
    };
    let gray = matches!(
        picture.color(),
        ColorType::L8 | ColorType::La8 | ColorType::L16 | ColorType::La16
    );
    let opaque = if small.color().has_alpha() {
        let rgba = small.to_rgba8();
        let mut rgb = RgbImage::new(rgba.width(), rgba.height());
        for (out, px) in rgb.pixels_mut().zip(rgba.pixels()) {
            let alpha = u16::from(px[3]);
            for c in 0..3 {
                out[c] = ((u16::from(px[c]) * alpha + 255 * (255 - alpha) + 127) / 255) as u8;
            }
        }
        DynamicImage::ImageRgb8(rgb)
    } else {
        small
    };
    if gray {
        DynamicImage::ImageLuma8(opaque.to_luma8())
    } else {
        DynamicImage::ImageRgb8(opaque.to_rgb8())
    }
}

/// Publish the preview of a decoded original unless one already exists.
pub(crate) fn write(root: &Path, digest: &str, picture: &DynamicImage) -> Result<PathBuf> {
    let dir = dir(root)?;
    let target = dir.join(file_name(digest));
    if usable(&target) {
        return Ok(target);
    }
    let small = preview(picture);
    let mut temp = tempfile::Builder::new()
        .prefix(".thumb-")
        .tempfile_in(&dir)?;
    {
        let mut out = BufWriter::new(temp.as_file_mut());
        small.write_with_encoder(JpegEncoder::new_with_quality(&mut out, QUALITY))?;
        out.flush()?;
    }
    temp.as_file_mut().sync_all()?;
    match temp.persist_noclobber(&target) {
        Ok(_) => {}
        // Another request published the same derived bytes first.
        Err(e) if e.error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e.error.into()),
    }
    Ok(target)
}

fn usable(path: &Path) -> bool {
    path.symlink_metadata()
        .is_ok_and(|meta| meta.is_file() && meta.len() > 0)
}

/// Return the cached preview of an imported drawing, rebuilding it from the
/// original when it is missing, for example after a restore.
pub(crate) fn ensure_for(root: &Path, media: &MediaRef) -> Result<PathBuf> {
    let original = media_path(root, media)?;
    from_path(root, &original, crate::orientation::read(&original)?)
}

/// A crop or upright derivative has its own stable stem, so two views of a shared
/// original never collide with each other or with an older unoriented thumbnail.
pub(crate) fn from_path(
    root: &Path,
    source: &Path,
    orientation: image::metadata::Orientation,
) -> Result<PathBuf> {
    let key = source
        .file_stem()
        .and_then(|name| name.to_str())
        .context("Missing thumbnail key")?;
    let key = cache_key(key, orientation);
    let root = root.canonicalize()?;
    let target = dir(&root)?.join(file_name(&key));
    if usable(&target) {
        return Ok(target);
    }
    let mut picture = ImageReader::open(source)?
        .with_guessed_format()?
        .decode()
        .context("Decode drawing for its thumbnail")?;
    picture.apply_orientation(orientation);
    write(&root, &key, &picture)
}

pub(crate) fn cache_key(stem: &str, orientation: image::metadata::Orientation) -> String {
    if orientation == image::metadata::Orientation::NoTransforms {
        stem.into()
    } else {
        format!("{stem}-upright")
    }
}

/// Remove interrupted preview writes and previews whose original is gone.
pub(crate) fn reconcile(root: &Path) -> Result<()> {
    let dir = root.join("media").join("thumbnails");
    let Ok(meta) = dir.symlink_metadata() else {
        return Ok(());
    };
    if !meta.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let stale = if let Some(suffix) = name.strip_prefix(".thumb-") {
            suffix.len() == 6 && suffix.bytes().all(|b| b.is_ascii_alphanumeric())
        } else {
            name.strip_suffix(".jpg")
                .map(|stem| stem.strip_suffix("-upright").unwrap_or(stem))
                .and_then(|stem| crate::orientation::cache_source_exists(root, stem))
                == Some(false)
        };
        if stale {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{GrayImage, ImageFormat, Luma, Rgba, RgbaImage};

    fn size(path: &Path) -> Result<(u32, u32)> {
        Ok(ImageReader::open(path)?
            .with_guessed_format()?
            .into_dimensions()?)
    }

    #[test]
    fn previews_keep_the_true_ratio_and_never_enlarge() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path();
        for (n, (w, h, expected)) in [
            (3000, 1000, (640, 213)),
            (900, 1600, (360, 640)),
            (5000, 3, (640, 1)),
            (320, 200, (320, 200)),
            (640, 641, (639, 640)),
        ]
        .into_iter()
        .enumerate()
        {
            let digest = format!("{n:064x}");
            let picture = DynamicImage::ImageLuma8(GrayImage::from_pixel(w, h, Luma([120])));
            let path = write(root, &digest, &picture)?;
            assert_eq!(path, root.join(format!("media/thumbnails/{digest}.jpg")));
            assert_eq!(size(&path)?, expected, "{w}x{h}");
            let format = ImageReader::open(&path)?.with_guessed_format()?.format();
            assert_eq!(format, Some(ImageFormat::Jpeg));
        }
        Ok(())
    }

    #[test]
    fn transparent_png_lies_on_white_paper() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let mut picture = RgbaImage::from_pixel(800, 400, Rgba([0, 0, 0, 0]));
        picture.put_pixel(0, 0, Rgba([0, 0, 0, 255]));
        let path = write(
            temp.path(),
            &"a".repeat(64),
            &DynamicImage::ImageRgba8(picture),
        )?;
        let preview = image::open(&path)?.to_rgb8();
        assert_eq!(preview.dimensions(), (640, 320));
        let centre = preview.get_pixel(320, 160);
        assert!(centre.0.iter().all(|&c| c > 245), "{centre:?}");
        Ok(())
    }

    #[test]
    fn missing_preview_is_rebuilt_from_its_original_and_orphans_are_removed() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path();
        let source = root.join("scan.jpg");
        image::RgbImage::from_pixel(1200, 900, image::Rgb([200, 180, 150]))
            .save_with_format(&source, ImageFormat::Jpeg)?;
        let media = crate::media::stage(root, &source)?;
        let path = root.join(format!("media/thumbnails/{}.jpg", media.digest));
        assert_eq!(size(&path)?, (640, 480));
        fs::remove_file(&path)?;
        assert_eq!(ensure_for(root, &media)?, path.canonicalize()?);
        assert_eq!(size(&path)?, (640, 480));
        // An interrupted write and a preview of a removed original are both stale.
        let dir = root.join("media/thumbnails");
        fs::write(dir.join(".thumb-Ab12Cd"), b"partial")?;
        fs::write(dir.join(format!("{}.jpg", "b".repeat(64))), b"orphan")?;
        fs::write(dir.join("notes.txt"), b"kept")?;
        reconcile(root)?;
        let mut names: Vec<_> = fs::read_dir(&dir)?
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        assert_eq!(
            names,
            vec![format!("{}.jpg", media.digest), "notes.txt".into()]
        );
        Ok(())
    }

    #[test]
    fn an_unwritable_preview_never_fails_the_import() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path();
        fs::create_dir_all(root.join("media"))?;
        // A file where the preview directory belongs makes every preview fail.
        fs::write(root.join("media/thumbnails"), b"not a directory")?;
        let source = root.join("drawing.png");
        GrayImage::from_pixel(900, 300, Luma([60])).save(&source)?;
        let media = crate::media::stage(root, &source)?;
        assert!(root.join(&media.relative_path).is_file());
        assert!(ensure_for(root, &media).is_err());
        reconcile(root)?;
        fs::remove_file(root.join("media/thumbnails"))?;
        assert_eq!(size(&ensure_for(root, &media)?)?, (640, 213));
        Ok(())
    }
}
