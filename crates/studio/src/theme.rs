//! Design tokens: the one place that holds the studio's colours, type, spacing and print styles.
//!
//! Every view reads its values from here. Names describe the role a value plays, not the
//! colour it happens to be, so the identity can change without touching the views.
//!
//! The values are the daylight identity of ADR-visual-system (accepted for the daylight look,
//! with the amendments in the note): paper sheets with a graphite hairline edge on a mid-tone
//! bench, a graphite scale for text and lines, construction blue for what the studio shows and
//! sanguine for what the learner did, Newsreader 72pt for titles, Atkinson Hyperlegible for
//! everything else and IBM Plex Mono for keycaps, timers and dates.
//!
//! Each colour token is a [`Colour`] with one value per [`Look`]: the accepted daylight look,
//! which is the default, and two looks that are proposals for the project owner (I-themes),
//! dim and high contrast. A view never reads a value: it passes the role to [`rgb`], which
//! resolves it in the look the learner chose under Display. Daylight values are the accepted
//! identity, unchanged. Dim and high contrast are not decided; until they are, they are an
//! option in Display and never the default.
//!
//! - **Dim** is a dark studio for drawing at night. The bench and the sheets both go dark, so
//!   one control style serves both grounds, and the text and accents are light: sky blue for
//!   the studio and a light sanguine for the learner. What is drawn on a lit plate keeps a
//!   lit plate and daylight-dark marks: lesson art (its paper is baked into the picture), the
//!   demonstration plate with its pencil glyph, and the backdrop and lines of the comparison
//!   guides. The main action and a selected control turn to cream with graphite text. The
//!   focus ring is the light blue, edged in black instead of white.
//! - **High contrast** is black ink on white sheets laid on a light grey bench, with black
//!   edges and controls, a deep blue and a deep sanguine, and the daylight blue for the focus
//!   ring and the tile grid. Text reaches 7:1 in this look.
//!
//! Rules the tokens keep:
//!
//! - Accent-coloured and secondary text sits only on paper: both accents and `#5F5E5A` fall
//!   to about 3.2:1 and 3.8:1 on the bench, so text on the bench is graphite.
//! - Lines on the bench (sheet edges, dividers, control borders) are `#5F5E5A`; the lighter
//!   rule `#8A8883` is for rules on paper only.
//! - The one primary action and a selected control are graphite with cream text. Sanguine is
//!   never a pressed state.
//! - Blue is the studio and sanguine is the learner, also where the two meet: when the studio
//!   points at a learner's mistake (an unmatched tile seam, a crossing the learner missed) or
//!   draws a reference line (the vertical through the corner in the comparison guides), it
//!   draws in blue, and a mistake is told apart by weight or shape as well as colour. The
//!   learner's own marks (their points, their route and its ends, their ticks) are sanguine.
//!   Keyboard cursors are focus indicators, so they are blue.
//! - Text fields keep a white fill ([`FIELD_FILL`]): a slip a shade lighter than the sheet it
//!   lies on, with a graphite edge carrying the 3:1 boundary.
//! - Lesson art is shown as painted, on a paper plate: its baked paper colour and the earlier
//!   sage green stay until the art is repainted.
//! - State is never colour alone: start and end marks differ by shape or letter, the selected
//!   control by fill and the pressed toggle by its accessible state as well.
//!
//! `qa/CONTRAST.md` is generated from these tokens by the tests below, one table per look,
//! which fail when a text pair falls under 4.5:1 (7:1 in high contrast) or a boundary,
//! selection, focus or mark pair under 3:1 in any look.
//!
//! Spacing and radii are role tokens too (see "Spacing" and "Corners" below): a view writes
//! `.gap(theme::GAP_ROW)`, never GPUI's named steps such as `gap_2` or `rounded_md`. Type sizes
//! other than the roles below use GPUI's named scale (`text_xs`, `text_sm`, `text_lg`,
//! `text_xl`, `text_2xl`, `text_3xl`).
//!
//! The print, drill, atlas and reading stylesheets are built from the print tokens at the end
//! of this module, so a change of identity reaches printed pages as well as the screen. The
//! printed pages keep their earlier look: the decision covers the screen.

use gpui::{App, Global, Hsla, Pixels, Rems, Rgba, Styled, WindowAppearance, px};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

// Looks

/// A palette for the whole studio. Daylight is the accepted identity and the default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Look {
    #[default]
    Daylight,
    Dim,
    HighContrast,
}

impl Look {
    pub const ALL: [Look; 3] = [Look::Daylight, Look::Dim, Look::HighContrast];
    /// The look's name in the contrast table.
    #[cfg(test)]
    pub fn name(self) -> &'static str {
        match self {
            Look::Daylight => "Daylight",
            Look::Dim => "Dim",
            Look::HighContrast => "High contrast",
        }
    }
}

/// The look the learner chose under Display, kept with their other display preferences.
/// `System` follows the operating system's appearance: daylight when it is light, dim when it
/// is dark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LookChoice {
    #[default]
    Daylight,
    Dim,
    HighContrast,
    System,
}

impl LookChoice {
    pub const ALL: [LookChoice; 4] = [
        LookChoice::Daylight,
        LookChoice::Dim,
        LookChoice::HighContrast,
        LookChoice::System,
    ];
    fn look(self, system_dark: bool) -> Look {
        match self {
            LookChoice::Daylight => Look::Daylight,
            LookChoice::Dim => Look::Dim,
            LookChoice::HighContrast => Look::HighContrast,
            LookChoice::System if system_dark => Look::Dim,
            LookChoice::System => Look::Daylight,
        }
    }
    fn index(self) -> u8 {
        match self {
            LookChoice::Daylight => 0,
            LookChoice::Dim => 1,
            LookChoice::HighContrast => 2,
            LookChoice::System => 3,
        }
    }
}

/// A colour role: its value in each look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colour {
    daylight: u32,
    dim: u32,
    high_contrast: u32,
}

/// A role from its `0xRRGGBB` value in daylight, dim and high contrast.
const fn colour(daylight: u32, dim: u32, high_contrast: u32) -> Colour {
    Colour {
        daylight,
        dim,
        high_contrast,
    }
}

impl Colour {
    /// The role's `0xRRGGBB` value in `look`.
    pub const fn in_look(self, look: Look) -> u32 {
        match look {
            Look::Daylight => self.daylight,
            Look::Dim => self.dim,
            Look::HighContrast => self.high_contrast,
        }
    }
    /// The role's `0xRRGGBB` value in the look on screen.
    pub fn hex(self) -> u32 {
        self.in_look(look())
    }
}

/// A role's colour in the look on screen. Views import this in place of GPUI's `rgb`, so
/// `rgb(theme::BENCH)` follows the learner's choice.
pub fn rgb(role: Colour) -> Rgba {
    gpui::rgb(role.hex())
}

static LOOK: AtomicU8 = AtomicU8::new(0);
static CHOICE: AtomicU8 = AtomicU8::new(0);
static SYSTEM_DARK: AtomicBool = AtomicBool::new(false);

/// The look on screen.
pub fn look() -> Look {
    match LOOK.load(Ordering::Relaxed) {
        1 => Look::Dim,
        2 => Look::HighContrast,
        _ => Look::Daylight,
    }
}

/// Puts the learner's choice on screen: every window repaints in the new look, and the
/// component library's text fields and menus follow it.
pub fn choose_look(choice: LookChoice, cx: &mut App) {
    CHOICE.store(choice.index(), Ordering::Relaxed);
    show(choice.look(SYSTEM_DARK.load(Ordering::Relaxed)), cx);
}

/// The operating system's appearance, read at start and whenever it changes. It matters only
/// when the learner chose [`LookChoice::System`].
pub fn follow_system(appearance: WindowAppearance, cx: &mut App) {
    let dark = matches!(
        appearance,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    );
    SYSTEM_DARK.store(dark, Ordering::Relaxed);
    if CHOICE.load(Ordering::Relaxed) == LookChoice::System.index() {
        show(LookChoice::System.look(dark), cx);
    }
}

fn show(look: Look, cx: &mut App) {
    let index = Look::ALL.iter().position(|l| *l == look).unwrap_or(0) as u8;
    let changed = LOOK.swap(index, Ordering::Relaxed) != index;
    style_components(cx);
    if changed {
        cx.refresh_windows();
    }
}

/// The component library's colours as the library set them, captured before the studio first
/// changes them, so daylight keeps them exactly.
#[derive(Clone, Copy)]
struct LibraryColours {
    muted_foreground: Hsla,
    caret: Hsla,
    selection: Hsla,
    popover: Hsla,
    popover_foreground: Hsla,
    accent: Hsla,
    accent_foreground: Hsla,
    border: Hsla,
}
impl Global for LibraryColours {}

/// Placeholder text, caret, text selection, menu, menu text, hovered menu item, its text and
/// menu edge in the dim and high-contrast looks. Daylight keeps the library's own values.
fn component_extras(look: Look) -> Option<[u32; 8]> {
    match look {
        Look::Daylight => None,
        Look::Dim => Some([
            0x8a857b,
            TEXT.dim,
            0x2f5b80,
            SHEET.dim,
            TEXT.dim,
            HOVER_CONTROL.dim,
            ON_CONTROL.dim,
            BORDER.dim,
        ]),
        Look::HighContrast => Some([
            0x595959,
            TEXT.high_contrast,
            0xb3d4f0,
            SHEET.high_contrast,
            TEXT.high_contrast,
            HOVER_CONTROL.high_contrast,
            ON_CONTROL.high_contrast,
            BORDER.high_contrast,
        ]),
    }
}

