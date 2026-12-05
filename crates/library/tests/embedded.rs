use futures::executor::block_on;
use studio_library::{
    Attempt, Judgment, JudgmentSource, Library, Outcome, PendingSave, PracticeMode, ResumePoint,
    Uuid,
};

fn example() -> Attempt {
    Attempt {
        id: Uuid::new_v4(),
        captured_at_ms: 1000,
        lesson_id: "mug".into(),
        version: 1,
        exercise_id: "revision".into(),
        criterion_id: "opening".into(),
        criterion_prompt: "Which edge of the opening changed?".into(),
        skill_id: "negative-space".into(),
        mode: PracticeMode::Guided,
        practice_only: None,
        caption: "Angular handle".into(),
        paper_page: Some("B / 14".into()),
        project_id: None,
        media: None,
        judgment: Judgment {
            source: JudgmentSource::SelfReview,
            outcome: Outcome::Observed,
            observation: "The upper edge is shorter.".into(),
        },
    }
}

#[test]
#[ignore = "requires packaged librelate_ffi or RELATE_LIB"]
fn dropping_the_last_handle_finishes_the_native_checkpoint() -> anyhow::Result<()> {
    block_on(async {
        let dir = tempfile::tempdir()?;
        let library = Library::open(dir.path().into()).await?;
        let view = library.clone();
        let drawing = example();
        library.save(drawing.clone()).await?;
        drop(library);
        assert_eq!(view.history(1).await?[0].id, drawing.id);
        drop(view);
        let reopened = Library::open(dir.path().into()).await?;
        assert_eq!(reopened.history(1).await?[0].id, drawing.id);
        reopened.close().await
    })
}

#[test]
#[ignore = "requires packaged librelate_ffi or RELATE_LIB; run with --ignored"]
fn embedded_restart_retry_and_rollback() -> anyhow::Result<()> {
    block_on(async {
        let temp = tempfile::tempdir()?;
        let path = temp.path().to_owned();
        let library = Library::open(path.clone()).await?;
        let cursor = ResumePoint {
            pinup_for: None,
            repetitions_done: None,
            lesson_id: "mug".into(),
            version: 1,
            exercise_id: "rotate".into(),
        };
        assert_eq!(library.resume_point().await?, None);
        library.checkpoint(cursor.clone()).await?;
        let baseline = example();
        let mut revision = baseline.clone();
        revision.id = Uuid::new_v4();
        revision.captured_at_ms += 100;
        revision.paper_page = Some("B / 15".into());
        revision.exercise_id = "rotate".into();
        revision.mode = PracticeMode::Independent;
        let (a, b) = futures::join!(
            library.save(baseline.clone()),
            library.save(revision.clone())
        );
        assert_eq!(a?, baseline.id);
        assert_eq!(b?, revision.id);
        assert_eq!(library.save(revision.clone()).await?, revision.id);
        // This writer first MERGEs a fresh exercise, then encounters a conflicting
        // criterion in the same version. The whole transaction must be discarded.
        let mut conflict = revision.clone();
        conflict.id = Uuid::new_v4();
        conflict.exercise_id = "failed-exercise".into();
        conflict.criterion_prompt = "Changed without a new version".into();
        assert!(library.save(conflict).await.is_err());
        let mut reused = baseline.clone();
        reused.caption = "different drawing".into();
        assert!(library.save(reused).await.is_err());
        library
            .register_project_skill("pocket-map".into(), baseline.skill_id.clone())
            .await?;
        library
            .add_reader_note(baseline.id, "clock fork".into())
            .await?;
        library
            .add_reader_note(baseline.id, "clock fork".into())
            .await?;
        library
            .add_reader_note(baseline.id, "darker route".into())
            .await?;
        assert!(
            library
                .add_reader_note(baseline.id, " ".into())
                .await
                .is_err()
        );
        library.set_edition(vec![revision.id, baseline.id]).await?;
        assert!(
            library
                .set_edition(vec![baseline.id, Uuid::new_v4()])
                .await
                .is_err()
        );
        assert!(
            library
                .set_edition(vec![revision.id, revision.id])
                .await
                .is_err()
        );
        library.close().await?;
        let reopened = Library::open(path.clone()).await?;
        assert_eq!(reopened.resume_point().await?, Some(cursor));
        assert_eq!(reopened.edition().await?, vec![revision.id, baseline.id]);
        assert_eq!(
            reopened.reader_notes(baseline.id).await?,
            vec!["clock fork", "darker route"]
        );
        let expected = vec![revision, baseline];
        assert_eq!(reopened.portfolio().await?, expected);
        assert_eq!(reopened.history(10).await?, expected);
        assert_eq!(
            reopened.prior_studies("pocket-map".into(), 10).await?,
            expected
        );
        reopened.close().await?;
        // Inspect the artifact with a second client, including potential orphan nodes.
        let out = std::process::Command::new("relate")
            .args(["query", "--read-only", "--mode", "envelope", "--database"])
            .arg(path.join("learner"))
            .arg("MATCH (e:ExerciseVersion {exercise_id:'failed-exercise'}) RETURN count(e) AS n")
            .output()?;
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let result: serde_json::Value = serde_json::from_slice(&out.stdout)?;
        assert_eq!(result["rows"][0]["n"], 0);
        Ok(())
    })
}

