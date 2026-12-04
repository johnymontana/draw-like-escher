//! Polylines: arc length, resampling, cutting, cropping, splitting where a line crosses or
//! turns back on itself, and the centre line of a filled ribbon.

/// A point in art units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct P {
    pub x: f64,
    pub y: f64,
}

impl P {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
    fn sub(self, o: P) -> P {
        P::new(self.x - o.x, self.y - o.y)
    }
    fn lerp(self, o: P, t: f64) -> P {
        P::new(self.x + (o.x - self.x) * t, self.y + (o.y - self.y) * t)
    }
    pub fn dist(self, o: P) -> f64 {
        (self.x - o.x).hypot(self.y - o.y)
    }
    fn norm(self) -> f64 {
        self.x.hypot(self.y)
    }
}

/// An axis-aligned rectangle: left, top, width, height.
#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub fn contains(&self, p: P) -> bool {
        p.x >= self.x && p.x <= self.x + self.w && p.y >= self.y && p.y <= self.y + self.h
    }
}

/// A centre line, optionally with a width at every point (for a filled ribbon).
#[derive(Clone, Debug, Default)]
pub struct Line {
    pub pts: Vec<P>,
    pub widths: Option<Vec<f64>>,
}

/// Running arc length at each point.
pub fn cumulative(pts: &[P]) -> Vec<f64> {
    let mut out = Vec::with_capacity(pts.len());
    let mut s = 0.;
    for (i, p) in pts.iter().enumerate() {
        if i > 0 {
            s += p.dist(pts[i - 1]);
        }
        out.push(s);
    }
    out
}

pub fn length(pts: &[P]) -> f64 {
    pts.windows(2).map(|w| w[0].dist(w[1])).sum()
}

/// Drop points that repeat the one before.
pub fn dedup(pts: &[P]) -> Vec<P> {
    let mut out: Vec<P> = Vec::with_capacity(pts.len());
    for &p in pts {
        if out.last().is_none_or(|q| q.dist(p) > 1e-6) {
            out.push(p);
        }
    }
    out
}

/// The point at arc length `s`, with the segment it lies on and the fraction along it.
fn locate(pts: &[P], cum: &[f64], s: f64) -> (usize, f64) {
    let n = pts.len();
    if s <= 0. || n < 2 {
        return (0, 0.);
    }
    let k = cum.partition_point(|&c| c <= s);
    if k >= n {
        return (n - 2, 1.);
    }
    let i = k - 1;
    let span = cum[i + 1] - cum[i];
    (i, if span > 0. { (s - cum[i]) / span } else { 0. })
}

fn point_at(pts: &[P], cum: &[f64], s: f64) -> P {
    if pts.len() < 2 {
        return pts[0];
    }
    let (i, t) = locate(pts, cum, s);
    pts[i].lerp(pts[i + 1], t)
}

impl Line {
    pub fn new(pts: Vec<P>) -> Self {
        Self { pts, widths: None }
    }

    pub fn length(&self) -> f64 {
        length(&self.pts)
    }

    pub fn reversed(&self) -> Self {
        let mut pts = self.pts.clone();
        pts.reverse();
        let widths = self.widths.clone().map(|mut w| {
            w.reverse();
            w
        });
        Self { pts, widths }
    }

    /// The line sampled at the given arc lengths, which must be ascending.
    pub fn resample(&self, positions: &[f64]) -> Self {
        let cum = cumulative(&self.pts);
        let mut pts = Vec::with_capacity(positions.len());
        let mut widths = self
            .widths
            .as_ref()
            .map(|_| Vec::with_capacity(positions.len()));
        for &s in positions {
            if self.pts.len() < 2 {
                pts.push(self.pts[0]);
                if let (Some(out), Some(w)) = (widths.as_mut(), &self.widths) {
                    out.push(w[0]);
                }
                continue;
            }
            let (i, t) = locate(&self.pts, &cum, s);
            pts.push(self.pts[i].lerp(self.pts[i + 1], t));
            if let (Some(out), Some(w)) = (widths.as_mut(), &self.widths) {
                out.push(w[i] + (w[i + 1] - w[i]) * t);
            }
        }
        Self { pts, widths }
    }