/// Sets the component library's colours from the tokens in the look on screen: the edge, focus
/// edge, fill and text of a text field, and in dim and high contrast the colours listed in
/// [`component_extras`].
pub fn style_components(cx: &mut App) {
    use gpui_component::Theme;
    if !cx.has_global::<LibraryColours>() {
        let t = Theme::global(cx);
        let library = LibraryColours {
            muted_foreground: t.muted_foreground,
            caret: t.caret,
            selection: t.selection,
            popover: t.popover,
            popover_foreground: t.popover_foreground,
            accent: t.accent,
            accent_foreground: t.accent_foreground,
            border: t.border,
        };
        cx.set_global(library);
    }
    let library = *cx.global::<LibraryColours>();
    let extras = component_extras(look());
    let colors = Theme::global_mut(cx);
    // Text field edges and their focused edge, at 3:1 or more on the studio ground.
    colors.input = rgb(INPUT_EDGE).into();
    colors.ring = rgb(FOCUS_RING).into();
    // A field's fill and its typed text.
    colors.background = rgb(FIELD_FILL).into();
    colors.foreground = rgb(TEXT).into();
    let hsla = |hex: u32| -> Hsla { gpui::rgb(hex).into() };
    let [
        placeholder,
        caret,
        selection,
        menu,
        menu_text,
        hover,
        hover_text,
        edge,
    ] = match extras {
        Some(values) => values.map(hsla),
        None => [
            library.muted_foreground,
            library.caret,
            library.selection,
            library.popover,
            library.popover_foreground,
            library.accent,
            library.accent_foreground,
            library.border,
        ],
    };
    colors.muted_foreground = placeholder;
    colors.caret = caret;
    colors.selection = selection;
    colors.popover = menu;
    colors.popover_foreground = menu_text;
    colors.accent = hover;
    colors.accent_foreground = hover_text;
    colors.border = edge;
}

// Grounds

/// The main window's ground: the bench the sheets lie on.
pub const BENCH: Colour = colour(0xc9c6be, 0x121110, 0xd9d9d9);
/// A paper sheet on the bench: the lesson's instruction column, art plate and self-check card,
/// the lesson close, the catalogue's lesson detail and the desk.
pub const EVIDENCE_TONES: [Colour; 5] = [
    colour(0xe3dfd7, 0x9b9892, 0xdddddd),
    colour(0xbcb8b1, 0x84817b, 0xaaaaaa),
    colour(0x96938c, 0x686560, 0x777777),
    colour(0x66635f, 0x514f4b, 0x444444),
    colour(0x343230, 0x363432, 0x111111),
];
pub const EVIDENCE_STOP_WIDTH: Rems = Rems(7.5);
pub const EVIDENCE_SWATCH_HEIGHT: Rems = Rems(1.);
pub const SHEET: Colour = colour(0xfbf8f1, 0x23211d, 0xffffff);
/// The graphite hairline round every sheet: paper on the bench is only 1.61:1.
pub const SHEET_EDGE: Colour = colour(0x5f5e5a, 0x8a857b, 0x000000);
/// Ground of every secondary window: each is one sheet of paper.
pub const SURFACE: Colour = SHEET;
/// Ground of the sketchbook archive window.
pub const SURFACE_ARCHIVE: Colour = SHEET;
/// A paper card laid on a sheet (paper screen cards).
pub const SURFACE_CARD: Colour = colour(0xfffdf8, 0x2c2925, 0xffffff);
/// The plate behind lesson art, the self-check card and the close's page prompt.
pub const SURFACE_STAGE: Colour = SHEET;
/// Lamp mode: the dimmed bench around the lit reference (the plan's lamp bench).
pub const LAMP_BENCH: Colour = colour(0x171614, 0x171614, 0x000000);
/// Lamp mode: labels on the bench, 12.22:1.
pub const LAMP_TEXT: Colour = colour(0xd8d4ca, 0xd8d4ca, 0xffffff);
/// Lamp mode: control edges on the bench, 4.35:1.
pub const LAMP_RULE: Colour = colour(0x807c74, 0x807c74, 0xb3b3b3);
/// Lamp mode: a hovered control on the bench; lamp text on it is 9.93:1.
pub const LAMP_HOVER: Colour = colour(0x2a2825, 0x2a2825, 0x333333);
/// Backdrop behind the image in the comparison guides.
pub const SURFACE_GUIDE_IMAGE: Colour = colour(0xefebe2, 0xefebe2, 0xffffff);
/// Ground of the terrain plan drawing.
pub const SURFACE_TERRAIN_PLAN: Colour = SHEET;

// Text

/// Body text, on paper and on the bench alike.
pub const TEXT: Colour = colour(0x1e1e1d, 0xebe5d7, 0x000000);
/// Text straight on the bench: the header, the footer, captions under the art plate and the
/// catalogue's lesson list. Graphite, never an accent.
pub const TEXT_ON_BENCH: Colour = TEXT;
/// Body text in the sketchbook archive window.
pub const TEXT_ARCHIVE: Colour = TEXT;
/// Body text in the drawing review and revision review windows.
pub const TEXT_REVIEW: Colour = TEXT;
/// Body text in the paper screens and terrain windows; also terrain contour lines.
pub const TEXT_TOOL: Colour = colour(0x3b3a38, 0xd9d3c5, 0x000000);
/// Body text in the comparison guides window.
pub const TEXT_GUIDES: Colour = TEXT;
/// Body text in the practice suggestions window.
pub const TEXT_SUGGESTIONS: Colour = TEXT;
/// Body text in the tile tool and the pivot cross.
pub const TEXT_TILE: Colour = colour(0x3b3a38, 0xd9d3c5, 0x000000);

// Accents (on paper only)

/// Construction blue: the studio showing something. The step line, the self-check bar and
/// label, the catalogue's skills and prerequisites, next-step labels, guides and overlays.
pub const ACCENT: Colour = colour(0x1f6fa8, 0x8cc0e6, 0x0a4f8f);
/// Sanguine: what the learner did. Their drawings' labels and dates, their route, points and
/// ticks in the tools, their earlier observations.
pub const LEARNER: Colour = colour(0xb5432a, 0xf0947a, 0x8f2a12);
/// Action links inside the drawing review window.
pub const ACCENT_REVIEW_LINK: Colour = ACCENT;
/// Card labels on the paper screens.
pub const ACCENT_CARD_LABEL: Colour = ACCENT;

// Controls

/// The one primary action's fill and edge: graphite (cream in dim, black in high contrast).
pub const PRIMARY: Colour = colour(0x3b3a38, 0xd9d2c3, 0x000000);
/// The primary action under the pointer.
pub const PRIMARY_HOVER: Colour = colour(0x1e1e1d, 0xf3eee3, 0x333333);
/// Text and keycap edges on the primary action: cream (graphite in dim).
pub const ON_PRIMARY: Colour = colour(0xfbf8f1, 0x1b1a18, 0xffffff);
/// A secondary control's fill, on the bench and on paper.
pub const CONTROL_FILL: Colour = SHEET;
/// A secondary control's label.
pub const ON_CONTROL: Colour = TEXT;
/// A text field's fill: white, a shade lighter than the sheet it lies on; in dim a shade darker,
/// a slot in the dark sheet.
pub const FIELD_FILL: Colour = colour(0xffffff, 0x161513, 0xffffff);
/// Retry-only fields stay readable and selectable while inputs are frozen.
pub const FROZEN_FIELD_FILL: Colour = HOVER_CONTROL;
pub const FROZEN_FIELD_TEXT: Colour = TEXT;

// Boundaries

/// Control borders, dividers and sheet edges: `#5F5E5A`, 3.80:1 on the bench and 6.12:1 on
/// paper.
pub const BORDER: Colour = SHEET_EDGE;
/// Control borders in the sketchbook archive window.
pub const BORDER_ARCHIVE: Colour = BORDER;
/// Control borders and section rules in the review windows.
pub const BORDER_REVIEW: Colour = BORDER;
/// Control borders in the drawing review window.
pub const BORDER_REVIEW_CONTROL: Colour = BORDER;
/// Control borders on the paper screens.
pub const BORDER_SCREENS_CONTROL: Colour = BORDER;
/// Edge of a paper screen card.
pub const BORDER_CARD: Colour = BORDER;
/// Control borders in the comparison guides.
pub const BORDER_GUIDES_CONTROL: Colour = BORDER;
/// Control borders in the terrain tool.
pub const BORDER_TERRAIN_CONTROL: Colour = BORDER;
/// Control borders in the tile tool.
pub const BORDER_TILE_CONTROL: Colour = BORDER;
/// Control borders in the practice suggestions window.
pub const BORDER_SUGGESTIONS_CONTROL: Colour = BORDER;
/// Section rule in the practice suggestions window.
pub const RULE_SUGGESTIONS: Colour = BORDER;
/// A light rule on paper only, 3.34:1 there and 2.07:1 on the bench: grid cell edges.
pub const RULE_ON_PAPER: Colour = colour(0x8a8883, 0x6f6b63, 0x595959);
/// Edge of a text field (the component library's own edge is 1.15:1 on the ground).
pub const INPUT_EDGE: Colour = BORDER;
/// Side bar beside a quoted reader note: someone else's words, in graphite.
pub const QUOTE_BAR_NOTES: Colour = SHEET_EDGE;
/// Side bar beside the learner's own earlier observation, in sanguine.
pub const QUOTE_BAR_STUDY: Colour = LEARNER;

