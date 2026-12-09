//! The sketchbook's asynchronous, single-writer learner library.
mod archive;
mod engine;
mod evidence;
mod exchange;
mod exchange_validate;
pub mod flows;
pub mod suggestions;
pub use evidence::SkillEvidence;
mod media;
mod orientation;
pub use orientation::raster_corners;
mod reviews;
pub use reviews::{RevisionNote, SavedReview};
mod thumbnail;
pub use thumbnail::THUMBNAIL_MAX_SIDE;
pub mod straighten;
pub use straighten::{PageCorners, STRAIGHTENED_LONG_SIDE};
mod model;

pub use model::{
    Attempt, Judgment, JudgmentSource, MediaRef, Outcome, PendingSave, PracticeMode, ResumePoint,
    Uuid, next_page,
};

use anyhow::{Context, Result, bail, ensure};
use directories::ProjectDirs;
use engine::Engine;
use futures_channel::oneshot;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};
use std::{fs, thread};

type Job = Box<dyn FnOnce(&mut Repository) + Send>;
/// Derived-image work for the thumbnail thread, given the library root.
type PreviewJob = Box<dyn FnOnce(&Path) + Send>;

/// Platform studio directory for the library and local preferences.
pub fn data_directory() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os("DLE_STUDIO_DATA_DIR") {
        let path = PathBuf::from(dir);
        ensure!(
            path.is_absolute(),
            "DLE_STUDIO_DATA_DIR requires an absolute path"
        );
        return Ok(path);
    }
    let dirs = ProjectDirs::from("org", "DrawLikeEscher", "Drawing Studio")
        .context("Cannot locate the learner data directory")?;
    Ok(dirs.data_local_dir().to_owned())
}

enum Command {
    Run(Job),
    Close(oneshot::Sender<()>),
}

/// Dropping the final library handle must finish the native engine's checkpoint before
/// process exit. The command queue is unbounded, so signalling close never waits on a job.
struct LibraryWriter {
    commands: mpsc::Sender<Command>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Drop for LibraryWriter {
    fn drop(&mut self) {
        let (reply, _) = oneshot::channel();
        let _ = self.commands.send(Command::Close(reply));
        if let Some(worker) = self.thread.take()
            && worker.join().is_err()
        {
            eprintln!("The learner library worker stopped unexpectedly.");
        }
    }
}

/// All clones submit to the same ordered worker queue. Database handles never cross threads.
/// Thumbnails are made on a second thread so a wall of previews never delays a save.
#[derive(Clone)]
pub struct Library {
    writer: Arc<LibraryWriter>,
    previews: mpsc::Sender<PreviewJob>,
}

impl Library {
    pub async fn open_default() -> Result<Self> {
        Self::open(data_directory()?.join("library")).await
    }

    pub async fn open(root: PathBuf) -> Result<Self> {
        let (commands, incoming) = mpsc::channel();
        let (ready, result) = oneshot::channel();
        let preview_root = root.clone();
        let worker = thread::Builder::new()
            .name("learner-library".into())
            .spawn(move || {
                let mut repo = match Repository::open(root) {
                    Ok(repo) => repo,
                    Err(error) => {
                        let _ = ready.send(Err(error));
                        return;
                    }
                };
                if ready.send(Ok(())).is_err() {
                    return;
                }
                for command in incoming {
                    match command {
                        Command::Run(job) => job(&mut repo),
                        Command::Close(reply) => {
                            drop(repo);
                            let _ = reply.send(());
                            return;
                        }
                    }
                }
            })?;
        let writer = Arc::new(LibraryWriter {
            commands,
            thread: Some(worker),
        });
        result
            .await
            .context("Learner library worker stopped while opening")??;
        let (previews, requests) = mpsc::channel::<PreviewJob>();
        thread::Builder::new()
            .name("learner-thumbnails".into())
            .spawn(move || {
                for job in requests {
                    job(&preview_root);
                }
            })?;
        Ok(Self { writer, previews })
    }

    async fn dispatch<T: Send + 'static>(
        &self,
        work: impl FnOnce(&mut Repository) -> Result<T> + Send + 'static,
    ) -> Result<T> {
        let (reply, result) = oneshot::channel();
        self.writer
            .commands
            .send(Command::Run(Box::new(move |repo| {
                let _ = reply.send(work(repo));
            })))
            .map_err(|_| anyhow::anyhow!("Learner library is closed"))?;
        result.await.context("Learner library worker stopped")?
    }

