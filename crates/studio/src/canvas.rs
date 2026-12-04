//! One canvas toolkit for the tools and, later, the demonstration player.
//!
//! - [`Frame`] maps model coordinates to the screen at one uniform scale, and back.
//! - [`ImageFrame`] fits a raster into a panel, zooms about an anchor and carries an overlay.
//! - [`Layer`] holds finished paths with their bounds; [`PathCache`] keeps a layer between
//!   frames until its key changes, and [`Layer::hit`] hit-tests from the cached bounds.
//! - [`CachedBounds`] remembers where a canvas was laid out, so pointer events can be read in
//!   the same coordinates the paint used.
//! - [`ribbon_triangles`] builds a stroke whose width follows pressure from raw triangles.
//!
//! A ribbon's triangles are filled as one path under the non-zero rule, each wound the same
//! way, so where a sharp turn folds the inner edge back over itself the overlap is covered
//! once and does not darken, whether the colour is opaque or translucent.
use crate::theme::{Colour, rgb};
use gpui::{prelude::*, *};
use std::{cell::Cell, path::PathBuf, rc::Rc};

/// A point in model units: grid sites, survey map units or source-image pixels.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Coord {
    pub(crate) x: f64,
    pub(crate) y: f64,
}
impl Coord {
    pub(crate) fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
    pub(crate) fn distance(self, other: Self) -> f64 {
        (self.x - other.x).hypot(self.y - other.y)
    }
}

fn length(p: Pixels) -> f64 {
    f64::from(f32::from(p))
}

/// A uniform model-to-screen map: `screen = origin + model × scale`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    pub(crate) origin: Point<Pixels>,
    pub(crate) scale: f64,
}
impl Frame {
    /// Fit a model area of `size` inside `bounds`, with model point `center` at their center.
    pub(crate) fn centered(bounds: Bounds<Pixels>, center: Coord, size: Coord) -> Self {
        let w = length(bounds.size.width);
        let h = length(bounds.size.height);
        let scale = (w / size.x).min(h / size.y).max(0.001);
        Self {
            origin: point(
                bounds.center().x - px((center.x * scale) as f32),
                bounds.center().y - px((center.y * scale) as f32),
            ),
            scale,
        }
    }
    pub(crate) fn screen(self, p: impl Into<Coord>) -> Point<Pixels> {
        let p = p.into();
        point(
            self.origin.x + px((p.x * self.scale) as f32),
            self.origin.y + px((p.y * self.scale) as f32),
        )
    }
    pub(crate) fn model(self, p: Point<Pixels>) -> Coord {
        Coord::new(
            length(p.x - self.origin.x) / self.scale,
            length(p.y - self.origin.y) / self.scale,
        )
    }
}

/// Where an unmodified raster sits inside a panel, in panel-relative pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ImageFrame {
    pub(crate) origin: Coord,
    pub(crate) scale: f64,
}
impl ImageFrame {
    /// Fit `image` inside `panel`; at 2× keep `anchor` near the center without empty margins.
    pub(crate) fn fit(image: Coord, panel: Coord, zoom: bool, anchor: Coord) -> Self {
        let scale = (panel.x / image.x).min(panel.y / image.y) * if zoom { 2. } else { 1. };
        let offset = |length: f64, space: f64, anchor: f64| {
            let size = length * scale;
            if size <= space {
                (space - size) / 2.
            } else {
                (space / 2. - anchor * scale).clamp(space - size, 0.)
            }
        };
        Self {
            scale,
            origin: Coord::new(
                offset(image.x, panel.x, anchor.x),
                offset(image.y, panel.y, anchor.y),
            ),
        }
    }
    /// Source pixel to panel-relative pixel.
    pub(crate) fn view(self, p: Coord) -> Coord {
        Coord::new(
            self.origin.x + p.x * self.scale,
            self.origin.y + p.y * self.scale,
        )
    }
    /// Panel-relative pixel to source pixel.
    pub(crate) fn original(self, p: Coord) -> Coord {
        Coord::new(
            (p.x - self.origin.x) / self.scale,
            (p.y - self.origin.y) / self.scale,
        )
    }
    /// Source pixel to the screen, for a panel laid out at `panel`.
    pub(crate) fn screen(self, panel: Bounds<Pixels>, p: Coord) -> Point<Pixels> {
        let p = self.view(p);
        point(panel.left() + px(p.x as f32), panel.top() + px(p.y as f32))
    }
}

