//! The studio's icons and the asset source that serves them.
//!
//! About two dozen glyphs drawn like construction marks, at one 1.5-unit stroke on a 24-unit
//! square. They are compiled into the binary, so they draw with networking off and without an
//! installed asset folder. GPUI draws an SVG as a mask in the element's text colour, so an icon
//! takes the colour of the text beside it and stays a shape, never only a colour.

use gpui::{AssetSource, Result, SharedString, Styled, Svg, svg};
use std::borrow::Cow;

macro_rules! icon {
    ($name:literal) => {
        (
            concat!("icons/", $name, ".svg"),
            include_bytes!(concat!("../assets/icons/", $name, ".svg")).as_slice(),
        )
    };
}

/// Every icon, by the path an [`svg`] element asks for.
pub const ICONS: &[(&str, &[u8])] = &[
    icon!("angle"),
    icon!("back"),
    icon!("clock"),
    icon!("close"),
    icon!("contour"),
    icon!("crosshair"),
    icon!("dividers"),
    icon!("drawer"),
    icon!("eraser"),
    icon!("grid"),
    icon!("lamp"),
    icon!("next"),
    icon!("pencil"),
    icon!("photo"),
    icon!("pin"),
    icon!("plumb-line"),
    icon!("print"),
    icon!("ruler"),
    icon!("sight"),
    icon!("sketchbook"),
    icon!("split"),
    icon!("tick"),
    icon!("tile"),
    icon!("zoom-in"),
    icon!("zoom-out"),
];

/// Serves the bundled icons to GPUI and to gpui-component's `Icon`.
pub struct StudioAssets;

impl AssetSource for StudioAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some((_, bytes)) = ICONS.iter().find(|(name, _)| *name == path) {
            return Ok(Some(Cow::Borrowed(*bytes)));
        }
        Ok(gpui_kit_assets::Assets::get(path).map(|asset| asset.data))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths = gpui_kit_assets::Assets.list(path)?;
        paths.extend(
            ICONS
                .iter()
                .filter(|(name, _)| name.starts_with(path))
                .map(|(name, _)| SharedString::from(*name)),
        );
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}

/// The icon called `name` (for example `"plumb-line"`), sized to sit beside a label.
pub fn icon(name: &str) -> Svg {
    svg()
        .path(SharedString::from(format!("icons/{name}.svg")))
        .size(crate::theme::ICON_SIZE)
        .flex_shrink_0()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_component::IconNamed;

    /// Every file in the icon folder is served, and each one is a 24-unit square drawn with
    /// strokes at the one icon weight.
    #[test]
    fn every_icon_is_served_and_drawn_at_one_weight() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/icons");
        let mut files: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".svg"))
            .collect();
        files.sort();
        assert!(
            files.len() >= 24,
            "about two dozen icons, found {}",
            files.len()
        );
        assert_eq!(
            files.len(),
            ICONS.len(),
            "an icon file is not listed in ICONS"
        );
        for file in &files {
            let path = format!("icons/{file}");
            let bytes = StudioAssets.load(&path).unwrap().expect("served");
            let text = std::str::from_utf8(&bytes).unwrap();
            assert!(text.contains(r#"viewBox="0 0 24 24""#), "{file}");
            assert!(text.contains(r#"stroke-width="1.5""#), "{file}");
            assert!(
                !text.contains("stroke-width=\"") || text.matches("stroke-width").count() == 1,
                "{file}"
            );
        }
        let listed = StudioAssets.list("icons/").unwrap();
        for component in [
            gpui_component::IconName::Close,
            gpui_component::IconName::Check,
            gpui_component::IconName::ChevronRight,
        ] {
            let path = component.path();
            assert!(listed.contains(&path));
            let bytes = StudioAssets
                .load(&path)
                .unwrap()
                .expect("bundled component icon");
            assert!(std::str::from_utf8(&bytes).unwrap().contains("<svg"));
        }
        assert!(StudioAssets.load("icons/missing.svg").unwrap().is_none());
    }
}