    pub async fn save(&self, attempt: Attempt) -> Result<Uuid> {
        self.dispatch(move |repo| repo.save(&attempt)).await
    }

    /// Import and decode the original on the worker, then commit the complete drawing.
    pub async fn import_and_save(&self, attempt: Attempt, source: PathBuf) -> Result<Uuid> {
        self.import_framed(attempt, source, None).await
    }

    /// Commit the original and this particular drawing's framing together. Corners
    /// are in encoded raster space, as in pending saves from earlier releases.
    pub async fn import_framed(
        &self,
        mut attempt: Attempt,
        source: PathBuf,
        corners: Option<PageCorners>,
    ) -> Result<Uuid> {
        self.dispatch(move |repo| {
            attempt.validate()?;
            // A crash after commit can leave an acknowledged source outside the
            // library gone. Its matching durable intent identifies this retry.
            if let Some(pending) = repo.pending()?
                && pending.attempt == attempt
                && pending.photo.as_ref() == Some(&source)
                && pending.page_corners == corners
                && let Some(mut saved) = repo.attempt(attempt.id)?
            {
                let media = saved
                    .media
                    .take()
                    .context("Saved drawing has no imported image")?;
                saved.media = attempt.media.clone();
                ensure!(saved == attempt, "This drawing ID has different saved data");
                let framing = repo.frame(&media, corners.as_ref())?;
                // A pre-change interrupted save may have linked the image before applying
                // the crop. Pin its confirmed choice even when the source has moved.
                repo.pin_framing(attempt.id, &media, framing.as_ref())?;
                return Ok(attempt.id);
            }
            let media = media::stage(&repo.root, &source)?;
            attempt.media = Some(media.clone());
            let framing = repo.frame(&media, corners.as_ref())?;
            if let Some(existing) = repo.attempt(attempt.id)? {
                ensure!(
                    existing == attempt && repo.drawing_framing(attempt.id, &media)? == framing,
                    "This drawing already exists with different data or framing"
                );
            }
            let saved = repo.save_framed(&attempt, framing.as_ref())?;
            media::committed(&repo.root, &media)?;
            Ok(saved)
        })
        .await
    }

    pub async fn media_path(&self, media: MediaRef) -> Result<PathBuf> {
        self.dispatch(move |repo| media_path(&repo.root, &media))
            .await
    }

    /// The cached true-ratio JPEG preview of an imported drawing, at most
    /// [`THUMBNAIL_MAX_SIDE`] pixels on its longest side. A missing preview is
    /// rebuilt from the original first, so a restored library fills in on demand.
    pub async fn thumbnail_path(&self, media: MediaRef) -> Result<PathBuf> {
        self.derive(move |root| thumbnail::ensure_for(root, &media))
            .await
    }

    /// Display or export the image framed for this drawing. Historic entries without a
    /// framing choice use the shared crop recorded by their release.
    pub async fn drawing_display_path(&self, id: Uuid, media: MediaRef) -> Result<PathBuf> {
        self.drawing_picture(Some(id), media, false).await
    }

    pub async fn drawing_thumbnail_path(&self, id: Uuid, media: MediaRef) -> Result<PathBuf> {
        self.drawing_picture(Some(id), media, true).await
    }

    async fn drawing_picture(
        &self,
        id: Option<Uuid>,
        media: MediaRef,
        thumbnail: bool,
    ) -> Result<PathBuf> {
        let record = self
            .dispatch({
                let media = media.clone();
                move |repo| match id {
                    Some(id) => repo.drawing_framing(id, &media),
                    None => repo.straightened(&media),
                }
            })
            .await?;
        self.derive(move |root| {
            let original = media_path(root, &media)?;
            let source = match record {
                Some(record) => {
                    straighten::ensure_for(root, &media, &record).unwrap_or_else(|error| {
                        eprintln!("Could not rebuild the page crop: {error:#}");
                        original.clone()
                    })
                }
                None => original.clone(),
            };
            let orientation = orientation::read(&original)?;
            if thumbnail {
                thumbnail::from_path(root, &source, orientation)
            } else {
                Ok(
                    orientation::display(root, &source, orientation).unwrap_or_else(|error| {
                        eprintln!(
                            "Could not prepare the upright copy. Showing the source: {error:#}"
                        );
                        source
                    }),
                )
            }
        })
        .await
    }