#[test]
fn every_written_judgment_field_round_trips_through_the_model() -> anyhow::Result<()> {
    let mut study = example();
    study.caption = "A precise “opening”\n\0".into();
    let bytes = serde_json::to_vec(&study)?;
    let restored: Attempt = serde_json::from_slice(&bytes)?;
    assert_eq!(restored, study);
    Ok(())
}

#[test]
#[ignore = "requires packaged librelate_ffi or RELATE_LIB; run with --ignored"]
fn imported_drawing_reopens_and_survives_moving_its_source() -> anyhow::Result<()> {
    block_on(async {
        let temp = tempfile::tempdir()?;
        let upstream = tempfile::tempdir()?;
        let source = upstream.path().join("scan.png");
        image::GrayImage::from_pixel(10, 15, image::Luma([90])).save(&source)?;
        let original = std::fs::read(&source)?;
        let root = temp.path().to_owned();
        let lib = Library::open(root.clone()).await?;
        let study = example();
        let pending = PendingSave {
            attempt: study.clone(),
            photo: Some(source.clone()),
            page_corners: None,
        };
        lib.prepare_save(pending.clone()).await?;
        lib.prepare_save(pending.clone()).await?;
        let mut other = pending.clone();
        other.attempt.id = Uuid::new_v4();
        assert!(lib.prepare_save(other.clone()).await.is_err());
        lib.clear_pending(other.attempt.id).await?;
        assert_eq!(lib.pending_save().await?, Some(pending.clone()));
        lib.close().await?;
        let lib = Library::open(root.clone()).await?;
        let id = lib.import_and_save(study.clone(), source.clone()).await?;
        assert_eq!(lib.import_and_save(study, source.clone()).await?, id);
        std::fs::rename(&source, upstream.path().join("moved.png"))?;
        lib.close().await?;
        let reopened = Library::open(root).await?;
        assert_eq!(reopened.pending_save().await?, Some(pending.clone()));
        assert_eq!(reopened.import_and_save(pending.attempt, source).await?, id);
        reopened.clear_pending(id).await?;
        assert!(reopened.pending_save().await?.is_none());
        let history = reopened.history(10).await?;
        assert_eq!(history.len(), 1);
        let saved = history.first().unwrap();
        assert_eq!(saved.id, id);
        assert_eq!(reopened.attempt(id).await?, Some(saved.clone()));
        assert!(reopened.attempt(Uuid::new_v4()).await?.is_none());
        let media = saved.media.clone().unwrap();
        let image = reopened.media_path(media.clone()).await?;
        assert_eq!(std::fs::read(image)?, original);
        let mut escaped = media;
        escaped.relative_path = "../scan.png".into();
        assert!(reopened.media_path(escaped).await.is_err());
        reopened.close().await
    })
}