// States

/// Selected row, chip or catalogue entry: a graphite fill with cream text.
pub const SELECTED: Colour = PRIMARY;
/// Text on a selected row or chip.
pub const ON_SELECTED: Colour = ON_PRIMARY;
/// Catalogue row under the pointer, on the bench.
pub const HOVER_ROW: Colour = colour(0xd6d3cb, 0x2a2824, 0xf0f0f0);
/// Secondary lesson control under the pointer.
pub const HOVER_CONTROL: Colour = colour(0xefebe2, 0x35322d, 0xe6e6e6);
/// Desk control under the pointer.
pub const HOVER_DESK_CONTROL: Colour = HOVER_CONTROL;
/// Paper screen control under the pointer.
pub const HOVER_SCREENS_CONTROL: Colour = HOVER_CONTROL;
/// Keyboard focus ring; also the tile grid cursor: construction blue (sky blue in dim; the
/// daylight blue in high contrast, where it must read on white, the bench and black controls).
pub const FOCUS_RING: Colour = colour(0x1f6fa8, 0x8cc0e6, 0x1f6fa8);
/// The light edge on both sides of the focus ring and under every keyboard cursor, so the
/// ring reads against any ground, fill or image, the lamp bench included. In dim the ring is
/// light, so its edge is black.
pub const FOCUS_HALO: Colour = colour(0xffffff, 0x000000, 0xffffff);
/// Stroke width of the keyboard cursors in the tile, terrain and guides tools, in pixels.
pub const CURSOR_STROKE: f32 = 3.;
/// Width of the halo each side of a cursor stroke, in pixels.
pub const CURSOR_HALO_WIDTH: f32 = 1.5;
/// Fill behind the photo drop area while a file is held over it.
pub const FOCUS_FILL: Colour = colour(0xd6e7f3, 0x1d3447, 0xd6e7f3);
/// Space between a text field's edge and its text, in pixels: gpui-component 0.5's inset,
/// which 0.12 narrowed to 10.
pub const INPUT_INSET: f32 = 12.;

// Comparison guides

/// The measured angle the studio draws between the learner's points. The image backdrop stays
/// lit in every look, so the line keeps a dark blue.
pub const GUIDE_CONSTRUCTION: Colour = colour(0x1f6fa8, 0x1f6fa8, 0x0a4f8f);
/// The vertical reference through the corner: the studio's line, so blue, and thinner than the
/// measured angle.
pub const GUIDE_REFERENCE: Colour = colour(0x1f6fa8, 0x1f6fa8, 0x0a4f8f);
/// The rings and letters A, B and C on the points the learner placed.
pub const GUIDE_MARK: Colour = LEARNER;
/// The marking cursor: a focus indicator.
pub const GUIDE_CURSOR: Colour = FOCUS_RING;
/// Halo under each vertex ring so it reads on any image: black in dim, under the light sanguine.
pub const GUIDE_HALO: Colour = colour(0xffffff, 0x000000, 0xffffff);
/// The prediction the learner chose (a selected chip).
pub const GUIDE_PREDICTION_CHOSEN: Colour = SELECTED;

// Page corners on the record form

/// The page edges the studio found in a photo: the studio's outline, so blue.
pub const PAGE_EDGE_FOUND: Colour = ACCENT;
/// The outline and rings on the corners the learner marked.
pub const PAGE_EDGE_MARKED: Colour = LEARNER;
/// The selected corner: a focus indicator.
pub const PAGE_CORNER_CURSOR: Colour = FOCUS_RING;
/// Halo under the outline and rings so they read on any photo: black in dim, under the light
/// blue and sanguine, as under the guides' rings.
pub const PAGE_EDGE_HALO: Colour = GUIDE_HALO;
/// Behind a photo that does not fill its panel: lit in every look, like the guides' backdrop.
pub const SURFACE_PAGE_PHOTO: Colour = SURFACE_GUIDE_IMAGE;
/// Width and height of the panel showing the photo while its corners are chosen, in pixels.
pub const PAGE_PHOTO_PANEL: (f64, f64) = (360., 270.);
/// Radius of the ring on each page corner, in pixels.
pub const PAGE_CORNER_RING: f32 = 6.;

// Terrain tool

/// The learner's transect, its start ring and end square, their ticks and the profile plotted
/// from them. Start and end differ by shape.
pub const TERRAIN_ROUTE: Colour = LEARNER;
/// The crossings the check found that the learner did not tick, drawn as diagonal crosses.
pub const TERRAIN_CHECK: Colour = ACCENT;
/// The keyboard cursor on the plan.
pub const TERRAIN_CURSOR: Colour = FOCUS_RING;
/// Height lines behind the profile plot.
pub const TERRAIN_PROFILE_GRID: Colour = colour(0xd9d6ce, 0x3a3732, 0xbfbfbf);

// Tile tool

/// Fill of tiles on even positions in the preview.
pub const TILE_FILL_EVEN: Colour = colour(0xd9d6ce, 0x3a3732, 0xd9d9d9);
/// Fill of tiles on odd positions in the preview.
pub const TILE_FILL_ODD: Colour = colour(0xefebe2, 0x2c2925, 0xffffff);
/// An edge segment of the centre tile with no matching neighbour: the studio pointing at it,
/// in blue, at more than twice the outline's weight.
pub const TILE_SEAM_ERROR: Colour = ACCENT;
/// Construction outline around each repeated tile.
pub const TILE_OUTLINE: Colour = colour(0x244e68, 0xb2d5eb, 0x08375e);
/// Edge of an outline grid cell.
pub const GRID_CELL_BORDER: Colour = RULE_ON_PAPER;
/// Empty outline grid cell.
pub const GRID_CELL: Colour = SHEET;
/// Cell on the repeat square: the studio showing where the tile repeats.
pub const GRID_REPEAT: Colour = colour(0x5b8db5, 0x4778a0, 0x5b8db5);
/// A boundary point the learner chose: 3:1 on the repeat square as well as on an empty cell.
pub const GRID_POINT: Colour = colour(0x5a2416, 0xf8c9b9, 0x5a1608);
/// The first boundary point. It also carries a letter, so it never differs by hue alone.
pub const GRID_FIRST_POINT: Colour = colour(0x3b1810, 0xfbe3da, 0x2b0a03);
/// The letter on the first and the latest boundary point.
pub const GRID_MARK_TEXT: Colour = colour(0xffffff, 0x1b1a18, 0xffffff);
/// Size of that letter, in pixels: the grid cells have a fixed size of 18 px.
pub const GRID_MARK_SIZE: f32 = 11.;
/// Outline grid cell under the pointer.
pub const GRID_HOVER: Colour = colour(0xc9d9e6, 0x2b4256, 0xc9d9e6);

// Studio clock

/// The arc of time left on a timed step: sanguine, the learner's time.
pub const CLOCK_ARC: Colour = LEARNER;
/// The faint full ring under the arc, which stays when the suggested time is reached.
pub const CLOCK_TRACK: Colour = RULE_ON_PAPER;
/// Width of the clock's arc and ring, in pixels: a hairline.
pub const CLOCK_STROKE: f32 = 1.5;
/// The clock's diameter.
pub const CLOCK_DIAMETER: Rems = Rems(2.);

// Technique demonstrations

/// The graphite a demonstration draws with: a warm dark grey, never black, laid down in
/// translucent layers so tone builds as it does on paper (the graphite prototype's value).
pub const DEMO_GRAPHITE: Colour = colour(0x2e2d2b, 0x2e2d2b, 0x2e2d2b);
/// The demonstration plate's paper, and the colour of the grain that lifts graphite out of the
/// paper's tooth. A lit sheet in every look.
pub const DEMO_PAPER: Colour = colour(0xfbf8f1, 0xfbf8f1, 0xfbf8f1);
/// The pencil glyph and gaze dot over a demonstration, and its pressure bar: the studio showing
/// how a mark is made, so construction blue: the daylight blue on the lit plate in dim, which
/// still reaches 3:1 on the dim bench under it.
pub const DEMO_GUIDE: Colour = colour(0x1f6fa8, 0x1f6fa8, 0x0a4f8f);
/// The light wash inside the pencil glyph and the edge round the gaze ring. They lie on the lit
/// plate, so they stay white in every look: the focus halo turns black in dim, which filled the
/// glyph dark on the plate.
pub const DEMO_HALO: Colour = colour(0xffffff, 0xffffff, 0xffffff);
/// The pressure bar's empty track and the scrubber's track, lines on the bench.
pub const DEMO_TRACK: Colour = BORDER;
/// The scrubber's played part and its thumb: graphite, like a selected control.
pub const DEMO_PLAYED: Colour = PRIMARY;
/// Tallest a demonstration plate may be, as a share of the window's height, so its controls
/// stay in view under it.
pub const DEMO_PLATE_HEIGHT_SHARE: f32 = 0.45;

// Type

