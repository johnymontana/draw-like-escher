use studio_library::{Attempt, Judgment, JudgmentSource, Library, Outcome, PracticeMode, Uuid};

#[test]
#[ignore = "requires packaged librelate_ffi or RELATE_LIB"]
fn screen_deck_preserves_order_notes_and_previous_flow_when_a_save_fails() -> anyhow::Result<()> {
    futures::executor::block_on(async {
        let data = tempfile::tempdir()?;
        let lib = Library::open(data.path().to_owned()).await?;
        let mut ids = Vec::new();
        for (index, caption) in ["Start", "Enter a field", "Saved", "Specify a name"]
            .iter()
            .enumerate()
        {
            let attempt = Attempt {
                id: Uuid::new_v4(),
                captured_at_ms: index as i64,
                lesson_id: "ui-project".into(),
                version: 1,
                exercise_id: "transfer".into(),
                criterion_id: "read-flow".into(),
                criterion_prompt: "Did the reader return to the field?".into(),
                skill_id: "reader-test".into(),
                mode: PracticeMode::Independent,
                practice_only: None,
                caption: caption.to_string(),
                paper_page: Some(format!("Page {}", index + 1)),
                project_id: Some("ui-project".into()),
                media: None,
                judgment: Judgment {
                    source: JudgmentSource::ReaderTest,
                    outcome: Outcome::Unreviewed,
                    observation: String::new(),
                },
            };
            ids.push(lib.save(attempt).await?);
        }
        lib.set_edition(ids.clone()).await?;
        lib.save_paper_flow(ids.clone()).await?;
        lib.add_reader_note(ids[0], "The reader returned to the name field.".into())
            .await?;
        let mut reversed = ids.clone();
        reversed.reverse();
        lib.set_edition(reversed.clone()).await?;
        let mut broken = ids.clone();
        broken[3] = Uuid::new_v4();
        assert!(lib.save_paper_flow(broken).await.is_err());
        assert!(
            lib.save_paper_flow(vec![ids[0], ids[0], ids[1]])
                .await
                .is_err()
        );
        assert!(lib.save_paper_flow(ids[..2].to_vec()).await.is_err());
        lib.close().await?;
        let reopened = Library::open(data.path().to_owned()).await?;
        assert_eq!(reopened.edition().await?, reversed);
        assert_eq!(reopened.paper_flows().await?, vec![ids.clone()]);
        assert_eq!(
            reopened.reader_notes(ids[0]).await?,
            ["The reader returned to the name field."]
        );
        // Updating the same start study replaces only that rehearsal, leaving the edition alone.
        reopened.save_paper_flow(ids[..3].to_vec()).await?;
        assert_eq!(reopened.paper_flows().await?, vec![ids[..3].to_vec()]);
        assert_eq!(reopened.edition().await?, reversed);
        reopened.close().await
    })
}
