//! Portable print documents keep the authored text and printable grayscale drawings in one file.
use crate::player::accessibility::{WindowKeys, present_sheet, status, words};
use crate::theme::rgb;
use anyhow::{Context as _, Result, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use gpui::{prelude::*, *};
use gpui_component::input::{Input, InputState};
use std::{
    io::{Cursor, Write},
    path::{Path, PathBuf},
};
use studio_curriculum::{Lesson, Pack};
use studio_library::Attempt;

#[derive(Clone)]
pub(crate) struct PrintStudy {
    pub attempt: Attempt,
    /// The drawing's title in the sketchbook, such as "The shape inside a handle, 2nd attempt".
    pub title: String,
    /// The caption the learner wrote, if any: never an older automatic caption.
    pub caption: Option<String>,
    pub image: Option<PathBuf>,
}

pub(crate) fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub(crate) fn image_data(path: &Path) -> Result<String> {
    let image = image::ImageReader::open(path)
        .with_context(|| format!("Open printable image {}", path.display()))?
        .with_guessed_format()?
        .decode()
        .context("Decode printable image")?;
    encoded_png(&image.thumbnail(1400, 1000).grayscale())
}

fn encoded_png(image: &image::DynamicImage) -> Result<String> {
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, image::ImageFormat::Png)?;
    Ok(format!(
        "data:image/png;base64,{}",
        STANDARD.encode(bytes.into_inner())
    ))
}

/// Preserve the small authored files in a two-handed sequence. Re-encoding every frame
/// while opening a full lesson's reading view would block the studio on image processing.
pub(crate) fn hand_photo(path: &Path, description: &str) -> Result<String> {
    Ok(format!(
        "<img alt=\"{}\" style=\"width:100%;max-width:20em;height:auto;filter:grayscale(1)\" src=\"{}\">",
        escape_html(description),
        photo_data_url(path)?
    ))
}

pub(crate) fn photo_data_url(path: &Path) -> Result<String> {
    let bytes = std::fs::read(path)?;
    let mime = match image::guess_format(&bytes)? {
        image::ImageFormat::Png => "image/png",
        image::ImageFormat::Jpeg => "image/jpeg",
        _ => anyhow::bail!("A demonstration photograph must be a JPEG or PNG"),
    };
    Ok(format!("data:{mime};base64,{}", STANDARD.encode(bytes)))
}

fn photo(path: &Path, description: &str, max_width: u32, max_height: u32) -> Result<String> {
    let (w, h) = image::image_dimensions(path)?;
    ensure!(w > 0 && h > 0, "Image dimensions must be positive");
    let scale = (max_width as f64 / w as f64).min(max_height as f64 / h as f64);
    let width = (w as f64 * scale).round().max(1.) as u32;
    let height = (h as f64 * scale).round().max(1.) as u32;
    Ok(format!(
        "<img alt=\"{}\" width=\"{width}\" height=\"{height}\" src=\"{}\">",
        escape_html(description),
        image_data(path)?
    ))
}

pub(crate) fn document(title: &str, body: &str) -> String {
    styled_document(title, crate::theme::print_sheet(), body)
}

pub(crate) fn styled_document(title: &str, style: &str, body: &str) -> String {
    format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{}</title><style>{style}</style></head><body>{body}</body></html>"#,
        escape_html(title),
    )
}

/// `lessons` under their topic headings at `level`, in catalogue order, as the catalogue
/// groups them; the reading view and the printed lesson list both use it. `selected` is
/// marked as the current item.
pub(crate) fn lessons_by_topic(
    pack: &Pack,
    lessons: &[usize],
    selected: Option<usize>,
    level: usize,
) -> String {
    let mut out = String::new();
    for (n, group) in pack.group_by_topic(lessons).into_iter().enumerate() {
        let (topic, items) = (group.topic, group.lessons);
        if let Some(topic) = topic {
            out.push_str(&format!(
                "<section aria-labelledby=\"topic-{n}\"><h{level} id=\"topic-{n}\">{}</h{level}>",
                escape_html(&topic.title)
            ));
        }
        out.push_str("<ol>");
        for index in items {
            let title = escape_html(&pack.lessons[index].title);
            out.push_str(&match Some(index) == selected {
                true => {
                    format!("<li aria-current=\"true\"><strong>{title}</strong> (selected)</li>")
                }
                false => format!("<li>{title}</li>"),
            });
        }
        out.push_str("</ol>");
        if topic.is_some() {
            out.push_str("</section>");
        }
    }
    out
}

