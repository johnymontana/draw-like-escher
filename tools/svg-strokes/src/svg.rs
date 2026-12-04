//! Read the drawable shapes of an SVG file: their outlines as polylines in viewBox units, with
//! the paint and stroke width they are drawn with. Text, images, definitions and clip paths are
//! not marks and are left out.
use crate::geom::P;
use anyhow::{Context, Result, bail};
use std::{path::Path, str::FromStr};

/// An sRGB colour with its effective opacity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paint {
    pub rgb: [u8; 3],
    pub opacity: f64,
}

impl Paint {
    /// Relative lightness from 0 (black) to 1 (white), on the sRGB values.
    pub fn lightness(&self) -> f64 {
        let [r, g, b] = self.rgb.map(|c| c as f64 / 255.);
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }
    /// Colourfulness from 0 (grey) to 1 (a pure hue).
    pub fn saturation(&self) -> f64 {
        let max = *self.rgb.iter().max().unwrap() as f64;
        let min = *self.rgb.iter().min().unwrap() as f64;
        if max == 0. { 0. } else { (max - min) / max }
    }
    pub fn hex(&self) -> String {
        let [r, g, b] = self.rgb;
        format!("#{r:02x}{g:02x}{b:02x}")
    }
}

/// One subpath of a shape, already transformed into viewBox units.
#[derive(Clone, Debug)]
pub struct Subpath {
    pub pts: Vec<P>,
    pub closed: bool,
}

/// A drawable shape element.
#[derive(Clone, Debug)]
pub struct Element {
    /// 1-based position among the drawable shapes, in document order.
    pub index: usize,
    pub id: Option<String>,
    pub tag: String,
    pub subpaths: Vec<Subpath>,
    pub stroke: Option<Paint>,
    /// Stroke width in viewBox units.
    pub stroke_width: f64,
    pub fill: Option<Paint>,
    pub dashed: bool,
}

/// The shapes of one SVG file.
#[derive(Clone, Debug)]
pub struct Art {
    /// The viewBox: left, top, width, height.
    pub view: [f64; 4],
    pub title: Option<String>,
    pub elements: Vec<Element>,
}

/// Polylines in an element's own units, each with whether it is closed.
type Outlines = Vec<(Vec<(f64, f64)>, bool)>;

#[derive(Clone, Copy, Debug)]
struct Transform([f64; 6]);

impl Transform {
    const IDENTITY: Self = Self([1., 0., 0., 1., 0., 0.]);
    fn then(self, child: Transform) -> Transform {
        let [a, b, c, d, e, f] = self.0;
        let [a2, b2, c2, d2, e2, f2] = child.0;
        Transform([
            a * a2 + c * b2,
            b * a2 + d * b2,
            a * c2 + c * d2,
            b * c2 + d * d2,
            a * e2 + c * f2 + e,
            b * e2 + d * f2 + f,
        ])
    }
    fn apply(self, x: f64, y: f64) -> P {
        let [a, b, c, d, e, f] = self.0;
        P::new(a * x + c * y + e, b * x + d * y + f)
    }
    fn scale(self) -> f64 {
        let [a, b, c, d, ..] = self.0;
        (a * d - b * c).abs().sqrt()
    }
}

#[derive(Clone, Debug)]
enum PaintSpec {
    None,
    Color([u8; 3], f64),
}

#[derive(Clone, Debug)]
struct Style {
    transform: Transform,
    fill: PaintSpec,
    stroke: PaintSpec,
    stroke_width: f64,
    fill_opacity: f64,
    stroke_opacity: f64,
    opacity: f64,
    dashed: bool,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            transform: Transform::IDENTITY,
            fill: PaintSpec::Color([0, 0, 0], 1.),
            stroke: PaintSpec::None,
            stroke_width: 1.,
            fill_opacity: 1.,
            stroke_opacity: 1.,
            opacity: 1.,
            dashed: false,
        }
    }
}

fn number(text: &str) -> Option<f64> {
    let t = text.trim().trim_end_matches("px");
    t.parse::<f64>().ok().filter(|v| v.is_finite())
}

