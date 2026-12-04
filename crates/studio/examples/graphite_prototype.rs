//! Graphite stroke prototype (I-graphite-prototype). A test window, not a learner-facing
//! feature: it answers whether demonstrations drawn as stroke data look like pencil and hold a
//! steady frame rate, for ADR-lesson-format-2. Method and results: docs/evidence/graphite-prototype.md.
//!
//!     cargo run --locked --offline -p drawing-studio --example graphite_prototype -- [options]
//!
//! Scenes (`--scene`):
//! - `patch` (default): a hatching patch of `--strokes` strokes in three crossing layers, drawn
//!   stroke by stroke with `request_animation_frame`. Each stroke is a pressure-width core ribbon
//!   plus jittered low-alpha sub-ribbons (`--sub`, core included), each its own path, under a
//!   paper-grain overlay. Space plays and pauses, R restarts. With `--reduced-motion` nothing
//!   moves: six stills with a text step each, stepped with the arrow keys.
//! - `tone`: overlapping translucent paths, as separate paths and as one path, for reading the
//!   tone they build up from a capture.
//! - `folds`: sharp folds and self-crossings in one ribbon, at 4x geometry and at 1:1.
//! - `demo` (chosen by `--demo <file.demo.json>`): a lesson format 2 demonstration file, such as
//!   the worked examples of tools/svg-strokes, drawn with the same ribbons and grain. Nothing
//!   plays until Space; R restarts. Its caption and gaze dot follow the playhead, and with
//!   `--reduced-motion` the file's own stills and text steps are stepped with the arrow keys.
//!   Check a file with `svg-strokes check` first: this window reads it without the loader's checks.
//!
//! Measuring (`--bench <seconds>`): one second of warm-up, then the last `--animate` strokes play
//! over the others already finished, then the finished patch is redrawn every frame for the given
//! seconds. Every frame's start time and CPU paint time are written to `--out` as JSON, then the
//! window quits. `--cache` chooses how finished strokes are kept: `none` rebuilds every path each
//! frame, `paths` keeps built paths, `chunks` keeps them in cached views of `--chunk` strokes so
//! that their binned tiles are replayed rather than rebuilt.
#[allow(dead_code)]
#[path = "../src/canvas.rs"]
mod canvas;
#[allow(dead_code)]
#[path = "../src/theme.rs"]
mod theme;