/// Every lesson in the pack under its topic, as a printable list.
pub(crate) fn lesson_list_document(pack: &Pack) -> String {
    let body = format!(
        "<p class=\"meta\">Drawing Studio · Lessons</p><h1>Your lessons</h1>{}",
        lessons_by_topic(pack, &pack.catalogue_order(), None, 2)
    );
    document("Your lessons", &body)
}

/// A warm-up drill sheet as a standalone document, with its own actual-size stylesheet.
pub(crate) fn drill_document(sheet: &crate::drills::DrillSheet) -> String {
    styled_document(&sheet.title(), crate::theme::drill_sheet(), &sheet.body())
}

struct Card {
    title: String,
    /// Where the exercise sits in the lesson, such as "Step 2 · Worked example".
    exercise: String,
    prompt: String,
    /// The step's headline, supporting text and drill target, as the lesson screen shows them.
    words: String,
    criterion: String,
    practice_only: bool,
    transfer: String,
    reference: Option<(PathBuf, String, String, bool)>,
    /// The step's demonstration as its stills with their text steps.
    demonstration: Option<String>,
    /// On a timed step, the studio clock's suggested time and keys.
    clock: Option<String>,
}

impl Card {
    fn for_lesson(lesson: &Lesson, stage: usize, left_hand: bool) -> Self {
        let step = lesson.steps.get(stage);
        let exercise = match step {
            Some(s) => format!(
                "Step {} · {}",
                stage + 1,
                crate::player::stage_name(&s.kind)
            ),
            None => "Independent drawing".to_owned(),
        };
        let prompt = step
            .map(|s| &s.prompt)
            .unwrap_or(&lesson.transfer.prompt)
            .clone();
        let criterion = match step {
            Some(step) => step
                .criterion
                .as_deref()
                .and_then(|id| lesson.criterion(id))
                .unwrap_or(&lesson.criteria[0]),
            None => lesson.criterion(&lesson.transfer.criterion).unwrap(),
        };
        // Independent prompts stay free of the worked example.
        let reference = step
            .and_then(|s| s.asset.as_deref())
            .and_then(|id| lesson.asset(id))
            .map(|a| {
                (
                    a.file.clone(),
                    a.description_for(left_hand).to_owned(),
                    a.attribution.clone(),
                    a.reflects(left_hand),
                )
            });
        let demonstration = step
            .and_then(|s| s.demo.as_deref())
            .and_then(|id| lesson.demo(id))
            .map(|demo| crate::demo_player::lesson_transcript(lesson, demo, 2, left_hand));
        Self {
            title: lesson.title.clone(),
            exercise,
            prompt,
            words: crate::player::step_html(&crate::player::lesson_step_for(
                lesson, stage, left_hand,
            )),
            criterion: criterion.prompt.clone(),
            practice_only: lesson.topic.is_some()
                && step.is_some_and(|s| crate::saved_work::rehearsal(2, &s.kind)),
            transfer: lesson.transfer.prompt.clone(),
            reference,
            demonstration,
            clock: crate::player::clock_keys_html(lesson, stage),
        }
    }

