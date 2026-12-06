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