#[test]
#[ignore = "requires packaged librelate_ffi or RELATE_LIB; run with --ignored"]
fn evidence_requires_an_observed_check_and_distinct_projects() -> anyhow::Result<()> {
    block_on(async {
        let root = tempfile::tempdir()?;
        let lib = Library::open(root.path().to_owned()).await?;
        let mut guided = example();
        guided.project_id = Some("maps-project".into());
        let mut independent = guided.clone();
        independent.id = Uuid::new_v4();
        independent.mode = PracticeMode::Independent;
        independent.captured_at_ms += 1;
        let mut uncertain = independent.clone();
        uncertain.id = Uuid::new_v4();
        uncertain.project_id = Some("ui-project".into());
        uncertain.judgment.outcome = Outcome::Uncertain;
        let mut no_review = uncertain.clone();
        no_review.id = Uuid::new_v4();
        no_review.judgment.outcome = Outcome::Unreviewed;
        no_review.mode = PracticeMode::Guided;
        no_review.captured_at_ms += 1;
        for a in [&guided, &independent, &uncertain, &no_review] {
            lib.save(a.clone()).await?;
        }
        let initial = lib.progress().await?;
        assert_eq!(initial.len(), 1);
        assert_eq!(initial[0].independent, vec![independent.clone()]);
        assert_eq!(
            initial[0].practiced,
            vec![no_review.clone(), guided.clone()]
        );
        assert_eq!(initial[0].pending, vec![no_review, uncertain.clone()]);
        assert!(initial[0].across_projects.is_empty());
        let mut reader = uncertain;
        reader.id = Uuid::new_v4();
        reader.captured_at_ms += 2;
        reader.judgment.outcome = Outcome::Observed;
        reader.judgment.source = JudgmentSource::ReaderTest;
        reader.version = 2;
        reader.paper_page = Some("second notebook / 4".into());
        lib.save(reader.clone()).await?;
        assert_eq!(
            lib.progress().await?[0].across_projects,
            vec![reader, independent, guided]
        );
        lib.close().await
    })
}

fn graph_rows(path: &std::path::Path, query: &str) -> anyhow::Result<serde_json::Value> {
    let out = std::process::Command::new("relate")
        .args(["query", "--read-only", "--mode", "envelope", "--database"])
        .arg(path.join("learner"))
        .arg(query)
        .output()?;
    anyhow::ensure!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(serde_json::from_slice::<serde_json::Value>(&out.stdout)?["rows"].clone())
}