    fn render(&self) -> Result<String> {
        let mut body = format!(
            "<p class=\"meta\">Drawing Studio · Exercise card</p><h1>{}</h1><p class=\"meta\">{}</p><h2>Draw</h2>{}",
            escape_html(&self.title),
            escape_html(&self.exercise),
            self.words
        );
        if let Some(clock) = &self.clock {
            body.push_str(clock);
        }
        if let Some((path, description, credit, reflect)) = &self.reference {
            body.push_str(&format!(
                "<figure><p>{}</p><figcaption><p>{} · {}</p></figcaption></figure>",
                crate::handedness::orient_html(photo(path, description, 510, 240)?, *reflect),
                escape_html(description),
                escape_html(credit)
            ));
        }
        if let Some(demonstration) = &self.demonstration {
            body.push_str(demonstration);
        }
        body.push_str(&format!(
            "<h2>{}</h2><p>{}</p>",
            if self.practice_only {
                "Practice check"
            } else {
                "Check your drawing"
            },
            escape_html(&self.criterion)
        ));
        if self.prompt != self.transfer {
            body.push_str(&format!(
                "<h2>Try a fresh subject</h2><p>{}</p>",
                escape_html(&self.transfer)
            ));
        }
        body.push_str("<p>Notebook and page _______________________</p><p>What changed in your drawing? ____________________________________________</p>");
        body.push_str(&crate::kit::card_html());
        Ok(document(&self.title, &body))
    }
}

fn study_panel(study: &PrintStudy, number: usize) -> Result<String> {
    let a = &study.attempt;
    let mut panel = format!(
        "<td width=\"50%\"><p class=\"meta\">Study {number}</p><h2>{}</h2>",
        escape_html(&study.title)
    );
    match &study.image {
        Some(path) => panel.push_str(&format!(
            "<figure><p>{}</p></figure>",
            photo(path, &study.title, 265, 205)?
        )),
        None => {
            ensure!(
                a.media.is_none(),
                "The stored photo for '{}' is unavailable",
                study.title
            );
            let page = a.paper_page.as_deref().unwrap_or("Paper drawing");
            let panel_image = image::GrayImage::from_fn(480, 260, |x, y| {
                let on_edge = x < 2 || y < 2 || x >= 478 || y >= 258;
                image::Luma([if on_edge { 140 } else { 255 }])
            });
            panel.push_str(&format!(
                "<p><img alt=\"Space to attach the paper study\" width=\"240\" height=\"130\" src=\"{}\"></p><p>Paper drawing · {}</p>",
                encoded_png(&image::DynamicImage::ImageLuma8(panel_image))?,
                escape_html(page)
            ));
        }
    }
    if let Some(caption) = &study.caption {
        panel.push_str(&format!("<p>{}</p>", escape_html(caption)));
    }
    panel.push_str(&format!(
        "<p><b>Check</b> {}</p>",
        escape_html(&a.criterion_prompt)
    ));
    if !a.judgment.observation.is_empty() {
        panel.push_str(&format!(
            "<p><b>Observation</b> {}</p>",
            escape_html(&a.judgment.observation)
        ));
    }
    panel.push_str("</td>");
    Ok(panel)
}

pub(crate) fn edition_document(studies: &[PrintStudy]) -> Result<String> {
    ensure!(
        !studies.is_empty(),
        "Choose at least one drawing for the edition"
    );
    let mut body = String::new();
    for (sheet, pair) in studies.chunks(2).enumerate() {
        let break_style = if sheet > 0 {
            r#" class="page" style="page-break-before:always""#
        } else {
            ""
        };
        body.push_str(&format!("<h1{break_style}>Sketchbook edition</h1><p class=\"meta\">Sheet {} of {}</p><table width=\"100%\" cellpadding=\"8\" cellspacing=\"0\"><tbody><tr>",sheet+1,studies.len().div_ceil(2)));
        for (index, study) in pair.iter().enumerate() {
            body.push_str(&study_panel(study, sheet * 2 + index + 1)?);
        }
        body.push_str("</tr></tbody></table>");
    }
    Ok(document("Sketchbook edition", &body))
}

pub(crate) fn open_lesson(lesson: &Lesson, stage: usize, window: &mut Window, cx: &mut App) {
    let card = Card::for_lesson(lesson, stage, crate::handedness::left(cx));
    open_export(
        "Print exercise card",
        &format!("{} - exercise card.html", file_title(&lesson.title)),
        move || card.render(),
        window,
        cx,
    );
}

