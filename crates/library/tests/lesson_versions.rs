//! Drawings and a resume point saved under an earlier lesson version stay usable after the
//! lesson gains only pictures or new wording (content/schema/README.md, "Saved work").
use futures::executor::block_on;
use studio_library::{
    Attempt, Judgment, JudgmentSource, Library, Outcome, PracticeMode, ResumePoint, RevisionNote,
    SavedReview, Uuid,
};

const PROMPT: &str = "Point to the top, bottom and widest span of the opening on the subject and on your page. Which edge changes direction in the same place?";

/// The mug lesson's deliberate-error step, judged by its one check, saved under `version`.
fn drawing(version: u32, at: i64, page: &str) -> Attempt {
    Attempt {
        id: Uuid::new_v4(),
        captured_at_ms: at,
        lesson_id: "mug".into(),
        version,
        exercise_id: "remembered-oval".into(),
        criterion_id: "opening-landmarks".into(),
        criterion_prompt: PROMPT.into(),
        skill_id: "negative-space".into(),
        mode: PracticeMode::Guided,
        practice_only: None,
        caption: "The shape inside a handle".into(),
        paper_page: Some(page.into()),
        project_id: None,
        media: None,
        judgment: Judgment {
            source: JudgmentSource::SelfReview,
            outcome: Outcome::Unreviewed,
            observation: String::new(),
        },
    }
}

fn graph_rows(root: &std::path::Path, query: &str) -> anyhow::Result<serde_json::Value> {
    let out = std::process::Command::new("relate")
        .args(["query", "--read-only", "--mode", "envelope", "--database"])
        .arg(root.join("learner"))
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
fn work_saved_under_an_earlier_lesson_version_carries_forward_unchanged() -> anyhow::Result<()> {
    block_on(async {
        let temp = tempfile::tempdir()?;
        let root = temp.path().to_owned();

        // Version 1 of the mug lesson: one drawing, then the learner moves on a step and quits.
        let earlier = drawing(1, 1_000, "1");
        let cursor = ResumePoint {
            pinup_for: Some("rotate".into()),
            repetitions_done: None,
            lesson_id: "mug".into(),
            version: 1,
            exercise_id: "one-edge".into(),
        };
        let lib = Library::open(root.clone()).await?;
        lib.save(earlier.clone()).await?;
        lib.checkpoint(cursor.clone()).await?;
        lib.close().await?;

        // Version 2 adds pictures only. The stored work is read back exactly as saved: no
        // migration rewrites its version, so the studio matches it by lesson, exercise and check.
        let lib = Library::open(root.clone()).await?;
        assert_eq!(lib.resume_point().await?, Some(cursor));
        assert_eq!(lib.history(10).await?, vec![earlier.clone()]);
        let later = drawing(2, 2_000, "2");
        lib.save(later.clone()).await?;
        assert_eq!(lib.history(10).await?, vec![later.clone(), earlier.clone()]);

        // A review kept on the version 1 drawing is answered by the version 2 drawing of the
        // same check, and a comparison note may pair them.
        let review = SavedReview {
            id: Uuid::new_v4(),
            attempt: earlier.id,
            lesson: "mug".into(),
            version: 1,
            criterion: "opening-landmarks".into(),
            model: "local test".into(),
            weights_hash: "a".repeat(64),
            projector_hash: "b".repeat(64),
            matching_reference: false,
            intent: "compare the widest span".into(),
            observation: "The widest span sits too low.".into(),
            experiment: "Mark the widest span first.".into(),
            check: "Compare the two spans.".into(),
        };
        let mut pinned_elsewhere = review.clone();
        pinned_elsewhere.version = 2;
        assert!(lib.keep_review(pinned_elsewhere).await.is_err());
        lib.keep_review(review.clone()).await?;
        lib.link_review_revision(review.id, later.id).await?;
        let note = RevisionNote {
            id: Uuid::new_v4(),
            earlier: earlier.id,
            later: later.id,
            skill: "negative-space".into(),
            criterion_key: "mug/2/opening-landmarks".into(),
            reflection: "The span moved up.".into(),
            comparison: "Trace both spans.".into(),
            model: None,
            model_artifacts: None,
        };
        lib.keep_revision_note(note.clone()).await?;

        // A changed check is a new check: version 3 rewords it, and the review does not follow.
        let mut changed = drawing(3, 3_000, "3");
        changed.criterion_prompt = "Which edge of the opening is longest?".into();
        lib.save(changed.clone()).await?;
        assert!(
            lib.link_review_revision(review.id, changed.id)
                .await
                .is_err()
        );
        // Another lesson's drawing of a check with the same ID is not the same check either.
        let mut elsewhere = drawing(2, 4_000, "4");
        elsewhere.lesson_id = "marks".into();
        lib.save(elsewhere.clone()).await?;
        assert!(
            lib.link_review_revision(review.id, elsewhere.id)
                .await
                .is_err()
        );
        lib.close().await?;

        // Each drawing stays pinned to the exercise and check version it was saved under.
        let pinned = graph_rows(
            &root,
            "MATCH (a:Attempt)-[:TRIED]->(e:ExerciseVersion)-[:CHECKS]->(c:CriterionVersion)-[:ASSESSES]->(s:Skill)
             RETURN a.paper_page AS page, e.key AS exercise, c.key AS criterion, s.id AS skill ORDER BY page",
        )?;
        assert_eq!(
            pinned,
            serde_json::json!([
                {"page": "1", "exercise": "mug/1/remembered-oval", "criterion": "mug/1/opening-landmarks", "skill": "negative-space"},
                {"page": "2", "exercise": "mug/2/remembered-oval", "criterion": "mug/2/opening-landmarks", "skill": "negative-space"},
                {"page": "3", "exercise": "mug/3/remembered-oval", "criterion": "mug/3/opening-landmarks", "skill": "negative-space"},
                {"page": "4", "exercise": "marks/2/remembered-oval", "criterion": "marks/2/opening-landmarks", "skill": "negative-space"},
            ])
        );

        let lib = Library::open(root.clone()).await?;
        assert_eq!(lib.review_revisions(review.id).await?, vec![later.clone()]);
        assert_eq!(lib.revision_notes(earlier.id, later.id).await?, vec![note]);
        lib.close().await
    })
}