#[test]
#[ignore = "requires packaged librelate_ffi or RELATE_LIB; run with --ignored"]
fn quick_records_number_pages_and_keep_an_unreviewed_judgment_for_later() -> anyhow::Result<()> {
    block_on(async {
        let temp = tempfile::tempdir()?;
        let root = temp.path().to_owned();
        let lib = Library::open(root.clone()).await?;
        assert_eq!(lib.next_page().await?, "1");
        // The quick form: the offered page and one note, no questions answered yet.
        let mut first = example();
        first.paper_page = Some(lib.next_page().await?);
        first.judgment = Judgment {
            source: JudgmentSource::SelfReview,
            outcome: Outcome::Unreviewed,
            observation: "Handle too thin".into(),
        };
        lib.save(first.clone()).await?;
        let mut second = first.clone();
        second.id = Uuid::new_v4();
        second.captured_at_ms += 1;
        second.paper_page = Some(lib.next_page().await?);
        second.judgment.observation.clear();
        lib.save(second.clone()).await?;
        assert_eq!(second.paper_page.as_deref(), Some("2"));
        let mut paper_only = second.clone();
        paper_only.id = Uuid::new_v4();
        paper_only.captured_at_ms += 1;
        paper_only.paper_page = None;
        let loose_sheet = lib.save(paper_only).await?;
        assert_eq!(lib.attempt(loose_sheet).await?.unwrap().paper_page, None);
        assert_eq!(
            lib.attempt(first.id).await?.unwrap().paper_page.as_deref(),
            Some("1")
        );
        assert_eq!(lib.next_page().await?, "3");
        assert!(lib.progress().await?[0].pending.contains(&second));
        // The later review answers the check once and only for a known drawing.
        let unanswered = Judgment {
            source: JudgmentSource::ReaderTest,
            outcome: Outcome::Unreviewed,
            observation: String::new(),
        };
        assert!(lib.review_judgment(second.id, unanswered).await.is_err());
        let empty_observed = Judgment {
            source: JudgmentSource::SelfReview,
            outcome: Outcome::Observed,
            observation: " ".into(),
        };
        assert!(
            lib.review_judgment(second.id, empty_observed)
                .await
                .is_err()
        );
        assert!(
            lib.review_judgment(Uuid::new_v4(), first.judgment.clone())
                .await
                .is_err()
        );
        let answer = Judgment {
            source: JudgmentSource::ReaderTest,
            outcome: Outcome::Observed,
            observation: "The reader found the handle".into(),
        };
        let reviewed = lib.review_judgment(second.id, answer.clone()).await?;
        assert_eq!(reviewed.judgment, answer);
        assert_eq!(lib.attempt(second.id).await?, Some(reviewed.clone()));
        assert!(
            lib.review_judgment(second.id, answer.clone())
                .await
                .is_err()
        );
        // Retrying the original save of a reviewed drawing is a conflict, not a second attempt.
        assert!(lib.save(second.clone()).await.is_err());
        let progress = lib.progress().await?;
        assert!(progress[0].practiced.contains(&reviewed));
        assert!(!progress[0].pending.iter().any(|a| a.id == second.id));
        // A review waits while the same drawing has an interrupted save.
        let mut interrupted = first.clone();
        interrupted.id = Uuid::new_v4();
        interrupted.captured_at_ms += 10;
        lib.prepare_save(PendingSave {
            attempt: interrupted.clone(),
            photo: None,
            page_corners: None,
        })
        .await?;
        lib.save(interrupted.clone()).await?;
        assert!(
            lib.review_judgment(interrupted.id, answer.clone())
                .await
                .is_err()
        );
        lib.clear_pending(interrupted.id).await?;
        lib.review_judgment(interrupted.id, answer).await?;
        lib.close().await?;
        // A second client sees the same attempt, judgment and skill shape for each drawing.
        let shape = graph_rows(
            &root,
            "MATCH (a:Attempt)-[:HAS_EVIDENCE]->(j:Judgment)-[:AGAINST]->(c:CriterionVersion)-[:ASSESSES]->(s:Skill),
                   (a)-[:TRIED]->(e:ExerciseVersion)-[:CHECKS]->(c)
             WHERE j.id = a.id
             RETURN a.paper_page AS page, j.outcome AS outcome, j.source AS source,
                    j.observation AS observation, s.id AS skill, e.exercise_id AS exercise
             ORDER BY a.captured_at_ms",
        )?;
        let row = |page: serde_json::Value, outcome: &str, source: &str, observation: &str| {
            serde_json::json!({"page": page, "outcome": outcome, "source": source,
                "observation": observation, "skill": "negative-space", "exercise": "revision"})
        };
        assert_eq!(
            shape,
            serde_json::json!([
                row("1".into(), "unreviewed", "self-review", "Handle too thin"),
                row(
                    "2".into(),
                    "observed",
                    "reader-test",
                    "The reader found the handle"
                ),
                row(serde_json::Value::Null, "unreviewed", "self-review", ""),
                row(
                    "1".into(),
                    "observed",
                    "reader-test",
                    "The reader found the handle"
                ),
            ])
        );
        let counts = graph_rows(
            &root,
            "MATCH (a:Attempt) OPTIONAL MATCH (a)-[r:HAS_EVIDENCE]->(:Judgment)
             WITH a, count(r) AS judgments RETURN min(judgments) AS least, max(judgments) AS most, count(a) AS drawings",
        )?;
        assert_eq!(
            counts,
            serde_json::json!([{"least": 1, "most": 1, "drawings": 4}])
        );
        Ok(())
    })
}

