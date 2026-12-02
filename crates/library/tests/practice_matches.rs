use studio_library::{
    Attempt, Judgment, JudgmentSource, Library, Outcome, PracticeMode, Uuid,
    suggestions::PracticeRoute,
};

fn candidate(project: &str, lesson: &str) -> PracticeRoute {
    PracticeRoute {
        project: project.into(),
        lesson: lesson.into(),
        skill: "line-weight".into(),
    }
}
#[test]
#[ignore = "requires packaged librelate_ffi or RELATE_LIB"]
fn recommends_a_map_prerequisite_from_a_saved_interface_page() -> anyhow::Result<()> {
    futures::executor::block_on(async {
        let data = tempfile::tempdir()?;
        let lib = Library::open(data.path().to_owned()).await?;
        let routes = vec![
            candidate("maps-project", "maps-legend"),
            candidate("ui-project", "ui-reader"),
        ];
        assert!(lib.practice_matches(routes.clone()).await?.is_empty());
        let mut a = Attempt {
            id: Uuid::new_v4(),
            captured_at_ms: 42,
            lesson_id: "ui-hierarchy".into(),
            version: 2,
            exercise_id: "weight-study".into(),
            criterion_id: "read-line-weight".into(),
            criterion_prompt: "Can a reader identify the action by its stroke?".into(),
            skill_id: "line-weight".into(),
            mode: PracticeMode::Independent,
            caption: "Save screen".into(),
            paper_page: Some("Book 2, page 14".into()),
            project_id: Some("ui-project".into()),
            media: None,
            judgment: Judgment {
                source: JudgmentSource::SelfReview,
                outcome: Outcome::Uncertain,
                observation: "Need another glance".into(),
            },
        };
        lib.save(a.clone()).await?;
        assert!(lib.practice_matches(routes.clone()).await?.is_empty());
        a.id = Uuid::new_v4();
        a.captured_at_ms += 1;
        a.judgment.outcome = Outcome::Observed;
        a.judgment.observation = "The heavier outline led to Save.".into();
        lib.save(a.clone()).await?;
        let found = lib.practice_matches(routes.clone()).await?;
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].route.lesson, "maps-legend");
        assert_eq!(found[0].earlier, a);
        assert!(lib.practice_revisit(41).await?.is_none());
        assert_eq!(lib.practice_revisit(43).await?.unwrap().id, a.id);
        lib.close().await?;
        let reopened = Library::open(data.path().to_owned()).await?;
        assert_eq!(reopened.practice_matches(routes).await?[0].earlier.id, a.id);
        // A removed curriculum route must not revive an old recommendation.
        assert!(reopened.practice_matches(vec![]).await?.is_empty());
        reopened.close().await
    })
}
