//! The app icon the packager installs: every rendered size is present with transparency,
//! its provenance flags it for review, and the window's app_id names the desktop entry.

use std::path::Path;

fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

#[test]
fn every_icon_size_is_rendered_as_rgba() {
    let icon = root().join("crates/studio/assets/icon");
    for source in [
        "drawing-studio.svg",
        "drawing-studio-small.svg",
        "drawing-studio-full-bleed.svg",
        "AppIcon.icon/icon.json",
        "AppIcon.icon/Assets/artwork.png",
    ] {
        assert!(icon.join(source).is_file(), "missing icon source {source}");
    }
    for size in [16u32, 32, 48, 64, 128, 256, 512, 1024] {
        let path = icon.join(format!("png/drawing-studio-{size}.png"));
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert_eq!(
            &bytes[..8],
            b"\x89PNG\r\n\x1a\n",
            "{} is not a PNG",
            path.display()
        );
        assert_eq!(&bytes[12..16], b"IHDR");
        let width = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
        let height = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
        assert_eq!((width, height), (size, size), "{}", path.display());
        // Colour type 6 is RGBA: the tile's rounded corners must stay transparent.
        assert_eq!(bytes[25], 6, "{} has no alpha channel", path.display());
    }
    let provenance = std::fs::read_to_string(icon.join("PROVENANCE.md")).unwrap();
    assert!(provenance.contains("Flagged for an illustrator's review"));
}

#[test]
fn the_window_app_id_names_the_desktop_entry() {
    let assembler = std::fs::read_to_string(root().join("packaging/assemble.py")).unwrap();
    let main = std::fs::read_to_string(root().join("crates/studio/src/main.rs")).unwrap();
    let id = "org.drawlikeescher.DrawingStudio";
    assert!(assembler.contains(&format!("APP_ID = \"{id}\"")));
    // Every window opens through crate::open_window, which sets this id (see main.rs tests).
    assert!(main.contains(&format!("pub const APP_ID: &str = \"{id}\";")));
    assert!(main.contains("app_id: Some(APP_ID.into())"));
}