/// Display face for window, lesson and plate titles: the decision's "Newsreader Display",
/// which the publisher ships as the static family `Newsreader 72pt`.
pub const DISPLAY_FAMILY: &str = "Newsreader 72pt";
/// Face for instructions, body text and controls: set as the component theme's font.
pub const BODY_FAMILY: &str = "Atkinson Hyperlegible";
/// Face for keycaps, timers and dates only. Not for the step line, which it wrapped.
pub const MONO_FAMILY: &str = "IBM Plex Mono";
/// Every typeface the studio bundles, registered at start. Each family's SIL Open Font
/// License sits beside it in `assets/fonts/`, with its source in `assets/fonts/SOURCES.md`;
/// the package assembler installs every licence there.
pub const BUNDLED_FONTS: &[&[u8]] = &[
    include_bytes!("../assets/fonts/Newsreader72pt-Regular.ttf"),
    include_bytes!("../assets/fonts/Newsreader72pt-Medium.ttf"),
    include_bytes!("../assets/fonts/AtkinsonHyperlegible-Regular.ttf"),
    include_bytes!("../assets/fonts/AtkinsonHyperlegible-Bold.ttf"),
    include_bytes!("../assets/fonts/AtkinsonHyperlegible-Italic.ttf"),
    include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf"),
    include_bytes!("../assets/fonts/IBMPlexMono-Medium.ttf"),
];

/// A paper sheet on the bench: paper fill, a graphite hairline edge and graphite text.
pub fn sheet<E: Styled>(el: E) -> E {
    el.bg(rgb(SHEET))
        .border_1()
        .border_color(rgb(SHEET_EDGE))
        .rounded(RADIUS_SHEET)
        .text_color(rgb(TEXT))
}

/// Metadata in the mono face: keycaps, timers and dates.
pub fn mono<E: Styled>(el: E) -> E {
    el.font_family(MONO_FAMILY)
}
/// Lesson title on the lesson screen. It is shown at this size only on the lesson's opening
/// step, and stays smaller than the step headline so the instruction is the largest text.
pub const LESSON_TITLE_SIZE: Rems = Rems(1.5);
/// Step headline on the lesson screen: the instruction, and the largest text on every step.
pub const STEP_HEADLINE_SIZE: Rems = Rems(1.875);
/// At least 48 logical pixels at the smallest supported type size.
pub const ACROSS_DESK_SIZE: Rems = Rems(3.0);
/// Line height of the step headline, as a multiple of its size.
pub const STEP_HEADLINE_LEADING: f32 = 1.2;
/// Lesson title in the catalogue detail.
pub const CATALOG_TITLE_SIZE: Rems = Rems(2.);
/// Base text sizes, in pixels, offered by the display controls.
pub const TEXT_SIZE_STEPS: [f32; 5] = [16., 20., 24., 28., 32.];
/// The base text size, in pixels, shown as 100%.
pub const TEXT_SIZE_REFERENCE: f32 = 16.;

// Spacing
//
// Every gap, padding and margin in the views is one of these roles. They are in rems, so they
// grow with the studio's text size; at 100% text a rem is 16 px and the values sit on a 4 px
// grid. A role names the job, so two roles may share a value today and part later.

/// Between the lines of one item: a title and its meta line, the entries of the tray, a
/// drawing and its caption.
pub const GAP_TIGHT: Rems = Rems(0.25);
/// Between controls in a row and items of a list or panel.
pub const GAP_ROW: Rems = Rems(0.5);
/// Between the blocks of a column: the lesson title, step line, headline and body; the panels
/// of the sketchbook and the secondary windows.
pub const GAP_BLOCK: Rems = Rems(0.75);
/// Between sections and cards: drawings side by side, the next-step cards, the catalogue's
/// lesson detail.
pub const GAP_SECTION: Rems = Rems(1.);
/// Between the instruction column and the art plate on the lesson stage.
pub const GAP_STAGE: Rems = Rems(2.);

/// Inside a button or link control, across.
pub const CONTROL_PAD_X: Rems = Rems(0.75);
/// Inside a button or link control, down.
pub const CONTROL_PAD_Y: Rems = Rems(0.5);
/// Extra width on each side of the primary action when the studio clock has reached the step's
/// suggested time, so the way on stands out.
pub const PRIMARY_EMPHASIS_PAD_X: Rems = Rems(1.5);
/// Inside a small bordered control (the Display toggle, the guides and terrain buttons, a
/// keyboard help row), across.
pub const SMALL_CONTROL_PAD_X: Rems = Rems(0.5);
/// Inside a small bordered control, down.
pub const SMALL_CONTROL_PAD_Y: Rems = Rems(0.25);
/// Inside a title of the in-window menu bar, across.
pub const MENU_TITLE_PAD_X: Rems = Rems(0.5);
/// Reserve room for a command and its Linux shortcut in the in-window menu.
pub const MENU_READING_WIDTH: Rems = Rems(19.);
/// Inside a title of the in-window menu bar, down.
pub const MENU_TITLE_PAD_Y: Rems = Rems(0.125);
/// Inside a one-line chip button (the archive and paper screens windows), across.
pub const CHIP_PAD_X: Rems = Rems(0.75);
/// Inside a one-line chip button, down.
pub const CHIP_PAD_Y: Rems = Rems(0.25);
/// Either side of a keycap's key or a point letter over a drawing.
pub const TAG_PAD_X: Rems = Rems(0.25);
/// Inside the display controls bar under the header, across.
pub const TOOLBAR_PAD_X: Rems = Rems(0.75);
/// Inside the display controls bar, down.
pub const TOOLBAR_PAD_Y: Rems = Rems(0.5);

/// The main window's side gutters: the header, the stage, the self-check card, the lesson
/// close and the footer all start this far in.
pub const GUTTER: Rems = Rems(2.);
/// The side gutters of the stacked lesson in a narrow window.
pub const GUTTER_COMPACT: Rems = Rems(0.75);
/// Above and below the header and footer bands of the main window; also the space between the
/// self-check card and the footer.
pub const BAND_PAD_Y: Rems = Rems(0.75);
/// Above and below the lesson stage and the lesson close.
pub const STAGE_PAD_Y: Rems = Rems(1.25);
/// Side padding of the catalogue's and the desk's header bands and of the catalogue's key hint.
pub const DESK_BAND_PAD_X: Rems = Rems(1.25);
/// Above and below the catalogue's and the desk's header bands.
pub const DESK_BAND_PAD_Y: Rems = Rems(0.75);
/// Above and below the catalogue's key hint band.
pub const HINT_BAND_PAD_Y: Rems = Rems(0.5);
/// Inside a row of the catalogue's lesson list, across.
pub const CATALOG_ROW_PAD_X: Rems = Rems(1.);
/// Inside a row of the catalogue's lesson list, down.
pub const CATALOG_ROW_PAD_Y: Rems = Rems(0.75);
/// Side padding of the desk's column (sketchbook, record form, portfolio, skill evidence).
pub const DESK_PAD_X: Rems = Rems(1.5);
/// Above and below the desk's column.
pub const DESK_PAD_Y: Rems = Rems(1.);
/// Inside the edge of a secondary window and of the catalogue's lesson detail.
pub const WINDOW_PAD: Rems = Rems(1.25);
/// Inside the edge of the sketchbook archive window.
pub const WINDOW_PAD_WIDE: Rems = Rems(1.5);
/// Inside the edge of a window that gives its room to a drawing (comparison guides, terrain).
pub const CANVAS_WINDOW_PAD: Rems = Rems(1.);
/// Round the lit reference in lamp mode.
pub const LAMP_PAD: Rems = Rems(1.);
/// Inside a card: a next-step card, the drawings on the lesson close, the photo drop area, the
/// paper screen deck, an art plate's fallback caption.
pub const CARD_PAD: Rems = Rems(1.);
/// Inside an inset panel: the self-check card and the sketchbook's comparison side.
pub const INSET_PAD: Rems = Rems(0.75);
/// Inside the More tray.
pub const TRAY_PAD: Rems = Rems(0.5);
/// Inside a sheet on the bench: the instruction column beside the art plate.
pub const SHEET_PAD: Rems = Rems(1.25);
/// Between a quote bar or accent rule and the text beside it.
pub const INDENT: Rems = Rems(0.75);
/// Between a reader note's bar and its text on the paper screens.
pub const INDENT_NARROW: Rems = Rems(0.5);
/// Between a skill evidence study's accent rule and its text.
pub const INDENT_WIDE: Rems = Rems(1.);
/// Fixed row geometry lets the Flat file mount only the currently visible sheets.
pub const FLAT_ROW_HEIGHT: Rems = Rems(13.4);
pub const FLAT_COMPACT_ROW_HEIGHT: Rems = Rems(7.5);
/// Width of a draggable edition sheet and its drawing picker.
pub const EDITION_TILE_WIDTH: Rems = Rems(14.);
pub const FLAT_PREVIEW_HEIGHT: Rems = Rems(6.8);
/// Picture rail on a lesson pin-up, scaled with the learner’s type size.
pub const PINNED_PHOTO_HEIGHT: Rems = Rems(7.5);
pub const PAPER_PAGE_WIDTH: Rems = Rems(4.5);
pub const PAPER_PAGE_HEIGHT: Rems = Rems(6.);
/// Above and below an entry between rules: a portfolio entry, a check in the drawing review.
pub const ENTRY_PAD_Y: Rems = Rems(0.75);
/// Above and below a row of the edition list.
pub const LINE_ROW_PAD_Y: Rems = Rems(0.25);
/// Between a section rule and what follows it, or above a section heading.
pub const SECTION_SPACE: Rems = Rems(0.75);
/// The same, for a smaller step: a kept note, the next-step heading, the paper screen deck.
pub const SECTION_SPACE_SMALL: Rems = Rems(0.5);
/// Under the skill evidence header, above its rule.
pub const SECTION_SPACE_LARGE: Rems = Rems(1.);

