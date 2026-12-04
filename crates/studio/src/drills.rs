//! Five-minute warm-up drill sheets: randomised dot pairs for ghosted lines, ellipses in boxes,
//! hatch boxes at set angles and pressure ladders, printed through the offline HTML export.
//!
//! Every mark is placed in millimetres inside SVG drawings whose size is given in millimetres,
//! so a sheet printed at 100% has the same dimensions on Letter and A4. The whole sheet fits
//! inside the smaller printable area of the two (Letter's height, A4's width). A sheet is a
//! pure function of its seed, which is printed on it, so the same seed always draws the same
//! sheet and two seeds give two different sheets.
use crate::printing::escape_html;
use std::f64::consts::PI;

/// Printable width of every drawing on the sheet, in millimetres.
const WIDTH: f64 = 180.;

/// Angles offered for the hatch boxes, in degrees counter-clockwise from horizontal.
const HATCH_ANGLES: [u16; 8] = [0, 30, 45, 60, 90, 120, 135, 150];

/// SplitMix64: small, fast and the same on every platform, so a seed means one sheet everywhere.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number in `[low, high)`.
    fn range(&mut self, low: f64, high: f64) -> f64 {
        low + (self.next() >> 11) as f64 / (1u64 << 53) as f64 * (high - low)
    }

    /// A whole number in `[low, high]`.
    fn int(&mut self, low: usize, high: usize) -> usize {
        low + (self.next() % (high - low + 1) as u64) as usize
    }
}

type Point = (f64, f64);

/// One generated sheet. Every field follows from `seed`.
#[derive(Debug, PartialEq)]
pub(crate) struct DrillSheet {
    pub seed: u32,
    /// Start and end dots of each ghosted line.
    lines: Vec<(Point, Point)>,
    /// Width and height of each ellipse box.
    boxes: Vec<(f64, f64)>,
    /// Hatching angle of each box, in degrees.
    angles: Vec<u16>,
    /// Cell count of each pressure ladder, and whether it runs light to dark.
    ladders: Vec<(usize, bool)>,
}

/// Ghosted lines: eight dot pairs, one in each cell of a 4 by 2 grid.
const LINE_COLUMNS: usize = 4;
const LINE_ROWS: usize = 2;
const LINE_HEIGHT: f64 = 52.;
/// Ellipses: five boxes in a row.
const ELLIPSES: usize = 5;
const ELLIPSE_HEIGHT: f64 = 34.;
/// Hatching: four boxes in a row, each with its angle above it.
const HATCHES: usize = 4;
const HATCH_HEIGHT: f64 = 40.;
const HATCH_BOX: (f64, f64) = (36., 26.);
/// Pressure ladders: two rows of cells.
const LADDERS: usize = 2;
const LADDER_HEIGHT: f64 = 40.;
const LADDER_CELL: (f64, f64) = (17., 11.);

impl DrillSheet {
    pub(crate) fn new(seed: u32) -> Self {
        let mut rng = Rng(u64::from(seed) ^ 0x5eed_d811_5000_0000);
        let (cell_w, cell_h) = (WIDTH / LINE_COLUMNS as f64, LINE_HEIGHT / LINE_ROWS as f64);
        let inset = 3.;
        let lines = (0..LINE_COLUMNS * LINE_ROWS)
            .map(|i| {
                let centre = (
                    (i % LINE_COLUMNS) as f64 * cell_w + cell_w / 2.,
                    (i / LINE_COLUMNS) as f64 * cell_h + cell_h / 2.,
                );
                let angle = rng.range(0., PI);
                let (dx, dy) = (angle.cos(), -angle.sin());
                // As long as the cell allows in this direction, but never shorter than it can be.
                let room = (cell_w / 2. - inset) / dx.abs().max(1e-9);
                let room = room.min((cell_h / 2. - inset) / dy.abs().max(1e-9));
                let half = rng.range(0.75, 1.) * room;
                // Draw left to right half the time, right to left the other half.
                let sign = if rng.next().is_multiple_of(2) {
                    1.
                } else {
                    -1.
                };
                let a = (centre.0 - sign * dx * half, centre.1 - sign * dy * half);
                let b = (centre.0 + sign * dx * half, centre.1 + sign * dy * half);
                (a, b)
            })
            .collect();
        let boxes = (0..ELLIPSES)
            .map(|_| {
                let width = rng.range(20., 31.);
                let height = rng.range(7., ELLIPSE_HEIGHT - 6.);
                (width, height)
            })
            .collect();
        // A fresh shuffle of the angle list; the first few become the boxes.
        let mut angles = HATCH_ANGLES.to_vec();
        for i in (1..angles.len()).rev() {
            angles.swap(i, rng.int(0, i));
        }
        angles.truncate(HATCHES);
        let ladders = (0..LADDERS)
            .map(|_| (rng.int(5, 8), rng.next().is_multiple_of(2)))
            .collect();
        Self {
            seed,
            lines,
            boxes,
            angles,
            ladders,
        }
    }