#[test]
#[ignore = "requires packaged librelate_ffi or RELATE_LIB; run with --ignored"]
fn portable_graph_and_media_round_trip_and_corruption_is_isolated() -> anyhow::Result<()> {
    block_on(async {
        let temp = tempfile::tempdir()?;
        let source_root = temp.path().join("original-library");
        let library = Library::open(source_root.clone()).await?;
        let paper = example();
        library.save(paper.clone()).await?;
        let mut revision = paper.clone();
        revision.id = Uuid::new_v4();
        revision.version = 2;
        revision.caption = "Reworked handle".into();
        revision.criterion_prompt = "Which edge looks shorter now?".into();
        let photo = temp.path().join("input.png");
        image::GrayImage::from_pixel(10, 15, image::Luma([90])).save(&photo)?;
        library
            .import_and_save(revision.clone(), photo.clone())
            .await?;
        library
            .add_reader_note(paper.id, "Reader found it".into())
            .await?;
        library.set_edition(vec![revision.id, paper.id]).await?;
        let archive = temp.path().join("pencil.studio.zip");
        library.export_archive(archive.clone()).await?;
        assert!(library.export_archive(archive.clone()).await.is_err());
        assert_eq!(library.attempt(paper.id).await?, Some(paper.clone()));
        let dest = temp.path().join("restored");
        Library::restore_archive(archive.clone(), dest.clone()).await?;
        let restored = Library::open(dest.clone()).await?;
        assert_eq!(restored.edition().await?, vec![revision.id, paper.id]);
        assert_eq!(
            restored.reader_notes(paper.id).await?,
            vec!["Reader found it"]
        );
        assert_eq!(restored.attempt(paper.id).await?, Some(paper.clone()));
        let image = restored.attempt(revision.id).await?.unwrap();
        assert_eq!(image.criterion_prompt, revision.criterion_prompt);
        assert_eq!(image.version, 2);
        assert_eq!(
            std::fs::read(restored.media_path(image.media.unwrap()).await?)?,
            std::fs::read(&photo)?
        );
        // The source can continue to record drawings independently of the archive.
        let mut later = paper.clone();
        later.id = Uuid::new_v4();
        library.save(later).await?;
        assert_eq!(restored.portfolio().await?.len(), 2);
        // An existing, nonempty library cannot be replaced by restore.
        assert!(
            Library::restore_archive(archive.clone(), dest)
                .await
                .is_err()
        );
        assert_eq!(restored.portfolio().await?.len(), 2);
        let pristine = std::fs::read(&archive)?;
        let mut damaged = pristine.clone();
        let offset = damaged
            .windows(8)
            .position(|s| s == b"\x89PNG\r\n\x1a\n")
            .unwrap();
        damaged[offset + 12] ^= 1;
        for (id, bytes) in [
            ("truncated", pristine[..pristine.len() / 2].to_vec()),
            ("damaged", damaged),
        ] {
            let invalid = temp.path().join(format!("{id}.zip"));
            std::fs::write(&invalid, bytes)?;
            let empty = temp.path().join(format!("restore-{id}"));
            std::fs::create_dir(&empty)?;
            assert!(
                Library::restore_archive(invalid, empty.clone())
                    .await
                    .is_err()
            );
            assert_eq!(std::fs::read_dir(empty)?.count(), 0);
        }
        if let Some(target) = std::env::var_os("DLE_ARCHIVE_TEST_FIXTURE") {
            ensure_new_copy(&archive, std::path::Path::new(&target))?;
        }
        restored.close().await?;
        library.close().await
    })
}

fn ensure_new_copy(source: &std::path::Path, target: &std::path::Path) -> anyhow::Result<()> {
    let mut dest = std::fs::File::create_new(target)?;
    std::io::copy(&mut std::fs::File::open(source)?, &mut dest)?;
    Ok(())
}

#[test]
#[ignore = "requires packaged librelate_ffi or RELATE_LIB"]
fn a_tally_resumes_without_evidence_and_two_distinct_sheets_fade_the_demo() -> anyhow::Result<()> {
    block_on(async {
        let root = tempfile::tempdir()?;
        let library = Library::open(root.path().to_owned()).await?;
        let legacy = serde_json::from_str::<ResumePoint>(
            r#"{"lesson_id":"mug","version":1,"exercise_id":"tapers"}"#,
        )?;
        assert_eq!(legacy.repetitions_done, None);
        assert!(legacy.pinup_for.is_none());
        let cursor = ResumePoint {
            repetitions_done: Some(9),
            ..legacy
        };
        library.checkpoint(cursor.clone()).await?;
        assert!(library.progress().await?.is_empty());
        let first = example();
        library.save(first.clone()).await?;
        library.save(first.clone()).await?;
        assert!(library.rehearsed_lessons().await?.is_empty());
        let later = Attempt {
            id: Uuid::new_v4(),
            version: first.version + 1,
            ..first.clone()
        };
        library.save(later).await?;
        library.close().await?;
        let reopened = Library::open(root.path().to_owned()).await?;
        assert_eq!(reopened.resume_point().await?, Some(cursor));
        assert_eq!(
            reopened.rehearsed_lessons().await?,
            std::collections::HashSet::from([first.lesson_id])
        );
        reopened.close().await
    })
}

