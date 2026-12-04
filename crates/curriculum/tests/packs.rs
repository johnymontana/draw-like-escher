use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
};
use studio_curriculum::Pack;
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