use canvas::{Sample, ribbon_triangles, triangle_path};
use gpui::{prelude::*, *};
use std::{
    cell::{Cell, RefCell},
    f32::consts::PI,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

// Prototype values, not studio tokens: the pencil and paper this test window draws with.
/// HB-ish graphite: a warm dark grey, never black.
const GRAPHITE: u32 = 0x2e2d2b;
/// Drawing paper, also the colour of the grain overlay that knocks graphite back in the tooth.
const PAPER: u32 = 0xfdfbf4;
const PLATE_W: f32 = 900.;
const PLATE_H: f32 = 560.;
/// The gaze dot of a demonstration file.
const GAZE: u32 = 0x2f6d9e;

actions!(
    graphite_prototype,
    [TogglePlay, Restart, NextStill, PreviousStill]
);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Scene {
    Patch,
    Tone,
    Folds,
    Demo,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Cache {
    None,
    Paths,
    Chunks,
}

#[derive(Clone, Debug)]
struct Opts {
    scene: Scene,
    strokes: usize,
    sub: usize,
    cache: Cache,
    chunk: usize,
    stroke_ms: f32,
    gap_ms: f32,
    animate: Option<usize>,
    freeze: Option<f32>,
    bench: Option<f32>,
    out: Option<String>,
    reduced_motion: bool,
    grain: bool,
    display: Option<usize>,
    width: f32,
    height: f32,
    seed: u64,
    demo: Option<String>,
}

impl Opts {
    fn parse() -> Self {
        let mut o = Opts {
            scene: Scene::Patch,
            strokes: 300,
            sub: 4,
            cache: Cache::Chunks,
            chunk: 25,
            stroke_ms: 260.,
            gap_ms: 90.,
            animate: None,
            freeze: None,
            bench: None,
            out: None,
            reduced_motion: false,
            grain: true,
            display: None,
            width: 980.,
            height: 720.,
            seed: 7,
            demo: None,
        };
        let args: Vec<String> = std::env::args().skip(1).collect();
        let mut i = 0;
        while i < args.len() {
            let value = || args.get(i + 1).cloned().expect("option needs a value");
            let number = |v: String| v.parse::<f32>().expect("a number");
            match args[i].as_str() {
                "--scene" => {
                    o.scene = match value().as_str() {
                        "patch" => Scene::Patch,
                        "tone" => Scene::Tone,
                        "folds" => Scene::Folds,
                        other => panic!("unknown scene {other}"),
                    };
                    i += 1
                }
                "--strokes" => (o.strokes, i) = (number(value()) as usize, i + 1),
                "--sub" => (o.sub, i) = ((number(value()) as usize).max(1), i + 1),
                "--cache" => {
                    o.cache = match value().as_str() {
                        "none" => Cache::None,
                        "paths" => Cache::Paths,
                        "chunks" => Cache::Chunks,
                        other => panic!("unknown cache {other}"),
                    };
                    i += 1
                }
                "--chunk" => (o.chunk, i) = ((number(value()) as usize).max(1), i + 1),
                "--stroke-ms" => (o.stroke_ms, i) = (number(value()), i + 1),
                "--gap-ms" => (o.gap_ms, i) = (number(value()), i + 1),
                "--animate" => (o.animate, i) = (Some(number(value()) as usize), i + 1),
                "--freeze" => (o.freeze, i) = (Some(number(value()).clamp(0., 1.)), i + 1),
                "--bench" => (o.bench, i) = (Some(number(value())), i + 1),
                "--out" => (o.out, i) = (Some(value()), i + 1),
                "--display" => (o.display, i) = (Some(number(value()) as usize), i + 1),
                "--width" => (o.width, i) = (number(value()), i + 1),
                "--height" => (o.height, i) = (number(value()), i + 1),
                "--seed" => (o.seed, i) = (number(value()) as u64, i + 1),
                "--demo" => (o.demo, o.scene, i) = (Some(value()), Scene::Demo, i + 1),
                "--reduced-motion" => o.reduced_motion = true,
                "--no-grain" => o.grain = false,
                other => panic!("unknown option {other}"),
            }
            i += 1;
        }
        o
    }
}

/// splitmix64: a small deterministic generator, so every run draws the same patch.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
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

/// Smooth value noise with features about `cell` units across.
fn value_noise(x: f32, y: f32, cell_x: f32, cell_y: f32, seed: u32) -> f32 {
    let (fx, fy) = (x / cell_x, y / cell_y);
    let (ix, iy) = (fx.floor() as i32, fy.floor() as i32);
    let (tx, ty) = (fx - ix as f32, fy - iy as f32);
    let s = |t: f32| t * t * (3. - 2. * t);
    let (sx, sy) = (s(tx), s(ty));
    let a = hash2(ix, iy, seed) + (hash2(ix + 1, iy, seed) - hash2(ix, iy, seed)) * sx;
    let b = hash2(ix, iy + 1, seed) + (hash2(ix + 1, iy + 1, seed) - hash2(ix, iy + 1, seed)) * sx;
    a + (b - a) * sy
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// One path of a stroke: the core or a jittered sub-ribbon.
#[derive(Clone)]
struct Ribbon {
    samples: Vec<Sample>,
    min_width: f32,
    max_width: f32,
    alpha: f32,
}

#[derive(Clone)]
struct Stroke {
    ribbons: Vec<Ribbon>,
    start: f32,
    duration: f32,
    /// Ease the pencil in and out. A demonstration file spaces its own points instead: its
    /// pencil moves at a uniform pace by point index.
    eased: bool,
}

fn ink(alpha: f32) -> Rgba {
    let mut c = rgb(GRAPHITE);
    c.a = alpha;
    c
}

/// The first `u` (0 to 1) of a polyline by sample index, ending on an interpolated sample.
fn prefix(samples: &[Sample], u: f32) -> Vec<Sample> {
    let n = samples.len();
    if n < 2 || u >= 1. {
        return samples.to_vec();
    }
    let f = u.max(0.) * (n - 1) as f32;
    let k = f.floor() as usize;
    let mut v = samples[..=k].to_vec();
    let r = f - k as f32;
    let (a, b) = (samples[k], samples[k + 1]);
    v.push(Sample {
        x: a.x + (b.x - a.x) * r,
        y: a.y + (b.y - a.y) * r,
        pressure: a.pressure + (b.pressure - a.pressure) * r,
    });
    v
}

fn ribbon_path(samples: &[Sample], origin: (f32, f32), min_w: f32, max_w: f32) -> Option<Path> {
    let shifted: Vec<Sample> = samples
        .iter()
        .map(|s| Sample {
            x: s.x + origin.0,
            y: s.y + origin.1,
            pressure: s.pressure,
        })
        .collect();
    triangle_path(&ribbon_triangles(&shifted, min_w, max_w))
}

/// Every sub-ribbon of a stroke as its own path, drawn up to `progress`.
fn stroke_paths(stroke: &Stroke, origin: (f32, f32), progress: f32) -> Vec<(Path, Rgba)> {
    let p = progress.clamp(0., 1.);
    let u = if stroke.eased {
        0.5 - 0.5 * (PI * p).cos()
    } else {
        p
    };
    stroke
        .ribbons
        .iter()
        .filter_map(|r| {
            let s = prefix(&r.samples, u);
            ribbon_path(&s, origin, r.min_width, r.max_width).map(|p| (p, ink(r.alpha)))
        })
        .collect()
}

/// A hatching stroke from `start` along `dir` for `length` px, with a slight bow and wobble, a
/// quick press at the start and a lift-off taper; `sub` paths, the first the core.
fn hatch_stroke(
    rng: &mut Rng,
    start: (f32, f32),
    dir: (f32, f32),
    length: f32,
    strength: f32,
    sub: usize,
) -> Vec<Ribbon> {
    let n = ((length / 3.).round() as usize).max(8);
    let normal = (-dir.1, dir.0);
    let bow = rng.range(-2.5, 2.5);
    let wobble_seed = rng.next() as u32;
    let centre: Vec<(f32, f32, f32)> = (0..n)
        .map(|i| {
            let t = i as f32 / (n - 1) as f32;
            let off = bow * 4. * t * (1. - t)
                + 0.5 * (value_noise(t * length, 0., 22., 1., wobble_seed) - 0.5);
            let pressure = (0.55 + 0.45 * smoothstep(0., 0.14, t))
                * (1. - smoothstep(0.42, 1., t)).powf(0.8)
                * strength;
            (
                start.0 + dir.0 * length * t + normal.0 * off,
                start.1 + dir.1 * length * t + normal.1 * off,
                pressure,
            )
        })
        .collect();
    (0..sub)
        .map(|j| {
            if j == 0 {
                return Ribbon {
                    samples: centre
                        .iter()
                        .map(|&(x, y, p)| Sample { x, y, pressure: p })
                        .collect(),
                    min_width: 0.3,
                    max_width: 1.7,
                    alpha: 0.34,
                };
            }
            let base = rng.range(-0.85, 0.85);
            let scale = rng.range(0.55, 1.0);
            let (head, tail) = (rng.range(0., 0.12), rng.range(0.75, 1.));
            let seed = rng.next() as u32;
            let samples = centre
                .iter()
                .enumerate()
                .map(|(i, &(x, y, p))| {
                    let t = i as f32 / (n - 1) as f32;
                    let jitter = 0.5 * (value_noise(t * length, 0., 6., 1., seed) - 0.5);
                    let skip = 0.45 + 0.75 * value_noise(t * length, 3., 4., 1., seed ^ 0x55);
                    let ends =
                        smoothstep(head, head + 0.08, t) * (1. - smoothstep(tail - 0.1, tail, t));
                    let off = base + jitter;
                    Sample {
                        x: x + normal.0 * off,
                        y: y + normal.1 * off,
                        pressure: (p * scale * skip * ends).clamp(0., 1.),
                    }
                })
                .collect();
            Ribbon {
                samples,
                min_width: 0.,
                max_width: rng.range(0.8, 1.2),
                alpha: rng.range(0.12, 0.2),
            }
        })
        .collect()
}

/// The range of `t` for which `base + dir * t` lies inside the rectangle `lo..hi`.
fn chord(base: (f32, f32), dir: (f32, f32), lo: (f32, f32), hi: (f32, f32)) -> (f32, f32) {
    let (mut t0, mut t1) = (-1e4f32, 1e4f32);
    for (p, d, lo, hi) in [(base.0, dir.0, lo.0, hi.0), (base.1, dir.1, lo.1, hi.1)] {
        if d.abs() > 1e-6 {
            let (a0, a1) = ((lo - p) / d, (hi - p) / d);
            t0 = t0.max(a0.min(a1));
            t1 = t1.min(a0.max(a1));
        } else if p < lo || p > hi {
            return (0., 0.);
        }
    }
    (t0, t1)
}

/// The patch: three crossing layers over a 380 x 230 rectangle, the second over its left two
/// thirds and the third over its left third, so layering alone makes three values.
fn hatching(opts: &Opts) -> Vec<Stroke> {
    let n = opts.strokes;
    let (x0, y0, w, h) = (260., 165., 380., 230.);
    let layers = [
        (-58f32, 1.0f32, 0.55f32),
        (-14., 0.66, 0.28),
        (32., 0.33, 0.17),
    ];
    let mut rng = Rng(opts.seed);
    let mut out: Vec<Vec<Ribbon>> = Vec::new();
    let mut assigned = 0;
    for (li, &(angle, cover, share)) in layers.iter().enumerate() {
        let target = if li == layers.len() - 1 {
            n - assigned
        } else {
            ((n as f32) * share).round() as usize
        };
        assigned += target;
        if target == 0 {
            continue;
        }
        let a = angle.to_radians();
        let dir = (a.cos(), a.sin());
        let normal = (-dir.1, dir.0);
        let (rx0, rx1, ry0, ry1) = (x0, x0 + w * cover, y0, y0 + h);
        // Rows square to `normal`, `spacing` apart, each broken into strokes along its chord.
        let rows = |spacing: f32| {
            let mut layer = Vec::new();
            let corners = [(rx0, ry0), (rx1, ry0), (rx0, ry1), (rx1, ry1)];
            let proj = |p: (f32, f32)| p.0 * normal.0 + p.1 * normal.1;
            let (cmin, cmax) = corners.iter().fold((f32::MAX, f32::MIN), |(lo, hi), &p| {
                (lo.min(proj(p)), hi.max(proj(p)))
            });
            let mut c = cmin + spacing * 0.5;
            let mut row_rng = Rng(opts.seed ^ ((li as u64 + 1) * 0x1234_5678));
            while c < cmax {
                let base = (normal.0 * c, normal.1 * c);
                let (t0, t1) = chord(base, dir, (rx0, ry0), (rx1, ry1));
                let mut t = t0 + row_rng.range(-30., 0.);
                while t < t1 - 14. {
                    let len = row_rng.range(55., 85.);
                    let (s, e) = (t.max(t0), (t + len).min(t1));
                    if e - s > 16. {
                        let jitter = row_rng.range(-0.25, 0.25) * spacing.min(4.);
                        let at = (
                            base.0 + dir.0 * s + normal.0 * jitter,
                            base.1 + dir.1 * s + normal.1 * jitter,
                        );
                        layer.push((at, e - s));
                    }
                    t += len + row_rng.range(-6., 4.);
                }
                c += spacing;
            }
            layer
        };
        // The widest spacing that still gives `target` strokes.
        let (mut lo, mut hi) = (0.2f32, 200f32);
        for _ in 0..40 {
            let mid = (lo + hi) / 2.;
            if rows(mid).len() >= target {
                lo = mid
            } else {
                hi = mid
            }
        }
        let mut layer = rows(lo);
        // Drop any surplus at evenly spaced places.
        let surplus = layer.len() - target;
        for k in (0..surplus).rev() {
            layer.remove(k * layer.len() / surplus.max(1));
        }
        for (start, len) in layer {
            let strength = rng.range(0.75, 1.0);
            out.push(hatch_stroke(&mut rng, start, dir, len, strength, opts.sub));
        }
    }
    let (dur, gap) = (opts.stroke_ms / 1000., opts.gap_ms / 1000.);
    out.into_iter()
        .enumerate()
        .map(|(i, ribbons)| Stroke {
            ribbons,
            start: i as f32 * (dur + gap),
            duration: dur,
            eased: true,
        })
        .collect()
}

/// A demonstration file laid out on the plate: its strokes as ribbons, its stills as times in
/// seconds with their text, its captions and its gaze.
struct DemoFile {
    title: String,
    strokes: Vec<Stroke>,
    stills: Vec<(f32, String)>,
    captions: Vec<(f32, String)>,
    gaze: Vec<(f32, f32, f32)>,
}

fn demo_file(path: &str, opts: &Opts) -> DemoFile {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("read {path}: {e}"));
    let demo: studio_curriculum::Demonstration =
        serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("{path}: {e}"));
    // Fit the plate inside this window's plate with a margin, keeping its proportions.
    let margin = 24.;
    let k = ((PLATE_W - 2. * margin) / demo.plate.width)
        .min((PLATE_H - 2. * margin) / demo.plate.height);
    let ox = (PLATE_W - demo.plate.width * k) / 2.;
    let oy = (PLATE_H - demo.plate.height * k) / 2.;
    let place = |x: f32, y: f32| (ox + x * k, oy + y * k);
    let mut rng = Rng(opts.seed);
    let strokes = demo
        .strokes
        .iter()
        .map(|s| {
            let core: Vec<Sample> = s
                .points
                .iter()
                .map(|&[x, y, pressure]| {
                    let (x, y) = place(x, y);
                    Sample { x, y, pressure }
                })
                .collect();
            let (thin, wide) = (s.width[0] * k, s.width[1] * k);
            let mut ribbons = vec![Ribbon {
                samples: core.clone(),
                min_width: thin,
                max_width: wide,
                alpha: 0.2 + 0.55 * s.tone,
            }];
            // Fainter jittered sub-ribbons beside the core, as in the hatching patch.
            for _ in 1..opts.sub.min(4) {
                let base = rng.range(-0.3, 0.3) * wide.max(1.);
                let scale = rng.range(0.55, 1.0);
                let seed = rng.next() as u32;
                let n = core.len();
                let samples = (0..n)
                    .map(|i| {
                        let (a, b) = (core[i.saturating_sub(1)], core[(i + 1).min(n - 1)]);
                        let (dx, dy) = (b.x - a.x, b.y - a.y);
                        let len = dx.hypot(dy).max(1e-3);
                        let normal = (-dy / len, dx / len);
                        let t = i as f32 / (n - 1).max(1) as f32;
                        let jitter = 0.5 * (value_noise(t * 200., 0., 6., 1., seed) - 0.5);
                        let skip = 0.45 + 0.75 * value_noise(t * 200., 3., 4., 1., seed ^ 0x55);
                        Sample {
                            x: core[i].x + normal.0 * (base + jitter),
                            y: core[i].y + normal.1 * (base + jitter),
                            pressure: (core[i].pressure * scale * skip).clamp(0., 1.),
                        }
                    })
                    .collect();
                ribbons.push(Ribbon {
                    samples,
                    min_width: 0.,
                    max_width: wide * rng.range(0.5, 0.8),
                    alpha: (0.08 + 0.14 * s.tone) * rng.range(0.8, 1.2),
                });
            }
            Stroke {
                ribbons,
                start: s.start_ms as f32 / 1000.,
                duration: s.duration_ms as f32 / 1000.,
                eased: false,
            }
        })
        .collect();
    DemoFile {
        title: demo.title.clone(),
        strokes,
        stills: demo
            .stills
            .iter()
            .map(|s| (s.at_ms as f32 / 1000., s.text.clone()))
            .collect(),
        captions: demo
            .strokes
            .iter()
            .filter_map(|s| Some((s.start_ms as f32 / 1000., s.caption.clone()?)))
            .collect(),
        gaze: demo
            .gaze
            .iter()
            .filter_map(|g| {
                // The prototype has no way to hide its dot; a gaze off the plate is skipped.
                let (x, y) = g.place()?;
                let (x, y) = place(x, y);
                Some((g.at_ms as f32 / 1000., x, y))
            })
            .collect(),
    }
}

/// Paper tooth as an image the size of the plate in device pixels: paper-coloured specks whose
/// alpha lifts graphite out of the valleys, invisible on bare paper.
fn grain_image(scale: f32, seed: u32) -> Arc<Image> {
    let (w, h) = ((PLATE_W * scale) as u32, (PLATE_H * scale) as u32);
    let [_, r, g, b] = PAPER.to_be_bytes();
    let k = scale / 2.;
    let img = ::image::RgbaImage::from_fn(w, h, |x, y| {
        let (fx, fy) = (x as f32, y as f32);
        let tooth = 0.55 * value_noise(fx, fy, 3.2 * k, 3.2 * k, seed)
            + 0.2 * value_noise(fx, fy, 11. * k, 2.6 * k, seed ^ 0x9e37)
            + 0.25 * hash2(x as i32, y as i32, seed ^ 0x51);
        let a = ((tooth - 0.5) * 2.4).clamp(0., 0.8);
        ::image::Rgba([r, g, b, (a * 255.) as u8])
    });
    let mut bytes = Vec::new();
    img.write_to(
        &mut std::io::Cursor::new(&mut bytes),
        ::image::ImageFormat::Png,
    )
    .expect("encode the grain image");
    Arc::new(Image::from_bytes(ImageFormat::Png, bytes))
}

/// One finished stroke's paths with their colours.
type StrokePaths = Rc<Vec<(Path, Rgba)>>;

/// Finished strokes' paths, built once for a plate origin.
#[derive(Default)]
struct PathStore {
    origin: Option<(f32, f32)>,
    built: Vec<Option<StrokePaths>>,
}
impl PathStore {
    fn get(&mut self, i: usize, strokes: &[Stroke], origin: (f32, f32)) -> StrokePaths {
        if self.origin != Some(origin) {
            self.origin = Some(origin);
            self.built = vec![None; strokes.len()];
        }
        self.built[i]
            .get_or_insert_with(|| Rc::new(stroke_paths(&strokes[i], origin, 1.)))
            .clone()
    }
}

fn origin_of(bounds: Bounds<Pixels>) -> (f32, f32) {
    (f32::from(bounds.left()), f32::from(bounds.top()))
}

/// A cached view holding `first..first + shown` finished strokes. It is notified only when a
/// stroke joins it, so on other frames GPUI replays its binned paths.
struct Chunk {
    strokes: Rc<Vec<Stroke>>,
    store: Rc<RefCell<PathStore>>,
    first: usize,
    shown: usize,
    renders: Rc<Cell<u32>>,
}
impl Render for Chunk {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.renders.set(self.renders.get() + 1);
        let (strokes, store) = (self.strokes.clone(), self.store.clone());
        let range = self.first..self.first + self.shown;
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let origin = origin_of(bounds);
                let mut store = store.borrow_mut();
                for i in range {
                    for (path, color) in store.get(i, &strokes, origin).iter() {
                        window.paint_path(path.clone(), *color)
                    }
                }
            },
        )
        .size_full()
    }
}

