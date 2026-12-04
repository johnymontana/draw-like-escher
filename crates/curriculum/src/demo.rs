//! Demonstration files: recorded pencil strokes that show how a mark is made (lesson format 2).
//!
//! The file format is specified in `content/schema/README.md` under "Demonstration files".
//! The limits below are part of that contract; change both together.
use anyhow::{Result, bail, ensure};
use serde::Deserialize;
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Most strokes in one demonstration (ADR-lesson-format-2-194173ff, Outcome: 300 strokes of
/// at most 4 paths each, until slower machines are measured).
pub const MAX_STROKES: usize = 300;
/// Most paths the player may draw for one stroke; with [`MAX_STROKES`] this bounds a
/// demonstration at 1200 paths.
pub const MAX_PATHS_PER_STROKE: usize = 4;
/// Fewest and most stills, each with a text step, that a demonstration declares.
pub const STILLS: std::ops::RangeInclusive<usize> = 4..=8;
/// Most points in one stroke.
pub const MAX_POINTS_PER_STROKE: usize = 256;
/// Longest demonstration, from its first stroke's start to its last stroke's end.
pub const MAX_DURATION_MS: u32 = 600_000;
/// Largest plate side and widest stroke, in plate units.
pub const MAX_PLATE_SIDE: f32 = 4096.;
pub const MAX_STROKE_WIDTH: f32 = 64.;
/// Most highlights in one demonstration, and most points along one.
pub const MAX_HIGHLIGHTS: usize = 32;
pub const MAX_POINTS_PER_HIGHLIGHT: usize = 64;
/// Largest demonstration file read.
const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;

/// A stroke file and a sequence of hand photographs use separate authoring layouts.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DemoKind {
    #[default]
    Strokes,
    Photographs,
}

/// A parsed and checked demonstration file.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Demonstration {
    pub kind: DemoKind,
    /// Resolved hand photographs. Stroke files have no photographs.
    #[serde(skip)]
    pub photographs: Vec<Photograph>,
    pub title: String,
    pub plate: Plate,
    pub strokes: Vec<Stroke>,
    /// A timed photographic study on a plate of the same aspect ratio.
    #[serde(default)]
    pub dissolve: Option<Dissolve>,
    pub stills: Vec<Still>,
    #[serde(default)]
    pub gaze: Vec<Gaze>,
    /// Marks already on the plate before the first stroke starts, such as the subject the
    /// illustrator looks at or the edge of the sheet. They are not strokes: nothing draws them,
    /// stepping and the stroke count pass them by, and every still shows them.
    #[serde(default)]
    pub backdrop: Vec<BackdropMark>,
    /// Places the studio lights up for a while, such as the gap the next hatching stroke halves
    /// or the segment being checked. Drawn in the studio's construction colour, under the marks.
    #[serde(default)]
    pub highlights: Vec<Highlight>,
    /// Captions at fixed times, for moments when no stroke starts, such as the looking before
    /// the first mark. Each is shown from `at_ms` until the next caption of either kind.
    #[serde(default)]
    pub captions: Vec<TimedCaption>,
}

/// Two registered views of one subject. Their mix moves from sharp to grouped and back.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dissolve {
    pub sharp: String,
    pub grouped: String,
    /// Piecewise-linear mixing timeline. Zero shows the photograph, one the grouped image.
    pub keyframes: Vec<MixPoint>,
    #[serde(skip)]
    pub sharp_file: PathBuf,
    #[serde(skip)]
    pub grouped_file: PathBuf,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MixPoint {
    pub at_ms: u32,
    pub mix: f32,
}

impl Dissolve {
    pub fn mix_at(&self, at_ms: f32) -> f32 {
        for pair in self.keyframes.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            if at_ms <= b.at_ms as f32 {
                let fraction =
                    ((at_ms - a.at_ms as f32) / (b.at_ms - a.at_ms) as f32).clamp(0., 1.);
                return a.mix + (b.mix - a.mix) * fraction;
            }
        }
        self.keyframes.last().map_or(0., |p| p.mix)
    }
}

