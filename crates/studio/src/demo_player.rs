//! Technique demonstrations (I-demo-player): recorded pencil strokes drawn on a plate under the
//! learner's control, and photographed still sequences stepped with the same controls.
//!
//! [`TechniqueDemo`] is a view of its own. The lesson mounts it and gives it a width with
//! [`TechniqueDemo::fit`]; nothing else is shared. It owns a playhead in milliseconds and asks
//! for animation frames only while playing, so only this view is notified while a demonstration
//! moves. Nothing plays until the learner asks, and nothing repeats unless they turn repeat on.
//!
//! Under the reduced-motion setting, or when the learner chooses stills, the plate shows the
//! demonstration's declared stills, each with its text step. The reading view and the printed
//! exercise card show the same stills ([`lesson_transcript`]), so a lesson can be completed from
//! stills alone.
//!
//! The stroke look is the one the graphite prototype measured
//! (`docs/evidence/graphite-prototype.md`, `examples/graphite_prototype.rs`): each stroke is a
//! pressure-width core ribbon and three fainter jittered ribbons, each its own path so that
//! overlaps build tone. Finished strokes are kept in cached chunk views of 25 strokes, so a
//! frame rebuilds only the strokes in progress, and a paper-grain image lies over the marks.
use crate::canvas::{CachedBounds, Sample, Triangle, ribbon_triangles, triangle_path};
use crate::keymap::{
    DemoBack, DemoEnd, DemoFaster, DemoForward, DemoNextStroke, DemoPlayPause, DemoPreviousStroke,
    DemoSlower, DemoStart,
};
use crate::player::accessibility::{StudioControl, group, heading, picture, status, words};
use crate::printing::escape_html as html;
use crate::theme::rgb;
use gpui::{prelude::*, *};
use serde::{Deserialize, Serialize};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    path::PathBuf,
    rc::Rc,
    sync::Arc,
    time::Instant,
};
use studio_curriculum::Demo;
use studio_curriculum::demo::{Demonstration, Lead};

/// The key context of a demonstration while focus is on its plate, scrubber or buttons.
pub(crate) const DEMO_CONTEXT: &str = "Demo";

/// Playback speeds, slowest first. The learner's choice is remembered between demonstrations
/// and sessions.
pub(crate) const SPEEDS: [f32; 4] = [0.25, 0.5, 0.75, 1.];
const SPEED_NAMES: [&str; 4] = [
    "quarter speed",
    "half speed",
    "three-quarter speed",
    "full speed",
];
/// Finished strokes per cached chunk view, as measured by the prototype.
const CHUNK: usize = 25;
/// Paths per stroke: the core and three jittered ribbons
/// (`studio_curriculum::demo::MAX_PATHS_PER_STROKE`).
const RIBBONS: usize = studio_curriculum::demo::MAX_PATHS_PER_STROKE;
/// Most playhead time one frame may advance, so a demonstration that was off screen, or a
/// stalled frame, never jumps ahead.
const MAX_FRAME_STEP_MS: f32 = 100.;
/// How long the finished plate stays before a repeat starts again.
const REPEAT_HOLD_MS: f32 = 1200.;
/// How far one scrub moves, as a share of the demonstration.
const SCRUB_SHARE: f32 = 0.05;

// The model: what a demonstration file holds, ready to draw.

/// One path of a stroke, in plate units.
#[derive(Clone, Debug)]
struct Ribbon {
    samples: Vec<Sample>,
    min_width: f32,
    max_width: f32,
    alpha: f32,
}

/// One stroke, resampled along its centre line, with the paths that draw it.
#[derive(Debug)]
struct Mark {
    start: f32,
    end: f32,
    lead: Lead,
    caption: Option<SharedString>,
    /// Each sample's place along the file's points: point k sits at k. The pencil moves along
    /// the points at a uniform pace by index, so time maps to this linearly.
    index: Vec<f32>,
    /// The highest index: the file's point count less one.
    last: f32,
    /// The core first, then the jittered ribbons, all aligned with `index`.
    ribbons: Vec<Ribbon>,
}

impl Mark {
    /// How far along its points the pencil is at `t`.
    fn at(&self, t: f32) -> f32 {
        ((t - self.start) / (self.end - self.start)).clamp(0., 1.) * self.last
    }

    /// Where the pencil is at index `u`, with the direction it is moving and its pressure.
    fn tip(&self, u: f32) -> Option<(Sample, (f32, f32))> {
        let line = prefix(&self.ribbons[0].samples, &self.index, u);
        let tip = *line.last()?;
        let before = line
            .iter()
            .rev()
            .find(|s| (s.x - tip.x).hypot(s.y - tip.y) > 1e-3);
        let direction = before.map_or((1., 0.), |b| {
            let (dx, dy) = (tip.x - b.x, tip.y - b.y);
            let l = dx.hypot(dy);
            (dx / l, dy / l)
        });
        Some((tip, direction))
    }
}

/// A band of construction colour that lights part of the plate for a while.
#[derive(Debug)]
struct Light {
    from: f32,
    until: f32,
    width: f32,
    line: Vec<Sample>,
}

impl Light {
    fn shown(&self, t: f32) -> bool {
        self.from <= t && t <= self.until
    }
}

/// Recorded strokes, ready to draw at any time.
#[derive(Debug)]
pub(crate) struct Recording {
    plate: (f32, f32),
    marks: Vec<Mark>,
    /// Marks on the plate from the start, under the strokes. They never move and are not
    /// counted or stepped through as strokes.
    backdrop: Vec<Mark>,
    lights: Vec<Light>,
    /// Distinct times at which a stroke ends, ascending: where stepping by stroke stops.
    dissolve: Option<studio_curriculum::demo::Dissolve>,
    stops: Vec<f32>,
    end: f32,
    /// From when, and where the illustrator looks; `None` while the dot is off the plate.
    gaze: Vec<(f32, Option<(f32, f32)>)>,
    /// Every caption with the time it appears, in order: the strokes' and the timed ones, merged
    /// once here rather than on every frame. At the same time a stroke's caption comes after a
    /// timed one, so it is the one in force.
    captions: Vec<(f32, SharedString)>,
}

impl Recording {
    fn new(demo: &Demonstration) -> Self {
        let plate = (demo.plate.width, demo.plate.height);
        let diagonal = plate.0.hypot(plate.1);
        let marks: Vec<Mark> = demo
            .strokes
            .iter()
            .enumerate()
            .map(|(n, stroke)| {
                mark(
                    n,
                    Pencil {
                        tone: stroke.tone,
                        width: stroke.width,
                        lead: stroke.lead,
                        points: &stroke.points,
                    },
                    (stroke.start_ms as f32, stroke.end_ms() as f32),
                    stroke.caption.clone().map(Into::into),
                    diagonal,
                )
            })
            .collect();
        // Seeded apart from the strokes, so a backdrop line never shares a stroke's grain.
        let backdrop = demo
            .backdrop
            .iter()
            .enumerate()
            .map(|(n, m)| {
                let pencil = Pencil {
                    tone: m.tone,
                    width: m.width,
                    lead: m.lead,
                    points: &m.points,
                };
                mark(BACKDROP_SEED + n, pencil, (0., 0.), None, diagonal)
            })
            .collect();
        let lights = demo
            .highlights
            .iter()
            .map(|h| Light {
                from: h.from_ms as f32,
                until: h.until_ms as f32,
                width: h.width,
                line: h
                    .points
                    .iter()
                    .map(|&[x, y]| Sample { x, y, pressure: 1. })
                    .collect(),
            })
            .collect();
        let mut stops: Vec<f32> = marks.iter().map(|m| m.end).collect();
        if demo.dissolve.is_some() {
            stops.extend(
                demo.stills
                    .iter()
                    .map(|s| s.at_ms as f32)
                    .filter(|&t| t > 0.),
            );
            stops.push(demo.end_ms() as f32);
        }
        stops.sort_by(f32::total_cmp);
        stops.dedup();
        let end = stops.last().copied().unwrap_or(0.);
        let gaze = demo
            .gaze
            .iter()
            .map(|g| (g.at_ms as f32, g.place()))
            .collect();
        let strokes = marks
            .iter()
            .filter_map(|m| Some((m.start, m.caption.clone()?)));
        let mut captions: Vec<(f32, SharedString)> = demo
            .captions
            .iter()
            .map(|c| (c.at_ms as f32, c.text.clone().into()))
            .chain(strokes)
            .collect();
        // Stable, so a timed caption stays before a stroke's that appears at the same time.
        captions.sort_by(|a, b| a.0.total_cmp(&b.0));
        Self {
            plate,
            marks,
            backdrop,
            lights,
            dissolve: demo.dissolve.clone(),
            stops,
            end,
            gaze,
            captions,
        }
    }

    /// Strokes finished at `t`.
    fn started(&self, t: f32) -> usize {
        self.marks.iter().filter(|m| m.start <= t).count()
    }

    fn finished(&self, t: f32) -> usize {
        self.marks.iter().filter(|m| m.end <= t).count()
    }

    /// Every caption with the time it appears, in order: the strokes' and the timed ones.
    fn all_captions(&self) -> &[(f32, SharedString)] {
        &self.captions
    }

    /// The caption in force at `t`: the last to appear by then, a stroke's or a timed one. Asked
    /// on every frame, so it searches the merged list instead of building it.
    fn caption(&self, t: f32) -> Option<SharedString> {
        let shown = self.captions.partition_point(|(at, _)| *at <= t);
        shown.checked_sub(1).map(|i| self.captions[i].1.clone())
    }

    /// The stroke being drawn at `t`, the latest begun if several are.
    fn drawing(&self, t: f32) -> Option<&Mark> {
        self.marks.iter().rfind(|m| m.start <= t && t < m.end)
    }

    /// Where the illustrator looks at `t`, once the first gaze entry has come, unless the
    /// entry in force took the dot off the plate.
    fn gaze(&self, t: f32) -> Option<(f32, f32)> {
        self.gaze.iter().rfind(|g| g.0 <= t).and_then(|g| g.1)
    }

    /// The next place stepping forward stops: the end of the next stroke to finish.
    fn next_stop(&self, t: f32) -> f32 {
        self.stops
            .iter()
            .copied()
            .find(|&s| s > t + 0.5)
            .unwrap_or(self.end)
    }

    /// The previous place stepping back stops: the end of the last stroke finished before `t`,
    /// or the start.
    fn previous_stop(&self, t: f32) -> f32 {
        self.stops
            .iter()
            .copied()
            .rfind(|&s| s < t - 0.5)
            .unwrap_or(0.)
    }
}

/// The samples of a ribbon up to index `u`, ending on an interpolated sample.
fn prefix(samples: &[Sample], index: &[f32], u: f32) -> Vec<Sample> {
    let k = index.partition_point(|&i| i <= u);
    if k >= samples.len() {
        return samples.to_vec();
    }
    if k == 0 {
        return Vec::new();
    }
    let mut line = samples[..k].to_vec();
    let (a, b) = (samples[k - 1], samples[k]);
    let r = ((u - index[k - 1]) / (index[k] - index[k - 1]).max(1e-6)).clamp(0., 1.);
    line.push(Sample {
        x: a.x + (b.x - a.x) * r,
        y: a.y + (b.y - a.y) * r,
        pressure: a.pressure + (b.pressure - a.pressure) * r,
    });
    line
}