/// A fixed-size panel showing `image` placed by `frame`, ready for an [`overlay`] child.
pub(crate) fn image_stage(
    id: &'static str,
    image: PathBuf,
    dimensions: Coord,
    panel: Coord,
    frame: ImageFrame,
    background: Colour,
) -> Stateful<Div> {
    div()
        .id(id)
        .w(px(panel.x as f32))
        .h(px(panel.y as f32))
        .flex_shrink_0()
        .relative()
        .overflow_hidden()
        .bg(rgb(background))
        .cursor(CursorStyle::Crosshair)
        .child(
            img(image)
                .absolute()
                .left(px(frame.origin.x as f32))
                .top(px(frame.origin.y as f32))
                .w(px((dimensions.x * frame.scale) as f32))
                .h(px((dimensions.y * frame.scale) as f32))
                .object_fit(ObjectFit::Contain),
        )
}

/// The last laid-out bounds of a canvas, shared with the pointer handlers of its view.
#[derive(Clone, Default)]
pub(crate) struct CachedBounds(Rc<Cell<Option<Bounds<Pixels>>>>);
impl CachedBounds {
    pub(crate) fn record(&self, bounds: Bounds<Pixels>) {
        self.0.set(Some(bounds))
    }
    pub(crate) fn get(&self) -> Option<Bounds<Pixels>> {
        self.0.get()
    }
    /// A window position relative to the recorded origin, once the canvas has been laid out.
    pub(crate) fn offset(&self, p: Point<Pixels>) -> Option<Coord> {
        let b = self.get()?;
        Some(Coord::new(length(p.x - b.left()), length(p.y - b.top())))
    }
}

/// A canvas that records its bounds before painting, so hit-tests use the painted geometry.
pub(crate) fn tracked(
    bounds: CachedBounds,
    paint: impl FnOnce(Bounds<Pixels>, &mut Window) + 'static,
) -> Canvas<()> {
    canvas(
        move |b, _, _| bounds.record(b),
        move |b, _, window, _| paint(b, window),
    )
}

/// A tracked canvas laid over the whole of its parent, such as an [`image_stage`].
pub(crate) fn overlay(
    bounds: CachedBounds,
    paint: impl FnOnce(Bounds<Pixels>, &mut Window) + 'static,
) -> Canvas<()> {
    tracked(bounds, paint).absolute().inset_0()
}

fn outline(points: &[Point<Pixels>], closed: bool, width: Option<f32>) -> Option<Path> {
    let (&first, rest) = points.split_first()?;
    let mut path = match width {
        Some(width) => PathBuilder::stroke(px(width)),
        None => PathBuilder::fill(),
    };
    path.move_to(first);
    for &p in rest {
        path.line_to(p)
    }
    if closed {
        path.close()
    }
    path.build().ok()
}

/// Paint an open polyline straight away.
pub(crate) fn stroke(window: &mut Window, points: &[Point<Pixels>], color: Colour, width: f32) {
    if let Some(path) = outline(points, false, Some(width)) {
        window.paint_path(path, rgb(color))
    }
}

// Marks that differ by shape as well as colour (I-state-contrast): a ring for a start, a
// square for an end, filled dots for the learner's ticks and diagonal crosses for the other
// crossings. A dot shows whichever way the lines under it run, where an upright cross hid its
// arms along them. The keyboard cursor is a 3 px cross over a light halo.

/// An open ring of `radius` around `p`, 2 px wide.
pub(crate) fn ring(window: &mut Window, p: Point<Pixels>, radius: f32, color: Colour) {
    let at = |i: i32| {
        let a = i as f32 * std::f32::consts::TAU / 24.;
        p + point(px(radius * a.cos()), px(radius * a.sin()))
    };
    let points: Vec<_> = (0..=25).map(at).collect();
    stroke(window, &points, color, 2.)
}

/// A filled disc of `radius` around `p`.
pub(crate) fn dot(window: &mut Window, p: Point<Pixels>, radius: f32, color: Colour) {
    let points: Vec<_> = (0..24)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / 24.;
            p + point(px(radius * a.cos()), px(radius * a.sin()))
        })
        .collect();
    if let Some(path) = outline(&points, true, None) {
        window.paint_path(path, rgb(color))
    }
}

