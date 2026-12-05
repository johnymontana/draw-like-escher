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
    let curriculum = repo().join("content/studio");
    crate::svg_files(&curriculum, &mut files).unwrap();
    assert!(files.len() >= 64, "found {} SVG sources", files.len());
    for file in &files {
        let art = Art::read(file).unwrap();
        let relative = file.strip_prefix(&curriculum).unwrap().to_str().unwrap();
        let drawn = draft(&art, String::new(), "art")
            .unwrap()
            .strokes
            .iter()
            .any(|entry| !entry.skip);
        if drawn {
            let demo = draft_and_load(&art).unwrap_or_else(|e| panic!("{relative}: {e:#}"));
            assert!(demo.strokes.len() <= studio_curriculum::demo::MAX_STROKES);
            continue;
        }
        // These static teaching plates contain no draftable graphite marks.
        assert!(
            matches!(
                relative,
                "mug/art/opening.svg"
                    | "nature/project/art/dated-seed.svg"
                    | "mug/art/landmarks-study.svg"
                    | "mug/art/one-edge-study.svg"
            ),
            "{relative}: expected drawable graphite marks"
        );
    }
}

#[test]
fn the_mug_comparisons_pair_the_unmarked_photo_with_the_matching_vector_study() {
    let folder = repo().join("content/studio/mug/art");
    for (plate, diagram) in [
        ("landmarks-study.svg", "landmarks.svg"),
        ("one-edge-study.svg", "one-edge.svg"),
    ] {
        let source = std::fs::read_to_string(folder.join(plate)).unwrap();
        let doc = roxmltree::Document::parse(&source).unwrap();
        let images: Vec<_> = doc
            .descendants()
            .filter(|node| node.has_tag_name("image"))
            .map(|node| {
                node.attribute(("http://www.w3.org/1999/xlink", "href"))
                    .or_else(|| node.attribute("href"))
                    .expect("image source")
            })
            .collect();
        assert_eq!(images, ["study.png", diagram], "{plate}");
        for image in images {
            assert!(folder.join(image).is_file(), "{plate}: missing {image}");
        }
    }
}

/// Every `*.strokes.json` plan under `dir`, at any depth, in path order.
fn plans_under(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = entries.map(|e| e.unwrap().path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            plans_under(&p, out);
        } else if p.to_string_lossy().ends_with(".strokes.json") {
            out.push(p);
        }
    }
}