    async fn derive(
        &self,
        work: impl FnOnce(&Path) -> Result<PathBuf> + Send + 'static,
    ) -> Result<PathBuf> {
        let (reply, result) = oneshot::channel();
        self.previews
            .send(Box::new(move |root| {
                let _ = reply.send(work(root));
            }))
            .map_err(|_| anyhow::anyhow!("Learner library is closed"))?;
        result.await.context("Learner thumbnail worker stopped")?
    }

    /// Straighten an imported photo to the page corners the learner accepted or marked.
    /// The original stays as it was; its Media node records the corners, and the
    /// scale-matched derivative is written under `media/straightened/`. Marking the same
    /// photo again replaces the derivative. Returns the derivative's path.
    pub async fn straighten(&self, media: MediaRef, corners: PageCorners) -> Result<PathBuf> {
        self.dispatch(move |repo| {
            let (record, path) = straighten::write(&repo.root, &media, &corners)?;
            let previous = repo.straightened(&media)?;
            let rows = repo.engine()?.query(
                include_str!("../queries/straighten_media.cypher"),
                &[
                    ("digest", json!(media.digest)),
                    ("relative_path", json!(media.relative_path)),
                    ("straightened", json!(serde_json::to_string(&record)?)),
                ],
            )?;
            ensure!(rows.len() == 1, "This photo is not in the library");
            if let Some(previous) = previous
                && previous.path != record.path
            {
                // A drawing can retain this crop even if a legacy caller updates the shared crop.
                let kept = repo.engine()?.query(
                    "MATCH (:Attempt)-[r:SHOWS]->(:Media) WHERE r.framing=$prior RETURN r.framing LIMIT 1",
                    &[("prior", json!(serde_json::to_string(&previous)?))],
                )?;
                if kept.is_empty() {let _ = straighten::remove(&repo.root, &previous.path);}
            }
            Ok(path.canonicalize()?)
        })
        .await
    }

    /// The page corners an imported photo was straightened to, if any, to the nearest
    /// thousandth of a pixel.
    pub async fn page_corners(&self, media: MediaRef) -> Result<Option<PageCorners>> {
        self.dispatch(move |repo| Ok(repo.straightened(&media)?.map(|r| r.corners())))
            .await
    }

    /// The picture to compare: the straightened page when the photo was straightened,
    /// otherwise the original. A missing derivative is rebuilt from the original and its
    /// recorded corners first. If that fails the original is returned, because a derived
    /// file never hides the learner's drawing.
    pub async fn display_path(&self, media: MediaRef) -> Result<PathBuf> {
        self.drawing_picture(None, media, false).await
    }

    pub async fn prepare_save(&self, pending: PendingSave) -> Result<()> {
        self.dispatch(move |repo| {
            pending.attempt.validate()?;
            if let Some(path) = &pending.photo {
                ensure!(
                    path.is_absolute(),
                    "The pending photo path must be absolute"
                );
            }
            let params = [
                ("attempt_id", json!(pending.attempt.id)),
                ("payload", json!(serde_json::to_string(&pending)?)),
            ];
            let rows = repo
                .engine()?
                .query(include_str!("../queries/prepare_save.cypher"), &params)?;
            ensure!(
                rows.len() == 1,
                "Finish or discard the pending drawing before preparing another save"
            );
            Ok(())
        })
        .await
    }

    pub async fn pending_save(&self) -> Result<Option<PendingSave>> {
        self.dispatch(|repo| repo.pending()).await
    }

    pub async fn clear_pending(&self, id: Uuid) -> Result<()> {
        self.dispatch(move |repo| {
            repo.engine()?.query(
                include_str!("../queries/clear_pending.cypher"),
                &[("attempt_id", json!(id))],
            )?;
            Ok(())
        })
        .await
    }

