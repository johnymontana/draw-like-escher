use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
};
use studio_curriculum::{Demonstration, Pack};
use tempfile::TempDir;

fn fixtures(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../content/schema/fixtures")
        .join(name)
}

#[test]
fn loads_the_authored_rhythm_and_rejects_all_invalid_fixtures_at_their_source() {
    let pack = Pack::load(fixtures("valid")).unwrap();
    let lesson = pack.lesson("strip").unwrap();
    assert_eq!(lesson.steps[0].id, "look");
    assert_eq!(lesson.transfer.id, "overlap");
    assert!(lesson.criterion(&lesson.transfer.criterion).is_some());
    for (fixture, source, reason) in [
        ("broken-reference", "strip/lesson.json", "unknown"),
        ("missing-asset", "strip/lesson.json", "fold.png"),
        ("cycle", "letter/lesson.json", "prerequisite cycle"),
    ] {
        let error = format!("{:#}", Pack::load(fixtures(fixture)).unwrap_err());
        assert!(error.contains(source) && error.contains(reason), "{error}");
    }
}

fn draft() -> (TempDir, PathBuf, Value) {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("strip")).unwrap();
    fs::copy(fixtures("valid/pack.json"), dir.path().join("pack.json")).unwrap();
    let source = fs::read(fixtures("valid/strip/lesson.json")).unwrap();
    let path = dir.path().join("strip/lesson.json");
    let lesson = serde_json::from_slice(&source).unwrap();
    (dir, path, lesson)
}

fn write(path: &Path, value: &Value) {
    fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}

#[test]
fn checks_namespaces_content_and_references() {
    let (dir, path, base) = draft();
    for (pointer, value, expected) in [
        ("/version", json!(0), "version must be positive"),
        ("/steps/0/id", json!("overlap"), "duplicate"),
        ("/steps/0/kind", json!("quiz"), "unknown variant"),
        ("/criteria/0/skill", json!("tone"), "unknown reference"),
        ("/prerequisites", json!(["nowhere"]), "unknown prerequisite"),
        ("/criteria/0/id", json!("A_B"), "invalid ID"),
        ("/transfer/prompt", json!("  "), "transfer prompt is empty"),
    ] {
        let mut entry = base.clone();
        *entry.pointer_mut(pointer).unwrap() = value;
        write(&path, &entry);
        let msg = format!("{:#}", Pack::load(dir.path()).unwrap_err());
        assert!(
            msg.contains("strip/lesson.json") && msg.contains(expected),
            "{msg}"
        );
    }
    write(&path, &base);
    let idx = dir.path().join("pack.json");
    let mut index: Value = serde_json::from_slice(&fs::read(&idx).unwrap()).unwrap();
    index["lessons"] = json!(["strip/lesson.json", "strip/lesson.json"]);
    write(&idx, &index);
    assert!(format!("{:#}", Pack::load(dir.path()).unwrap_err()).contains("duplicate lesson ID"));
}

#[test]
fn changes_prompts_on_disk_and_resolves_only_local_media() {
    let (dir, path, mut lesson) = draft();
    fs::write(path.with_file_name("sketch.png"), b"local resource").unwrap();
    lesson["assets"] = json!([{"id":"sketch","path":"sketch.png","creator":"Studio","source":"Original","rights":"CC0-1.0","attribution":"Studio","description":"Two lines overlap."}]);
    lesson["steps"][0]["asset"] = json!("sketch");
    write(&path, &lesson);
    let loaded = Pack::load(dir.path()).unwrap();
    let asset = loaded.lessons[0].asset("sketch").unwrap();
    assert_eq!(fs::read(&asset.file).unwrap(), b"local resource");
    lesson["steps"][0]["prompt"] = json!("Hold the two strips farther apart.");
    write(&path, &lesson);
    let reload = Pack::load(dir.path()).unwrap();
    assert_eq!(
        reload.lessons[0].steps[0].prompt,
        "Hold the two strips farther apart."
    );
    for invalid in [
        "../pack.json",
        "/etc/passwd",
        "https://example.test/art.png",
        "folder\\file",
        "C:/media",
    ] {
        lesson["assets"][0]["path"] = json!(invalid);
        write(&path, &lesson);
        assert!(
            format!("{:#}", Pack::load(dir.path()).unwrap_err()).contains("local relative"),
            "{invalid}"
        );
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(
            dir.path().join("pack.json"),
            path.with_file_name("linked.json"),
        )
        .unwrap();
        lesson["assets"][0]["path"] = json!("linked.json");
        write(&path, &lesson);
        assert!(format!("{:#}", Pack::load(dir.path()).unwrap_err()).contains("inside"));
    }
}

