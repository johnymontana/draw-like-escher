use studio_library::{
    Attempt, Judgment, JudgmentSource, Library, Outcome, PracticeMode, SavedReview, Uuid,
};

#[test]
#[ignore = "requires packaged librelate_ffi or RELATE_LIB"]
fn review_is_opt_in_pinned_and_separate_from_evidence() -> anyhow::Result<()> {
    futures::executor::block_on(async {
        let data = tempfile::tempdir()?;
        let lib = Library::open(data.path().to_owned()).await?;
        let a = Attempt {
            id: Uuid::new_v4(),
            captured_at_ms: 100,
            lesson_id: "mug".into(),
            version: 1,
            exercise_id: "first-draft".into(),
            criterion_id: "opening".into(),
            criterion_prompt: "Find the widest opening".into(),
            skill_id: "negative-space".into(),
            mode: PracticeMode::Guided,
            practice_only: None,
            caption: "Draft".into(),
            paper_page: Some("14".into()),
            project_id: None,
            media: None,
            judgment: Judgment {
                source: JudgmentSource::SelfReview,
                outcome: Outcome::Unreviewed,
                observation: String::new(),
            },
        };
        let mut later = a.clone();
        later.id = Uuid::new_v4();
        later.captured_at_ms += 2;
        later.caption = "Revised".into();
        lib.save(a.clone()).await?;
        lib.save(later.clone()).await?;
        assert!(lib.kept_reviews(a.id).await?.is_empty());
        let r = SavedReview {
            id: Uuid::new_v4(),
            attempt: a.id,
            lesson: a.lesson_id.clone(),
            version: 1,
            criterion: a.criterion_id.clone(),
            model: "local test".into(),
            weights_hash: "a".repeat(64),
            projector_hash: "b".repeat(64),
            matching_reference: false,
            intent: "compare corners".into(),
            observation: "The opening narrows near the top.".into(),
            experiment: "Put a dot on each corner.".into(),
            check: "Compare the gaps.".into(),
        };
        let mut wrong = r.clone();
        wrong.version = 9;
        assert!(lib.keep_review(wrong).await.is_err());
        lib.keep_review(r.clone()).await?;
        lib.keep_review(r.clone()).await?;
        assert!(lib.link_review_revision(r.id, a.id).await.is_err());
        lib.link_review_revision(r.id, later.id).await?;
        let note = studio_library::RevisionNote {
            id: Uuid::new_v4(),
            earlier: a.id,
            later: later.id,
            skill: a.skill_id.clone(),
            criterion_key: "mug/1/opening".into(),
            reflection: "The right edge turns sooner".into(),
            comparison: "Trace both edges and mark the turn.".into(),
            model: None,
            model_artifacts: None,
        };
        assert!(lib.revision_notes(a.id, later.id).await?.is_empty());
        let mut bad = note.clone();
        bad.skill = "unrelated".into();
        assert!(lib.keep_revision_note(bad).await.is_err());
        let mut bad = note.clone();
        bad.criterion_key = "mug/2/opening".into();
        assert!(lib.keep_revision_note(bad).await.is_err());
        let mut bad = note.clone();
        std::mem::swap(&mut bad.earlier, &mut bad.later);
        assert!(lib.keep_revision_note(bad).await.is_err());
        let mut bad = note.clone();
        bad.model = Some("example local model".into());
        bad.model_artifacts = Some(["bad".into(), "bad".into()]);
        assert!(lib.keep_revision_note(bad).await.is_err());
        lib.keep_revision_note(note.clone()).await?;
        lib.keep_revision_note(note.clone()).await?;
        let mut conflicting = note.clone();
        conflicting.reflection = "modified on retry".into();
        assert!(lib.keep_revision_note(conflicting).await.is_err());
        lib.close().await?;
        let lib = Library::open(data.path().to_owned()).await?;
        assert_eq!(lib.revision_notes(a.id, later.id).await?, vec![note]);
        assert!(lib.revision_notes(later.id, a.id).await?.is_empty());
        assert_eq!(lib.kept_reviews(a.id).await?, vec![r.clone()]);
        assert_eq!(lib.review_revisions(r.id).await?, vec![later.clone()]);
        assert_eq!(lib.history(10).await?, vec![later, a]);
        lib.close().await?;
        Ok(())
    })
}
