//! Build an exact lattice boundary and inspect it against its eight neighbors.
use crate::canvas::{Coord, Frame, SharedPaths};
use crate::keymap::{MarkPoint, MoveCursor};
use crate::player::accessibility::{StudioControl, WindowKeys, heading, picture, status, words};
use crate::theme::rgb;
use gpui::{prelude::*, *};
use std::collections::HashSet;

type Site = (i32, i32);
type Edge = (Site, Site);
const PERIOD: i32 = 8;
const EXAMPLE: &[Site] = &[
    (0, 0),
    (8, 0),
    (8, 2),
    (10, 4),
    (8, 6),
    (8, 8),
    (0, 8),
    (0, 6),
    (2, 4),
    (0, 2),
];

fn translate(p: Site, column: i32, row: i32, rotate: bool) -> Site {
    let mut p = p;
    if rotate {
        for _ in 0..(column + row).rem_euclid(4) {
            p = (PERIOD - p.1, p.0);
        }
    }
    (p.0 + column * PERIOD, p.1 + row * PERIOD)
}

fn gcd(mut a: i32, mut b: i32) -> i32 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.abs()
}

// Subdivision makes a straight segment match two collinear segments in its neighbor.
fn edges(points: &[Site]) -> Vec<Edge> {
    let mut result = Vec::new();
    for (&a, &b) in points.iter().zip(points.iter().cycle().skip(1)) {
        let delta = (b.0 - a.0, b.1 - a.1);
        let n = gcd(delta.0, delta.1);
        for k in 0..n {
            let site = |i| (a.0 + i * delta.0 / n, a.1 + i * delta.1 / n);
            result.push((site(k), site(k + 1)));
        }
    }
    result
}

fn unmatched(points: &[Site], rotate: bool) -> Vec<Edge> {
    let mut others = HashSet::new();
    for row in -1..=1 {
        for col in -1..=1 {
            if (col, row) == (0, 0) {
                continue;
            }
            let polygon: Vec<_> = points
                .iter()
                .map(|&p| translate(p, col, row, rotate))
                .collect();
            others.extend(edges(&polygon));
        }
    }
    edges(points)
        .into_iter()
        .filter(|&(a, b)| !others.contains(&(b, a)))
        .collect()
}

/// "1 point" or "3 points".
fn points(n: i32) -> String {
    match n {
        1 => "1 point".to_owned(),
        n => format!("{n} points"),
    }
}

/// Where a grid point lies, told the way a drawer points to it on squared paper: from the
/// shaded repeat square's corners and edges, or the center pivot, never by coordinates. The
/// phrase starts with its preposition: "at", "on", "inside" or "outside".
fn place(site: Site) -> String {
    let (x, y) = site;
    let side = |v: i32, low: &str, high: &str| match v {
        0 => Some(low.to_owned()),
        PERIOD => Some(high.to_owned()),
        _ => None,
    };
    let column = side(x, "left", "right");
    let row = side(y, "top", "bottom");
    let inside = |v: i32| (0..=PERIOD).contains(&v);
    if site == (PERIOD / 2, PERIOD / 2) {
        return "at the center pivot".to_owned();
    }
    match (inside(x), inside(y)) {
        (true, true) => match (row, column) {
            (Some(row), Some(column)) => {
                format!("at the {row}-{column} corner of the shaded square")
            }
            (Some(row), None) => format!(
                "on the {row} edge of the shaded square, {} from its left corner",
                points(x)
            ),
            (None, Some(column)) => format!(
                "on the {column} edge of the shaded square, {} down from its top corner",
                points(y)
            ),
            (None, None) => format!(
                "inside the shaded square, {} right and {} down from its top-left corner",
                points(x),
                points(y)
            ),
        },
        (false, true) => {
            let (beyond, edge) = if x < 0 {
                (-x, "left")
            } else {
                (x - PERIOD, "right")
            };
            let along = match row {
                Some(row) => format!("level with its {row} edge"),
                None => format!("{} down from its top edge", points(y)),
            };
            format!(
                "outside the shaded square, {} beyond its {edge} edge, {along}",
                points(beyond)
            )
        }
        (true, false) => {
            let (beyond, edge) = if y < 0 {
                (-y, "top")
            } else {
                (y - PERIOD, "bottom")
            };
            let along = match column {
                Some(column) => format!("level with its {column} edge"),
                None => format!("{} from its left edge", points(x)),
            };
            format!(
                "outside the shaded square, {} beyond its {edge} edge, {along}",
                points(beyond)
            )
        }
        (false, false) => {
            let (across, column) = if x < 0 {
                (-x, "left")
            } else {
                (x - PERIOD, "right")
            };
            let (down, row) = if y < 0 {
                (-y, "top")
            } else {
                (y - PERIOD, "bottom")
            };
            let down_way = if y < 0 { "up" } else { "down" };
            format!(
                "outside the shaded square, {} {column} and {} {down_way} from its {row}-{column} corner",
                points(across),
                points(down)
            )
        }
    }
}