/// Work saved under version 1 of the strip lesson: the "draw" step, judged by its only check.
fn kept(dir: &Path) -> bool {
    let pack = Pack::load(dir).unwrap();
    let strip = pack.lesson("strip").unwrap();
    strip.keeps_saved_work(
        "draw",
        "near-edge",
        "line-weight",
        "At arm’s length, can you pick out the nearer fold by line weight alone?",
    )
}

#[test]
fn saved_work_follows_a_lesson_across_picture_and_wording_versions_but_not_a_changed_check() {
    let (dir, path, base) = draft();
    write(&path, &base);
    assert_eq!(Pack::load(dir.path()).unwrap().lessons[0].version, 1);
    assert!(kept(dir.path()));
    let strip = Pack::load(dir.path()).unwrap();
    let strip = strip.lesson("strip").unwrap();
    assert_eq!(strip.stage_of("look"), Some(0));
    assert_eq!(strip.stage_of("overlap"), Some(strip.steps.len()));
    assert_eq!(strip.stage_of("gone"), None);

    // Version 2 adds a picture to the step and rewords it and the independent exercise.
    let mut pictured = base.clone();
    fs::write(path.with_file_name("sketch.png"), b"local resource").unwrap();
    pictured["version"] = json!(2);
    pictured["assets"] = json!([{"id":"sketch","path":"sketch.png","creator":"Studio","source":"Original","rights":"CC0-1.0","attribution":"Studio","description":"Two lines overlap."}]);
    pictured["steps"][1]["asset"] = json!("sketch");
    pictured["steps"][1]["prompt"] = json!("Draw the two strips again, nearer edge first.");
    pictured["transfer"]["prompt"] = json!("Overlap two envelopes and draw the overlap.");
    write(&path, &pictured);
    assert!(kept(dir.path()));

    // A step whose task changed gets a new exercise ID; a changed check is a new check.
    for (pointer, value) in [
        ("/steps/1/id", json!("draw-again")),
        (
            "/criteria/0/prompt",
            json!("Can you see which fold is nearer?"),
        ),
        ("/criteria/0/id", json!("nearer-fold")),
    ] {
        let mut changed = pictured.clone();
        changed["version"] = json!(3);
        *changed.pointer_mut(pointer).unwrap() = value.clone();
        if pointer == "/criteria/0/id" {
            changed["steps"][4]["criterion"] = value.clone();
            changed["transfer"]["criterion"] = value;
        }
        write(&path, &changed);
        assert!(!kept(dir.path()), "{pointer}");
    }
}

#[test]
fn saved_work_follows_a_lesson_from_format_1_into_format_2() {
    // The format 2 fixture is the strip lesson with a demonstration, headlines, suggested
    // minutes and a drill step added: same lesson, exercise and check identities.
    assert_eq!(Pack::load(fixtures("valid")).unwrap().format_version, 1);
    assert!(kept(&fixtures("valid")));
    let pack = Pack::load(fixtures("format-2")).unwrap();
    assert_eq!(pack.format_version, 2);
    assert!(kept(&fixtures("format-2")));
    let strip = pack.lesson("strip").unwrap();
    // The new drill step moved "draw" one place later; resume still finds it by ID.
    assert_eq!(strip.stage_of("draw"), Some(2));
    assert_eq!(strip.stage_of("overlap"), Some(strip.steps.len()));
}

#[test]
fn a_format_1_pack_loads_unchanged_and_a_format_2_pack_adds_demonstrations() {
    let pack = Pack::load(fixtures("valid")).unwrap();
    let strip = pack.lesson("strip").unwrap();
    assert!(strip.demos.is_empty());
    assert!(strip.steps.iter().all(|s| s.demo.is_none()
        && s.headline.is_none()
        && s.minutes.is_none()
        && s.repetitions.is_none()));

    let pack = Pack::load(fixtures("format-2")).unwrap();
    let strip = pack.lesson("strip").unwrap();
    let demo = strip.demo("near-edge").unwrap();
    assert!(demo.file.ends_with("strip/near-edge.demo.json"));
    let shown = &demo.demonstration;
    assert_eq!(shown.title, "One edge stands forward");
    assert_eq!(shown.strokes.len(), 6);
    assert_eq!(shown.stills.len(), 4);
    assert_eq!(shown.stills.last().unwrap().at_ms, shown.end_ms());
    assert_eq!(shown.strokes[5].lead, studio_curriculum::demo::Lead::Side);
    assert_eq!(shown.gaze.len(), 2);
    let look = &strip.steps[0];
    assert_eq!(look.demo.as_deref(), Some("near-edge"));
    assert_eq!(look.headline.as_deref(), Some("Find the nearer edge"));
    let drill = &strip.steps[1];
    assert_eq!(drill.kind, studio_curriculum::StepKind::Drill);
    assert_eq!((drill.repetitions, drill.minutes), (Some(30), Some(2.)));
    assert_eq!(strip.steps[3].minutes, Some(0.5));
}