/// A square outline reaching `half` from `p` on each side, 2 px wide.
pub(crate) fn square(window: &mut Window, p: Point<Pixels>, half: f32, color: Colour) {
    let corner = |(x, y): (f32, f32)| p + point(px(x * half), px(y * half));
    let corners = [
        (-1., -1.),
        (1., -1.),
        (1., 1.),
        (-1., 1.),
        (-1., -1.),
        (1., -1.),
    ];
    stroke(window, &corners.map(corner), color, 2.)
}

/// An × reaching `size` from `p` along both diagonals, 2 px wide.
pub(crate) fn diagonal_cross(window: &mut Window, p: Point<Pixels>, size: f32, color: Colour) {
    let (a, b) = (point(px(size), px(size)), point(px(size), px(-size)));
    stroke(window, &[p - a, p + a], color, 2.);
    stroke(window, &[p - b, p + b], color, 2.);
}

/// The keyboard cursor: a [`CURSOR_STROKE`](crate::theme::CURSOR_STROKE) cross reaching `size`
/// from `p`, over a light halo, so it reads on any image or plan.
pub(crate) fn cursor_cross(window: &mut Window, p: Point<Pixels>, size: f32, color: Colour) {
    let width = crate::theme::CURSOR_STROKE;
    let halo = width + 2. * crate::theme::CURSOR_HALO_WIDTH;
    let strokes = [
        (halo, size + 1.5, crate::theme::FOCUS_HALO),
        (width, size, color),
    ];
    for (width, reach, color) in strokes {
        let across = point(px(reach), px(0.));
        let down = point(px(0.), px(reach));
        stroke(window, &[p - across, p + across], color, width);
        stroke(window, &[p - down, p + down], color, width);
    }
}

fn enclose(points: impl IntoIterator<Item = Point<Pixels>>, margin: f32) -> Option<Bounds<Pixels>> {
    let mut iter = points.into_iter();
    let first = iter.next()?;
    let (min, max) = iter.fold((first, first), |(min, max), p| (min.min(&p), max.max(&p)));
    let m = point(px(margin), px(margin));
    Some(Bounds::from_corners(min - m, max + m))
}

struct Finished {
    path: Path,
    /// Resolved when painted, so a kept layer follows a change of look.
    color: Colour,
    bounds: Bounds<Pixels>,
}

/// Finished paths in paint order, each with the bounds it covers.
#[derive(Default)]
pub(crate) struct Layer {
    items: Vec<Finished>,
}
impl Layer {
    fn push(&mut self, path: Option<Path>, color: Colour, bounds: Option<Bounds<Pixels>>) {
        if let (Some(path), Some(bounds)) = (path, bounds) {
            self.items.push(Finished {
                path,
                color,
                bounds,
            })
        }
    }
    /// A polyline, closed when `closed`. Its bounds allow for mitred corners.
    pub(crate) fn stroke(
        &mut self,
        points: &[Point<Pixels>],
        closed: bool,
        color: Colour,
        width: f32,
    ) {
        let bounds = enclose(points.iter().copied(), width * 2.);
        self.push(outline(points, closed, Some(width)), color, bounds)
    }
    pub(crate) fn fill(&mut self, points: &[Point<Pixels>], color: Colour) {
        let bounds = enclose(points.iter().copied(), 0.);
        self.push(outline(points, true, None), color, bounds)
    }
    /// A pressure-width ribbon; see [`ribbon_triangles`].
    #[allow(dead_code)] // For the demonstration player; shown by examples/canvas_specimen.rs.
    pub(crate) fn ribbon(
        &mut self,
        samples: &[Sample],
        min_width: f32,
        max_width: f32,
        color: Colour,
    ) {
        let triangles = ribbon_triangles(samples, min_width, max_width);
        let corners = triangles
            .iter()
            .flatten()
            .map(|&(x, y)| point(px(x), px(y)));
        let bounds = enclose(corners, 0.);
        self.push(triangle_path(&triangles), color, bounds)
    }
    pub(crate) fn paint(&self, window: &mut Window) {
        for item in &self.items {
            window.paint_path(item.path.clone(), rgb(item.color))
        }
    }
    #[allow(dead_code)] // Read by the demonstration player and its tests.
    pub(crate) fn len(&self) -> usize {
        self.items.len()
    }
    /// The topmost path whose cached bounds contain `p`.
    #[allow(dead_code)] // Pointer hit-testing for demonstrations and marking on a photo.
    pub(crate) fn hit(&self, p: Point<Pixels>) -> Option<usize> {
        self.items.iter().rposition(|item| item.bounds.contains(&p))
    }
    #[allow(dead_code)]
    pub(crate) fn bounds(&self, index: usize) -> Option<Bounds<Pixels>> {
        self.items.get(index).map(|item| item.bounds)
    }
}