#[test]
#[ignore = "requires packaged librelate_ffi or RELATE_LIB"]
fn recall_returns_real_captions_in_recent_skill_order() -> anyhow::Result<()> {
    block_on(async {
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("library");
        let library = Library::open(path).await?;
        assert!(
            library
                .recent_for_skill("negative-space".into(), 3)
                .await?
                .is_empty()
        );
        let mut mug = example();
        mug.captured_at_ms = 1_795_694_400_000;
        mug.caption = "The handle gap opens toward the rim.".into();
        mug.paper_page = Some("Sketchbook page 4".into());
        let mut tile = mug.clone();
        tile.id = Uuid::new_v4();
        tile.captured_at_ms += 86_400_000;
        tile.lesson_id = "escher-tile".into();
        tile.exercise_id = "repeat".into();
        tile.skill_id = "translation-tiling".into();
        tile.criterion_id = "check-tile".into();
        tile.criterion_prompt =
            "Do the same features meet along every inside edge of your three-by-three tracing?"
                .into();
        tile.caption = "The gap between the tiles narrows at the notch.".into();
        tile.paper_page = Some("Sketchbook page 9".into());
        let mut second_mug = mug.clone();
        second_mug.id = Uuid::new_v4();
        second_mug.captured_at_ms += 1;
        second_mug.caption = "The opening tapers above my thumb.".into();
        second_mug.paper_page = Some("Sketchbook page 6".into());
        // Two criteria may be used in the very same exercise version. Only the
        // criterion attached to the saved judgment identifies this page's skill.
        let mut tone = mug.clone();
        tone.id = Uuid::new_v4();
        tone.criterion_id = "check-values".into();
        tone.criterion_prompt = "Can you distinguish the two dark shapes?".into();
        tone.skill_id = "value-grouping".into();
        tone.caption = "The two dark shapes merge at the base.".into();
        for study in [&mug, &tile, &second_mug, &tone] {
            library.save(study.clone()).await?;
        }
        assert_eq!(
            library.recent_for_skill("negative-space".into(), 1).await?,
            vec![second_mug.clone()]
        );
        assert_eq!(
            library.recent_for_skill("negative-space".into(), 3).await?,
            vec![second_mug, mug]
        );
        assert_eq!(
            library
                .recent_for_skill("translation-tiling".into(), 3)
                .await?,
            vec![tile]
        );
        assert!(
            library
                .recent_for_skill("figure-ground".into(), 3)
                .await?
                .is_empty()
        );
        library.close().await?;
        if std::env::var_os("DLE_KEEP_RECALL_FIXTURE").is_some() {
            println!("RECALL_FIXTURE={}", temp.keep().display());
        }
        Ok(())
    })
}