fn draft_format_2() -> (TempDir, PathBuf, Value, PathBuf, Value) {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("strip")).unwrap();
    for file in [
        "pack.json",
        "strip/lesson.json",
        "strip/near-edge.demo.json",
    ] {
        fs::copy(fixtures("format-2").join(file), dir.path().join(file)).unwrap();
    }
    let lesson = dir.path().join("strip/lesson.json");
    let demo = dir.path().join("strip/near-edge.demo.json");
    let lesson_value = serde_json::from_slice(&fs::read(&lesson).unwrap()).unwrap();
    let demo_value = serde_json::from_slice(&fs::read(&demo).unwrap()).unwrap();
    (dir, lesson, lesson_value, demo, demo_value)
}

/// Set the value at `pointer`, adding the last key if it is absent; `null` removes it.
fn set_at(value: &mut Value, pointer: &str, new: Value) {
    let (parent, key) = pointer.rsplit_once('/').unwrap();
    let parent = value.pointer_mut(parent).unwrap();
    match (parent, new) {
        (Value::Object(map), Value::Null) => {
            map.remove(key);
        }
        (Value::Array(items), new) => items[key.parse::<usize>().unwrap()] = new,
        (parent, new) => parent[key] = new,
    }
}

fn load_error(dir: &Path) -> String {
    format!("{:#}", Pack::load(dir).unwrap_err())
}

#[test]
fn format_2_lessons_check_demo_references_drills_and_unknown_fields() {
    let (dir, path, base, _, _) = draft_format_2();
    for (pointer, value, expected) in [
        (
            "/steps/0/demo",
            json!("taper"),
            "step 'look' demo: unknown reference 'taper'",
        ),
        (
            "/steps/1/repetitions",
            Value::Null,
            "is a drill and needs a repetitions target",
        ),
        (
            "/steps/2/repetitions",
            json!(10),
            "has repetitions but is not a drill",
        ),
        (
            "/steps/1/repetitions",
            json!(0),
            "repetitions 0 must be from 1 to 500",
        ),
        ("/steps/3/minutes", json!(0), "minutes 0 must be above 0"),
        (
            "/steps/0/headline",
            json!("  "),
            "headline must be one line",
        ),
        ("/steps/0/seconds", json!(30), "unknown field `seconds`"),
        ("/demos/0/licence", json!("CC0"), "unknown field `licence`"),
        (
            "/assets",
            json!([{"id":"detail","path":"near-edge.demo.json","creator":"A","source":"S","rights":"R","description":"D","attribution":"B","master_study":{"title":"Copy","prompt":" "}}]),
            "needs a master-study title and copying prompt",
        ),
        (
            "/demos/0/rights",
            json!(""),
            "demo 'near-edge': rights is empty",
        ),
        ("/demos/0/path", json!("../pack.json"), "local relative"),
    ] {
        let mut lesson = base.clone();
        set_at(&mut lesson, pointer, value);
        write(&path, &lesson);
        let msg = load_error(dir.path());
        assert!(
            msg.contains("strip/lesson.json") && msg.contains(expected),
            "{pointer}: {msg}"
        );
    }
}