/// Right- and left-hand views of the same captioned movement. Files are resolved inside
/// the sequence directory when the demonstration is loaded.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Photograph {
    pub right: String,
    pub left: String,
    pub text: String,
    #[serde(skip)]
    pub right_file: PathBuf,
    #[serde(skip)]
    pub left_file: PathBuf,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PhotoSequence {
    kind: DemoKind,
    title: String,
    photographs: Vec<Photograph>,
}

/// A caption shown from `at_ms` until the next caption, a stroke's or a timed one.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimedCaption {
    pub at_ms: u32,
    pub text: String,
}

/// The drawing area in plate units: x grows to the right and y downward from the top left.
#[derive(Debug, Default, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plate {
    pub width: f32,
    pub height: f32,
}

/// Which part of the lead touches the paper.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lead {
    #[default]
    Point,
    Side,
}

/// One pencil stroke, drawn from its first point to its last.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stroke {
    pub start_ms: u32,
    pub duration_ms: u32,
    /// Darkness from just above 0 (barely there) to 1 (the darkest mark the player draws).
    pub tone: f32,
    /// Width at no pressure and at full pressure, in plate units.
    pub width: [f32; 2],
    #[serde(default)]
    pub lead: Lead,
    pub caption: Option<String>,
    /// `[x, y, pressure]` with pressure from 0 to 1.
    pub points: Vec<[f32; 3]>,
}

impl Stroke {
    pub fn end_ms(&self) -> u32 {
        self.start_ms.saturating_add(self.duration_ms)
    }
}

/// A mark on the plate from the start: drawn like a finished stroke, but never in motion.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackdropMark {
    /// Darkness above 0 and at most 1, as for a stroke. Keep the subject light.
    pub tone: f32,
    /// Width at no pressure and at full pressure, in plate units.
    pub width: [f32; 2],
    #[serde(default)]
    pub lead: Lead,
    /// `[x, y, pressure]` with pressure from 0 to 1.
    pub points: Vec<[f32; 3]>,
}

/// A band of the studio's construction colour along `points`, `width` plate units wide, shown
/// from `from_ms` until `until_ms`, both included.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Highlight {
    pub from_ms: u32,
    pub until_ms: u32,
    pub width: f32,
    /// `[x, y]` along the middle of the band: two points for a straight band.
    pub points: Vec<[f32; 2]>,
}

/// A frame shown without motion: the plate as drawn at `at_ms`, with its text step.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Still {
    pub at_ms: u32,
    pub text: String,
}

/// Where the illustrator looks from `at_ms` until the next entry. An entry with neither `x`
/// nor `y` takes the gaze dot off the plate, as when the illustrator looks away from both.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gaze {
    pub at_ms: u32,
    #[serde(default)]
    pub x: Option<f32>,
    #[serde(default)]
    pub y: Option<f32>,
}

impl Gaze {
    /// The place looked at, or `None` while the dot is off the plate.
    pub fn place(&self) -> Option<(f32, f32)> {
        self.x.zip(self.y)
    }
}

