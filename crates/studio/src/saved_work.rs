//! Which installed lesson a saved drawing belongs to. A drawing keeps the lesson version it
//! was saved under, but that version does not choose the lesson: a new picture or reworded
//! step leaves the drawing with its lesson, and only a removed exercise or a changed check
//! detaches it. The rule is stated in content/schema/README.md under "Saved work".
use std::collections::BTreeSet;
use studio_curriculum::{Lesson, Pack};
use studio_library::{Attempt, suggestions::NotEvidence};

pub(crate) fn rehearsal(format: u32, kind: &studio_curriculum::StepKind) -> bool {
    format == 2
        && matches!(
            kind,
            studio_curriculum::StepKind::Drill | studio_curriculum::StepKind::Example
        )
}

// Format 2 drills and examples in the published studio before captures carried
// their own classification. This inventory follows first-parent main from 7bcef09
// through dd3c112. Historical format 1 examples with the same slugs remain eligible.
// Retain these version/step pairs when a lesson is removed or republished.
#[derive(serde::Deserialize)]
struct LegacyRehearsal {
    lesson: String,
    versions: Vec<u32>,
    exercises: Vec<String>,
}

static LEGACY_REHEARSALS: std::sync::LazyLock<Vec<LegacyRehearsal>> =
    std::sync::LazyLock::new(|| {
        serde_json::from_str(include_str!(
            "../../../content/schema/legacy-rehearsals.json"
        ))
        .expect("the bundled historical exercise inventory is valid")
    });

/// Unmarked drawings can be identified from the historical studio or their installed
/// definition. The exercise version is used here only to recover its original kind.
pub(crate) fn practice_only(pack: &Pack) -> Vec<NotEvidence> {
    let mut keys = BTreeSet::new();
    for record in LEGACY_REHEARSALS.iter() {
        for &version in &record.versions {
            keys.extend(
                record
                    .exercises
                    .iter()
                    .map(|exercise| (record.lesson.as_str(), version, exercise.as_str())),
            );
        }
    }
    for lesson in &pack.lessons {
        for step in &lesson.steps {
            if rehearsal(pack.format_version, &step.kind) {
                keys.insert((lesson.id.as_str(), lesson.version, step.id.as_str()));
            }
        }
    }
    keys.into_iter()
        .map(|(lesson, version, exercise)| NotEvidence {
            lesson: lesson.to_owned(),
            version: Some(version),
            exercise: exercise.to_owned(),
        })
        .collect()
}

/// The position in `pack` of the lesson that still holds `a`'s exercise and check.
pub(crate) fn lesson_index(pack: &Pack, a: &Attempt) -> Option<usize> {
    pack.lessons.iter().position(|lesson| {
        lesson.id == a.lesson_id
            && lesson.keeps_saved_work(
                &a.exercise_id,
                &a.criterion_id,
                &a.skill_id,
                &a.criterion_prompt,
            )
    })
}

/// The installed lesson that still holds `a`'s exercise and check.
pub(crate) fn lesson_of<'a>(pack: &'a Pack, a: &Attempt) -> Option<&'a Lesson> {
    lesson_index(pack, a).map(|index| &pack.lessons[index])
}

/// Whether two drawings are of the same lesson as it stands: saved under one version, or
/// both still held by the installed lesson.
pub(crate) fn same_lesson(pack: &Pack, a: &Attempt, b: &Attempt) -> bool {
    a.lesson_id == b.lesson_id
        && (a.version == b.version || lesson_of(pack, a).is_some() && lesson_of(pack, b).is_some())
}

/// Whether two drawings were judged by the same check: the same lesson, criterion ID, skill
/// and prompt, whatever versions they were saved under. The learner library links a kept
/// review to a later drawing by the same identity.
pub(crate) fn same_check(a: &Attempt, b: &Attempt) -> bool {
    a.lesson_id == b.lesson_id
        && a.criterion_id == b.criterion_id
        && a.skill_id == b.skill_id
        && a.criterion_prompt == b.criterion_prompt
}

#[cfg(test)]
mod tests {
    use super::{lesson_index, lesson_of, same_check, same_lesson};
    use studio_curriculum::Pack;
    use studio_library::{Attempt, Judgment, JudgmentSource, Outcome, PracticeMode, Uuid};

    fn pack() -> Pack {
        Pack::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../../content/studio")).unwrap()
    }

    /// A drawing of the mug lesson's deliberate-error step, saved under `version`.
    fn mug(pack: &Pack, version: u32) -> Attempt {
        let lesson = pack.lesson("mug").unwrap();
        let step = lesson.steps.iter().find(|s| s.criterion.is_some()).unwrap();
        let check = lesson
            .criterion(step.criterion.as_deref().unwrap())
            .unwrap();
        Attempt {
            practice_only: None,
            id: Uuid::new_v4(),
            captured_at_ms: 1,
            lesson_id: "mug".into(),
            version,
            exercise_id: step.id.clone(),
            criterion_id: check.id.clone(),
            criterion_prompt: check.prompt.clone(),
            skill_id: check.skill.clone(),
            mode: PracticeMode::Guided,
            caption: String::new(),
            paper_page: None,
            project_id: None,
            media: None,
            judgment: Judgment {
                source: JudgmentSource::SelfReview,
                outcome: Outcome::Unreviewed,
                observation: String::new(),
            },
        }
    }

