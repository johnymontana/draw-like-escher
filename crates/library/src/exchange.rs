//! Logical, versioned interchange between the browser sketchbook and the native graph.
//! Reads occur on the library writer; a restore builds a private library before publication.
use super::{
    Attempt, Judgment, Library, PageCorners, Repository, ResumePoint, RevisionNote, SavedReview,
    Uuid, decode_attempts, media_path, orientation, raster_corners, suggestions::ReturnPractice,
};
use anyhow::{Context, Result, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use image::metadata::Orientation;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use tempfile::{NamedTempFile, TempDir};

const FORMAT: &str = "drawing-studio.exchange";
const EXTRA: &str = "browser-state";
type Settings = BTreeMap<String, Value>;
type NormalizedCorners = [[f64; 2]; 4];
#[derive(Serialize, Deserialize)]
struct Page {
    #[serde(flatten)]
    drawing: Attempt,
    #[serde(default)]
    framing: Option<NormalizedCorners>,
    #[serde(default)]
    previous_answers: Vec<Judgment>,
}
#[derive(Serialize, Deserialize)]
struct Schedule {
    #[serde(flatten)]
    practice: ReturnPractice,
    skipped_day: Option<i32>,
}
#[derive(Serialize, Deserialize)]
struct Book {
    format: String,
    version: u32,
    pages: Vec<Page>,
    settings: Settings,
    media: BTreeMap<String, String>,
}

fn photo_geometry(path: &Path) -> Result<(u32, u32, Orientation)> {
    let (w, h) = image::ImageReader::open(path)?
        .with_guessed_format()?
        .into_dimensions()?;
    Ok((w, h, orientation::read(path)?))
}
fn upright_size(w: u32, h: u32, o: Orientation) -> (f64, f64) {
    if o.to_exif() >= 5 {
        (f64::from(h), f64::from(w))
    } else {
        (f64::from(w), f64::from(h))
    }
}
fn to_raster(points: NormalizedCorners, path: &Path) -> Result<PageCorners> {
    let (w, h, o) = photo_geometry(path)?;
    let (uw, uh) = upright_size(w, h, o);
    ensure!(
        points.iter().flatten().all(|v| (0.0..=1.0).contains(v)),
        "Page corners outside the image"
    );
    let p = PageCorners {
        points: points.map(|[x, y]| [x * uw, y * uh]),
    };
    Ok(raster_corners(p, w, h, o))
}
fn to_normalized(points: PageCorners, path: &Path) -> Result<NormalizedCorners> {
    let (w, h, o) = photo_geometry(path)?;
    let (uw, uh) = upright_size(w, h, o);
    let inverse = match o {
        Orientation::Rotate90 => Orientation::Rotate270,
        Orientation::Rotate270 => Orientation::Rotate90,
        _ => o,
    };
    let p = raster_corners(points, uw as u32, uh as u32, inverse);
    Ok(p.points
        .map(|[x, y]| [(x / uw).clamp(0., 1.), (y / uh).clamp(0., 1.)]))
}
fn rows<T: DeserializeOwned>(
    repo: &mut Repository,
    q: &str,
    params: &[(&str, Value)],
) -> Result<Vec<T>> {
    repo.engine()?
        .query(q, params)?
        .into_iter()
        .map(|r| Ok(serde_json::from_str(&r)?))
        .collect()
}
fn setting<T: DeserializeOwned + Default>(s: &Settings, key: &str) -> Result<T> {
    s.get(key)
        .map(|v| serde_json::from_value(v.clone()))
        .transpose()
        .map(|v| v.unwrap_or_default())
        .with_context(|| format!("Invalid {key} in sketchbook"))
}
fn put<T: Serialize>(s: &mut Settings, k: &str, v: T) -> Result<()> {
    s.insert(k.into(), serde_json::to_value(v)?);
    Ok(())
}

fn snapshot(repo: &mut Repository) -> Result<Book> {
    ensure!(
        repo.pending()?.is_none(),
        "Finish the pending drawing before exporting"
    );
    let mut s: Settings = rows(
        repo,
        "MATCH (w:WebExchange {id:$id}) RETURN w.payload",
        &[("id", json!(EXTRA))],
    )?
    .pop()
    .unwrap_or_default();
    let draws = decode_attempts(repo.engine()?.query(
        "MATCH (a:Attempt) RETURN a.payload ORDER BY a.captured_at_ms,a.id",
        &[],
    )?)?;
    let mut pages = Vec::new();
    let mut media = BTreeMap::new();
    let mut reader = BTreeMap::new();
    for drawing in draws {
        let id = [("id", json!(drawing.id))];
        let framing = if let Some(m) = &drawing.media {
            let path = media_path(&repo.root, m)?;
            if !media.contains_key(&m.digest) {
                let bytes = fs::read(&path)?;
                ensure!(
                    format!("{:x}", Sha256::digest(&bytes)) == m.digest,
                    "Photo digest mismatch"
                );
                media.insert(m.digest.clone(), STANDARD.encode(bytes));
            }
            repo.drawing_framing(drawing.id, m)?
                .map(|f| to_normalized(f.corners(), &path))
                .transpose()?
        } else {
            None
        };
        let notes=repo.engine()?.query("MATCH (:Attempt {id:$id})-[:HAS_READER_NOTE]->(n:ReaderNote) RETURN n.text ORDER BY n.ordinal,n.text",&id)?;
        if !notes.is_empty() {
            reader.insert(drawing.id, notes);
        }
        let previous_answers = rows(
            repo,
            "MATCH (:Judgment {id:$id})-[:PREVIOUS_ANSWER]->(h:CheckAnswer) RETURN h.payload ORDER BY h.ordinal",
            &id,
        )?;
        pages.push(Page {
            drawing,
            framing,
            previous_answers,
        });
    }
    put(&mut s, "readerNotes", reader)?;
    put(&mut s,"edition",repo.engine()?.query("MATCH (:Edition {id:'sketchbook'})-[r:INCLUDES]->(a:Attempt) RETURN a.id ORDER BY r.position",&[])?)?;
    let mut flows = vec![];
    for id in repo
        .engine()?
        .query("MATCH (f:PaperFlow) RETURN f.id ORDER BY f.id", &[])?
    {
        flows.push(repo.engine()?.query(
            "MATCH (:PaperFlow {id:$id})-[r:SHOWS]->(a:Attempt) RETURN a.id ORDER BY r.position",
            &[("id", json!(id))],
        )?);
    }
    put(&mut s, "flows", flows)?;
    let reviews: Vec<SavedReview> = rows(
        repo,
        "MATCH (r:CoachReview) RETURN r.payload ORDER BY r.id",
        &[],
    )?;
    let mut links = BTreeMap::new();
    for r in &reviews {
        let ids=repo.engine()?.query("MATCH (:CoachReview {id:$id})-[:FOLLOWED_BY]->(a:Attempt) RETURN a.id ORDER BY a.captured_at_ms,a.id",&[("id",json!(r.id))])?;
        if !ids.is_empty() {
            links.insert(r.id, ids);
        }
    }
    put(&mut s, "coachReviews", reviews)?;
    put(&mut s, "coachRevisions", links)?;
    put(
        &mut s,
        "revisionNotes",
        rows::<RevisionNote>(
            repo,
            "MATCH (r:RevisionNote) RETURN r.payload ORDER BY r.id",
            &[],
        )?,
    )?;
    put(
        &mut s,
        "resume",
        rows::<ResumePoint>(
            repo,
            "MATCH (r:DeskResume {id:'last-study'}) RETURN r.payload",
            &[],
        )?
        .pop(),
    )?;
    let mut finishes = BTreeMap::new();
    let mut exercises = BTreeMap::new();
    let mut skipped = BTreeMap::new();
    let mut schedules = Vec::new();
    for r in rows::<ReturnPractice>(
        repo,
        "MATCH (r:ReturnPractice) RETURN r.payload ORDER BY r.finished_day,r.key",
        &[],
    )? {
        let key = format!("{}/{}", r.lesson, r.exercise);
        let skipped_day = repo.engine()?.query(
            "MATCH (r:ReturnPractice {key:$key}) WHERE r.skipped_day IS NOT NULL RETURN toString(r.skipped_day)",
            &[("key",json!(key))]
        )?.first().map(|s| s.parse::<i32>()).transpose()?;
        if let Some(day) = skipped_day {
            skipped.insert(r.lesson.clone(), day);
        } else {
            skipped.remove(&r.lesson);
        }
        finishes.insert(r.lesson.clone(), r.finished_day);
        exercises.insert(r.lesson.clone(), r.exercise.clone());
        schedules.push(Schedule {
            practice: r,
            skipped_day,
        });
    }
    put(&mut s, "returnSchedules", schedules)?;
    put(&mut s, "finishes", finishes)?;
    put(&mut s, "finishExercises", exercises)?;
    put(&mut s, "skippedReturns", skipped)?;
    let mut projects = BTreeMap::new();
    for proj in repo.engine()?.query(
        "MATCH (p:Project)-[:USES]->(:Skill) RETURN DISTINCT p.id",
        &[],
    )? {
        let ids = repo.engine()?.query(
            "MATCH (p:Project {id:$id})-[:USES]->(s:Skill) RETURN s.id",
            &[("id", json!(proj))],
        )?;
        projects.insert(proj, ids);
    }
    put(&mut s, "projectSkills", projects)?;
    Ok(Book {
        format: FORMAT.into(),
        version: if s.contains_key("comparisons")
            || s.contains_key("readerTrials")
            || s.contains_key("tileStudies")
        {
            2
        } else {
            1
        },
        pages,
        settings: s,
        media,
    })
}
// Native changes may append an answer after import. Reattach date/image provenance only
// while the answer at the same historical position still matches its original contents.
fn export_document(repo: &mut Repository) -> Result<Value> {
    let mut book = serde_json::to_value(snapshot(repo)?)?;
    let mut extended = false;
    for page in book["pages"]
        .as_array_mut()
        .context("Invalid sketchbook snapshot")?
    {
        let Some(mut metadata) = rows::<serde_json::Map<String, Value>>(
            repo, "MATCH (a:Attempt {id:$id}) WHERE a.exchange_metadata IS NOT NULL RETURN a.exchange_metadata",
            &[("id", page["id"].clone())],
        )?.pop() else { continue };
        if let Some(Value::Array(original)) = metadata.remove("answers") {
            let mut index = 0;
            let mut attach = |answer: &mut Value| {
                let Some(prior) = original.get(index) else {
                    return;
                };
                index += 1;
                if ["source", "outcome", "observation"]
                    .iter()
                    .all(|k| answer[*k] == prior[*k])
                {
                    for key in ["checked_at_ms", "previous_image"] {
                        if let Some(v) = prior.get(key) {
                            answer[key] = v.clone();
                        }
                    }
                }
            };
            if let Some(history) = page["previous_answers"].as_array_mut() {
                for h in history {
                    attach(h);
                }
            }
            attach(&mut page["judgment"]);
        }
        for (k, v) in metadata {
            page[k] = v;
        }
        extended = true;
    }
    if extended {
        book["version"] = json!(2);
    }
    Ok(book)
}

impl Library {
    pub async fn export_exchange(&self, path: PathBuf) -> Result<()> {
        self.dispatch(move |repo| {
            let parent = path
                .parent()
                .context("Choose a file for the sketchbook")?
                .canonicalize()?;
            ensure!(
                !parent.starts_with(repo.root.canonicalize()?),
                "Export outside the learner library"
            );
            let mut file = NamedTempFile::new_in(parent)?;
            serde_json::to_writer(&mut file, &export_document(repo)?)?;
            file.flush()?;
            file.as_file().sync_all()?;
            file.persist_noclobber(path)
                .context("Choose a new sketchbook filename")?;
            Ok(())
        })
        .await
    }
    pub async fn restore_exchange(path: PathBuf, dest: PathBuf) -> Result<()> {
        let (reply, result) = futures_channel::oneshot::channel();
        std::thread::Builder::new()
            .name("sketchbook-exchange".into())
            .spawn(move || {
                let _ = reply.send(futures::executor::block_on(restore(path, dest)));
            })?;
        result.await.context("Exchange worker stopped")?
    }
}
async fn restore(path: PathBuf, dest: PathBuf) -> Result<()> {
    if dest.try_exists()? {
        ensure!(
            dest.symlink_metadata()?.is_dir() && dest.read_dir()?.next().is_none(),
            "Choose a new or empty folder"
        );
    }
    let parent = dest
        .parent()
        .context("Choose a destination folder")?
        .canonicalize()?;
    let mut document: Value =
        serde_json::from_reader(std::io::BufReader::new(fs::File::open(path)?))?;
    ensure!(
        document["format"] == FORMAT && matches!(document["version"].as_u64(), Some(1 | 2)),
        "Unsupported sketchbook exchange file"
    );
    super::exchange_validate::validate(&document)?;
    let mut metadata = BTreeMap::new();
    let pages = document
        .get_mut("pages")
        .and_then(Value::as_array_mut)
        .context("Missing sketchbook pages")?;
    for page in pages.iter() {
        let id = page["id"].as_str().context("Missing drawing identity")?;
        let mut extra = serde_json::Map::new();
        for key in ["observation_date", "criterion_label", "supporting_checks"] {
            if let Some(value) = page.get(key) {
                extra.insert(key.into(), value.clone());
            }
        }
        let mut dates = Vec::new();
        if let Some(history) = page.get("previous_answers").and_then(Value::as_array) {
            dates.extend(history.iter().cloned());
        }
        dates.push(page["judgment"].clone());
        if dates
            .iter()
            .any(|v| v.get("checked_at_ms").is_some() || v.get("previous_image").is_some())
        {
            extra.insert("answers".into(), Value::Array(dates));
        }
        if !extra.is_empty() {
            metadata.insert(id.to_owned(), Value::Object(extra));
        }
    }
    let book: Book = serde_json::from_value(document)?;
    ensure!(
        book.format == FORMAT && matches!(book.version, 1 | 2),
        "Unsupported sketchbook exchange file"
    );
    let ids: BTreeSet<_> = book.pages.iter().map(|p| p.drawing.id).collect();
    ensure!(ids.len() == book.pages.len(), "Duplicate drawing IDs");
    let originals: BTreeSet<_> = book
        .pages
        .iter()
        .filter_map(|p| p.drawing.media.as_ref().map(|m| &m.digest))
        .collect();
    ensure!(
        originals == book.media.keys().collect(),
        "The sketchbook photo inventory is incomplete"
    );
    let stage = TempDir::new_in(&parent)?;
    let originals = TempDir::new_in(&parent)?;
    for (digest, b64) in book.media {
        ensure!(
            digest.len() == 64
                && digest.bytes().all(|b| b.is_ascii_hexdigit())
                && b64.len() <= 180000000,
            "Invalid photo in sketchbook"
        );
        let bytes = STANDARD.decode(b64)?;
        ensure!(
            format!("{:x}", Sha256::digest(&bytes)) == digest,
            "Invalid photo checksum"
        );
        fs::write(originals.path().join(digest), bytes)?;
    }
    let lib = Library::open(stage.path().into()).await?;
    for page in book.pages {
        let mut attempt = page.drawing;
        attempt.validate()?;
        let id = attempt.id;
        if let Some(m) = attempt.media.take() {
            let source = originals.path().join(&m.digest);
            let crop = page
                .framing
                .map(|pts| to_raster(pts, &source))
                .transpose()?;
            let id = lib.import_framed(attempt, source, crop).await?;
            ensure!(
                lib.attempt(id).await?.and_then(|a| a.media) == Some(m),
                "Stored image format differs from archive"
            );
        } else {
            ensure!(
                page.framing.is_none(),
                "Paper-only drawing has a photo crop"
            );
            lib.save(attempt).await?;
        }
        if !page.previous_answers.is_empty() {
            lib.dispatch(move|repo|repo.engine()?.transaction(|engine|{
                for answer in page.previous_answers {
                    ensure!(answer.outcome!=super::Outcome::Observed||!answer.observation.trim().is_empty(),"Invalid previous answer");
                    super::one(engine.query("MATCH (j:Judgment {id:$id}) SET j.revisions=coalesce(j.revisions,0)+1 CREATE (j)-[:PREVIOUS_ANSWER]->(:CheckAnswer {ordinal:j.revisions,payload:$answer}) RETURN j.id",
                        &[("id",json!(id)),("answer",json!(serde_json::to_string(&answer)?))])?)?;
                }
                Ok(())
            })).await?;
        }
    }
    for (id, extra) in metadata {
        lib.dispatch(move |repo| {
            super::one(repo.engine()?.query(
                "MATCH (a:Attempt {id:$id}) SET a.exchange_metadata=$payload RETURN a.id",
                &[
                    ("id", json!(id)),
                    ("payload", json!(serde_json::to_string(&extra)?)),
                ],
            )?)?;
            Ok(())
        })
        .await?;
    }
    restore_settings(&lib, book.settings).await?;
    lib.close().await?;
    super::archive::sync_tree(stage.path())?;
    fs::rename(stage.path(), &dest)?;
    fs::File::open(parent)?.sync_all()?;
    Ok(())
}
async fn restore_settings(lib: &Library, s: Settings) -> Result<()> {
    if let Some(resume) = setting::<Option<ResumePoint>>(&s, "resume")? {
        lib.checkpoint(resume).await?;
    }
    lib.set_edition(setting(&s, "edition")?).await?;
    for flow in setting::<Vec<Vec<Uuid>>>(&s, "flows")? {
        lib.save_paper_flow(flow).await?;
    }
    for (id, notes) in setting::<BTreeMap<Uuid, Vec<String>>>(&s, "readerNotes")? {
        for note in notes {
            lib.add_reader_note(id, note).await?;
        }
    }
    for note in setting::<Vec<RevisionNote>>(&s, "revisionNotes")? {
        lib.keep_revision_note(note).await?;
    }
    for review in setting::<Vec<SavedReview>>(&s, "coachReviews")? {
        lib.keep_review(review).await?;
    }
    for (id, links) in setting::<BTreeMap<Uuid, Vec<Uuid>>>(&s, "coachRevisions")? {
        for link in links {
            lib.link_review_revision(id, link).await?;
        }
    }
    let exercises: BTreeMap<String, String> = setting(&s, "finishExercises")?;
    let skipped: BTreeMap<String, i32> = setting(&s, "skippedReturns")?;
    for schedule in setting::<Vec<Schedule>>(&s, "returnSchedules")? {
        let practice = schedule.practice;
        if exercises.get(&practice.lesson) == Some(&practice.exercise) {
            continue;
        }
        lib.finish_for_return(practice.clone()).await?;
        if let Some(day) = schedule.skipped_day {
            lib.skip_return(practice, day).await?;
        }
    }
    for (lesson, day) in setting::<BTreeMap<String, i32>>(&s, "finishes")? {
        if let Some(exercise) = exercises.get(&lesson) {
            let r = ReturnPractice {
                lesson: lesson.clone(),
                exercise: exercise.clone(),
                finished_day: day,
            };
            lib.finish_for_return(r.clone()).await?;
            if let Some(skip) = skipped.get(&lesson) {
                lib.skip_return(r, *skip).await?;
            }
        }
    }
    for (project, skills) in setting::<BTreeMap<String, Vec<String>>>(&s, "projectSkills")? {
        for skill in skills {
            lib.register_project_skill(project.clone(), skill).await?;
        }
    }
    lib.dispatch(move |repo| {
        repo.engine()?.query(
            "MERGE (w:WebExchange {id:$id}) SET w.payload=$payload RETURN w.id",
            &[
                ("id", json!(EXTRA)),
                ("payload", json!(serde_json::to_string(&s)?)),
            ],
        )?;
        Ok(())
    })
    .await
}