#[test]
#[ignore = "requires packaged librelate_ffi or RELATE_LIB"]
fn practice_designations_survive_recovery_review_and_portable_archives() -> anyhow::Result<()> {
    use studio_library::suggestions::{NotEvidence, PracticeRoute};

    block_on(async {
        let data = tempfile::tempdir()?;
        let path = data.path().join("library");
        let library = Library::open(path.clone()).await?;
        let earlier = example();
        let legacy_rehearsal = Attempt {
            id: Uuid::new_v4(),
            captured_at_ms: 2000,
            version: 2,
            ..earlier.clone()
        };
        let known_checked = Attempt {
            id: Uuid::new_v4(),
            captured_at_ms: 3000,
            practice_only: Some(false),
            ..legacy_rehearsal.clone()
        };
        let mut rehearsal = Attempt {
            id: Uuid::new_v4(),
            captured_at_ms: 4000,
            lesson_id: "removed-workshop".into(),
            practice_only: Some(true),
            ..earlier.clone()
        };
        rehearsal.judgment.outcome = Outcome::Unreviewed;

        // Missing flags serialize identically to the original payload; UUID-based retries
        // and the conditional review write both compare that canonical JSON.
        assert!(!serde_json::to_string(&earlier)?.contains("practice_only"));
        library.save(earlier.clone()).await?;
        library.save(earlier.clone()).await?;
        library.save(legacy_rehearsal.clone()).await?;
        let exclusions = vec![NotEvidence {
            lesson: earlier.lesson_id.clone(),
            version: Some(2),
            exercise: earlier.exercise_id.clone(),
        }];
        let routes = vec![PracticeRoute {
            project: "cut-paper".into(),
            lesson: "paper-fold".into(),
            skill: "negative-space".into(),
        }];
        assert_eq!(
            library
                .practice_matches_excluding(routes.clone(), exclusions.clone())
                .await?[0]
                .earlier,
            earlier
        );
        library.save(known_checked.clone()).await?;
        let pending = PendingSave {
            attempt: rehearsal.clone(),
            photo: None,
            page_corners: None,
        };
        library.prepare_save(pending.clone()).await?;
        library.close().await?;

        let library = Library::open(path).await?;
        let recovered = library.pending_save().await?.unwrap();
        assert_eq!(recovered, pending);
        library.prepare_save(recovered.clone()).await?;
        library.save(recovered.attempt.clone()).await?;
        library.save(recovered.attempt).await?;
        library.clear_pending(rehearsal.id).await?;
        rehearsal = library
            .review_judgment(rehearsal.id, earlier.judgment.clone())
            .await?;
        assert_eq!(rehearsal.practice_only, Some(true));

        let zip = data.path().join("drawing.zip");
        library.export_archive(zip.clone()).await?;
        library.close().await?;
        let restored = data.path().join("restored");
        Library::restore_archive(zip, restored.clone()).await?;
        let library = Library::open(restored).await?;
        assert!(!NotEvidence::classifies(&earlier, &exclusions));
        assert!(NotEvidence::classifies(&legacy_rehearsal, &exclusions));
        assert!(!NotEvidence::classifies(&known_checked, &exclusions));
        assert!(NotEvidence::classifies(&rehearsal, &[]));

        assert_eq!(
            library.history(10).await?,
            [
                rehearsal.clone(),
                known_checked.clone(),
                legacy_rehearsal.clone(),
                earlier.clone()
            ]
        );
        assert_eq!(
            library.progress().await?[0].practiced,
            [known_checked.clone(), legacy_rehearsal, earlier.clone()]
        );
        assert_eq!(
            library.progress_excluding(exclusions.clone()).await?[0].practiced,
            [known_checked.clone(), earlier]
        );
        assert_eq!(
            library.practice_matches(routes.clone()).await?[0].earlier,
            known_checked
        );
        assert_eq!(
            library
                .practice_matches_excluding(routes, exclusions)
                .await?[0]
                .earlier,
            known_checked
        );
        assert_eq!(
            library.practice_revisit(4000).await?,
            Some(known_checked.clone())
        );
        assert_eq!(
            library.prior_studies("cut-paper".into(), 1).await?,
            [known_checked]
        );
        library.close().await
    })
}

