//! `qa/STEP_ART_INVENTORY.md` lists every step of the bundled pack as illustrated, a
//! deliberate exception or pending. Lesson format 1 has no field for the reason a step has no
//! picture, so the reasons live in that file and this test keeps it true to the lessons.
use std::{collections::HashMap, fs, path::Path};
use studio_curriculum::Pack;

#[test]
fn the_step_art_inventory_lists_every_step_truthfully() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let pack = Pack::load(manifest.join("../../content/studio")).unwrap();
    let inventory = fs::read_to_string(manifest.join("../../qa/STEP_ART_INVENTORY.md")).unwrap();

    // Rows read "| # | `step` | kind | status | picture or reason |" under "## `lesson` · Title".
    let mut rows: HashMap<(String, String), (String, String)> = HashMap::new();
    let mut lesson = None;
    for line in inventory.lines() {
        if let Some(heading) = line.strip_prefix("## `") {
            lesson = heading.split('`').next().map(str::to_owned);
            continue;
        }
        let cells: Vec<_> = line.split('|').map(str::trim).collect();
        let Some(step) = cells
            .get(2)
            .and_then(|c| c.strip_prefix('`'))
            .and_then(|c| c.strip_suffix('`'))
        else {
            continue;
        };
        let lesson = lesson
            .clone()
            .expect("a step row before any lesson heading");
        let (status, note) = (cells[4].to_owned(), cells[5].to_owned());
        let key = (lesson, step.to_owned());
        assert!(
            rows.insert(key.clone(), (status, note)).is_none(),
            "{key:?} is listed twice in qa/STEP_ART_INVENTORY.md"
        );
    }

    for lesson in &pack.lessons {
        for step in &lesson.steps {
            let key = (lesson.id.clone(), step.id.clone());
            let (status, note) = rows.remove(&key).unwrap_or_else(|| {
                panic!("{key:?} is missing from qa/STEP_ART_INVENTORY.md: list it as illustrated, exception or pending")
            });
            match (status.as_str(), &step.asset) {
                ("illustrated", Some(asset)) => assert!(
                    note.starts_with(&format!("`{asset}`")),
                    "{key:?} shows `{asset}` but the inventory names another picture: {note}"
                ),
                ("illustrated", None) => {
                    panic!("{key:?} is listed as illustrated but the step has no picture")
                }
                ("exception", Some(asset)) => panic!(
                    "{key:?} now shows `{asset}`: change its row in qa/STEP_ART_INVENTORY.md to illustrated"
                ),
                ("exception" | "pending", _) => assert!(
                    note.len() > 20,
                    "{key:?} needs a reason in qa/STEP_ART_INVENTORY.md"
                ),
                (other, _) => panic!("{key:?} has an unknown status {other:?}"),
            }
        }
    }
    assert!(
        rows.is_empty(),
        "qa/STEP_ART_INVENTORY.md lists steps the pack does not have: {:?}",
        rows.keys().collect::<Vec<_>>()
    );
}