/// splitmix64: a small deterministic generator, so a stroke looks the same every time.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * ((self.next() >> 40) as f32 / (1u64 << 24) as f32)
    }
}

fn hash2(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343)
        ^ (y as u32).wrapping_mul(0xd816_3841)
        ^ seed.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0x00ff_ffff) as f32 / 0x0100_0000 as f32
}

/// Smooth value noise with features about `cell_x` by `cell_y` units across.
fn value_noise(x: f32, y: f32, cell_x: f32, cell_y: f32, seed: u32) -> f32 {
    let (fx, fy) = (x / cell_x, y / cell_y);
    let (ix, iy) = (fx.floor() as i32, fy.floor() as i32);
    let s = |t: f32| t * t * (3. - 2. * t);
    let (sx, sy) = (s(fx - ix as f32), s(fy - iy as f32));
    let a = hash2(ix, iy, seed) + (hash2(ix + 1, iy, seed) - hash2(ix, iy, seed)) * sx;
    let b = hash2(ix, iy + 1, seed) + (hash2(ix + 1, iy + 1, seed) - hash2(ix, iy + 1, seed)) * sx;
    a + (b - a) * sy
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Where backdrop marks' jitter seeds start, well clear of any stroke's.
const BACKDROP_SEED: usize = 1 << 20;

/// How a mark of the file is drawn: a stroke's or a backdrop mark's tone, width, lead and points.
struct Pencil<'a> {
    tone: f32,
    width: [f32; 2],
    lead: Lead,
    points: &'a [[f32; 3]],
}

/// A file mark resampled along its centre line, with a core ribbon whose width follows the
/// file's pressure and three fainter ribbons jittered about it, as the prototype drew them.
/// `n` seeds the jitter and `(start, end)` is when it is drawn.
fn mark(
    n: usize,
    pencil: Pencil,
    (start, end): (f32, f32),
    caption: Option<SharedString>,
    diagonal: f32,
) -> Mark {
    let [thin, wide] = pencil.width;
    let wide = wide.max(0.05);
    let points = pencil.points;
    let length: f32 = points
        .windows(2)
        .map(|p| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]))
        .sum();
    // Close enough for the jitter to read as grain, and never more than about 400 samples.
    let spacing = (1.5 * wide).max(diagonal / 500.).max(length / 400.);
    let (mut index, mut core) = (Vec::new(), Vec::new());
    for (k, pair) in points.windows(2).enumerate() {
        let ([x0, y0, p0], [x1, y1, p1]) = (pair[0], pair[1]);
        let steps = (((x1 - x0).hypot(y1 - y0) / spacing).ceil() as usize).clamp(1, 32);
        for j in 0..steps {
            let f = j as f32 / steps as f32;
            index.push(k as f32 + f);
            core.push(Sample {
                x: x0 + (x1 - x0) * f,
                y: y0 + (y1 - y0) * f,
                pressure: p0 + (p1 - p0) * f,
            });
        }
    }
    let [x, y, pressure] = points[points.len() - 1];
    index.push((points.len() - 1) as f32);
    core.push(Sample { x, y, pressure });
    // Distance along the line, for noise that does not depend on the sampling.
    let mut along = vec![0.; core.len()];
    for i in 1..core.len() {
        along[i] = along[i - 1] + (core[i].x - core[i - 1].x).hypot(core[i].y - core[i - 1].y);
    }
    let normals: Vec<(f32, f32)> = (0..core.len())
        .map(|i| {
            let (a, b) = (core[i.saturating_sub(1)], core[(i + 1).min(core.len() - 1)]);
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let l = dx.hypot(dy).max(1e-6);
            (-dy / l, dx / l)
        })
        .collect();
    let tone = pencil.tone;
    let mut rng = Rng(0x5eed_0f0d ^ (n as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15));
    let last_sample = (core.len() - 1).max(1) as f32;
    let mut ribbons = vec![Ribbon {
        samples: core.clone(),
        min_width: thin,
        max_width: wide,
        alpha: (0.8 * tone).min(0.9),
    }];
    for _ in 1..RIBBONS {
        let base = rng.range(-0.5, 0.5) * wide;
        let scale = rng.range(0.55, 1.);
        let (head, tail) = (rng.range(0., 0.12), rng.range(0.75, 1.));
        let seed = rng.next() as u32;
        let samples = core
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let t = i as f32 / last_sample;
                let d = along[i];
                let jitter = 0.6 * wide * (value_noise(d, 0., 3.5 * wide, 1., seed) - 0.5);
                let skip = 0.45 + 0.75 * value_noise(d, 3., 2.4 * wide, 1., seed ^ 0x55);
                let ends =
                    smoothstep(head, head + 0.08, t) * (1. - smoothstep(tail - 0.1, tail, t));
                let (nx, ny) = normals[i];
                Sample {
                    x: s.x + nx * (base + jitter),
                    y: s.y + ny * (base + jitter),
                    pressure: (s.pressure * scale * skip * ends).clamp(0., 1.),
                }
            })
            .collect();
        ribbons.push(Ribbon {
            samples,
            min_width: 0.,
            max_width: rng.range(0.47, 0.7) * wide,
            alpha: (tone * rng.range(0.35, 0.55)).min(0.6),
        });
    }
    Mark {
        start,
        end,
        lead: pencil.lead,
        caption,
        index,
        last: (points.len() - 1) as f32,
        ribbons,
    }
}

/// What a still shows: the recording at a time, or a photograph.
#[derive(Debug, Clone)]
pub(crate) enum Frame {
    At(f32),
    Photo { right: PathBuf, left: PathBuf },
}

/// A frame shown without motion, with the text step that says what it shows.
#[derive(Debug, Clone)]
pub(crate) struct Still {
    frame: Frame,
    text: SharedString,
}

/// Everything the player shows of one demonstration.
#[derive(Debug)]
pub(crate) struct Source {
    left_words: std::collections::BTreeMap<String, String>,
    smudge_advice: bool,
    title: SharedString,
    description: SharedString,
    recording: Option<Recording>,
    stills_only: bool,
    stills: Vec<Still>,
}

impl Source {
    /// A recorded stroke demonstration with its declared stills.
    pub(crate) fn from_demo(demo: &Demo) -> Self {
        let file = &demo.demonstration;
        if file.kind == studio_curriculum::demo::DemoKind::Photographs {
            return Self::photos(
                file.title.clone(),
                demo.description.clone(),
                file.photographs
                    .iter()
                    .map(|p| (p.right_file.clone(), p.left_file.clone(), p.text.clone()))
                    .collect(),
            );
        }
        Self::recorded(&demo.demonstration, &demo.description, demo.stills_only)
    }

    pub(crate) fn for_lesson(lesson: &studio_curriculum::Lesson, demo: &Demo) -> Self {
        let mut source = Self::from_demo(demo);
        source.left_words = lesson.left_hand_text.clone();
        source.smudge_advice = lesson.id == "marks";
        source
    }

    fn words(&self, words: &SharedString, left: bool) -> SharedString {
        if left && let Some(alternate) = self.left_words.get(words.as_ref()) {
            alternate.clone().into()
        } else {
            words.clone()
        }
    }

    /// A demonstration file with the description its lesson gives it.
    fn recorded(file: &Demonstration, description: &str, stills_only: bool) -> Self {
        Self {
            left_words: Default::default(),
            smudge_advice: false,
            title: file.title.clone().into(),
            description: description.to_string().into(),
            recording: Some(Recording::new(file)),
            stills_only,
            stills: file
                .stills
                .iter()
                .map(|s| Still {
                    frame: Frame::At(s.at_ms as f32),
                    text: s.text.clone().into(),
                })
                .collect(),
        }
    }

    /// A photographed still sequence, such as a grip or sharpening a point: each photograph
    /// with its text step. The player steps through it with the same controls, and nothing in
    /// it moves.
    pub(crate) fn photos(
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
        photos: Vec<(PathBuf, PathBuf, String)>,
    ) -> Self {
        Self {
            left_words: Default::default(),
            smudge_advice: false,
            title: title.into(),
            description: description.into(),
            recording: None,
            stills_only: true,
            stills: photos
                .into_iter()
                .map(|(right, left, text)| Still {
                    frame: Frame::Photo { right, left },
                    text: text.into(),
                })
                .collect(),
        }
    }

    fn plate(&self) -> (f32, f32) {
        match &self.recording {
            Some(r) => r.plate,
            None => (4., 3.),
        }
    }
}

// Drawing: paths in window coordinates, built once per plate position and size.

/// Where the plate lies in the window and how many pixels a plate unit spans.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Place {
    reflected: bool,
    x: f32,
    y: f32,
    scale: f32,
}

impl Place {
    fn of(bounds: Bounds<Pixels>, plate: (f32, f32), reflected: bool) -> Self {
        Self {
            reflected,
            x: f32::from(if reflected {
                bounds.right()
            } else {
                bounds.left()
            }),
            y: f32::from(bounds.top()),
            scale: f32::from(bounds.size.width) / plate.0,
        }
    }
    fn screen_x(self, x: f32) -> f32 {
        self.x + (if self.reflected { -x } else { x }) * self.scale
    }
    fn point(self, x: f32, y: f32) -> Point<Pixels> {
        point(px(self.screen_x(x)), px(self.y + y * self.scale))
    }
}

fn ink(alpha: f32) -> Rgba {
    let mut colour = rgb(crate::theme::DEMO_GRAPHITE);
    colour.a = alpha;
    colour
}

type StrokePaths = Rc<[(Path, Rgba)]>;

/// A stroke's paths, each ribbon its own path, drawn up to index `u` (or whole).
fn mark_paths(mark: &Mark, u: Option<f32>, place: Place) -> Vec<(Path, Rgba)> {
    mark.ribbons
        .iter()
        .filter_map(|ribbon| {
            let line = match u {
                Some(u) => prefix(&ribbon.samples, &mark.index, u),
                None => ribbon.samples.clone(),
            };
            let on_screen: Vec<Sample> = line
                .iter()
                .map(|s| Sample {
                    x: place.screen_x(s.x),
                    y: place.y + s.y * place.scale,
                    pressure: s.pressure,
                })
                .collect();
            let triangles = ribbon_triangles(
                &on_screen,
                ribbon.min_width * place.scale,
                ribbon.max_width * place.scale,
            );
            triangle_path(&triangles).map(|path| (path, ink(ribbon.alpha)))
        })
        .collect()
}

/// Finished strokes' paths for one plate position and size, built when first needed.
struct PathStore {
    source: Rc<Source>,
    place: Option<Place>,
    built: Vec<Option<StrokePaths>>,
    backdrop: Option<StrokePaths>,
}

impl PathStore {
    fn at(&mut self, place: Place, strokes: usize) {
        if self.place != Some(place) {
            self.place = Some(place);
            self.built = vec![None; strokes];
            self.backdrop = None;
        }
    }

    fn finished(&mut self, i: usize, place: Place) -> StrokePaths {
        let source = self.source.clone();
        let Some(recording) = &source.recording else {
            return Rc::new([]);
        };
        self.at(place, recording.marks.len());
        self.built[i]
            .get_or_insert_with(|| mark_paths(&recording.marks[i], None, place).into())
            .clone()
    }