#[test]
fn a_missing_or_malformed_demonstration_file_is_refused_with_its_name_and_reason() {
    let (dir, path, lesson, demo_path, base) = draft_format_2();
    // Missing file.
    let mut missing = lesson.clone();
    missing["demos"][0]["path"] = json!("gone.demo.json");
    write(&path, &missing);
    let msg = load_error(dir.path());
    assert!(
        msg.contains("demo 'near-edge'") && msg.contains("gone.demo.json"),
        "{msg}"
    );
    write(&path, &lesson);

    // Not JSON at all.
    fs::write(&demo_path, b"strokes: none").unwrap();
    let msg = load_error(dir.path());
    assert!(
        msg.contains("near-edge.demo.json") && msg.contains("expected"),
        "{msg}"
    );

    let many = |n: usize| {
        let stroke = base["strokes"][0].clone();
        let mut strokes = Vec::new();
        for i in 0..n {
            let mut s = stroke.clone();
            s["start_ms"] = json!(i * 10);
            s["duration_ms"] = json!(10);
            strokes.push(s);
        }
        Value::Array(strokes)
    };
    for (pointer, value, expected) in [
        (
            "/strokes/0/points/3/2",
            json!(1.4),
            "strokes[0].points[3]: pressure 1.4 is outside 0 to 1",
        ),
        ("/strokes/0/points/3", json!([10, 20]), "invalid length 2"),
        (
            "/strokes/0/points/3/0",
            json!(900),
            "is outside the 300 by 200 plate",
        ),
        (
            "/strokes/0/points",
            json!([[1, 1, 0.5]]),
            "strokes[0]: has 1 points; a stroke has 2 to 256",
        ),
        (
            "/strokes/0/tone",
            json!(0),
            "strokes[0]: tone 0 must be above 0",
        ),
        (
            "/strokes/0/width",
            json!([2, 1]),
            "strokes[0]: width [2, 1]",
        ),
        ("/strokes/0/colour", json!("red"), "unknown field `colour`"),
        (
            "/strokes/2/start_ms",
            json!(100),
            "list strokes in the order they are drawn",
        ),
        (
            "/strokes/0/duration_ms",
            json!(0),
            "duration_ms must be above 0",
        ),
        ("/kind", json!("video"), "unknown variant `video`"),
        (
            "/stills",
            json!([{"at_ms": 0, "text": "Only one."}]),
            "declares 1 stills; a demonstration declares 4 to 8 stills",
        ),
        (
            "/stills/1/at_ms",
            json!(0),
            "stills[1]: at_ms 0 must come after the previous still",
        ),
        (
            "/stills/3/at_ms",
            json!(99999),
            "is after the last stroke ends",
        ),
        ("/stills/2/text", json!(" "), "stills[2]: text is empty"),
        ("/gaze/1/y", json!(-4), "gaze[1]"),
        (
            "/strokes",
            many(301),
            "301 strokes is over the budget of 300 strokes per demonstration",
        ),
    ] {
        let mut demo = base.clone();
        set_at(&mut demo, pointer, value);
        write(&demo_path, &demo);
        let msg = load_error(dir.path());
        assert!(
            msg.contains("strip/lesson.json")
                && msg.contains("demo 'near-edge'")
                && msg.contains("near-edge.demo.json")
                && msg.contains(expected),
            "{pointer}: {msg}"
        );
    }
    // Exactly the budget loads.
    let mut demo = base.clone();
    demo["strokes"] = many(300);
    demo["stills"] = json!([
        {"at_ms": 0, "text": "One."}, {"at_ms": 10, "text": "Two."},
        {"at_ms": 20, "text": "Three."}, {"at_ms": 3000, "text": "Four."}
    ]);
    demo["gaze"] = json!([]);
    write(&demo_path, &demo);
    let pack = Pack::load(dir.path()).unwrap();
    assert_eq!(pack.lessons[0].demos[0].demonstration.strokes.len(), 300);
}

