//! Design tokens: the one place that holds the studio's colours, type and print styles.
//!
//! Every view reads its values from here. Names describe the role a value plays, not the
//! colour it happens to be, so the identity can change without touching the views. The values
//! are today's, unchanged. Several roles still carry near-identical per-window variants
//! (`TEXT_*`, `BORDER_*`, the accent greens); each variant is kept distinct so the look does
//! not move, and they are the first candidates for unification.
//!
//! Spacing and radii use GPUI's named steps at the call sites (`p_1`..`p_8`, `gap_1`..`gap_3`
//! on a 4 px grid at the default text size; `rounded_md` for controls and cards,
//! `rounded_sm` for paper-screen controls). Type sizes other than the roles below use GPUI's
//! named scale (`text_xs`, `text_sm`, `text_lg`, `text_xl`, `text_2xl`, `text_3xl`).

use gpui::Rems;

// Grounds

/// Ground of every studio window.
pub const SURFACE: u32 = 0xf7f4ec;
/// Ground of the sketchbook archive window.
pub const SURFACE_ARCHIVE: u32 = 0xfaf8f2;
/// A paper card laid on the ground (paper screen cards).
pub const SURFACE_CARD: u32 = 0xfffef8;
/// Backdrop behind the enlarged lesson reference image.
pub const SURFACE_STAGE: u32 = 0xede9df;
/// Lamp mode: the dimmed bench around the lit reference (the plan's lamp bench).
pub const LAMP_BENCH: u32 = 0x171614;
/// Lamp mode: labels on the bench, 12.22:1.
pub const LAMP_TEXT: u32 = 0xd8d4ca;
/// Lamp mode: control edges on the bench, 4.35:1.
pub const LAMP_RULE: u32 = 0x807c74;
/// Lamp mode: a hovered control on the bench; lamp text on it is 9.93:1.
pub const LAMP_HOVER: u32 = 0x2a2825;
/// Backdrop behind the image in the comparison guides.
pub const SURFACE_GUIDE_IMAGE: u32 = 0xe6e3d9;
/// Ground of the terrain plan drawing.
pub const SURFACE_TERRAIN_PLAN: u32 = 0xfbf9f2;

// Text

/// Body text in the lesson, desk and print windows.
pub const TEXT: u32 = 0x262e2a;
/// Body text in the sketchbook archive window.
pub const TEXT_ARCHIVE: u32 = 0x253b30;
/// Body text in the drawing review and revision review windows.
pub const TEXT_REVIEW: u32 = 0x303c35;
/// Body text in the paper screens and terrain windows; also terrain contour lines.
pub const TEXT_TOOL: u32 = 0x303a32;
/// Body text in the comparison guides window.
pub const TEXT_GUIDES: u32 = 0x2d392e;
/// Body text in the practice suggestions window.
pub const TEXT_SUGGESTIONS: u32 = 0x303b33;
/// Body text in the tile tool; also tile outlines and the pivot cross.
pub const TEXT_TILE: u32 = 0x35423b;

// Accent

/// The studio accent: primary actions, links, labels and the self-check bar.
pub const ACCENT: u32 = 0x365d4d;
/// Primary action under the pointer.
pub const ACCENT_HOVER: u32 = 0x274637;
/// Text on an accent fill.
pub const ON_ACCENT: u32 = 0xffffff;
/// Action links inside the drawing review window.
pub const ACCENT_REVIEW_LINK: u32 = 0x356353;
/// Card labels on the paper screens.
pub const ACCENT_CARD_LABEL: u32 = 0x346449;

// Boundaries

/// Control borders and dividers in the lesson and desk.
pub const BORDER: u32 = 0xc4c5b9;
/// Control borders in the sketchbook archive window.
pub const BORDER_ARCHIVE: u32 = 0xb7c3b9;
/// Control borders and section rules in the review windows.
pub const BORDER_REVIEW: u32 = 0xb7c5be;
/// Control borders in the drawing review window.
pub const BORDER_REVIEW_CONTROL: u32 = 0xb9c6bb;
/// Control borders on the paper screens.
pub const BORDER_SCREENS_CONTROL: u32 = 0xb8c5b7;
/// Edge of a paper screen card.
pub const BORDER_CARD: u32 = 0xcecbbb;
/// Control borders in the comparison guides.
pub const BORDER_GUIDES_CONTROL: u32 = 0xafb9ae;
/// Control borders in the terrain tool.
pub const BORDER_TERRAIN_CONTROL: u32 = 0xaeb6a9;
/// Control borders in the tile tool.
pub const BORDER_TILE_CONTROL: u32 = 0xb6c0b8;
/// Control borders in the practice suggestions window.
pub const BORDER_SUGGESTIONS_CONTROL: u32 = 0xb9bdaa;
/// Section rule in the practice suggestions window.
pub const RULE_SUGGESTIONS: u32 = 0xc4c8ba;
/// Side bar beside a quoted reader note on the paper screens.
pub const QUOTE_BAR_NOTES: u32 = 0x627861;
/// Side bar beside a quoted earlier observation in practice suggestions.
pub const QUOTE_BAR_STUDY: u32 = 0x607b62;