    /// Every backdrop mark's paths.
    fn backdrop(&mut self, place: Place) -> StrokePaths {
        let source = self.source.clone();
        let Some(recording) = &source.recording else {
            return Rc::new([]);
        };
        self.at(place, recording.marks.len());
        self.backdrop
            .get_or_insert_with(|| {
                let marks = recording.backdrop.iter();
                marks.flat_map(|m| mark_paths(m, None, place)).collect()
            })
            .clone()
    }

    fn paint(&mut self, strokes: impl Iterator<Item = usize>, place: Place, window: &mut Window) {
        for i in strokes {
            for (path, colour) in self.finished(i, place).iter() {
                window.paint_path(path.clone(), *colour)
            }
        }
    }
}

/// A cached view holding the first `shown` finished strokes of its 25. It is notified only when
/// that number changes, so on other frames GPUI replays its binned paths instead of building
/// them again.
struct Chunk {
    store: Rc<RefCell<PathStore>>,
    plate: (f32, f32),
    first: usize,
    shown: usize,
}

impl Render for Chunk {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (store, plate) = (self.store.clone(), self.plate);
        let strokes = self.first..self.first + self.shown;
        canvas(
            |_, _, _| (),
            move |bounds, _, window, cx| {
                store.borrow_mut().paint(
                    strokes,
                    Place::of(bounds, plate, crate::handedness::left(cx)),
                    window,
                )
            },
        )
        .size_full()
    }
}

/// A cached view holding the backdrop. Nothing notifies it, so GPUI replays its paths on every
/// frame and builds them again only when the plate moves or changes size.
struct BackdropLayer {
    store: Rc<RefCell<PathStore>>,
    plate: (f32, f32),
}

impl Render for BackdropLayer {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (store, plate) = (self.store.clone(), self.plate);
        canvas(
            |_, _, _| (),
            move |bounds, _, window, cx| {
                let paths = store.borrow_mut().backdrop(Place::of(
                    bounds,
                    plate,
                    crate::handedness::left(cx),
                ));
                for (path, colour) in paths.iter() {
                    window.paint_path(path.clone(), *colour)
                }
            },
        )
        .size_full()
    }
}

/// The highlights shown at `t`: a band of construction colour along each, under the marks.
fn paint_lights(recording: &Recording, t: f32, place: Place, window: &mut Window) {
    for light in recording.lights.iter().filter(|l| l.shown(t)) {
        let line: Vec<Sample> = light
            .line
            .iter()
            .map(|s| Sample {
                x: place.screen_x(s.x),
                y: place.y + s.y * place.scale,
                pressure: 1.,
            })
            .collect();
        let width = light.width * place.scale;
        if let Some(path) = triangle_path(&ribbon_triangles(&line, width, width)) {
            let mut wash = rgb(crate::theme::DEMO_GUIDE);
            wash.a = LIGHT_ALPHA;
            window.paint_path(path, wash);
        }
    }
}

/// How strongly a highlight tints the paper: enough to find, faint enough to read marks through.
const LIGHT_ALPHA: f32 = 0.16;

/// Paper tooth: paper-coloured specks whose alpha lifts graphite out of the valleys and which
/// are invisible on bare paper. `width` by `height` device pixels at `scale` device pixels per
/// point.
fn grain_image(width: u32, height: u32, scale: f32) -> Arc<Image> {
    let [_, r, g, b] = crate::theme::DEMO_PAPER.hex().to_be_bytes();
    let k = scale / 2.;
    let seed = 7;
    let image = ::image::RgbaImage::from_fn(width, height, |x, y| {
        let (fx, fy) = (x as f32, y as f32);
        let tooth = 0.55 * value_noise(fx, fy, 3.2 * k, 3.2 * k, seed)
            + 0.2 * value_noise(fx, fy, 11. * k, 2.6 * k, seed ^ 0x9e37)
            + 0.25 * hash2(x as i32, y as i32, seed ^ 0x51);
        let a = ((tooth - 0.5) * 2.4).clamp(0., 0.8);
        ::image::Rgba([r, g, b, (a * 255.) as u8])
    });
    let mut bytes = Vec::new();
    let encoded = image.write_to(
        &mut std::io::Cursor::new(&mut bytes),
        ::image::ImageFormat::Png,
    );
    if encoded.is_err() {
        bytes.clear();
    }
    Arc::new(Image::from_bytes(ImageFormat::Png, bytes))
}

// Remembered settings.

#[derive(Default, Serialize, Deserialize)]
struct Settings {
    speed: Option<usize>,
}

fn settings_path() -> Option<PathBuf> {
    studio_library::data_directory()
        .ok()
        .map(|dir| dir.join("demonstrations.json"))
}

fn remembered_speed() -> usize {
    settings_path()
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice::<Settings>(&bytes).ok())
        .and_then(|s| s.speed)
        .map_or(SPEEDS.len() - 1, |s| s.min(SPEEDS.len() - 1))
}

fn next_speed(current: usize, faster: bool) -> Option<usize> {
    if faster {
        (current + 1 < SPEEDS.len()).then_some(current + 1)
    } else {
        current.checked_sub(1)
    }
}

fn separate_status(message: &str, moving: bool, still_position: &str) -> bool {
    !message.is_empty() && (moving || message != still_position)
}

fn remember_speed(speed: usize) {
    let Some(path) = settings_path() else { return };
    let settings = Settings { speed: Some(speed) };
    if let (Some(parent), Ok(bytes)) = (path.parent(), serde_json::to_vec(&settings)) {
        let _ = std::fs::create_dir_all(parent);
        let _ = std::fs::write(path, bytes);
    }
}

// Frame times, recorded only when `DLE_DEMO_FRAMES` names a file.

struct FrameLog {
    path: PathBuf,
    opened: Instant,
    /// The previous frame's render start, with the strokes finished and paths drawn then.
    previous: Option<(Instant, usize, usize)>,
    frames: Vec<serde_json::Value>,
}

impl FrameLog {
    fn from_env() -> Option<Self> {
        let path = std::env::var_os("DLE_DEMO_FRAMES")?;
        Some(Self {
            path: path.into(),
            opened: Instant::now(),
            previous: None,
            frames: Vec::new(),
        })
    }

    fn write(&self, window: &Window, strokes: usize, cx: &App) {
        let size = window.viewport_size();
        let json = serde_json::json!({
            "strokes": strokes,
            "paths_per_stroke": RIBBONS,
            "chunk": CHUNK,
            "build": if cfg!(debug_assertions) { "debug" } else { "release" },
            "viewport": [f32::from(size.width), f32::from(size.height)],
            "scale_factor": window.scale_factor(),
            "refresh_interval_ms": window.refresh_interval(cx).map(|d| d.as_secs_f64() * 1e3),
            "frames": self.frames,
        });
        if let Ok(bytes) = serde_json::to_vec_pretty(&json) {
            let _ = std::fs::write(&self.path, bytes);
        }
    }
}

// The view.

/// One demonstration, mounted by the lesson step that shows it.
pub(crate) struct TechniqueDemo {
    source: Rc<Source>,
    store: Rc<RefCell<PathStore>>,
    chunks: Vec<Entity<Chunk>>,
    backdrop: Option<Entity<BackdropLayer>>,
    plate_focus: FocusHandle,
    scrub_focus: FocusHandle,
    buttons: HashMap<&'static str, FocusHandle>,
    playing: bool,
    /// Milliseconds into the demonstration; past the end while a repeat holds the last frame.
    playhead: f32,
    last_frame: Option<Instant>,
    speed: usize,
    repeat: bool,
    /// The learner chose to see the stills rather than motion.
    show_stills: bool,
    left_hand: bool,
    still: usize,
    width: f32,
    max_plate_height: f32,
    grain: Option<((u32, u32), Arc<Image>)>,
    grain_wanted: Option<(u32, u32)>,
    scrubber: CachedBounds,
    scroll_region: Option<ScrollHandle>,
    revealed_focus: Rc<RefCell<Option<FocusHandle>>>,
    status: SharedString,
    log: Option<FrameLog>,
    probe: Rc<Cell<Option<Instant>>>,
    /// Whether the last draw showed motion, so a change of mode replaces a stale status.
    was_moving: Option<bool>,
}

impl TechniqueDemo {
    /// A demonstration paused at its start, or at still `start` (counted from 0) when the
    /// lesson step asks to open it there: under motion the playhead sits at that still's time
    /// with the plate drawn up to it, and under stills that still shows.
    pub(crate) fn new(source: Source, start: Option<usize>, cx: &mut Context<Self>) -> Self {
        let source = Rc::new(source);
        let store = Rc::new(RefCell::new(PathStore {
            source: source.clone(),
            place: None,
            built: Vec::new(),
            backdrop: None,
        }));
        let strokes = source.recording.as_ref().map_or(0, |r| r.marks.len());
        let plate = source.plate();
        let chunks = (0..strokes.div_ceil(CHUNK))
            .map(|k| {
                let store = store.clone();
                cx.new(|_| Chunk {
                    store,
                    plate,
                    first: k * CHUNK,
                    shown: 0,
                })
            })
            .collect();
        let backdrop = source
            .recording
            .as_ref()
            .filter(|r| !r.backdrop.is_empty())
            .map(|_| {
                let store = store.clone();
                cx.new(|_| BackdropLayer { store, plate })
            });
        let (still, playhead) = opening(&source, start);
        cx.observe_global::<crate::handedness::DrawingHand>(|this, cx| {
            this.left_hand = crate::handedness::left(cx);
            for chunk in &this.chunks {
                chunk.update(cx, |_, cx| cx.notify());
            }
            if let Some(backdrop) = &this.backdrop {
                backdrop.update(cx, |_, cx| cx.notify());
            }
            cx.notify();
        })
        .detach();
        let demo = Self {
            source,
            store,
            chunks,
            backdrop,
            plate_focus: cx.focus_handle().tab_stop(true),
            scrub_focus: cx.focus_handle().tab_stop(true),
            buttons: HashMap::new(),
            playing: false,
            playhead,
            last_frame: None,
            speed: remembered_speed(),
            repeat: false,
            show_stills: false,
            left_hand: crate::handedness::left(cx),
            still,
            width: 480.,
            max_plate_height: 320.,
            grain: None,
            grain_wanted: None,
            scrubber: CachedBounds::default(),
            scroll_region: None,
            revealed_focus: Rc::default(),
            status: "".into(),
            log: FrameLog::from_env(),
            probe: Rc::new(Cell::new(None)),
            was_moving: None,
        };
        demo.sync_chunks(playhead, cx);
        demo
    }

    /// Lay the demonstration out `width` pixels wide, its plate at most `max_plate_height` tall.
    pub(crate) fn fit(&mut self, width: f32, max_plate_height: f32) {
        self.width = width.max(120.);
        self.max_plate_height = max_plate_height.max(80.);
    }

    pub(crate) fn set_scroll_region(&mut self, scroll: &ScrollHandle) {
        self.scroll_region = Some(scroll.clone());
    }

