//! The existing packaged Linux fixture must travel to the browser and come back intact.
use anyhow::Result;
use std::path::PathBuf;
use studio_library::Library;

#[test]
#[ignore = "requires the native Relate library"]
fn logical_exchange_round_trips_the_desktop_release_fixture() -> Result<()> {
    futures::executor::block_on(async {
        let temp = tempfile::tempdir()?;
        let fresh = temp.path().join("original");
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../packaging/fixtures/linux-1.5-sketchbook.zip");
        Library::restore_archive(fixture, fresh.clone()).await?;
        let original = Library::open(fresh).await?;
        let fixture_file = std::env::var_os("DLE_WEB_FIXTURE_OUT")
            .map(PathBuf::from)
            .unwrap_or_else(|| temp.path().join("pages.studio.json"));
        original.export_exchange(fixture_file.clone()).await?;
        let exchange_file = std::env::var_os("DLE_WEB_BROWSER_RETURN")
            .map(PathBuf::from)
            .unwrap_or(fixture_file);
        // A framed browser photo is staged under its digest, without a file suffix.
        // Verify the geometry decoder reads the bytes and preserves upright coordinates.
        let mut framed: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&exchange_file)?)?;
        let picture = framed["pages"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|p| p["media"].is_object())
            .unwrap();
        let picture_id = picture["id"].as_str().unwrap().to_string();
        let corners = serde_json::json!([[0.1, 0.1], [0.9, 0.1], [0.9, 0.9], [0.1, 0.9]]);
        picture["framing"] = corners.clone();
        picture["observation_date"] = serde_json::json!("2026-12-02");
        picture["criterion_label"] = serde_json::json!("Original label");
        picture["judgment"]["checked_at_ms"] = serde_json::json!(123456);
        framed["version"] = serde_json::json!(2);
        let framed_file = temp.path().join("framed.studio.json");
        std::fs::write(&framed_file, serde_json::to_vec(&framed)?)?;
        let bad_file = temp.path().join("invalid.studio.json");
        let bad_dir = temp.path().join("rejected");
        let mut future = framed.clone();
        future["version"] = serde_json::json!(99);
        std::fs::write(&bad_file, serde_json::to_vec(&future)?)?;
        let failure = Library::restore_exchange(bad_file.clone(), bad_dir.clone())
            .await
            .unwrap_err();
        assert!(
            failure
                .to_string()
                .contains("Unsupported sketchbook exchange")
        );
        assert!(!bad_dir.exists());
        let mut bad = framed.clone();
        bad["settings"]["readerTrials"] = serde_json::json!([{
            "id":uuid::Uuid::new_v4(),"task":"Find the map","cards":[uuid::Uuid::new_v4()],"notes":[]
        }]);
        std::fs::write(&bad_file, serde_json::to_vec(&bad)?)?;
        assert!(
            Library::restore_exchange(bad_file.clone(), bad_dir.clone())
                .await
                .is_err()
        );
        assert!(!bad_dir.exists());
        bad = framed.clone();
        bad["pages"][0]["observation_date"] = serde_json::json!("2026-02-29");
        std::fs::write(&bad_file, serde_json::to_vec(&bad)?)?;
        assert!(
            Library::restore_exchange(bad_file, bad_dir.clone())
                .await
                .is_err()
        );
        assert!(!bad_dir.exists());
        let framed_dir = temp.path().join("framed");
        Library::restore_exchange(framed_file, framed_dir.clone()).await?;
        let framed_lib = Library::open(framed_dir).await?;
        let framed_export = temp.path().join("framed-export.studio.json");
        framed_lib.export_exchange(framed_export.clone()).await?;
        let returned: serde_json::Value = serde_json::from_slice(&std::fs::read(framed_export)?)?;
        let returned = returned["pages"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == picture_id)
            .unwrap();
        assert_eq!(returned["framing"], corners);
        assert_eq!(returned["observation_date"], "2026-12-02");
        assert_eq!(returned["criterion_label"], "Original label");
        assert_eq!(returned["judgment"]["checked_at_ms"], 123456);
        framed_lib.close().await?;
        let dest = temp.path().join("returned");
        Library::restore_exchange(exchange_file, dest.clone()).await?;
        let restored = Library::open(dest).await?;
        let expected = original.portfolio().await?;
        let actual = restored.portfolio().await?;
        for drawing in &expected {
            assert!(actual.contains(drawing));
            assert_eq!(
                original.reader_notes(drawing.id).await?,
                restored.reader_notes(drawing.id).await?
            );
            if let Some(media) = &drawing.media {
                assert_eq!(
                    std::fs::read(original.media_path(media.clone()).await?)?,
                    std::fs::read(restored.media_path(media.clone()).await?)?
                );
            }
        }
        assert_eq!(original.edition().await?, restored.edition().await?);
        if std::env::var_os("DLE_WEB_BROWSER_RETURN").is_some() {
            let from_browser = actual
                .iter()
                .find(|p| p.caption == "Browser contour")
                .unwrap();
            assert_eq!(from_browser.paper_page.as_deref(), Some("B / 16"));
            assert!(from_browser.media.is_some());
            assert_eq!(restored.previous_answers(from_browser.id).await?.len(), 1);
        }
        restored.close().await?;
        original.close().await
    })
}

#[test]
#[ignore = "requires the native Relate library and browser fixture environment"]
fn exchange_browser_candidate_through_native() -> Result<()> {
    let Some(source) = std::env::var_os("DLE_BROWSER_EXCHANGE_IN") else {
        return Ok(());
    };
    let output = std::env::var_os("DLE_BROWSER_EXCHANGE_OUT")
        .expect("Provide an unused destination for the returned archive");
    futures::executor::block_on(async {
        let temp = tempfile::tempdir()?;
        let restored = temp.path().join("browser-return");
        Library::restore_exchange(source.into(), restored.clone()).await?;
        let lib = Library::open(restored).await?;
        lib.export_exchange(output.into()).await?;
        lib.close().await
    })
}