    /// The line resampled about every `step` units, keeping its ends.
    pub fn densify(&self, step: f64) -> Self {
        let len = self.length();
        let n = ((len / step).ceil() as usize).max(1);
        let positions: Vec<f64> = (0..=n).map(|k| len * k as f64 / n as f64).collect();
        self.resample(&positions)
    }

    /// The line cut into pieces at the given fractions of its length (each between 0 and 1).
    pub fn cut(&self, fractions: &[f64]) -> Vec<Self> {
        let len = self.length();
        let mut marks: Vec<f64> = fractions
            .iter()
            .map(|f| f.clamp(0., 1.) * len)
            .filter(|&s| s > 1e-6 && s < len - 1e-6)
            .collect();
        marks.sort_by(f64::total_cmp);
        marks.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
        if marks.is_empty() {
            return vec![self.clone()];
        }
        let cum = cumulative(&self.pts);
        let mut bounds = vec![0.];
        bounds.extend(marks);
        bounds.push(len);
        bounds
            .windows(2)
            .map(|w| {
                // Keep the original vertices between the cut points, so corners stay sharp.
                let mut positions = vec![w[0]];
                positions.extend(cum.iter().copied().filter(|&c| c > w[0] && c < w[1]));
                positions.push(w[1]);
                self.resample(&positions)
            })
            .collect()
    }

    /// The runs of the line that lie inside `rect`, found on a half-unit resampling.
    pub fn crop(&self, rect: Rect) -> Vec<Self> {
        let dense = self.densify(0.5);
        let mut out = Vec::new();
        let mut run = Line {
            pts: Vec::new(),
            widths: dense.widths.as_ref().map(|_| Vec::new()),
        };
        for (i, &p) in dense.pts.iter().enumerate() {
            if rect.contains(p) {
                run.pts.push(p);
                if let (Some(out), Some(w)) = (run.widths.as_mut(), &dense.widths) {
                    out.push(w[i]);
                }
            } else if !run.pts.is_empty() {
                out.push(std::mem::replace(
                    &mut run,
                    Line {
                        pts: Vec::new(),
                        widths: dense.widths.as_ref().map(|_| Vec::new()),
                    },
                ));
            }
        }
        if !run.pts.is_empty() {
            out.push(run);
        }
        out.retain(|l| l.pts.len() >= 2);
        out
    }
}

/// Whether segments `a`-`b` and `c`-`d` cross at a point inside both (touching ends does not
/// count, so consecutive segments and a loop closing on its start are not crossings).
fn crosses(a: P, b: P, c: P, d: P) -> bool {
    let r = b.sub(a);
    let s = d.sub(c);
    let denom = r.x * s.y - r.y * s.x;
    if denom.abs() < 1e-12 {
        // Parallel. Collinear overlap is a retrace, which the turn test finds.
        return false;
    }
    let q = c.sub(a);
    let t = (q.x * s.y - q.y * s.x) / denom;
    let u = (q.x * r.y - q.y * r.x) / denom;
    let eps = 1e-6;
    t > eps && t < 1. - eps && u > eps && u < 1. - eps
}

/// Turning angle in degrees between the line's direction before `pts[i]` and after it, each
/// read from the stretch between `window / 2` and `window` away along the line, so a hairpin
/// drawn as many short segments round a tight bend still reads as one turn.
fn turn_at(pts: &[P], cum: &[f64], i: usize, window: f64) -> f64 {
    let s = cum[i];
    let a = point_at(pts, cum, s - window / 2.).sub(point_at(pts, cum, s - window));
    let b = point_at(pts, cum, s + window).sub(point_at(pts, cum, s + window / 2.));
    let (na, nb) = (a.norm(), b.norm());
    if na < 1e-9 || nb < 1e-9 {
        return 0.;
    }
    let cos = ((a.x * b.x + a.y * b.y) / (na * nb)).clamp(-1., 1.);
    cos.acos().to_degrees()
}

