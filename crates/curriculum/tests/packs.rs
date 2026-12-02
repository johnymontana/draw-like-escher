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