fn paint(text: &str) -> Option<PaintSpec> {
    match svgtypes::Paint::from_str(text).ok()? {
        svgtypes::Paint::None => Some(PaintSpec::None),
        svgtypes::Paint::Color(c) => Some(PaintSpec::Color(
            [c.red, c.green, c.blue],
            c.alpha as f64 / 255.,
        )),
        // Gradients and patterns read as a mid grey: the author decides what they become.
        svgtypes::Paint::FuncIRI(..) => Some(PaintSpec::Color([128, 128, 128], 1.)),
        _ => None,
    }
}

/// Presentation attributes and `style` declarations of one node, in that order.
fn declarations<'a>(node: &roxmltree::Node<'a, 'a>) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = node
        .attributes()
        .map(|a| (a.name().to_string(), a.value().to_string()))
        .collect();
    if let Some(style) = node.attribute("style") {
        for decl in style.split(';') {
            if let Some((k, v)) = decl.split_once(':') {
                out.push((k.trim().to_string(), v.trim().to_string()));
            }
        }
    }
    out
}

fn inherit(parent: &Style, node: &roxmltree::Node) -> Option<Style> {
    let mut s = parent.clone();
    s.opacity = 1.;
    let mut own_opacity = 1.;
    for (k, v) in declarations(node) {
        match k.as_str() {
            "display" if v.trim() == "none" => return None,
            "visibility" if v.trim() == "hidden" => return None,
            "fill" => s.fill = paint(&v).unwrap_or(s.fill),
            "stroke" => s.stroke = paint(&v).unwrap_or(s.stroke),
            "stroke-width" => s.stroke_width = number(&v).unwrap_or(s.stroke_width),
            "fill-opacity" => s.fill_opacity = number(&v).unwrap_or(1.),
            "stroke-opacity" => s.stroke_opacity = number(&v).unwrap_or(1.),
            "opacity" => own_opacity = number(&v).unwrap_or(1.),
            "stroke-dasharray" => s.dashed = v.trim() != "none" && !v.trim().is_empty(),
            "transform" => {
                if let Ok(t) = svgtypes::Transform::from_str(&v) {
                    s.transform = s.transform.then(Transform([t.a, t.b, t.c, t.d, t.e, t.f]));
                }
            }
            _ => {}
        }
    }
    s.opacity = parent.opacity * own_opacity;
    Some(s)
}

fn attr(node: &roxmltree::Node, name: &str) -> f64 {
    node.attribute(name).and_then(number).unwrap_or(0.)
}

/// Points of a cubic or quadratic Bézier after `from`, excluding `from` itself.
fn bezier(from: (f64, f64), ctrl: &[(f64, f64)], to: (f64, f64)) -> Vec<(f64, f64)> {
    let mut hull = from;
    let mut reach = 0.;
    for &c in ctrl.iter().chain(std::iter::once(&to)) {
        reach += (c.0 - hull.0).hypot(c.1 - hull.1);
        hull = c;
    }
    let n = ((reach / 2.).ceil() as usize).clamp(4, 96);
    (1..=n)
        .map(|k| {
            let t = k as f64 / n as f64;
            let u = 1. - t;
            match ctrl {
                [c] => (
                    u * u * from.0 + 2. * u * t * c.0 + t * t * to.0,
                    u * u * from.1 + 2. * u * t * c.1 + t * t * to.1,
                ),
                [c1, c2] => (
                    u * u * u * from.0
                        + 3. * u * u * t * c1.0
                        + 3. * u * t * t * c2.0
                        + t * t * t * to.0,
                    u * u * u * from.1
                        + 3. * u * u * t * c1.1
                        + 3. * u * t * t * c2.1
                        + t * t * t * to.1,
                ),
                _ => to,
            }
        })
        .collect()
}

