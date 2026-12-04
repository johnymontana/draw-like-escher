//! Demonstration files: recorded pencil strokes that show how a mark is made (lesson format 2).
//!
//! The file format is specified in `content/schema/README.md` under "Demonstration files".
//! The limits below are part of that contract; change both together.
use anyhow::{Result, bail, ensure};
use serde::Deserialize;
use std::{fs, path::Path};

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
/// Largest demonstration file read.
const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;

/// What a demonstration file holds. Only recorded strokes exist so far.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DemoKind {
    #[default]
    Strokes,
}

/// A parsed and checked demonstration file.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Demonstration {
    pub kind: DemoKind,
    pub title: String,
    pub plate: Plate,
    pub strokes: Vec<Stroke>,
    pub stills: Vec<Still>,
    #[serde(default)]
    pub gaze: Vec<Gaze>,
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

/// A frame shown without motion: the plate as drawn at `at_ms`, with its text step.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Still {
    pub at_ms: u32,
    pub text: String,
}

/// Where the illustrator looks from `at_ms` until the next entry.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gaze {
    pub at_ms: u32,
    pub x: f32,
    pub y: f32,
}

impl Demonstration {
    /// Read and check the demonstration file at `file`.
    pub(crate) fn load(file: &Path) -> Result<Self> {
        let size = fs::metadata(file)?.len();
        ensure!(
            size <= MAX_FILE_BYTES,
            "{} is {size} bytes; a demonstration file holds at most {MAX_FILE_BYTES} bytes",
            file.display()
        );
        let bytes = fs::read(file)?;
        let demo: Self = serde_json::from_slice(&bytes)
            .map_err(|err| anyhow::anyhow!("{}: {err}", file.display()))?;
        demo.check()
            .map_err(|err| anyhow::anyhow!("{}: {err}", file.display()))?;
        Ok(demo)
    }

    /// When the last stroke ends.
    pub fn end_ms(&self) -> u32 {
        self.strokes.iter().map(Stroke::end_ms).max().unwrap_or(0)
    }

    fn check(&self) -> Result<()> {
        ensure!(!self.title.trim().is_empty(), "title is empty");
        let Plate { width, height } = self.plate;
        for (name, side) in [("width", width), ("height", height)] {
            ensure!(
                side.is_finite() && side > 0. && side <= MAX_PLATE_SIDE,
                "plate {name} {side} must be above 0 and at most {MAX_PLATE_SIDE}"
            );
        }
        ensure!(!self.strokes.is_empty(), "strokes must contain an entry");
        if self.strokes.len() > MAX_STROKES {
            bail!(
                "{} strokes is over the budget of {MAX_STROKES} strokes per demonstration \
                 (each drawn with up to {MAX_PATHS_PER_STROKE} paths). Split it into two \
                 demonstrations or draw it with fewer strokes",
                self.strokes.len()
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
            ensure!(
                stroke.tone.is_finite() && stroke.tone > 0. && stroke.tone <= 1.,
                "{at}: tone {} must be above 0 and at most 1",
                stroke.tone
            );
            let [thin, wide] = stroke.width;
            ensure!(
                thin.is_finite()
                    && wide.is_finite()
                    && thin >= 0.
                    && thin <= wide
                    && wide > 0.
                    && wide <= MAX_STROKE_WIDTH,
                "{at}: width [{thin}, {wide}] must run from at least 0 up to above 0 and at most {MAX_STROKE_WIDTH}"
            );
            if let Some(caption) = &stroke.caption {
                ensure!(!caption.trim().is_empty(), "{at}: caption is empty");
            }
            ensure!(
                (2..=MAX_POINTS_PER_STROKE).contains(&stroke.points.len()),
                "{at}: has {} points; a stroke has 2 to {MAX_POINTS_PER_STROKE}",
                stroke.points.len()
            );
            for (k, &[x, y, pressure]) in stroke.points.iter().enumerate() {
                ensure!(
                    inside(x, y),
                    "{at}.points[{k}]: ({x}, {y}) is outside the {width} by {height} plate"
                );
                ensure!(
                    pressure.is_finite() && (0. ..=1.).contains(&pressure),
                    "{at}.points[{k}]: pressure {pressure} is outside 0 to 1"
                );
            }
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
            ensure!(
                inside(gaze.x, gaze.y),
                "gaze[{n}]: ({}, {}) is outside the {width} by {height} plate",
                gaze.x,
                gaze.y
            );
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
        Ok(())
    }
}