/// `title` made safe to use as a file name.
pub(crate) fn file_title(title: &str) -> String {
    title
        .chars()
        .map(|c| {
            if matches!(c, '/' | '\\' | ':') {
                '-'
            } else {
                c
            }
        })
        .collect()
}

pub(crate) fn open_edition(studies: Vec<PrintStudy>, window: &mut Window, cx: &mut App) {
    open_export(
        "Print edition",
        "Sketchbook edition.html",
        move || edition_document(&studies),
        window,
        cx,
    );
}

/// Print the list of every lesson under its topic.
pub(crate) fn open_lesson_list(pack: &Pack, window: &mut Window, cx: &mut App) {
    let list = lesson_list_document(pack);
    open_export(
        "Print lesson list",
        "Drawing Studio lessons.html",
        move || Ok(list),
        window,
        cx,
    );
}

/// Print a new five-minute warm-up sheet; each call draws a fresh one from a new seed.
pub(crate) fn open_drills(window: &mut Window, cx: &mut App) {
    let sheet = crate::drills::DrillSheet::fresh();
    open_export(
        "Print warm-up drill sheet",
        &format!("Warm-up drill sheet {}.html", sheet.seed),
        move || Ok(drill_document(&sheet)),
        window,
        cx,
    );
}

fn print_url(path: &Path) -> Result<url::Url> {
    ensure!(
        path.is_file(),
        "The saved file has moved. Choose a location and save another copy."
    );
    ensure!(
        path.extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("html") || ext.eq_ignore_ascii_case("htm")),
        "Choose a name ending in .html and save another copy to open it for printing."
    );
    url::Url::from_file_path(path)
        .map_err(|_| anyhow::anyhow!("Use Show saved file to locate the document."))
}

pub(crate) fn write_new(path: &Path, contents: &str) -> Result<()> {
    ensure!(
        path.is_absolute(),
        "Choose a folder and a name for the printable page"
    );
    let parent = path
        .parent()
        .context("Choose a file inside an existing directory")?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent)
        .with_context(|| format!("Open destination {}", parent.display()))?;
    temporary.write_all(contents.as_bytes())?;
    temporary.as_file().sync_all()?;
    temporary.persist_noclobber(path).with_context(|| {
        format!(
            "Write {} (choose a new name if one already exists)",
            path.display()
        )
    })?;
    Ok(())
}

struct Export {
    path: Entity<InputState>,
    contents: Option<String>,
    status: String,
    writing: bool,
    saved: Option<PathBuf>,
    focus: FocusHandle,
    keys: WindowKeys,
}

pub(crate) fn open_export(
    title: &str,
    name: &str,
    render: impl FnOnce() -> Result<String> + Send + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let dirs = directories::UserDirs::new();
    let folder = dirs
        .as_ref()
        .map(|dirs| {
            dirs.document_dir()
                .filter(|path| path.is_dir())
                .unwrap_or(dirs.home_dir())
                .to_owned()
        })
        .unwrap_or_else(std::env::temp_dir);
    let file = folder.join(name);
    let export=cx.new(|cx|{
            let path=cx.new(|cx|InputState::new(window,cx).default_value(file.to_string_lossy().into_owned()));
            let output=cx.background_spawn(async move{render()});
            cx.spawn(async move|this,cx|{
                let result=output.await;
                let _=this.update(cx,|this:&mut Export,cx|{
                    match result {
                        Ok(contents)=>{this.contents=Some(contents);this.status="Choose where to save the printable page, then open it to print or save it as a PDF.".into();}
                        Err(err)=>this.status=format!("Could not prepare the document. {}", crate::trouble::plain(&err)),
                    }
                    cx.notify();
                });
            }).detach();
            Export{path,contents:None,status:"Preparing the offline print document…".into(),writing:false,saved:None,focus:cx.focus_handle(),keys:WindowKeys::default()}
        });
    let first = export.read(cx).path.focus_handle(cx);
    present_sheet(title, export, first, window, cx);
}