/// A layer kept between frames: it is rebuilt only when its key changes.
pub(crate) struct PathCache<K> {
    key: Option<K>,
    layer: Layer,
}
impl<K> Default for PathCache<K> {
    fn default() -> Self {
        Self {
            key: None,
            layer: Layer::default(),
        }
    }
}
impl<K: PartialEq> PathCache<K> {
    /// The layer for `key`, built by `build` only when the key differs from the cached one.
    pub(crate) fn ensure(&mut self, key: K, build: impl FnOnce(&mut Layer)) -> &Layer {
        if self.key.as_ref() != Some(&key) {
            self.layer = Layer::default();
            build(&mut self.layer);
            self.key = Some(key);
        }
        &self.layer
    }
    pub(crate) fn paint(&mut self, window: &mut Window, key: K, build: impl FnOnce(&mut Layer)) {
        self.ensure(key, build).paint(window)
    }
}

/// A shared cache, so a view's paint closures can reuse it from frame to frame.
pub(crate) type SharedPaths<K> = Rc<std::cell::RefCell<PathCache<K>>>;

/// One recorded pencil position in screen pixels, with pressure from 0 to 1.
#[allow(dead_code)] // For the demonstration player; shown by examples/canvas_specimen.rs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Sample {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) pressure: f32,
}

#[allow(dead_code)]
pub(crate) type Triangle = [(f32, f32); 3];

/// Offsets this far beyond a half width are cut back, so a hairpin turn cannot spike.
#[allow(dead_code)]
const MITER_LIMIT: f32 = 2.;

/// Triangles covering a stroke through `samples` whose width runs from `min_width` at no
/// pressure to `max_width` at full pressure. Each interior sample is mitred, so the stroke
/// keeps its width measured square to both neighbouring segments. Ends are square: a stroke
/// tapers by its pressure, not by a cap. Repeated samples are skipped; fewer than two distinct
/// samples give no triangles.
#[allow(dead_code)]
pub(crate) fn ribbon_triangles(
    samples: &[Sample],
    min_width: f32,
    max_width: f32,
) -> Vec<Triangle> {
    let mut points: Vec<Sample> = Vec::with_capacity(samples.len());
    for s in samples {
        if points
            .last()
            .is_none_or(|p| (s.x - p.x).hypot(s.y - p.y) > 1e-3)
        {
            points.push(*s)
        }
    }
    if points.len() < 2 {
        return Vec::new();
    }
    let normal = |a: &Sample, b: &Sample| {
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let l = dx.hypot(dy);
        (-dy / l, dx / l)
    };
    let edges: Vec<_> = points
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let before = i.checked_sub(1).map(|j| normal(&points[j], p));
            let after = points.get(i + 1).map(|q| normal(p, q));
            let (n, reach) = match (before, after) {
                (Some(a), Some(b)) => {
                    let sum = (a.0 + b.0, a.1 + b.1);
                    let l = sum.0.hypot(sum.1);
                    if l < 1e-4 {
                        (a, 1.)
                    } else {
                        let n = (sum.0 / l, sum.1 / l);
                        (n, (1. / (n.0 * a.0 + n.1 * a.1)).min(MITER_LIMIT))
                    }
                }
                (Some(n), None) | (None, Some(n)) => (n, 1.),
                (None, None) => unreachable!("two or more samples"),
            };
            let half = (min_width + (max_width - min_width) * p.pressure.clamp(0., 1.)) / 2.;
            let d = half * reach;
            (
                (p.x + n.0 * d, p.y + n.1 * d),
                (p.x - n.0 * d, p.y - n.1 * d),
            )
        })
        .collect();
    edges
        .windows(2)
        .flat_map(|pair| {
            let ((l0, r0), (l1, r1)) = (pair[0], pair[1]);
            [[l0, r0, l1], [r0, r1, l1]]
        })
        .collect()
}

