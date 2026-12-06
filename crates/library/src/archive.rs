//! A portable ZIP containing a closed Relate store and its referenced drawings.
use super::{Attempt, Engine, Library, MediaRef, Repository, decode_attempts};
use anyhow::{Context, Result, bail, ensure};
use async_zip::{
    Compression, ZipEntryBuilder,
    base::{read::seek::ZipFileReader, write::ZipFileWriter},
};
use futures::io::{AllowStdIo, AsyncReadExt, AsyncWriteExt, BufReader};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::thread;
use tempfile::{NamedTempFile, TempDir};

const MANIFEST: &str = "studio-archive.json";
const MAX_MANIFEST: u64 = 16 * 1024 * 1024;
const ALL_STUDIES: &str = "MATCH (a:Attempt) RETURN a.payload AS payload";
const LINKED_MEDIA: &str =
    "MATCH (:Attempt)-[:SHOWS]->(m:Media) RETURN DISTINCT m.relative_path AS path";

#[derive(Serialize, Deserialize, PartialEq, Eq, Debug)]
struct Inventory {
    attempts: usize,
    lesson_versions: BTreeMap<String, BTreeSet<u32>>,
    media: BTreeMap<String, String>,
}

impl Inventory {
    fn read(engine: &mut Engine) -> Result<Self> {
        let studies: Vec<Attempt> = decode_attempts(engine.query(ALL_STUDIES, &[])?)?;
        let mut inventory = Self {
            attempts: studies.len(),
            lesson_versions: BTreeMap::new(),
            media: BTreeMap::new(),
        };
        for a in studies {
            a.validate()?;
            inventory
                .lesson_versions
                .entry(a.lesson_id)
                .or_default()
                .insert(a.version);
            if let Some(media) = a.media {
                inventory.media.insert(media.relative_path, media.digest);
            }
        }
        let linked: BTreeSet<_> = engine.query(LINKED_MEDIA, &[])?.into_iter().collect();
        ensure!(
            linked.iter().eq(inventory.media.keys()),
            "Drawing records and graph media references disagree"
        );
        Ok(inventory)
    }
}

#[derive(Serialize, Deserialize)]
struct FileEntry {
    bytes: u64,
    sha256: String,
}

#[derive(Serialize, Deserialize)]
struct Manifest {
    format_version: u32,
    learner_schema_version: u32,
    inventory: Inventory,
    files: BTreeMap<String, FileEntry>,
}

