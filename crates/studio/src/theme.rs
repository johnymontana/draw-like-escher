//! Design tokens: the one place that holds the studio's colours, type and print styles.
//!
//! Every view reads its values from here. Names describe the role a value plays, not the
//! colour it happens to be, so the identity can change without touching the views. The values
//! are today's, except where a state or boundary had to reach 3:1 (I-state-contrast): the
//! control borders, dividers and card edges now share [`BORDER`], selection is an accent fill,
//! and the tile grid's cells, repeat square and points were darkened. Several roles still carry
//! near-identical per-window variants (`TEXT_*`, the accent greens); they are the first
//! candidates for unification.
//!
//! `qa/CONTRAST.md` is generated from these tokens by the tests below, which fail when a text
//! pair falls under 4.5:1 or a boundary, selection, focus or mark pair under 3:1.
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

/// Control borders and dividers in the lesson and desk: 3.46:1 on the ground and 3.14:1 on
/// the stage, the darkest ground a control sits on.
pub const BORDER: u32 = 0x828477;
/// Control borders in the sketchbook archive window.
pub const BORDER_ARCHIVE: u32 = BORDER;
/// Control borders and section rules in the review windows.
pub const BORDER_REVIEW: u32 = BORDER;
/// Control borders in the drawing review window.
pub const BORDER_REVIEW_CONTROL: u32 = BORDER;
/// Control borders on the paper screens.
pub const BORDER_SCREENS_CONTROL: u32 = BORDER;
/// Edge of a paper screen card.
pub const BORDER_CARD: u32 = BORDER;
/// Control borders in the comparison guides.
pub const BORDER_GUIDES_CONTROL: u32 = BORDER;
/// Control borders in the terrain tool.
pub const BORDER_TERRAIN_CONTROL: u32 = BORDER;
/// Control borders in the tile tool.
pub const BORDER_TILE_CONTROL: u32 = BORDER;
/// Control borders in the practice suggestions window.
pub const BORDER_SUGGESTIONS_CONTROL: u32 = BORDER;
/// Section rule in the practice suggestions window.
pub const RULE_SUGGESTIONS: u32 = BORDER;
/// Edge of a text field (the component library's own edge is 1.15:1 on the ground).
pub const INPUT_EDGE: u32 = BORDER;
/// Side bar beside a quoted reader note on the paper screens.
pub const QUOTE_BAR_NOTES: u32 = 0x627861;
/// Side bar beside a quoted earlier observation in practice suggestions.
pub const QUOTE_BAR_STUDY: u32 = 0x607b62;

// States

/// Selected row, chip or catalogue entry: an accent fill, 6.75:1 on the ground. The old pale
/// tint was 1.16:1, too faint to show which chip was chosen.
pub const SELECTED: u32 = ACCENT;
/// Text on a selected row or chip.
pub const ON_SELECTED: u32 = ON_ACCENT;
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
/// The light edge on both sides of the focus ring and under every keyboard cursor, so the
/// ring reads against any ground, fill or image, the lamp bench included.
pub const FOCUS_HALO: u32 = 0xffffff;
/// Stroke width of the keyboard cursors in the tile, terrain and guides tools, in pixels.
pub const CURSOR_STROKE: f32 = 3.;
/// Width of the halo each side of a cursor stroke, in pixels.
pub const CURSOR_HALO_WIDTH: f32 = 1.5;
/// Fill behind the photo drop area while a file is held over it.
pub const FOCUS_FILL: u32 = 0xd9e9ff;
/// Space between a text field's edge and its text, in pixels: gpui-component 0.5's inset,
/// which 0.12 narrowed to 10.
pub const INPUT_INSET: f32 = 12.;

// Comparison guides

/// The measured angle, vertex rings and point labels the studio draws over the image.
pub const GUIDE_CONSTRUCTION: u32 = 0x205b42;
/// The vertical reference through the corner and the marking cursor.
pub const GUIDE_REFERENCE: u32 = 0xa44730;
/// Halo under each vertex ring so it reads on any image.
pub const GUIDE_HALO: u32 = 0xffffff;
/// The prediction the learner chose (a selected chip).
pub const GUIDE_PREDICTION_CHOSEN: u32 = SELECTED;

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
pub const GRID_CELL_BORDER: u32 = 0x868f80;
/// Empty outline grid cell.
pub const GRID_CELL: u32 = 0xf8f6ee;
/// Cell on the repeat square.
pub const GRID_REPEAT: u32 = 0x7d9277;
/// A chosen boundary point: 3:1 on the repeat square as well as on an empty cell.
pub const GRID_POINT: u32 = 0x2a4436;
/// The first boundary point. It also carries a letter, so it never differs by hue alone.
pub const GRID_FIRST_POINT: u32 = 0x6a2b1c;
/// The letter on the first and the latest boundary point.
pub const GRID_MARK_TEXT: u32 = 0xffffff;
/// Size of that letter, in pixels: the grid cells have a fixed size of 18 px.
pub const GRID_MARK_SIZE: f32 = 11.;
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