impl Export {
    fn save(&mut self, cx: &mut Context<Self>) {
        if self.writing {
            return;
        }
        let Some(document) = self.contents.take() else {
            return;
        };
        let target = PathBuf::from(self.path.read(cx).value().trim());
        self.writing = true;
        self.saved = None;
        let write = cx.background_spawn(async move {
            let result = write_new(&target, &document);
            (target, document, result)
        });
        cx.spawn(async move |this, cx| {
            let (target, document, result) = write.await;
            let _ = this.update(cx, |this, cx| {
                this.writing = false;
                this.contents = Some(document);
                match result {
                    Ok(()) => {
                        this.status = "Document saved. Open it to print or save as PDF.".into();
                        this.saved = Some(target);
                    }
                    Err(err) => this.status = format!("{err:#}"),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}

impl Render for Export {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let keys = self.keys.clone();
        let button = |id: &'static str, label: &'static str, cx: &mut App| {
            keys.control(id, label, cx)
                .cursor_pointer()
                .border_1()
                .border_color(rgb(crate::theme::BORDER))
                .bg(rgb(crate::theme::CONTROL_FILL))
                .text_color(rgb(crate::theme::ON_CONTROL))
                .hover(|s| s.bg(rgb(crate::theme::HOVER_CONTROL)))
                .rounded(crate::theme::RADIUS_CONTROL)
                .px(crate::theme::CONTROL_PAD_X)
                .py(crate::theme::CONTROL_PAD_Y)
                .child(label)
        };
        self.keys
            .embedded_frame("print-export", &self.focus, None)
            .size_full()
            .bg(rgb(crate::theme::SURFACE))
            .text_color(rgb(crate::theme::TEXT))
            .p(crate::theme::WINDOW_PAD)
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_BLOCK)
            .child(words("save-as", "Save printable document as"))
            .child(
                div()
                    .relative()
                    .child(
                        Input::new(&self.path)
                            .aria_label("Save printable document as")
                            .disabled(self.writing)
                            .px(px(crate::theme::INPUT_INSET)),
                    )
                    .child(self.keys.follow(&self.path.focus_handle(cx))),
            )
            .child(
                div()
                    .flex()
                    .gap(crate::theme::GAP_ROW)
                    .flex_wrap()
                    .child(
                        button("choose-location", "Choose location…", cx).on_click(cx.listener(
                            |this, _, window, cx| {
                                let path = PathBuf::from(this.path.read(cx).value().as_ref());
                                let picker = cx.prompt_for_new_path(
                                    path.parent().unwrap_or(Path::new("/")),
                                    path.file_name().and_then(|s| s.to_str()),
                                );
                                cx.spawn_in(window, async move |this, cx| {
                                    if let Ok(Ok(Some(path))) = picker.await {
                                        let _ = cx.update(|window, cx| {
                                            this.update(cx, |this, cx| {
                                                this.path.update(cx, |state, cx| {
                                                    state.set_value(
                                                        path.to_string_lossy().into_owned(),
                                                        window,
                                                        cx,
                                                    )
                                                });
                                            })
                                        });
                                    }
                                })
                                .detach();
                            },
                        )),
                    )
                    .when(self.contents.is_some() && !self.writing, |row| {
                        row.child(
                            button("save-print", "Save print document", cx)
                                .on_click(cx.listener(|this, _, _, cx| this.save(cx))),
                        )
                    })
                    .when_some(self.saved.clone(), |row, path| {
                        let document = path.clone();
                        row.child(button("open-print", "Open for printing", cx).on_click(
                            cx.listener(move |this, _, _, cx| {
                                match print_url(&document) {
                                    Ok(url) => cx.open_url(url.as_str()),
                                    Err(reason) => this.status = reason.to_string(),
                                }
                                cx.notify();
                            }),
                        ))
                        .child(
                            button("show-file", "Show saved file", cx)
                                .on_click(move |_, _, cx| cx.reveal_path(&path)),
                        )
                    }),
            )
            // Announced when the page is saved or cannot be.
            .child(
                div()
                    .text_sm()
                    .child(status("print-status", self.status.clone())),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::{Card, edition_document, escape_html, print_url, write_new};
    use studio_curriculum::Pack;
    #[test]
    fn authentic_card_embeds_gray_image_and_keeps_transfer_unaided() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/studio");
        let pack = Pack::load(root).unwrap();
        let lesson = pack.lesson("mug").unwrap();
        let card = Card::for_lesson(lesson, 0, false).render().unwrap();
        assert!(card.contains("data:image/png;base64,") && card.contains("Notebook and page"));
        assert!(card.contains(&crate::kit::card_html()));
        // A timed step's card names the studio clock's keys.
        assert!(card.contains(&crate::player::clock_keys_html(lesson, 0).unwrap()));
        let transfer = Card::for_lesson(lesson, lesson.steps.len(), false)
            .render()
            .unwrap();
        assert!(!transfer.contains("data:image/png"));
        let words = crate::player::lesson_step(lesson, lesson.steps.len());
        assert!(transfer.contains(&crate::player::step_html(&words)));
        assert!(!transfer.contains("Try a fresh subject"));
    }

    #[test]
    fn a_card_carries_the_check_for_its_own_subject() {
        let pack =
            Pack::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../../content/studio")).unwrap();
        for id in [
            "escher-pivot",
            "ui-flow",
            "ui-alternatives",
            "ui-project",
            "maps-project",
        ] {
            let lesson = pack.lesson(id).unwrap();
            let guided = escape_html(&lesson.criteria[0].prompt);
            let independent =
                escape_html(&lesson.criterion(&lesson.transfer.criterion).unwrap().prompt);
            let first_sheet = Card::for_lesson(lesson, 0, false).render().unwrap();
            let last_sheet = Card::for_lesson(lesson, lesson.steps.len(), false)
                .render()
                .unwrap();
            assert!(first_sheet.contains(&guided) && !first_sheet.contains(&independent));
            assert!(last_sheet.contains(&independent) && !last_sheet.contains(&guided));
        }
    }
    /// A format 2 drill's card leads with its authored headline and repetition target, and
    /// says its authored minutes once, in the clock paragraph.
    #[test]
    fn a_drill_card_shows_its_headline_minutes_and_target() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../content/schema/fixtures/format-2");
        let pack = Pack::load(root).unwrap();
        let lesson = &pack.lessons[0];
        let card = Card::for_lesson(lesson, 1, false).render().unwrap();
        assert!(card.contains("Step 2 · Drill"));
        assert!(card.contains(
            "<h2>Draw</h2><p><strong>Pull thirty light lines</strong></p><p>Fill a margin"
        ));
        assert!(card.contains("<p>Repeat 30 times.</p>"));
        assert_eq!(card.matches("2 minutes").count(), 1, "{card}");
        if let Some(path) = std::env::var_os("DLE_DRILL_CARD_OUT") {
            std::fs::write(path, &card).unwrap();
        }
        // The current mug derives its duration from the authored minutes.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/studio");
        let pack = Pack::load(root).unwrap();
        let mug = pack.lesson("mug").unwrap();
        let card = Card::for_lesson(mug, 0, false).render().unwrap();
        assert!(!mug.steps[0].prompt.contains("minutes · "));
        assert_eq!(card.matches("3 minutes").count(), 1, "{card}");
    }
    /// A printed card for a step with a demonstration carries its stills and text steps.
    #[test]
    fn a_card_prints_a_demonstration_as_stills() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../content/schema/fixtures/demo-player");
        let pack = Pack::load(root).unwrap();
        let lesson = pack.lesson("demo-marks").unwrap();
        let card = Card::for_lesson(lesson, 0, false).render().unwrap();
        let stills = &lesson.demo("taper").unwrap().demonstration.stills;
        assert_eq!(card.matches("<figure>").count(), stills.len());
        assert!(card.contains(&escape_html(&stills[0].text)));
        if let Some(path) = std::env::var_os("DLE_DEMO_CARD_OUT") {
            std::fs::write(path, &card).unwrap();
        }
    }
    #[test]
    fn photographic_exercise_cards_include_both_hands_offline() {
        let pack = Pack::load(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/studio"),
        )
        .unwrap();
        for lesson in &pack.lessons {
            for (stage, step) in lesson.steps.iter().enumerate() {
                let Some(demo) = step.demo.as_deref().and_then(|id| lesson.demo(id)) else {
                    continue;
                };
                let photos = &demo.demonstration.photographs;
                if photos.is_empty() {
                    continue;
                }
                let card = Card::for_lesson(lesson, stage, false).render().unwrap();
                assert_eq!(
                    card.matches("data:image/jpeg;base64,").count(),
                    2 * photos.len()
                );
                for photo in photos {
                    assert!(card.contains(&escape_html(&photo.text)));
                }
                if let Some(dir) = std::env::var_os("DLE_HAND_CARDS_OUT") {
                    std::fs::write(
                        std::path::Path::new(&dir).join(format!("{}.html", demo.id)),
                        card,
                    )
                    .unwrap();
                }
            }
        }
    }

    #[test]
    fn a_drill_sheet_is_its_own_document() {
        let sheet = crate::drills::DrillSheet::new(4821);
        let html = super::drill_document(&sheet);
        assert!(html.starts_with("<!doctype html>"));
        assert!(
            html.contains(crate::theme::drill_sheet())
                && !html.contains(crate::theme::print_sheet())
        );
        assert!(html.contains("<title>Warm-up drill sheet 4821</title>"));
        assert_eq!(
            html,
            super::drill_document(&crate::drills::DrillSheet::new(4821))
        );
    }
    #[test]
    fn the_printed_lesson_list_groups_every_lesson_by_topic_foundations_first() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/studio");
        let pack = Pack::load(root).unwrap();
        let html = super::lesson_list_document(&pack);
        let headings: Vec<_> = html
            .split("<h2 id=\"topic-")
            .skip(1)
            .map(|rest| rest.split('>').nth(1).unwrap().split('<').next().unwrap())
            .collect();
        assert_eq!(
            headings,
            [
                "Foundations",
                "Escher",
                "Maps",
                "Nature",
                "Sketching screens",
                "Atlas"
            ]
        );
        for lesson in &pack.lessons {
            let item = format!("<li>{}</li>", escape_html(&lesson.title));
            assert_eq!(html.matches(&item).count(), 1, "{}", lesson.title);
        }
        // The mug lesson leads Foundations; the atlas comes last.
        let mug = html
            .find(&escape_html(&pack.lesson("mug").unwrap().title))
            .unwrap();
        assert!(mug > html.find(">Foundations<").unwrap() && mug < html.find(">Escher<").unwrap());
        // The reading view marks the selected lesson within the same grouping.
        let marks = pack.lessons.iter().position(|l| l.id == "marks").unwrap();
        let listed = super::lessons_by_topic(&pack, &pack.catalogue_order(), Some(marks), 2);
        assert!(listed.contains(&format!(
            "<li aria-current=\"true\"><strong>{}</strong> (selected)</li>",
            escape_html(&pack.lessons[marks].title)
        )));
    }
    #[test]
    fn print_handoff_identifies_the_saved_local_html() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("My #2 page.HTML");
        write_new(&path, "page").unwrap();
        assert_eq!(print_url(&path).unwrap().to_file_path().unwrap(), path);
        let other = dir.path().join("another.sh");
        std::fs::rename(path, &other).unwrap();
        assert!(print_url(&other).is_err());
        assert!(print_url(&dir.path().join("missing.html")).is_err());
    }

    #[test]
    fn empty_editions_and_overwrites_are_rejected() {
        assert!(edition_document(&[]).is_err());
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("card.html");
        write_new(&path, "original").unwrap();
        assert!(write_new(&path, "second").is_err());
        assert_eq!(std::fs::read_to_string(path).unwrap(), "original");
    }
}