    pub async fn checkpoint(&self, cursor: ResumePoint) -> Result<()> {
        self.dispatch(move |repo| {
            cursor.validate()?;
            one(repo.engine()?.query(
                include_str!("../queries/checkpoint.cypher"),
                &[("payload", json!(serde_json::to_string(&cursor)?))],
            )?)?;
            Ok(())
        })
        .await
    }

    pub async fn resume_point(&self) -> Result<Option<ResumePoint>> {
        self.dispatch(|repo| {
            let rows = repo
                .engine()?
                .query(include_str!("../queries/resume.cypher"), &[])?;
            rows.first()
                .map(|s| serde_json::from_str(s).context("Read saved desk position"))
                .transpose()
        })
        .await
    }

    pub async fn attempt(&self, id: Uuid) -> Result<Option<Attempt>> {
        self.dispatch(move |repo| repo.attempt(id)).await
    }

    /// Most recent stored pages whose versioned criterion assessed this skill.
    pub async fn recent_for_skill(&self, skill: String, limit: usize) -> Result<Vec<Attempt>> {
        self.dispatch(move |repo| {
            let rows = repo.engine()?.query(
                "MATCH (a:Attempt)-[:HAS_EVIDENCE]->(:Judgment)-[:AGAINST]->(:CriterionVersion) \
                 -[:ASSESSES]->(:Skill {id:$skill}) \
                 RETURN a.payload AS payload ORDER BY a.captured_at_ms DESC, a.id LIMIT $limit",
                &[
                    ("skill", json!(skill)),
                    ("limit", json!(i64::try_from(limit)?)),
                ],
            )?;
            decode_attempts(rows)
        })
        .await
    }

    pub async fn history(&self, limit: usize) -> Result<Vec<Attempt>> {
        self.dispatch(move |repo| {
            let rows = repo.engine()?.query(
                "MATCH (a:Attempt) RETURN a.payload AS payload ORDER BY a.captured_at_ms DESC, a.id LIMIT $limit",
                &[("limit", json!(i64::try_from(limit)?))],
            )?;
            decode_attempts(rows)
        }).await
    }

    /// The page reference to offer for the next drawing, after the latest saved page.
    /// A third attempt starts after two distinct saved drawings in this lesson.
    /// Exercise and lesson versions continue to identify the same learner work.
    pub async fn rehearsed_lessons(&self) -> Result<std::collections::HashSet<String>> {
        self.dispatch(|repo| {
            let rows = repo.engine()?.query(
                "MATCH (a:Attempt)-[:TRIED]->(e:ExerciseVersion) WITH e.lesson_id AS lesson, count(DISTINCT a.id) AS attempts WHERE attempts >= 2 RETURN lesson",
                &[],
            )?;
            Ok(rows.into_iter().collect())
        }).await
    }

    pub async fn next_page(&self) -> Result<String> {
        self.dispatch(|repo| {
            let rows = repo
                .engine()?
                .query(include_str!("../queries/last_page.cypher"), &[])?;
            Ok(next_page(rows.first().map(String::as_str)))
        })
        .await
    }

    /// Answer an unreviewed drawing. An uncertain answer can be revisited with the exact
    /// judgment the learner opened on screen.
    pub async fn review_judgment(&self, id: Uuid, judgment: Judgment) -> Result<Attempt> {
        self.answer_check(id, None, judgment).await
    }

    pub async fn reassess_judgment(
        &self,
        id: Uuid,
        previous: Judgment,
        judgment: Judgment,
    ) -> Result<Attempt> {
        self.answer_check(id, Some(previous), judgment).await
    }