    /// A seed from the clock, so each print is a new sheet.
    pub(crate) fn fresh() -> Self {
        // Microseconds: some clocks report whole microseconds, which would leave the last
        // three digits of a nanosecond count at zero.
        let micros = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_micros())
            .unwrap_or_default();
        Self::new((micros % 10_000_000) as u32)
    }

    pub(crate) fn title(&self) -> String {
        format!("Warm-up drill sheet {}", self.seed)
    }

    /// The sheet's HTML body; `crate::printing::drill_document` wraps it.
    pub(crate) fn body(&self) -> String {
        let mut body = format!(
            "<main class=\"drill\"><h1>Warm-up drill sheet</h1><p class=\"meta\">Drawing Studio · Five minutes · Sheet {} · Print at 100% (actual size) on Letter or A4 paper</p>",
            self.seed
        );
        body.push_str(&section(
            "1 · Ghosted lines · 90 seconds",
            "For each pair, ghost the stroke three times just above the paper, from the filled dot to the open dot. Then draw it in one pass.",
            &format!("{} dot pairs", self.lines.len()),
            LINE_HEIGHT,
            &self.lines_svg(),
        ));
        body.push_str(&section(
            "2 · Ellipses in boxes · 60 seconds",
            "Touch each box side once. Go round twice without stopping. For a pointed end, revisit Foundations → Ellipses with round ends → Ghost the path.",
            &format!("{} boxes of different proportions", self.boxes.len()),
            ELLIPSE_HEIGHT,
            &self.ellipses_svg(),
        ));
        body.push_str(&section(
            "3 · Hatching at set angles · 90 seconds",
            "Fill each box with parallel strokes at the angle shown above it. Keep the spacing even and lift the pencil after each stroke.",
            &format!(
                "Hatch boxes at {}",
                self.angles
                    .iter()
                    .map(|a| format!("{a} degrees"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            HATCH_HEIGHT,
            &self.hatch_svg(),
        ));
        body.push_str(&section(
            "4 · Pressure ladders · 60 seconds",
            "Shade each cell one step darker than the one before, starting from the end marked lightest. Change only how hard you press.",
            &format!(
                "Ladders of {} cells",
                self.ladders
                    .iter()
                    .map(|(n, _)| n.to_string())
                    .collect::<Vec<_>>()
                    .join(" and ")
            ),
            LADDER_HEIGHT,
            &self.ladders_svg(),
        ));
        body.push_str("<p class=\"meta\">Done in about five minutes. Date ____________</p></main>");
        body
    }

    fn lines_svg(&self) -> String {
        let mut svg = String::new();
        // Both dots of a pair carry its number, so the pairs read apart at a glance.
        for (n, (a, b)) in self.lines.iter().enumerate() {
            svg.push_str(&format!(
                "<circle class=\"start\" cx=\"{:.1}\" cy=\"{:.1}\" r=\"1.3\"/><circle class=\"end\" cx=\"{:.1}\" cy=\"{:.1}\" r=\"1.3\"/>",
                a.0, a.1, b.0, b.1
            ));
            for (x, y) in [a, b] {
                svg.push_str(&format!(
                    "<text class=\"number\" x=\"{:.1}\" y=\"{:.1}\">{}</text>",
                    x + 2.,
                    y - 1.6,
                    n + 1
                ));
            }
        }
        svg
    }

    fn ellipses_svg(&self) -> String {
        let slot = WIDTH / ELLIPSES as f64;
        let mut svg = String::new();
        for (i, (w, h)) in self.boxes.iter().enumerate() {
            let (cx, cy) = (slot * i as f64 + slot / 2., ELLIPSE_HEIGHT / 2.);
            let (x, y) = (cx - w / 2., cy - h / 2.);
            svg.push_str(&format!(
                "<rect class=\"guide\" x=\"{x:.1}\" y=\"{y:.1}\" width=\"{w:.1}\" height=\"{h:.1}\"/>"
            ));
            // A short tick outside each side, where the ellipse should touch it.
            for (x1, y1, x2, y2) in [
                (cx, y - 2.5, cx, y),
                (cx, y + h, cx, y + h + 2.5),
                (x - 2.5, cy, x, cy),
                (x + w, cy, x + w + 2.5, cy),
            ] {
                svg.push_str(&format!(
                    "<line class=\"tick\" x1=\"{x1:.1}\" y1=\"{y1:.1}\" x2=\"{x2:.1}\" y2=\"{y2:.1}\"/>"
                ));
            }
        }
        svg
    }

    fn hatch_svg(&self) -> String {
        let slot = WIDTH / HATCHES as f64;
        let (w, h) = HATCH_BOX;
        let mut svg = String::new();
        for (i, angle) in self.angles.iter().enumerate() {
            let x = slot * i as f64 + (slot - w) / 2.;
            let y = HATCH_HEIGHT - h - 1.;
            svg.push_str(&format!(
                "<text class=\"label\" x=\"{x:.1}\" y=\"6\">{angle}°</text><rect class=\"guide\" x=\"{x:.1}\" y=\"{y:.1}\" width=\"{w:.1}\" height=\"{h:.1}\"/>"
            ));
            // A sample stroke at the angle, centred beside the label.
            let rad = f64::from(*angle).to_radians();
            let (cx, cy, half) = (x + w - 7., 5., 5.);
            let (dx, dy) = (rad.cos() * half, -rad.sin() * half);
            svg.push_str(&format!(
                "<line class=\"sample\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\"/>",
                cx - dx,
                cy - dy,
                cx + dx,
                cy + dy
            ));
        }
        svg
    }

    fn ladders_svg(&self) -> String {
        let (cw, ch) = LADDER_CELL;
        let mut svg = String::new();
        for (row, (cells, light_first)) in self.ladders.iter().enumerate() {
            let width = cw * *cells as f64;
            let x0 = (WIDTH - width) / 2.;
            let y = 6. + row as f64 * (LADDER_HEIGHT / 2.);
            for c in 0..*cells {
                svg.push_str(&format!(
                    "<rect class=\"guide\" x=\"{:.1}\" y=\"{y:.1}\" width=\"{cw:.1}\" height=\"{ch:.1}\"/>",
                    x0 + cw * c as f64
                ));
            }
            let (left, right) = if *light_first {
                ("lightest", "darkest")
            } else {
                ("darkest", "lightest")
            };
            let label_y = y + ch / 2. + 1.2;
            svg.push_str(&format!(
                "<text class=\"label end-left\" x=\"{:.1}\" y=\"{label_y:.1}\">{left}</text><text class=\"label\" x=\"{:.1}\" y=\"{label_y:.1}\">{right}</text>",
                x0 - 2.,
                x0 + width + 2.
            ));
        }
        svg
    }
}

/// One drill: heading, instruction and a drawing `height` millimetres tall across the sheet.
fn section(heading: &str, how: &str, description: &str, height: f64, marks: &str) -> String {
    format!(
        "<section><h2>{}</h2><p class=\"how\">{}</p><svg role=\"img\" aria-label=\"{}\" width=\"{WIDTH}mm\" height=\"{height}mm\" viewBox=\"0 0 {WIDTH} {height}\">{marks}</svg></section>",
        escape_html(heading),
        escape_html(how),
        escape_html(description)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_seed_reproduces_its_sheet_and_seeds_differ() {
        assert_eq!(DrillSheet::new(4821), DrillSheet::new(4821));
        assert_eq!(DrillSheet::new(4821).body(), DrillSheet::new(4821).body());
        assert_ne!(DrillSheet::new(4821).body(), DrillSheet::new(4822).body());
        // Across many seeds every sheet is different from the one before.
        for seed in 0..200 {
            assert_ne!(DrillSheet::new(seed), DrillSheet::new(seed + 1));
        }
        assert!(DrillSheet::new(77).body().contains("Sheet 77 "));
    }

    #[test]
    fn every_mark_stays_inside_its_drawing() {
        for seed in 0..500 {
            let sheet = DrillSheet::new(seed);
            assert_eq!(sheet.lines.len(), LINE_COLUMNS * LINE_ROWS);
            for (a, b) in &sheet.lines {
                for (x, y) in [a, b] {
                    assert!((1.3..=WIDTH - 1.3).contains(x), "{seed}: x {x}");
                    assert!((1.3..=LINE_HEIGHT - 1.3).contains(y), "{seed}: y {y}");
                }
                let length = ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
                assert!(
                    length >= 14.,
                    "{seed}: a {length} mm line is too short to ghost"
                );
            }
            for (w, h) in &sheet.boxes {
                assert!(*w + 5. <= WIDTH / ELLIPSES as f64 && *h + 5. <= ELLIPSE_HEIGHT);
            }
            let mut angles = sheet.angles.clone();
            angles.sort();
            angles.dedup();
            assert_eq!(angles.len(), HATCHES, "{seed}: hatch angles repeat");
            for (cells, _) in &sheet.ladders {
                assert!((5..=8).contains(cells));
                // Room for the end labels beside the longest ladder.
                assert!(LADDER_CELL.0 * *cells as f64 + 2. * 18. <= WIDTH);
            }
        }
    }

    #[test]
    fn the_sheet_fits_letter_and_a4_at_actual_size() {
        // Letter is 279.4 mm tall and A4 is 210 mm wide; the print sheet's margins are 12 mm.
        // About 60 mm remains for the title, four headings and four instructions.
        const {
            assert!(WIDTH <= 210. - 2. * 12.);
            let drawings = LINE_HEIGHT + ELLIPSE_HEIGHT + HATCH_HEIGHT + LADDER_HEIGHT;
            assert!(drawings + 60. <= 279.4 - 2. * 12.);
        }
        let body = DrillSheet::new(1).body();
        assert_eq!(body.matches("<svg").count(), 4);
        assert!(body.contains("width=\"180mm\""));
    }
}
