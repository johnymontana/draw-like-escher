//! The demonstration file the converter writes, in the format of content/schema/README.md
//! ("Demonstration files"), laid out one point per line like the schema fixture.
use std::fmt::Write;

pub struct OutStroke {
    pub start_ms: u32,
    pub duration_ms: u32,
    pub tone: f64,
    pub width: [f64; 2],
    pub lead_side: bool,
    pub caption: Option<String>,
    /// `[x, y, pressure]` in plate units.
    pub points: Vec<[f64; 3]>,
}

/// A mark on the plate from the start: tone, width, side of the lead and points, as a stroke.
pub struct OutMark {
    pub tone: f64,
    pub width: [f64; 2],
    pub lead_side: bool,
    pub points: Vec<[f64; 3]>,
}

/// A band of construction colour shown from `from_ms` to `until_ms`.
pub struct OutLight {
    pub from_ms: u32,
    pub until_ms: u32,
    pub width: f64,
    pub points: Vec<[f64; 2]>,
}

pub struct Demo {
    pub title: String,
    pub plate: (f64, f64),
    pub strokes: Vec<OutStroke>,
    pub stills: Vec<(u32, String)>,
    /// When, and where the illustrator looks; `None` takes the gaze dot off the plate.
    pub gaze: Vec<(u32, Option<(f64, f64)>)>,
    pub backdrop: Vec<OutMark>,
    pub highlights: Vec<OutLight>,
    /// Captions at fixed times, `(at_ms, text)`.
    pub captions: Vec<(u32, String)>,
}

/// Points one per line, as `[x, y, pressure]` or `[x, y]`, indented for a stroke's body.
fn points<const N: usize>(o: &mut String, pts: &[[f64; N]]) {
    o.push_str("      \"points\": [\n");
    for (k, p) in pts.iter().enumerate() {
        let comma = if k + 1 < pts.len() { "," } else { "" };
        let values: Vec<String> = p.iter().map(|&v| num(v)).collect();
        let _ = writeln!(o, "        [{}]{comma}", values.join(", "));
    }
    o.push_str("      ]\n");
}

fn num(v: f64) -> String {
    let r = (v * 100.).round() / 100.;
    if r == 0. { "0".into() } else { format!("{r}") }
}

fn text(s: &str) -> String {
    serde_json::to_string(s).expect("a string serializes")
}

impl Demo {
    pub fn end_ms(&self) -> u32 {
        self.strokes
            .iter()
            .map(|s| s.start_ms + s.duration_ms)
            .max()
            .unwrap_or(0)
    }

    pub fn to_json(&self) -> String {
        let mut o = String::new();
        o.push_str("{\n  \"kind\": \"strokes\",\n");
        let _ = writeln!(o, "  \"title\": {},", text(&self.title));
        let _ = writeln!(
            o,
            "  \"plate\": {{ \"width\": {}, \"height\": {} }},",
            num(self.plate.0),
            num(self.plate.1)
        );
        o.push_str("  \"strokes\": [\n");
        for (i, s) in self.strokes.iter().enumerate() {
            o.push_str("    {\n");
            let _ = writeln!(o, "      \"start_ms\": {},", s.start_ms);
            let _ = writeln!(o, "      \"duration_ms\": {},", s.duration_ms);
            let _ = writeln!(o, "      \"tone\": {},", num(s.tone));
            let _ = writeln!(
                o,
                "      \"width\": [{}, {}],",
                num(s.width[0]),
                num(s.width[1])
            );
            if s.lead_side {
                o.push_str("      \"lead\": \"side\",\n");
            }
            if let Some(c) = &s.caption {
                let _ = writeln!(o, "      \"caption\": {},", text(c));
            }
            points(&mut o, &s.points);
            let comma = if i + 1 < self.strokes.len() { "," } else { "" };
            let _ = writeln!(o, "    }}{comma}");
        }
        o.push_str("  ],\n  \"stills\": [\n");
        for (i, (at, t)) in self.stills.iter().enumerate() {
            let comma = if i + 1 < self.stills.len() { "," } else { "" };
            let _ = writeln!(o, "    {{ \"at_ms\": {at}, \"text\": {} }}{comma}", text(t));
        }
        // Optional lists follow the stills only when they hold an entry, so a plan that uses
        // none of them builds the same file it always did.
        let mut lists: Vec<(&str, String)> = Vec::new();
        if !self.gaze.is_empty() {
            let mut g = String::new();
            for (i, (at, place)) in self.gaze.iter().enumerate() {
                let comma = if i + 1 < self.gaze.len() { "," } else { "" };
                let _ = match place {
                    Some((x, y)) => writeln!(
                        g,
                        "    {{ \"at_ms\": {at}, \"x\": {}, \"y\": {} }}{comma}",
                        num(*x),
                        num(*y)
                    ),
                    None => writeln!(g, "    {{ \"at_ms\": {at} }}{comma}"),
                };
            }
            lists.push(("gaze", g));
        }
        if !self.backdrop.is_empty() {
            let mut b = String::new();
            for (i, m) in self.backdrop.iter().enumerate() {
                b.push_str("    {\n");
                let _ = writeln!(b, "      \"tone\": {},", num(m.tone));
                let _ = writeln!(
                    b,
                    "      \"width\": [{}, {}],",
                    num(m.width[0]),
                    num(m.width[1])
                );
                if m.lead_side {
                    b.push_str("      \"lead\": \"side\",\n");
                }
                points(&mut b, &m.points);
                let comma = if i + 1 < self.backdrop.len() { "," } else { "" };
                let _ = writeln!(b, "    }}{comma}");
            }
            lists.push(("backdrop", b));
        }
        if !self.highlights.is_empty() {
            let mut h = String::new();
            for (i, l) in self.highlights.iter().enumerate() {
                h.push_str("    {\n");
                let _ = writeln!(h, "      \"from_ms\": {},", l.from_ms);
                let _ = writeln!(h, "      \"until_ms\": {},", l.until_ms);
                let _ = writeln!(h, "      \"width\": {},", num(l.width));
                points(&mut h, &l.points);
                let comma = if i + 1 < self.highlights.len() {
                    ","
                } else {
                    ""
                };
                let _ = writeln!(h, "    }}{comma}");
            }
            lists.push(("highlights", h));
        }
        if !self.captions.is_empty() {
            let mut c = String::new();
            for (i, (at, t)) in self.captions.iter().enumerate() {
                let comma = if i + 1 < self.captions.len() { "," } else { "" };
                let _ = writeln!(c, "    {{ \"at_ms\": {at}, \"text\": {} }}{comma}", text(t));
            }
            lists.push(("captions", c));
        }
        for (name, body) in lists {
            let _ = write!(o, "  ],\n  \"{name}\": [\n{body}");
        }
        o.push_str("  ]\n");
        o.push_str("}\n");
        o
    }
}