#[derive(serde::Serialize, Clone, Copy)]
struct FrameRecord {
    /// ms since the window opened, at the start of this frame's render.
    t: f64,
    /// ms since the previous frame's render started.
    dt: f64,
    /// ms from render start to the end of the last canvas paint in this frame.
    cpu: f64,
    phase: &'static str,
    finished: usize,
    paths: usize,
    chunk_renders: u32,
    /// Whether the window was the key window when this frame started.
    active: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Warmup,
    Animate,
    Finished,
    Done,
}
impl Phase {
    fn name(self) -> &'static str {
        match self {
            Phase::Warmup => "warmup",
            Phase::Animate => "animate",
            Phase::Finished => "finished",
            Phase::Done => "done",
        }
    }
}

const STILLS: [(f32, &str); 6] = [
    (
        0.15,
        "Lay the first layer in one direction with light, even strokes. Each stroke lifts off at its end.",
    ),
    (
        0.35,
        "Keep the spacing even and let every stroke taper as the pencil rises.",
    ),
    (0.55, "The first layer is complete: one light, even grey."),
    (
        0.72,
        "A second layer crosses the first over the left two thirds of the patch.",
    ),
    (0.9, "A third layer crosses both over the left third."),
    (
        1.0,
        "Finished: three values from the same pressure, made by layering alone.",
    ),
];