#[test]
#[ignore = "requires the embedded engine and Relate CLI"]
fn atlas_shared_checks_contribute_across_projects_for_new_and_legacy_pages() -> anyhow::Result<()> {
    block_on(async {
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("studio");
        let library = Library::open(path.clone()).await?;
        let atlas: serde_json::Value = serde_json::from_str(include_str!(
            "../../../content/studio/atlas/block/lesson.json"
        ))?;
        let workshops = [
            "maps-project",
            "nature-project",
            "escher-project",
            "ui-project",
        ];
        let mut pairs = Vec::new();
        for (index, (criterion, project)) in atlas["criteria"]
            .as_array()
            .unwrap()
            .iter()
            .skip(1)
            .zip(workshops)
            .enumerate()
        {
            let mut capstone = example();
            capstone.lesson_id = "atlas-block".into();
            capstone.exercise_id = "new-block".into();
            capstone.version = atlas["version"].as_u64().unwrap() as u32;
            capstone.criterion_id = criterion["id"].as_str().unwrap().into();
            capstone.skill_id = criterion["skill"].as_str().unwrap().into();
            capstone.criterion_prompt = criterion["prompt"].as_str().unwrap().into();
            capstone.mode = PracticeMode::Independent;
            if index != 0 {
                capstone.project_id = Some("atlas-block".into());
            }
            let mut workshop = capstone.clone();
            workshop.id = Uuid::new_v4();
            workshop.project_id = Some(project.into());
            workshop.lesson_id = project.into();
            workshop.exercise_id = "reader-check".into();
            workshop.mode = PracticeMode::Guided;
            let mut rehearsal = capstone.clone();
            rehearsal.id = Uuid::new_v4();
            rehearsal.practice_only = Some(true);
            for drawing in [&capstone, &workshop, &rehearsal] {
                library.save(drawing.clone()).await?;
            }
            pairs.push((capstone, workshop));
        }
        library.close().await?;
        // Recreate precisely the missing IN_PROJECT edge of a pre-change attempt.
        let old_id = pairs[0].0.id;
        let out = std::process::Command::new("relate")
            .args(["query", "--database"])
            .arg(path.join("learner"))
            .arg(format!(
                "MATCH (:Attempt {{id:'{old_id}'}})-[r:IN_PROJECT]->(:Project) DELETE r"
            ))
            .output()?;
        anyhow::ensure!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let library = Library::open(path).await?;
        let evidence = library.progress().await?;
        assert_eq!(evidence.len(), 4);
        for (atlas, workshop) in pairs {
            let row = evidence
                .iter()
                .find(|r| r.skill_id == atlas.skill_id)
                .unwrap();
            assert_eq!(row.across_projects.len(), 2);
            for page in &row.across_projects {
                assert!(page.id == atlas.id || page.id == workshop.id);
                assert_eq!(library.attempt(page.id).await?.as_ref(), Some(page));
            }
            assert_eq!(row.independent, [atlas.clone()]);
            assert_eq!(atlas.project_context(), Some("atlas-block"));
            library
                .register_project_skill("atlas-block".into(), atlas.skill_id.clone())
                .await?;
        }
        assert!(
            library
                .prior_studies("atlas-block".into(), 8)
                .await?
                .iter()
                .all(|a| a.lesson_id != "atlas-block")
        );
        assert_eq!(example().project_context(), None);
        library.close().await
    })
}

#[test]
#[ignore = "requires the embedded engine"]
fn reassessment_preserves_uncertainty_and_resolves_the_same_drawing_across_backup()
-> anyhow::Result<()> {
    block_on(async {
        let temp = tempfile::tempdir()?;
        let library = Library::open(temp.path().join("library")).await?;
        let mut drawing = example();
        drawing.mode = PracticeMode::Independent;
        drawing.judgment.outcome = Outcome::Uncertain;
        drawing.judgment.observation = "The reader has not tried the turn yet.".into();
        let uncertain = drawing.judgment.clone();
        let mut practice = drawing.clone();
        practice.id = Uuid::new_v4();
        practice.practice_only = Some(true);
        let mut miss = drawing.clone();
        miss.id = Uuid::new_v4();
        miss.judgment.outcome = Outcome::NotObserved;
        miss.judgment.observation = "The reader took the other turn.".into();
        for page in [&drawing, &practice, &miss] {
            library.save(page.clone()).await?;
        }
        let initial = library.progress().await?.remove(0);
        assert_eq!(initial.pending, [drawing.clone()]);
        assert!(initial.saved.contains(&miss));
        assert!(initial.independent.is_empty());
        let observation = Judgment {
            source: JudgmentSource::ReaderTest,
            outcome: Outcome::Observed,
            observation: "The reader chose the trail at the fork.".into(),
        };
        for page in [&drawing, &practice] {
            library
                .reassess_judgment(page.id, uncertain.clone(), observation.clone())
                .await?;
            assert!(
                library
                    .reassess_judgment(page.id, uncertain.clone(), miss.judgment.clone())
                    .await
                    .is_err()
            );
        }
        let archive = temp.path().join("reassessment.zip");
        library.export_archive(archive.clone()).await?;
        library.close().await?;
        let restored = temp.path().join("restored");
        Library::restore_archive(archive, restored.clone()).await?;
        let library = Library::open(restored).await?;
        let evidence = library.progress().await?.remove(0);
        assert!(evidence.pending.is_empty());
        assert_eq!(evidence.independent.len(), 1);
        assert_eq!(evidence.independent[0].id, drawing.id);
        assert!(!evidence.saved.iter().any(|a| a.id == practice.id));
        for page in [&drawing, &practice] {
            assert_eq!(
                library.previous_answers(page.id).await?,
                [uncertain.clone()]
            );
            assert_eq!(
                library.attempt(page.id).await?.unwrap().judgment,
                observation
            );
        }
        library.close().await
    })
}