/// The grid's state in words, for its description and the status region.
fn grid_words(cursor: Site, marked: usize) -> String {
    let marked = match marked {
        1 => "1 boundary point marked".to_owned(),
        n => format!("{n} boundary points marked"),
    };
    format!("Cursor {}. {marked}.", place(cursor))
}

fn cross(a: Site, b: Site, c: Site) -> i32 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}
fn on(a: Site, b: Site, p: Site) -> bool {
    cross(a, b, p) == 0
        && (a.0.min(b.0)..=a.0.max(b.0)).contains(&p.0)
        && (a.1.min(b.1)..=a.1.max(b.1)).contains(&p.1)
}
fn crosses(a: Site, b: Site, c: Site, d: Site) -> bool {
    let (s, t, u, v) = (
        cross(a, b, c),
        cross(a, b, d),
        cross(c, d, a),
        cross(c, d, b),
    );
    (s.signum() * t.signum() < 0 && u.signum() * v.signum() < 0)
        || on(a, b, c)
        || on(a, b, d)
        || on(c, d, a)
        || on(c, d, b)
}
fn simple(points: &[Site]) -> bool {
    let n = points.len();
    if n < 3 {
        return false;
    }
    for i in 0..n {
        let (a, b, c) = (points[i], points[(i + 1) % n], points[(i + 2) % n]);
        if a == b || on(a, b, c) || on(b, c, a) {
            return false;
        }
        for j in i + 2..n {
            if (j + 1) % n != i && crosses(a, b, points[j], points[(j + 1) % n]) {
                return false;
            }
        }
    }
    true
}

fn seam_message(valid: bool, unmatched_count: usize) -> String {
    if !valid {
        "Mark at least three points in order around a simple outline.".to_owned()
    } else if unmatched_count == 0 {
        "Every edge of the center tile meets its neighbor.".to_owned()
    } else {
        format!(
            "{} unmatched edge segments on the center tile.",
            unmatched_count
        )
    }
}

pub(crate) struct Tile {
    points: Vec<Site>,
    cursor: Site,
    keyboard: FocusHandle,
    rotated: bool,
    zoom: bool,
    focus: FocusHandle,
    keys: WindowKeys,
    /// The nine-tile preview, kept until the outline, the view or the canvas size changes.
    preview: SharedPaths<(Bounds<Pixels>, Vec<Site>, bool, bool)>,
}

pub(crate) fn stage(keys: WindowKeys, cx: &mut App) -> Entity<Tile> {
    cx.new(|cx| Tile {
        cursor: (0, 0),
        keyboard: cx.focus_handle().tab_stop(true),
        points: EXAMPLE.to_vec(),
        rotated: false,
        zoom: false,
        focus: cx.focus_handle(),
        keys,
        preview: Default::default(),
    })
}

impl Tile {
    fn mark_cursor(&mut self, cx: &mut Context<Self>) {
        if !self.points.contains(&self.cursor) {
            self.points.push(self.cursor);
        }
        cx.notify();
    }
}

impl Focusable for Tile {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.keyboard.clone()
    }
}

/// `id` stays the same when a toggle changes its label, so the toggle keeps keyboard focus.
fn control(keys: &WindowKeys, id: &'static str, name: &'static str, cx: &mut App) -> Stateful<Div> {
    keys.control(id, name, cx)
        .px(crate::theme::CONTROL_PAD_X)
        .py(crate::theme::CONTROL_PAD_Y)
        .border_1()
        .border_color(rgb(crate::theme::BORDER_TILE_CONTROL))
        .rounded(crate::theme::RADIUS_CONTROL)
        .cursor_pointer()
        .text_sm()
        .child(name)
}