    /// Bring the actual focused part of the demonstration into the lesson viewport once.
    /// Measuring on prepaint accounts for both the stacked sheet and the separate plate column.
    fn follow_focus(&self, focus: &FocusHandle) -> impl IntoElement + use<> {
        let focus = focus.clone();
        let region = self.scroll_region.clone();
        let last = self.revealed_focus.clone();
        canvas(
            move |bounds, window, _| {
                let Some(scroll) = &region else { return };
                let mut shown = last.borrow_mut();
                if !focus.is_focused(window) {
                    if shown.as_ref() == Some(&focus) {
                        *shown = None;
                    }
                    return;
                }
                if shown.as_ref() == Some(&focus) {
                    return;
                }
                *shown = Some(focus.clone());
                if let Some(offset) = crate::player::accessibility::revealed(
                    scroll.bounds(),
                    bounds,
                    scroll.offset(),
                    crate::player::accessibility::max_offset(scroll),
                ) {
                    scroll.set_offset(offset);
                    window.on_next_frame(|window, _| window.refresh());
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0()
    }

    /// The plate's focus handle: there Space plays and the arrows step.
    pub(crate) fn plate_focus(&self) -> FocusHandle {
        self.plate_focus.clone()
    }

    /// Whether focus is on the plate, the scrubber or one of the demonstration's buttons.
    pub(crate) fn holds_focus(&self, window: &Window) -> bool {
        self.plate_focus.is_focused(window)
            || self.scrub_focus.is_focused(window)
            || self.buttons.values().any(|b| b.is_focused(window))
    }

    fn end(&self) -> f32 {
        self.source.recording.as_ref().map_or(0., |r| r.end)
    }

    /// Whether the demonstration moves now: it is recorded, reduced motion is off and the
    /// learner has not chosen stills.
    pub(crate) fn read_current(&self, page: &mut crate::tool_reading::ToolReading, cx: &App) {
        page.paragraph(if self.moving(cx) {
            self.stroke_status()
        } else {
            self.still_status()
        });
        if self.moving(cx) {
            page.paragraph(if self.playing { "Playing." } else { "Paused." });
        }
        page.body
            .push_str(&transcript(&self.source, 2, crate::handedness::left(cx)));
    }

    fn moving(&self, cx: &App) -> bool {
        !self.source.stills_only && !cx.reduce_motion() && !self.show_stills
    }

    /// The time the plate shows.
    fn shown_time(&self, moving: bool) -> Option<f32> {
        if moving {
            return Some(self.playhead.min(self.end()));
        }
        match self.source.stills.get(self.still).map(|s| &s.frame) {
            Some(Frame::At(t)) => Some(*t),
            _ => None,
        }
    }

    /// Bring the chunk views in line with time `t` at once, from outside a draw, so a jump
    /// back never shows strokes that are not drawn yet.
    fn sync_chunks(&self, t: f32, cx: &mut Context<Self>) {
        let Some(recording) = &self.source.recording else {
            return;
        };
        for chunk in &self.chunks {
            let want = held_prefix(recording, chunk.read(cx).first, t);
            chunk.update(cx, |c, cx| {
                if c.shown != want {
                    c.shown = want;
                    cx.notify()
                }
            });
        }
    }

    fn set_playhead(&mut self, t: f32, cx: &mut Context<Self>) {
        self.playhead = t.clamp(0., self.end());
        self.sync_chunks(self.playhead, cx);
    }

    fn stroke_status(&self) -> String {
        let Some(recording) = &self.source.recording else {
            return String::new();
        };
        if recording.dissolve.is_some() {
            return format!("Tonal study at {:.1} seconds.", self.playhead / 1000.);
        }
        format!(
            "Stroke {} of {}.",
            recording.started(self.playhead),
            recording.marks.len()
        )
    }

    fn still_status(&self) -> String {
        let kind = if self.source.recording.is_some() {
            "Still"
        } else {
            "Photograph"
        };
        format!("{kind} {} of {}.", self.still + 1, self.source.stills.len())
    }

    fn stop(&mut self, window: &Window, cx: &App) {
        self.playing = false;
        self.last_frame = None;
        self.flush_log(window, cx);
    }

    fn flush_log(&mut self, window: &Window, cx: &App) {
        let strokes = self.source.recording.as_ref().map_or(0, |r| r.marks.len());
        if let Some(log) = &mut self.log {
            log.previous = None;
            log.write(window, strokes, cx);
        }
    }

    fn toggle_play(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.moving(cx) {
            self.status = if self.source.recording.is_none() {
                "These photographs do not move: step through them one at a time.".into()
            } else if self.source.stills_only {
                "Step through this demonstration one still at a time.".into()
            } else if cx.reduce_motion() {
                "Use the arrows to choose a still.".into()
            } else {
                "The stills are on show. Choose Show motion to play the demonstration.".into()
            };
            cx.notify();
            return;
        }
        if self.playing {
            self.stop(window, cx);
            self.status = format!("Paused. {}", self.stroke_status()).into();
        } else {
            if self.playhead >= self.end() {
                self.set_playhead(0., cx);
            }
            self.playing = true;
            self.last_frame = None;
            self.status = format!("Playing at {}.", SPEED_NAMES[self.speed]).into();
        }
        cx.notify();
    }

    /// Step one stroke, or one still, forward or back. Stepping pauses.
    fn step(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.moving(cx) {
            self.stop(window, cx);
            let recording = self.source.recording.as_ref().expect("moving");
            let t = if forward {
                recording.next_stop(self.playhead)
            } else {
                recording.previous_stop(self.playhead)
            };
            self.set_playhead(t, cx);
            self.status = self.stroke_status().into();
        } else {
            self.go_to_still(
                if forward {
                    self.still + 1
                } else {
                    self.still.saturating_sub(1)
                },
                cx,
            );
        }
        cx.notify();
    }

    fn go_to_still(&mut self, still: usize, cx: &mut Context<Self>) {
        self.still = still.min(self.source.stills.len().saturating_sub(1));
        if let Some(Frame::At(t)) = self.source.stills.get(self.still).map(|s| s.frame.clone()) {
            self.sync_chunks(t, cx);
        }
        self.status = self.still_status().into();
    }

    /// Move a twentieth of the way back or forward. Scrubbing pauses.
    fn scrub(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.moving(cx) {
            return self.step(forward, window, cx);
        }
        self.stop(window, cx);
        let by = self.end() * SCRUB_SHARE * if forward { 1. } else { -1. };
        self.set_playhead(self.playhead.min(self.end()) + by, cx);
        self.status = self.stroke_status().into();
        cx.notify();
    }

    fn go_to_end(&mut self, end: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.moving(cx) {
            self.stop(window, cx);
            self.set_playhead(if end { self.end() } else { 0. }, cx);
            self.status = self.stroke_status().into();
        } else {
            self.go_to_still(if end { usize::MAX } else { 0 }, cx);
        }
        cx.notify();
    }

    /// Jump to `share` (0 to 1) of the way along, as a click on the scrubber does.
    fn seek(&mut self, share: f32, window: &mut Window, cx: &mut Context<Self>) {
        let share = share.clamp(0., 1.);
        if self.moving(cx) {
            self.stop(window, cx);
            self.set_playhead(share * self.end(), cx);
            self.status = self.stroke_status().into();
        } else {
            let last = self.source.stills.len().saturating_sub(1);
            self.go_to_still((share * last as f32).round() as usize, cx);
        }
        cx.notify();
    }

    fn change_speed(&mut self, faster: bool, cx: &mut Context<Self>) {
        let speed = next_speed(self.speed, faster).unwrap_or(self.speed);
        self.status = if speed == self.speed {
            format!("Already at {}.", SPEED_NAMES[speed]).into()
        } else {
            format!("Speed: {}.", SPEED_NAMES[speed]).into()
        };
        self.speed = speed;
        remember_speed(speed);
        cx.notify();
    }

    fn toggle_repeat(&mut self, cx: &mut Context<Self>) {
        self.repeat = !self.repeat;
        self.status = if self.repeat {
            "Repeat on: the demonstration starts again after it ends.".into()
        } else {
            "Repeat off: the demonstration stops at its end.".into()
        };
        cx.notify();
    }

    fn toggle_stills(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.stop(window, cx);
        self.show_stills = !self.show_stills;
        if self.show_stills {
            // The still nearest before the playhead, so the learner keeps their place.
            let at = self.playhead;
            let still = self
                .source
                .stills
                .iter()
                .rposition(|s| matches!(s.frame, Frame::At(t) if t <= at + 0.5))
                .unwrap_or(0);
            self.go_to_still(still, cx);
        } else {
            self.sync_chunks(self.playhead, cx);
            self.status = format!("Motion. {}", self.stroke_status()).into();
        }
        cx.notify();
    }

    /// A focused button takes Space itself on key-up; elsewhere in the demonstration Space
    /// plays and pauses.
    fn play_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.buttons.values().any(|b| b.is_focused(window)) {
            return cx.propagate();
        }
        self.toggle_play(window, cx);
    }

    fn button_focus(&mut self, id: &'static str, cx: &mut App) -> FocusHandle {
        self.buttons
            .entry(id)
            .or_insert_with(|| cx.focus_handle().tab_stop(true))
            .clone()
    }

    /// A demonstration button: a named tab stop that keeps focus while its label changes.
    fn button(
        &mut self,
        id: &'static str,
        label: impl Into<SharedString>,
        cx: &mut Context<Self>,
        press: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        let label: SharedString = label.into();
        let focus = self.button_focus(id, cx);
        let accessible_focus = focus.clone();
        let press = Rc::new(press);
        let accessible_press = press.clone();
        let owner = cx.entity().downgrade();
        div()
            .id(id)
            .track_focus(&focus)
            .relative()
            .child(self.follow_focus(&focus))
            .studio_control(label.clone())
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                crate::player::accessibility::activate_for_accessibility(window, cx);
                accessible_focus.focus(window, cx);
                let _ = owner.update(cx, |this, cx| accessible_press(this, window, cx));
            })
            .cursor_pointer()
            .px(crate::theme::CONTROL_PAD_X)
            .py(crate::theme::CONTROL_PAD_Y)
            .text_sm()
            .whitespace_nowrap()
            .rounded(crate::theme::RADIUS_CONTROL)
            .border_1()
            .border_color(rgb(crate::theme::BORDER))
            .bg(rgb(crate::theme::CONTROL_FILL))
            .text_color(rgb(crate::theme::ON_CONTROL))
            .hover(|el| el.bg(rgb(crate::theme::HOVER_CONTROL)))
            .child(label)
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| press(this, window, cx)))
    }

    /// Advance the playhead by the time since the last frame, at the chosen speed, and ask for
    /// the next frame while playing.
    fn advance(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = Instant::now();
        let elapsed = self
            .last_frame
            .map_or(0., |last| (now - last).as_secs_f32() * 1e3)
            .min(MAX_FRAME_STEP_MS);
        self.last_frame = Some(now);
        self.playhead += elapsed * SPEEDS[self.speed];
        let end = self.end();
        if self.repeat && self.playhead >= end + REPEAT_HOLD_MS {
            // Starts again after a moment on the finished plate. The chunks empty from outside
            // this draw, before the next frame.
            self.playhead = 0.;
            let this = cx.entity().downgrade();
            window.on_next_frame(move |_, cx| {
                let _ = this.update(cx, |this, cx| this.sync_chunks(0., cx));
            });
        } else if !self.repeat && self.playhead >= end {
            self.playhead = end;
            self.stop(window, cx);
            self.status = format!("Finished. {}", self.stroke_status()).into();
        }
        if self.playing {
            window.request_animation_frame();
        }
    }

    fn record_frame(&mut self, now: Instant, finished: usize, paths: usize) {
        let probe = self.probe.get();
        let Some(log) = &mut self.log else { return };
        if let Some((start, finished, paths)) = log.previous {
            let end = probe.filter(|&p| p >= start).unwrap_or(start);
            log.frames.push(serde_json::json!({
                "t": (start - log.opened).as_secs_f64() * 1e3,
                "dt": (now - start).as_secs_f64() * 1e3,
                "cpu": (end - start).as_secs_f64() * 1e3,
                "finished": finished,
                "paths": paths,
            }));
        }
        log.previous = self.playing.then_some((now, finished, paths));
    }

    /// The plate's size in pixels, fitted to the width and height the lesson gave.
    fn plate_size(&self) -> (f32, f32) {
        let (w, h) = self.source.plate();
        let scale = (self.width / w).min(self.max_plate_height / h);
        (w * scale, h * scale)
    }

    fn want_grain(&mut self, size: (f32, f32), window: &Window, cx: &mut Context<Self>) {
        let scale = window.scale_factor();
        let key = (
            (size.0 * scale).round() as u32,
            (size.1 * scale).round() as u32,
        );
        if key.0 == 0 || key.1 == 0 || self.grain.as_ref().is_some_and(|(k, _)| *k == key) {
            return;
        }
        if self.grain_wanted == Some(key) {
            return;
        }
        self.grain_wanted = Some(key);
        let task = cx
            .background_executor()
            .spawn(async move { grain_image(key.0, key.1, scale) });
        cx.spawn(async move |this, cx| {
            let image = task.await;
            let _ = this.update(cx, |this, cx| {
                if this.grain_wanted == Some(key) {
                    this.grain = Some((key, image));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// The plate: cached chunks of finished strokes, the strokes in progress, the paper grain,
    /// then the pencil glyph and gaze dot.
    fn stroke_plate(
        &self,
        recording: &Recording,
        t: f32,
        moving: bool,
        size: (f32, f32),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Vec<AnyElement>, usize) {
        let reflected = self.left_hand;
        let mut layers = Vec::new();
        if let Some(backdrop) = &self.backdrop {
            layers.push(
                backdrop
                    .clone()
                    .cached(StyleRefinement::default().absolute().inset_0())
                    .into_any_element(),
            );
        }
        if recording.lights.iter().any(|l| l.shown(t)) {
            let (source, plate) = (self.source.clone(), recording.plate);
            layers.push(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let recording = source.recording.as_ref().expect("recorded");
                        paint_lights(recording, t, Place::of(bounds, plate, reflected), window)
                    },
                )
                .absolute()
                .inset_0()
                .into_any_element(),
            );
        }
        let mut live: Vec<usize> = Vec::new();
        let mut held = 0;
        for chunk in &self.chunks {
            let c = chunk.read(cx);
            let range = c.first..(c.first + CHUNK).min(recording.marks.len());
            let want = held_prefix(recording, c.first, t);
            if c.shown <= want {
                layers.push(
                    chunk
                        .clone()
                        .cached(StyleRefinement::default().absolute().inset_0())
                        .into_any_element(),
                );
                held += c.shown;
                live.extend(
                    range
                        .clone()
                        .skip(c.shown)
                        .filter(|&i| recording.marks[i].end <= t),
                );
            } else {
                // Holding strokes not drawn yet: leave the chunk out until it is redrawn.
                live.extend(range.clone().filter(|&i| recording.marks[i].end <= t));
            }
            if c.shown != want {
                // Notify outside the draw, so the chunk is drawn again for the next frame. A
                // finished stroke stays in the live layer until then, so it never blinks out.
                let chunk = chunk.clone();
                window.on_next_frame(move |_, cx| {
                    chunk.update(cx, |c, cx| {
                        if c.shown != want {
                            c.shown = want;
                            cx.notify()
                        }
                    })
                });
            }
        }
        let drawing: Vec<(usize, f32)> = recording
            .marks
            .iter()
            .enumerate()
            .filter(|(_, m)| m.start <= t && t < m.end)
            .map(|(i, m)| (i, m.at(t)))
            .collect();
        let paths = RIBBONS * (recording.backdrop.len() + held + live.len() + drawing.len());
        let (store, source, plate) = (self.store.clone(), self.source.clone(), recording.plate);
        layers.push(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let place = Place::of(bounds, plate, reflected);
                    store.borrow_mut().paint(live.into_iter(), place, window);
                    let marks = &source.recording.as_ref().expect("recorded").marks;
                    for (i, u) in drawing {
                        for (path, colour) in mark_paths(&marks[i], Some(u), place) {
                            window.paint_path(path, colour)
                        }
                    }
                },
            )
            .absolute()
            .inset_0()
            .into_any_element(),
        );
        if let Some((_, grain)) = &self.grain {
            layers.push(
                img(grain.clone())
                    .absolute()
                    .left_0()
                    .top_0()
                    .w(px(size.0))
                    .h(px(size.1))
                    .into_any_element(),
            );
        }
        let tip = moving
            .then(|| recording.drawing(t))
            .flatten()
            .and_then(|m| {
                m.tip(m.at(t))
                    .map(|(tip, direction)| (tip, direction, m.lead))
            });
        let gaze = recording.gaze(t);
        if tip.is_some() || gaze.is_some() {
            layers.push(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let place = Place::of(bounds, plate, reflected);
                        if let Some((x, y)) = gaze {
                            gaze_dot(window, place.point(x, y));
                        }
                        if let Some((tip, _, lead)) = tip {
                            pencil(window, place.point(tip.x, tip.y), lead, reflected);
                        }
                    },
                )
                .absolute()
                .inset_0()
                .into_any_element(),
            );
        }
        (layers, paths)
    }

    fn scrubber_view(
        &self,
        share: f32,
        value: String,
        moving: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let bounds = self.scrubber.clone();
        let (step, max) = if moving {
            (
                self.source
                    .recording
                    .as_ref()
                    .map_or(1., |r| r.end / r.stops.len().max(1) as f32 / 1000.),
                self.end() / 1000.,
            )
        } else {
            (1., self.source.stills.len() as f32)
        };
        let now = if moving {
            self.playhead.min(self.end()) / 1000.
        } else {
            (self.still + 1) as f32
        };
        let increment = cx.entity().downgrade();
        let decrement = increment.clone();
        let track_width = self.width;
        div()
            .id("demo-scrubber")
            .track_focus(&self.scrub_focus)
            .child(self.follow_focus(&self.scrub_focus))
            .role(Role::Slider)
            .aria_label(if moving {
                "Demonstration position"
            } else {
                "Still"
            })
            .aria_numeric_value(now as f64)
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(max as f64)
            .aria_numeric_value_step(step as f64)
            .aria_value(value)
            .on_a11y_action(AccessibleAction::Increment, move |_, window, cx| {
                let _ = increment.update(cx, |this, cx| this.step(true, window, cx));
            })
            .on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| {
                let _ = decrement.update(cx, |this, cx| this.step(false, window, cx));
            })
            .relative()
            .w(px(track_width))
            .h(px(20.))
            .flex_none()
            .cursor_pointer()
            .border_2()
            .border_color(transparent_black())
            .rounded(crate::theme::RADIUS_CONTROL)
            .focus(|style| style.border_color(rgb(crate::theme::FOCUS_RING)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    this.seek_at(event.position, window, cx)
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                if event.pressed_button == Some(MouseButton::Left) {
                    this.seek_at(event.position, window, cx)
                }
            }))
            .child(
                canvas(
                    move |b, _, _| bounds.record(b),
                    move |b, _, window, _| {
                        let left = f32::from(b.left()) + 6.;
                        let width = f32::from(b.size.width) - 12.;
                        let middle = f32::from(b.center().y);
                        let bar = |from: f32, to: f32, thick: f32| {
                            Bounds::from_corners(
                                point(px(from), px(middle - thick / 2.)),
                                point(px(to), px(middle + thick / 2.)),
                            )
                        };
                        let at = left + width * share;
                        let rail = bar(left, left + width, 2.);
                        window.paint_quad(fill(rail, rgb(crate::theme::DEMO_TRACK)));
                        window.paint_quad(fill(bar(left, at, 4.), rgb(crate::theme::DEMO_PLAYED)));
                        crate::canvas::dot(
                            window,
                            point(px(at), px(middle)),
                            6.,
                            crate::theme::DEMO_PLAYED,
                        );
                    },
                )
                .absolute()
                .inset_0(),
            )
    }

    fn seek_at(&mut self, position: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(b) = self.scrubber.get() else { return };
        let width = f32::from(b.size.width) - 12.;
        if width <= 0. {
            return;
        }
        self.seek(
            (f32::from(position.x) - f32::from(b.left()) - 6.) / width,
            window,
            cx,
        );
    }
}