impl Demonstration {
    /// Read and check the demonstration file at `file`, as the pack loader does. Messages name
    /// the file, then the failing entry.
    pub fn load(file: &Path) -> Result<Self> {
        let size = fs::metadata(file)
            .map_err(|err| anyhow::anyhow!("{}: {err}", file.display()))?
            .len();
        ensure!(
            size <= MAX_FILE_BYTES,
            "{} is {size} bytes; a demonstration file holds at most {MAX_FILE_BYTES} bytes",
            file.display()
        );
        let bytes = fs::read(file)?;
        let mut demo =
            Self::from_json(&bytes).map_err(|err| anyhow::anyhow!("{}: {err}", file.display()))?;
        let parent = file.canonicalize()?;
        let root = parent.parent().expect("a demonstration is a file");
        if let Some(dissolve) = &mut demo.dissolve {
            dissolve.sharp_file =
                crate::validation::local_file(root, &dissolve.sharp, "dissolve.sharp")?;
            dissolve.grouped_file =
                crate::validation::local_file(root, &dissolve.grouped, "dissolve.grouped")?;
        }
        if !demo.photographs.is_empty() {
            for (i, photo) in demo.photographs.iter_mut().enumerate() {
                let field = format!("{} photograph {}", file.display(), i + 1);
                photo.right_file = crate::validation::local_file(root, &photo.right, &field)?;
                photo.left_file = crate::validation::local_file(root, &photo.left, &field)?;
            }
        }
        Ok(demo)
    }

    /// Parse and check demonstration JSON that is not in a pack, such as a file an authoring
    /// tool is about to write. It passes exactly when the same bytes would load in a lesson.
    /// Messages name the failing entry, such as `strokes[3].points[0]`.
    pub fn from_json(bytes: &[u8]) -> Result<Self> {
        let size = bytes.len() as u64;
        ensure!(
            size <= MAX_FILE_BYTES,
            "{size} bytes; a demonstration file holds at most {MAX_FILE_BYTES} bytes"
        );
        let raw: serde_json::Value = serde_json::from_slice(bytes)?;
        let demo: Self = if raw.get("kind").and_then(|k| k.as_str()) == Some("photographs") {
            let photos: PhotoSequence = serde_json::from_value(raw)?;
            Self {
                kind: photos.kind,
                title: photos.title,
                photographs: photos.photographs,
                ..Default::default()
            }
        } else {
            serde_json::from_value(raw)?
        };
        demo.check()?;
        Ok(demo)
    }

    /// Number of positions reachable using the still controls.
    pub fn still_count(&self) -> usize {
        match self.kind {
            DemoKind::Photographs => self.photographs.len(),
            DemoKind::Strokes => self.stills.len(),
        }
    }

    /// When the last stroke ends.
    pub fn end_ms(&self) -> u32 {
        self.dissolve
            .as_ref()
            .and_then(|d| d.keyframes.last())
            .map_or_else(
                || self.strokes.iter().map(Stroke::end_ms).max().unwrap_or(0),
                |point| point.at_ms,
            )
    }