#[test]
fn a_backdrop_highlights_and_a_gaze_off_the_plate_load_and_are_checked() {
    let (dir, _, _, demo_path, base) = draft_format_2();
    let mark =
        |x: f32| json!({ "tone": 0.2, "width": [0.3, 1], "points": [[x, 20, 1], [x, 180, 1]] });
    let mut demo = base.clone();
    demo["backdrop"] = json!([mark(10.), mark(290.)]);
    demo["highlights"] = json!([
        { "from_ms": 0, "until_ms": 600, "width": 24, "points": [[150, 40], [150, 160]] }
    ]);
    demo["gaze"] = json!([{ "at_ms": 0, "x": 150, "y": 40 }, { "at_ms": 200 }]);
    demo["captions"] = json!([{ "at_ms": 0, "text": "Look at the subject first." }]);
    write(&demo_path, &demo);
    let pack = Pack::load(dir.path()).unwrap();
    let shown = &pack.lessons[0].demos[0].demonstration;
    // The backdrop is not counted as strokes.
    assert_eq!((shown.strokes.len(), shown.backdrop.len()), (6, 2));
    assert_eq!(shown.backdrop[1].points[0], [290., 20., 1.]);
    assert_eq!(shown.highlights[0].points.len(), 2);
    assert_eq!(shown.gaze[0].place(), Some((150., 40.)));
    assert_eq!(shown.gaze[1].place(), None);
    assert_eq!(shown.captions[0].text, "Look at the subject first.");

    let end = shown.end_ms();
    let many_marks = |n: usize| Value::Array((0..n).map(|_| mark(100.)).collect());
    for (pointer, value, expected) in [
        (
            "/backdrop/0/tone",
            json!(0),
            "backdrop[0]: tone 0 must be above 0",
        ),
        (
            "/backdrop/1/points/1/1",
            json!(999),
            "backdrop[1].points[1]: (290, 999) is outside the 300 by 200 plate",
        ),
        ("/backdrop/0/start_ms", json!(0), "unknown field `start_ms`"),
        (
            "/backdrop",
            many_marks(295),
            "6 strokes and 295 backdrop marks are over the budget of 300 marks",
        ),
        (
            "/highlights/0/until_ms",
            json!(end + 1),
            "highlights[0]: from_ms 0 to until_ms",
        ),
        (
            "/highlights/0/points",
            json!([[150, 40]]),
            "highlights[0]: has 1 points; a highlight has 2 to 64",
        ),
        ("/highlights/0/width", json!(0), "highlights[0]: width 0"),
        (
            "/highlights/0/colour",
            json!("red"),
            "unknown field `colour`",
        ),
        (
            "/gaze/1/x",
            json!(10),
            "gaze[1]: give both x and y, or neither",
        ),
        // Malformed files found by hand-fuzzing in review: each is refused with its entry.
        (
            "/backdrop/0/width",
            json!([2, 1]),
            "backdrop[0]: width [2, 1] must run",
        ),
        (
            "/highlights/0/from_ms",
            json!(601),
            "highlights[0]: from_ms 601 to until_ms 600 must run forward",
        ),
        (
            "/highlights",
            Value::Array(
                (0..33)
                    .map(|_| json!({ "from_ms": 0, "until_ms": 1, "width": 1, "points": [[1, 1], [2, 2]] }))
                    .collect(),
            ),
            "33 highlights; a demonstration has at most 32",
        ),
        (
            "/captions",
            json!([{ "at_ms": 10, "text": "a" }, { "at_ms": 10, "text": "b" }]),
            "captions[1]: at_ms 10 must come after the previous caption",
        ),
        ("/captions/0/text", json!(" "), "captions[0]: text is empty"),
        ("/captions/0/at_ms", json!(end + 1), "captions[0]: at_ms"),
    ] {
        let mut broken = demo.clone();
        set_at(&mut broken, pointer, value);
        write(&demo_path, &broken);
        let msg = load_error(dir.path());
        assert!(
            msg.contains("near-edge.demo.json") && msg.contains(expected),
            "{pointer}: {msg}"
        );
    }
}

#[test]
fn a_step_opens_its_demonstration_at_a_chosen_still() {
    let (dir, path, base, _, _) = draft_format_2();
    let mut lesson = base.clone();
    lesson["steps"][0]["demo_still"] = json!(3);
    write(&path, &lesson);
    let pack = Pack::load(dir.path()).unwrap();
    assert_eq!(pack.lessons[0].steps[0].demo_still, Some(3));
    assert_eq!(pack.lessons[0].steps[1].demo_still, None);
    for (pointer, value, expected) in [
        (
            "/steps/0/demo_still",
            json!(5),
            "step 'look' demo_still 5 must be from 1 to 4, the stills of demo 'near-edge'",
        ),
        (
            "/steps/0/demo_still",
            json!(0),
            "demo_still 0 must be from 1 to 4",
        ),
        (
            "/steps/1/demo_still",
            json!(1),
            "demo_still needs a demo on the same step",
        ),
    ] {
        let mut broken = base.clone();
        set_at(&mut broken, pointer, value);
        write(&path, &broken);
        let msg = load_error(dir.path());
        assert!(msg.contains(expected), "{pointer}: {msg}");
    }
}

#[test]
fn independent_packet_checks_reference_distinct_local_criteria() {
    let (dir, path, mut lesson, _, _) = draft_format_2();
    let primary = lesson["transfer"]["criterion"].clone();
    for (checks, error) in [
        (json!([primary]), "duplicate ID"),
        (json!(["absent"]), "unknown reference"),
    ] {
        lesson["transfer"]["supporting_criteria"] = checks;
        write(&path, &lesson);
        assert!(load_error(dir.path()).contains(error));
    }
}