    async fn answer_check(
        &self,
        id: Uuid,
        expected: Option<Judgment>,
        judgment: Judgment,
    ) -> Result<Attempt> {
        self.dispatch(move |repo| {
            ensure!(judgment.outcome != Outcome::Unreviewed, "Choose what the check found");
            ensure!(
                repo.pending()?.is_none_or(|pending| pending.attempt.id != id),
                "Finish the interrupted save of this drawing first"
            );
            let mut attempt = repo.attempt(id)?.context("This drawing was not found")?;
            let previous = &attempt.judgment;
            ensure!(
                match &expected {
                    Some(expected) => expected == previous && previous.outcome == Outcome::Uncertain,
                    None => previous.outcome == Outcome::Unreviewed,
                },
                "This check has changed. Open the drawing to see the current answer."
            );
            ensure!(previous != &judgment, "The same answer is already recorded.");
            let prior = serde_json::to_string(&attempt)?;
            let archive = previous.outcome != Outcome::Unreviewed || !previous.observation.is_empty();
            let previous_answer = serde_json::to_string(previous)?;
            attempt.judgment = judgment;
            attempt.validate()?;
            repo.engine()?.transaction(|engine| {
                if archive {
                    one(engine.query(
                        "MATCH (j:Judgment {id:$attempt_id})
                         SET j.revisions=coalesce(j.revisions,0)+1
                         CREATE (j)-[:PREVIOUS_ANSWER]->(:CheckAnswer {ordinal:j.revisions, payload:$answer})
                         RETURN j.id",
                        &[("attempt_id", json!(id)), ("answer", json!(previous_answer))],
                    )?)?;
                }
                one(engine.query(
                    include_str!("../queries/review_judgment.cypher"),
                    &[
                        ("attempt_id", json!(id)),
                        ("prior", json!(prior)),
                        ("payload", json!(serde_json::to_string(&attempt)?)),
                        ("source", json!(attempt.judgment.source)),
                        ("outcome", json!(attempt.judgment.outcome)),
                        ("observation", json!(attempt.judgment.observation)),
                    ],
                )?)?;
                Ok(())
            })?;
            Ok(attempt)
        }).await
    }

    /// Prior judgments of this drawing in the order they were recorded.
    pub async fn previous_answers(&self, id: Uuid) -> Result<Vec<Judgment>> {
        self.dispatch(move |repo| {
            repo.engine()?
                .query(
                    "MATCH (:Judgment {id:$id})-[:PREVIOUS_ANSWER]->(h:CheckAnswer)
                 RETURN h.payload ORDER BY h.ordinal",
                    &[("id", json!(id))],
                )?
                .iter()
                .map(|row| Ok(serde_json::from_str(row)?))
                .collect()
        })
        .await
    }

    pub async fn portfolio(&self) -> Result<Vec<Attempt>> {
        self.dispatch(|repo| decode_attempts(repo.engine()?.query(
            "MATCH (a:Attempt) RETURN a.payload AS payload ORDER BY a.captured_at_ms DESC, a.id", &[]
        )?)).await
    }

    pub async fn add_reader_note(&self, id: Uuid, text: String) -> Result<()> {
        let text = text.trim().to_owned();
        ensure!(!text.is_empty(), "Enter the reader’s feedback");
        self.dispatch(move |repo| {
            let rows = repo.engine()?.query(
                "MATCH (a:Attempt {id:$id}) OPTIONAL MATCH (a)-[:HAS_READER_NOTE]->(old:ReaderNote)
                 WITH a,count(old) AS ordinal MERGE (a)-[:HAS_READER_NOTE]->(n:ReaderNote {text:$text})
                 ON CREATE SET n.ordinal=ordinal RETURN n.text AS text",
                &[("id",json!(id)),("text",json!(text))])?;
            ensure!(rows.len() == 1,"The drawing for this reader note was not found");
            Ok(())
        }).await
    }

    pub async fn reader_notes(&self, id: Uuid) -> Result<Vec<String>> {
        self.dispatch(move |repo| repo.engine()?.query(
            "MATCH (:Attempt {id:$id})-[:HAS_READER_NOTE]->(n:ReaderNote) RETURN n.text AS text ORDER BY n.ordinal,n.text",
            &[("id",json!(id))])).await
    }

    pub async fn edition(&self) -> Result<Vec<Uuid>> {
        self.dispatch(|repo| {
            let rows = repo.engine()?.query(
                "MATCH (:Edition {id:'sketchbook'})-[r:INCLUDES]->(a:Attempt) RETURN a.id AS id ORDER BY r.position", &[])?;
            rows.iter().map(|id| Uuid::parse_str(id).context("Read edition study ID")).collect()
        }).await
    }

