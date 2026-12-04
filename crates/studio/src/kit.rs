//! The drawing kit the course assumes, defined once.
//!
//! The project owner decided on 2026-12-03 to "assume a full spectrum kit of pencils and
//! supplies", replacing the promise that a pencil and ordinary paper are enough. This list is
//! the one place that kit is defined: the first lesson's opening step, the reading view and the
//! printed exercise card read it from here, and `qa/MATERIALS_KIT.md` is generated from it for
//! an educator's review. The list is proposed and awaits that review.
//!
//! The kit lives in the studio crate rather than the lesson pack because lesson format 1
//! refuses unknown fields and the pack contract is changing to format 2 in another issue.

/// One kind of supply, such as the pencils, with the items the course uses.
pub(crate) struct Group {
    /// Shown before the items, as in "Pencils: 2H, HB, 2B, 4B and 6B".
    pub name: &'static str,
    pub items: &'static [Item],
}

/// One item in the kit and the one-line reason the course needs it.
pub(crate) struct Item {
    /// Written in lower case, as it reads inside a sentence; grades keep their capitals.
    pub name: &'static str,
    pub reason: &'static str,
}

/// Every item the lessons ask for, in the order the learner meets the need.
pub(crate) const KIT: &[Group] = &[
    Group {
        name: "Pencils",
        items: &[
            Item {
                name: "2H",
                reason: "Light guide lines and measuring marks that erase without a trace.",
            },
            Item {
                name: "HB",
                reason: "Everyday line work, and the middle of a value scale.",
            },
            Item {
                name: "2B",
                reason: "Firm contours, hatching and middle-dark tones.",
            },
            Item {
                name: "4B",
                reason: "Dark tones, and broad bands drawn with the side of the lead.",
            },
            Item {
                name: "6B",
                reason: "The darkest step of a value scale and the deepest accents.",
            },
        ],
    },
    Group {
        name: "Erasing and blending",
        items: &[
            Item {
                name: "kneaded eraser",
                reason: "Lifts graphite to lighten a tone or pull out a highlight without rubbing the paper.",
            },
            Item {
                name: "plastic eraser",
                reason: "Removes a line completely and cleans up a crisp edge.",
            },
            Item {
                name: "blending stump",
                reason: "Smooths a patch of tone without the oil of a fingertip.",
            },
        ],
    },
    Group {
        name: "Sharpening",
        items: &[
            Item {
                name: "pencil sharpener",
                reason: "A quick, even point for line work.",
            },
            Item {
                name: "craft knife",
                reason: "Cuts the wood back to bare a long lead for side-of-lead marks. Cut away from your hand.",
            },
            Item {
                name: "sandpaper block",
                reason: "Shapes the bare lead into a fine point or a flat edge.",
            },
        ],
    },
    Group {
        name: "Paper",
        items: &[
            Item {
                name: "sketchbook of drawing paper",
                reason: "Its slight texture holds the dark layers that smooth copy paper cannot take.",
            },
            Item {
                name: "tracing paper",
                reason: "For turning and repeating a tile or a motif in the Escher lessons.",
            },
            Item {
                name: "scrap paper",
                reason: "Strips for measuring, masks for covering part of a drawing, and paper squares for tiles.",
            },
        ],
    },
    Group {
        name: "Measuring and cutting",
        items: &[
            Item {
                name: "ruler",
                reason: "Measures scale on maps and nature pages and draws straight frames.",
            },
            Item {
                name: "scissors",
                reason: "Cuts the notches in a tile template.",
            },
            Item {
                name: "masking tape",
                reason: "Holds a template or a sheet in place and lifts off without tearing.",
            },
        ],
    },
];

/// The heading every place uses for the kit.
pub(crate) const TITLE: &str = "Your drawing kit";

/// One sentence under the heading.
pub(crate) const INTRODUCTION: &str =
    "The lessons assume this kit. Steps that need a particular pencil name its grade.";

/// The pencil grades in the kit, from hardest to softest.
#[cfg(test)]
pub(crate) fn grades() -> impl Iterator<Item = &'static str> {
    KIT[0].items.iter().map(|item| item.name)
}

