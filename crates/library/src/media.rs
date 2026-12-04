//! Durably publish an image before linking it to an attempt. A small marker
//! makes the gap between the filesystem rename and the graph commit recoverable.
use crate::{MediaRef, thumbnail};
use anyhow::{Context, Result, bail, ensure};
use image::{ImageFormat, ImageReader};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

const MAX_FILE_BYTES: u64 = 128 * 1024 * 1024;

fn hash_file(path: &Path) -> Result<String> {
    let mut digest = Sha256::new();
    io::copy(&mut File::open(path)?, &mut digest)?;
    Ok(format!("{:x}", digest.finalize()))
}

fn media_name(name: &str) -> bool {
    name.split_once('.').is_some_and(|(digest, ext)| {
        digest.len() == 64
            && digest
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            && matches!(ext, "jpg" | "png")
    })
}

fn media_dir(root: &Path) -> Result<std::path::PathBuf> {
    let dir = root.join("media");
    fs::create_dir_all(&dir)?;
    ensure!(
        dir.symlink_metadata()?.is_dir(),
        "The learner media directory must be a directory inside the library"
    );
    File::open(root)?.sync_all()?;
    Ok(dir)
}

pub(crate) fn stage(root: &Path, source: &Path) -> Result<MediaRef> {
    let dir = media_dir(root)?;
    let file = File::open(source).context("Open selected drawing")?;
    ensure!(file.metadata()?.is_file(), "Select a regular image file");
    let mut temp = tempfile::Builder::new()
        .prefix(".stage-")
        .tempfile_in(&dir)?;
    let n = io::copy(&mut file.take(MAX_FILE_BYTES + 1), temp.as_file_mut())?;
    ensure!(
        n <= MAX_FILE_BYTES,
        "Drawing exceeds the 128 MiB import limit"
    );
    let reader = ImageReader::open(temp.path())?.with_guessed_format()?;
    let ext = match reader.format() {
        Some(ImageFormat::Png) => "png",
        Some(ImageFormat::Jpeg) => "jpg",
        _ => bail!("Select a JPEG or PNG drawing"),
    };
    // Full decode validates the contents; the original bytes remain untouched.
    let mut picture = reader.decode().context("Decode selected drawing")?;
    let orientation = crate::orientation::read(temp.path())?;
    picture.apply_orientation(orientation);
    let digest = hash_file(temp.path())?;
    let name = format!("{digest}.{ext}");
    let path = dir.join(&name);
    let media = MediaRef {
        digest,
        relative_path: format!("media/{name}"),
    };
    let preview_key = thumbnail::cache_key(&media.digest, orientation);
    if path.try_exists()? {
        ensure!(
            path.symlink_metadata()?.is_file() && hash_file(&path)? == media.digest,
            "Existing library image does not match its digest"
        );
        // A preview is derived data: failing to make one never fails the import.
        let _ = thumbnail::write(root, &preview_key, &picture);
        return Ok(media);
    }
    temp.as_file_mut().sync_all()?;
    let marker = dir.join(format!(".pending-{name}"));
    match File::create_new(&marker) {
        Ok(marker) => marker.sync_all()?,
        Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {
            ensure!(
                marker.symlink_metadata()?.is_file(),
                "Invalid pending import marker"
            );
        }
        Err(err) => return Err(err.into()),
    }
    File::open(&dir)?.sync_all()?;
    temp.persist_noclobber(path)?;
    File::open(&dir)?.sync_all()?;
    let _ = thumbnail::write(root, &preview_key, &picture);
    Ok(media)
}

pub(crate) fn committed(root: &Path, media: &MediaRef) -> Result<()> {
    let name = media
        .relative_path
        .strip_prefix("media/")
        .context("Invalid image path")?;
    ensure!(media_name(name), "Invalid image name");
    let dir = media_dir(root)?;
    remove_if_present(&dir.join(format!(".pending-{name}")))?;
    File::open(dir)?.sync_all()?;
    Ok(())
}

fn remove_if_present(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        other => Ok(other?),
    }
}