    pub async fn set_edition(&self, ids: Vec<Uuid>) -> Result<()> {
        self.dispatch(move |repo| {
            ensure!(ids.iter().collect::<std::collections::HashSet<_>>().len() == ids.len(), "Each drawing may appear once in an edition");
            repo.engine()?.transaction(|engine| {
                one(engine.query("MERGE (e:Edition {id:'sketchbook'}) RETURN e.id AS id", &[])?)?;
                engine.query("MATCH (:Edition {id:'sketchbook'})-[r:INCLUDES]->(:Attempt) DELETE r", &[])?;
                for (position,id) in ids.iter().enumerate() {
                    let rows = engine.query(
                        "MATCH (e:Edition {id:'sketchbook'}),(a:Attempt {id:$id}) CREATE (e)-[:INCLUDES {position:$position}]->(a) RETURN a.id AS id",
                        &[("id",json!(id)),("position", json!(i64::try_from(position)?))])?;
                    ensure!(rows.len() == 1, "An edition drawing could not be found: {id}");
                }
                Ok(())
            })
        }).await
    }

    pub async fn progress(&self) -> Result<Vec<SkillEvidence>> {
        self.progress_excluding(Vec::new()).await
    }

    /// Read the evidence for the installed curriculum, preserving the original drawings
    /// and judgments when a worked example or drill is excluded.
    pub async fn progress_excluding(
        &self,
        excluded: Vec<suggestions::NotEvidence>,
    ) -> Result<Vec<SkillEvidence>> {
        let keys = suggestions::NotEvidence::keys(&excluded)?;
        self.dispatch(move |repo| {
            let rows = repo.engine()?.query(
                include_str!("../queries/skill_evidence.cypher"),
                &[("excluded", json!(keys))],
            )?;
            Ok(evidence::group(decode_attempts(rows)?))
        })
        .await
    }

    pub async fn register_project_skill(&self, project_id: String, skill_id: String) -> Result<()> {
        self.dispatch(move |repo| {
            model::validate_id(&project_id)?;
            model::validate_id(&skill_id)?;
            one(repo.engine()?.query(
                include_str!("../queries/project_skill.cypher"),
                &[
                    ("project_id", json!(project_id)),
                    ("skill_id", json!(skill_id)),
                ],
            )?)?;
            Ok(())
        })
        .await
    }

    pub async fn prior_studies(&self, project_id: String, limit: usize) -> Result<Vec<Attempt>> {
        self.dispatch(move |repo| {
            model::validate_id(&project_id)?;
            let rows = repo.engine()?.query(
                include_str!("../queries/prior_studies.cypher"),
                &[
                    ("project_id", json!(project_id)),
                    ("limit", json!(i64::try_from(limit)?)),
                ],
            )?;
            decode_attempts(rows)
        })
        .await
    }

    /// Flush queued work and release the writer, including when another clone exists.
    pub async fn close(self) -> Result<()> {
        let (reply, result) = oneshot::channel();
        self.writer
            .commands
            .send(Command::Close(reply))
            .map_err(|_| anyhow::anyhow!("Learner library is closed"))?;
        result.await.context("Learner library worker stopped")
    }
}

fn decode_attempts(rows: Vec<String>) -> Result<Vec<Attempt>> {
    rows.into_iter()
        .map(|row| serde_json::from_str(&row).context("Read saved drawing"))
        .collect()
}

fn one(rows: Vec<String>) -> Result<String> {
    ensure!(
        rows.len() == 1,
        "The stored exercise, criterion or media reference conflicts with this drawing"
    );
    Ok(rows.into_iter().next().expect("checked result length"))
}

struct LibraryLease(fs::File);

impl LibraryLease {
    fn acquire(root: &Path) -> Result<Self> {
        let file = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(root.join("library.lock"))?;
        file.try_lock()
            .context("This learner library is already open in another studio")?;
        Ok(Self(file))
    }
}

impl Drop for LibraryLease {
    fn drop(&mut self) {
        // Close alone keeps the lock alive if another thread has just forked a child
        // that inherited our file description and has not yet called exec.
        if let Err(error) = self.0.unlock() {
            eprintln!("Could not unlock the learner library: {error}");
        }
    }
}

struct Repository {
    // Rust drops fields in declaration order: checkpoint before releasing the lease.
    engine: Option<Engine>,
    _lease: LibraryLease,
    root: PathBuf,
}