/// Turns sharper than this are a retrace: the pencil goes back along its own track.
pub const RETRACE_DEGREES: f64 = 150.;

/// Split a polyline into marks a pencil can draw as single strokes: one that turns back on its
/// own track by more than [`RETRACE_DEGREES`] is split at the turn, and one that crosses itself
/// is split where the crossing segment starts (ADR-lesson-format-2, Outcome: such strokes are
/// authored as separate strokes, because one path never darkens where it overlaps itself).
pub fn split_marks(pts: &[P], window: f64) -> Vec<Vec<P>> {
    let pts = dedup(pts);
    if pts.len() < 2 {
        return Vec::new();
    }
    // Turn-backs: of each run of vertices sharper than the limit, split at the run's middle.
    let cum = cumulative(&pts);
    let total = *cum.last().unwrap();
    let mut cuts = Vec::new();
    let mut run: Vec<usize> = Vec::new();
    let mut close = |run: &mut Vec<usize>| {
        if let (Some(&a), Some(&b)) = (run.first(), run.last()) {
            let mid = (cum[a] + cum[b]) / 2.;
            let k = *run
                .iter()
                .min_by(|&&x, &&y| (cum[x] - mid).abs().total_cmp(&(cum[y] - mid).abs()))
                .unwrap();
            cuts.push(k);
        }
        run.clear();
    };
    for i in 1..pts.len() - 1 {
        let near_end = cum[i] < window * 0.5 || total - cum[i] < window * 0.5;
        if !near_end && turn_at(&pts, &cum, i, window) > RETRACE_DEGREES {
            run.push(i);
        } else {
            close(&mut run);
        }
    }
    close(&mut run);
    // A sharp vertex followed within the window by another: keep the first only.
    let mut kept: Vec<usize> = Vec::new();
    for k in cuts {
        if kept.last().is_none_or(|&j| cum[k] - cum[j] >= window) {
            kept.push(k);
        }
    }
    let mut pieces = Vec::new();
    let mut from = 0;
    for &k in &kept {
        pieces.push(pts[from..=k].to_vec());
        from = k;
    }
    pieces.push(pts[from..].to_vec());

    // Self-crossings: start a new piece at any segment that crosses an earlier one of its piece.
    let mut out = Vec::new();
    for piece in pieces {
        let mut current: Vec<P> = vec![piece[0]];
        for w in piece.windows(2) {
            let (a, b) = (w[0], w[1]);
            let n = current.len();
            // Segments of the current piece, except the one ending at `a`.
            let hit = n >= 3 && (0..n - 2).any(|j| crosses(current[j], current[j + 1], a, b));
            if hit {
                out.push(std::mem::replace(&mut current, vec![a]));
            }
            current.push(b);
        }
        out.push(current);
    }
    out.retain(|p| p.len() >= 2 && length(p) > 1e-6);
    out
}

/// Evenly spaced points along a closed outline (the closing segment included).
fn ring(outline: &[P], count: usize) -> Vec<P> {
    let mut closed = dedup(outline);
    if closed.len() >= 2 && closed[0].dist(*closed.last().unwrap()) > 1e-6 {
        closed.push(closed[0]);
    }
    let line = Line::new(closed);
    let len = line.length();
    let positions: Vec<f64> = (0..count).map(|k| len * k as f64 / count as f64).collect();
    line.resample(&positions).pts
}

