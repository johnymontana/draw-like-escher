//! What each SVG shape becomes as pencil marks: centre lines a pencil can draw in one stroke,
//! with the width and tone the art suggests, and why a shape is left out of a first draft.
use crate::geom::{Line, P, Rect, ribbon, split_marks};
use crate::svg::{Art, Element};

/// A paint lighter than this is paper or a tint, not a pencil mark.
const PAPER_LIGHTNESS: f64 = 0.8;
/// A paint more colourful than this is a teaching annotation (a green arrow, a red circle),
/// not graphite.
const COLOURED: f64 = 0.35;
/// A ribbon wider than this is laid with the side of the lead.
const SIDE_WIDTH: f64 = 6.;
/// Pieces shorter than this are dropped.
const SHORTEST: f64 = 1.5;

/// How a shape is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A stroked outline: its centre line is the pencil path.
    Line,
    /// A filled long, narrow shape: its centre line is the pencil path and its local width
    /// becomes pressure.
    Ribbon,
    /// A filled area that is not one mark (a tone patch, a dot, an arrowhead).
    Area,
}

/// One SVG shape as candidate strokes.
#[derive(Clone, Debug)]
pub struct Marks {
    pub index: usize,
    pub id: Option<String>,
    pub kind: Kind,
    /// Pieces in drawing order, each drawable as one stroke.
    pub pieces: Vec<Line>,
    /// Stroke width, or the widest point of a ribbon, in art units.
    pub width: f64,
    /// Suggested darkness, above 0 and at most 1.
    pub tone: f64,
    /// Why a first draft leaves this shape out, if it does.
    pub skip: Option<String>,
    /// A one-line description of the source shape, for the plan.
    pub note: String,
}

impl Marks {
    /// The reference a plan uses for this shape: `#id` when the shape has an id, else its
    /// position.
    pub fn reference(&self) -> String {
        match &self.id {
            Some(id) => format!("#{id}"),
            None => self.index.to_string(),
        }
    }
    pub fn length(&self) -> f64 {
        self.pieces.iter().map(Line::length).sum::<f64>().max(0.)
    }
}

fn tone_of(lightness: f64, opacity: f64) -> f64 {
    let t = ((1. - lightness) * opacity).clamp(0.05, 1.);
    (t * 100.).round() / 100.
}

fn bounds(e: &Element) -> (P, P) {
    let mut lo = P::new(f64::MAX, f64::MAX);
    let mut hi = P::new(f64::MIN, f64::MIN);
    for p in e.subpaths.iter().flat_map(|s| &s.pts) {
        lo = P::new(lo.x.min(p.x), lo.y.min(p.y));
        hi = P::new(hi.x.max(p.x), hi.y.max(p.y));
    }
    (lo, hi)
}

/// The candidate strokes of one shape, cropped to `crop`.
pub fn marks(e: &Element, art: &Art, crop: Rect) -> Marks {
    let (lo, hi) = bounds(e);
    let size = format!(
        "{:.0} by {:.0} at ({:.0}, {:.0})",
        hi.x - lo.x,
        hi.y - lo.y,
        lo.x,
        lo.y
    );
    let [_, _, vw, vh] = art.view;
    let covers_plate = (hi.x - lo.x) * (hi.y - lo.y) >= 0.9 * vw * vh;
    let mut skip = None;
    let (kind, pieces, width, tone, note);
    if let Some(stroke) = e.stroke {
        kind = Kind::Line;
        width = e.stroke_width;
        tone = tone_of(stroke.lightness(), stroke.opacity);
        let window = (2. * width).max(4.);
        pieces = e
            .subpaths
            .iter()
            .flat_map(|s| split_marks(&s.pts, window))
            .map(Line::new)
            .collect::<Vec<_>>();
        note = format!(
            "{} stroked {} {:.1} wide{}, {size}",
            e.tag,
            stroke.hex(),
            width,
            if e.dashed { ", dashed" } else { "" }
        );
        if stroke.lightness() > 0.85 {
            skip = Some("paper-coloured line".into());
        } else if stroke.saturation() > COLOURED {
            skip = Some("coloured teaching mark, not graphite".into());
        }
    } else {
        let fill = e.fill.expect("an element has a stroke or a fill");
        tone = tone_of(fill.lightness(), fill.opacity);
        let ribbons: Vec<Line> = e
            .subpaths
            .iter()
            .filter(|s| s.closed || s.pts.len() >= 3)
            .filter_map(|s| ribbon(&s.pts))
            .collect();
        let closed = e.subpaths.iter().filter(|s| s.pts.len() >= 3).count();
        if !ribbons.is_empty() && ribbons.len() == closed {
            kind = Kind::Ribbon;
            width = ribbons
                .iter()
                .flat_map(|r| r.widths.iter().flatten())
                .copied()
                .fold(0., f64::max);
            pieces = ribbons;
            note = format!("{} filled {} as one broad mark, {size}", e.tag, fill.hex());
        } else {
            kind = Kind::Area;
            width = 1.;
            pieces = e
                .subpaths
                .iter()
                .flat_map(|s| split_marks(&s.pts, 4.))
                .map(Line::new)
                .collect();
            note = format!("{} filled {} area, {size}", e.tag, fill.hex());
            skip = Some("filled area: shade it as separate hatching strokes".into());
        }
        if fill.lightness() > PAPER_LIGHTNESS {
            skip = Some("paper or a light tint".into());
        } else if fill.saturation() > COLOURED {
            skip = Some("coloured teaching mark, not graphite".into());
        }
    }
    if covers_plate && skip.is_none() {
        skip = Some("covers the whole plate".into());
    }
    let pieces: Vec<Line> = pieces
        .iter()
        .flat_map(|l| {
            if l.pts.iter().all(|&p| crop.contains(p)) {
                vec![l.clone()]
            } else {
                l.crop(crop)
            }
        })
        .filter(|l| l.length() >= SHORTEST)
        .collect();
    if pieces.is_empty() && skip.is_none() {
        skip = Some("nothing left inside the plate".into());
    }
    Marks {
        index: e.index,
        id: e.id.clone(),
        kind,
        pieces,
        width,
        tone,
        skip,
        note,
    }
}

/// Whether a ribbon is broad enough to be laid with the side of the lead.
pub fn side_of_lead(m: &Marks) -> bool {
    m.kind == Kind::Ribbon && m.width > SIDE_WIDTH
}
