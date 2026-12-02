//! Opens the portable Linux release fixture using the engine for the current host.
use sha2::{Digest, Sha256};
use studio_library::{JudgmentSource, Library, Outcome};

#[test]
#[ignore = "requires the native Relate library for this host"]
fn opens_the_linux_release_fixture_on_this_host() -> anyhow::Result<()> {
    futures::executor::block_on(async {
        let fixture = std::env::var_os("DLE_RELEASE_ARCHIVE")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../packaging/fixtures/linux-1.5-sketchbook.zip")
            });
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("library");
        Library::restore_archive(fixture, path.clone()).await?;
        let lib = Library::open(path).await?;
        let pages = lib.portfolio().await?;
        assert_eq!(pages.len(), 2);
        let original = pages.iter().find(|a| a.version == 1).unwrap();
        let revised = pages.iter().find(|a| a.version == 2).unwrap();
        assert_eq!(original.paper_page.as_deref(), Some("B / 14"));
        assert_eq!(original.caption, "Angular handle");
        assert_eq!(original.judgment.source, JudgmentSource::SelfReview);
        assert_eq!(original.judgment.outcome, Outcome::Observed);
        assert_eq!(revised.caption, "Reworked handle");
        assert_eq!(lib.edition().await?, vec![revised.id, original.id]);
        assert_eq!(lib.reader_notes(original.id).await?, ["Reader found it"]);
        let media = revised.media.clone().unwrap();
        let bytes = std::fs::read(lib.media_path(media).await?)?;
        assert_eq!(
            format!("{:x}", Sha256::digest(bytes)),
            "5467917e7923bf593605c003639307b613ebd4c0e4e33ba30cd825b09067c0bb"
        );
        lib.close().await
    })
}