/// The centre line of a filled shape that reads as one broad mark, such as a drawn taper:
/// the outline is split at its two farthest-apart points, the halves are paired by length,
/// and the centre runs between them with the local width. The wider end comes first, as a
/// pencil lands firm and lifts off. Returns `None` for a shape that is not long and narrow.
pub fn ribbon(outline: &[P]) -> Option<Line> {
    let perimeter = {
        let mut o = dedup(outline);
        if o.len() >= 2 {
            o.push(o[0]);
        }
        length(&o)
    };
    if perimeter < 4. {
        return None;
    }
    let m = ((perimeter / 1.5) as usize).clamp(64, 1600);
    let pts = ring(outline, m);
    let (mut bi, mut bj, mut bd) = (0, 0, -1.);
    for i in 0..m {
        for j in i + 1..m {
            let d = pts[i].dist(pts[j]);
            if d > bd {
                (bi, bj, bd) = (i, j, d);
            }
        }
    }
    let first: Vec<P> = pts[bi..=bj].to_vec();
    let mut second: Vec<P> = pts[bj..].iter().chain(&pts[..=bi]).copied().collect();
    second.reverse();
    let (l1, l2) = (length(&first), length(&second));
    if l1.min(l2) <= 0. || l1.max(l2) / l1.min(l2) > 1.6 {
        return None;
    }
    let n = ((l1.max(l2) / 1.5) as usize).clamp(16, 800);
    let at = |line: &[P], len: f64| {
        let positions: Vec<f64> = (0..n).map(|k| len * k as f64 / (n - 1) as f64).collect();
        Line::new(line.to_vec()).resample(&positions).pts
    };
    let (a, b) = (at(&first, l1), at(&second, l2));
    let centre: Vec<P> = a.iter().zip(&b).map(|(p, q)| p.lerp(*q, 0.5)).collect();
    let widths: Vec<f64> = a.iter().zip(&b).map(|(p, q)| p.dist(*q)).collect();
    let widest = widths.iter().copied().fold(0., f64::max);
    let centre_len = length(&centre);
    if centre_len <= 0. || widest > 0.4 * centre_len {
        return None;
    }
    let mut widths = widths;
    round_caps(&centre, &mut widths);
    let line = Line {
        pts: centre,
        widths: Some(widths),
    };
    // Land on the wider end.
    let w = line.widths.as_ref().unwrap();
    let k = (n / 6).max(1);
    let head: f64 = w[..k].iter().sum();
    let tail: f64 = w[n - k..].iter().sum();
    Some(if tail > head { line.reversed() } else { line })
}