/// Where a demonstration opens: the still on show under stills, and the playhead under motion.
/// With no `start` that is the first still and the very beginning; with one, that still and its
/// time, so the plate is drawn up to the part the step teaches.
fn opening(source: &Source, start: Option<usize>) -> (usize, f32) {
    let still = start
        .unwrap_or(0)
        .min(source.stills.len().saturating_sub(1));
    let playhead = match source.stills.get(still).map(|s| &s.frame) {
        Some(Frame::At(t)) if start.is_some() => *t,
        _ => 0.,
    };
    (still, playhead)
}

/// How many leading strokes of the chunk starting at `first` are finished at `t`.
fn held_prefix(recording: &Recording, first: usize, t: f32) -> usize {
    recording.marks[first..(first + CHUNK).min(recording.marks.len())]
        .iter()
        .take_while(|m| m.end <= t)
        .count()
}

/// The gaze dot: a blue ring with a centre, where the illustrator is looking.
fn gaze_dot(window: &mut Window, at: Point<Pixels>) {
    crate::canvas::ring(window, at, 9., crate::theme::DEMO_HALO);
    crate::canvas::ring(window, at, 8., crate::theme::DEMO_GUIDE);
    crate::canvas::dot(window, at, 2.5, crate::theme::DEMO_GUIDE);
}

/// The pencil glyph leading the stroke, its point at `tip`. The body runs back toward a right
/// hand, below and to the right. Held for the point it stands steeply and looks short; held for
/// the side of the lead it lies nearly flat and looks long.
fn pencil(window: &mut Window, tip: Point<Pixels>, lead: Lead, reflected: bool) {
    let (angle, length): (f32, f32) = match lead {
        Lead::Point => (52f32.to_radians(), 30.),
        Lead::Side => (18f32.to_radians(), 62.),
    };
    let along = (angle.cos(), angle.sin());
    let across = (-along.1, along.0);
    let half = 4.;
    let cone = 10.;
    let at = |a: f32, c: f32| {
        tip + point(
            px((if reflected { -1. } else { 1. }) * (along.0 * a + across.0 * c)),
            px(along.1 * a + across.1 * c),
        )
    };
    let outline = [
        at(0., 0.),
        at(cone, half),
        at(cone + length, half),
        at(cone + length, -half),
        at(cone, -half),
        at(0., 0.),
    ];
    let mut body = PathBuilder::fill();
    body.move_to(outline[0]);
    for &p in &outline[1..] {
        body.line_to(p);
    }
    body.close();
    if let Ok(path) = body.build() {
        let mut wash = rgb(crate::theme::DEMO_HALO);
        wash.a = 0.75;
        window.paint_path(path, wash);
    }
    crate::canvas::stroke(window, &outline, crate::theme::DEMO_GUIDE, 1.5);
    // The sharpened wood's edge and the lead.
    crate::canvas::stroke(
        window,
        &[at(cone, half), at(cone, -half)],
        crate::theme::DEMO_GUIDE,
        1.,
    );
    crate::canvas::dot(window, at(1.5, 0.), 1.5, crate::theme::DEMO_GUIDE);
}