    /// Check every rule of the format (content/schema/README.md, "Demonstration files").
    pub fn check(&self) -> Result<()> {
        ensure!(!self.title.trim().is_empty(), "title is empty");
        if self.kind == DemoKind::Photographs {
            ensure!(
                (6..=12).contains(&self.photographs.len()),
                "a photo sequence needs 6 to 12 photographs"
            );
            for (n, photo) in self.photographs.iter().enumerate() {
                ensure!(
                    !photo.text.trim().is_empty(),
                    "photographs[{n}]: text is empty"
                );
                for path in [&photo.left, &photo.right] {
                    crate::validation::relative_path(path, &format!("photographs[{n}]"))?;
                }
            }
            return Ok(());
        }
        let Plate { width, height } = self.plate;
        for (name, side) in [("width", width), ("height", height)] {
            ensure!(
                side.is_finite() && side > 0. && side <= MAX_PLATE_SIDE,
                "plate {name} {side} must be above 0 and at most {MAX_PLATE_SIDE}"
            );
        }
        if let Some(d) = &self.dissolve {
            ensure!(
                self.strokes.is_empty()
                    && self.backdrop.is_empty()
                    && self.highlights.is_empty()
                    && self.gaze.is_empty(),
                "a photographic dissolve has no pencil marks or drawing guides"
            );
            for path in [&d.sharp, &d.grouped] {
                crate::validation::relative_path(path, "dissolve image")?;
            }
            ensure!(
                (2..=32).contains(&d.keyframes.len()),
                "dissolve requires 2 to 32 keyframes"
            );
            ensure!(d.keyframes[0].at_ms == 0, "dissolve must begin at zero");
            for (n, p) in d.keyframes.iter().enumerate() {
                ensure!(
                    (0.0..=1.0).contains(&p.mix),
                    "dissolve keyframe {n} mix must be between zero and one"
                );
                ensure!(
                    n == 0 || p.at_ms > d.keyframes[n - 1].at_ms,
                    "dissolve keyframe times must increase"
                );
            }
        } else {
            ensure!(!self.strokes.is_empty(), "strokes must contain an entry");
        }
        if self.strokes.len() > MAX_STROKES && self.backdrop.is_empty() {
            bail!(
                "{} strokes is over the budget of {MAX_STROKES} strokes per demonstration \
                 (each drawn with up to {MAX_PATHS_PER_STROKE} paths). Split it into two \
                 demonstrations or draw it with fewer strokes",
                self.strokes.len()
            );
        }
        if self.strokes.len() + self.backdrop.len() > MAX_STROKES {
            // The backdrop is drawn with the same paths as a stroke, so it shares the budget.
            bail!(
                "{} strokes and {} backdrop marks are over the budget of {MAX_STROKES} marks per \
                 demonstration (each drawn with up to {MAX_PATHS_PER_STROKE} paths). Draw the \
                 backdrop or the demonstration with fewer marks",
                self.strokes.len(),
                self.backdrop.len()
            );
        }
        let inside = |x: f32, y: f32| {
            x.is_finite()
                && y.is_finite()
                && (0. ..=width).contains(&x)
                && (0. ..=height).contains(&y)
        };
        let mut previous_start = 0;
        for (n, stroke) in self.strokes.iter().enumerate() {
            let at = format!("strokes[{n}]");
            ensure!(
                stroke.start_ms >= previous_start,
                "{at}: start_ms {} is before the previous stroke's {previous_start}; list strokes in the order they are drawn",
                stroke.start_ms
            );
            previous_start = stroke.start_ms;
            ensure!(stroke.duration_ms > 0, "{at}: duration_ms must be above 0");
            if let Some(caption) = &stroke.caption {
                ensure!(!caption.trim().is_empty(), "{at}: caption is empty");
            }
            self.check_mark(&at, stroke.tone, stroke.width, &stroke.points)?;
        }
        for (n, mark) in self.backdrop.iter().enumerate() {
            self.check_mark(
                &format!("backdrop[{n}]"),
                mark.tone,
                mark.width,
                &mark.points,
            )?;
        }
        let end = self.end_ms();
        ensure!(
            end <= MAX_DURATION_MS,
            "the last stroke ends at {end} ms; a demonstration lasts at most {MAX_DURATION_MS} ms"
        );
        ensure!(
            STILLS.contains(&self.stills.len()),
            "declares {} stills; a demonstration declares {} to {} stills, each with a text step",
            self.stills.len(),
            STILLS.start(),
            STILLS.end()
        );
        let mut previous = None;
        for (n, still) in self.stills.iter().enumerate() {
            ensure!(!still.text.trim().is_empty(), "stills[{n}]: text is empty");
            ensure!(
                still.at_ms <= end,
                "stills[{n}]: at_ms {} is after the last stroke ends at {end}",
                still.at_ms
            );
            ensure!(
                previous.is_none_or(|p| still.at_ms > p),
                "stills[{n}]: at_ms {} must come after the previous still",
                still.at_ms
            );
            previous = Some(still.at_ms);
        }
        let mut previous = None;
        for (n, gaze) in self.gaze.iter().enumerate() {
            match (gaze.x, gaze.y) {
                (Some(x), Some(y)) => ensure!(
                    inside(x, y),
                    "gaze[{n}]: ({x}, {y}) is outside the {width} by {height} plate"
                ),
                (None, None) => {}
                _ => bail!(
                    "gaze[{n}]: give both x and y, or neither to take the gaze dot off the plate"
                ),
            }
            ensure!(
                gaze.at_ms <= end,
                "gaze[{n}]: at_ms {} is after the last stroke ends at {end}",
                gaze.at_ms
            );
            ensure!(
                previous.is_none_or(|p| gaze.at_ms > p),
                "gaze[{n}]: at_ms {} must come after the previous gaze entry",
                gaze.at_ms
            );
            previous = Some(gaze.at_ms);
        }
        let mut previous = None;
        for (n, caption) in self.captions.iter().enumerate() {
            ensure!(
                !caption.text.trim().is_empty(),
                "captions[{n}]: text is empty"
            );
            ensure!(
                caption.at_ms <= end,
                "captions[{n}]: at_ms {} is after the last stroke ends at {end}",
                caption.at_ms
            );
            ensure!(
                previous.is_none_or(|p| caption.at_ms > p),
                "captions[{n}]: at_ms {} must come after the previous caption",
                caption.at_ms
            );
            previous = Some(caption.at_ms);
        }
        ensure!(
            self.highlights.len() <= MAX_HIGHLIGHTS,
            "{} highlights; a demonstration has at most {MAX_HIGHLIGHTS}",
            self.highlights.len()
        );
        for (n, light) in self.highlights.iter().enumerate() {
            let at = format!("highlights[{n}]");
            ensure!(
                light.from_ms <= light.until_ms && light.until_ms <= end,
                "{at}: from_ms {} to until_ms {} must run forward and end no later than the last stroke, at {end}",
                light.from_ms,
                light.until_ms
            );
            ensure!(
                light.width.is_finite() && light.width > 0. && light.width <= width.max(height),
                "{at}: width {} must be above 0 and at most the plate's longer side",
                light.width
            );
            ensure!(
                (2..=MAX_POINTS_PER_HIGHLIGHT).contains(&light.points.len()),
                "{at}: has {} points; a highlight has 2 to {MAX_POINTS_PER_HIGHLIGHT}",
                light.points.len()
            );
            for (k, &[x, y]) in light.points.iter().enumerate() {
                ensure!(
                    inside(x, y),
                    "{at}.points[{k}]: ({x}, {y}) is outside the {width} by {height} plate"
                );
            }
        }
        Ok(())
    }