/// A GPUI path made directly from solid triangles; `None` when there are none.
#[allow(dead_code)]
pub(crate) fn triangle_path(triangles: &[Triangle]) -> Option<Path> {
    triangles.first()?;
    let at = |(x, y): (f32, f32)| point(px(x), px(y));
    // Each triangle is its own contour, all wound the same way, so under the non-zero rule
    // overlapping triangles add up rather than cancel: the path covers their union.
    let mut path = PathBuilder::fill().with_style(PathStyle::Fill(FillOptions {
        fill_rule: FillRule::NonZero,
    }));
    for &[a, b, c] in triangles {
        let clockwise = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0) >= 0.;
        let (b, c) = if clockwise { (b, c) } else { (c, b) };
        path.move_to(at(a));
        path.line_to(at(b));
        path.line_to(at(c));
        path.close();
    }
    path.build().ok()
}

#[cfg(test)]
mod tests {
    use super::{
        CachedBounds, Coord, Frame, ImageFrame, Layer, PathCache, Sample, Triangle,
        ribbon_triangles, triangle_path,
    };
    use gpui::{Bounds, point, px, size};

    /// A wave whose pressure swells from nothing to full and back.
    fn wave(length: f32, amplitude: f32, steps: usize) -> Vec<Sample> {
        (0..=steps)
            .map(|i| {
                let t = i as f32 / steps as f32;
                Sample {
                    x: length * t,
                    y: amplitude * (t * std::f32::consts::TAU).sin(),
                    pressure: (t * std::f32::consts::PI).sin(),
                }
            })
            .collect()
    }