// Corners

/// Corner of a control: buttons, links, chips and choices.
pub const RADIUS_CONTROL: Rems = Rems(0.375);
/// Corner of a card or panel: next-step cards, the tray, the self-check card, the photo drop.
pub const RADIUS_CARD: Rems = Rems(0.375);
/// Corner of a paper sheet on the bench: nearly square, as paper is.
pub const RADIUS_SHEET: Rems = Rems(0.25);
/// Side of an icon beside a label. Icons are sized in rems, so they grow with the type size.
pub const ICON_SIZE: Rems = Rems(1.25);

/// Corner of a keycap.
pub const RADIUS_KEYCAP: Rems = Rems(0.25);
/// Corner of a control on the paper screens.
pub const RADIUS_SCREENS_CONTROL: Rems = Rems(0.25);
/// How far the focus ring stands outside its control.
pub const FOCUS_RING_OUTSET: Pixels = px(4.);
/// Outer corner of the focus ring. Its inner edges follow it inward by their border widths.
pub const FOCUS_RING_RADIUS: f32 = 10.;

// The studio shell

/// Width of the room rail at the window's left edge. It is in rems, so a room's icon and its
/// label ("Flat file" is the longest) fit at every text size.
pub const RAIL_WIDTH: Rems = Rems(5.5);
/// Between the rail's edges and its rooms, and between one room and the next.
pub const RAIL_PAD: Rems = Rems(0.25);
/// Above and below a room's icon and label.
pub const RAIL_ITEM_PAD_Y: Rems = Rems(0.5);
/// Width of the bar beside the selected room, which marks it by shape as well as by fill.
pub const RAIL_MARKER: Rems = Rems(0.25);
/// Either side of the breadcrumb at the top of the room.
pub const BREADCRUMB_PAD_X: Rems = Rems(1.25);
/// Above and below the breadcrumb.
pub const BREADCRUMB_PAD_Y: Rems = Rems(0.25);
/// Widest reading column of the Desk and the Bench, in multiples of the base text size.
pub const ROOM_MEASURE_REMS: f32 = 40.;
/// Working width for the three illustrated tools when the Bench has room for a row.
pub const BENCH_MEASURE_REMS: f32 = 66.;
pub const BENCH_PLATE_HEIGHT: Rems = Rems(9.);
/// Bounding box for a recent drawing on the Desk. The photo keeps its aspect ratio.
pub const DESK_PHOTO_WIDTH: Rems = Rems(9.);
pub const DESK_PHOTO_HEIGHT: Rems = Rems(6.);
/// Tallest the catalogue's lesson list may be when it stacks over the lesson's detail in a
/// narrow room, as a share of the window height. The catalogue then scrolls as one page.
pub const CATALOG_STACKED_LIST_SHARE: f32 = 0.4;

// Lesson stage

/// Share of the lesson stage's width that the art plate takes when the instructions sit
/// beside it. The plate runs the full height of the stage and the art scales to fit inside it.
pub const STAGE_PLATE_SHARE: f32 = 0.64;
/// Height reserved for a tool demonstration so captions and transport remain in view.
pub const TECHNIQUE_PLATE_HEIGHT: f32 = 0.34;
/// Vertical pointer target for each segment of the lesson navigator.
pub const STEP_STRIP_HIT: Rems = Rems(1.5);
pub const STEP_DIVIDER_INSET: Pixels = px(1.);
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
/// Reference enlargement stops retain the same aspect ratio at every size.
pub const REFERENCE_SCALES: [f32; 4] = [1.0, 1.5, 2.0, 2.5];

// Print palette and type
//
// Printed pages, the atlas booklet and the reading view are styled from these tokens. They are
// CSS values, so each is the text that lands in the stylesheet.

/// The page ground of printed sheets, and the hollow end mark on a drill sheet.
pub const PRINT_PAPER: &str = "white";
/// Body text, titles and drill marks on printed exercise, review and drill sheets.
pub const PRINT_INK: &str = "#202421";
/// Captions, metadata and drill numbers on printed sheets.
pub const PRINT_INK_QUIET: &str = "#373b38";
/// Cell borders of a printed comparison table.
pub const PRINT_RULE: &str = "#89918b";
/// The dashed edge of a blank drawing space on a printed sheet.
pub const PRINT_BLANK_EDGE: &str = "#788078";
/// Guide lines on a drill sheet.
pub const PRINT_GUIDE: &str = "#5d655f";
/// Body text in the atlas booklet.
pub const ATLAS_INK: &str = "#202820";
/// The outer edge of the atlas strip.
pub const ATLAS_EDGE: &str = "#262c27";
/// Fold lines between the atlas panels.
pub const ATLAS_FOLD: &str = "#555d55";
/// The dashed edge of an atlas drawing space.
pub const ATLAS_SPACE_EDGE: &str = "#7b807b";
/// The prompt inside an atlas drawing space.
pub const ATLAS_SPACE_TEXT: &str = "#3e443e";
/// The page ground of the reading view.
pub const READING_PAPER: &str = "#fff";
/// Body text in the reading view.
pub const READING_INK: &str = "#192c23";
/// The focus outline of a link in the reading view.
pub const READING_FOCUS: &str = "#124272";
/// Body face on printed sheets and the atlas booklet.
pub const PRINT_BODY_FACE: &str = "Arial,sans-serif";
/// Title face on printed sheets, the atlas booklet and the reading view.
pub const PRINT_DISPLAY_FACE: &str = "Georgia,serif";
/// Body face in the reading view.
pub const READING_BODY_FACE: &str = "system-ui,sans-serif";

/// Body size and leading on printed exercise and review sheets.
pub const PRINT_BODY_SIZE: &str = "11pt/1.42";
/// Sheet title on printed exercise and review sheets.
pub const PRINT_TITLE_SIZE: &str = "22pt";
/// Section heading on printed exercise and review sheets.
pub const PRINT_HEADING_SIZE: &str = "15pt";
/// Captions and metadata on printed exercise and review sheets.
pub const PRINT_META_SIZE: &str = "9pt";
/// Body size and leading on a drill sheet.
pub const DRILL_BODY_SIZE: &str = "10pt/1.35";
/// Title of a drill sheet.
pub const DRILL_TITLE_SIZE: &str = "18pt";
/// Heading of one drill.
pub const DRILL_HEADING_SIZE: &str = "12.5pt";
/// How-to line under a drill heading.
pub const DRILL_HOW_SIZE: &str = "9.5pt";
/// Metadata on a drill sheet.
pub const DRILL_META_SIZE: &str = "8.5pt";
/// Labels inside a drill drawing, in drawing units (millimetres).
pub const DRILL_LABEL_SIZE: &str = "3.4px";
/// Numbers inside a drill drawing, in drawing units (millimetres).
pub const DRILL_NUMBER_SIZE: &str = "2.8px";
/// Body size and leading in the atlas booklet.
pub const ATLAS_BODY_SIZE: &str = "10pt/1.27";
/// Panel captions in the atlas booklet, in the title face.
pub const ATLAS_CAPTION_SIZE: &str = "11pt/1.18";
/// Title of the atlas booklet.
pub const ATLAS_TITLE_SIZE: &str = "19pt";
/// Panel headings in the atlas booklet.
pub const ATLAS_HEADING_SIZE: &str = "13pt";
/// Metadata, page references and space prompts in the atlas booklet.
pub const ATLAS_META_SIZE: &str = "8.5pt";
/// The edition line and fold labels in the atlas booklet.
pub const ATLAS_SMALL_SIZE: &str = "8pt";
/// Body size and leading in the reading view.
pub const READING_BODY_SIZE: &str = "1.15rem/1.55";

// Print and export stylesheets

/// Large-print packet pages flow on either Letter or A4. Keep each photograph or
/// stroke plate together with the words that explain it, including at page breaks.
pub fn packet_sheet() -> &'static str {
    static STYLE: LazyLock<String> = LazyLock::new(|| {
        format!(
            r#"@page {{ margin: 14mm; }}
        * {{box-sizing:border-box}}
        body {{margin:8mm auto;max-width:186mm;font:16pt/1.32 {PRINT_BODY_FACE};color:{PRINT_INK};background:{PRINT_PAPER};overflow-wrap:anywhere}}
        h1,h2,h3,h4 {{font-family:{PRINT_DISPLAY_FACE};line-height:1.13;break-after:avoid;margin:3mm 0}}
        h1 {{font-size:28pt}} h2 {{font-size:22pt}} h3,h4 {{font-size:18pt}}
        p,li {{margin:2mm 0 3mm;widows:2;orphans:2}}
        header,.step {{border-bottom:1px solid {PRINT_RULE};padding-bottom:3mm}}
        .step,.independent {{padding-top:3mm}}
        .folio {{font-weight:bold;break-after:avoid}}
        figure, .stills > li {{margin:3mm 0;break-inside:avoid}}
        img,svg {{display:block;height:auto;max-width:100%;max-height:62mm;filter:grayscale(1)}}
        .plate img {{margin:1mm 0}}
        figcaption {{font-size:16pt}}
        small {{display:block;font:12pt/1.3 {PRINT_BODY_FACE}}}
        .stills {{padding:0;list-style:none}}
        .stills li {{border-top:1px solid {PRINT_RULE};padding-top:2mm}}
        .stills img,.stills svg {{max-width:100%;max-height:48mm}}
        a {{color:inherit}}
        @media print {{
            body {{margin:0;max-width:none;counter-reset:packet-step}}
            .step {{counter-increment:packet-step}}
            .step-instruction {{break-inside:avoid}}
            .plate img {{max-height:80mm}}
            figcaption::before {{content:"Step " counter(packet-step) " · ";font-weight:bold}}
            .independent {{break-before:page}}
        }}"#
        )
    });
    &STYLE
}

