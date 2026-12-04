//! The stroke plan: a JSON sidecar beside the demonstration that says which SVG shapes are
//! drawn, in what order and direction, how fast, with what pressure, tone and width, and the
//! captions, stills and gaze. `draft` writes one from the art; an author edits it; `build`
//! turns the art and the plan into a demonstration file. Authoring guide:
//! content/schema/DEMONSTRATION_AUTHORING.md.
use crate::demo::{Demo, OutStroke};
use crate::geom::{Line, P, Rect};
use crate::marks::{Kind, Marks, marks, side_of_lead};
use crate::svg::Art;
use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};

/// Largest plate side the loader accepts; larger art is scaled down to fit.
const MAX_PLATE_SIDE: f64 = 4096.;
/// Widest stroke the loader accepts.
const MAX_STROKE_WIDTH: f64 = 64.;
/// Most points in one stroke.
const MAX_POINTS: usize = 256;
/// Fewest points a stroke is given, so its pressure profile has room to show.
const MIN_POINTS: usize = 6;
/// A stroke gets a point about every this many art units.
const POINT_SPACING: f64 = 3.;
/// Shortest stroke duration a speed can produce.
const MIN_DURATION_MS: f64 = 60.;

fn is_false(b: &bool) -> bool {
    !*b
}
fn default_pause() -> u32 {
    250
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    /// The SVG source, relative to the plan file.
    pub svg: String,
    /// The demonstration file to write, relative to the plan file. Default: the plan's name
    /// with `.strokes.json` replaced by `.demo.json`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub out: Option<String>,
    pub title: String,
    /// Part of the art to use as the plate, `[left, top, width, height]` in SVG units.
    /// Default: the whole viewBox.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crop: Option<[f64; 4]>,
    /// Pencil speed in SVG units per second, for strokes that give no speed or duration.
    pub speed: f64,
    /// Pause before each stroke, in milliseconds, for strokes that give none.
    #[serde(default = "default_pause")]
    pub pause_ms: u32,
    pub strokes: Vec<Entry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stills: Vec<TimedStill>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gaze: Vec<TimedGaze>,
}