    fn sample(x: f32, y: f32, pressure: f32) -> Sample {
        Sample { x, y, pressure }
    }
    fn area(t: &Triangle) -> f32 {
        let [(ax, ay), (bx, by), (cx, cy)] = *t;
        ((bx - ax) * (cy - ay) - (by - ay) * (cx - ax)) / 2.
    }
    fn inside(t: &Triangle, (qx, qy): (f32, f32)) -> bool {
        let side = |(ax, ay): (f32, f32), (bx, by): (f32, f32)| {
            (bx - ax) * (qy - ay) - (by - ay) * (qx - ax)
        };
        let s = [side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0])];
        s.iter().all(|v| *v >= -1e-3) || s.iter().all(|v| *v <= 1e-3)
    }

    #[test]
    fn ribbon_width_follows_pressure() {
        let line = [
            sample(0., 0., 0.),
            sample(10., 0., 0.5),
            sample(20., 0., 1.),
            sample(30., 0., 3.),
        ];
        let t = ribbon_triangles(&line, 2., 10.);
        assert_eq!(t.len(), 6, "two triangles per segment");
        // Left and right edge points of each sample are the first two corners of its quad.
        let widths: Vec<f32> = t
            .iter()
            .step_by(2)
            .map(|q| (q[0].1 - q[1].1).abs())
            .collect();
        assert_eq!(widths, [2., 6., 10.]);
        // The last sample's pressure is clamped to 1.
        assert_eq!((t[5][1].1 - t[5][2].1).abs(), 10.);
    }

    #[test]
    fn ribbon_covers_its_centerline_without_degenerate_triangles() {
        let wave = wave(300., 40., 48);
        let t = ribbon_triangles(&wave, 1., 12.);
        assert_eq!(t.len(), 2 * (wave.len() - 1));
        assert!(
            t.iter().all(|t| area(t).abs() > 1e-4),
            "every triangle has area"
        );
        for s in &wave[1..wave.len() - 1] {
            assert!(
                t.iter().any(|t| inside(t, (s.x, s.y))),
                "({}, {}) is covered",
                s.x,
                s.y
            );
        }
        assert!(triangle_path(&t).is_some());
    }

    #[test]
    fn ribbon_keeps_its_width_square_to_both_sides_of_a_corner() {
        let corner = [
            sample(0., 0., 1.),
            sample(10., 0., 1.),
            sample(10., 10., 1.),
        ];
        let t = ribbon_triangles(&corner, 4., 4.);
        // At the right-angle corner the offset reaches the diagonal at half width × √2.
        let (l, r) = (t[2][0], t[2][1]);
        assert!((l.0 - 8.).abs() < 1e-4 && (l.1 - 2.).abs() < 1e-4, "{l:?}");
        assert!((r.0 - 12.).abs() < 1e-4 && (r.1 + 2.).abs() < 1e-4, "{r:?}");
        // A hairpin is limited instead of spiking.
        let hairpin = [sample(0., 0., 1.), sample(10., 0., 1.), sample(0., 0.5, 1.)];
        for t in ribbon_triangles(&hairpin, 4., 4.) {
            for (x, y) in t {
                assert!(
                    (x - 10.).hypot(y) < 4.5 || x < 9.,
                    "({x}, {y}) stays near the stroke"
                );
            }
        }
    }

    #[test]
    fn ribbon_skips_repeats_and_needs_two_samples() {
        assert!(ribbon_triangles(&[], 1., 2.).is_empty());
        assert!(ribbon_triangles(&[sample(1., 1., 1.)], 1., 2.).is_empty());
        assert!(ribbon_triangles(&[sample(1., 1., 1.), sample(1., 1., 0.)], 1., 2.).is_empty());
        let repeated = [
            sample(0., 0., 1.),
            sample(0., 0., 1.),
            sample(5., 0., 1.),
            sample(5., 0., 1.),
        ];
        assert_eq!(ribbon_triangles(&repeated, 1., 2.).len(), 2);
        assert!(triangle_path(&[]).is_none());
    }

    #[test]
    fn layers_hit_test_from_cached_bounds_topmost_first() {
        let at = |x: f32, y: f32| point(px(x), px(y));
        let mut layer = Layer::default();
        layer.fill(
            &[at(0., 0.), at(100., 0.), at(100., 100.), at(0., 100.)],
            crate::theme::TEXT,
        );
        layer.ribbon(
            &[sample(20., 50., 1.), sample(80., 50., 1.)],
            0.,
            10.,
            crate::theme::TEXT,
        );
        layer.stroke(
            &[at(200., 0.), at(200., 50.)],
            false,
            crate::theme::TEXT,
            2.,
        );
        assert_eq!(layer.len(), 3);
        assert_eq!(
            layer.hit(at(50., 52.)),
            Some(1),
            "the ribbon is above the square"
        );
        assert_eq!(layer.hit(at(50., 90.)), Some(0));
        assert_eq!(
            layer.hit(at(203., 25.)),
            Some(2),
            "a thin stroke has slop for the pointer"
        );
        assert_eq!(layer.hit(at(150., 25.)), None);
        assert_eq!(
            layer.bounds(1),
            Some(Bounds::from_corners(at(20., 45.), at(80., 55.)))
        );
        // Nothing is added for an empty outline or a ribbon with no triangles.
        layer.stroke(&[], false, crate::theme::TEXT, 1.);
        layer.ribbon(&[sample(0., 0., 1.)], 1., 1., crate::theme::TEXT);
        assert_eq!(layer.len(), 3);
    }

    #[test]
    fn cached_paths_rebuild_only_when_their_key_changes() {
        let mut cache = PathCache::default();
        let mut builds = 0;
        let square = |layer: &mut Layer| {
            let at = |x: f32, y: f32| point(px(x), px(y));
            layer.fill(&[at(0., 0.), at(1., 0.), at(1., 1.)], crate::theme::TEXT)
        };
        for key in [1, 1, 1, 2, 2, 1] {
            cache.ensure(key, |layer| {
                builds += 1;
                square(layer)
            });
        }
        assert_eq!(builds, 3);
        assert_eq!(cache.ensure(1, |_| unreachable!()).len(), 1);
    }

    #[test]
    fn frames_round_trip_between_model_and_screen() {
        let bounds = Bounds::new(point(px(20.), px(40.)), size(px(720.), px(230.)));
        let frame = Frame::centered(bounds, Coord::new(390., 218.), Coord::new(720., 310.));
        let center = frame.screen(Coord::new(390., 218.)) - bounds.center();
        assert!(f32::from(center.x).abs() < 1e-3 && f32::from(center.y).abs() < 1e-3);
        let p = Coord::new(515., 100.);
        assert!(frame.model(frame.screen(p)).distance(p) < 1e-3);
        let image = ImageFrame::fit(
            Coord::new(800., 400.),
            Coord::new(400., 400.),
            false,
            Coord::default(),
        );
        assert_eq!((image.scale, image.origin), (0.5, Coord::new(0., 100.)));
        assert_eq!(
            image.screen(bounds, Coord::new(800., 400.)),
            point(px(420.), px(340.))
        );
        let tracked = CachedBounds::default();
        assert_eq!(tracked.offset(point(px(30.), px(50.))), None);
        tracked.record(bounds);
        assert_eq!(
            tracked.offset(point(px(30.), px(50.))),
            Some(Coord::new(10., 10.))
        );
    }
}
