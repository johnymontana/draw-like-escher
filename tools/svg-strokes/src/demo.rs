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

pub struct Demo {
    pub title: String,
    pub plate: (f64, f64),
    pub strokes: Vec<OutStroke>,
    pub stills: Vec<(u32, String)>,
    pub gaze: Vec<(u32, f64, f64)>,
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
            o.push_str("      \"points\": [\n");
            for (k, p) in s.points.iter().enumerate() {
                let comma = if k + 1 < s.points.len() { "," } else { "" };
                let _ = writeln!(
                    o,
                    "        [{}, {}, {}]{comma}",
                    num(p[0]),
                    num(p[1]),
                    num(p[2])
                );
            }
            o.push_str("      ]\n");
            let comma = if i + 1 < self.strokes.len() { "," } else { "" };
            let _ = writeln!(o, "    }}{comma}");
        }
        o.push_str("  ],\n  \"stills\": [\n");
        for (i, (at, t)) in self.stills.iter().enumerate() {
            let comma = if i + 1 < self.stills.len() { "," } else { "" };
            let _ = writeln!(o, "    {{ \"at_ms\": {at}, \"text\": {} }}{comma}", text(t));
        }
        if self.gaze.is_empty() {
            o.push_str("  ]\n");
        } else {
            o.push_str("  ],\n  \"gaze\": [\n");
            for (i, (at, x, y)) in self.gaze.iter().enumerate() {
                let comma = if i + 1 < self.gaze.len() { "," } else { "" };
                let _ = writeln!(
                    o,
                    "    {{ \"at_ms\": {at}, \"x\": {}, \"y\": {} }}{comma}",
                    num(*x),
                    num(*y)
                );
            }
            o.push_str("  ]\n");
        }
        o.push_str("}\n");
        o
    }
}