/// "light", "medium" or "firm": the pencil's pressure in words, or "lifted".
fn pressure_words(pressure: Option<f32>) -> &'static str {
    match pressure {
        None => "lifted",
        Some(p) if p < 0.05 => "lifted",
        Some(p) if p < 0.35 => "light",
        Some(p) if p < 0.7 => "medium",
        Some(_) => "firm",
    }
}

impl Render for TechniqueDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let started = Instant::now();
        let moving = self.moving(cx);
        if self.playing && !moving {
            // Reduced motion turned on, or the stills were chosen, while playing.
            self.stop(window, cx);
        }
        if self.was_moving.is_some_and(|was| was != moving) {
            // The status spoke of strokes and now stills show, or the other way round.
            self.status = if moving {
                self.stroke_status().into()
            } else {
                self.still_status().into()
            };
        }
        self.was_moving = Some(moving);
        if self.playing {
            self.advance(window, cx);
        }
        let t = self.shown_time(moving);
        let size = self.plate_size();
        let source = self.source.clone();
        let (layers, paths) = match (&source.recording, t) {
            (Some(recording), Some(t)) => {
                if let Some(d) = &recording.dissolve {
                    let layer = |file: PathBuf, opacity| {
                        img(crate::handedness::raster(file, self.left_hand))
                            .absolute()
                            .inset_0()
                            .size_full()
                            .object_fit(ObjectFit::Contain)
                            .opacity(opacity)
                            .into_any_element()
                    };
                    (
                        vec![
                            layer(d.sharp_file.clone(), 1.),
                            layer(d.grouped_file.clone(), d.mix_at(t)),
                        ],
                        0,
                    )
                } else {
                    self.want_grain(size, window, cx);
                    self.stroke_plate(recording, t, moving, size, window, cx)
                }
            }
            _ => (Vec::new(), 0),
        };
        let finished = match (&source.recording, t) {
            (Some(r), Some(t)) => r.finished(t),
            _ => 0,
        };
        self.record_frame(started, finished, paths);
        let still = source.stills.get(self.still);
        let photo = match still.map(|s| &s.frame) {
            Some(Frame::Photo { right, left }) => {
                Some(if self.left_hand { left } else { right }.clone())
            }
            _ => None,
        };
        let recording = source.recording.as_ref();
        let caption: SharedString = if moving {
            recording
                .and_then(|r| r.caption(t.unwrap_or(0.)))
                .map(|s| source.words(&s, self.left_hand))
                .unwrap_or_default()
        } else {
            still
                .map(|s| {
                    if recording.is_none() {
                        format!(
                            "{} {}",
                            self.still_status(),
                            source.words(&s.text, self.left_hand)
                        )
                        .into()
                    } else {
                        source.words(&s.text, self.left_hand)
                    }
                })
                .unwrap_or_default()
        };
        let alternative: SharedString = if moving {
            format!(
                "{}: {}",
                source.title,
                source.words(&source.description, self.left_hand)
            )
            .into()
        } else {
            still
                .map(|s| source.words(&s.text, self.left_hand))
                .unwrap_or_else(|| source.title.clone())
        };
        let plate = picture("demo-plate", alternative)
            .track_focus(&self.plate_focus)
            .child(self.follow_focus(&self.plate_focus))
            .relative()
            .overflow_hidden()
            .w(px(size.0))
            .h(px(size.1))
            .bg(rgb(crate::theme::DEMO_PAPER))
            .border_1()
            .border_color(rgb(crate::theme::BORDER))
            .focus(|style| style.border_color(rgb(crate::theme::FOCUS_RING)))
            .children(layers)
            .when_some(photo, |plate, file| {
                plate.child(
                    img(file)
                        .absolute()
                        .inset_0()
                        .size_full()
                        .object_fit(ObjectFit::Contain),
                )
            });
        let pressure = moving
            .then(|| recording.zip(t))
            .flatten()
            .and_then(|(r, t)| r.drawing(t).and_then(|m| m.tip(m.at(t))))
            .map(|(tip, _)| tip.pressure);
        let (share, value) = match (moving, recording) {
            (true, Some(r)) => (
                if r.end > 0. {
                    self.playhead.min(r.end) / r.end
                } else {
                    0.
                },
                format!(
                    "{:.1} of {:.1} seconds, stroke {} of {}",
                    self.playhead.min(r.end) / 1000.,
                    r.end / 1000.,
                    r.started(self.playhead),
                    r.marks.len()
                ),
            ),
            _ => (
                self.still as f32 / source.stills.len().saturating_sub(1).max(1) as f32,
                self.still_status(),
            ),
        };
        let scrubber = self.scrubber_view(share, value, moving, cx);
        let reduced = cx.reduce_motion() && recording.is_some();
        let mut controls = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(crate::theme::GAP_ROW)
            .w(px(self.width));
        if moving {
            let tonal = recording.is_some_and(|r| r.dissolve.is_some());
            let previous = if tonal {
                "Previous view"
            } else {
                "Previous stroke"
            };
            let next = if tonal { "Next view" } else { "Next stroke" };
            let play = if self.playing { "Pause" } else { "Play" };
            controls = controls
                .child(self.button("demo-play", play, cx, |this, window, cx| {
                    this.toggle_play(window, cx)
                }))
                .child(self.button("demo-previous", previous, cx, |this, w, cx| {
                    this.step(false, w, cx)
                }))
                .child(self.button("demo-next", next, cx, |this, w, cx| this.step(true, w, cx)))
                .when(next_speed(self.speed, false).is_some(), |row| {
                    row.child(self.button("demo-slower", "Slower", cx, |this, _, cx| {
                        this.change_speed(false, cx)
                    }))
                })
                .child(div().text_sm().child(words(
                    "demo-speed",
                    format!("Speed: {}", SPEED_NAMES[self.speed]),
                )))
                .when(next_speed(self.speed, true).is_some(), |row| {
                    row.child(self.button("demo-faster", "Faster", cx, |this, _, cx| {
                        this.change_speed(true, cx)
                    }))
                })
                .child(
                    self.button(
                        "demo-repeat",
                        if self.repeat {
                            "Repeat on"
                        } else {
                            "Repeat off"
                        },
                        cx,
                        |this, _, cx| this.toggle_repeat(cx),
                    )
                    .studio_pressed(self.repeat),
                )
                .child(
                    self.button("demo-stills", "Show stills", cx, |this, w, cx| {
                        this.toggle_stills(w, cx)
                    }),
                );
        } else {
            let (back, next) = if recording.is_some() {
                ("Previous still", "Next still")
            } else {
                ("Previous photo", "Next photo")
            };
            controls = controls
                .child(self.button("demo-previous", back, cx, |this, w, cx| {
                    this.step(false, w, cx)
                }))
                .child(self.button("demo-next", next, cx, |this, w, cx| this.step(true, w, cx)))
                .when(recording.is_some(), |row| {
                    row.child(
                        div()
                            .text_sm()
                            .child(words("demo-position", self.still_status())),
                    )
                })
                .when(recording.is_none(), |row| {
                    row.child(self.button(
                        "demo-hand",
                        if self.left_hand {
                            "Show right hand"
                        } else {
                            "Show left hand"
                        },
                        cx,
                        |this, _, cx| {
                            this.left_hand = !this.left_hand;
                            cx.notify();
                        },
                    ))
                })
                .when(!source.stills_only && !reduced, |row| {
                    row.child(
                        self.button("demo-stills", "Show motion", cx, |this, w, cx| {
                            this.toggle_stills(w, cx)
                        }),
                    )
                });
        }
        let probe = self.probe.clone();
        let width = px(self.width);
        group("technique-demo", format!("Demonstration: {}", source.title))
            .key_context(DEMO_CONTEXT)
            .on_action(cx.listener(|this, _: &DemoPlayPause, window, cx| this.play_key(window, cx)))
            .on_action(
                cx.listener(|this, _: &DemoPreviousStroke, window, cx| {
                    this.step(false, window, cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &DemoNextStroke, window, cx| this.step(true, window, cx)),
            )
            .on_action(cx.listener(|this, _: &DemoBack, window, cx| this.scrub(false, window, cx)))
            .on_action(
                cx.listener(|this, _: &DemoForward, window, cx| this.scrub(true, window, cx)),
            )
            .on_action(
                cx.listener(|this, _: &DemoStart, window, cx| this.go_to_end(false, window, cx)),
            )
            .on_action(
                cx.listener(|this, _: &DemoEnd, window, cx| this.go_to_end(true, window, cx)),
            )
            .on_action(cx.listener(|this, _: &DemoFaster, _, cx| this.change_speed(true, cx)))
            .on_action(cx.listener(|this, _: &DemoSlower, _, cx| this.change_speed(false, cx)))
            .w(width)
            .flex_none()
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_ROW)
            .child(
                heading("demo-title", 3, format!("Demonstration: {}", source.title))
                    .text_sm()
                    .font_weight(FontWeight::BOLD),
            )
            .child(plate)
            .when(moving, |el| {
                // The pressure bar swells and thins with the pencil's pressure.
                let thick = pressure.map_or(0., |p| 2. + 8. * p.clamp(0., 1.));
                el.child(
                    picture(
                        "demo-pressure",
                        format!("Pencil pressure: {}", pressure_words(pressure)),
                    )
                    .w(px(size.0))
                    .h(px(12.))
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .w_full()
                            .h(px(1.))
                            .bg(rgb(crate::theme::DEMO_TRACK))
                            .flex()
                            .items_center()
                            .child(
                                div()
                                    .w_full()
                                    .h(px(thick))
                                    .rounded(crate::theme::RADIUS_CONTROL)
                                    .bg(rgb(crate::theme::DEMO_GUIDE)),
                            ),
                    ),
                )
            })
            // The caption per stroke, or the still's text step: announced as it changes.
            .child(status("demo-caption", caption).w(width).text_base())
            .when(reduced, |el| {
                el.child(div().w(width).text_sm().child(words(
                    "demo-reduced",
                    "Reduced motion is on, so this demonstration shows its stills.",
                )))
            })
            .child(scrubber)
            .child(controls)
            .when(source.smudge_advice, |el| {
                el.child(
                    div()
                        .text_sm()
                        .child(words("demo-smudge-advice", smudge_advice(self.left_hand))),
                )
            })
            .when(
                separate_status(self.status.as_ref(), moving, &self.still_status()),
                |el| {
                    el.child(
                        status("demo-status", self.status.clone())
                            .w(width)
                            .text_sm(),
                    )
                },
            )
            .child(
                canvas(
                    |_, _, _| (),
                    move |_, _, _, _| probe.set(Some(Instant::now())),
                )
                .absolute()
                .size_0(),
            )
    }
}