impl Library {
    /// Open the library selected by the learner, or the normal platform library.
    pub async fn open_selected() -> Result<Self> {
        let preference = selection_file()?;
        match fs::read(&preference) {
            Ok(bytes) => {
                let path = PathBuf::from(std::ffi::OsString::from_vec(bytes));
                ensure!(
                    path.is_absolute() && path.join("learner").is_dir(),
                    "The selected library is unavailable at {}. Connect its volume or choose the original library.",
                    path.display()
                );
                Self::open(path).await
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Self::open_default().await,
            Err(e) => Err(e).context("Read selected library"),
        }
    }

    /// Save a verified open library as the startup choice, outside its archive.
    pub async fn select_for_startup(&self) -> Result<()> {
        self.dispatch(|repo| {
            let path = repo.root.canonicalize()?;
            let preference = selection_file()?;
            let parent = preference
                .parent()
                .context("Missing preference directory")?;
            fs::create_dir_all(parent)?;
            let mut file = NamedTempFile::new_in(parent)?;
            file.write_all(path.as_os_str().as_bytes())?;
            file.as_file().sync_all()?;
            file.persist(&preference)?;
            File::open(parent)?.sync_all()?;
            Ok(())
        })
        .await
    }

    pub fn use_original_on_startup() -> Result<()> {
        let path = selection_file()?;
        match fs::remove_file(&path) {
            Ok(()) => {
                File::open(path.parent().context("Missing preference directory")?)?.sync_all()?
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
        Ok(())
    }

    /// Publish a new archive after writing the full graph and every referenced image.
    pub async fn export_archive(&self, destination: PathBuf) -> Result<()> {
        self.dispatch(move |repo| export(repo, &destination)).await
    }

    /// Validate privately, then publish the restored library into a fresh directory.
    pub async fn restore_archive(archive: PathBuf, destination: PathBuf) -> Result<()> {
        let (reply, result) = futures_channel::oneshot::channel();
        thread::Builder::new()
            .name("learner-library-restore".into())
            .spawn(move || {
                let _ = reply.send(restore(&archive, &destination));
            })?;
        result.await.context("Restore worker stopped")?
    }
}

fn selection_file() -> Result<PathBuf> {
    Ok(super::data_directory()?.join("selected-library.path"))
}

fn export(repo: &mut Repository, destination: &Path) -> Result<()> {
    ensure!(
        repo.pending()?.is_none(),
        "Finish or discard the pending drawing before exporting"
    );
    let parent = destination
        .parent()
        .context("Choose a path for the new ZIP")?
        .canonicalize()?;
    ensure!(
        !parent.starts_with(repo.root.canonicalize()?),
        "Export outside the learner library"
    );
    ensure!(!destination.try_exists()?, "Choose a new archive filename");
    let inventory = Inventory::read(repo.engine()?)?;
    // The studio-level advisory lease remains held while the database is closed.
    // No queued mutation or background checkpoint can alter this filesystem snapshot.
    drop(repo.engine.take());
    let result = write_snapshot(&repo.root, destination, &parent, inventory);
    let reopen = repo.engine().map(|_| ());
    result.and(reopen)
}

fn collect_graph(root: &Path, dir: &Path, out: &mut BTreeSet<String>) -> Result<()> {
    for item in fs::read_dir(dir)? {
        let item = item?;
        let name = item.file_name();
        // .relate.lock contains a persistent storage-role header, not just a lease.
        if name == ".relate.writer" {
            continue;
        }
        let kind = item.file_type()?;
        let path = item.path();
        if kind.is_dir() {
            collect_graph(root, &path, out)?;
        } else {
            ensure!(kind.is_file(), "Unexpected file type inside learner graph");
            let relative = path
                .strip_prefix(root)?
                .to_str()
                .context("Non-UTF-8 graph filename")?
                .to_owned();
            valid_name(&relative)?;
            out.insert(relative);
        }
    }
    Ok(())
}

fn valid_name(name: &str) -> Result<()> {
    ensure!(
        !name.contains('\\')
            && name.split('/').all(|c| !c.is_empty()
                && c != "."
                && c != ".."
                && c.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))),
        "Invalid archive entry path {name:?}"
    );
    if let Some(media) = name.strip_prefix("media/") {
        let (digest, _) = media
            .rsplit_once('.')
            .context("Invalid archived media path")?;
        MediaRef {
            digest: digest.to_owned(),
            relative_path: name.to_owned(),
        }
        .validate()?;
    } else {
        ensure!(
            name.starts_with("learner/"),
            "Unexpected archive entry {name:?}"
        );
    }
    Ok(())
}

fn write_snapshot(
    root: &Path,
    destination: &Path,
    parent: &Path,
    inventory: Inventory,
) -> Result<()> {
    let mut paths = BTreeSet::new();
    collect_graph(root, &root.join("learner"), &mut paths)?;
    paths.extend(inventory.media.keys().cloned());
    let mut temp = NamedTempFile::new_in(parent)?;
    let mut manifest = Manifest {
        format_version: 1,
        learner_schema_version: 1,
        inventory,
        files: BTreeMap::new(),
    };
    futures::executor::block_on(async {
        let mut zip = ZipFileWriter::new(AllowStdIo::new(temp.as_file_mut()));
        let mut buf = vec![0; 128 * 1024];
        for name in paths {
            let source = root.join(&name);
            ensure!(
                source.symlink_metadata()?.is_file()
                    && source.canonicalize()?.starts_with(root.canonicalize()?),
                "Missing or invalid archived file {name}"
            );
            let mut file = File::open(source)?;
            let mut entry = zip
                .write_entry_stream(ZipEntryBuilder::new(
                    name.clone().into(),
                    Compression::Stored,
                ))
                .await?;
            let mut sha = Sha256::new();
            let mut bytes = 0;
            loop {
                let n = file.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                sha.update(&buf[..n]);
                bytes += n as u64;
                entry.write_all(&buf[..n]).await?;
            }
            entry.close().await?;
            let digest = format!("{:x}", sha.finalize());
            if let Some(expected) = manifest.inventory.media.get(&name) {
                ensure!(expected == &digest, "Library image has changed: {name}");
            }
            manifest.files.insert(
                name,
                FileEntry {
                    bytes,
                    sha256: digest,
                },
            );
        }
        let json = serde_json::to_vec(&manifest)?;
        ensure!(
            json.len() as u64 <= MAX_MANIFEST,
            "Archive manifest exceeds supported size"
        );
        zip.write_entry_whole(
            ZipEntryBuilder::new(MANIFEST.into(), Compression::Stored),
            &json,
        )
        .await?;
        zip.close().await?;
        Ok::<(), anyhow::Error>(())
    })?;
    temp.as_file_mut().sync_all()?;
    temp.persist_noclobber(destination)?;
    File::open(parent)?.sync_all()?;
    Ok(())
}

fn restore(archive: &Path, destination: &Path) -> Result<()> {
    if destination.try_exists()? {
        ensure!(
            destination.symlink_metadata()?.is_dir() && destination.read_dir()?.next().is_none(),
            "Restore into a new or empty directory"
        );
    }
    let parent = destination
        .parent()
        .context("Select a new library directory")?
        .canonicalize()?;
    let staged = TempDir::new_in(&parent)?;
    let expected = futures::executor::block_on(extract(archive, staged.path()))?;
    // Read the restored graph with Relate before touching the chosen destination.
    let mut engine = Engine::open_read_only(&staged.path().join("learner"))?;
    ensure!(
        Inventory::read(&mut engine)? == expected,
        "Restored graph does not match the archived study inventory"
    );
    drop(engine);
    // Writable open additionally verifies Relate's persistent storage-role headers.
    drop(Engine::open(&staged.path().join("learner"))?);
    sync_tree(staged.path())?;
    fs::rename(staged.path(), destination)?;
    File::open(parent)?.sync_all()?;
    Ok(())
}

pub(super) fn sync_tree(path: &Path) -> Result<()> {
    for child in path.read_dir()? {
        let child = child?;
        if child.file_type()?.is_dir() {
            sync_tree(&child.path())?;
        }
    }
    File::open(path)?.sync_all()?;
    Ok(())
}

async fn extract(archive: &Path, stage: &Path) -> Result<Inventory> {
    let file = File::open(archive)?;
    let length = file.metadata()?.len();
    let mut zip = ZipFileReader::new(BufReader::new(AllowStdIo::new(file))).await?;
    let mut names = BTreeMap::new();
    let mut manifest_index = None;
    let mut total = 0u64;
    for (index, entry) in zip.file().entries().iter().enumerate() {
        let name = entry.filename().as_str()?.to_owned();
        ensure!(
            entry.compression() == Compression::Stored
                && entry.compressed_size() == entry.uncompressed_size(),
            "Unsupported entry encoding in archive"
        );
        total = total
            .checked_add(entry.uncompressed_size())
            .context("Invalid archive size")?;
        ensure!(total <= length, "Invalid stored-entry sizes");
        if name == MANIFEST {
            ensure!(
                manifest_index.replace(index).is_none()
                    && entry.uncompressed_size() <= MAX_MANIFEST,
                "Invalid archive manifest"
            );
        } else {
            valid_name(&name)?;
            ensure!(
                names
                    .insert(name, (index, entry.uncompressed_size()))
                    .is_none(),
                "Duplicate archive entry"
            );
        }
    }
    let mut metadata = Vec::new();
    zip.reader_with_entry(manifest_index.context("Missing archive manifest")?)
        .await?
        .take(MAX_MANIFEST + 1)
        .read_to_end(&mut metadata)
        .await?;
    ensure!(
        metadata.len() as u64 <= MAX_MANIFEST,
        "Archive manifest too large"
    );
    let manifest: Manifest = serde_json::from_slice(&metadata)?;
    ensure!(
        manifest.format_version == 1 && manifest.learner_schema_version == 1,
        "Unsupported archive or learner schema version"
    );
    ensure!(
        names.keys().eq(manifest.files.keys())
            && (names.contains_key("learner/manifest.json")
                || names.contains_key("learner/graph.json")),
        "Archive file list disagrees with manifest"
    );
    let media_names: BTreeSet<_> = names.keys().filter(|p| p.starts_with("media/")).collect();
    ensure!(
        media_names
            .iter()
            .copied()
            .eq(manifest.inventory.media.keys()),
        "Archive media list disagrees with manifest"
    );
    let mut buf = vec![0; 128 * 1024];
    for (name, (index, size)) in names {
        let expected = &manifest.files[&name];
        ensure!(expected.bytes == size, "Archive file size mismatch: {name}");
        if let Some(digest) = manifest.inventory.media.get(&name) {
            ensure!(digest == &expected.sha256, "Image digest mismatch: {name}");
        }
        let output = stage.join(&name);
        let parent = output.parent().context("Invalid output path")?;
        fs::create_dir_all(parent)?;
        let mut out = File::create_new(&output)?;
        let mut reader = zip.reader_without_entry(index).await?;
        let mut hash = Sha256::new();
        let mut written = 0u64;
        loop {
            let n = reader.read(&mut buf).await?;
            if n == 0 {
                break;
            }
            written += n as u64;
            ensure!(written <= size, "Oversized archive entry");
            out.write_all(&buf[..n])?;
            hash.update(&buf[..n]);
        }
        ensure!(
            written == size && format!("{:x}", hash.finalize()) == expected.sha256,
            "Archive checksum failed: {name}"
        );
        out.sync_all()?;
    }
    if manifest
        .inventory
        .media
        .iter()
        .any(|(path, digest)| !path.starts_with(&format!("media/{digest}.")))
    {
        bail!("Archive media filename must match its digest");
    }
    Ok(manifest.inventory)
}
