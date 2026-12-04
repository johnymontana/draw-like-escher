//! End-to-end checks: real lesson art and the worked examples, each result loaded by the
//! studio's curriculum loader.
use crate::loader;
use crate::plan::{Plan, build, draft, draft_stills};
use crate::svg::Art;
use std::path::{Path, PathBuf};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Draft a plan for `svg`, add the placeholder stills, build it and load it.
fn draft_and_load(art: &Art) -> anyhow::Result<studio_curriculum::Demonstration> {
    let mut plan = draft(art, String::new(), "art")?;
    let first = build(&plan, art)?;
    plan.stills = draft_stills(&first.demo);
    let built = build(&plan, art)?;
    loader::check(built.demo.to_json().as_bytes())
}

#[test]
fn the_marks_taper_converts_to_a_file_that_loads_under_format_2() {
    let art = Art::read(&repo().join("content/studio/foundations/marks/art/taper.svg")).unwrap();
    let demo = draft_and_load(&art).expect("the taper draft loads");
    // The construction line and the taper; the page colour is left out.
    assert_eq!(demo.strokes.len(), 2);
    assert_eq!(demo.stills.len(), 4);
    let taper = &demo.strokes[1];
    let first = taper.points.first().unwrap();
    let last = taper.points.last().unwrap();
    assert!(first[0] < last[0], "drawn from the broad end at the left");
    assert_eq!(last[2], 0., "the pencil has lifted at the fine end");
    let peak = taper.points.iter().map(|p| p[2]).fold(0., f32::max);
    assert!(
        peak >= 0.95,
        "the widest point of the drawn taper is full pressure: {peak}"
    );
    assert_eq!(taper.width[0], 0.);
    assert!((13. ..=15.).contains(&taper.width[1]), "{:?}", taper.width);
}

#[test]
fn every_lesson_svg_drafts_to_a_file_that_loads_or_has_no_marks() {
    let mut files = Vec::new();
    crate::svg_files(&repo().join("content/studio"), &mut files).unwrap();
    assert!(files.len() >= 64, "found {} SVG sources", files.len());
    let mut loaded = 0;
    for f in &files {
        let art = Art::read(f).unwrap();
        let drawn = draft(&art, String::new(), "art")
            .unwrap()
            .strokes
            .iter()
            .filter(|e| !e.skip)
            .count();
        match draft_and_load(&art) {
            Ok(demo) => {
                assert!(demo.strokes.len() <= studio_curriculum::demo::MAX_STROKES);
                loaded += 1;
            }
            Err(e) => assert_eq!(drawn, 0, "{}: {e:#}", f.display()),
        }
    }
    assert!(
        loaded >= files.len() - 3,
        "{loaded} of {} load",
        files.len()
    );
}

#[test]
fn the_worked_examples_build_load_and_match_their_committed_files() {
    let dir = repo().join("tools/svg-strokes/worked-examples");
    let mut plans: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.to_string_lossy().ends_with(".strokes.json"))
        .collect();
    plans.sort();
    assert!(plans.len() >= 3, "{plans:?}");
    for p in plans {
        let plan: Plan = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
        let art = Art::read(&dir.join(&plan.svg)).unwrap();
        let json = build(&plan, &art).unwrap().demo.to_json();
        let demo =
            loader::check(json.as_bytes()).unwrap_or_else(|e| panic!("{}: {e:#}", p.display()));
        assert!((4..=8).contains(&demo.stills.len()));
        let committed = p.to_string_lossy().replace(".strokes.json", ".demo.json");
        assert_eq!(
            std::fs::read_to_string(&committed).unwrap(),
            json,
            "{committed} is stale: run svg-strokes build {}",
            p.display()
        );
    }
}

const EIGHT: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 200">
  <rect width="200" height="200" fill="#faf7ef"/>
  <path d="M 20 20 L 180 180 L 180 20 L 20 180" stroke="#333" stroke-width="2" fill="none"/>
  <path d="M 20 100 L 100 100 L 22 104" stroke="#333" stroke-width="2" fill="none"/>
</svg>"##;

#[test]
fn a_stroke_that_crosses_or_retraces_itself_becomes_separate_strokes() {
    let art = Art::parse(EIGHT).unwrap();
    let demo = draft_and_load(&art).unwrap();
    // The figure of eight splits where it crosses; the hairpin splits at its turn.
    assert_eq!(demo.strokes.len(), 4);
}

fn plan(json: &str) -> Plan {
    serde_json::from_str(json).unwrap()
}