#[test]
fn tools_check_a_demonstration_without_a_pack_and_get_the_loaders_messages() {
    let file = fixtures("format-2").join("strip/near-edge.demo.json");
    let loaded = Demonstration::load(&file).unwrap();
    let bytes = fs::read(&file).unwrap();
    let parsed = Demonstration::from_json(&bytes).unwrap();
    assert_eq!(parsed.strokes.len(), loaded.strokes.len());
    assert_eq!(parsed.end_ms(), loaded.end_ms());

    let mut broken: Value = serde_json::from_slice(&bytes).unwrap();
    broken["stills"] = json!([{ "at_ms": 0, "text": "Only one." }]);
    let raw = serde_json::to_vec(&broken).unwrap();
    let msg = format!("{:#}", Demonstration::from_json(&raw).unwrap_err());
    assert!(
        msg.starts_with("declares 1 stills; a demonstration declares 4 to 8 stills"),
        "{msg}"
    );
    // On disk the message names the file first, as in a pack.
    let dir = tempfile::tempdir().unwrap();
    let copy = dir.path().join("broken.demo.json");
    fs::write(&copy, &raw).unwrap();
    let msg = format!("{:#}", Demonstration::load(&copy).unwrap_err());
    assert!(msg.contains("broken.demo.json: declares 1 stills"), "{msg}");
    let msg = format!(
        "{:#}",
        Demonstration::load(&dir.path().join("gone.demo.json")).unwrap_err()
    );
    assert!(msg.contains("gone.demo.json"), "{msg}");
}

#[test]
fn a_format_1_pack_refuses_what_format_2_added() {
    let (dir, path, base) = draft();
    for (pointer, value, expected) in [
        ("/demos", json!([]), "field `demos` needs format_version 2"),
        (
            "/steps/0/headline",
            json!("Look"),
            "steps[0]: field `headline` needs format_version 2",
        ),
        (
            "/assets",
            json!([{"master_study":{}}]),
            "assets[0]: field `master_study` needs format_version 2",
        ),
        (
            "/assets",
            json!([{"glossary":[]}]),
            "assets[0]: field `glossary` needs format_version 2",
        ),
        (
            "/steps/1/minutes",
            json!(3),
            "steps[1]: field `minutes` needs format_version 2",
        ),
        (
            "/steps/1/demo",
            json!("x"),
            "steps[1]: field `demo` needs format_version 2",
        ),
        (
            "/steps/1/demo_still",
            json!(2),
            "steps[1]: field `demo_still` needs format_version 2",
        ),
        (
            "/steps/1/repetitions",
            json!(3),
            "steps[1]: field `repetitions` needs format_version 2",
        ),
        (
            "/steps/1/kind",
            json!("drill"),
            "steps[1]: step kind `drill` needs format_version 2",
        ),
    ] {
        let mut lesson = base.clone();
        set_at(&mut lesson, pointer, value);
        write(&path, &lesson);
        let msg = load_error(dir.path());
        assert!(
            msg.contains("strip/lesson.json") && msg.contains(expected),
            "{msg}"
        );
    }
    write(&path, &base);
    let idx = dir.path().join("pack.json");
    let mut index: Value = serde_json::from_slice(&fs::read(&idx).unwrap()).unwrap();
    index["format_version"] = json!(3);
    write(&idx, &index);
    let msg = load_error(dir.path());
    assert!(msg.contains("unsupported format_version 3"), "{msg}");
}