/// "a, b and c".
fn listed(names: impl Iterator<Item = &'static str>) -> String {
    let names: Vec<_> = names.collect();
    match names.split_last() {
        None => String::new(),
        Some((last, [])) => (*last).to_owned(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    }
}

/// `text` with its first letter in capitals.
fn capitalised(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

impl Group {
    /// The group's items in one phrase, such as "2H, HB, 2B, 4B and 6B".
    pub(crate) fn items_phrase(&self) -> String {
        listed(self.items.iter().map(|item| item.name))
    }
}

/// The kit as a section of the reading view, with the reason for every item.
pub(crate) fn reading_html() -> String {
    use crate::printing::escape_html as html;
    let mut out = format!(
        "<section aria-labelledby=\"drawing-kit\"><h2 id=\"drawing-kit\">{}</h2><p>{}</p>",
        html(TITLE),
        html(INTRODUCTION)
    );
    for group in KIT {
        out.push_str(&format!("<h3>{}</h3><ul>", html(group.name)));
        for item in group.items {
            out.push_str(&format!(
                "<li><strong>{}</strong>: {}</li>",
                html(&capitalised(item.name)),
                html(item.reason)
            ));
        }
        out.push_str("</ul>");
    }
    out.push_str("</section>");
    out
}

/// The kit as one short paragraph for the printed exercise card.
pub(crate) fn card_html() -> String {
    use crate::printing::escape_html as html;
    let groups: Vec<_> = KIT
        .iter()
        .map(|group| format!("{}: {}", group.name, group.items_phrase()))
        .collect();
    format!(
        "<p class=\"meta\"><b>{}</b> · {}.</p>",
        html(TITLE),
        html(&groups.join(" · "))
    )
}

/// The Markdown checked in as `qa/MATERIALS_KIT.md`, for the educator's review.
#[cfg(test)]
pub(crate) fn review_markdown() -> String {
    let mut out = String::from(
        "# The drawing kit

<!-- Generated from crates/studio/src/kit.rs. Regenerate with:
     UPDATE_MATERIALS_KIT=1 cargo test --locked --offline -p drawing-studio kit -->

On 2026-12-03 the project owner decided to \"assume a full spectrum kit of pencils and \
supplies\", replacing the promise that a pencil and ordinary paper are enough for the course. \
This is the one kit list. It is defined in `crates/studio/src/kit.rs`; the first lesson's \
opening step, the reading view and the printed exercise card read it from there, and a test \
fails when this page is stale or a lesson names a pencil grade the kit lacks.

**The project owner confirmed this kit on 2026-12-04. Educator review is pending.** \
Reviewers: strike or add items in `kit.rs` and regenerate this page. The marks, hatching, \
values, ellipses and edges lessons name the grade each drawing step expects, so a change to the grades needs a \
matching change there.

| Group | Item | Why the course needs it |
| --- | --- | --- |
",
    );
    for group in KIT {
        for item in group.items {
            out.push_str(&format!(
                "| {} | {} | {} |\n",
                group.name,
                capitalised(item.name),
                item.reason
            ));
        }
    }
    out.push_str(
        "
## Which steps name a grade

| Lesson | Step | Grade |
| --- | --- | --- |
",
    );
    for (lesson, step, grades) in graded_steps() {
        out.push_str(&format!("| {lesson} | {step} | {} |\n", grades.join(", ")));
    }
    out
}

/// Each step of the bundled pack's graded lessons with the grades its
/// prompt names, in pack order.
#[cfg(test)]
fn graded_steps() -> Vec<(String, String, Vec<&'static str>)> {
    let pack = tests::pack();
    let mut rows = Vec::new();
    for id in tests::GRADED_LESSONS {
        let lesson = pack.lesson(id).unwrap();
        let steps = lesson
            .steps
            .iter()
            .map(|s| (s.id.as_str(), s.prompt.as_str()))
            .chain([(lesson.transfer.id.as_str(), lesson.transfer.prompt.as_str())]);
        for (step, prompt) in steps {
            let named = tests::grades_in(prompt);
            if !named.is_empty() {
                rows.push((lesson.title.clone(), step.to_owned(), named));
            }
        }
    }
    rows
}

#[cfg(test)]
pub(crate) mod tests {
    use super::{KIT, grades, listed};
    use studio_curriculum::Pack;

    /// The lessons whose drawing steps must name the pencil they expect.
    pub(super) const GRADED_LESSONS: [&str; 6] = [
        "materials",
        "marks",
        "hatching",
        "values",
        "ellipses",
        "edges",
    ];

    /// The steps of those lessons that put graphite on paper, each of which names a grade.
    /// Steps that only compare examples, cover a drawing or set up a subject are left out.
    const DRAWING_STEPS: &[(&str, &[&str])] = &[
        (
            "materials",
            &[
                "prepare",
                "swatches",
                "tooth",
                "erase",
                "repair",
                "new-papers",
            ],
        ),
        (
            "marks",
            &[
                "sample",
                "lift",
                "repeat",
                "roll",
                "adjust",
                "inspect",
                "new-strip",
            ],
        ),
        (
            "hatching",
            &["set-up", "wrap", "cross", "reshape", "turn-a-tube"],
        ),
        (
            "values",
            &["scale", "three-planes", "join", "turn-the-fold"],
        ),
        (
            "ellipses",
            &[
                "first-try",
                "orbit",
                "twenty",
                "round-again",
                "axes-check",
                "jar-rim",
            ],
        ),
        (
            "edges",
            &["try-first", "feather", "soften", "trace", "white-cup"],
        ),
    ];

    pub(super) fn pack() -> Pack {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/studio");
        Pack::load(root).unwrap()
    }

    /// Pencil grades written in `text` as whole words, such as "HB" or "4B", in kit order,
    /// together with any grade-like word the kit does not have.
    pub(super) fn grades_in(text: &str) -> Vec<&'static str> {
        let words: Vec<&str> = text
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect();
        grades().filter(|g| words.contains(g)).collect()
    }

    /// Words that look like a pencil grade: an optional number followed by H, B or F.
    fn grade_like(text: &str) -> Vec<String> {
        text.split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|w| {
                let letters = w.trim_start_matches(|c: char| c.is_ascii_digit());
                matches!(letters, "H" | "B" | "HB" | "F") && (w.len() > 1 || letters == "HB")
            })
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn the_kit_is_complete_and_every_item_has_a_reason() {
        let grades: Vec<_> = grades().collect();
        assert_eq!(grades, ["2H", "HB", "2B", "4B", "6B"]);
        for group in KIT {
            assert!(!group.items.is_empty(), "{} is empty", group.name);
            for item in group.items {
                assert!(
                    item.reason.ends_with('.') && !item.reason.contains('\n'),
                    "{} needs a one-line reason",
                    item.name
                );
            }
        }
        assert_eq!(listed(["a"].into_iter()), "a");
        assert_eq!(listed(["a", "b", "c"].into_iter()), "a, b and c");
    }

    #[test]
    fn every_drawing_step_in_the_graded_lessons_names_a_grade() {
        let pack = pack();
        for (lesson_id, steps) in DRAWING_STEPS {
            let lesson = pack.lesson(lesson_id).unwrap();
            for step_id in *steps {
                let prompt = lesson
                    .steps
                    .iter()
                    .find(|s| s.id == *step_id)
                    .map(|s| &s.prompt)
                    .or((lesson.transfer.id == *step_id).then_some(&lesson.transfer.prompt))
                    .unwrap_or_else(|| panic!("{lesson_id} has no step {step_id}"));
                assert!(
                    !grades_in(prompt).is_empty(),
                    "{lesson_id} {step_id} names no pencil grade: {prompt}"
                );
            }
        }
    }

    #[test]
    fn no_lesson_names_a_grade_outside_the_kit_or_promises_one_pencil() {
        let pack = pack();
        let kit: Vec<_> = grades().collect();
        for lesson in &pack.lessons {
            let texts = lesson
                .steps
                .iter()
                .map(|s| s.prompt.as_str())
                .chain([lesson.transfer.prompt.as_str(), lesson.title.as_str()]);
            for text in texts {
                for word in grade_like(text) {
                    assert!(
                        kit.contains(&word.as_str()),
                        "{} names {word}, which the kit lacks",
                        lesson.id
                    );
                }
                let lower = text.to_lowercase();
                for promise in ["one hb", "ordinary paper", "copy paper", "only an hb"] {
                    assert!(
                        !lower.contains(promise),
                        "{} still says {promise:?}",
                        lesson.id
                    );
                }
            }
        }
    }

    #[test]
    fn reading_view_and_card_list_every_item() {
        let reading = super::reading_html();
        let card = super::card_html();
        for group in KIT {
            for item in group.items {
                let shown = super::capitalised(item.name);
                assert!(reading.contains(&shown), "reading view lacks {shown}");
                assert!(card.contains(item.name), "card lacks {}", item.name);
            }
        }
        assert!(reading.contains(super::TITLE) && card.contains(super::TITLE));
    }

    #[test]
    fn materials_kit_page_matches_the_checked_in_document() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../qa/MATERIALS_KIT.md");
        let page = super::review_markdown();
        if std::env::var_os("UPDATE_MATERIALS_KIT").is_some() {
            std::fs::write(path, &page).unwrap();
        }
        let checked_in = std::fs::read_to_string(path).unwrap_or_default();
        assert!(
            checked_in == page,
            "qa/MATERIALS_KIT.md is stale; regenerate it with UPDATE_MATERIALS_KIT=1 cargo test -p drawing-studio kit"
        );
    }
}