/// Stylesheet for printed exercises, review sheets and paper screens.
pub fn print_sheet() -> &'static str {
    static SHEET: LazyLock<String> = LazyLock::new(|| {
        format!(
            r#"
@page {{ margin: 16mm; }}
* {{ box-sizing:border-box; }} body {{ margin: 12mm auto; max-width: 185mm; color:{PRINT_INK}; background:{PRINT_PAPER}; font:{PRINT_BODY_SIZE} {PRINT_BODY_FACE}; overflow-wrap:anywhere; }}
h1,h2 {{font-family:{PRINT_DISPLAY_FACE}; font-weight:normal; page-break-after:avoid;}} h1 {{font-size:{PRINT_TITLE_SIZE};margin:0 0 4mm}} h2 {{font-size:{PRINT_HEADING_SIZE};margin:4mm 0 2mm}}
p {{margin:1.5mm 0 3mm}} figure {{margin:3mm 0;break-inside:avoid}} img {{max-width:100%;object-fit:contain}} figcaption,.meta {{font-size:{PRINT_META_SIZE};color:{PRINT_INK_QUIET}}}
table {{width:100%;table-layout:fixed;border-collapse:collapse}} td {{width:50%;vertical-align:top;padding:3mm;border:1px solid {PRINT_RULE}}} .blank {{height:42mm;border:1px dashed {PRINT_BLANK_EDGE};padding:3mm}}
@media print {{body {{margin:0;max-width:none}} .page {{page-break-before:always;break-before:page}}}}
"#
        )
    });
    &SHEET
}

/// Stylesheet for warm-up drill sheets. Drawings are sized in millimetres and the page keeps
/// the browser's paper size, so a sheet prints at actual size on Letter or A4.
pub fn drill_sheet() -> &'static str {
    static SHEET: LazyLock<String> = LazyLock::new(|| {
        format!(
            r#"
@page {{ margin: 12mm; }}
* {{ box-sizing:border-box; }} body {{ margin: 8mm auto; max-width: 180mm; color:{PRINT_INK}; background:{PRINT_PAPER}; font:{DRILL_BODY_SIZE} {PRINT_BODY_FACE}; }}
h1,h2 {{font-family:{PRINT_DISPLAY_FACE}; font-weight:normal; margin:0; page-break-after:avoid;}} h1 {{font-size:{DRILL_TITLE_SIZE}}} h2 {{font-size:{DRILL_HEADING_SIZE};margin-top:3.5mm}}
p {{margin:1mm 0 1.5mm}} .meta {{font-size:{DRILL_META_SIZE};color:{PRINT_INK_QUIET}}} .how {{font-size:{DRILL_HOW_SIZE}}}
section {{break-inside:avoid}} svg {{display:block;overflow:visible}}
svg .guide {{fill:none;stroke:{PRINT_GUIDE};stroke-width:.35}} svg .tick, svg .sample {{stroke:{PRINT_INK};stroke-width:.5;stroke-linecap:round}}
svg .start {{fill:{PRINT_INK}}} svg .end {{fill:{PRINT_PAPER};stroke:{PRINT_INK};stroke-width:.45}}
svg .label {{font:{DRILL_LABEL_SIZE} {PRINT_BODY_FACE};fill:{PRINT_INK}}} svg .end-left {{text-anchor:end}} svg .number {{font:{DRILL_NUMBER_SIZE} {PRINT_BODY_FACE};fill:{PRINT_INK_QUIET}}}
@media print {{body {{margin:0;max-width:none}}}}
"#
        )
    });
    &SHEET
}

/// Stylesheet for the folded atlas booklet.
pub fn atlas_sheet() -> &'static str {
    static SHEET: LazyLock<String> = LazyLock::new(|| {
        format!(
            r#"
@page{{size:landscape;margin:10mm}}
*{{box-sizing:border-box}}body{{margin:0 auto;max-width:280mm;color:{ATLAS_INK};background:{PRINT_PAPER};font:{ATLAS_BODY_SIZE} {PRINT_BODY_FACE}}}
h1,h2,p{{margin:0 0 2mm}}h1,h2{{font-family:{PRINT_DISPLAY_FACE};font-weight:normal}}h1{{font-size:{ATLAS_TITLE_SIZE}}}h2{{font-size:{ATLAS_HEADING_SIZE}}}
header,.assembly,.notes{{padding:3mm 0}}.strip{{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));border:.45mm solid {ATLAS_EDGE};width:100%;height:105mm;break-inside:avoid}}
.panel{{min-width:0;padding:3.5mm 3mm;display:flex;flex-direction:column;gap:1.5mm;overflow-wrap:anywhere}}
.panel+.panel{{border-left:.35mm dashed {ATLAS_FOLD}}}.panel:nth-child(3){{border-left-style:dotted}}
.meta{{font-size:{ATLAS_META_SIZE}}}.panel h2{{margin:0}}.drawing{{display:block;height:48mm;width:100%;object-fit:contain}}
.space{{height:48mm;flex-shrink:0;border:1px dashed {ATLAS_SPACE_EDGE};padding:2mm;color:{ATLAS_SPACE_TEXT};font-size:{ATLAS_META_SIZE}}}
.caption{{font:{ATLAS_CAPTION_SIZE} {PRINT_DISPLAY_FACE};margin:0}}.page-ref{{font-size:{ATLAS_META_SIZE};margin:0}}.edition-line{{margin:auto 0 0;font-size:{ATLAS_SMALL_SIZE}}}
.assembly{{max-width:250mm}}.notes{{break-before:page;page-break-before:always;overflow-wrap:anywhere}}.notes p{{white-space:pre-wrap}}.folds{{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));font-size:{ATLAS_SMALL_SIZE}}}
.folds span{{padding-left:1mm}}.notes section{{margin:5mm 0}}@media screen{{body{{padding:6mm}}.strip{{min-height:105mm;height:auto}}.assembly{{margin-top:4mm}}}}
"#
        )
    });
    &SHEET
}

/// Stylesheet for the fresh reading view opened in the browser.
pub fn reading_sheet() -> &'static str {
    static SHEET: LazyLock<String> = LazyLock::new(|| {
        format!(
            r#"body{{max-width:52rem;margin:2rem auto;padding:0 1rem;font:{READING_BODY_SIZE} {READING_BODY_FACE};color:{READING_INK};background:{READING_PAPER}}}h1,h2{{font-family:{PRINT_DISPLAY_FACE}}}img{{display:block;max-width:100%;max-height:27rem}}a:focus-visible{{outline:3px solid {READING_FOCUS}}}section{{margin:2.5em 0}}"#
        )
    });
    &SHEET
}

/// The contrast table: every text, boundary, selection, focus and mark pair the studio draws,
/// with its WCAG 2.2 contrast ratio computed from the tokens above.
#[cfg(test)]
mod contrast {
    use super::*;

    /// What a pair carries, and so the ratio it must reach: 4.5:1 for text (WCAG 1.4.3), 7:1
    /// in the high-contrast look (1.4.6), and 3:1 for everything else (WCAG 1.4.11).
    #[derive(Clone, Copy, PartialEq)]
    pub(super) enum Kind {
        Text,
        Boundary,
        Selection,
        Focus,
        Mark,
    }