struct Prototype {
    opts: Opts,
    strokes: Rc<Vec<Stroke>>,
    store: Rc<RefCell<PathStore>>,
    chunks: Vec<Entity<Chunk>>,
    chunk_renders: Rc<Cell<u32>>,
    grain: Option<Arc<Image>>,
    focus: FocusHandle,
    playing: bool,
    /// The playhead in seconds, as of `clock`.
    playhead: f32,
    clock: Instant,
    opened: Instant,
    still: usize,
    /// Stills as playhead times in seconds with their text steps.
    stills: Vec<(f32, String)>,
    /// The demonstration file, for the `demo` scene; its strokes are in `strokes`.
    demo: Option<DemoFile>,
    renders: u64,
    phase: Phase,
    phase_started: Instant,
    frames: Vec<FrameRecord>,
    previous: Option<(Instant, Phase, usize, usize, u32, bool)>,
    probe: Rc<Cell<Option<Instant>>>,
}

impl Prototype {
    fn new(opts: Opts, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut demo = opts.demo.as_deref().map(|path| demo_file(path, &opts));
        let strokes = Rc::new(match demo.as_mut() {
            Some(d) => std::mem::take(&mut d.strokes),
            None if opts.scene == Scene::Patch => hatching(&opts),
            None => Vec::new(),
        });
        let stills: Vec<(f32, String)> = match &demo {
            Some(d) => d.stills.clone(),
            None => STILLS
                .iter()
                .map(|&(fraction, text)| {
                    let k = ((strokes.len() as f32) * fraction).round() as usize;
                    let t = strokes
                        .get(k.saturating_sub(1))
                        .map_or(0., |s| s.start + s.duration);
                    (t, text.to_string())
                })
                .collect(),
        };
        let store = Rc::new(RefCell::new(PathStore::default()));
        let chunk_renders = Rc::new(Cell::new(0));
        let chunks = if opts.cache == Cache::Chunks {
            (0..strokes.len().div_ceil(opts.chunk))
                .map(|k| {
                    let (strokes, store, renders) =
                        (strokes.clone(), store.clone(), chunk_renders.clone());
                    let first = k * opts.chunk;
                    cx.new(|_| Chunk {
                        strokes,
                        store,
                        first,
                        shown: 0,
                        renders,
                    })
                })
                .collect()
        } else {
            Vec::new()
        };
        let grain = (opts.grain && matches!(opts.scene, Scene::Patch | Scene::Demo))
            .then(|| grain_image(window.scale_factor(), opts.seed as u32));
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let end = strokes.last().map_or(0., |s| s.start + s.duration);
        let playhead = match (opts.freeze, opts.animate) {
            (Some(f), _) => f * end,
            (None, Some(k)) => strokes
                .get(strokes.len().saturating_sub(k))
                .map_or(end, |s| s.start),
            (None, None) => 0.,
        };
        let bench = opts.bench.is_some();
        let now = Instant::now();
        Self {
            playing: opts.scene == Scene::Patch
                && opts.freeze.is_none()
                && !cx.reduce_motion()
                && !bench,
            phase: if bench { Phase::Warmup } else { Phase::Done },
            opts,
            strokes,
            store,
            chunks,
            chunk_renders,
            grain,
            focus,
            playhead,
            clock: now,
            opened: now,
            still: 0,
            stills,
            demo,
            renders: 0,
            phase_started: now,
            frames: Vec::new(),
            previous: None,
            probe: Rc::new(Cell::new(None)),
        }
    }