/// Subpaths of a `d` attribute in the element's own units.
fn path_data(d: &str) -> Result<Outlines> {
    use svgtypes::SimplePathSegment as S;
    let mut out: Outlines = Vec::new();
    let mut current: Vec<(f64, f64)> = Vec::new();
    let mut start = (0., 0.);
    let mut at = (0., 0.);
    for seg in svgtypes::SimplifyingPathParser::from(d) {
        match seg.context("path data")? {
            S::MoveTo { x, y } => {
                if current.len() >= 2 {
                    out.push((std::mem::take(&mut current), false));
                }
                current = vec![(x, y)];
                start = (x, y);
                at = (x, y);
            }
            S::LineTo { x, y } => {
                current.push((x, y));
                at = (x, y);
            }
            S::Quadratic { x1, y1, x, y } => {
                current.extend(bezier(at, &[(x1, y1)], (x, y)));
                at = (x, y);
            }
            S::CurveTo {
                x1,
                y1,
                x2,
                y2,
                x,
                y,
            } => {
                current.extend(bezier(at, &[(x1, y1), (x2, y2)], (x, y)));
                at = (x, y);
            }
            S::ClosePath => {
                current.push(start);
                if current.len() >= 2 {
                    out.push((std::mem::take(&mut current), true));
                }
                current = vec![start];
                at = start;
            }
        }
    }
    if current.len() >= 2 {
        out.push((current, false));
    }
    Ok(out)
}

/// An ellipse as a closed polyline, from the top, anticlockwise as seen, the way a
/// right-handed illustrator usually draws one.
fn ellipse(cx: f64, cy: f64, rx: f64, ry: f64) -> Vec<(f64, f64)> {
    let around = std::f64::consts::TAU * (rx.max(ry));
    let n = ((around / 3.).ceil() as usize).clamp(24, 160);
    (0..=n)
        .map(|k| {
            let a = std::f64::consts::TAU * k as f64 / n as f64;
            (cx - rx * a.sin(), cy - ry * a.cos())
        })
        .collect()
}

fn geometry(node: &roxmltree::Node) -> Result<Outlines> {
    Ok(match node.tag_name().name() {
        "path" => path_data(node.attribute("d").unwrap_or(""))?,
        "line" => vec![(
            vec![
                (attr(node, "x1"), attr(node, "y1")),
                (attr(node, "x2"), attr(node, "y2")),
            ],
            false,
        )],
        tag @ ("polyline" | "polygon") => {
            let mut pts: Vec<(f64, f64)> =
                svgtypes::PointsParser::from(node.attribute("points").unwrap_or("")).collect();
            let closed = tag == "polygon";
            if closed && let Some(&first) = pts.first() {
                pts.push(first);
            }
            vec![(pts, closed)]
        }
        "rect" => {
            let (x, y, w, h) = (
                attr(node, "x"),
                attr(node, "y"),
                attr(node, "width"),
                attr(node, "height"),
            );
            if w <= 0. || h <= 0. {
                Vec::new()
            } else {
                vec![(
                    vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h), (x, y)],
                    true,
                )]
            }
        }
        "circle" => {
            let r = attr(node, "r");
            if r <= 0. {
                Vec::new()
            } else {
                vec![(ellipse(attr(node, "cx"), attr(node, "cy"), r, r), true)]
            }
        }
        "ellipse" => {
            let (rx, ry) = (attr(node, "rx"), attr(node, "ry"));
            if rx <= 0. || ry <= 0. {
                Vec::new()
            } else {
                vec![(ellipse(attr(node, "cx"), attr(node, "cy"), rx, ry), true)]
            }
        }
        _ => Vec::new(),
    })
}

const SHAPES: [&str; 7] = [
    "path", "line", "polyline", "polygon", "rect", "circle", "ellipse",
];
/// Subtrees that hold no marks of their own.
const SKIPPED: [&str; 12] = [
    "defs", "clipPath", "mask", "marker", "pattern", "symbol", "title", "desc", "metadata", "text",
    "image", "style",
];