    impl Kind {
        pub(super) fn minimum(self, look: Look) -> f64 {
            match (self, look) {
                (Kind::Text, Look::HighContrast) => 7.,
                (Kind::Text, _) => 4.5,
                _ => 3.,
            }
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
        pub(super) fore: (&'static str, Colour),
        pub(super) back: (&'static str, Colour),
        pub(super) role: &'static str,
    }

    impl Pair {
        pub(super) fn ratio(&self, look: Look) -> f64 {
            ratio(self.fore.1.in_look(look), self.back.1.in_look(look))
        }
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
            Text TEXT on SHEET: "Body text on a sheet: the instruction column, close, desk and lesson detail";
            Text TEXT_ON_BENCH on BENCH: "Header, footer, art captions and the lesson list on the bench";
            Text TEXT_ON_BENCH on HOVER_ROW: "Lesson list row under the pointer";
            Text TEXT on SURFACE_STAGE: "Text on the art plate, self-check card and page prompt";
            Text ON_CONTROL on CONTROL_FILL: "Secondary control label";
            Text ON_CONTROL on HOVER_CONTROL: "Secondary control label under the pointer";
            Text ON_CONTROL on HOVER_DESK_CONTROL: "Desk control label under the pointer";
            Text ON_CONTROL on HOVER_SCREENS_CONTROL: "Paper screen control label under the pointer";
            Text TEXT on FIELD_FILL: "Text typed in a field";
            Text FROZEN_FIELD_TEXT on FROZEN_FIELD_FILL: "Read-only value of an interrupted drawing";
            Boundary INPUT_EDGE on FROZEN_FIELD_FILL: "Edge of an interrupted drawing's locked field";
            Text TEXT on FOCUS_FILL: "Photo drop area while a file is held over it";
            Text TEXT_ARCHIVE on SURFACE_ARCHIVE: "Sketchbook archive window";
            Text TEXT_REVIEW on SURFACE: "Drawing review and revision review windows";
            Text TEXT_TOOL on SURFACE: "Paper screens and terrain windows";
            Text TEXT_TOOL on SURFACE_CARD: "Text on a paper screen card";
            Text TEXT_GUIDES on SURFACE: "Comparison guides window";
            Text TEXT_SUGGESTIONS on SURFACE: "Practice suggestions window";
            Text TEXT_TILE on SURFACE: "Tile tool";
            Text ACCENT on SHEET: "Step line, self-check label, skills and next-step labels on paper";
            Text LEARNER on SHEET: "The learner's drawing labels, dates and draft title on paper";
            Text ON_PRIMARY on PRIMARY: "Primary action label";
            Text ON_PRIMARY on PRIMARY_HOVER: "Primary action label under the pointer";
            Text ON_SELECTED on SELECTED: "Selected row, chip, prediction or pressed toggle";
            Text ACCENT_REVIEW_LINK on SURFACE: "Action links in the drawing review window";
            Text ACCENT_CARD_LABEL on SURFACE_CARD: "Card labels on the paper screens";
            Text GUIDE_MARK on SURFACE: "Point letters A, B and C over the image";
            Text GRID_MARK_TEXT on GRID_FIRST_POINT: "Start letter on the first tile point";
            Text GRID_MARK_TEXT on GRID_POINT: "End letter on the latest tile point";
            Text LAMP_TEXT on LAMP_BENCH: "Lamp mode labels";
            Text LAMP_TEXT on LAMP_HOVER: "Lamp mode label under the pointer";
            Boundary SHEET_EDGE on BENCH: "Edge of every sheet on the bench";
            Boundary BORDER on BENCH: "Control borders and dividers on the bench";
            Boundary BORDER on SHEET: "Control borders and dividers on a sheet";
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
            Boundary RULE_ON_PAPER on SHEET: "A light rule on paper";
            Boundary INPUT_EDGE on SHEET: "Text field edge on a sheet";
            Boundary INPUT_EDGE on FIELD_FILL: "Text field edge against the field's white fill";
            Boundary PRIMARY on BENCH: "Primary action fill on the bench";
            Boundary PRIMARY on SHEET: "Primary action fill on a sheet";
            Boundary ACCENT on SURFACE_STAGE: "Blue bar of the self-check card and the page prompt";
            Boundary LEARNER on SHEET: "Sanguine bar beside the learner's study";
            Boundary LAMP_RULE on LAMP_BENCH: "Lamp mode control edges";
            Boundary QUOTE_BAR_NOTES on SURFACE: "Bar beside a quoted reader note";
            Boundary QUOTE_BAR_STUDY on SURFACE: "Bar beside the learner's earlier observation";
            Boundary GRID_CELL_BORDER on GRID_CELL: "Edge of an outline grid cell";
            Boundary GRID_REPEAT on GRID_CELL: "Cells on the repeat square";
            Boundary TILE_OUTLINE on TILE_FILL_EVEN: "Tile outline on a shaded tile";
            Boundary TILE_OUTLINE on TILE_FILL_ODD: "Tile outline on a light tile";
            Boundary TILE_OUTLINE on SURFACE: "Tile outline on the ground";
            Selection SELECTED on BENCH: "Selected lesson row or pressed toggle on the bench";
            Selection SELECTED on SHEET: "Selected chip, prediction or pressed toggle on paper";
            Selection GRID_POINT on GRID_CELL: "A chosen tile point on an empty cell";
            Selection GRID_POINT on GRID_REPEAT: "A chosen tile point on the repeat square";
            Selection GRID_FIRST_POINT on GRID_CELL: "The first tile point on an empty cell";
            Selection GRID_FIRST_POINT on GRID_REPEAT: "The first tile point on the repeat square";
            Focus FOCUS_RING on BENCH: "Focus ring on the bench";
            Focus FOCUS_RING on SHEET: "Focus ring on a sheet and in the secondary windows";
            Focus FOCUS_RING on SURFACE_CARD: "Focus ring on a paper screen card";
            Focus FOCUS_RING on FOCUS_HALO: "Focus ring and cursors against their halo";
            Focus FOCUS_RING on LAMP_BENCH: "Focus ring on the lamp bench";
            Focus FOCUS_HALO on PRIMARY: "Focus halo beside a primary action or selected chip";
            Focus FOCUS_HALO on GRID_POINT: "Tile cursor halo over a chosen point";
            Focus FOCUS_HALO on GRID_FIRST_POINT: "Tile cursor halo over the first point";
            Focus FOCUS_HALO on GRID_REPEAT: "Tile cursor halo over the repeat square";
            Focus FOCUS_RING on GRID_CELL: "Tile cursor on an empty cell";
            Focus GUIDE_CURSOR on FOCUS_HALO: "Guides cursor against its halo";
            Focus TERRAIN_CURSOR on FOCUS_HALO: "Terrain cursor against its halo";
            Focus TERRAIN_CURSOR on SURFACE_TERRAIN_PLAN: "Terrain cursor on the plan";
            Mark ACCENT on SURFACE_TERRAIN_PLAN: "The studio-supplied example transect";
            Mark TERRAIN_ROUTE on SURFACE_TERRAIN_PLAN: "The learner's transect, start ring, end square and ticks";
            Mark TERRAIN_CHECK on SURFACE_TERRAIN_PLAN: "Crossings the check found that the learner missed";
            Mark TEXT_TOOL on SURFACE_TERRAIN_PLAN: "Contour lines and the summit cross";
            Mark GUIDE_MARK on GUIDE_HALO: "Rings on the learner's points, on their halo";
            Mark PAGE_EDGE_FOUND on PAGE_EDGE_HALO: "Page edges the studio found in a photo, on their halo";
            Mark PAGE_EDGE_MARKED on PAGE_EDGE_HALO: "Page edges and corner rings the learner marked, on their halo";
            Focus PAGE_CORNER_CURSOR on FOCUS_HALO: "Selected page corner against its halo";
            Mark GUIDE_CONSTRUCTION on SURFACE_GUIDE_IMAGE: "Measured angle beside the image";
            Mark GUIDE_REFERENCE on SURFACE_GUIDE_IMAGE: "Vertical reference beside the image";
            Mark TILE_SEAM_ERROR on TILE_FILL_EVEN: "Unmatched seam on a shaded tile";
            Mark TILE_SEAM_ERROR on TILE_FILL_ODD: "Unmatched seam on a light tile";
            Mark CLOCK_ARC on SHEET: "The studio clock's arc of time left, on the instruction sheet";
            Mark CLOCK_TRACK on SHEET: "The studio clock's ring under the arc";
            Mark DEMO_GRAPHITE on DEMO_PAPER: "A demonstration's graphite, at full tone, on its plate";
            Mark DEMO_GUIDE on DEMO_PAPER: "Pencil glyph and gaze dot over a demonstration";
            Mark DEMO_GUIDE on DEMO_HALO: "Pencil glyph outline on its wash, gaze ring on its edge";
            Mark DEMO_GUIDE on BENCH: "A demonstration's pressure bar, on the bench under the plate";
            Boundary DEMO_TRACK on BENCH: "Scrubber and pressure tracks on the bench";
            Selection DEMO_PLAYED on BENCH: "The scrubber's played part and thumb";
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
`theme.rs` (relative luminance of sRGB), in each of the studio's looks. Text must reach \
4.5:1 (1.4.3), and 7:1 in the high-contrast look (1.4.6). Boundaries, selection, focus \
indicators and marks in the drawing tools must reach 3:1 (1.4.11). A test fails when any \
pair in any look falls short or this file is stale.

Daylight is the look of ADR-visual-system, accepted and the default: paper sheets edged in \
graphite on a mid-tone bench, construction blue for what the studio shows and sanguine for \
what the learner did. Accent and secondary text appear only on paper, so no accent pair on \
`BENCH` is listed: both accents fall to about 3.2:1 there. Text on the bench is graphite. \
Dim and high contrast are proposals for the project owner (I-themes), offered under Display \
and never the default.

The focus ring is 2 px of `FOCUS_RING` drawn outside the control with a 1 px `FOCUS_HALO` \
edge on each side, so its neighbours are always the halo. The tile, terrain and guides \
cursors are 3 px strokes over a halo. Start and end marks differ by shape or letter as well \
as colour: the tile grid writes S and E on its first and latest points, and the terrain plan \
draws a ring at the start, a square at the end, filled dots for the learner's ticks and \
diagonal crosses for the crossings the check found. Blue marks are the studio's, sanguine \
marks the learner's; an unmatched tile seam is drawn in blue at more than twice the \
outline's weight.

| Look | Pairs | Passing | Lowest text | Lowest other |
| --- | --- | --- | --- | --- |
",
        );
        let all = pairs();
        for look in Look::ALL {
            let lowest = |text: bool| {
                all.iter()
                    .filter(|p| (p.kind == Kind::Text) == text)
                    .map(|p| p.ratio(look))
                    .fold(f64::INFINITY, f64::min)
            };
            let passing = all
                .iter()
                .filter(|p| p.ratio(look) >= p.kind.minimum(look))
                .count();
            out.push_str(&format!(
                "| {} | {} | {} | {:.2}:1 | {:.2}:1 |\n",
                look.name(),
                all.len(),
                passing,
                lowest(true),
                lowest(false)
            ));
        }
        for look in Look::ALL {
            out.push_str(&format!(
                "\n## {}\n\n| Kind | Foreground | Background | Ratio | Minimum | Where |\n| --- | --- | --- | --- | --- | --- |\n",
                look.name()
            ));
            for p in &all {
                out.push_str(&format!(
                    "| {} | `{}` #{:06x} | `{}` #{:06x} | {:.2}:1 | {}:1 | {} |\n",
                    p.kind.name(),
                    p.fore.0,
                    p.fore.1.in_look(look),
                    p.back.0,
                    p.back.1.in_look(look),
                    p.ratio(look),
                    p.kind.minimum(look),
                    p.role
                ));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::contrast;

    /// The stylesheets as they were before they were built from tokens (I-token-call-sites).
    /// Update these only when a printed page is meant to change.
    pub(super) const PRINT_SHEET_BEFORE: &str = r#"
@page { margin: 16mm; }
* { box-sizing:border-box; } body { margin: 12mm auto; max-width: 185mm; color:#202421; background:white; font:11pt/1.42 Arial,sans-serif; overflow-wrap:anywhere; }
h1,h2 {font-family:Georgia,serif; font-weight:normal; page-break-after:avoid;} h1 {font-size:22pt;margin:0 0 4mm} h2 {font-size:15pt;margin:4mm 0 2mm}
p {margin:1.5mm 0 3mm} figure {margin:3mm 0;break-inside:avoid} img {max-width:100%;object-fit:contain} figcaption,.meta {font-size:9pt;color:#373b38}
table {width:100%;table-layout:fixed;border-collapse:collapse} td {width:50%;vertical-align:top;padding:3mm;border:1px solid #89918b} .blank {height:42mm;border:1px dashed #788078;padding:3mm}
@media print {body {margin:0;max-width:none} .page {page-break-before:always;break-before:page}}
"#;
    pub(super) const DRILL_SHEET_BEFORE: &str = r#"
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
    pub(super) const ATLAS_SHEET_BEFORE: &str = r#"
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
    pub(super) const READING_SHEET_BEFORE: &str = r#"body{max-width:52rem;margin:2rem auto;padding:0 1rem;font:1.15rem/1.55 system-ui,sans-serif;color:#192c23;background:#fff}h1,h2{font-family:Georgia,serif}img{display:block;max-width:100%;max-height:27rem}a:focus-visible{outline:3px solid #124272}section{margin:2.5em 0}"#;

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
    fn every_pair_reaches_its_contrast_minimum_in_every_look() {
        let pairs = contrast::pairs();
        let short: Vec<_> = super::Look::ALL
            .into_iter()
            .flat_map(|look| {
                pairs
                    .iter()
                    .filter(move |p| p.ratio(look) < p.kind.minimum(look))
                    .map(move |p| {
                        format!(
                            "{}: {} on {}: {:.2}",
                            look.name(),
                            p.fore.0,
                            p.back.0,
                            p.ratio(look)
                        )
                    })
            })
            .collect();
        assert!(short.is_empty(), "under the contrast minimum: {short:?}");
    }

    /// Daylight is the accepted look: its values are the ones the decision lists, and the look
    /// on screen starts as daylight.
    #[test]
    fn daylight_is_the_default_look_with_the_accepted_values() {
        use super::*;
        assert_eq!(Look::default(), Look::Daylight);
        assert_eq!(LookChoice::default(), LookChoice::Daylight);
        assert_eq!(look(), Look::Daylight);
        for (role, hex) in [
            (BENCH, 0xc9c6be),
            (SHEET, 0xfbf8f1),
            (SHEET_EDGE, 0x5f5e5a),
            (TEXT, 0x1e1e1d),
            (ACCENT, 0x1f6fa8),
            (LEARNER, 0xb5432a),
            (PRIMARY, 0x3b3a38),
            (ON_PRIMARY, 0xfbf8f1),
            (RULE_ON_PAPER, 0x8a8883),
            (FIELD_FILL, 0xffffff),
        ] {
            assert_eq!(role.in_look(Look::Daylight), hex);
        }
    }

    /// The choice is stored by name, an older preferences file without it reads as daylight,
    /// and following the system gives daylight or dim.
    #[test]
    fn the_look_choice_is_kept_by_name() {
        use super::LookChoice;
        assert_eq!(
            serde_json::to_string(&LookChoice::HighContrast).unwrap(),
            "\"high-contrast\""
        );
        assert_eq!(
            serde_json::from_str::<LookChoice>("\"system\"").unwrap(),
            LookChoice::System
        );
        assert_eq!(LookChoice::System.look(true), super::Look::Dim);
        assert_eq!(LookChoice::System.look(false), super::Look::Daylight);
    }

    /// Lesson art, the demonstration plate and the comparison guides' backdrop stay lit sheets
    /// in every look, and what the studio draws on them stays dark enough to read there.
    #[test]
    fn plates_stay_lit_in_every_look() {
        use super::*;
        for look in Look::ALL {
            for plate in [DEMO_PAPER, DEMO_HALO, SURFACE_GUIDE_IMAGE] {
                assert!(
                    contrast::ratio(plate.in_look(look), 0x000000) > 15.,
                    "{look:?}"
                );
            }
            for (mark, plate) in [
                (DEMO_GUIDE, DEMO_PAPER),
                (DEMO_GRAPHITE, DEMO_PAPER),
                (DEMO_GUIDE, DEMO_HALO),
                (GUIDE_CONSTRUCTION, SURFACE_GUIDE_IMAGE),
                (GUIDE_REFERENCE, SURFACE_GUIDE_IMAGE),
            ] {
                assert!(contrast::ratio(mark.in_look(look), plate.in_look(look)) >= 4.5);
            }
        }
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

    /// Colour literals, raw type sizes and typeface names belong in this module, not in the
    /// views.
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
                    css_size || line.contains("rems(") || line.contains("font_family(\"");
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

    /// Spacing and corners come from the roles in this module: no view calls GPUI's named
    /// steps (`gap_2`, `px_3`, `rounded_md`) or passes a raw length to a spacing or corner
    /// method, and no view keeps its own alias for a colour token.
    #[test]
    fn views_route_spacing_radii_and_colours_through_tokens() {
        const SPACING: &[&str] = &[
            "p", "px", "py", "pt", "pb", "pl", "pr", "m", "mx", "my", "mt", "mb", "ml", "mr",
            "gap", "gap_x", "gap_y",
        ];
        const CORNERS: &[&str] = &["xs", "sm", "md", "lg", "xl", "2xl", "3xl"];
        let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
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
                let mut bad = line.contains("const ") && line.contains(": u32 =");
                for i in (0..b.len()).filter(|&i| b[i] == b'.') {
                    let end = (i + 1..b.len()).find(|&j| !ident(b[j])).unwrap_or(b.len());
                    if b.get(end) != Some(&b'(') {
                        continue;
                    }
                    let name = &line[i + 1..end];
                    let arg = &line[end + 1..];
                    let step = name.rsplit_once('_').is_some_and(|(method, size)| {
                        (SPACING.contains(&method)
                            && size.bytes().next().is_some_and(|c| c.is_ascii_digit()))
                            || (method == "rounded" && CORNERS.contains(&size))
                    });
                    let raw = (SPACING.contains(&name) || name == "rounded")
                        && ["px(", "rems(", ""].iter().any(|unit| {
                            arg.strip_prefix(unit)
                                .and_then(|rest| rest.bytes().next())
                                .is_some_and(|c| c.is_ascii_digit())
                        });
                    bad |= step || raw;
                }
                if bad {
                    found.push(format!("{}:{}", path.display(), n + 1));
                }
            }
        }
        assert!(
            found.is_empty(),
            "use the spacing, corner and colour roles in theme.rs: {found:?}"
        );
    }

    /// Every typeface file is bundled, every family has its licence beside it, and the package
    /// assembler installs every licence in that folder.
    #[test]
    fn every_bundled_typeface_ships_its_licence() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let names: Vec<String> = std::fs::read_dir(root.join("assets/fonts"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        let faces: Vec<_> = names.iter().filter(|n| n.ends_with(".ttf")).collect();
        let licences: Vec<_> = names
            .iter()
            .filter_map(|n| n.strip_suffix("-OFL.txt"))
            .collect();
        assert_eq!(faces.len(), super::BUNDLED_FONTS.len());
        for face in &faces {
            assert!(
                licences.iter().any(|family| face.starts_with(family)),
                "{face} has no licence beside it"
            );
        }
        let assembler = std::fs::read_to_string(root.join("../../packaging/assemble.py")).unwrap();
        assert!(assembler.contains(r#"crates/studio/assets/fonts").glob("*-OFL.txt")"#));
    }

    /// Building the stylesheets from print tokens changed no byte of them.
    #[test]
    fn stylesheets_built_from_print_tokens_match_the_earlier_sheets() {
        assert_eq!(super::print_sheet(), PRINT_SHEET_BEFORE);
        assert_eq!(super::drill_sheet(), DRILL_SHEET_BEFORE);
        assert_eq!(super::atlas_sheet(), ATLAS_SHEET_BEFORE);
        assert_eq!(super::reading_sheet(), READING_SHEET_BEFORE);
    }
}