    fn end(&self) -> f32 {
        self.strokes.last().map_or(0., |s| s.start + s.duration)
    }

    fn now_playhead(&self, now: Instant) -> f32 {
        if self.playing {
            self.playhead + (now - self.clock).as_secs_f32()
        } else {
            self.playhead
        }
    }

    /// Strokes finished at `t`, and the stroke in progress with its progress.
    fn at(&self, t: f32) -> (usize, Option<(usize, f32)>) {
        let finished = self.strokes.partition_point(|s| s.start + s.duration <= t);
        let current = self
            .strokes
            .get(finished)
            .filter(|s| s.start <= t)
            .map(|s| (finished, (t - s.start) / s.duration));
        (finished, current)
    }

    fn set_playhead(&mut self, t: f32) {
        self.playhead = t;
        self.clock = Instant::now();
    }

    fn toggle_play(&mut self, _: &TogglePlay, _: &mut Window, cx: &mut Context<Self>) {
        if cx.reduce_motion() || self.opts.bench.is_some() {
            return;
        }
        let t = self.now_playhead(Instant::now());
        self.playing = !self.playing;
        self.set_playhead(t.min(self.end()));
        cx.notify()
    }

    fn restart(&mut self, _: &Restart, _: &mut Window, cx: &mut Context<Self>) {
        if self.opts.bench.is_some() {
            return;
        }
        self.set_playhead(0.);
        self.playing = !cx.reduce_motion();
        for chunk in &self.chunks {
            chunk.update(cx, |c, cx| {
                c.shown = 0;
                cx.notify()
            })
        }
        cx.notify()
    }

    fn step_still(&mut self, forward: bool, cx: &mut Context<Self>) {
        self.still = if forward {
            (self.still + 1).min(self.stills.len().saturating_sub(1))
        } else {
            self.still.saturating_sub(1)
        };
        cx.notify()
    }

    /// Advance the measuring phases and record the previous frame.
    fn bench_frame(&mut self, now: Instant, cx: &mut Context<Self>) {
        let Some(finished_secs) = self.opts.bench else {
            return;
        };
        if let Some((start, phase, finished, paths, chunk_renders, active)) = self.previous {
            let end = self.probe.get().unwrap_or(start);
            self.frames.push(FrameRecord {
                t: (start - self.opened).as_secs_f64() * 1e3,
                dt: (now - start).as_secs_f64() * 1e3,
                cpu: (end.max(start) - start).as_secs_f64() * 1e3,
                phase: phase.name(),
                finished,
                paths,
                chunk_renders,
                active,
            });
        }
        let elapsed = now - self.phase_started;
        match self.phase {
            Phase::Warmup if elapsed >= Duration::from_secs(1) => {
                self.phase = Phase::Animate;
                self.phase_started = now;
                self.playing = true;
                self.clock = now;
            }
            Phase::Animate if self.now_playhead(now) >= self.end() => {
                self.phase = Phase::Finished;
                self.phase_started = now;
                self.playing = false;
                self.playhead = self.end();
            }
            Phase::Finished if elapsed.as_secs_f32() >= finished_secs => {
                self.phase = Phase::Done;
                cx.defer(|cx| cx.quit());
            }
            _ => {}
        }
    }

    fn write_results(&self, window: &Window, cx: &App) {
        let Some(out) = &self.opts.out else { return };
        let display = window.display(cx);
        let size = window.viewport_size();
        let json = serde_json::json!({
            "scene": format!("{:?}", self.opts.scene),
            "strokes": self.strokes.len(),
            "sub_ribbons": self.opts.sub,
            "paths": self.strokes.iter().map(|s| s.ribbons.len()).sum::<usize>(),
            "cache": format!("{:?}", self.opts.cache),
            "chunk": self.opts.chunk,
            "animate": self.opts.animate,
            "stroke_ms": self.opts.stroke_ms,
            "gap_ms": self.opts.gap_ms,
            "grain": self.grain.is_some(),
            "build": if cfg!(debug_assertions) { "debug" } else { "release" },
            "viewport": [f32::from(size.width), f32::from(size.height)],
            "scale_factor": window.scale_factor(),
            "refresh_interval_ms": window.refresh_interval(cx).map(|d| d.as_secs_f64() * 1e3),
            "display_bounds": display.map(|d| {
                let b = d.bounds();
                [f32::from(b.size.width), f32::from(b.size.height)]
            }),
            "visible": window.is_visible(),
            "frames": self.frames,
        });
        std::fs::write(out, serde_json::to_vec_pretty(&json).unwrap()).expect("write results");
    }