    /// The rules a stroke and a backdrop mark share: tone, width and points on the plate.
    fn check_mark(
        &self,
        at: &str,
        tone: f32,
        mark_width: [f32; 2],
        points: &[[f32; 3]],
    ) -> Result<()> {
        let Plate { width, height } = self.plate;
        ensure!(
            tone.is_finite() && tone > 0. && tone <= 1.,
            "{at}: tone {tone} must be above 0 and at most 1"
        );
        let [thin, wide] = mark_width;
        ensure!(
            thin.is_finite()
                && wide.is_finite()
                && thin >= 0.
                && thin <= wide
                && wide > 0.
                && wide <= MAX_STROKE_WIDTH,
            "{at}: width [{thin}, {wide}] must run from at least 0 up to above 0 and at most {MAX_STROKE_WIDTH}"
        );
        ensure!(
            (2..=MAX_POINTS_PER_STROKE).contains(&points.len()),
            "{at}: has {} points; a stroke has 2 to {MAX_POINTS_PER_STROKE}",
            points.len()
        );
        for (k, &[x, y, pressure]) in points.iter().enumerate() {
            ensure!(
                x.is_finite()
                    && y.is_finite()
                    && (0. ..=width).contains(&x)
                    && (0. ..=height).contains(&y),
                "{at}.points[{k}]: ({x}, {y}) is outside the {width} by {height} plate"
            );
            ensure!(
                pressure.is_finite() && (0. ..=1.).contains(&pressure),
                "{at}.points[{k}]: pressure {pressure} is outside 0 to 1"
            );
        }
        Ok(())
    }
}