// States

/// Selected row, chip or catalogue entry.
pub const SELECTED: u32 = 0xdde6dc;
/// Catalogue row under the pointer.
pub const HOVER_ROW: u32 = 0xe4e8df;
/// Secondary lesson control under the pointer.
pub const HOVER_CONTROL: u32 = 0xe9e7df;
/// Desk control under the pointer.
pub const HOVER_DESK_CONTROL: u32 = 0xe5e7de;
/// Paper screen control under the pointer.
pub const HOVER_SCREENS_CONTROL: u32 = 0xe6eee3;
/// Keyboard focus ring; also the tile grid cursor.
pub const FOCUS_RING: u32 = 0x193e73;
/// Fill behind a focused control.
pub const FOCUS_FILL: u32 = 0xd9e9ff;
/// Text in a focused control.
pub const FOCUS_TEXT: u32 = 0x142c48;

// Comparison guides

/// The measured angle, vertex rings and point labels the studio draws over the image.
pub const GUIDE_CONSTRUCTION: u32 = 0x205b42;
/// The vertical reference through the corner and the marking cursor.
pub const GUIDE_REFERENCE: u32 = 0xa44730;
/// Halo under each vertex ring so it reads on any image.
pub const GUIDE_HALO: u32 = 0xffffff;
/// The prediction the learner chose.
pub const GUIDE_PREDICTION_CHOSEN: u32 = 0xc8ddcb;

// Terrain tool

/// The transect, its start, matched crossings and the plotted profile.
pub const TERRAIN_ROUTE: u32 = 0x36654e;
/// The transect end and unmatched crossings.
pub const TERRAIN_END: u32 = 0xa74f39;
/// The keyboard cursor on the plan.
pub const TERRAIN_CURSOR: u32 = 0x8a796b;
/// Height lines behind the profile plot.
pub const TERRAIN_PROFILE_GRID: u32 = 0xdadcd3;

// Tile tool

/// Fill of tiles on even positions in the preview.
pub const TILE_FILL_EVEN: u32 = 0xc4d5c2;
/// Fill of tiles on odd positions in the preview.
pub const TILE_FILL_ODD: u32 = 0xe4e9da;
/// An edge segment of the centre tile with no matching neighbour.
pub const TILE_SEAM_ERROR: u32 = 0x9e442c;
/// Edge of an outline grid cell.
pub const GRID_CELL_BORDER: u32 = 0xd4d9d0;
/// Empty outline grid cell.
pub const GRID_CELL: u32 = 0xf8f6ee;
/// Cell on the repeat square.
pub const GRID_REPEAT: u32 = 0xb6c7ae;
/// A chosen boundary point.
pub const GRID_POINT: u32 = 0x466c5b;
/// The first boundary point.
pub const GRID_FIRST_POINT: u32 = 0xa95339;
/// Outline grid cell under the pointer.
pub const GRID_HOVER: u32 = 0x9eb6a6;

// Type

/// Display face for window, lesson and plate titles.
pub const DISPLAY_FAMILY: &str = "Liberation Serif";
/// Lesson title on the lesson screen. It is shown at this size only on the lesson's opening
/// step, and stays smaller than the step headline so the instruction is the largest text.
pub const LESSON_TITLE_SIZE: Rems = Rems(1.5);
/// Step headline on the lesson screen: the instruction, and the largest text on every step.
pub const STEP_HEADLINE_SIZE: Rems = Rems(1.875);
/// Line height of the step headline, as a multiple of its size.
pub const STEP_HEADLINE_LEADING: f32 = 1.2;
/// Lesson title in the catalogue detail.
pub const CATALOG_TITLE_SIZE: Rems = Rems(2.);
/// Base text sizes, in pixels, offered by the display controls.
pub const TEXT_SIZE_STEPS: [f32; 5] = [16., 20., 24., 28., 32.];
/// The base text size, in pixels, shown as 100%.
pub const TEXT_SIZE_REFERENCE: f32 = 16.;

// Lesson stage

/// Share of the lesson stage's width that the art plate takes when the instructions sit
/// beside it. The plate runs the full height of the stage and the art scales to fit inside it.
pub const STAGE_PLATE_SHARE: f32 = 0.6;
/// Widest instruction column beside the art plate, in multiples of the base text size
/// (about 46 characters of step text).
pub const INSTRUCTION_MEASURE_REMS: f32 = 30.;
/// Narrowest instruction column beside the art plate, in multiples of the base text size.
/// When the window cannot spare this much, the art stacks under the instructions instead.
pub const INSTRUCTION_MIN_REMS: f32 = 18.;
/// Tallest that stacked art may be, as a share of the window height.
pub const STACKED_ART_HEIGHT_SHARE: f32 = 0.55;
/// Width-to-height ratio assumed for art whose own size cannot be read.
pub const ART_FALLBACK_RATIO: f32 = 5. / 3.;