    fn header(&self, finished: usize, t: f32, cx: &App) -> Div {
        let paths: usize = self.strokes.iter().map(|s| s.ribbons.len()).sum();
        let first = match self.opts.scene {
            Scene::Patch => format!(
                "Graphite prototype (test window): {} strokes, {} paths, cache {:?}{}",
                self.strokes.len(),
                paths,
                self.opts.cache,
                if self.grain.is_some() {
                    ", paper grain"
                } else {
                    ", no grain"
                }
            ),
            Scene::Tone => "Graphite prototype (test window): tone build-up".into(),
            Scene::Folds => "Graphite prototype (test window): folds and crossings".into(),
            Scene::Demo => format!(
                "Demonstration file (test window): {}. {} strokes, {} paths",
                self.demo.as_ref().map_or("", |d| d.title.as_str()),
                self.strokes.len(),
                paths
            ),
        };
        let second = if !matches!(self.opts.scene, Scene::Patch | Scene::Demo) {
            String::new()
        } else if cx.reduce_motion() {
            let (_, text) = &self.stills[self.still];
            format!(
                "Reduced motion. Still {} of {}: {}  (Left and Right step; frames drawn: {})",
                self.still + 1,
                self.stills.len(),
                text,
                self.renders
            )
        } else if self.opts.bench.is_some() {
            format!("Measuring: {}", self.opts.out.clone().unwrap_or_default())
        } else {
            let caption = self
                .demo
                .as_ref()
                .and_then(|d| d.captions.iter().rev().find(|(at, _)| *at <= t))
                .map_or(String::new(), |(_, c)| format!("  Caption: {c}"));
            format!(
                "{} of {} strokes. Space plays and pauses, R restarts.{caption}",
                finished,
                self.strokes.len()
            )
        };
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(div().text_lg().child(first))
            .child(div().text_sm().child(second))
    }
}

impl Render for Prototype {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        self.renders += 1;
        self.bench_frame(now, cx);
        if self.phase == Phase::Done && self.opts.bench.is_some() && !self.frames.is_empty() {
            self.write_results(window, cx);
            self.frames.clear();
        }
        let reduced = cx.reduce_motion() && matches!(self.opts.scene, Scene::Patch | Scene::Demo);
        let t = if reduced {
            self.stills.get(self.still).map_or(0., |(at, _)| *at)
        } else {
            self.now_playhead(now)
        };
        let (finished, current) = self.at(t);
        if self.playing && t >= self.end() && self.opts.bench.is_none() {
            self.playing = false;
            self.set_playhead(self.end());
        }
        let animating = self.playing || matches!(self.phase, Phase::Warmup | Phase::Finished);
        if animating && !reduced {
            window.request_animation_frame();
        }

        // Finished strokes not yet held by a chunk are painted live, so a stroke never blinks
        // out between finishing and its chunk being drawn again.
        let mut live: Vec<std::ops::Range<usize>> = Vec::new();
        if self.opts.cache == Cache::Chunks {
            for chunk in &self.chunks {
                let c = chunk.read(cx);
                let want = finished.saturating_sub(c.first).min(self.opts.chunk);
                let held = c.shown.min(want);
                if held < want {
                    live.push(c.first + held..c.first + want);
                }
                if c.shown != want {
                    // Notify outside the draw, so the chunk is drawn again on the next frame.
                    let chunk = chunk.clone();
                    window.on_next_frame(move |_, cx| {
                        chunk.update(cx, |c, cx| {
                            c.shown = want;
                            cx.notify()
                        })
                    });
                }
            }
        } else {
            live.push(0..finished);
        }
        let paths_now = self.strokes[..finished]
            .iter()
            .chain(current.map(|(i, _)| &self.strokes[i]))
            .map(|s| s.ribbons.len())
            .sum();
        self.previous = Some((
            now,
            self.phase,
            finished,
            paths_now,
            self.chunk_renders.get(),
            window.is_window_active(),
        ));

        let plate = div()
            .relative()
            .w(px(PLATE_W))
            .h(px(PLATE_H))
            .flex_shrink_0()
            .bg(rgb(PAPER))
            .border_1()
            .border_color(theme::rgb(theme::BORDER));
        let plate = match self.opts.scene {
            Scene::Patch | Scene::Demo => {
                let plate = plate.children(self.chunks.iter().map(|c| {
                    c.clone()
                        .cached(StyleRefinement::default().absolute().inset_0())
                }));
                let (strokes, store, cache) =
                    (self.strokes.clone(), self.store.clone(), self.opts.cache);
                let live = canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let origin = origin_of(bounds);
                        let mut store = store.borrow_mut();
                        for i in live.into_iter().flatten() {
                            if cache == Cache::None {
                                for (path, color) in stroke_paths(&strokes[i], origin, 1.) {
                                    window.paint_path(path, color)
                                }
                            } else {
                                for (path, color) in store.get(i, &strokes, origin).iter() {
                                    window.paint_path(path.clone(), *color)
                                }
                            }
                        }
                        if let Some((i, progress)) = current {
                            for (path, color) in stroke_paths(&strokes[i], origin, progress) {
                                window.paint_path(path, color)
                            }
                        }
                    },
                )
                .absolute()
                .inset_0();
                let plate = plate.child(live);
                let plate = match &self.grain {
                    Some(grain) => plate.child(
                        img(grain.clone())
                            .absolute()
                            .left_0()
                            .top_0()
                            .w(px(PLATE_W))
                            .h(px(PLATE_H)),
                    ),
                    None => plate,
                };
                // Where the illustrator looks, from a demonstration file's gaze entries.
                let gaze = self
                    .demo
                    .as_ref()
                    .and_then(|d| d.gaze.iter().rev().find(|(at, ..)| *at <= t));
                match gaze {
                    Some(&(_, x, y)) => plate.child(
                        div()
                            .absolute()
                            .left(px(x - 6.))
                            .top(px(y - 6.))
                            .size(px(12.))
                            .rounded_full()
                            .border_2()
                            .border_color(rgb(GAZE)),
                    ),
                    None => plate,
                }
            }
            Scene::Tone => tone_scene(plate),
            Scene::Folds => folds_scene(plate),
        };
        let probe = self.probe.clone();
        div()
            .id("graphite-prototype")
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::toggle_play))
            .on_action(cx.listener(Self::restart))
            .on_action(cx.listener(|this, _: &NextStill, _, cx| this.step_still(true, cx)))
            .on_action(cx.listener(|this, _: &PreviousStill, _, cx| this.step_still(false, cx)))
            .size_full()
            .p_3()
            .flex()
            .flex_col()
            .gap_2()
            .bg(theme::rgb(theme::SURFACE))
            .text_color(theme::rgb(theme::TEXT_TOOL))
            .child(self.header(finished, t, cx))
            .child(plate)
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