// Stills for the reading view and the printed card.

/// The recording at `t` as SVG named `label`: the backdrop, then the highlights shown at `t`,
/// then each stroke's core ribbon as one polygon at the tone its four paths build together, and
/// the gaze ring where the illustrator looks, so a printed card keeps the looking.
fn still_svg(recording: &Recording, t: f32, label: &str) -> String {
    let (w, h) = recording.plate;
    if let Some(d) = &recording.dissolve {
        let (Ok(sharp), Ok(grouped)) = (
            crate::printing::photo_data_url(&d.sharp_file),
            crate::printing::photo_data_url(&d.grouped_file),
        ) else {
            return format!("<p>{}</p>", html(label));
        };
        return format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" role=\"img\" aria-label=\"{}\" viewBox=\"0 0 {w} {h}\" style=\"width:100%;max-width:36em;height:auto\"><image width=\"{w}\" height=\"{h}\" href=\"{sharp}\"/><image width=\"{w}\" height=\"{h}\" href=\"{grouped}\" opacity=\"{:.3}\"/></svg>",
            html(label),
            d.mix_at(t)
        );
    }
    let mut lights = String::new();
    for light in recording.lights.iter().filter(|l| l.shown(t)) {
        let triangles = ribbon_triangles(&light.line, light.width, light.width);
        if let Some(points) = outline(&triangles) {
            lights.push_str(&format!("<path d=\"{}\"/>", path_data(&points)));
        }
    }
    let mut body = String::new();
    let drawn = recording
        .marks
        .iter()
        .filter(|m| m.start <= t)
        .map(|m| (m, (t < m.end).then(|| m.at(t))));
    for (mark, u) in recording.backdrop.iter().map(|m| (m, None)).chain(drawn) {
        let core = &mark.ribbons[0];
        let line = match u {
            Some(u) => prefix(&core.samples, &mark.index, u),
            None => core.samples.clone(),
        };
        let triangles = ribbon_triangles(&line, core.min_width, core.max_width);
        let Some(points) = outline(&triangles) else {
            continue;
        };
        let tone = 1. - mark.ribbons.iter().map(|r| 1. - r.alpha).product::<f32>();
        body.push_str(&format!(
            "<path d=\"{}\" fill-opacity=\"{tone:.2}\"/>",
            path_data(&points)
        ));
    }
    // The reading view is a printed page: it keeps the daylight plate and marks.
    let daylight = crate::theme::Look::Daylight;
    let guide = crate::theme::DEMO_GUIDE.in_look(daylight);
    let gaze = recording.gaze(t).map_or(String::new(), |(x, y)| {
        // About as large on a card as the player's ring is on screen.
        let r = w.max(h) / 60.;
        format!(
            "<g class=\"gaze\"><circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"{r:.1}\" fill=\"none\" stroke=\"#{:06x}\" stroke-width=\"{:.2}\"/><circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"{r:.1}\" fill=\"none\" stroke=\"#{guide:06x}\" stroke-width=\"{:.2}\"/><circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"{:.2}\" fill=\"#{guide:06x}\"/></g>",
            crate::theme::DEMO_HALO.in_look(daylight),
            r * 0.45,
            r * 0.2,
            r * 0.3,
        )
    });
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" role=\"img\" aria-label=\"{}\" viewBox=\"0 0 {w} {h}\" style=\"width:100%;max-width:36em;height:auto\"><rect width=\"{w}\" height=\"{h}\" fill=\"#{:06x}\"/><g fill=\"#{guide:06x}\" fill-opacity=\"{LIGHT_ALPHA}\" stroke=\"none\">{lights}</g><g fill=\"#{:06x}\" stroke=\"none\">{body}</g>{gaze}</svg>",
        html(label),
        crate::theme::DEMO_PAPER.in_look(daylight),
        crate::theme::DEMO_GRAPHITE.in_look(daylight),
    )
}

/// SVG path data for a closed polygon.
fn path_data(points: &[(f32, f32)]) -> String {
    let mut d = String::new();
    for (k, (x, y)) in points.iter().enumerate() {
        d.push_str(&format!(
            "{}{:.1} {:.1}",
            if k == 0 { "M" } else { "L" },
            x,
            y
        ));
    }
    d.push('Z');
    d
}

/// A ribbon's outline from its triangles: down its left edge and back up its right.
fn outline(triangles: &[Triangle]) -> Option<Vec<(f32, f32)>> {
    let first = triangles.first()?;
    let (mut left, mut right) = (vec![first[0]], vec![first[1]]);
    for pair in triangles.chunks(2) {
        left.push(pair[0][2]);
        if let Some(second) = pair.get(1) {
            right.push(second[1]);
        }
    }
    right.reverse();
    left.extend(right);
    Some(left)
}

/// A demonstration for the reading view and the printed card: its stills, each with its text
/// step, and the captions it shows stroke by stroke. `level` is the heading level of its title.
#[cfg(test)]
pub(crate) fn reading_html(demo: &Demo, level: usize) -> String {
    transcript(&Source::from_demo(demo), level, false)
}

pub(crate) fn lesson_transcript(
    lesson: &studio_curriculum::Lesson,
    demo: &Demo,
    level: usize,
    left_hand: bool,
) -> String {
    transcript(&Source::for_lesson(lesson, demo), level, left_hand)
}
fn smudge_advice(left: bool) -> &'static str {
    if left {
        "Start at the right and work left. Rest the heel of your left hand on a clean slip sheet when you reach over fresh graphite."
    } else {
        "Start at the left and work right. Rest the heel of your right hand on a clean slip sheet when you reach over fresh graphite."
    }
}

fn transcript(source: &Source, level: usize, left_hand: bool) -> String {
    let count = source.stills.len();
    let mut out = format!(
        "<section class=\"demonstration\" aria-label=\"Demonstration: {title}\"><h{level}>Demonstration: {title}</h{level}><p>{}</p><ol class=\"stills\">",
        html(&source.words(&source.description, left_hand)),
        title = html(&source.title),
    );
    for (n, still) in source.stills.iter().enumerate() {
        let caption = source.words(&still.text, left_hand);
        let figure = match (&still.frame, &source.recording) {
            (Frame::At(t), Some(recording)) => {
                crate::handedness::orient_html(still_svg(recording, *t, &caption), left_hand)
            }
            (Frame::Photo { right, left }, _) => {
                let image = |path: &std::path::Path| {
                    crate::printing::hand_photo(path, &caption).unwrap_or_else(|_| {
                        "<p>Photograph unavailable. Follow the caption below.</p>".into()
                    })
                };
                let hands = if left_hand {
                    [("Left hand", left), ("Right hand", right)]
                } else {
                    [("Right hand", right), ("Left hand", left)]
                };
                let mut pair = String::from("<div style=\"display:flex;gap:1em;flex-wrap:wrap\">");
                for (label, path) in hands {
                    pair.push_str(&format!(
                        "<div style=\"flex:1;min-width:8em\"><strong>{label}</strong><br>{}</div>",
                        image(path)
                    ));
                }
                pair.push_str("</div>");
                pair
            }
            _ => String::new(),
        };
        out.push_str(&format!(
            "<li><figure>{figure}<figcaption>Still {} of {count}. {}</figcaption></figure></li>",
            n + 1,
            html(&caption)
        ));
    }
    out.push_str("</ol>");
    if source.smudge_advice {
        out.push_str(&format!("<p>{}</p>", smudge_advice(left_hand)));
    }
    let captions: Vec<SharedString> = source
        .recording
        .iter()
        .flat_map(|r| r.all_captions().iter().map(|(_, c)| c.clone()))
        .collect();
    if !captions.is_empty() {
        out.push_str(&format!(
            "<h{sub}>What the demonstration says as it draws</h{sub}><ol class=\"captions\">",
            sub = (level + 1).min(6)
        ));
        for caption in captions {
            out.push_str(&format!(
                "<li>{}</li>",
                html(&source.words(&caption, left_hand))
            ));
        }
        out.push_str("</ol>");
    }
    out.push_str("</section>");
    out
}

#[cfg(test)]
mod tests {
    use super::{
        Demo, Frame, Lead, Place, RIBBONS, SPEED_NAMES, SPEEDS, Source, mark_paths, opening,
        prefix, reading_html, still_svg,
    };
    use std::path::PathBuf;
    use studio_curriculum::Pack;

    #[test]
    fn reflected_plate_reverses_each_strokes_direction_about_its_own_bounds() {
        let bounds = gpui::Bounds::new(
            gpui::point(gpui::px(24.), gpui::px(36.)),
            gpui::size(gpui::px(240.), gpui::px(160.)),
        );
        let right = Place::of(bounds, (120., 80.), false);
        let left = Place::of(bounds, (120., 80.), true);
        for (x, y) in [(0., 0.), (120., 80.), (13.5, 19.)] {
            let (a, b) = (right.point(x, y), left.point(x, y));
            assert_eq!(a.x + b.x, bounds.left() + bounds.right());
            assert_eq!(a.y, b.y);
        }
        assert!(left.screen_x(12.) > left.screen_x(20.));
    }

    fn fixture() -> Pack {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../content/schema/fixtures/demo-player");
        Pack::load(root).unwrap()
    }