#[test]
fn a_plan_sets_order_direction_speed_captions_and_stills() {
    let art = Art::parse(EIGHT).unwrap();
    let p = plan(
        r#"{ "svg": "", "title": "Order", "speed": 100, "pause_ms": 500, "strokes": [
            { "shape": "3", "part": 2, "reverse": true, "caption": "Back along the line.",
              "still": "One." },
            { "shape": "2", "cuts": [0.5], "speed": 200, "still": "Two." },
            { "shape": "3", "part": 1, "duration_ms": 900, "pressure": [1, 0], "still": "Three.",
              "look": [100, 100] }
        ], "stills": [{ "at_ms": 100, "text": "Zero." }] }"#,
    );
    let demo = build(&p, &art).unwrap().demo;
    // Part 2 of the hairpin reversed, then the eight's two pieces each cut in half, then
    // part 1 of the hairpin.
    assert_eq!(demo.strokes.len(), 6);
    let s0 = &demo.strokes[0];
    assert_eq!(s0.caption.as_deref(), Some("Back along the line."));
    assert!(
        (s0.points[0][0] - 22.).abs() < 0.5,
        "reversed: {:?}",
        s0.points[0]
    );
    assert_eq!(demo.strokes[1].start_ms, s0.start_ms + s0.duration_ms + 500);
    let last = demo.strokes.last().unwrap();
    assert_eq!(last.duration_ms, 900);
    assert_eq!(last.points[0][2], 1.);
    assert_eq!(last.points.last().unwrap()[2], 0.);
    let texts: Vec<&str> = demo.stills.iter().map(|(_, t)| t.as_str()).collect();
    assert_eq!(texts, ["Zero.", "One.", "Two.", "Three."]);
    assert_eq!(demo.stills[3].0, demo.end_ms());
    assert_eq!(demo.gaze, [(last.start_ms, 100., 100.)]);
    loader::check(demo.to_json().as_bytes()).unwrap();
}

#[test]
fn plan_mistakes_are_named() {
    let art = Art::parse(EIGHT).unwrap();
    let err = |json: &str| build(&plan(json), &art).err().unwrap().to_string();
    let head = r#""svg": "", "title": "T", "speed": 100"#;
    assert!(
        err(&format!(r#"{{ {head}, "strokes": [{{ "shape": "9" }}] }}"#))
            .contains("strokes[0] (shape 9): the SVG has no shape 9")
    );
    assert!(
        err(&format!(
            r#"{{ {head}, "strokes": [{{ "shape": "2", "part": 3 }}] }}"#
        ))
        .contains("part 3 asked for, but the shape converts to 2 part(s)")
    );
    assert!(
        err(&format!(
            r#"{{ {head}, "strokes": [{{ "shape": "2", "pressure": "shape" }}] }}"#
        ))
        .contains("pressure \"shape\" needs a filled shape")
    );
    assert!(
        err(&format!(
            r#"{{ {head}, "strokes": [{{ "shape": "2", "still": "A" }}],
               "stills": [{{ "at_ms": 0, "text": "B" }}, {{ "at_ms": 0, "text": "C" }}] }}"#
        ))
        .contains("both take a still at 0 ms")
    );
}

#[test]
fn the_loader_message_comes_through() {
    let art = Art::parse(EIGHT).unwrap();
    let p = plan(
        r#"{ "svg": "", "title": "Too few stills", "speed": 100,
             "strokes": [{ "shape": "2", "still": "Only one." }] }"#,
    );
    let json = build(&p, &art).unwrap().demo.to_json();
    let e = loader::check(json.as_bytes()).err().unwrap().to_string();
    assert!(
        e.contains("declares 1 stills; a demonstration declares 4 to 8 stills"),
        "{e}"
    );
    assert!(!e.contains("svg-strokes-check"), "no temporary paths: {e}");
}

#[test]
fn ranges_draw_several_shapes_in_either_order() {
    let art = Art::parse(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
          <path d="M 10 10 L 10 90" stroke="#333"/><path d="M 20 10 L 20 90" stroke="#333"/>
          <path d="M 30 10 L 30 90" stroke="#333"/></svg>"##,
    )
    .unwrap();
    let p = plan(
        r#"{ "svg": "", "title": "Hatching", "speed": 400, "strokes": [
             { "shape": "3-1", "reverse": true, "pressure": "taper" }] }"#,
    );
    let demo = build(&p, &art).unwrap().demo;
    let xs: Vec<f64> = demo.strokes.iter().map(|s| s.points[0][0]).collect();
    assert_eq!(xs, [30., 20., 10.]);
    assert!(
        demo.strokes.iter().all(|s| s.points[0][1] == 90.),
        "pulled upward"
    );
}