// Print and export stylesheets

/// Stylesheet for printed exercises, review sheets and paper screens.
pub const PRINT_SHEET: &str = r#"
@page { margin: 16mm; }
* { box-sizing:border-box; } body { margin: 12mm auto; max-width: 185mm; color:#202421; background:white; font:11pt/1.42 Arial,sans-serif; overflow-wrap:anywhere; }
h1,h2 {font-family:Georgia,serif; font-weight:normal; page-break-after:avoid;} h1 {font-size:22pt;margin:0 0 4mm} h2 {font-size:15pt;margin:4mm 0 2mm}
p {margin:1.5mm 0 3mm} figure {margin:3mm 0;break-inside:avoid} img {max-width:100%;object-fit:contain} figcaption,.meta {font-size:9pt;color:#373b38}
table {width:100%;table-layout:fixed;border-collapse:collapse} td {width:50%;vertical-align:top;padding:3mm;border:1px solid #89918b} .blank {height:42mm;border:1px dashed #788078;padding:3mm}
@media print {body {margin:0;max-width:none} .page {page-break-before:always;break-before:page}}
"#;

/// Stylesheet for the folded atlas booklet.
pub const ATLAS_SHEET: &str = r#"
@page{size:landscape;margin:10mm}
*{box-sizing:border-box}body{margin:0 auto;max-width:280mm;color:#202820;background:white;font:10pt/1.27 Arial,sans-serif}
h1,h2,p{margin:0 0 2mm}h1,h2{font-family:Georgia,serif;font-weight:normal}h1{font-size:19pt}h2{font-size:13pt}
header,.assembly,.notes{padding:3mm 0}.strip{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));border:.45mm solid #262c27;width:100%;height:105mm;break-inside:avoid}
.panel{min-width:0;padding:3.5mm 3mm;display:flex;flex-direction:column;gap:1.5mm;overflow-wrap:anywhere}
.panel+.panel{border-left:.35mm dashed #555d55}.panel:nth-child(3){border-left-style:dotted}
.meta{font-size:8.5pt}.panel h2{margin:0}.drawing{display:block;height:48mm;width:100%;object-fit:contain}
.space{height:48mm;flex-shrink:0;border:1px dashed #7b807b;padding:2mm;color:#3e443e;font-size:8.5pt}
.caption{font:11pt/1.18 Georgia,serif;margin:0}.page-ref{font-size:8.5pt;margin:0}.edition-line{margin:auto 0 0;font-size:8pt}
.assembly{max-width:250mm}.notes{break-before:page;page-break-before:always;overflow-wrap:anywhere}.notes p{white-space:pre-wrap}.folds{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));font-size:8pt}
.folds span{padding-left:1mm}.notes section{margin:5mm 0}@media screen{body{padding:6mm}.strip{min-height:105mm;height:auto}.assembly{margin-top:4mm}}
"#;

/// Stylesheet for the fresh reading view opened in the browser.
pub const READING_SHEET: &str = "body{max-width:52rem;margin:2rem auto;padding:0 1rem;font:1.15rem/1.55 system-ui,sans-serif;color:#192c23;background:#fff}h1,h2{font-family:Georgia,serif}img{display:block;max-width:100%;max-height:27rem}a:focus-visible{outline:3px solid #124272}section{margin:2.5em 0}";

#[cfg(test)]
mod tests {
    /// Colour literals and raw type sizes belong in this module, not in the views.
    #[test]
    fn views_hold_no_colour_or_size_literals() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut found = Vec::new();
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|e| e != "rs") || path.ends_with("theme.rs") {
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap();
            for (n, line) in source.lines().enumerate() {
                let b = line.as_bytes();
                let hex = |at: usize, len: usize| {
                    b.len() >= at + len
                        && b[at..at + len].iter().all(u8::is_ascii_hexdigit)
                        && b.get(at + len).is_none_or(|c| !c.is_ascii_alphanumeric())
                };
                let literal = (0..b.len()).any(|i| {
                    (b[i..].starts_with(b"0x") && hex(i + 2, 6))
                        || (b[i] == b'#' && (hex(i + 1, 6) || hex(i + 1, 3)))
                });
                let unit = |at: usize, u: &[u8]| {
                    b[at..].starts_with(u)
                        && b.get(at + u.len()).is_none_or(|c| !c.is_ascii_alphanumeric())
                };
                let css_size = (1..b.len())
                    .any(|i| b[i - 1].is_ascii_digit() && (unit(i, b"pt") || unit(i, b"rem")));
                let raw_size =
                    css_size || line.contains("rems(") || line.contains("Liberation Serif");
                if literal || raw_size {
                    found.push(format!("{}:{}", path.display(), n + 1));
                }
            }
        }
        assert!(found.is_empty(), "move these values into theme.rs: {found:?}");
    }
}
