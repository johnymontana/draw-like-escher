use futures::executor::block_on;
use image::{GrayImage, ImageFormat, ImageReader, Luma, Rgb, RgbImage, Rgba, RgbaImage};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;
use studio_library::{
    Attempt, Judgment, JudgmentSource, Library, MediaRef, Outcome, PracticeMode,
    THUMBNAIL_MAX_SIDE, Uuid,
};

const PAGES: u32 = 300;

fn page(n: u32) -> Attempt {
    Attempt {
        id: Uuid::new_v4(),
        captured_at_ms: 1000 + i64::from(n),
        lesson_id: "mug".into(),
        version: 1,
        exercise_id: "revision".into(),
        criterion_id: "opening".into(),
        criterion_prompt: "Which edge of the opening changed?".into(),
        skill_id: "negative-space".into(),
        mode: PracticeMode::Independent,
        practice_only: None,
        caption: format!("Synthetic page {n}"),
        paper_page: Some(format!("S / {n}")),
        project_id: None,
        media: None,
        judgment: Judgment {
            source: JudgmentSource::SelfReview,
            outcome: Outcome::Unreviewed,
            observation: String::new(),
        },
    }
}

/// A synthetic sheet: diagonal pencil strokes on paper, unique to each page.
/// Pages alternate gray PNG, transparent RGBA PNG and colour JPEG.
fn draw(n: u32, width: u32, height: u32, path: &Path) -> anyhow::Result<()> {
    let stroke = move |x: u32, y: u32| (x + y * (2 + n % 5) + n * 7) % 89 < 3;
    match n % 3 {
        0 => GrayImage::from_fn(width, height, |x, y| {
            Luma([if stroke(x, y) { 40 } else { 236 }])
        })
        .save_with_format(path, ImageFormat::Png)?,
        1 => RgbaImage::from_fn(width, height, |x, y| {
            if stroke(x, y) {
                Rgba([30, 40, 90, 255])
            } else {
                Rgba([0, 0, 0, 0])
            }
        })
        .save_with_format(path, ImageFormat::Png)?,
        _ => RgbImage::from_fn(width, height, |x, y| {
            if stroke(x, y) {
                Rgb([50, 45, 40])
            } else {
                Rgb([240, 232, 215])
            }
        })
        .save_with_format(path, ImageFormat::Jpeg)?,
    }
    Ok(())
}

/// The true-ratio size that fits the preview box, never enlarged.
fn fitted(width: u32, height: u32) -> (u32, u32) {
    if width.max(height) <= THUMBNAIL_MAX_SIDE {
        return (width, height);
    }
    let max = f64::from(THUMBNAIL_MAX_SIDE);
    let ratio = f64::min(max / f64::from(width), max / f64::from(height));
    let scale = |side: u32| ((f64::from(side) * ratio).round() as u32).max(1);
    (scale(width), scale(height))
}

fn dimensions(path: &Path) -> anyhow::Result<(u32, u32)> {
    let reader = ImageReader::open(path)?.with_guessed_format()?;
    anyhow::ensure!(
        reader.format() == Some(ImageFormat::Jpeg),
        "preview is not a JPEG"
    );
    Ok(reader.into_dimensions()?)
}

fn preview_file(root: &Path, media: &MediaRef) -> PathBuf {
    root.join("media/thumbnails")
        .join(format!("{}.jpg", media.digest))
}

#[test]
#[ignore = "requires packaged librelate_ffi or RELATE_LIB; run with --ignored"]
fn three_hundred_pages_have_previews_that_rebuild_and_survive_a_restore() -> anyhow::Result<()> {
    block_on(async {
        let temp = tempfile::tempdir()?;
        let camera = temp.path().join("camera");
        std::fs::create_dir(&camera)?;
        let root = temp.path().join("library");
        let library = Library::open(root.clone()).await?;
        let mut sizes = BTreeMap::new();
        let started = Instant::now();
        for n in 0..PAGES {
            let size = (240 + (n * 37) % 1100, 240 + (n * 53) % 1200);
            let ext = if n % 3 == 2 { "jpg" } else { "png" };
            let source = camera.join(format!("page-{n}.{ext}"));
            draw(n, size.0, size.1, &source)?;
            let id = library.import_and_save(page(n), source).await?;
            sizes.insert(id, size);
        }
        eprintln!(
            "imported {PAGES} synthetic pages in {:?}",
            started.elapsed()
        );
        let saved = library.portfolio().await?;
        assert_eq!(saved.len(), PAGES as usize);
        // Import made every preview, before anything asked for one.
        let mut made = BTreeMap::new();
        for attempt in &saved {
            let media = attempt.media.clone().expect("every page has an image");
            let path = preview_file(&root, &media);
            let (width, height) = sizes[&attempt.id];
            assert_eq!(
                dimensions(&path)?,
                fitted(width, height),
                "{width}x{height}"
            );
            made.insert(attempt.id, (media, std::fs::read(&path)?));
        }
        assert_eq!(
            std::fs::read_dir(root.join("media/thumbnails"))?.count(),
            PAGES as usize
        );
        let started = Instant::now();
        for (media, _) in made.values() {
            assert_eq!(
                library.thumbnail_path(media.clone()).await?,
                preview_file(&root, media).canonicalize()?
            );
        }
        eprintln!(
            "looked up {PAGES} cached previews in {:?}",
            started.elapsed()
        );
        // Deleted previews are rebuilt with the same bytes after reopening.
        let deleted: Vec<_> = made.keys().copied().step_by(30).collect();
        for id in &deleted {
            std::fs::remove_file(preview_file(&root, &made[id].0))?;
        }
        library.close().await?;
        let library = Library::open(root.clone()).await?;
        for id in &deleted {
            let (media, bytes) = &made[id];
            let path = library.thumbnail_path(media.clone()).await?;
            assert_eq!(&std::fs::read(path)?, bytes);
        }
        // A backup omits the derived previews; the restored library rebuilds them.
        let archive = temp.path().join("sketchbook.studio.zip");
        library.export_archive(archive.clone()).await?;
        let zipped = std::fs::read(&archive)?;
        assert!(!zipped.windows(11).any(|w| w == b"thumbnails/"));
        let dest = temp.path().join("restored");
        Library::restore_archive(archive, dest.clone()).await?;
        assert!(!dest.join("media/thumbnails").exists());
        let restored = Library::open(dest.clone()).await?;
        assert_eq!(restored.portfolio().await?.len(), PAGES as usize);
        let started = Instant::now();
        for (media, bytes) in made.values() {
            let path = restored.thumbnail_path(media.clone()).await?;
            assert!(path.starts_with(dest.canonicalize()?));
            assert_eq!(&std::fs::read(path)?, bytes);
        }
        eprintln!(
            "rebuilt {PAGES} previews after restore in {:?}",
            started.elapsed()
        );
        // A preview request for an image outside the library is refused.
        let mut escaped = made.values().next().unwrap().0.clone();
        escaped.relative_path = "../camera/page-0.png".into();
        assert!(restored.thumbnail_path(escaped).await.is_err());
        restored.close().await?;
        library.close().await
    })
}
