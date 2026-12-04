//! Which installed lesson a saved drawing belongs to. A drawing keeps the lesson version it
//! was saved under, but that version does not choose the lesson: a new picture or reworded
//! step leaves the drawing with its lesson, and only a removed exercise or a changed check
//! detaches it. The rule is stated in content/schema/README.md under "Saved work".
use studio_curriculum::{Lesson, Pack};
use studio_library::Attempt;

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
