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
            "<section class=\"step\" id=\"step-{n}\"><p class=\"folio\">Step {n} of {} · {}{details}</p><h2>{}</h2>",
            lesson.steps.len(),
            html(stage_name(&step.kind)),
            html(words.headline)
        )?;
        if !words.body.is_empty() {
            write!(body, "<p>{}</p>", html(words.body))?;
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
    for criterion in &lesson.criteria {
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
            for (index, _) in lesson.steps.iter().enumerate() {
                assert!(packet.contains(&html(lesson_step(lesson, index).headline)));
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
}