/// The worked examples and every demonstration a lesson ships with a plan beside it: each is
/// rebuilt from its plan and SVG, loads, and matches the committed file byte for byte, so a
/// plan edited without a rebuild, or a converter change that would alter a shipped
/// demonstration, fails here.
#[test]
fn every_committed_demonstration_is_rebuilt_from_its_plan_and_matches() {
    let mut plans = Vec::new();
    plans_under(
        &repo().join("tools/svg-strokes/worked-examples"),
        &mut plans,
    );
    let examples = plans.len();
    assert!(examples >= 3, "{plans:?}");
    plans_under(&repo().join("content"), &mut plans);
    for p in &plans {
        let plan: Plan = serde_json::from_str(&std::fs::read_to_string(p).unwrap())
            .unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        let dir = p.parent().unwrap();
        let art = Art::read(&dir.join(&plan.svg)).unwrap();
        let json = build(&plan, &art)
            .unwrap_or_else(|e| panic!("{}: {e:#}", p.display()))
            .demo
            .to_json();
        let demo =
            loader::check(json.as_bytes()).unwrap_or_else(|e| panic!("{}: {e:#}", p.display()));
        assert!((4..=8).contains(&demo.stills.len()));
        let committed = match &plan.out {
            Some(out) => dir.join(out),
            None => PathBuf::from(p.to_string_lossy().replace(".strokes.json", ".demo.json")),
        };
        assert_eq!(
            std::fs::read_to_string(&committed).unwrap_or_default(),
            json,
            "{} is stale: run svg-strokes build {}",
            committed.display(),
            p.display()
        );
    }
    println!(
        "rebuilt {} demonstrations from their plans ({examples} worked examples)",
        plans.len()
    );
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
    assert_eq!(demo.gaze, [(last.start_ms, Some((100., 100.)))]);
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

const CUP: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 100">
  <path id="cup" d="M 20 20 L 30 80 L 70 80 L 80 20" stroke="#333" fill="none"/>
  <path id="sheet" d="M 110 10 L 190 10 L 190 90 L 110 90 Z" stroke="#999" fill="none"/>
  <path id="mark" d="M 130 20 L 140 80" stroke="#333" fill="none"/>
  <path id="mark2" d="M 170 20 L 160 80" stroke="#333" fill="none"/>
</svg>"##;

#[test]
fn a_plan_puts_shapes_on_the_plate_from_the_start_and_looks_before_a_stroke() {
    let art = Art::parse(CUP).unwrap();
    let p = plan(
        r##"{ "svg": "", "title": "Look first", "speed": 100, "pause_ms": 400, "strokes": [
            { "shape": "#cup", "backdrop": true, "tone": 0.3 },
            { "shape": "#sheet", "backdrop": true, "tone": 0.12 },
            { "shape": "#mark", "pause_ms": 900, "look_before": [80, 20], "look": [130, 20],
              "caption": "Look at the cup's side, then draw it.", "still": "One." },
            { "shape": "#mark2", "look_before": [20, 20], "look": [170, 20],
              "highlight": { "points": [[20, 20], [30, 80]], "width": 8 }, "still": "Two." }
        ],
        "captions": [{ "at_ms": 0, "text": "Left, the cup; right, your page." }],
        "gaze": [{ "at_ms": 2500 }],
        "stills": [{ "at_ms": 0, "text": "Zero." }, { "at_ms": 2400, "text": "Three." }] }"##,
    );
    let demo = build(&p, &art).unwrap().demo;
    // The cup and the sheet are on the plate, not strokes; the sheet's closed outline is cut
    // where it turns back on itself, as a drawn line would be.
    assert_eq!(demo.strokes.len(), 2);
    assert!(demo.backdrop.len() >= 2);
    assert!(demo.backdrop.iter().all(|m| m.tone <= 0.3));
    // The first stroke starts after its own pause, with no backdrop time before it.
    let (s0, s1) = (&demo.strokes[0], &demo.strokes[1]);
    assert_eq!(s0.start_ms, 900);
    // The eye goes to the subject as each pause begins, then to the page as the stroke starts.
    let end0 = s0.start_ms + s0.duration_ms;
    assert_eq!(
        demo.gaze,
        [
            (0, Some((80., 20.))),
            (900, Some((130., 20.))),
            (end0, Some((20., 20.))),
            (s1.start_ms, Some((170., 20.))),
            (2500, None),
        ]
    );
    // The highlight lights from the pause before the second stroke until it ends.
    let light = &demo.highlights[0];
    assert_eq!(
        (light.from_ms, light.until_ms),
        (end0, s1.start_ms + s1.duration_ms)
    );
    assert_eq!(
        demo.captions,
        [(0, "Left, the cup; right, your page.".to_string())]
    );
    let json = demo.to_json();
    let loaded = loader::check(json.as_bytes()).unwrap_or_else(|e| panic!("{e:#}\n{json}"));
    assert_eq!(loaded.backdrop.len(), demo.backdrop.len());
    assert_eq!(loaded.gaze.last().unwrap().place(), None);
    assert_eq!(loaded.highlights.len(), 1);
    assert_eq!(loaded.captions.len(), 1);

    // A backdrop entry takes nothing that needs time.
    let err = build(
        &plan(
            r##"{ "svg": "", "title": "T", "speed": 100, "strokes": [
                { "shape": "#cup", "backdrop": true, "caption": "No." },
                { "shape": "#mark" } ] }"##,
        ),
        &art,
    )
    .err()
    .unwrap()
    .to_string();
    assert!(
        err.contains("a backdrop entry is on the plate from the start"),
        "{err}"
    );
    assert!(err.contains("`caption`"), "{err}");
}

#[test]
fn a_plan_without_the_new_fields_writes_no_new_keys() {
    let art = Art::parse(CUP).unwrap();
    let p = plan(
        r##"{ "svg": "", "title": "Plain", "speed": 100, "strokes": [{ "shape": "#mark" }] }"##,
    );
    let json = build(&p, &art).unwrap().demo.to_json();
    for key in ["backdrop", "highlights", "captions", "gaze"] {
        assert!(!json.contains(&format!("\"{key}\"")), "{key}: {json}");
    }
}