pub(crate) fn reconcile(root: &Path, referenced: HashSet<String>) -> Result<()> {
    let dir = media_dir(root)?;
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if name.strip_prefix(".stage-").is_some_and(|suffix| {
            suffix.len() == 6 && suffix.bytes().all(|b| b.is_ascii_alphanumeric())
        }) {
            fs::remove_file(entry.path())?;
        } else if let Some(image) = name.strip_prefix(".pending-").filter(|s| media_name(s)) {
            if !referenced.contains(&format!("media/{image}")) {
                remove_if_present(&dir.join(image))?;
            }
            fs::remove_file(entry.path())?;
        }
    }
    File::open(dir)?.sync_all()?;
    // Evict unreferenced and interrupted caches after their sources were reconciled.
    let _ = thumbnail::reconcile(root);
    let _ = crate::orientation::reconcile(root);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn graph(
        store: &Path,
        script: &str,
        params: &[(&str, &str)],
    ) -> Result<Vec<serde_json::Value>> {
        let mut command = Command::new("relate");
        command
            .args(["query", "-d"])
            .arg(store)
            .args(["--mode", "envelope"]);
        for (name, value) in params {
            command
                .arg("--param")
                .arg(format!("{name}={}", serde_json::to_string(value)?));
        }
        let out = command.arg(script).output()?;
        ensure!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout)?
            .lines()
            .map(|line| Ok(serde_json::from_str(line)?))
            .collect()
    }

    fn recover(root: &Path, store: &Path) -> Result<()> {
        let rows = graph(
            store,
            "MATCH (:Attempt)-[:SHOWS]->(m:Media) RETURN DISTINCT m.relative_path AS path",
            &[],
        )?;
        let paths = rows[0]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["path"].as_str().unwrap().to_owned())
            .collect();
        reconcile(root, paths)
    }

    #[test]
    fn interrupted_import_recovers_against_the_persistent_graph() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path();
        let store = root.join("learner");
        let source = root.join("a drawing");
        let pixel = image::GrayImage::from_pixel(2, 2, image::Luma([190]));
        pixel.save_with_format(&source, ImageFormat::Png)?;
        let original = fs::read(&source)?;
        graph(
            &store,
            "CREATE (:Attempt {id:'paper',paper_page:'B/3'})",
            &[],
        )?;
        let dir = media_dir(root)?;
        // Crash with an incomplete, unvalidated temporary file.
        fs::write(dir.join(".stage-q1T45a"), b"partial")?;
        fs::write(dir.join("sketch.txt"), b"personal notes")?;
        recover(root, &store)?;
        assert!(!dir.join(".stage-q1T45a").exists());
        // Crash after the durable rename, before the graph transaction commits.
        let staged = stage(root, &source)?;
        let copy = root.join(&staged.relative_path);
        let preview = dir.join(format!("thumbnails/{}.jpg", staged.digest));
        assert_eq!(fs::read(&copy)?, original);
        assert!(preview.is_file());
        recover(root, &store)?;
        assert!(!copy.exists());
        assert!(!preview.exists());
        let retried = stage(root, &source)?;
        assert_eq!(retried, staged);
        let params = [
            ("attempt_id", "photo"),
            ("digest", staged.digest.as_str()),
            ("relative_path", staged.relative_path.as_str()),
            ("framing", "null"),
        ];
        let attach = include_str!("../queries/attach_media.cypher");
        let save = format!("MERGE (a:Attempt {{id:$attempt_id}});{attach}");
        graph(&store, &save, &params)?;
        // Crash after the commit, before the import marker was removed.
        recover(root, &store)?;
        assert_eq!(fs::read(&copy)?, original);
        assert_eq!(stage(root, &source)?, staged);
        graph(&store, &save, &params)?;
        committed(root, &staged)?;
        fs::rename(&source, root.join("source was moved"))?;
        assert_eq!(fs::read(&copy)?, original);
        assert_eq!(fs::read(dir.join("sketch.txt"))?, b"personal notes");
        let rows = graph(
            &store,
            "MATCH (a:Attempt) OPTIONAL MATCH (a)-[:SHOWS]->(m:Media) RETURN a.id AS id,a.paper_page AS page,m.relative_path AS path ORDER BY id",
            &[],
        )?;
        assert_eq!(
            rows[0]["rows"],
            serde_json::json!([
                {"id":"paper","page":"B/3","path":null},
                {"id":"photo","page":null,"path":staged.relative_path}
            ])
        );
        Ok(())
    }

    #[test]
    fn invalid_image_and_valid_jpeg_are_distinguished_by_bytes() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path();
        let source = root.join("drawing.png");
        fs::write(&source, b"not a PNG")?;
        assert!(stage(root, &source).is_err());
        assert_eq!(fs::read_dir(root.join("media"))?.count(), 0);
        image::GrayImage::new(5, 5).save_with_format(&source, ImageFormat::Jpeg)?;
        let media = stage(root, &source)?;
        assert!(media.relative_path.ends_with(".jpg"));
        Ok(())
    }
}
