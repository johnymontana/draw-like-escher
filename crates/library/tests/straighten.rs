//! Two phone photos of one page, taken at different angles and distances, are imported,
//! straightened to their detected corners and overlaid. Run with the native engine:
//! `cargo test -p studio-library --test straighten -- --ignored` with RELATE_LIB set.
#[path = "support/synthetic_photo.rs"]
mod synthetic_photo;

use futures::executor::block_on;
use image::{DynamicImage, ImageFormat};
use sha2::{Digest, Sha256};
use std::path::Path;
use std::process::Command;
use studio_library::straighten::{Detection, examine};
use studio_library::{
    Attempt, Judgment, JudgmentSource, Library, MediaRef, Outcome, PageCorners, PracticeMode,
    STRAIGHTENED_LONG_SIDE, Uuid,
};
use synthetic_photo::{a4, misregistration, two_views};

fn photo_attempt(n: i64) -> Attempt {
    Attempt {
        id: Uuid::new_v4(),
        captured_at_ms: 1000 + n,
        lesson_id: "mug".into(),
        version: 1,
        exercise_id: "revision".into(),
        criterion_id: "opening".into(),
        criterion_prompt: "Which edge of the opening changed?".into(),
        skill_id: "negative-space".into(),
        mode: PracticeMode::Independent,
        practice_only: None,
        caption: format!("Page photo {n}"),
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

fn digest(path: &Path) -> anyhow::Result<String> {
    Ok(format!("{:x}", Sha256::digest(std::fs::read(path)?)))
}

fn open_picture(path: &Path) -> anyhow::Result<DynamicImage> {
    Ok(image::open(path)?)
}

/// The Media nodes' straightening records, read by the CLI after the worker closed.
fn recorded(store: &Path) -> anyhow::Result<Vec<serde_json::Value>> {
    let out = Command::new("relate")
        .args(["query", "-d"])
        .arg(store)
        .args(["--read-only", "--json"])
        .arg("MATCH (m:Media) RETURN m.digest AS digest, m.straightened AS straightened ORDER BY digest")
        .output()?;
    anyhow::ensure!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let parsed: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    Ok(parsed["data"].as_array().cloned().unwrap_or_default())
}

#[test]
#[ignore = "requires packaged librelate_ffi or RELATE_LIB; run with --ignored"]
fn two_angles_of_one_page_overlay_after_import_and_the_originals_stay_untouched()
-> anyhow::Result<()> {
    block_on(async {
        let temp = tempfile::tempdir()?;
        let camera_roll = temp.path().join("camera");
        std::fs::create_dir(&camera_roll)?;
        let root = temp.path().join("library");
        let library = Library::open(root.clone()).await?;
        let page = a4();
        let mut imported: Vec<(MediaRef, PageCorners, Vec<u8>)> = vec![];
        for (n, camera) in two_views().iter().enumerate() {
            // One PNG and one JPEG, as a phone or a scanner app might give.
            let (name, format) = if n == 0 {
                ("first.png", ImageFormat::Png)
            } else {
                ("second.jpg", ImageFormat::Jpeg)
            };
            let source = camera_roll.join(name);
            camera.photograph(&page).save_with_format(&source, format)?;
            let bytes = std::fs::read(&source)?;
            let photo = examine(&source)?;
            assert_eq!((photo.width, photo.height), (1600, 1200));
            let Detection::Found(corners) = photo.detection else {
                panic!("the page was not found in {name}: {:?}", photo.detection);
            };
            let id = library
                .import_and_save(photo_attempt(n as i64), source.clone())
                .await?;
            let media = library
                .attempt(id)
                .await?
                .and_then(|a| a.media)
                .expect("the photo was imported");
            assert_eq!(media.digest, format!("{:x}", Sha256::digest(&bytes)));
            // Before straightening, a comparison shows the original.
            assert_eq!(
                library.display_path(media.clone()).await?,
                root.join(&media.relative_path).canonicalize()?
            );
            assert_eq!(library.page_corners(media.clone()).await?, None);
            imported.push((media, corners, bytes));
        }
        let mut derived = vec![];
        for (media, corners, _) in &imported {
            let path = library.straighten(media.clone(), *corners).await?;
            assert!(path.starts_with(root.canonicalize()?.join("media/straightened")));
            assert_eq!(library.display_path(media.clone()).await?, path);
            let kept = library
                .page_corners(media.clone())
                .await?
                .expect("recorded");
            for (k, c) in kept.points.iter().zip(corners.points) {
                assert!((k[0] - c[0]).abs() <= 0.0005 && (k[1] - c[1]).abs() <= 0.0005);
            }
            derived.push(path);
        }
        let pages = [open_picture(&derived[0])?, open_picture(&derived[1])?];
        // Scale-matched: the closer photo straightens to the same size as the farther one.
        assert_eq!(pages[0].width(), 1131);
        assert_eq!(pages[0].height(), STRAIGHTENED_LONG_SIDE);
        let worst = misregistration(&page, &pages[0], &pages[1]);
        eprintln!("after import: matching dots differ by at most {worst:.2} px");
        assert!(worst < 3.0, "dots differ by {worst:.2} px");
        // The originals are byte for byte what was imported, under their digests.
        for (media, _, bytes) in &imported {
            let original = root.join(&media.relative_path);
            assert_eq!(&std::fs::read(&original)?, bytes);
            assert_eq!(digest(&original)?, media.digest);
        }
        // A missing derivative is rebuilt with the same bytes after reopening, and an
        // unrecorded derivative left by a crash is removed when the library opens.
        let kept = std::fs::read(&derived[0])?;
        std::fs::remove_file(&derived[0])?;
        let stray = root.join("media/straightened").join(format!(
            "{}-{}.jpg",
            imported[1].0.digest,
            "0".repeat(16)
        ));
        std::fs::write(&stray, b"left by a crash")?;
        std::fs::write(root.join("media/straightened/.straight-Ab12Cd"), b"partial")?;
        library.close().await?;
        let rows = recorded(&root.join("learner"))?;
        assert_eq!(rows.len(), 2);
        for row in &rows {
            let record: serde_json::Value =
                serde_json::from_str(row["straightened"].as_str().expect("recorded"))?;
            let digest = row["digest"].as_str().unwrap();
            assert!(
                record["path"]
                    .as_str()
                    .unwrap()
                    .starts_with(&format!("media/straightened/{digest}-"))
            );
            assert_eq!(record["corners"].as_array().unwrap().len(), 4);
            assert_eq!(record["height"], 1600);
        }
        let library = Library::open(root.clone()).await?;
        assert!(!stray.exists());
        assert!(!root.join("media/straightened/.straight-Ab12Cd").exists());
        assert!(derived[1].exists());
        let rebuilt = library.display_path(imported[0].0.clone()).await?;
        assert_eq!(rebuilt, derived[0]);
        assert_eq!(std::fs::read(&rebuilt)?, kept);
        // Marking the corners again replaces the derivative; the original is unchanged.
        let mut marked = imported[0].1;
        marked.points[0][0] += 4.0;
        let remarked = library.straighten(imported[0].0.clone(), marked).await?;
        assert_ne!(remarked, derived[0]);
        assert!(!derived[0].exists());
        assert_eq!(library.display_path(imported[0].0.clone()).await?, remarked);
        assert_eq!(
            std::fs::read(root.join(&imported[0].0.relative_path))?,
            imported[0].2
        );
        // Corners outside the photo are refused and change nothing.
        let mut outside = marked;
        outside.points[2] = [5000.0, 5000.0];
        assert!(
            library
                .straighten(imported[0].0.clone(), outside)
                .await
                .is_err()
        );
        assert_eq!(library.display_path(imported[0].0.clone()).await?, remarked);
        // A backup omits derivatives; the restored library rebuilds them on request.
        let archive = temp.path().join("sketchbook.studio.zip");
        library.export_archive(archive.clone()).await?;
        // Restore refuses any media file the manifest does not list, and the graph inside
        // the archive keeps the corners, so a restored library has no derivative files yet.
        let dest = temp.path().join("restored");
        Library::restore_archive(archive, dest.clone()).await?;
        assert!(!dest.join("media/straightened").exists());
        let restored = Library::open(dest.clone()).await?;
        let again = restored.display_path(imported[1].0.clone()).await?;
        assert!(again.starts_with(dest.canonicalize()?));
        assert_eq!(std::fs::read(&again)?, std::fs::read(&derived[1])?);
        // A photo that is not in the library cannot be straightened.
        let mut unknown = imported[1].0.clone();
        unknown.digest = "e".repeat(64);
        unknown.relative_path = format!("media/{}.jpg", unknown.digest);
        assert!(restored.straighten(unknown, imported[1].1).await.is_err());
        restored.close().await?;
        library.close().await
    })
}

/// A camera raster with red, green, blue and yellow quarter-page landmarks, clockwise
/// from its top left. EXIF marker construction avoids a dependency on a camera or editor.
fn landmark_jpeg(path: &Path, orientation: u8) -> anyhow::Result<()> {
    let colors = [[220, 25, 25], [25, 205, 25], [25, 25, 220], [220, 205, 25]];
    let raw = image::RgbImage::from_fn(120, 80, |x, y| {
        image::Rgb(
            colors[match (x >= 60, y >= 40) {
                (false, false) => 0,
                (true, false) => 1,
                (true, true) => 2,
                (false, true) => 3,
            }],
        )
    });
    let mut jpg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, 95).encode_image(&raw)?;
    let mut app1 = b"Exif\0\0II\x2a\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0".to_vec();
    app1.extend([orientation, 0, 0, 0, 0, 0, 0, 0]);
    let mut tagged = jpg[..2].to_vec();
    tagged.extend([0xff, 0xe1]);
    tagged.extend(((app1.len() + 2) as u16).to_be_bytes());
    tagged.extend(app1);
    tagged.extend(&jpg[2..]);
    std::fs::write(path, tagged)?;
    Ok(())
}

fn quarter(x: f64, y: f64, w: f64, h: f64) -> PageCorners {
    PageCorners {
        points: [[x, y], [x + w, y], [x + w, y + h], [x, y + h]],
    }
}

fn landmark(picture: &DynamicImage, fx: f64, fy: f64) -> usize {
    use image::{GenericImageView, Pixel};
    let [r, g, b] = picture
        .get_pixel(
            (fx * f64::from(picture.width())) as u32,
            (fy * f64::from(picture.height())) as u32,
        )
        .to_rgb()
        .0;
    match (r > 125, g > 125, b > 125) {
        (true, false, false) => 0,
        (false, true, false) => 1,
        (false, false, true) => 2,
        (true, true, false) => 3,
        _ => panic!("Missing landmark at {fx}/{fy}: {r} {g} {b}"),
    }
}

#[test]
#[ignore = "requires packaged librelate_ffi or RELATE_LIB"]
fn all_camera_orientations_agree_in_capture_display_thumbnail_and_marked_corners()
-> anyhow::Result<()> {
    block_on(async {
        let temp = tempfile::tempdir()?;
        let lib = Library::open(temp.path().join("library")).await?;
        // Independently specify clockwise visible landmark labels for the eight EXIF tags.
        let expected = [
            [0, 1, 2, 3],
            [1, 0, 3, 2],
            [2, 3, 0, 1],
            [3, 2, 1, 0],
            [0, 3, 2, 1],
            [3, 0, 1, 2],
            [2, 1, 0, 3],
            [1, 2, 3, 0],
        ];
        for (idx, labels) in expected.into_iter().enumerate() {
            let orientation = (idx + 1) as u8;
            let source = temp.path().join(format!("orientation-{orientation}.jpg"));
            landmark_jpeg(&source, orientation)?;
            let original = std::fs::read(&source)?;
            let (capture, preview) = studio_library::straighten::examine_for_capture(&source)?;
            let size = if orientation < 5 {
                (120, 80)
            } else {
                (80, 120)
            };
            assert_eq!((capture.width, capture.height), size);
            let id = lib
                .import_and_save(photo_attempt(idx as i64), source.clone())
                .await?;
            let media = lib.attempt(id).await?.unwrap().media.unwrap();
            let mut views = vec![
                open_picture(&lib.drawing_display_path(id, media.clone()).await?)?,
                open_picture(&lib.drawing_thumbnail_path(id, media.clone()).await?)?,
            ];
            views.push(match preview {
                Some(bytes) => image::load_from_memory(&bytes)?,
                None => open_picture(&source)?,
            });
            for view in &views {
                assert_eq!((view.width(), view.height()), size);
                assert_eq!(
                    [
                        landmark(view, 0.25, 0.25),
                        landmark(view, 0.75, 0.25),
                        landmark(view, 0.75, 0.75),
                        landmark(view, 0.25, 0.75)
                    ],
                    labels
                );
            }
            let upright = quarter(0., 0., f64::from(size.0) / 2., f64::from(size.1) / 2.);
            let raw = studio_library::raster_corners(upright, size.0, size.1, capture.orientation);
            let crop = lib
                .import_framed(photo_attempt(20 + idx as i64), source, Some(raw))
                .await?;
            assert_eq!(
                landmark(
                    &open_picture(&lib.drawing_thumbnail_path(crop, media.clone()).await?)?,
                    0.5,
                    0.5
                ),
                labels[0]
            );
            assert_eq!(std::fs::read(lib.media_path(media).await?)?, original);
        }
        lib.close().await
    })
}

#[test]
#[ignore = "requires packaged librelate_ffi or RELATE_LIB"]
fn drawing_framing_survives_shared_bytes_retries_reopen_and_legacy_archive() -> anyhow::Result<()> {
    block_on(async {
        let temp = tempfile::tempdir()?;
        let root = temp.path().join("library");
        let source = temp.path().join("camera.jpg");
        landmark_jpeg(&source, 6)?;
        let lib = Library::open(root.clone()).await?;
        let red = quarter(3., 3., 36., 26.);
        let green = quarter(67., 4., 36., 26.);
        let mut ids = Vec::new();
        for (n, frame) in [None, Some(red), Some(green), None].into_iter().enumerate() {
            let a = photo_attempt(n as i64);
            ids.push(lib.import_framed(a.clone(), source.clone(), frame).await?);
            assert_eq!(
                lib.import_framed(a.clone(), source.clone(), frame).await?,
                a.id
            );
            let other = if frame.is_some() { None } else { Some(green) };
            assert!(lib.import_framed(a, source.clone(), other).await.is_err());
        }
        let media = lib.attempt(ids[0]).await?.unwrap().media.unwrap();
        let legacy = lib
            .import_and_save(photo_attempt(7), source.clone())
            .await?;
        lib.straighten(media.clone(), red).await?;
        lib.close().await?;
        // Drop the new property only on this fixture entry to model a previous release:
        // its encoded-coordinate crop lives on the Media node, shared by old drawings.
        let status = Command::new("relate")
            .args(["query", "--database"])
            .arg(root.join("learner"))
            .arg("--param")
            .arg(format!("id=\"{legacy}\""))
            .arg("MATCH (:Attempt {id:$id})-[r:SHOWS]->(:Media) REMOVE r.framing RETURN count(r)")
            .output()?;
        anyhow::ensure!(
            status.status.success(),
            "{}",
            String::from_utf8_lossy(&status.stderr)
        );
        let lib = Library::open(root.clone()).await?;
        let archive = temp.path().join("sketchbook.zip");
        lib.export_archive(archive.clone()).await?;
        let restored = temp.path().join("restored");
        Library::restore_archive(archive, restored.clone()).await?;
        let portable = Library::open(restored).await?;
        for library in [&lib, &portable] {
            for (id, expected) in [
                (ids[0], None),
                (ids[1], Some(0)),
                (ids[2], Some(1)),
                (ids[3], None),
                (legacy, Some(0)),
            ] {
                for path in [
                    library.drawing_display_path(id, media.clone()).await?,
                    library.drawing_thumbnail_path(id, media.clone()).await?,
                ] {
                    let picture = open_picture(&path)?;
                    if let Some(label) = expected {
                        assert!(picture.height() > picture.width());
                        assert_eq!(landmark(&picture, 0.5, 0.5), label);
                    } else {
                        assert_eq!((picture.width(), picture.height()), (80, 120));
                        assert_eq!(landmark(&picture, 0.25, 0.25), 3);
                        assert_eq!(landmark(&picture, 0.75, 0.75), 1);
                    }
                }
            }
            assert_eq!(
                std::fs::read(library.media_path(media.clone()).await?)?,
                std::fs::read(&source)?
            );
        }
        portable.close().await?;
        lib.close().await
    })
}