/// The outline of a blunt end closes to a point over its round cap, about half the end's
/// width. A pencil lands there at full width, so the widths inside each blunt cap are held at
/// the width just beyond it; a fine tip, whose cap is tiny, keeps its taper to nothing.
fn round_caps(centre: &[P], widths: &mut [f64]) {
    let n = widths.len();
    let cum = cumulative(centre);
    let total = *cum.last().unwrap_or(&0.);
    let span = (n / 7).max(1);
    for head in [true, false] {
        let idx: Vec<usize> = if head {
            (0..n).collect()
        } else {
            (0..n).rev().collect()
        };
        let end_width = idx[..span].iter().map(|&i| widths[i]).fold(0., f64::max);
        let cap = 0.5 * end_width;
        if cap < 1. || cap > 0.25 * total {
            continue;
        }
        let from = |i: usize| if head { cum[i] } else { total - cum[i] };
        let Some(&edge) = idx.iter().find(|&&i| from(i) >= cap) else {
            continue;
        };
        let hold = widths[edge];
        for &i in idx.iter().take_while(|&&i| from(i) < cap) {
            widths[i] = widths[i].max(hold);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pts(v: &[(f64, f64)]) -> Vec<P> {
        v.iter().map(|&(x, y)| P::new(x, y)).collect()
    }

    #[test]
    fn a_straight_line_stays_whole() {
        let marks = split_marks(&pts(&[(0., 0.), (50., 0.), (100., 0.)]), 4.);
        assert_eq!(marks.len(), 1);
    }

    #[test]
    fn a_corner_that_does_not_overlap_stays_whole() {
        let marks = split_marks(&pts(&[(0., 0.), (100., 0.), (100., 100.), (0., 100.)]), 4.);
        assert_eq!(marks.len(), 1);
    }

    #[test]
    fn a_closed_square_is_not_a_crossing() {
        let square = pts(&[(0., 0.), (100., 0.), (100., 100.), (0., 100.), (0., 0.)]);
        assert_eq!(split_marks(&square, 4.).len(), 1);
    }

    #[test]
    fn a_hairpin_splits_at_the_turn() {
        let hairpin = pts(&[(0., 0.), (100., 0.), (2., 3.)]);
        let marks = split_marks(&hairpin, 4.);
        assert_eq!(marks.len(), 2, "{marks:?}");
        assert_eq!(marks[0].last(), Some(&P::new(100., 0.)));
        assert_eq!(marks[1][0], P::new(100., 0.));
    }

    #[test]
    fn a_hairpin_drawn_as_a_curve_splits_once() {
        // A line 2 wide goes out along y = 0, round a bend of radius 1 and back along y = 2,
        // over its own track.
        let mut v: Vec<P> = (0..=50).map(|i| P::new(i as f64 * 2., 0.)).collect();
        for k in 1..12 {
            let a = -std::f64::consts::FRAC_PI_2 + std::f64::consts::PI * k as f64 / 12.;
            v.push(P::new(100. + a.cos(), 1. + a.sin()));
        }
        v.extend((0..=50).rev().map(|i| P::new(i as f64 * 2., 2.)));
        assert_eq!(split_marks(&v, 4.).len(), 2);
    }

    #[test]
    fn a_figure_of_eight_splits_where_it_crosses() {
        let eight = pts(&[(0., 0.), (100., 100.), (100., 0.), (0., 100.)]);
        let marks = split_marks(&eight, 4.);
        assert_eq!(marks.len(), 2, "{marks:?}");
        for m in &marks {
            assert_eq!(split_marks(m, 4.).len(), 1, "each piece is drawable: {m:?}");
        }
    }

    #[test]
    fn a_tapered_outline_yields_a_centre_line_landing_wide() {
        // A wedge 200 long, 10 wide at x = 0 and closing to a point at x = 200.
        let wedge = pts(&[(0., -5.), (200., 0.), (0., 5.), (0., -5.)]);
        let line = ribbon(&wedge).expect("a wedge is a ribbon");
        let w = line.widths.as_ref().unwrap();
        assert!(
            line.pts[0].x < 10.,
            "starts at the wide end: {:?}",
            line.pts[0]
        );
        assert!(w[0] > 8., "wide at the start: {}", w[0]);
        assert!(
            *w.last().unwrap() < 1.,
            "fine at the tip: {}",
            w.last().unwrap()
        );
        assert!((line.length() - 200.).abs() < 10.);
    }

    #[test]
    fn a_round_blob_is_not_a_ribbon() {
        let circle: Vec<P> = (0..64)
            .map(|k| {
                let a = std::f64::consts::TAU * k as f64 / 64.;
                P::new(50. * a.cos(), 50. * a.sin())
            })
            .collect();
        assert!(ribbon(&circle).is_none());
    }

    #[test]
    fn cut_and_crop() {
        let line = Line::new(pts(&[(0., 0.), (100., 0.)]));
        let parts = line.cut(&[0.25, 0.5]);
        assert_eq!(parts.len(), 3);
        assert!((parts[0].length() - 25.).abs() < 1e-6);
        let inside = line.crop(Rect {
            x: 10.,
            y: -1.,
            w: 30.,
            h: 2.,
        });
        assert_eq!(inside.len(), 1);
        assert!((inside[0].length() - 30.).abs() < 1.);
    }
}