impl Repository {
    fn open(root: PathBuf) -> Result<Self> {
        fs::create_dir_all(&root).context("Create learner library directory")?;
        let lease = LibraryLease::acquire(&root)?;
        let mut engine = Engine::open(&root.join("learner"))?;
        for statement in include_str!("../queries/schema.cypher")
            .split(';')
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            engine.query(statement, &[])?;
        }
        // Earlier Atlas attempts had neither a project link nor a project in their payload.
        // An interrupted save can still retry its original payload after this repair.
        engine.query(
            "MATCH (a:Attempt)-[:TRIED]->(:ExerciseVersion {lesson_id:'atlas-block'})
             WHERE NOT EXISTS { MATCH (a)-[:IN_PROJECT]->(:Project) }
             MERGE (p:Project {id:'atlas-block'}) MERGE (a)-[:IN_PROJECT]->(p)",
            &[],
        )?;
        let paths = engine.query(
            "MATCH (:Attempt)-[:SHOWS]->(m:Media) RETURN DISTINCT m.relative_path AS path",
            &[],
        )?;
        // Straightened photos are derived data: their cleanup never blocks opening.
        let _ = (|| -> Result<()> {
            let mut rows = engine.query(
                "MATCH (m:Media) WHERE m.straightened IS NOT NULL RETURN m.straightened AS framing",
                &[],
            )?;
            rows.extend(engine.query(
                "MATCH (:Attempt)-[r:SHOWS]->(:Media) WHERE r.framing IS NOT NULL AND r.framing <> 'null' RETURN r.framing AS framing",
                &[],
            )?);
            let kept = rows
                .iter()
                .map(|row| Ok(serde_json::from_str::<straighten::Straightened>(row)?.path))
                .collect::<Result<std::collections::HashSet<_>>>()?;
            straighten::reconcile(&root, &kept)
        })();
        media::reconcile(&root, paths.into_iter().collect())?;
        Ok(Self {
            root,
            engine: Some(engine),
            _lease: lease,
        })
    }

    fn engine(&mut self) -> Result<&mut Engine> {
        if self.engine.is_none() {
            self.engine = Some(Engine::open(&self.root.join("learner"))?);
        }
        self.engine.as_mut().context("Open the learner graph")
    }

    fn attempt(&mut self, id: Uuid) -> Result<Option<Attempt>> {
        let rows = self.engine()?.query(
            include_str!("../queries/find_attempt.cypher"),
            &[("attempt_id", json!(id))],
        )?;
        rows.first()
            .map(|s| serde_json::from_str(s).context("Read saved drawing"))
            .transpose()
    }

    fn straightened(&mut self, media: &MediaRef) -> Result<Option<straighten::Straightened>> {
        media.validate()?;
        let rows = self.engine()?.query(
            include_str!("../queries/straightened.cypher"),
            &[
                ("digest", json!(media.digest)),
                ("relative_path", json!(media.relative_path)),
            ],
        )?;
        rows.first()
            .map(|s| serde_json::from_str(s).context("Read the straightened photo record"))
            .transpose()
    }

    fn pending(&mut self) -> Result<Option<PendingSave>> {
        let rows = self
            .engine()?
            .query(include_str!("../queries/pending_save.cypher"), &[])?;
        rows.first()
            .map(|s| serde_json::from_str(s).context("Read pending save"))
            .transpose()
    }

    fn frame(
        &self,
        media: &MediaRef,
        corners: Option<&PageCorners>,
    ) -> Result<Option<straighten::Straightened>> {
        let path = media_path(&self.root, media)?;
        corners
            .map(|corners| {
                let (w, h) = image::image_dimensions(&path)?;
                straighten::framing_record(media, corners, w, h)
            })
            .transpose()
    }

    fn drawing_framing(
        &mut self,
        id: Uuid,
        media: &MediaRef,
    ) -> Result<Option<straighten::Straightened>> {
        let row = one(self.engine()?.query(
            include_str!("../queries/drawing_framing.cypher"),
            &[
                ("id", json!(id)),
                ("digest", json!(media.digest)),
                ("path", json!(media.relative_path)),
            ],
        )?)?;
        serde_json::from_str(&row).context("Read drawing framing")
    }

    fn pin_framing(
        &mut self,
        id: Uuid,
        media: &MediaRef,
        frame: Option<&straighten::Straightened>,
    ) -> Result<()> {
        let serialized = serde_json::to_string(&frame)?;
        one(self.engine()?.query(
            include_str!("../queries/pin_framing.cypher"),
            &[
                ("id", json!(id)),
                ("digest", json!(media.digest)),
                ("framing", json!(serialized)),
            ],
        )?)
        .context("This drawing already has a different framing")?;
        Ok(())
    }

    fn save(&mut self, attempt: &Attempt) -> Result<Uuid> {
        self.save_framed(attempt, None)
    }

    fn save_framed(
        &mut self,
        attempt: &Attempt,
        frame: Option<&straighten::Straightened>,
    ) -> Result<Uuid> {
        attempt.validate()?;
        let payload = serde_json::to_string(attempt)?;
        if let Some(media) = &attempt.media {
            media_path(&self.root, media)?;
        }
        let base = format!("{}/{}/", attempt.lesson_id, attempt.version);
        let params: &[(&str, Value)] = &[
            ("attempt_id", json!(attempt.id)),
            ("payload", json!(payload)),
            ("captured_at_ms", json!(attempt.captured_at_ms)),
            ("version", json!(attempt.version)),
            ("lesson_id", json!(attempt.lesson_id)),
            ("exercise_id", json!(attempt.exercise_id)),
            (
                "exercise_key",
                json!(format!("{base}{}", attempt.exercise_id)),
            ),
            (
                "criterion_key",
                json!(format!("{base}{}", attempt.criterion_id)),
            ),
            ("criterion_id", json!(attempt.criterion_id)),
            ("criterion_prompt", json!(attempt.criterion_prompt)),
            ("skill_id", json!(attempt.skill_id)),
            ("mode", json!(attempt.mode)),
            ("practice_only", json!(attempt.practice_only)),
            ("caption", json!(attempt.caption)),
            ("paper_page", json!(attempt.paper_page)),
            ("source", json!(attempt.judgment.source)),
            ("outcome", json!(attempt.judgment.outcome)),
            ("observation", json!(attempt.judgment.observation)),
        ];
        self.engine()?.transaction(|engine| {
            let stored =
                engine.query(include_str!("../queries/find_attempt.cypher"), &params[..1])?;
            match stored.as_slice() {
                [prior] if *prior == payload => return Ok(attempt.id),
                [] => {}
                _ => bail!("This drawing ID already exists with different data"),
            }
            one(engine.query(include_str!("../queries/exercise.cypher"), params)?)?;
            one(engine.query(include_str!("../queries/create_attempt.cypher"), params)?)?;
            if let Some(id) = attempt.project_context() {
                one(engine.query(
                    include_str!("../queries/attach_project.cypher"),
                    &[("attempt_id", json!(attempt.id)), ("project_id", json!(id))],
                )?)?;
            }
            if let Some(media) = &attempt.media {
                one(engine.query(
                    include_str!("../queries/attach_media.cypher"),
                    &[
                        ("attempt_id", json!(attempt.id)),
                        ("digest", json!(media.digest)),
                        ("relative_path", json!(media.relative_path)),
                        ("framing", json!(serde_json::to_string(&frame)?)),
                    ],
                )?)?;
            }
            Ok(attempt.id)
        })
    }
}

fn media_path(root: &Path, media: &MediaRef) -> Result<PathBuf> {
    media.validate()?;
    let path = root
        .join(&media.relative_path)
        .canonicalize()
        .context("Find drawing inside learner library")?;
    ensure!(
        path.starts_with(root.canonicalize()?) && path.is_file(),
        "The image must be inside the learner library"
    );
    Ok(path)
}

#[cfg(all(test, unix))]
mod lease_tests {
    use super::*;

    #[test]
    #[ignore = "requires packaged librelate_ffi or RELATE_LIB"]
    fn closing_releases_the_lease_even_with_an_inherited_file_description() -> Result<()> {
        futures::executor::block_on(async {
            let root = tempfile::tempdir()?;
            let library = Library::open(root.path().into()).await?;
            // A child between fork and exec holds the same open file description.
            let inherited = library
                .dispatch(|repo| Ok(repo._lease.0.try_clone()?))
                .await?;
            assert!(Library::open(root.path().into()).await.is_err());
            library.close().await?;
            let reopened = Library::open(root.path().into()).await?;
            drop(inherited);
            reopened.close().await
        })
    }
}