fn label(x: f32, y: f32, text: impl Into<SharedString>) -> Div {
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .text_xs()
        .child(text.into())
}

fn quad(x: f32, y: f32, w: f32, h: f32) -> Vec<Sample> {
    vec![
        Sample {
            x,
            y: y + h / 2.,
            pressure: 1.,
        },
        Sample {
            x: x + w,
            y: y + h / 2.,
            pressure: 1.,
        },
    ]
}

/// Rows of squares built from k overlapping translucent ribbons at alpha 0.25: as k separate
/// paths, and as one path holding all k. A real hatching ladder sits below.
fn tone_scene(plate: Div) -> Div {
    const ALPHA: f32 = 0.25;
    let (size, step, left) = (64., 84., 40.);
    let rows = [(40., true), (170., false)];
    let painter = canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let o = origin_of(bounds);
            for &(y, separate) in &rows {
                for k in 1..=8usize {
                    let x = left + (k - 1) as f32 * step;
                    let s = quad(x, y, size, size);
                    if separate {
                        for _ in 0..k {
                            if let Some(p) = ribbon_path(&s, o, size, size) {
                                window.paint_path(p, ink(ALPHA))
                            }
                        }
                    } else {
                        let mut triangles = Vec::new();
                        for _ in 0..k {
                            let shifted: Vec<Sample> = s
                                .iter()
                                .map(|q| Sample {
                                    x: q.x + o.0,
                                    y: q.y + o.1,
                                    pressure: 1.,
                                })
                                .collect();
                            triangles.extend(ribbon_triangles(&shifted, size, size));
                        }
                        if let Some(p) = triangle_path(&triangles) {
                            window.paint_path(p, ink(ALPHA))
                        }
                    }
                }
                // Opaque reference.
                if let Some(p) = ribbon_path(&quad(left + 8. * step, y, size, size), o, size, size)
                {
                    window.paint_path(p, ink(1.))
                }
            }
            // Hatching ladder: 1 to 4 crossing directions of real strokes, 5 px apart.
            let mut rng = Rng(11);
            for k in 1..=4usize {
                let (x0, y0, side) = (left + (k - 1) as f32 * 170., 300., 140.);
                for angle in [-58f32, -14., 32., 74.].iter().take(k) {
                    let a = angle.to_radians();
                    let dir = (a.cos(), a.sin());
                    let normal = (-dir.1, dir.0);
                    let centre = (x0 + side / 2., y0 + side / 2.);
                    let mut c = -side * 0.72;
                    while c < side * 0.72 {
                        let base = (centre.0 + normal.0 * c, centre.1 + normal.1 * c);
                        let (t0, t1) = chord(base, dir, (x0, y0), (x0 + side, y0 + side));
                        if t1 - t0 > 12. {
                            let start = (base.0 + dir.0 * t0, base.1 + dir.1 * t0);
                            let ribbons = hatch_stroke(&mut rng, start, dir, t1 - t0, 0.9, 4);
                            let stroke = Stroke {
                                ribbons,
                                start: 0.,
                                duration: 1.,
                                eased: true,
                            };
                            for (p, color) in stroke_paths(&stroke, o, 1.) {
                                window.paint_path(p, color)
                            }
                        }
                        c += 5.;
                    }
                }
            }
        },
    )
    .absolute()
    .inset_0();
    let mut plate = plate.child(painter);
    for &(y, separate) in &rows {
        plate = plate.child(label(
            left,
            y - 20.,
            if separate {
                "k overlapping paths at alpha 0.25, each its own path (k = 1 to 8), then opaque"
            } else {
                "the same k overlaps inside one path (non-zero fill), then opaque"
            },
        ));
        for k in 1..=8 {
            plate = plate.child(label(
                left + (k - 1) as f32 * step + 26.,
                y + size + 4.,
                format!("{k}"),
            ));
        }
    }
    plate.child(label(
        left,
        280.,
        "hatching ladder: 1, 2, 3 and 4 crossing directions, strokes 5 px apart, 4 paths per stroke",
    ))
}

/// The curve x = t² − 1, y = t(t² − 1), which crosses itself at t = ±1, for `t` in `from..to`.
fn crossing(x0: f32, y0: f32, scale: f32, from: f32, to: f32, pressure: f32) -> Vec<Sample> {
    (0..=96)
        .map(|i| {
            let t = from + (to - from) * i as f32 / 96.;
            Sample {
                x: x0 + scale * 60. * (t * t - 1.),
                y: y0 + scale * 45. * t * (t * t - 1.),
                pressure,
            }
        })
        .collect()
}

/// Back-and-forth shading: `passes` passes `width` long, `spacing` apart, each its own
/// polyline, with pressure easing at the turns.
fn passes(x: f32, y: f32, width: f32, spacing: f32, count: usize) -> Vec<Vec<Sample>> {
    (0..count)
        .map(|k| {
            let rightward = k % 2 == 0;
            (0..=8)
                .map(|m| {
                    let f = m as f32 / 8.;
                    let along = if rightward { f } else { 1. - f };
                    Sample {
                        x: x + width * along,
                        y: y + (k as f32 + f) * spacing,
                        pressure: 0.75 + 0.25 * (f * PI).sin(),
                    }
                })
                .collect()
        })
        .collect()
}

/// One continuous back-and-forth stroke made from [`passes`], with each turn sample shared.
fn joined(passes: &[Vec<Sample>]) -> Vec<Sample> {
    let mut v: Vec<Sample> = Vec::new();
    for p in passes {
        let skip = usize::from(!v.is_empty());
        v.extend(p.iter().skip(skip).copied());
    }
    v
}

/// The four sub-ribbons of the stroke look, as (offset, min width, max width, alpha).
const LOOK: [(f32, f32, f32, f32); 4] = [
    (0., 0.3, 1.7, 0.34),
    (0.6, 0., 1.1, 0.16),
    (-0.7, 0., 0.9, 0.14),
    (0.3, 0., 1.0, 0.18),
];