    fn demo<'a>(pack: &'a Pack, lesson: &str, id: &str) -> &'a Demo {
        pack.lesson(lesson).unwrap().demo(id).unwrap()
    }

    #[test]
    fn the_fixture_pack_holds_a_small_demonstration_and_one_at_the_budget() {
        let pack = fixture();
        let taper = demo(&pack, "demo-marks", "taper");
        let hatching = demo(&pack, "demo-marks", "hatching");
        assert!(taper.demonstration.strokes.len() < 20);
        assert!(!taper.demonstration.gaze.is_empty());
        assert!(
            taper
                .demonstration
                .strokes
                .iter()
                .any(|s| s.lead == Lead::Side)
        );
        assert_eq!(
            hatching.demonstration.strokes.len(),
            studio_curriculum::demo::MAX_STROKES
        );
    }

    #[test]
    fn every_stroke_is_drawn_with_at_most_four_paths() {
        let pack = fixture();
        let source = Source::from_demo(demo(&pack, "demo-marks", "hatching"));
        let recording = source.recording.as_ref().unwrap();
        let place = Place {
            reflected: false,
            x: 10.,
            y: 20.,
            scale: 2.,
        };
        let mut paths = 0;
        for mark in &recording.marks {
            assert_eq!(mark.ribbons.len(), RIBBONS);
            let built = mark_paths(mark, None, place);
            assert!(!built.is_empty() && built.len() <= RIBBONS);
            paths += built.len();
            for ribbon in &mark.ribbons {
                assert_eq!(ribbon.samples.len(), mark.index.len());
            }
        }
        assert!(paths <= studio_curriculum::demo::MAX_STROKES * RIBBONS);
    }

    #[test]
    fn stepping_stops_at_each_stroke_end_and_the_start() {
        let pack = fixture();
        let source = Source::from_demo(demo(&pack, "demo-marks", "taper"));
        let r = source.recording.as_ref().unwrap();
        let mut t = 0.;
        let mut seen = vec![];
        while t < r.end {
            t = r.next_stop(t);
            seen.push(r.finished(t));
        }
        // Each forward step finishes at least one more stroke and ends at the last.
        assert!(seen.windows(2).all(|w| w[1] > w[0]), "{seen:?}");
        assert_eq!(seen.last(), Some(&r.marks.len()));
        let mut back = 0;
        while t > 0. {
            t = r.previous_stop(t);
            back += 1;
        }
        assert_eq!(back, r.stops.len());
        assert_eq!(r.previous_stop(0.), 0.);
        assert_eq!(r.next_stop(r.end), r.end);
    }

    #[test]
    fn a_stroke_is_drawn_up_to_the_pencil_and_the_caption_follows_it() {
        let pack = fixture();
        let source = Source::from_demo(demo(&pack, "demo-marks", "taper"));
        let r = source.recording.as_ref().unwrap();
        let first = &r.marks[0];
        let middle = (first.start + first.end) / 2.;
        let core = &first.ribbons[0];
        let half = prefix(&core.samples, &first.index, first.at(middle));
        assert!(half.len() > 1 && half.len() < core.samples.len());
        assert!(
            prefix(&core.samples, &first.index, first.at(first.end)).len() == core.samples.len()
        );
        assert!(prefix(&core.samples, &first.index, -1.).is_empty());
        let (tip, (dx, dy)) = first.tip(first.at(middle)).unwrap();
        assert!((dx.hypot(dy) - 1.).abs() < 1e-3);
        assert!(tip.pressure > 0.);
        assert_eq!(r.drawing(middle).map(|m| m.start), Some(first.start));
        assert_eq!(r.caption(middle), first.caption.clone());
        // After the last stroke nothing is being drawn, and the last caption stays.
        assert!(r.drawing(r.end).is_none());
        assert!(r.caption(r.end).is_some());
    }

    #[test]
    fn the_reading_view_shows_every_still_with_its_text_step_and_every_caption() {
        let pack = fixture();
        let taper = demo(&pack, "demo-marks", "taper");
        let html = reading_html(taper, 3);
        let stills = &taper.demonstration.stills;
        assert_eq!(html.matches("<figure>").count(), stills.len());
        assert_eq!(html.matches("<svg ").count(), stills.len());
        for still in stills {
            assert!(html.contains(&escape(&still.text)), "{}", still.text);
        }
        for caption in taper
            .demonstration
            .strokes
            .iter()
            .filter_map(|s| s.caption.as_ref())
        {
            assert!(html.contains(&escape(caption)), "{caption}");
        }
        // The first still is drawn part way: fewer marks than the finished last still.
        let first = still_svg(
            Source::from_demo(taper).recording.as_ref().unwrap(),
            stills[0].at_ms as f32,
            "x",
        );
        let last = still_svg(
            Source::from_demo(taper).recording.as_ref().unwrap(),
            stills.last().unwrap().at_ms as f32,
            "x",
        );
        assert!(first.matches("<path").count() < last.matches("<path").count());
    }

    #[test]
    fn a_backdrop_is_on_the_plate_from_the_start_and_is_never_counted_or_stepped() {
        let pack = fixture();
        let looking = demo(&pack, "demo-looking", "looking");
        let file = &looking.demonstration;
        assert!(!file.backdrop.is_empty());
        let source = Source::from_demo(looking);
        let r = source.recording.as_ref().unwrap();
        assert_eq!(r.marks.len(), file.strokes.len());
        assert_eq!(r.backdrop.len(), file.backdrop.len());
        // Stepping stops only at stroke ends, and nothing counts as finished at the start.
        assert_eq!(r.finished(0.), 0);
        let first = &r.marks[0];
        let mid = (first.start + first.end) / 2.;
        assert!(r.started(mid) > r.finished(mid));
        assert!(r.stops.len() <= file.strokes.len());
        assert_eq!(r.next_stop(0.), r.marks[0].end);
        // Each backdrop mark is drawn whole, with at most four paths, at any time.
        let place = Place {
            reflected: false,
            x: 0.,
            y: 0.,
            scale: 1.,
        };
        for m in &r.backdrop {
            let built = mark_paths(m, None, place);
            assert!(!built.is_empty() && built.len() <= RIBBONS);
        }
        // The plate before the first stroke already shows the subject and the sheet.
        let before = still_svg(r, 0., "x");
        assert_eq!(before.matches("<path").count(), file.backdrop.len());
        // A timed caption speaks while the illustrator looks, before any stroke starts, and the
        // first stroke's caption takes over when it starts.
        let opening = &file.captions[0];
        assert!(r.marks[0].start > opening.at_ms as f32);
        assert_eq!(r.caption(0.).as_deref(), Some(opening.text.as_str()));
        assert_eq!(r.caption(r.marks[0].start), r.marks[0].caption.clone());
        let reading = reading_html(looking, 3);
        let first = reading.find(&escape(&opening.text)).unwrap();
        let second = reading
            .find(&escape(file.strokes[0].caption.as_ref().unwrap()))
            .unwrap();
        assert!(first < second, "captions read in time order");
    }

    #[test]
    fn stills_keep_the_gaze_ring_and_the_highlights() {
        let pack = fixture();
        let looking = demo(&pack, "demo-looking", "looking");
        let source = Source::from_demo(looking);
        let r = source.recording.as_ref().unwrap();
        let stills: Vec<String> = looking
            .demonstration
            .stills
            .iter()
            .map(|s| still_svg(r, s.at_ms as f32, &s.text))
            .collect();
        let lights = |svg: &str| {
            let group = svg.split("fill-opacity=\"0.16\"").nth(1).unwrap();
            group[..group.find("</g>").unwrap()]
                .matches("<path")
                .count()
        };
        // The ring shows where the illustrator looks on every still but the last, where the
        // file takes it off the plate.
        for svg in &stills[..stills.len() - 1] {
            assert_eq!(svg.matches("class=\"gaze\"").count(), 1, "{svg}");
        }
        assert!(!stills.last().unwrap().contains("class=\"gaze\""));
        // The cup's side lights while the drawn side is made and checked, and the drawn side
        // lights beside it during the check; neither shows before or after.
        let lit: Vec<usize> = stills.iter().map(|svg| lights(svg)).collect();
        assert_eq!(lit, [0, 1, 2, 0, 0]);
        // The reading view and the printed card use these stills.
        assert!(reading_html(looking, 3).contains("class=\"gaze\""));
        let taper = demo(&pack, "demo-marks", "taper");
        let html = reading_html(taper, 3);
        assert!(
            html.contains("class=\"gaze\""),
            "the taper's gaze track is kept"
        );
        if let Some(dir) = std::env::var_os("DLE_DEMO_STILLS_SVG_OUT") {
            let dir = PathBuf::from(dir);
            for (n, svg) in stills.iter().enumerate() {
                std::fs::write(dir.join(format!("looking-{}.svg", n + 1)), svg).unwrap();
            }
            let r = Source::from_demo(taper);
            let r = r.recording.as_ref().unwrap();
            for (n, s) in taper.demonstration.stills.iter().enumerate() {
                let svg = still_svg(r, s.at_ms as f32, &s.text);
                std::fs::write(dir.join(format!("taper-{}.svg", n + 1)), svg).unwrap();
            }
            // Any other demonstration file's stills, to look at offline.
            if let Some(file) = std::env::var_os("DLE_DEMO_STILLS_FROM") {
                let file = studio_curriculum::Demonstration::load(file.as_ref()).unwrap();
                let source = Source::recorded(&file, "", false);
                let r = source.recording.as_ref().unwrap();
                for (n, s) in file.stills.iter().enumerate() {
                    let svg = still_svg(r, s.at_ms as f32, &s.text);
                    std::fs::write(dir.join(format!("from-{}.svg", n + 1)), svg).unwrap();
                }
            }
        }
    }

    #[test]
    fn a_step_opens_its_demonstration_at_the_still_it_names() {
        let pack = fixture();
        let lesson = pack.lesson("demo-looking").unwrap();
        let looking = lesson.demo("looking").unwrap();
        let source = Source::from_demo(looking);
        let stills = &looking.demonstration.stills;
        // The first step opens at the beginning; the second at its second still, both under
        // motion (the playhead) and under stills.
        assert_eq!(lesson.steps[0].demo_still, None);
        assert_eq!(opening(&source, None), (0, 0.));
        let start = lesson.steps[1].demo_still.map(|n| n - 1);
        assert_eq!(start, Some(1));
        assert_eq!(opening(&source, start), (1, stills[1].at_ms as f32));
        // A start past the last still opens at the last.
        assert_eq!(
            opening(&source, Some(99)),
            (stills.len() - 1, stills.last().unwrap().at_ms as f32)
        );
    }

    fn escape(text: &str) -> String {
        crate::printing::escape_html(text)
    }

    #[test]
    fn photographs_step_like_stills_and_never_move() {
        let source = Source::photos(
            "Tripod grip",
            "A hand holding a pencil",
            (1..=6)
                .map(|n| {
                    (
                        PathBuf::from(format!("/tmp/grip-{n}.jpg")),
                        PathBuf::from(format!("/tmp/grip-left-{n}.jpg")),
                        format!("Step {n}"),
                    )
                })
                .collect(),
        );
        assert!(source.recording.is_none());
        assert_eq!(source.stills.len(), 6);
        assert!(
            source
                .stills
                .iter()
                .all(|s| matches!(s.frame, Frame::Photo { .. }))
        );
    }

    #[test]
    fn still_position_is_spoken_once_and_speed_controls_stop_at_each_end() {
        assert!(!super::separate_status(
            "Still 3 of 6.",
            false,
            "Still 3 of 6."
        ));
        assert!(super::separate_status(
            "Use the arrows to choose a still.",
            false,
            "Still 3 of 6."
        ));
        assert_eq!(super::next_speed(0, false), None);
        assert_eq!(super::next_speed(SPEEDS.len() - 1, true), None);
        assert_eq!(super::next_speed(1, false), Some(0));
    }

    #[test]
    fn the_speeds_run_from_a_quarter_to_full_speed() {
        assert_eq!(SPEEDS.first(), Some(&0.25));
        assert_eq!(SPEEDS.last(), Some(&1.));
        assert!(SPEEDS.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(SPEEDS.len(), SPEED_NAMES.len());
    }

    #[test]
    fn nothing_plays_until_asked_and_frames_are_asked_for_only_while_playing() {
        let source = include_str!("demo_player.rs");
        // A new demonstration is paused at its start, with repeat off.
        let new = &source[source.find("pub(crate) fn new(").unwrap()..];
        let new = &new[..new.find("\n    }\n").unwrap()];
        assert!(new.contains("playing: false") && new.contains("repeat: false"));
        // The only animation frame request is in `advance`, which runs only while playing.
        assert_eq!(source.matches(".request_animation_frame()").count(), 2);
        let render = &source[source.find("impl Render for TechniqueDemo").unwrap()..];
        assert!(render.contains("if self.playing {\n            self.advance(window, cx);"));
        // No timers: motion comes only from frames the player asks for while playing.
        assert!(!source.contains(&["Timer", "::after"].concat()));
    }
}
