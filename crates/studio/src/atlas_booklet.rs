//! The capstone is a single upright four-panel accordion read from left to right.
use crate::printing::{PrintStudy, escape_html, image_data, open_export};
use anyhow::{Context, Result, ensure};
use gpui::App;

const ROLES: [(&str, &str); 4] = [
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
        "Draw how a reader retrieves the observation on panel 2.",
    ),
];

pub fn open(studies: Vec<PrintStudy>, cx: &mut App) {
    open_export(
        "Export foldable field guide",
        "field-guide.html",
        move || render(&studies),
        cx,
    )
}

const STYLE: &str = r#"
@page{size:landscape;margin:10mm}
*{box-sizing:border-box}body{margin:0 auto;max-width:280mm;color:#202820;background:white;font:10pt/1.27 Arial,sans-serif}
h1,h2,p{margin:0 0 2mm}h1,h2{font-family:Georgia,serif;font-weight:normal}h1{font-size:19pt}h2{font-size:13pt}
header,.assembly,.notes{padding:3mm 0}.strip{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));border:.45mm solid #262c27;width:100%;height:105mm;break-inside:avoid}
.panel{min-width:0;padding:3.5mm 3mm;display:flex;flex-direction:column;gap:1.5mm;overflow-wrap:anywhere}
.panel+.panel{border-left:.35mm dashed #555d55}.panel:nth-child(3){border-left-style:dotted}
.meta{font-size:8.5pt}.panel h2{margin:0}.drawing{display:block;height:48mm;width:100%;object-fit:contain}
.space{height:48mm;flex-shrink:0;border:1px dashed #7b807b;padding:2mm;color:#3e443e;font-size:8.5pt}
.caption{font:11pt/1.18 Georgia,serif;margin:0}.page-ref{font-size:8.5pt;margin:0}.edition-line{margin:auto 0 0;font-size:8pt}
.assembly{max-width:250mm}.notes{break-before:page;page-break-before:always;overflow-wrap:anywhere}.notes p{white-space:pre-wrap}.folds{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));font-size:8pt}
.folds span{padding-left:1mm}.notes section{margin:5mm 0}@media screen{body{padding:6mm}.strip{min-height:105mm;height:auto}.assembly{margin-top:4mm}}
"#;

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
        "This field guide has four panels. In Portfolio, keep up to four drawings in route, observation, tile and retrieval order, then export again."
    );
    let mut body = String::from(
        "<header><h1>An atlas of one square block</h1></header><main><div class='strip'>",
    );
    let mut notes = String::new();
    for (index, (role, prompt)) in ROLES.iter().enumerate() {
        let number = index + 1;
        body.push_str(&format!("<article class='panel'><div class='meta'>Field atlas &nbsp; {number} / 4</div><h2>{role}</h2>"));
        if let Some(study) = studies.get(index) {
            let a = &study.attempt;
            if let Some(image) = &study.image {
                let uri = image_data(image)
                    .with_context(|| format!("Prepare the drawing on panel {number}"))?;
                body.push_str(&format!(
                    "<img class='drawing' src='{uri}' alt='{}'>",
                    escape_html(&a.caption)
                ));
            } else {
                ensure!(
                    a.media.is_none(),
                    "The stored image for panel {number} is unavailable. Restore the drawing or choose a paper study."
                );
                body.push_str("<div class='space'>Draw here or attach the notebook study.</div>");
            }
            let (caption, continued) = preview(&a.caption, 70);
            let (page, more_page) = preview(a.paper_page.as_deref().unwrap_or(""), 34);
            let tail = if continued || more_page {
                " <span class='meta'>[notes]</span>"
            } else {
                ""
            };
            if !caption.is_empty() {
                body.push_str(&format!(
                    "<p class='caption'>{}{tail}</p>",
                    escape_html(&caption)
                ));
            } else {
                body.push_str("<p>Caption __________________</p>");
            }
            if !page.is_empty() {
                body.push_str(&format!(
                    "<p class='page-ref'>Notebook · {}{}</p>",
                    escape_html(&page),
                    if more_page && caption.is_empty() {
                        tail
                    } else {
                        ""
                    }
                ));
            }
            if continued || more_page {
                notes.push_str(&format!(
                    "<section><h2>Panel {number} · {role}</h2><p>{}</p>",
                    escape_html(&a.caption)
                ));
                if let Some(page) = &a.paper_page {
                    notes.push_str(&format!("<p>Notebook · {}</p>", escape_html(page)));
                }
                notes.push_str("</section>");
            }
        } else {
            body.push_str(&format!("<div class='space'>{prompt}</div><p>Caption __________________</p><p class='page-ref'>Notebook __________________</p>"));
        }
        if index == 0 {
            body.push_str("<p class='edition-line'>Place _________________<br>Edition / date ____________</p>");
        }
        body.push_str("</article>");
    }
    body.push_str("</div><div class='folds' aria-label='Fold directions'><span>Cut outer border</span><span>↑ Mountain</span><span>↑ Valley</span><span>↑ Mountain</span></div>");
    body.push_str("<section class='assembly'><h2>Fold the guide</h2><p>Print this sheet one-sided in landscape at 100%. Cut out the strip along its solid outer border. Hold the four titles upright. Crease the first dashed line so panel 2 folds behind panel 1. Reverse the middle crease, then fold the last crease in the first direction. Panel 1 is the front. Unfold to read 1 through 4.</p><p>Give the guide to a reader. Ask them to trace the walk, recognize the detail, find its edge in the tile and use the last panel to retrieve the observation. Record their first hesitation or mark a solo rehearsal. Change your edition order in Portfolio to try another arrangement.</p></section></main>");
    if !notes.is_empty() {
        body.push_str(&format!(
            "<aside class='notes'><h1>Field atlas · caption notes</h1>{notes}</aside>"
        ));
    }
    Ok(format!(
        "<!doctype html><html lang='en'><head><meta charset='utf-8'><title>An atlas of one square block</title><style>{STYLE}</style></head><body>{body}</body></html>"
    ))
}

#[cfg(test)]
mod tests {
    use super::{PrintStudy, ROLES, preview, render};
    use studio_library::{Attempt, Judgment, JudgmentSource, Outcome, PracticeMode, Uuid};

    fn paper_study(caption: &str) -> PrintStudy {
        PrintStudy {
            image: None,
            attempt: Attempt {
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
        assert!(edition.contains("Notebook · Sketchbook, page 10"));
        assert_eq!(studies[0].attempt.caption, "Bench & arch");
        assert!(render(&vec![studies[0].clone(); 5]).is_err());
    }
    #[test]
    fn long_captions_and_notebook_references_survive_in_keyed_print_notes() {
        let words =
            "The tufts beside the bench were dense enough to hide the path to the arch. ".repeat(5);
        let mut study = paper_study(&words);
        study.attempt.paper_page = Some(
            "Field book 2, archive sleeve 14, appendix to the original long walk, page 56.".into(),
        );
        let html = render(&[study]).unwrap();
        assert!(html.contains("<h2>Panel 1 · The walk</h2>") && html.contains(&words));
        assert!(html.contains("[notes]") && html.contains("original long walk, page 56."));
        assert_eq!(preview("é日日è", 3), ("é日…".into(), true));
    }
}