/// How far the grid cursor reaches past its cell. The grid is padded by as much, so the
/// cursor of an edge cell is not clipped while the focused grid clips its content.
const CURSOR_REACH: f32 = 3.;

/// The outline grid's keyboard cursor, drawn over the cell grid: a 3 px ring in the focus
/// colour with a light halo inside and out, so it reads on empty cells, the repeat square and
/// chosen points alike, and its letter still shows (I-state-contrast).
fn grid_cursor((x, y): Site) -> impl IntoElement {
    const CELL: f32 = 18.;
    let halo = rgb(crate::theme::FOCUS_HALO);
    let ring = crate::theme::CURSOR_STROKE;
    // Positions start at the grid's padding edge, CURSOR_REACH before the first cell.
    div()
        .absolute()
        .left(px((x + 2) as f32 * CELL))
        .top(px((y + 2) as f32 * CELL))
        .size(px(CELL + 2. * CURSOR_REACH))
        .border_1()
        .border_color(halo)
        .child(
            div()
                .size_full()
                .border(px(ring))
                .border_color(rgb(crate::theme::FOCUS_RING))
                .child(div().size_full().border_1().border_color(halo)),
        )
}

impl crate::tool_reading::ReadableTool for Tile {
    fn reading(&self, _: &App) -> crate::tool_reading::ToolReading {
        let mut page = crate::tool_reading::ToolReading::new("Tile preview");
        page.paragraph(grid_words(self.cursor, self.points.len()));
        page.paragraph(if self.rotated {
            "Copies turn in quarter turns about the pivot."
        } else {
            "Copies slide without turning."
        });
        page.paragraph(if self.zoom {
            "Preview enlarged."
        } else {
            "Whole preview."
        });
        if !self.points.is_empty() {
            page.paragraph(format!(
                "Outline in order: {}.",
                self.points
                    .iter()
                    .copied()
                    .map(place)
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        let valid = simple(&self.points);
        let count = if valid {
            unmatched(&self.points, self.rotated).len()
        } else {
            0
        };
        page.paragraph(seam_message(valid, count));
        page.paragraph(
            "Move on the outline grid with the arrow keys. Press Space to mark a point.",
        );
        page
    }
}

impl Render for Tile {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sites = self.points.clone();
        let valid = simple(&sites);
        let rotated = self.rotated;
        let zoom = self.zoom;
        let missing = if valid {
            unmatched(&sites, rotated)
        } else {
            vec![]
        };
        let message = seam_message(valid, missing.len());
        let cache = self.preview.clone();
        let plot = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                // Grid site (4, 4), the center pivot, sits at the middle of the preview.
                let span = if zoom { 13. } else { 29. };
                let frame = Frame::centered(bounds, Coord::new(4., 4.), Coord::new(span, span));
                let pos = |(x, y): Site| frame.screen(Coord::new(x as f64, y as f64));
                let key = (bounds, sites.clone(), rotated, zoom);
                cache.borrow_mut().paint(window, key, |layer| {
                    for row in -1..=1 {
                        for col in -1..=1 {
                            let pts: Vec<_> = sites
                                .iter()
                                .map(|&p| pos(translate(p, col, row, rotated)))
                                .collect();
                            if valid {
                                layer.fill(
                                    &pts,
                                    if (row + col) % 2 == 0 {
                                        crate::theme::TILE_FILL_EVEN
                                    } else {
                                        crate::theme::TILE_FILL_ODD
                                    },
                                );
                            }
                            layer.stroke(&pts, valid, crate::theme::TILE_OUTLINE, 1.3);
                        }
                    }
                    for &(a, b) in &missing {
                        layer.stroke(&[pos(a), pos(b)], false, crate::theme::TILE_SEAM_ERROR, 3.)
                    }
                    let c = pos((4, 4));
                    layer.stroke(
                        &[c - point(px(4.), px(0.)), c + point(px(4.), px(0.))],
                        false,
                        crate::theme::TEXT_TILE,
                        1.5,
                    );
                    layer.stroke(
                        &[c - point(px(0.), px(4.)), c + point(px(0.), px(4.))],
                        false,
                        crate::theme::TEXT_TILE,
                        1.5,
                    );
                });
            },
        )
        .size_full();
        let accessible_grid = cx.entity().downgrade();
        let mut grid = div()
            .id("outline-grid")
            .studio_control("Outline grid")
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                crate::player::accessibility::activate_for_accessibility(window, cx);
                let _ = accessible_grid.update(cx, |this, cx| {
                    this.keyboard.focus(window, cx);
                    this.mark_cursor(cx);
                });
            })
            // The grid is drawn, so its state is told in words.
            .aria_description(grid_words(self.cursor, self.points.len()))
            .track_focus(&self.keyboard)
            .relative()
            .child(self.keys.follow(&self.keyboard))
            .p(px(CURSOR_REACH))
            .flex()
            .flex_col()
            .key_context("TileGrid")
            .on_action(cx.listener(|this, step: &MoveCursor, _, cx| {
                this.cursor.0 = (this.cursor.0 + i32::from(step.0)).clamp(-2, 10);
                this.cursor.1 = (this.cursor.1 + i32::from(step.1)).clamp(-2, 10);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &MarkPoint, _, cx| {
                this.mark_cursor(cx);
            }));
        for y in -2..=10 {
            let mut row = div().flex();
            for x in -2..=10 {
                let first = self.points.first() == Some(&(x, y));
                let marked = self.points.contains(&(x, y));
                // The first and latest points carry a letter, so start and end never differ by
                // colour alone (I-state-contrast).
                let letter = if first {
                    Some("S")
                } else if self.points.len() > 1 && self.points.last() == Some(&(x, y)) {
                    Some("E")
                } else {
                    None
                };
                let border = (x == 0 || x == 8) && (0..=8).contains(&y)
                    || (y == 0 || y == 8) && (0..=8).contains(&x);
                row = row.child(
                    div()
                        .id(("point", ((y + 2) * 13 + x + 2) as usize))
                        .w(px(18.))
                        .h(px(18.))
                        .border_1()
                        .border_color(rgb(crate::theme::GRID_CELL_BORDER))
                        .bg(rgb(if first {
                            crate::theme::GRID_FIRST_POINT
                        } else if marked {
                            crate::theme::GRID_POINT
                        } else if border {
                            crate::theme::GRID_REPEAT
                        } else {
                            crate::theme::GRID_CELL
                        }))
                        .when_some(letter, |cell, letter| {
                            cell.flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(crate::theme::GRID_MARK_SIZE))
                                .line_height(relative(1.))
                                .text_color(rgb(crate::theme::GRID_MARK_TEXT))
                                .child(letter)
                        })
                        .cursor_pointer()
                        .hover(|el| el.bg(rgb(crate::theme::GRID_HOVER)))
                        .on_click(cx.listener(move |this, _, win, cx| {
                            this.cursor = (x, y);
                            this.keyboard.focus(win, cx);
                            this.mark_cursor(cx);
                        })),
                );
            }
            grid = grid.child(row)
        }
        grid = grid.child(grid_cursor(self.cursor));
        let controls = div()
            .flex()
            .flex_wrap()
            .gap(crate::theme::GAP_ROW)
            .child(
                control(&self.keys, "New outline", "New outline", cx).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.points.clear();
                        cx.notify();
                    },
                )),
            )
            .child(
                control(&self.keys, "Undo point", "Undo point", cx).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.points.pop();
                        cx.notify();
                    },
                )),
            )
            .child(
                control(&self.keys, "Load sample", "Load sample", cx).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.points = EXAMPLE.to_vec();
                        cx.notify();
                    },
                )),
            );
        let rotation = if rotated {
            "Use translation"
        } else {
            "Try quarter turns"
        };
        let magnification = if zoom {
            "View nine tiles"
        } else {
            "Inspect center seam"
        };
        let controls = controls
            .child(
                control(&self.keys, "rotation", rotation, cx).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.rotated = !this.rotated;
                        cx.notify();
                    },
                )),
            )
            .child(
                control(&self.keys, "magnification", magnification, cx).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.zoom = !this.zoom;
                        cx.notify();
                    },
                )),
            );
        let description = format!(
            "Your tile repeated around the center tile{}. {message}",
            if self.rotated {
                ", turned in quarter turns about the pivot"
            } else {
                ""
            }
        );
        let preview = picture("tile-preview", description)
            .flex_1()
            .min_w_0()
            .h(px(
                (f32::from(window.viewport_size().height) * 0.50).clamp(260., 680.)
            ))
            .bg(rgb(crate::theme::SURFACE))
            .overflow_hidden()
            .child(plot);
        self.keys.embedded_frame("tile-tool", &self.focus, None).size_full().bg(rgb(crate::theme::SURFACE)).text_color(rgb(crate::theme::TEXT_TILE)).p(crate::theme::WINDOW_PAD).flex().flex_col().gap(crate::theme::GAP_BLOCK)
            .child(heading("tile-title", 1, "Tile preview").font_family(crate::theme::DISPLAY_FAMILY).text_3xl())
            .child(words("tile-intro", "Choose grid points in boundary order. Move one square with an arrow key, or four with Shift and an arrow. Press Enter to add the point. The shaded square sets the repeat distance. The cross marks the center pivot."))
            .child(controls)
            .child(div().flex().items_start().gap(crate::theme::GAP_SECTION)
                .map(|row| if f32::from(window.viewport_size().width) / f32::from(window.rem_size()) < 45. {
                    row.flex_col().child(grid).child(preview.w_full().flex_none())
                } else {
                    row.child(grid.flex_none()).child(preview)
                }))
            // Announced as the cursor moves and points are added.
            .child(status("tile-status", format!("{} {message}", grid_words(self.cursor, self.points.len()))))
    }
}