fn paint_look(window: &mut Window, samples: &[Sample], o: (f32, f32)) {
    for (j, &(off, min_w, max_w, alpha)) in LOOK.iter().enumerate() {
        let s: Vec<Sample> = samples
            .iter()
            .map(|q| Sample {
                x: q.x,
                y: q.y + off,
                pressure: q.pressure * if j == 0 { 1. } else { 0.8 },
            })
            .collect();
        if let Some(p) = ribbon_path(&s, o, min_w, max_w) {
            window.paint_path(p, ink(alpha))
        }
    }
}

/// Sharp folds and self-crossings: what one ribbon path does where it overlaps itself, beside
/// the same marks split into separate paths.
fn folds_scene(plate: Div) -> Div {
    const ALPHA: f32 = 0.4;
    const WIDE: f32 = 16.;
    let painter = canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let o = origin_of(bounds);
            let at = |x: f32, y: f32| Sample { x, y, pressure: 1. };
            // A hairpin whose arms, 16 px wide, run 10 px apart: they overlap along their length
            // and the inner edge folds back at the turn.
            let hairpin = |x: f32, y: f32| {
                vec![
                    at(x, y),
                    at(x + 70., y + 1.),
                    at(x + 135., y + 5.),
                    at(x + 70., y + 9.),
                    at(x, y + 10.),
                ]
            };
            // 1. One path.
            if let Some(p) = ribbon_path(&hairpin(20., 80.), o, WIDE, WIDE) {
                window.paint_path(p, ink(ALPHA))
            }
            // 2. Every triangle its own path.
            let shifted: Vec<Sample> = hairpin(190., 80.)
                .into_iter()
                .map(|s| at(s.x + o.0, s.y + o.1))
                .collect();
            for t in ribbon_triangles(&shifted, WIDE, WIDE) {
                if let Some(p) = triangle_path(&[t]) {
                    window.paint_path(p, ink(ALPHA))
                }
            }
            // 3. Two paths, split at the turn.
            let h = hairpin(360., 80.);
            for part in [&h[..3], &h[2..]] {
                if let Some(p) = ribbon_path(part, o, WIDE, WIDE) {
                    window.paint_path(p, ink(ALPHA))
                }
            }
            // 4. A crossing stroke, one path; 5. the same, split into two paths.
            if let Some(p) = ribbon_path(&crossing(600., 125., 1., -1.45, 1.45, 1.), o, 12., 12.) {
                window.paint_path(p, ink(ALPHA))
            }
            for (a, b) in [(-1.45, 0.), (0., 1.45)] {
                if let Some(p) = ribbon_path(&crossing(790., 125., 1., a, b, 1.), o, 12., 12.) {
                    window.paint_path(p, ink(ALPHA))
                }
            }
            // 6. Back-and-forth shading at 1:1, passes 1.5 px apart, one path per sub-ribbon;
            // 7. the same with every pass its own paths.
            let shading = passes(30., 300., 110., 1.5, 16);
            paint_look(window, &joined(&shading), o);
            for pass in passes(190., 300., 110., 1.5, 16) {
                paint_look(window, &pass, o);
            }
            // 8. The core of 6 at 4x geometry, one path; 9. its passes as separate paths.
            let big = passes(360., 290., 200., 6., 5);
            if let Some(p) = ribbon_path(&joined(&big), o, 1.2, 6.8) {
                window.paint_path(p, ink(0.34))
            }
            for pass in passes(600., 290., 200., 6., 5) {
                if let Some(p) = ribbon_path(&pass, o, 1.2, 6.8) {
                    window.paint_path(p, ink(0.34))
                }
            }
            // 10. A crossing stroke at 1:1 with the full look, one path per sub-ribbon.
            let small: Vec<Sample> = crossing(110., 450., 0.5, -1.45, 1.45, 0.9);
            paint_look(window, &small, o);
            // 11. The same split at the crossing's midpoint.
            for (a, b) in [(-1.45, 0.), (0., 1.45)] {
                paint_look(window, &crossing(230., 450., 0.5, a, b, 0.9), o);
            }
        },
    )
    .absolute()
    .inset_0();
    let mut plate = plate.child(painter).child(label(
        20.,
        12.,
        "4x geometry, 16 px (crossings 12 px) at alpha 0.4: 1 hairpin, one path. 2 a path per \
         triangle. 3 two paths. 4 crossing, one path. 5 crossing, two paths.",
    ));
    plate = plate.child(label(
        20.,
        250.,
        "6 back-and-forth at 1:1, passes 1.5 px apart, one path per sub-ribbon. 7 a path per \
         pass. 8 the core of 6 at 4x, one path. 9 a path per pass.",
    ));
    plate = plate.child(label(
        20.,
        390.,
        "10 a crossing stroke at 1:1, full look, one path per sub-ribbon. 11 split in two.",
    ));
    for (n, x, y) in [
        (1, 20., 50.),
        (2, 190., 50.),
        (3, 360., 50.),
        (4, 540., 50.),
        (5, 730., 50.),
        (6, 30., 275.),
        (7, 190., 275.),
        (8, 360., 268.),
        (9, 600., 268.),
        (10, 50., 410.),
        (11, 170., 410.),
    ] {
        plate = plate.child(label(x, y, format!("{n}")));
    }
    plate
}

fn main() {
    let opts = Opts::parse();
    gpui_platform::application().run(move |cx: &mut App| {
        cx.set_reduce_motion(opts.reduced_motion);
        cx.bind_keys([
            KeyBinding::new("space", TogglePlay, None),
            KeyBinding::new("r", Restart, None),
            KeyBinding::new("right", NextStill, None),
            KeyBinding::new("left", PreviousStill, None),
        ]);
        let displays = cx.displays();
        for (i, d) in displays.iter().enumerate() {
            let b = d.bounds();
            eprintln!(
                "display {i}: {}x{} refresh {:?}",
                f32::from(b.size.width),
                f32::from(b.size.height),
                d.refresh_interval()
            );
        }
        let display_id = opts.display.and_then(|i| displays.get(i)).map(|d| d.id());
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some("Graphite prototype (test window)".into()),
                ..Default::default()
            }),
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                display_id,
                size(px(opts.width), px(opts.height)),
                cx,
            ))),
            display_id,
            // GPUI caps an inactive window at about 30 fps. A measurement must not depend on
            // whether the window happens to be the key window, so the cap is off here; each
            // frame records whether the window was active.
            inactive_frame_interval: None,
            ..Default::default()
        };
        cx.open_window(options, move |window, cx| {
            cx.new(|cx| Prototype::new(opts, window, cx))
        })
        .expect("open the prototype window");
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        cx.activate(true);
    });
}
