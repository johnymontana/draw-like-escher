//! A complete lesson the learner can take to the drawing table.
#[cfg(test)]
use crate::player::lesson_step;
use crate::player::{lesson_step_for, stage_name};
use crate::printing::{escape_html as html, image_data, open_export, styled_document};
use anyhow::Result;
use gpui::{App, Window};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::Arc;
use studio_curriculum::{Lesson, Pack};

pub(crate) fn open(pack: Arc<Pack>, index: usize, window: &mut Window, cx: &mut App) {
    let name = format!(
        "{} - lesson packet.html",
        crate::printing::file_title(&pack.lessons[index].title)
    );
    let left_hand = crate::handedness::left(cx);
    open_export(
        "Print lesson packet",
        &name,
        move || render(&pack.lessons[index], left_hand),
        window,
        cx,
    );
}

fn render(lesson: &Lesson, left_hand: bool) -> Result<String> {
    let title = html(&lesson.title);
    let mut body = format!(
        "<header><p class=\"folio\">Drawing Studio · Lesson packet</p><h1>{title}</h1><p>Work through the numbered steps in your sketchbook. Set the examples aside for the independent drawing on the last sheet.</p></header>"
    );
    let mut shown = HashMap::new();
    for (index, step) in lesson.steps.iter().enumerate() {
        let n = index + 1;
        let words = lesson_step_for(lesson, index, left_hand);
        let details = words
            .line_parts()
            .map(|word| format!(" · {}", html(word)))
            .collect::<String>();
        write!(
            body,
            "<section class=\"step\" id=\"step-{n}\"><div class=\"step-instruction\"><p class=\"folio\">Step {n} of {} · {}{details}</p><h2>{}</h2>",
            lesson.steps.len(),
            html(stage_name(&step.kind)),
            html(words.headline)
        )?;
        if !words.body.is_empty() {
            write!(body, "<p>{}</p>", html(words.body))?;
        }
        if let Some(check) = step
            .criterion
            .as_deref()
            .and_then(|id| lesson.criterion(id))
        {
            write!(
                body,
                "<p><strong>Check your drawing</strong> {}</p>",
                html(&check.prompt)
            )?;
        }
        if let Some(reference) = step.asset.as_deref().and_then(|id| lesson.asset(id)) {
            write!(
                body,
                "<figure class=\"plate\">{}<figcaption>{}<small>{}</small></figcaption></figure>",
                crate::handedness::orient_html(
                    format!(
                        "<img src=\"{}\" alt=\"{}\">",
                        image_data(&reference.file)?,
                        html(reference.description_for(left_hand))
                    ),
                    reference.reflects(left_hand)
                ),
                html(reference.description_for(left_hand)),
                html(&reference.attribution)
            )?;
        }
        // Keep the prompt and its reference on one sheet. A long storyboard can flow on.
        body.push_str("</div>");
        if let Some(demo) = step.demo.as_deref().and_then(|id| lesson.demo(id)) {
            let first = *shown.entry(demo.id.as_str()).or_insert(n);
            if let Some(still) = step.demo_still {
                write!(
                    body,
                    "<p>For this step, look at still {still} of the storyboard under step {first}.</p>"
                )?;
            } else if first < n {
                write!(
                    body,
                    "<p>Use the storyboard under <a href=\"#step-{first}\">step {first}</a>.</p>"
                )?;
            }
            if first == n {
                body.push_str(&crate::demo_player::lesson_transcript(
                    lesson, demo, 3, left_hand,
                ));
                write!(body, "<small>{}</small>", html(&demo.attribution))?;
            }
        }
        body.push_str("</section>");
    }
    body.push_str("<section class=\"independent\"><p class=\"folio\">Independent drawing</p>");
    write!(body, "<h2>{}</h2>", html(&lesson.title))?;
    body.push_str(&crate::player::step_html(&lesson_step_for(
        lesson,
        lesson.steps.len(),
        left_hand,
    )));
    body.push_str("<h2>Check your drawing</h2><ul>");
    let primary = lesson.criterion(&lesson.transfer.criterion).unwrap();
    write!(body, "<li>{}</li>", html(&primary.prompt))?;
    // Keep the other skills in a multi-part project. Guided alternatives for the
    // same skill refer to the example and belong on the preceding sheets.
    for criterion in lesson
        .criteria
        .iter()
        .filter(|c| match &lesson.transfer.supporting_criteria {
            Some(ids) => ids.contains(&c.id),
            None => c.skill != primary.skill,
        })
    {
        write!(body, "<li>{}</li>", html(&criterion.prompt))?;
    }
    body.push_str("</ul><p>Page and date ___________________________</p><p>Which mark would you change on your next attempt?</p></section>");
    Ok(styled_document(
        &format!("{} · Lesson packet", lesson.title),
        crate::theme::packet_sheet(),
        &body,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_contains_each_step_and_a_single_captioned_storyboard_per_demo() {
        let pack =
            Pack::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../../content/studio")).unwrap();
        for id in ["mug", "marks", "line-weight-warmup"] {
            let lesson = pack.lesson(id).unwrap();
            let packet = render(lesson, false).unwrap();
            for (index, step) in lesson.steps.iter().enumerate() {
                let start = format!(
                    "<section class=\"step\" id=\"step-{}\"><div class=\"step-instruction\">",
                    index + 1
                );
                let (_, section) = packet.split_once(&start).unwrap();
                let (instruction, _) = section.split_once("</div>").unwrap();
                assert!(instruction.contains(&html(lesson_step(lesson, index).headline)));
                assert_eq!(
                    instruction.contains("<figure class=\"plate\""),
                    step.asset.is_some()
                );
                assert!(!instruction.contains("<section class=\"demonstration\""));
            }
            let demos: std::collections::HashSet<_> = lesson
                .steps
                .iter()
                .filter_map(|s| s.demo.as_deref())
                .collect();
            assert_eq!(
                packet.matches("<section class=\"demonstration\"").count(),
                demos.len()
            );
            for id in demos {
                for still in &lesson.demo(id).unwrap().demonstration.stills {
                    assert!(packet.contains(&html(&still.text)));
                }
            }
            assert!(packet.contains(&html(lesson_step(lesson, lesson.steps.len()).headline)));
            for criterion in &lesson.criteria {
                assert!(packet.contains(&html(&criterion.prompt)));
            }
            assert!(!packet.contains("file://"));
        }
    }

    #[test]
    fn independent_sheets_use_the_new_subject_and_keep_earlier_checks() {
        let pack =
            Pack::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../../content/studio")).unwrap();
        for (id, guided_id, transfer_id, subject) in [
            ("compose", "first-look", "single-value-trial", "one patch"),
            ("ellipses", "round-ends", "observed-opening", "outer rim"),
            (
                "texture",
                "surface-cues",
                "fresh-surface-cues",
                "each surface",
            ),
            ("escher-pivot", "check-pivot", "half-turn", "half-turn"),
            ("ui-flow", "check-flow", "missing-sketch", "map sketch"),
            (
                "ui-alternatives",
                "check-alternatives",
                "refill-choice",
                "refill",
            ),
            ("ui-project", "check-project", "landmark-repair", "landmark"),
            (
                "maps-project",
                "route-test",
                "new-destination",
                "new destination",
            ),
        ] {
            let lesson = pack.lesson(id).unwrap();
            let old = lesson.criterion(guided_id).unwrap();
            let new = lesson.criterion(transfer_id).unwrap();
            assert_eq!(lesson.transfer.criterion, new.id);
            assert!(new.prompt.contains(subject));
            assert_eq!(old.skill, new.skill);
            assert!(lesson.keeps_saved_work(
                &lesson.transfer.id,
                guided_id,
                &old.skill,
                &old.prompt
            ));
            let packet = render(lesson, false).unwrap();
            let (guided, independent) = packet
                .split_once("<section class=\"independent\">")
                .unwrap();
            assert!(guided.contains(&html(&old.prompt)));
            assert!(independent.contains(&html(&new.prompt)));
            assert!(!independent.contains(&html(&old.prompt)));
            if id == "ui-alternatives" {
                assert!(!independent.contains(&html(
                    &lesson.criterion("read-negative-space").unwrap().prompt
                )));
            }
            if id == "maps-project" {
                assert!(
                    independent
                        .contains(&html(&lesson.criterion("slope-evidence").unwrap().prompt))
                );
            }
        }
    }
}