#[cfg(test)]
mod tests {
    use super::{EXAMPLE, simple, translate, unmatched};
    #[test]
    fn exact_matches_and_mismatch() {
        assert!(simple(EXAMPLE));
        assert!(unmatched(EXAMPLE, false).is_empty());
        let mut split = EXAMPLE.to_vec();
        split.insert(1, (4, 0));
        assert!(unmatched(&split, false).is_empty());
        let mut broken = EXAMPLE.to_vec();
        broken[3] = (9, 4);
        assert!(!unmatched(&broken, false).is_empty());
        assert!(!simple(&[(0, 0), (8, 8), (0, 8), (8, 0)]));
        assert!(!simple(&[(0, 0), (4, 0), (2, 0), (8, 8)]));
    }
    /// Grid points are named from the shaded square and the pivot, as a drawer would point
    /// to them on squared paper, and never as a coordinate pair (I-craft-wording).
    #[test]
    fn grid_points_are_named_from_the_shaded_square() {
        use super::{grid_words, place};
        assert_eq!(place((4, 4)), "at the center pivot");
        assert_eq!(place((0, 0)), "at the top-left corner of the shaded square");
        assert_eq!(
            place((8, 8)),
            "at the bottom-right corner of the shaded square"
        );
        assert_eq!(
            place((3, 0)),
            "on the top edge of the shaded square, 3 points from its left corner"
        );
        assert_eq!(
            place((8, 2)),
            "on the right edge of the shaded square, 2 points down from its top corner"
        );
        assert_eq!(
            place((1, 6)),
            "inside the shaded square, 1 point right and 6 points down from its top-left corner"
        );
        assert_eq!(
            place((10, 4)),
            "outside the shaded square, 2 points beyond its right edge, 4 points down from its top edge"
        );
        assert_eq!(
            place((-1, 8)),
            "outside the shaded square, 1 point beyond its left edge, level with its bottom edge"
        );
        assert_eq!(
            place((5, -2)),
            "outside the shaded square, 2 points beyond its top edge, 5 points from its left edge"
        );
        assert_eq!(
            place((-2, 10)),
            "outside the shaded square, 2 points left and 2 points down from its bottom-left corner"
        );
        assert_eq!(
            grid_words((2, 4), 1),
            "Cursor inside the shaded square, 2 points right and 4 points down from its top-left corner. 1 boundary point marked."
        );
        // Every point the cursor can reach has its own name, so it can be found again on
        // paper, and no name is a coordinate pair.
        let mut names = std::collections::HashSet::new();
        for x in -2..=10 {
            for y in -2..=10 {
                let words = place((x, y));
                assert!(!words.contains(&format!("{x}, {y}")), "{words}");
                assert!(names.insert(words.clone()), "two points are both {words}");
            }
        }
    }
    #[test]
    fn rotated_copy_preserves_pivot_and_quarter_turns() {
        assert_eq!(translate((4, 4), 1, 0, true), (12, 4));
        assert_eq!(translate((8, 4), 1, 0, true), (12, 8));
        assert!(unmatched(&[(0, 0), (8, 0), (8, 8), (0, 8)], true).is_empty());
    }
}
