//! The capstone is a single upright four-panel accordion read from left to right.
use crate::printing::{PrintStudy, escape_html, image_data, open_export};
use anyhow::{Context, Result, ensure};
use gpui::{App, Window};

pub(crate) const ROLES: [(&str, &str); 4] = [
    ("The walk", "Mark the start, one choice and the stop."),
    (
        "Living detail",
        "Draw a feature someone could recognize at the stop.",
    ),
    (
        "Repeating edge",
        "Carry a feature of the detail into the shared tile edge.",
    ),
    (
        "Find the page",
        "Draw how a reader retrieves the field observation.",
    ),
];

pub fn open(studies: Vec<PrintStudy>, window: &mut Window, cx: &mut App) {
    open_export(
        "Export foldable field guide",
        "field-guide.html",
        move || render(&studies),
        window,
        cx,
    )
}

/// Keep type legible on a fixed-width pocket panel. Overflow is printed verbatim in the keyed notes.
fn preview(text: &str, limit: usize) -> (String, bool) {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= limit {
        return (flat, false);
    }
    (
        format!(
            "{}…",
            flat.chars()
                .take(limit.saturating_sub(1))
                .collect::<String>()
                .trim_end()
        ),
        true,
    )
}

fn render(studies: &[PrintStudy]) -> Result<String> {
    ensure!(
        studies.len() <= ROLES.len(),
        "This field guide holds four drawings. Choose up to four panels in Portfolio and export the guide again."
    );
    let mut body = String::from(
        "<header><h1>An atlas of one square block</h1></header><main><div class='strip'>",
    );
    let mut notes = String::new();
    for (index, (role, prompt)) in ROLES.iter().enumerate() {
        let number = index + 1;
        body.push_str("<article class='panel'>");
        if let Some(study) = studies.get(index) {
            body.push_str(&format!("<div class='meta'>Guide page {number}</div>"));
            let a = &study.attempt;
            if let Some(image) = &study.image {
                let uri = image_data(image)
                    .with_context(|| format!("Prepare the drawing on panel {number}"))?;
                body.push_str(&format!(
                    "<img class='drawing' src='{uri}' alt='{}'>",
                    escape_html(&study.title)
                ));
            } else {
                ensure!(
                    a.media.is_none(),
                    "The stored image for panel {number} is unavailable. Restore the drawing or choose a paper study."
                );
                body.push_str("<div class='space'>Draw here or attach the notebook study.</div>");
            }
            // The drawing's title names it with its page and date, as in the sketchbook. A
            // caption the learner wrote leads; an older automatic caption never prints.
            let (lead, title) = match &study.caption {
                Some(caption) => (caption.as_str(), study.title.as_str()),
                None => (study.title.as_str(), ""),
            };
            let (lead, continued) = preview(lead, 70);
            let (title, more_title) = preview(title, 70);
            let tail = if continued || more_title {
                " <span class='meta'>[notes]</span>"
            } else {
                ""
            };
            body.push_str(&format!(
                "<p class='caption'>{}{tail}</p>",
                escape_html(&lead)
            ));
            if title.is_empty() {
                body.push_str("<p>Caption __________________</p>");
            } else {
                body.push_str(&format!("<p class='page-ref'>{}</p>", escape_html(&title)));
            }
            if continued || more_title {
                notes.push_str(&format!("<section><h2>Panel {number} · {role}</h2>"));
                if let Some(caption) = &study.caption {
                    notes.push_str(&format!("<p>{}</p>", escape_html(caption)));
                }
                notes.push_str(&format!("<p>{}</p></section>", escape_html(&study.title)));
            }
        } else {
            body.push_str(&format!("<div class='meta'>Field atlas &nbsp; {number} / 4</div><h2>{role}</h2><div class='space'>{prompt}</div><p>Caption __________________</p><p class='page-ref'>Notebook page __________________</p>"));
        }
        if index == 0 {
            body.push_str("<p class='edition-line'>Place _________________<br>Edition / date ____________</p>");
        }
        body.push_str("</article>");
    }
    body.push_str("</div><div class='folds' aria-label='Fold directions'><span>Cut outer border</span><span>↑ Mountain</span><span>↑ Valley</span><span>↑ Mountain</span></div>");
    body.push_str("<section class='assembly'><h2>Fold the guide</h2><p>Print this sheet one-sided in landscape at 100%. Cut out the strip along its solid outer border. Hold the drawings and writing upright. Crease the first dashed line so panel 2 folds behind panel 1. Reverse the middle crease, then fold the last crease in the first direction. Panel 1 is the front. Unfold to read 1 through 4.</p><p>Give the guide to a reader. Name a destination. Ask them to trace a route there, identify one recognizable detail, show where it appears again and find its original record. Mark the first turn and the guide page reached. Record any pause, or label your own run a solo rehearsal. Revise a confusing mark and retry, or keep a clear route and try another detail.</p></section></main>");
    if !notes.is_empty() {
        body.push_str(&format!(
            "<aside class='notes'><h1>Field atlas · caption notes</h1>{notes}</aside>"
        ));
    }
    let style = crate::theme::atlas_sheet();
    Ok(format!(
        "<!doctype html><html lang='en'><head><meta charset='utf-8'><title>An atlas of one square block</title><style>{style}</style></head><body>{body}</body></html>"
    ))
}