#[test]
fn the_bundled_catalogue_lists_every_lesson_once_under_its_topic_foundations_first() {
    let pack =
        Pack::load(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/studio")).unwrap();
    let groups = pack.by_topic();
    let titles: Vec<_> = groups
        .iter()
        .map(|g| g.topic.unwrap().title.as_str())
        .collect();
    assert_eq!(
        titles,
        [
            "Foundations",
            "Escher",
            "Maps",
            "Nature",
            "Sketching screens",
            "Atlas"
        ]
    );
    let first: Vec<_> = groups[0].lessons[..5]
        .iter()
        .map(|&i| pack.lessons[i].id.as_str())
        .collect();
    assert_eq!(
        first,
        [
            "mug",
            "line-weight-warmup",
            "materials",
            "hold-and-move",
            "marks"
        ]
    );
    let mut order = pack.catalogue_order();
    assert_eq!(order.len(), pack.lessons.len());
    order.sort();
    order.dedup();
    assert_eq!(order.len(), pack.lessons.len(), "a lesson is listed twice");
    for group in &groups {
        assert!(!group.lessons.is_empty());
        for &i in &group.lessons {
            assert_eq!(
                pack.lessons[i].topic.as_deref(),
                Some(group.topic.unwrap().id.as_str())
            );
        }
    }
}

#[test]
fn a_format_1_pack_is_one_untitled_group() {
    let pack = Pack::load(fixtures("valid")).unwrap();
    assert!(pack.topics.is_empty());
    let groups = pack.by_topic();
    assert_eq!(groups.len(), 1);
    assert!(groups[0].topic.is_none());
    assert_eq!(groups[0].lessons, [0]);
}

#[test]
fn format_2_topics_are_required_declared_and_used() {
    let (dir, path, lesson, _, _) = draft_format_2();
    let idx = dir.path().join("pack.json");
    let index: Value = serde_json::from_slice(&fs::read(&idx).unwrap()).unwrap();
    for (pointer, value, source, expected) in [
        (
            "/topic",
            Value::Null,
            "strip/lesson.json",
            "lesson 'strip' has no topic; name one of the pack's topics: foundations",
        ),
        (
            "/topic",
            json!("maps"),
            "strip/lesson.json",
            "lesson 'strip' topic 'maps' is not one of the pack's topics: foundations",
        ),
    ] {
        let mut changed = lesson.clone();
        set_at(&mut changed, pointer, value);
        write(&path, &changed);
        let msg = load_error(dir.path());
        assert!(msg.contains(source) && msg.contains(expected), "{msg}");
    }
    write(&path, &lesson);
    for (pointer, value, expected) in [
        ("/topics", Value::Null, "format 2 needs `topics`"),
        ("/topics", json!([]), "topics must contain an entry"),
        (
            "/topics/0/title",
            json!(" "),
            "topic 'foundations' has an empty title",
        ),
        (
            "/topics/0/id",
            json!("Foundations"),
            "topics: invalid ID 'Foundations'",
        ),
        (
            "/topics",
            json!([{"id": "foundations", "title": "Foundations"}, {"id": "maps", "title": "Maps"}]),
            "topic 'maps' has no lessons",
        ),
        (
            "/topics",
            json!([{"id": "foundations", "title": "Foundations"}, {"id": "foundations", "title": "Again"}]),
            "topics: duplicate ID 'foundations'",
        ),
        ("/topics/0/order", json!(1), "unknown field `order`"),
    ] {
        let mut changed = index.clone();
        set_at(&mut changed, pointer, value);
        write(&idx, &changed);
        let msg = load_error(dir.path());
        assert!(
            msg.contains("pack.json") && msg.contains(expected),
            "{pointer}: {msg}"
        );
    }
}

#[test]
fn a_format_1_pack_refuses_topics() {
    let (dir, path, base) = draft();
    let mut lesson = base.clone();
    lesson["topic"] = json!("foundations");
    write(&path, &lesson);
    let msg = load_error(dir.path());
    assert!(
        msg.contains("strip/lesson.json") && msg.contains("field `topic` needs format_version 2"),
        "{msg}"
    );
    write(&path, &base);
    let idx = dir.path().join("pack.json");
    let mut index: Value = serde_json::from_slice(&fs::read(&idx).unwrap()).unwrap();
    index["topics"] = json!([{"id": "foundations", "title": "Foundations"}]);
    write(&idx, &index);
    let msg = load_error(dir.path());
    assert!(
        msg.contains("pack.json") && msg.contains("field `topics` needs format_version 2"),
        "{msg}"
    );
}

#[test]
fn hand_sequences_validate_both_hand_paths_and_every_caption() {
    let (dir, _, _, demo, _) = draft_format_2();
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../content/studio/line-weight/hand-studies/lift");
    for file in fs::read_dir(&shipped).unwrap().map(Result::unwrap) {
        if file.path().extension().is_some_and(|e| e == "jpg") {
            fs::copy(file.path(), demo.with_file_name(file.file_name())).unwrap();
        }
    }
    let input: Value =
        serde_json::from_slice(&fs::read(shipped.join("sequence.json")).unwrap()).unwrap();
    write(&demo, &input);
    let pack = Pack::load(dir.path()).unwrap();
    assert_eq!(pack.lessons[0].demos[0].demonstration.still_count(), 6);
    for (field, value, reason) in [
        (
            "/photographs/2/left",
            json!("../elsewhere.jpg"),
            "local relative",
        ),
        ("/photographs/2/right", json!("absent.jpg"), "open"),
        ("/photographs/2/text", json!("  "), "text is empty"),
        ("/strokes", json!([]), "unknown field"),
        ("/photographs", json!([]), "6 to 12"),
    ] {
        let mut changed = input.clone();
        set_at(&mut changed, field, value);
        write(&demo, &changed);
        let error = load_error(dir.path());
        assert!(error.contains(reason), "{field}: {error}");
    }
}

#[test]
fn tonal_studies_resolve_local_images_and_interpolate_their_timeline() {
    use studio_curriculum::demo::Demonstration;
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../content/studio/foundations/values/demos/squint/squint.demo.json");
    let demo = Demonstration::load(&path).unwrap();
    assert_eq!(demo.end_ms(), 12_100);
    let tone = demo.dissolve.unwrap();
    assert!(tone.sharp_file.is_file() && tone.grouped_file.is_file());
    for (time, mix) in [
        (0., 0.),
        (3700., 0.5),
        (7000., 1.),
        (9000., 0.5),
        (12100., 0.),
    ] {
        assert_eq!(tone.mix_at(time), mix);
    }
    let original: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    for (field, value) in [
        ("/dissolve/sharp", json!("../outside.jpg")),
        ("/dissolve/keyframes/0/at_ms", json!(1)),
        ("/dissolve/keyframes/1/at_ms", json!(0)),
        ("/dissolve/keyframes/2/mix", json!(1.5)),
    ] {
        let mut invalid = original.clone();
        *invalid.pointer_mut(field).unwrap() = value;
        assert!(
            Demonstration::from_json(&serde_json::to_vec(&invalid).unwrap()).is_err(),
            "{field}"
        );
    }
}

#[test]
fn the_illustrated_glossary_matches_whole_terms_and_prefers_the_longer_phrase() {
    let pack =
        Pack::load(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/studio")).unwrap();
    assert!(pack.glossary().len() >= 25);
    assert!(
        pack.glossary()
            .all(|(term, asset)| !term.observation.is_empty()
                && asset.file.is_file()
                && !asset.description.is_empty())
    );
    let text = "É — CORE SHADOW, cross-hatching, reflected light and tapered. Revalued.";
    let matches: Vec<_> = pack
        .terms_in(text)
        .into_iter()
        .map(|(range, i)| (&text[range], &pack.glossary().nth(i).unwrap().0.term))
        .collect();
    assert_eq!(
        matches
            .iter()
            .map(|(word, term)| (*word, term.as_str()))
            .collect::<Vec<_>>(),
        vec![
            ("CORE SHADOW", "Core shadow"),
            ("cross-hatching", "Cross-hatching"),
            ("reflected light", "Reflected light"),
            ("tapered", "Taper")
        ]
    );
}

#[test]
fn invalid_glossary_text_and_ambiguous_aliases_are_rejected_by_the_pack_loader() {
    let (dir, path, mut lesson, _, _) = draft_format_2();
    let fixture = json!({"id":"detail", "path":"near-edge.demo.json","creator":"A","source":"Museum","rights":"CC0","description":"A dark swatch","attribution":"B"});
    for (entry, expected) in [
        (
            json!({"term":"Tooth","definition":" ","observation":"Find the high spots."}),
            "needs a definition and an observation",
        ),
        (
            json!({"term":"Taper","aliases":["taper"],"definition":"A narrowing line.","observation":"Follow its tip."}),
            "ambiguous glossary term or alias",
        ),
        (
            json!({"term":"Tooth","aliases":["  "],"definition":"Texture.","observation":"Find the high spots."}),
            "empty or untrimmed glossary name",
        ),
    ] {
        let mut art = fixture.clone();
        art["glossary"] = json!([entry]);
        lesson["assets"] = json!([art]);
        write(&path, &lesson);
        assert!(load_error(dir.path()).contains(expected));
    }
}

#[test]
fn a_question_opens_only_one_matching_authored_check() {
    let pack =
        Pack::load(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/studio")).unwrap();
    let index = pack.question_hint("My CUP looks flat!").unwrap();
    let (lesson, step, guide) = pack.troubleshooting().nth(index).unwrap();
    assert_eq!(pack.lessons[lesson].id, "values");
    assert_eq!(pack.lessons[lesson].steps[step].id, "three-planes");
    assert_eq!(guide.drill, "Group three values");
    for (phrase, expected_lesson, expected_step) in [
        ("tile does not fit", "escher-tile", "repair"),
        ("vague observation", "nature-observe", "rewrite"),
        ("wrong fork", "maps-landmarks", "swap"),
        ("buttons compete", "ui-hierarchy", "change"),
    ] {
        let (lesson, step, _) = pack
            .troubleshooting()
            .nth(pack.question_hint(phrase).unwrap())
            .unwrap();
        assert_eq!(
            (
                &*pack.lessons[lesson].id,
                &*pack.lessons[lesson].steps[step].id
            ),
            (expected_lesson, expected_step)
        );
    }
    for unrelated in [
        "wrong fork and buttons compete",
        "",
        "What is the tire pressure?",
        "cup looks flattened",
        "shiny graphite and crooked ellipse",
    ] {
        assert!(pack.question_hint(unrelated).is_none(), "{unrelated}");
    }
}