    #[test]
    fn a_drawing_saved_before_the_lesson_gained_pictures_stays_with_the_lesson() {
        let pack = pack();
        let current = pack.lesson("mug").unwrap().version;
        assert!(current > 1, "the mug lesson gained pictures in version 2");
        let earlier = mug(&pack, 1);
        let later = mug(&pack, current);
        assert_eq!(lesson_of(&pack, &earlier).unwrap().id, "mug");
        assert_eq!(lesson_index(&pack, &earlier), lesson_index(&pack, &later));
        assert!(same_lesson(&pack, &earlier, &later));
        assert!(same_check(&earlier, &later));
    }

    #[test]
    fn a_changed_check_or_a_removed_exercise_detaches_a_drawing() {
        let pack = pack();
        let later = mug(&pack, 2);
        let mut reworded = mug(&pack, 1);
        reworded.criterion_prompt = "Is the oval round?".into();
        assert!(lesson_of(&pack, &reworded).is_none());
        assert!(!same_check(&reworded, &later));
        assert!(!same_lesson(&pack, &reworded, &later));
        let mut removed = mug(&pack, 1);
        removed.exercise_id = "an-exercise-no-longer-taught".into();
        assert!(lesson_of(&pack, &removed).is_none());
        assert!(!same_lesson(&pack, &removed, &later));
        // Two drawings saved under one version still pair, as before.
        let mut also_removed = removed.clone();
        also_removed.id = Uuid::new_v4();
        assert!(same_lesson(&pack, &removed, &also_removed));
        let mut other = mug(&pack, 1);
        other.lesson_id = "marks".into();
        assert!(!same_lesson(&pack, &other, &later));
    }

    #[test]
    fn the_shared_edge_study_keeps_its_two_skills_through_the_format_two_conversion() {
        let pack = pack();
        let mut drawing = mug(&pack, 2);
        drawing.lesson_id = "escher-edge".into();
        drawing.exercise_id = "rectangle".into();
        drawing.criterion_id = "check-edge".into();
        drawing.skill_id = "figure-ground".into();
        // The published version 2 wording, before the format 2 lesson conversion.
        drawing.criterion_prompt = "Cover both eye marks. Can a reader point to a distinct profile on either side using only the shared boundary?".into();
        let lesson = lesson_of(&pack, &drawing).unwrap();
        assert!(lesson.version > drawing.version);
        assert_eq!(
            lesson
                .criteria
                .iter()
                .map(|c| c.skill.as_str())
                .collect::<Vec<_>>(),
            ["figure-ground", "negative-space"]
        );
        drawing.criterion_prompt.push_str(" A different check.");
        assert!(lesson_of(&pack, &drawing).is_none());
    }

    /// Saved drawings resolve through this module. Comparing versions elsewhere would
    /// silently detach exercises when a lesson gains a photograph.
    #[test]
    fn studio_views_never_compare_versions_to_resolve_drawings() {
        let source_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        for entry in std::fs::read_dir(&source_dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("rs")
                || path.ends_with("saved_work.rs")
            {
                continue;
            }
            let file = std::fs::read_to_string(&path).unwrap();
            let implementation = file.split("#[cfg(test)]").next().unwrap();
            let compact: String = implementation
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect();
            for comparison in [
                ".version==",
                ".version!=",
                "==draft.attempt.version",
                "!=draft.attempt.version",
            ] {
                assert!(
                    !compact.contains(comparison),
                    "{} compares saved versions; use saved_work::lesson_of",
                    path.display()
                );
            }
        }
    }

    /// The marks lesson gained demonstrations in version 4 (I-demo-marks). Drawings saved at
    /// any of its version 3 exercises, judged by its version 3 check, still belong to it.
    #[test]
    fn drawings_saved_before_the_marks_demonstrations_stay_with_the_lesson() {
        let pack = pack();
        let marks = pack.lesson("marks").unwrap();
        assert!(marks.version >= 4 && !marks.demos.is_empty());
        let v3_exercises = [
            "sample",
            "lift",
            "repeat",
            "compare",
            "adjust",
            "inspect",
            "new-strip",
        ];
        for exercise in v3_exercises {
            let mut drawing = mug(&pack, 3);
            drawing.lesson_id = "marks".into();
            drawing.exercise_id = exercise.into();
            drawing.criterion_id = "match-strip".into();
            drawing.skill_id = "mark-control".into();
            drawing.criterion_prompt = "Hold the target beside your copy. Is the band equally wide at the middle? When you squint, do the two tones merge?".into();
            assert_eq!(
                lesson_of(&pack, &drawing).map(|l| l.id.as_str()),
                Some("marks"),
                "{exercise}"
            );
            assert!(marks.stage_of(exercise).is_some(), "{exercise}");
        }
    }
}