/// One planned stroke: an SVG shape, or one part of it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// `#id` for a shape with an `id` attribute, or the shape's number from `svg-strokes list`.
    pub shape: String,
    /// Only this part (1-based) of a shape that the converter splits, or `cuts` break, into
    /// several strokes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<usize>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub skip: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub reverse: bool,
    /// Break the shape into separate strokes at these fractions of its length.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cuts: Vec<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pressure: Option<Pressure>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pace: Option<Pace>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pause_ms: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tone: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lead: Option<Lead>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// A still taken when this entry's strokes are finished, with this text step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub still: Option<String>,
    /// Where the illustrator looks as this entry starts, `[x, y]` in SVG units.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<[f64; 2]>,
    /// Free text for authors; the converter ignores it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum Pressure {
    Named(Profile),
    /// Pressure values from 0 to 1 spaced evenly along the stroke.
    Curve(Vec<f64>),
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Profile {
    /// Land, hold an even pressure, lift at the end.
    Even,
    /// Land firm and let the pencil rise off the paper over the second half.
    Taper,
    /// Rise from nothing to full and back to nothing.
    Swell,
    /// A firm accent with blunt ends.
    Press,
    /// From the width of a filled shape (the default for filled shapes).
    Shape,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Pace {
    /// Slower where the pencil lands and lifts (the default).
    Ease,
    /// The same speed all the way.
    Steady,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Lead {
    Point,
    Side,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimedStill {
    pub at_ms: u32,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimedGaze {
    pub at_ms: u32,
    pub x: f64,
    pub y: f64,
}

fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn profile(p: Profile, t: f64) -> f64 {
    match p {
        Profile::Even => (0.3 + 0.55 * smoothstep(0., 0.08, t)) * (1. - smoothstep(0.92, 1., t)),
        Profile::Taper => {
            (0.6 + 0.4 * smoothstep(0., 0.12, t)) * (1. - smoothstep(0.35, 1., t)).powf(0.8)
        }
        Profile::Swell => (std::f64::consts::PI * t).sin().max(0.).powf(0.7),
        Profile::Press => {
            (0.7 + 0.3 * smoothstep(0., 0.06, t)) * (1. - 0.4 * smoothstep(0.94, 1., t))
        }
        Profile::Shape => unreachable!("shape pressure comes from widths"),
    }
}

fn curve(values: &[f64], t: f64) -> f64 {
    let f = t.clamp(0., 1.) * (values.len() - 1) as f64;
    let k = (f.floor() as usize).min(values.len() - 2);
    values[k] + (values[k + 1] - values[k]) * (f - k as f64)
}

fn round2(v: f64) -> f64 {
    let r = (v * 100.).round() / 100.;
    if r == 0. { 0. } else { r }
}

/// The plate: which part of the art, and the scale to plate units.
struct Frame {
    crop: Rect,
    scale: f64,
    plate: (f64, f64),
}

impl Frame {
    fn of(plan: &Plan, art: &Art) -> Result<Self> {
        let [x, y, w, h] = plan.crop.unwrap_or(art.view);
        ensure!(
            w > 0. && h > 0. && w.is_finite() && h.is_finite(),
            "crop [{x}, {y}, {w}, {h}] needs a width and height above 0"
        );
        let scale = (MAX_PLATE_SIDE / w.max(h)).min(1.);
        Ok(Self {
            crop: Rect { x, y, w, h },
            scale,
            plate: (round2(w * scale), round2(h * scale)),
        })
    }
    fn place(&self, p: P) -> (f64, f64) {
        let x = ((p.x - self.crop.x) * self.scale).clamp(0., self.plate.0);
        let y = ((p.y - self.crop.y) * self.scale).clamp(0., self.plate.1);
        (round2(x), round2(y))
    }
}

/// Every shape of the art as candidate strokes for the plan's plate.
pub fn candidates(plan: &Plan, art: &Art) -> Result<Vec<Marks>> {
    let frame = Frame::of(plan, art)?;
    Ok(art
        .elements
        .iter()
        .map(|e| marks(e, art, frame.crop))
        .collect())
}

/// The shapes an entry names: `#id`, a number, or an inclusive range of numbers such as
/// `12-40` (or `40-12` to draw them in the opposite order).
fn find<'a>(all: &'a [Marks], shape: &str) -> std::result::Result<Vec<&'a Marks>, String> {
    let shape = shape.trim();
    let by_number = |n: usize| {
        all.iter()
            .find(|m| m.index == n)
            .ok_or_else(|| format!("the SVG has no shape {n} (it has {})", all.len()))
    };
    let number = |t: &str| {
        t.trim()
            .parse::<usize>()
            .map_err(|_| format!("\"{shape}\" is not #id, a number or a range like 12-40"))
    };
    if let Some(id) = shape.strip_prefix('#') {
        return all
            .iter()
            .find(|m| m.id.as_deref() == Some(id))
            .map(|m| vec![m])
            .ok_or_else(|| format!("the SVG has no shape with id \"{id}\""));
    }
    if let Some((a, b)) = shape.split_once('-') {
        let (a, b) = (number(a)?, number(b)?);
        let order: Vec<usize> = if a <= b {
            (a..=b).collect()
        } else {
            (b..=a).rev().collect()
        };
        return order.into_iter().map(by_number).collect();
    }
    Ok(vec![by_number(number(shape)?)?])
}

/// The result of building a plan.
pub struct Built {
    pub demo: Demo,
}

/// Turn the art and the plan into a demonstration. The loader's own checks run separately.
pub fn build(plan: &Plan, art: &Art) -> Result<Built> {
    ensure!(!plan.title.trim().is_empty(), "title is empty");
    ensure!(
        plan.speed > 0. && plan.speed.is_finite(),
        "speed must be above 0"
    );
    let frame = Frame::of(plan, art)?;
    let all = candidates(plan, art)?;
    let mut strokes: Vec<OutStroke> = Vec::new();
    let mut stills: Vec<(u32, String, String)> = Vec::new();
    let mut gaze: Vec<(u32, f64, f64, String)> = Vec::new();
    for (n, entry) in plan.strokes.iter().enumerate() {
        if entry.skip {
            continue;
        }
        let at = format!("strokes[{n}] (shape {})", entry.shape);
        let shapes = find(&all, &entry.shape).map_err(|e| {
            anyhow::anyhow!("{at}: {e}; `svg-strokes list` shows each shape's number")
        })?;
        let single = shapes.len() == 1;
        ensure!(
            entry.part.is_none() || single,
            "{at}: part picks from one shape, not a range"
        );
        for &c in &entry.cuts {
            ensure!(
                c > 0. && c < 1.,
                "{at}: cut {c} must lie between 0 and 1 (a fraction of the length)"
            );
        }
        if let Some(Pressure::Curve(v)) = &entry.pressure {
            ensure!(
                v.len() >= 2 && v.iter().all(|p| (0. ..=1.).contains(p)),
                "{at}: a pressure curve needs at least 2 values, each from 0 to 1"
            );
        }
        let speed = entry.speed.unwrap_or(plan.speed);
        ensure!(
            speed > 0. && speed.is_finite(),
            "{at}: speed must be above 0"
        );
        let pace = entry.pace.unwrap_or(Pace::Ease);
        let first_of_entry = strokes.len();
        for m in shapes {
            if m.pieces.is_empty() {
                ensure!(
                    !single,
                    "{at}: nothing to draw ({})",
                    m.skip.as_deref().unwrap_or("no line inside the plate")
                );
                continue;
            }
            let cut: Vec<Line> = m.pieces.iter().flat_map(|p| p.cut(&entry.cuts)).collect();
            let mut pieces: Vec<Line> = match entry.part {
                Some(0) => bail!("{at}: parts are numbered from 1"),
                Some(k) => match cut.get(k - 1) {
                    Some(p) => vec![p.clone()],
                    None => bail!(
                        "{at}: part {k} asked for, but the shape {} {} part(s)",
                        if entry.cuts.is_empty() {
                            "converts to"
                        } else {
                            "is cut into"
                        },
                        cut.len()
                    ),
                },
                None => cut,
            };
            if entry.reverse {
                pieces = pieces.iter().rev().map(Line::reversed).collect();
            }
            let pressure = entry.pressure.clone().unwrap_or(match m.kind {
                Kind::Ribbon => Pressure::Named(Profile::Shape),
                _ => Pressure::Named(Profile::Even),
            });
            ensure!(
                pressure != Pressure::Named(Profile::Shape) || m.kind == Kind::Ribbon,
                "{at}: pressure \"shape\" needs a filled shape that reads as one broad mark \
                 (shape {} is not one)",
                m.reference()
            );
            let tone = entry.tone.unwrap_or(m.tone);
            ensure!(
                tone > 0. && tone <= 1.,
                "{at}: tone {tone} must be above 0 and at most 1"
            );
            let width = match entry.width {
                Some(w) => w,
                None if m.kind == Kind::Ribbon => {
                    [0., round2((m.width * frame.scale).min(MAX_STROKE_WIDTH))]
                }
                None => {
                    let wide = (m.width * frame.scale).clamp(0.2, MAX_STROKE_WIDTH);
                    [round2(wide * 0.25), round2(wide)]
                }
            };
            let lead_side = match entry.lead {
                Some(l) => l == Lead::Side,
                None => side_of_lead(m),
            };
            for piece in &pieces {
                let len = piece.length();
                let count =
                    ((len / POINT_SPACING).round() as usize + 1).clamp(MIN_POINTS, MAX_POINTS);
                let fractions: Vec<f64> = (0..count)
                    .map(|k| {
                        let t = k as f64 / (count - 1) as f64;
                        match pace {
                            Pace::Steady => t,
                            Pace::Ease => {
                                t - 0.55 * (std::f64::consts::TAU * t).sin() / std::f64::consts::TAU
                            }
                        }
                    })
                    .collect();
                let positions: Vec<f64> = fractions.iter().map(|f| f * len).collect();
                let sampled = piece.resample(&positions);
                let pressures: Vec<f64> = match &pressure {
                    Pressure::Named(Profile::Shape) => {
                        let widest = m.width.max(1e-9);
                        sampled
                            .widths
                            .as_ref()
                            .expect("a ribbon carries widths")
                            .iter()
                            .map(|w| (w / widest).clamp(0., 1.))
                            .collect()
                    }
                    Pressure::Named(p) => fractions.iter().map(|&t| profile(*p, t)).collect(),
                    Pressure::Curve(v) => fractions.iter().map(|&t| curve(v, t)).collect(),
                };
                let points = sampled
                    .pts
                    .iter()
                    .zip(&pressures)
                    .map(|(&p, &pressure)| {
                        let (x, y) = frame.place(p);
                        [x, y, round2(pressure.clamp(0., 1.))]
                    })
                    .collect();
                let duration_ms = entry
                    .duration_ms
                    .unwrap_or_else(|| (len / speed * 1000.).max(MIN_DURATION_MS).round() as u32);
                let start_ms = match strokes.last() {
                    None => entry.pause_ms.unwrap_or(0),
                    Some(prev) => {
                        prev.start_ms + prev.duration_ms + entry.pause_ms.unwrap_or(plan.pause_ms)
                    }
                };
                strokes.push(OutStroke {
                    start_ms,
                    duration_ms,
                    tone,
                    width,
                    lead_side,
                    caption: None,
                    points,
                });
            }
        }
        ensure!(
            strokes.len() > first_of_entry,
            "{at}: none of these shapes has a line inside the plate"
        );
        if let Some(caption) = &entry.caption {
            strokes[first_of_entry].caption = Some(caption.clone());
        }
        if let Some([x, y]) = entry.look {
            let (x, y) = frame.place(P::new(x, y));
            gaze.push((strokes[first_of_entry].start_ms, x, y, at.clone()));
        }
        if let Some(text) = &entry.still {
            let last = strokes.last().expect("an entry draws at least one stroke");
            stills.push((last.start_ms + last.duration_ms, text.clone(), at.clone()));
        }
    }
    for (n, s) in plan.stills.iter().enumerate() {
        stills.push((s.at_ms, s.text.clone(), format!("stills[{n}]")));
    }
    for (n, g) in plan.gaze.iter().enumerate() {
        let (x, y) = frame.place(P::new(g.x, g.y));
        gaze.push((g.at_ms, x, y, format!("gaze[{n}]")));
    }
    stills.sort_by_key(|s| s.0);
    for w in stills.windows(2) {
        ensure!(
            w[0].0 != w[1].0,
            "{} and {} both take a still at {} ms; give one a different time",
            w[0].2,
            w[1].2,
            w[0].0
        );
    }
    gaze.sort_by_key(|g| g.0);
    for w in gaze.windows(2) {
        ensure!(
            w[0].0 != w[1].0,
            "{} and {} both move the gaze at {} ms",
            w[0].3,
            w[1].3,
            w[0].0
        );
    }
    Ok(Built {
        demo: Demo {
            title: plan.title.trim().to_string(),
            plate: frame.plate,
            strokes,
            stills: stills.into_iter().map(|(t, s, _)| (t, s)).collect(),
            gaze: gaze.into_iter().map(|(t, x, y, _)| (t, x, y)).collect(),
        },
    })
}

/// A first-draft plan: every shape in document order, the ones that are not pencil marks
/// marked `skip` with the reason, and a default speed.
pub fn draft(art: &Art, svg: String, fallback_title: &str) -> Result<Plan> {
    let mut plan = Plan {
        svg,
        out: None,
        title: art
            .title
            .clone()
            .unwrap_or_else(|| fallback_title.to_string()),
        crop: None,
        speed: (0.6 * art.view[2]).round().max(1.),
        pause_ms: default_pause(),
        strokes: Vec::new(),
        stills: Vec::new(),
        gaze: Vec::new(),
    };
    for m in candidates(&plan, art)? {
        let parts = if m.pieces.len() > 1 {
            format!(", {} parts", m.pieces.len())
        } else {
            String::new()
        };
        plan.strokes.push(Entry {
            shape: m.reference(),
            skip: m.skip.is_some(),
            note: Some(match &m.skip {
                Some(why) => format!("left out: {why}. {}{parts}", m.note),
                None => format!("{}{parts}", m.note),
            }),
            ..Entry::default()
        });
    }
    Ok(plan)
}

/// Stills for a draft: 4 to 8 evenly spaced in time, with plain text saying how far the
/// drawing has got. An author replaces them with text steps that teach.
pub fn draft_stills(demo: &Demo) -> Vec<TimedStill> {
    let n = demo.strokes.len();
    let end = demo.end_ms();
    let k: u32 = match n {
        0..16 => 4,
        16..60 => 6,
        _ => 8,
    };
    let title = demo.title.trim_end_matches('.');
    (1..=k)
        .map(|j| {
            let at_ms = (end as u64 * j as u64 / k as u64) as u32;
            let done = demo
                .strokes
                .iter()
                .filter(|s| s.start_ms + s.duration_ms <= at_ms)
                .count();
            let text = if j == k {
                format!("Finished: {title}.")
            } else if demo
                .strokes
                .iter()
                .any(|s| s.start_ms <= at_ms && at_ms < s.start_ms + s.duration_ms)
            {
                format!("Stroke {} of {n} under way.", done + 1)
            } else {
                format!("{done} of {n} strokes drawn.")
            };
            TimedStill { at_ms, text }
        })
        .collect()
}
