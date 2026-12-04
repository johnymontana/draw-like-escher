//! Check a demonstration file with the studio's own curriculum loader: the file is declared in
//! a one-lesson format 2 pack in a temporary folder and the pack is loaded, so a file passes
//! here exactly when it would pass in a real lesson.
use anyhow::{Context, Result, anyhow};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};
use studio_curriculum::{Demonstration, Pack};

const PACK: &str = r#"{
  "format_version": 2,
  "topics": [{ "id": "check", "title": "Check" }],
  "skills": [{ "id": "check", "title": "Check" }],
  "lessons": ["lesson/lesson.json"]
}"#;

const LESSON: &str = r#"{
  "id": "check",
  "version": 1,
  "title": "Demonstration check",
  "topic": "check",
  "skills": ["check"],
  "prerequisites": [],
  "assets": [],
  "demos": [{
    "id": "demo",
    "path": "checked.demo.json",
    "creator": "svg-strokes",
    "source": "svg-strokes check",
    "rights": "CC0-1.0",
    "attribution": "svg-strokes",
    "description": "The demonstration being checked."
  }],
  "criteria": [{ "id": "check", "skill": "check", "prompt": "Does the demonstration load?" }],
  "steps": [{ "id": "watch", "kind": "example", "prompt": "Watch the demonstration.", "demo": "demo" }],
  "transfer": { "id": "again", "prompt": "Draw it again.", "criterion": "check" }
}"#;

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Load `json` as a demonstration through the curriculum loader. The error is the loader's
/// message, without the temporary pack's own context.
pub fn check(json: &[u8]) -> Result<Demonstration> {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "svg-strokes-check-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let scratch = Scratch(dir);
    let lesson = scratch.0.join("lesson");
    fs::create_dir_all(&lesson).context("making a temporary pack")?;
    fs::write(scratch.0.join("pack.json"), PACK)?;
    fs::write(lesson.join("lesson.json"), LESSON)?;
    fs::write(lesson.join("checked.demo.json"), json)?;
    match Pack::load(&scratch.0) {
        Ok(mut pack) => {
            let demo = pack.lessons.remove(0).demos.remove(0);
            Ok(demo.demonstration)
        }
        Err(err) => {
            // The innermost message names the failing entry after the file's path, which here
            // is the temporary copy (its folder may be shown canonicalized): drop the path.
            let cause = err.root_cause().to_string();
            let name = "checked.demo.json";
            Err(anyhow!(
                "{}",
                match cause.find(&format!("{name}: ")) {
                    Some(i) => cause[i + name.len() + 2..].to_string(),
                    None if cause.contains(name) => format!("the file: {cause}"),
                    None => cause,
                }
            ))
        }
    }
}

/// Check a demonstration file on disk.
pub fn check_file(file: &Path) -> Result<Demonstration> {
    let bytes = fs::read(file).with_context(|| format!("reading {}", file.display()))?;
    check(&bytes)
}