fn resolve(spec: &PaintSpec, own: f64, opacity: f64) -> Option<Paint> {
    match spec {
        PaintSpec::None => None,
        PaintSpec::Color(rgb, alpha) => Some(Paint {
            rgb: *rgb,
            opacity: (alpha * own * opacity).clamp(0., 1.),
        }),
    }
    .filter(|p| p.opacity > 0.)
}

fn walk(node: roxmltree::Node, style: &Style, out: &mut Vec<Element>) -> Result<()> {
    for child in node.children().filter(|n| n.is_element()) {
        let name = child.tag_name().name();
        if SKIPPED.contains(&name) {
            continue;
        }
        let Some(s) = inherit(style, &child) else {
            continue;
        };
        if SHAPES.contains(&name) {
            let subpaths: Vec<Subpath> = geometry(&child)
                .with_context(|| format!("<{name}> element {}", out.len() + 1))?
                .into_iter()
                .map(|(pts, closed)| Subpath {
                    pts: pts.iter().map(|&(x, y)| s.transform.apply(x, y)).collect(),
                    closed,
                })
                .collect();
            let stroke =
                resolve(&s.stroke, s.stroke_opacity, s.opacity).filter(|_| s.stroke_width > 0.);
            let fill = resolve(&s.fill, s.fill_opacity, s.opacity);
            if !subpaths.is_empty() && (stroke.is_some() || fill.is_some()) {
                out.push(Element {
                    index: out.len() + 1,
                    id: child.attribute("id").map(str::to_string),
                    tag: name.to_string(),
                    subpaths,
                    stroke,
                    stroke_width: s.stroke_width * s.transform.scale(),
                    fill,
                    dashed: s.dashed,
                });
            }
        } else {
            walk(child, &s, out)?;
        }
    }
    Ok(())
}

impl Art {
    pub fn read(file: &Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(file).with_context(|| format!("reading {}", file.display()))?;
        Self::parse(&text).with_context(|| format!("{}", file.display()))
    }

    pub fn parse(text: &str) -> Result<Self> {
        let doc = roxmltree::Document::parse(text).context("not well-formed XML")?;
        let root = doc.root_element();
        if root.tag_name().name() != "svg" {
            bail!(
                "the root element is <{}>, not <svg>",
                root.tag_name().name()
            );
        }
        let view = match root.attribute("viewBox") {
            Some(v) => {
                let vb = svgtypes::ViewBox::from_str(v).context("viewBox")?;
                [vb.x, vb.y, vb.w, vb.h]
            }
            None => [0., 0., attr(&root, "width"), attr(&root, "height")],
        };
        if view[2] <= 0. || view[3] <= 0. {
            bail!("the SVG has no viewBox and no width and height");
        }
        let title = root
            .children()
            .find(|n| n.has_tag_name("title"))
            .and_then(|n| n.text())
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty());
        let mut elements = Vec::new();
        let style = inherit(&Style::default(), &root).unwrap_or_default();
        walk(root, &style, &mut elements)?;
        Ok(Self {
            view,
            title,
            elements,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_shapes_paint_and_transforms() {
        let art = Art::parse(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 50">
              <title>Sample</title><text x="1" y="1">words</text>
              <rect width="100" height="50" fill="#faf7ef"/>
              <g transform="translate(10 5)" stroke="#383831" opacity="0.5">
                <path d="M 0 0 L 20 0" fill="none" stroke-width="2"/>
              </g>
              <circle cx="50" cy="25" r="5" fill="none" stroke="#a14a31"/>
            </svg>"##,
        )
        .unwrap();
        assert_eq!(art.title.as_deref(), Some("Sample"));
        assert_eq!(art.elements.len(), 3);
        let line = &art.elements[1];
        assert_eq!(line.subpaths[0].pts[0], P::new(10., 5.));
        assert_eq!(line.stroke.unwrap().opacity, 0.5);
        assert_eq!(line.stroke_width, 2.);
        assert!(line.fill.is_none());
        let circle = &art.elements[2];
        assert!(circle.subpaths[0].closed);
        // Starts at the top.
        assert!((circle.subpaths[0].pts[0].y - 20.).abs() < 1e-9);
    }
}