#[cfg(test)]
mod tests {
    use super::{PrintStudy, ROLES, preview, render};
    use studio_library::{Attempt, Judgment, JudgmentSource, Outcome, PracticeMode, Uuid};

    fn paper_study(caption: &str) -> PrintStudy {
        PrintStudy {
            image: None,
            title: "Walking map, 1st attempt · Sketchbook, page 10 · 3 December 2026".into(),
            caption: Some(caption.into()),
            attempt: Attempt {
                practice_only: None,
                id: Uuid::new_v4(),
                captured_at_ms: 0,
                lesson_id: "maps-project".into(),
                version: 1,
                exercise_id: "transfer".into(),
                criterion_id: "reader-route".into(),
                criterion_prompt: "Can a reader follow the route?".into(),
                skill_id: "landmark-selection".into(),
                mode: PracticeMode::Independent,
                caption: caption.into(),
                paper_page: Some("Sketchbook, page 10".into()),
                project_id: Some("maps-project".into()),
                media: None,
                judgment: Judgment {
                    source: JudgmentSource::ReaderTest,
                    outcome: Outcome::Unreviewed,
                    observation: String::new(),
                },
            },
        }
    }
    #[test]
    fn four_slots_keep_source_order_and_allow_any_to_be_paper_only() {
        let blank = render(&[]).unwrap();
        assert_eq!(blank.matches("<article class='panel'>").count(), 4);
        assert_eq!(blank.matches("<div class='space'>").count(), 4);
        let mut last = 0;
        for (role, _) in ROLES {
            let position = blank.find(&format!("<h2>{role}</h2>")).unwrap();
            assert!(position > last);
            last = position;
        }
        let studies = vec![paper_study("Bench & arch"), paper_study("Two leaf notches")];
        let edition = render(&studies).unwrap();
        assert!(
            edition.find("Bench &amp; arch").unwrap() < edition.find("Two leaf notches").unwrap()
        );
        assert!(edition.contains(
            "<p class='page-ref'>Walking map, 1st attempt · Sketchbook, page 10 · 3 December 2026</p>"
        ));
        let first_panel = edition.split("</article>").next().unwrap();
        assert!(first_panel.contains("Bench &amp; arch"));
        assert!(first_panel.contains("Guide page 1") && edition.contains("Guide page 2"));
        assert!(!first_panel.contains("1 / 4") && !first_panel.contains("<h2>The walk</h2>"));
        assert!(!edition.contains("Notebook ·"));
        assert_eq!(studies[0].attempt.caption, "Bench & arch");
        assert!(render(&vec![studies[0].clone(); 5]).is_err());
    }
    #[test]
    fn standard_edition_keeps_photo_and_paper_captions_with_their_observations() {
        let mut paper = paper_study("Trail <fork>");
        paper.attempt.judgment.observation = "A faint path".into();
        let mut photo = paper_study("Seed & stem");
        photo.image = Some(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../content/studio/mug/art/study.png"),
        );
        photo.attempt.judgment.observation = "Two leaf tips".into();
        let mut automatic = paper_study("Automatic lesson title");
        automatic.caption = None;
        let html = crate::printing::edition_document(&[paper, photo, automatic]).unwrap();
        let panels: Vec<_> = html.split("<td width=\"50%\">").skip(1).collect();
        assert_eq!(panels.len(), 3);
        assert!(panels[0].contains("A faint path") && panels[0].contains("page 10"));
        assert!(panels[1].contains("Two leaf tips") && panels[1].contains("data:image/png"));
        assert_eq!(html.matches("Trail &lt;fork&gt;").count(), 1);
        assert_eq!(html.matches("Seed &amp; stem").count(), 1);
        assert!(!panels[2].contains("Automatic lesson title"));
    }

    #[test]
    fn long_captions_and_notebook_references_survive_in_keyed_print_notes() {
        let words =
            "The tufts beside the bench were dense enough to hide the path to the arch. ".repeat(5);
        let mut study = paper_study(&words);
        study.title = "Walking map, 1st attempt · Field book 2, archive sleeve 14, appendix to the original long walk, page 56. · 3 December 2026".into();
        let html = render(&[study]).unwrap();
        assert!(html.contains("<h2>Panel 1 · The walk</h2>") && html.contains(&words));
        assert!(html.contains("[notes]") && html.contains("original long walk, page 56."));
        assert_eq!(preview("é日日è", 3), ("é日…".into(), true));
    }
    /// A drawing whose caption was automatic, or empty, prints its title with page and date,
    /// leaves the caption to be written by hand, and never shows the stored caption
    /// (I-craft-wording).
    #[test]
    fn an_automatic_caption_prints_the_drawing_title_instead() {
        let mut study = paper_study("Walking map · transfer");
        study.caption = None;
        let html = render(&[study]).unwrap();
        assert!(html.contains(
            "<p class='caption'>Walking map, 1st attempt · Sketchbook, page 10 · 3 December 2026</p><p>Caption __________________</p>"
        ));
        assert!(!html.contains("Walking map · transfer") && !html.contains("Notebook ·"));
    }
}