/// Stylesheet for warm-up drill sheets. Drawings are sized in millimetres and the page keeps
/// the browser's paper size, so a sheet prints at actual size on Letter or A4.
pub const DRILL_SHEET: &str = r#"
@page { margin: 12mm; }
* { box-sizing:border-box; } body { margin: 8mm auto; max-width: 180mm; color:#202421; background:white; font:10pt/1.35 Arial,sans-serif; }
h1,h2 {font-family:Georgia,serif; font-weight:normal; margin:0; page-break-after:avoid;} h1 {font-size:18pt} h2 {font-size:12.5pt;margin-top:3.5mm}
p {margin:1mm 0 1.5mm} .meta {font-size:8.5pt;color:#373b38} .how {font-size:9.5pt}
section {break-inside:avoid} svg {display:block;overflow:visible}
svg .guide {fill:none;stroke:#5d655f;stroke-width:.35} svg .tick, svg .sample {stroke:#202421;stroke-width:.5;stroke-linecap:round}
svg .start {fill:#202421} svg .end {fill:white;stroke:#202421;stroke-width:.45}
svg .label {font:3.4px Arial,sans-serif;fill:#202421} svg .end-left {text-anchor:end} svg .number {font:2.8px Arial,sans-serif;fill:#373b38}
@media print {body {margin:0;max-width:none}}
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

/// The contrast table: every text, boundary, selection, focus and mark pair the studio draws,
/// with its WCAG 2.2 contrast ratio computed from the tokens above.
#[cfg(test)]
mod contrast {
    use super::*;

    /// What a pair carries, and so the ratio it must reach: 4.5:1 for text (WCAG 1.4.3) and
    /// 3:1 for everything else (WCAG 1.4.11).
    #[derive(Clone, Copy, PartialEq)]
    pub(super) enum Kind {
        Text,
        Boundary,
        Selection,
        Focus,
        Mark,
    }

    impl Kind {
        pub(super) fn minimum(self) -> f64 {
            if self == Kind::Text { 4.5 } else { 3. }
        }
        fn name(self) -> &'static str {
            match self {
                Kind::Text => "Text",
                Kind::Boundary => "Boundary",
                Kind::Selection => "Selection",
                Kind::Focus => "Focus",
                Kind::Mark => "Mark",
            }
        }
    }

    pub(super) struct Pair {
        pub(super) kind: Kind,
        pub(super) fore: (&'static str, u32),
        pub(super) back: (&'static str, u32),
        pub(super) role: &'static str,
    }

    macro_rules! pairs {
        ($($kind:ident $fore:ident on $back:ident: $role:literal;)*) => {
            vec![$(Pair {
                kind: Kind::$kind,
                fore: (stringify!($fore), $fore),
                back: (stringify!($back), $back),
                role: $role,
            }),*]
        };
    }

    pub(super) fn pairs() -> Vec<Pair> {
        pairs![
            Text TEXT on SURFACE: "Body text in the lesson, desk and print windows";
            Text TEXT on SURFACE_STAGE: "Lesson close text on the stage";
            Text TEXT on HOVER_CONTROL: "Secondary lesson control label under the pointer";
            Text TEXT on FOCUS_FILL: "Photo drop area while a file is held over it";
            Text TEXT_ARCHIVE on SURFACE_ARCHIVE: "Sketchbook archive window";
            Text TEXT_REVIEW on SURFACE: "Drawing review and revision review windows";
            Text TEXT_TOOL on SURFACE: "Paper screens and terrain windows";
            Text TEXT_TOOL on SURFACE_CARD: "Text on a paper screen card";
            Text TEXT_GUIDES on SURFACE: "Comparison guides window";
            Text TEXT_SUGGESTIONS on SURFACE: "Practice suggestions window";
            Text TEXT_TILE on SURFACE: "Tile tool";
            Text ACCENT on SURFACE: "Links, labels and desk control labels";
            Text ACCENT on SURFACE_STAGE: "Labels on the lesson stage";
            Text ACCENT on HOVER_DESK_CONTROL: "Desk control label under the pointer";
            Text ACCENT on HOVER_ROW: "Catalogue row under the pointer";
            Text ON_ACCENT on ACCENT: "Primary action label";
            Text ON_ACCENT on ACCENT_HOVER: "Primary action label under the pointer";
            Text ON_SELECTED on SELECTED: "Selected row, chip or prediction";
            Text ACCENT_REVIEW_LINK on SURFACE: "Action links in the drawing review window";
            Text ACCENT_CARD_LABEL on SURFACE_CARD: "Card labels on the paper screens";
            Text GUIDE_CONSTRUCTION on SURFACE: "Point letters A, B and C over the image";
            Text GRID_MARK_TEXT on GRID_FIRST_POINT: "Start letter on the first tile point";
            Text GRID_MARK_TEXT on GRID_POINT: "End letter on the latest tile point";
            Text LAMP_TEXT on LAMP_BENCH: "Lamp mode labels";
            Text LAMP_TEXT on LAMP_HOVER: "Lamp mode label under the pointer";
            Boundary BORDER on SURFACE: "Control borders and dividers in the lesson and desk";
            Boundary BORDER on SURFACE_STAGE: "Lesson close controls on the stage";
            Boundary BORDER on SURFACE_CARD: "Controls on a paper screen card";
            Boundary BORDER_ARCHIVE on SURFACE_ARCHIVE: "Sketchbook archive controls";
            Boundary BORDER_REVIEW on SURFACE: "Review window controls and section rules";
            Boundary BORDER_REVIEW_CONTROL on SURFACE: "Drawing review controls";
            Boundary BORDER_SCREENS_CONTROL on SURFACE: "Paper screen controls";
            Boundary BORDER_CARD on SURFACE: "Edge of a paper screen card";
            Boundary BORDER_GUIDES_CONTROL on SURFACE: "Comparison guides controls";
            Boundary BORDER_TERRAIN_CONTROL on SURFACE: "Terrain tool controls";
            Boundary BORDER_TILE_CONTROL on SURFACE: "Tile tool controls";
            Boundary BORDER_SUGGESTIONS_CONTROL on SURFACE: "Practice suggestions controls";
            Boundary RULE_SUGGESTIONS on SURFACE: "Section rule in practice suggestions";
            Boundary INPUT_EDGE on SURFACE: "Text field edge on the ground";
            Boundary INPUT_EDGE on ON_ACCENT: "Text field edge against the field's white fill";
            Boundary ACCENT on SURFACE: "Primary action fill";
            Boundary LAMP_RULE on LAMP_BENCH: "Lamp mode control edges";
            Boundary QUOTE_BAR_NOTES on SURFACE: "Bar beside a quoted reader note";
            Boundary QUOTE_BAR_STUDY on SURFACE: "Bar beside a quoted earlier observation";
            Boundary GRID_CELL_BORDER on GRID_CELL: "Edge of an outline grid cell";
            Boundary GRID_REPEAT on GRID_CELL: "Cells on the repeat square";
            Boundary TEXT_TILE on TILE_FILL_EVEN: "Tile outline on a shaded tile";
            Boundary TEXT_TILE on SURFACE: "Tile outline on the ground";
            Selection SELECTED on SURFACE: "Selected row, chip or prediction on the ground";
            Selection SELECTED on SURFACE_STAGE: "Selected chip on the stage";
            Selection GRID_POINT on GRID_CELL: "A chosen tile point on an empty cell";
            Selection GRID_POINT on GRID_REPEAT: "A chosen tile point on the repeat square";
            Selection GRID_FIRST_POINT on GRID_CELL: "The first tile point on an empty cell";
            Selection GRID_FIRST_POINT on GRID_REPEAT: "The first tile point on the repeat square";
            Focus FOCUS_RING on SURFACE: "Focus ring on the studio ground";
            Focus FOCUS_RING on SURFACE_ARCHIVE: "Focus ring in the sketchbook archive";
            Focus FOCUS_RING on SURFACE_STAGE: "Focus ring on the lesson stage";
            Focus FOCUS_RING on SURFACE_CARD: "Focus ring on a paper screen card";
            Focus FOCUS_RING on FOCUS_HALO: "Focus ring and cursors against their halo";
            Focus FOCUS_HALO on LAMP_BENCH: "Focus halo on the lamp bench";
            Focus FOCUS_HALO on ACCENT: "Focus halo beside a primary action or selected chip";
            Focus FOCUS_HALO on GRID_POINT: "Tile cursor halo over a chosen point";
            Focus FOCUS_HALO on GRID_FIRST_POINT: "Tile cursor halo over the first point";
            Focus FOCUS_HALO on GRID_REPEAT: "Tile cursor halo over the repeat square";
            Focus FOCUS_RING on GRID_CELL: "Tile cursor on an empty cell";
            Focus GUIDE_REFERENCE on FOCUS_HALO: "Guides cursor against its halo";
            Focus TERRAIN_CURSOR on FOCUS_HALO: "Terrain cursor against its halo";
            Focus TERRAIN_CURSOR on SURFACE_TERRAIN_PLAN: "Terrain cursor on the plan";
            Mark TERRAIN_ROUTE on SURFACE_TERRAIN_PLAN: "Transect, start ring and your ticks";
            Mark TERRAIN_END on SURFACE_TERRAIN_PLAN: "End square and the other crossings";
            Mark TEXT_TOOL on SURFACE_TERRAIN_PLAN: "Contour lines and the summit cross";
            Mark GUIDE_CONSTRUCTION on FOCUS_HALO: "Measured angle and vertex rings on their halo";
            Mark GUIDE_REFERENCE on SURFACE_GUIDE_IMAGE: "Vertical reference beside the image";
            Mark TILE_SEAM_ERROR on TILE_FILL_EVEN: "Unmatched seam on a shaded tile";
            Mark TILE_SEAM_ERROR on TILE_FILL_ODD: "Unmatched seam on a light tile";
        ]
    }

    /// WCAG relative luminance of an `0xRRGGBB` colour.
    fn luminance(color: u32) -> f64 {
        let channel = |shift: u32| {
            let c = f64::from((color >> shift) & 0xff) / 255.;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
    }

    pub(super) fn ratio(a: u32, b: u32) -> f64 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// The Markdown table checked in as `qa/CONTRAST.md`.
    pub(super) fn table() -> String {
        let mut out = String::from(
            "# Contrast table

<!-- Generated from crates/studio/src/theme.rs. Regenerate with:
     UPDATE_CONTRAST_TABLE=1 cargo test --locked --offline -p drawing-studio contrast -->

Every pair the studio draws, with its WCAG 2.2 contrast ratio computed from the tokens in \
`theme.rs` (relative luminance of sRGB). Text must reach 4.5:1 (1.4.3). Boundaries, \
selection, focus indicators and marks in the drawing tools must reach 3:1 (1.4.11). A test \
fails when any pair falls short or this file is stale.

The focus ring is 2 px of `FOCUS_RING` drawn outside the control with a 1 px `FOCUS_HALO` \
edge on each side, so its neighbours are always the halo. The tile, terrain and guides \
cursors are 3 px strokes over a halo. Start and end marks differ by shape or letter as well \
as colour: the tile grid writes S and E on its first and latest points, and the terrain plan \
draws a ring at the start, a square at the end, filled dots for the learner's ticks and \
diagonal crosses for the others.

| Kind | Foreground | Background | Ratio | Minimum | Where |
| --- | --- | --- | --- | --- | --- |
",
        );
        for p in pairs() {
            out.push_str(&format!(
                "| {} | `{}` #{:06x} | `{}` #{:06x} | {:.2}:1 | {}:1 | {} |\n",
                p.kind.name(),
                p.fore.0,
                p.fore.1,
                p.back.0,
                p.back.1,
                ratio(p.fore.1, p.back.1),
                p.kind.minimum(),
                p.role
            ));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::contrast;

    #[test]
    fn contrast_ratios_follow_the_wcag_formula() {
        assert!((contrast::ratio(0x000000, 0xffffff) - 21.).abs() < 1e-9);
        assert!((contrast::ratio(0x777777, 0xffffff) - 4.478).abs() < 1e-3);
        assert_eq!(
            contrast::ratio(0x365d4d, 0xf7f4ec),
            contrast::ratio(0xf7f4ec, 0x365d4d)
        );
    }

    #[test]
    fn every_pair_reaches_its_contrast_minimum() {
        let short: Vec<_> = contrast::pairs()
            .into_iter()
            .filter(|p| contrast::ratio(p.fore.1, p.back.1) < p.kind.minimum())
            .map(|p| {
                format!(
                    "{} on {}: {:.2}",
                    p.fore.0,
                    p.back.0,
                    contrast::ratio(p.fore.1, p.back.1)
                )
            })
            .collect();
        assert!(short.is_empty(), "under the contrast minimum: {short:?}");
    }

    #[test]
    fn contrast_table_matches_the_checked_in_document() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../qa/CONTRAST.md");
        let table = contrast::table();
        if std::env::var_os("UPDATE_CONTRAST_TABLE").is_some() {
            std::fs::write(path, &table).unwrap();
        }
        let checked_in = std::fs::read_to_string(path).unwrap_or_default();
        assert!(
            checked_in == table,
            "qa/CONTRAST.md is stale; regenerate it with UPDATE_CONTRAST_TABLE=1 cargo test -p drawing-studio contrast"
        );
    }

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
                        && b.get(at + u.len())
                            .is_none_or(|c| !c.is_ascii_alphanumeric())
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
        assert!(
            found.is_empty(),
            "move these values into theme.rs: {found:?}"
        );
    }
}
