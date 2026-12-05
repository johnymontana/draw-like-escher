//! The lesson close: after a lesson's last step, the learner's own drawings from the session,
//! the skill practised, and next steps that each open a lesson.
use crate::player::Player;
use crate::player::accessibility::{group, heading, picture, status, words};
use crate::theme::rgb;
use chrono::{Datelike, Local, NaiveDate, TimeZone};
use gpui::{prelude::*, *};
use std::{collections::HashSet, path::PathBuf};
use studio_curriculum::{Lesson, Pack, StepKind};
use studio_library::Attempt;

/// Widest reading column of the lesson close, in multiples of the base text size.
const CLOSE_MEASURE_REMS: f32 = 66.;
/// Minimum comfortable width of a pinned sheet at the current text scale.
const PINNED_SHEET_REMS: f32 = 14.;

/// The close of the lesson on show, and the session's drawings read for it.
#[derive(Default)]
pub(super) struct LessonClose {
    pub(super) open: bool,
    alternatives_open: bool,
    loading: bool,
    load_number: u64,
    finished: HashSet<String>,
    /// Every drawing in the latest local practice day, in capture order.
    drawings: Vec<SessionDrawing>,
    error: Option<String>,
}

impl LessonClose {
    fn sheet_status(&self) -> Option<&str> {
        if self.loading {
            Some("Finding today’s drawings…")
        } else {
            self.error.as_deref()
        }
    }
}

struct SessionDrawing {
    attempt: Attempt,
    image: Option<PathBuf>,
}

/// The workshops a reflection step can point to, by the name its text uses, and the prefix of
/// their lesson IDs. Lesson format 1 has no field for this, so the close reads the directions
/// from the step text ("For cartography, map a fork …") and opens the workshop's next lesson.
const WORKSHOPS: [(&str, &str); 4] = [
    ("escher", "escher-"),
    ("interface design", "ui-"),
    ("cartography", "maps-"),
    ("nature journaling", "nature-"),
];

/// One direction offered by a reflection step: "For <workshop>, <instruction>."
#[derive(Debug, PartialEq)]
pub(super) struct Direction {
    pub workshop: String,
    pub instruction: String,
}

/// The workshop directions in a reflection prompt: each sentence of the form
/// "For <workshop>, <instruction>." becomes one, with both parts capitalised.
pub(super) fn directions(prompt: &str) -> Vec<Direction> {
    let mut rest = prompt.trim();
    let mut found = Vec::new();
    while !rest.is_empty() {
        let (sentence, after) = rest.split_at(crate::player::first_sentence_end(rest));
        rest = after.trim_start();
        let Some((workshop, instruction)) = sentence
            .trim()
            .strip_prefix("For ")
            .and_then(|s| s.split_once(", "))
        else {
            continue;
        };
        found.push(Direction {
            workshop: capitalised(workshop.trim()),
            instruction: capitalised(instruction.trim()),
        });
    }
    found
}

fn capitalised(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// The prefix of the lesson IDs of a workshop named in a reflection step.
fn workshop_prefix(workshop: &str) -> Option<&'static str> {
    let name = workshop.to_lowercase();
    WORKSHOPS
        .iter()
        .find(|(known, _)| *known == name)
        .map(|(_, prefix)| *prefix)
}

/// All of `lesson`'s drawings from its latest session, oldest first. A session
/// is the drawings saved on the same day, by `day`, as the most recent one.
fn session_attempts<'a>(
    attempts: &'a [Attempt],
    lesson: &str,
    day: impl Fn(i64) -> Option<NaiveDate>,
) -> Vec<&'a Attempt> {
    let mut mine: Vec<&Attempt> = attempts.iter().filter(|a| a.lesson_id == lesson).collect();
    mine.sort_by_key(|a| (a.captured_at_ms, a.id));
    let Some(last) = mine.last().copied() else {
        return vec![];
    };
    let session = day(last.captured_at_ms);
    mine.retain(|a| day(a.captured_at_ms) == session);
    mine
}

pub(super) fn local_day(ms: i64) -> Option<NaiveDate> {
    Local
        .timestamp_millis_opt(ms)
        .single()
        .map(|t| t.date_naive())
}

/// When a drawing was saved, in words, such as "Thursday 3 December 2026 · 14:05".
fn when(ms: i64) -> String {
    Local
        .timestamp_millis_opt(ms)
        .single()
        .map(|t| t.format("%A %-d %B %Y · %H:%M").to_string())
        .unwrap_or_else(|| "Date unavailable".into())
}

/// Where in `lesson` a drawing was made, such as "Step 1 · Practice".
pub(super) fn made_at(lesson: Option<&Lesson>, exercise: &str) -> String {
    let Some(lesson) = lesson else {
        return "An earlier version of this lesson".into();
    };
    if exercise == lesson.transfer.id {
        return "Independent drawing".into();
    }
    match lesson.steps.iter().position(|s| s.id == exercise) {
        Some(n) => format!(
            "Step {} · {}",
            n + 1,
            crate::player::stage_name(&lesson.steps[n].kind)
        ),
        None => "An earlier version of this lesson".into(),
    }
}

/// An actionable practice direction and its installed lesson.
struct NextStep {
    eyebrow: String,
    title: String,
    body: Option<String>,
    lesson: usize,
}

/// Keep author-directed workshops first, then lessons that build on the current one.
fn next_cards(
    pack: &Pack,
    source: usize,
    mut following: Vec<usize>,
    finished: &HashSet<String>,
) -> Vec<NextStep> {
    let ready = |i: usize| crate::player::browser::ready(&pack.lessons[i], finished);
    following.retain(|i| ready(*i));
    let lesson = &pack.lessons[source];
    let mut cards = Vec::new();
    let mut used = std::collections::HashSet::from([source]);
    for step in lesson
        .steps
        .iter()
        .filter(|step| step.kind == StepKind::Reflection)
    {
        for route in directions(&step.prompt) {
            let Some(prefix) = workshop_prefix(&route.workshop) else {
                continue;
            };
            let Some(position) = following
                .iter()
                .position(|&i| pack.lessons[i].id.starts_with(prefix))
            else {
                continue;
            };
            let index = following.remove(position);
            used.insert(index);
            cards.push(NextStep {
                eyebrow: route.workshop,
                title: pack.lessons[index].title.clone(),
                body: Some(route.instruction),
                lesson: index,
            });
        }
    }
    if cards.len() >= 3 {
        return cards;
    }
    // A terminal lesson may have no direct successors. Prefer shared skills, then the
    // next lessons in taught order, wrapping once at the end of the catalogue.
    let mut order = pack.catalogue_order();
    if let Some(position) = order.iter().position(|&i| i == source) {
        let count = order.len();
        order.rotate_left((position + 1) % count);
    }
    let related = order.iter().copied().filter(|&i| {
        pack.lessons[i]
            .skills
            .iter()
            .any(|s| lesson.skills.contains(s))
    });
    for (index, label) in following
        .into_iter()
        .map(|i| (i, "Build on this lesson"))
        .chain(related.map(|i| (i, "Practise the same skill")))
        .chain(order.iter().copied().map(|i| (i, "Explore another lesson")))
    {
        if ready(index) && used.insert(index) {
            cards.push(NextStep {
                eyebrow: label.into(),
                title: pack.lessons[index].title.clone(),
                body: None,
                lesson: index,
            });
            if cards.len() == 3 {
                break;
            }
        }
    }
    cards
}

impl Player {
    pub(in crate::player) fn closing(&self) -> bool {
        self.desk.close.open
    }

    pub(in crate::player) fn leave_close(&mut self) {
        self.desk.close.open = false;
        self.desk.close.alternatives_open = false;
    }

    /// Show the close of the current lesson and read the session's drawings for it.
    pub(in crate::player) fn open_close(&mut self, cx: &mut Context<Self>) {
        self.desk.close.open = true;
        self.desk.close.alternatives_open = false;
        self.checkpoint(cx);
        self.desk.close.drawings.clear();
        if self.stage < self.lesson().steps.len() {
            self.desk
                .close
                .finished
                .insert(self.pack.lessons[self.lesson].id.clone());
        }
        self.desk.close.error = None;
        self.scroll.set_offset(Default::default());
        self.load_close(cx);
    }

    pub(super) fn restore_finishes(
        &mut self,
        finishes: Vec<studio_library::suggestions::ReturnPractice>,
    ) {
        self.desk.close.finished = crate::player::browser::finished_lessons(&self.pack, finishes);
    }

    pub(super) fn restore_pinup(&mut self, cursor: &studio_library::ResumePoint) {
        let lesson = self.lesson();
        // Authors give a meaningfully changed transfer a new stable ID.
        self.desk.close.open = cursor.pinup_for.as_deref() == Some(lesson.transfer.id.as_str());
        if self.closing() && self.stage < self.lesson().steps.len() {
            self.desk
                .close
                .finished
                .insert(self.pack.lessons[self.lesson].id.clone());
        }
    }

    pub(in crate::player) fn load_close(&mut self, cx: &mut Context<Self>) {
        let Some(library) = self.desk.library.clone() else {
            return;
        };
        let lesson = self.lesson().id.clone();
        // A restored guided pin-up can also recover a finish interrupted after the
        // checkpoint. The first finish day stays fixed when this write is replayed.
        let finish = (self.stage < self.lesson().steps.len()).then(|| {
            studio_library::suggestions::ReturnPractice {
                lesson: lesson.clone(),
                exercise: self.lesson().transfer.id.clone(),
                finished_day: Local::now().date_naive().num_days_from_ce(),
            }
        });
        self.desk.close.loading = true;
        self.desk.close.error = None;
        self.desk.close.load_number = self.desk.close.load_number.wrapping_add(1);
        let load_number = self.desk.close.load_number;
        cx.spawn(async move |this, cx| {
            let result: anyhow::Result<_> = async {
                if let Some(practice) = finish {
                    library.finish_for_return(practice).await?;
                }
                let attempts = library.portfolio().await?;
                let mut drawings = vec![];
                for attempt in session_attempts(&attempts, &lesson, local_day) {
                    let image = match attempt.media.clone() {
                        // The wall uses cached previews, like the Flat file grid.
                        Some(media) => library.drawing_thumbnail_path(attempt.id, media).await.ok(),
                        None => None,
                    };
                    drawings.push(SessionDrawing {
                        attempt: attempt.clone(),
                        image,
                    });
                }
                Ok((drawings, library.guided_finishes().await?))
            }
            .await;
            let _ = this.update(cx, |this, cx| {
                // A late answer for a lesson the learner has since left is not this close's.
                if this.lesson().id != lesson
                    || !this.desk.close.open
                    || load_number != this.desk.close.load_number
                {
                    return;
                }
                let close = &mut this.desk.close;
                close.loading = false;
                match result {
                    Ok((drawings, finishes)) => {
                        close
                            .finished
                            .extend(crate::player::browser::finished_lessons(
                                &this.pack, finishes,
                            ));
                        close.drawings = drawings;
                        close.error = None;
                        if this.rooms.room == crate::player::shell::Room::Desk {
                            this.refresh_home(cx);
                        }
                    }
                    Err(error) => {
                        close.drawings.clear();
                        close.error = Some(format!(
                            "Could not load your session pin-up. {}",
                            crate::trouble::plain(&error)
                        ));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn next_steps(&self) -> Vec<NextStep> {
        next_cards(
            &self.pack,
            self.lesson,
            self.next_lessons(self.lesson),
            &self.desk.close.finished,
        )
    }

    fn upcoming_lesson(&self) -> Option<String> {
        let successors = self.next_lessons(self.lesson);
        let finished = &self.desk.close.finished;
        if successors
            .iter()
            .any(|i| crate::player::browser::ready(&self.pack.lessons[*i], finished))
        {
            return None;
        }
        let next = self.pack.lessons.get(*successors.first()?)?;
        let missing: Vec<_> = next
            .prerequisites
            .iter()
            .filter(|id| !finished.contains(*id))
            .filter_map(|id| self.pack.lesson(id))
            .map(|lesson| lesson.title.as_str())
            .collect();
        Some(format!(
            "Before {}, finish {}.",
            next.title,
            missing.join(", ")
        ))
    }

    pub(in crate::player) fn pinup_next_lesson(&self) -> Option<usize> {
        let close = &self.desk.close;
        if close.error.is_some() {
            return None;
        }
        crate::player::browser::next_guided(&self.pack, &close.finished)
    }

    pub(in crate::player) fn pinup_next_label(&self) -> &'static str {
        match self.pinup_next_lesson() {
            Some(index) if index == self.lesson => "Start guided lesson",
            Some(_) => "Start next study",
            None => "Choose a lesson",
        }
    }

    pub(in crate::player) fn continue_from_pinup(&mut self, cx: &mut Context<Self>) {
        if let Some(index) = self.pinup_next_lesson() {
            self.open_next_step(index, cx);
        } else {
            self.show_browser(cx);
        }
    }

    fn open_next_step(&mut self, index: usize, cx: &mut Context<Self>) {
        self.rooms.room = crate::player::shell::Room::Easel;
        self.desk.screen = None;
        self.browser = None;
        self.lesson = index;
        self.go_to(0);
        self.refocus = true;
        self.checkpoint(cx);
        cx.notify();
    }

    fn session_outcome(&self) -> &'static str {
        if self.stage < self.lesson().steps.len() {
            "Guided sequence finished"
        } else {
            "Independent session finished"
        }
    }

    fn drawing_panel(
        &self,
        label: &str,
        drawing: &SessionDrawing,
        width: f32,
        rem: f32,
    ) -> Stateful<Div> {
        let a = &drawing.attempt;
        let inner = width - 2. * rem;
        let lesson = crate::saved_work::lesson_of(&self.pack, a);
        let page = a
            .paper_page
            .as_deref()
            .map(|page| format!("Notebook page {page}"));
        let made = made_at(lesson, &a.exercise_id);
        group(
            SharedString::from(format!("close-{label}")),
            format!("{label}, {made}"),
        )
        .w(px(width))
        .flex()
        .flex_col()
        .gap(crate::theme::GAP_ROW)
        .p(crate::theme::CARD_PAD)
        .rounded(crate::theme::RADIUS_CARD)
        .border_1()
        .border_color(rgb(crate::theme::BORDER))
        .child(
            div()
                .text_sm()
                .text_color(rgb(crate::theme::LEARNER))
                .child(words("label", label.to_owned())),
        )
        .child(crate::theme::mono(
            div()
                .w(px(inner))
                // The bundled mono face has no bold: Medium is its strong weight.
                .font_weight(FontWeight::MEDIUM)
                .child(words("when", when(a.captured_at_ms))),
        ))
        .child(match &drawing.image {
            // Positioned absolutely, as on the lesson stage, so the photo's own aspect ratio
            // cannot override the box's height.
            Some(image) => picture("photo", format!("Photo of the page, {label}"))
                .w(px(inner))
                .h(crate::theme::PINNED_PHOTO_HEIGHT)
                .relative()
                .overflow_hidden()
                .bg(rgb(crate::theme::SURFACE_STAGE))
                .child(
                    img(image.clone())
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .object_fit(ObjectFit::Contain),
                ),
            // A drawing kept only on paper shows where to find it.
            None => div()
                .id("on-paper")
                .w(px(inner))
                .h(crate::theme::PINNED_PHOTO_HEIGHT)
                .flex()
                .flex_col()
                .justify_center()
                .items_center()
                .gap(crate::theme::GAP_TIGHT)
                .border_1()
                .border_dashed()
                .border_color(rgb(crate::theme::BORDER))
                .child(words(
                    "on-paper-label",
                    if a.media.is_some() {
                        "Photo unavailable"
                    } else {
                        "On paper"
                    },
                ))
                .child(div().text_xl().child(words(
                    "on-paper-page",
                    page.clone().unwrap_or("No page noted".into()),
                ))),
        })
        .child(div().w(px(inner)).text_sm().child(words("made-at", made)))
        .when_some(page.filter(|_| drawing.image.is_some()), |el, page| {
            el.child(div().w(px(inner)).text_sm().child(words("page", page)))
        })
        .when(!a.judgment.observation.is_empty(), |el| {
            el.child(
                div()
                    .w(px(inner))
                    .child(words("observation", a.judgment.observation.clone())),
            )
        })
    }

    /// The close that replaces the lesson stage after the last step. It scrolls on its own
    /// unless `whole_page` scrolls already, as in a small window.
    pub(in crate::player) fn lesson_close(
        &self,
        whole_page: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let rem = f32::from(window.rem_size());
        let column = self.room_column(window, CLOSE_MEASURE_REMS * rem);
        // The close is one sheet, a margin in from the stage, and its content sits inside the
        // sheet's padding and hairline.
        let margin = crate::theme::GAP_SECTION.0 * rem;
        let content = f32::from(column) - 2. * margin - 2. * crate::theme::CARD_PAD.0 * rem - 2.;
        let lesson = self.lesson();
        let skills: Vec<String> = lesson.skills.iter().map(|s| self.skill_title(s)).collect();
        let skill_line = format!("Study focus · {}", skills.join(", "));
        let close = &self.desk.close;
        let columns = ((content / (PINNED_SHEET_REMS * rem)).floor() as usize)
            .clamp(1, 3)
            .min(close.drawings.len().max(1));
        let sheet_width = ((content - (columns - 1) as f32 * margin) / columns as f32 - 1.).floor();
        let drawings = div()
            .w(px(content))
            .flex()
            .flex_wrap()
            .gap(crate::theme::GAP_SECTION)
            .children(close.drawings.iter().enumerate().map(|(n, drawing)| {
                self.drawing_panel(
                    &format!("Sheet {} of {}", n + 1, close.drawings.len()),
                    drawing,
                    sheet_width,
                    rem,
                )
            }));
        let keep_page = div()
            .w(px(content))
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_BLOCK)
            .p(crate::theme::CARD_PAD)
            .rounded(crate::theme::RADIUS_CARD)
            .border_l_2()
            .border_color(rgb(crate::theme::ACCENT))
            .bg(rgb(crate::theme::SURFACE_STAGE))
            .child(div().w(px(content - 2. * rem)).text_xl().child(words(
                "keep-page",
                "Keep today’s page. Write the date and page number on it, then record it so it \
                 waits here for you next time.",
            )));
        let columns = if content >= 50. * rem {
            3.
        } else if content >= 30. * rem {
            2.
        } else {
            1.
        };
        // A pixel to spare, so rounding never pushes the last card of a row onto the next.
        let card_width = ((content - (columns - 1.) * rem) / columns - 1.).floor();
        let cards = div()
            .w(px(content))
            .flex()
            .flex_wrap()
            .gap(crate::theme::GAP_SECTION)
            .children(
                self.next_steps()
                    .into_iter()
                    .filter(|s| Some(s.lesson) != self.pinup_next_lesson())
                    .enumerate()
                    .map(|(n, step)| {
                        let inner = card_width - 2. * rem - 2.;
                        let opens = step.lesson;
                        let name = format!("{}: {}", step.eyebrow, step.title);
                        self.presentation
                            .keys
                            .control(("next-step", n), name)
                            .when_some(step.body.clone(), |el, body| el.aria_description(body))
                            .cursor_pointer()
                            .w(px(card_width))
                            .flex()
                            .flex_col()
                            .gap(crate::theme::GAP_ROW)
                            .p(crate::theme::CARD_PAD)
                            .rounded(crate::theme::RADIUS_CARD)
                            .border_1()
                            .border_color(rgb(crate::theme::BORDER))
                            .bg(rgb(crate::theme::SURFACE))
                            .hover(|el| el.bg(rgb(crate::theme::HOVER_CONTROL)))
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.open_next_step(opens, cx)),
                            )
                            .child(
                                div()
                                    .w(px(inner))
                                    .text_sm()
                                    .text_color(rgb(crate::theme::ACCENT))
                                    .child(step.eyebrow),
                            )
                            .child(
                                div()
                                    .w(px(inner))
                                    .text_lg()
                                    .font_weight(FontWeight::BOLD)
                                    .child(step.title),
                            )
                            .when_some(step.body, |el, body| {
                                el.child(div().w(px(inner)).text_sm().child(body))
                            })
                    }),
            );
        div()
            .id("lesson-close")
            .when(!whole_page, |el| {
                el.flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
            })
            .child(
                div()
                    .mx_auto()
                    .my(crate::theme::GAP_SECTION)
                    .w(column - px(2. * margin))
                    .map(crate::theme::sheet)
                    .px(crate::theme::CARD_PAD)
                    .py(crate::theme::STAGE_PAD_Y)
                    .flex()
                    .flex_col()
                    .gap(crate::theme::GAP_SECTION)
                    // Announced when the close opens, so the learner hears that the lesson ended.
                    .child(
                        status("lesson-complete", self.session_outcome())
                            .text_sm()
                            .text_color(rgb(crate::theme::ACCENT)),
                    )
                    .child(
                        heading("close-title", 1, lesson.title.clone())
                            .w(px(content))
                            .font_family(crate::theme::DISPLAY_FAMILY)
                            .text_size(crate::theme::LESSON_TITLE_SIZE),
                    )
                    .when(!skills.is_empty(), |el| el.child(words("skill-line", skill_line)))
                    .when_some(self.pinup_next_lesson(), |el, index| {
                        el.child(heading("next-heading", 2, format!("Next study · {}", self.pack.lessons[index].title))
                            .font_family(crate::theme::DISPLAY_FAMILY).text_xl())
                            .child(words("close-next-prompt", crate::player::lesson_step_for(&self.pack.lessons[index], 0, self.presentation.left_handed()).headline.to_owned()))
                    })
                    .child(div().flex().child(self.button_face("close-continue", self.pinup_next_label(), true)
                        .on_click(cx.listener(|this, _, _, cx| this.continue_from_pinup(cx)))))
                    .when_some(close.sheet_status(), |el, message| el.child(status("close-status", message.to_owned())))
                    .when(close.sheet_status().is_none() && !close.drawings.is_empty(), |el| {
                        el.child(heading("pin-up-heading", 2, format!("Your session pin-up · {} saved", close.drawings.len())).font_family(crate::theme::DISPLAY_FAMILY).text_xl()).child(drawings)
                    })
                    .when(close.sheet_status().is_none() && close.drawings.is_empty(), |el| {
                        el.child(keep_page)
                    })
                    .child(div().flex().child(self.button_face("other-studies",
                        if close.alternatives_open { "Hide other studies" } else { "Explore other studies" }, false)
                        .aria_expanded(close.alternatives_open)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.desk.close.alternatives_open = !this.desk.close.alternatives_open;
                            cx.notify();
                        }))))
                    .when(close.alternatives_open, |el| el
                        .child(cards)
                        .when(self.stage < lesson.steps.len(), |p| p.child(words("close-return", "The Desk offers another try from memory in one, three or seven days.")))
                        .when_some(self.upcoming_lesson(), |p, hint| p.child(words("upcoming-lesson", hint)))),
            )
            .into_any_element()
    }

    pub(in crate::player) fn pinup_reading_view(&self) -> anyhow::Result<(String, String)> {
        use crate::printing::escape_html as html;
        let title = format!("Your session pin-up · {}", self.lesson().title);
        let mut body = format!(
            "<h1>{}</h1><p>{}.</p>",
            html(&title),
            self.session_outcome()
        );
        if let Some(index) = self.pinup_next_lesson() {
            body.push_str(&format!(
                "<h2>Next study · {}</h2><p>{}</p>",
                html(&self.pack.lessons[index].title),
                html(
                    crate::player::lesson_step_for(
                        &self.pack.lessons[index],
                        0,
                        self.presentation.left_handed()
                    )
                    .headline
                )
            ));
        }
        body.push_str(&format!("<p>{}</p>", self.pinup_next_label()));
        let close = &self.desk.close;
        let sheets = if let Some(message) = close.sheet_status() {
            body.push_str(&format!("<p>{}</p>", html(message)));
            &[][..]
        } else {
            if close.drawings.is_empty() {
                body.push_str("<p>Record a drawing to pin your page here.</p>");
            }
            close.drawings.as_slice()
        };
        for (n, sheet) in sheets.iter().enumerate() {
            let a = &sheet.attempt;
            body.push_str(&format!(
                "<h2>Sheet {} of {}</h2><p>{}</p>",
                n + 1,
                self.desk.close.drawings.len(),
                html(&when(a.captured_at_ms))
            ));
            if let Some(page) = &a.paper_page {
                body.push_str(&format!("<p>Notebook page {}</p>", html(page)));
            }
            if let Some(image) = &sheet.image {
                body.push_str(&crate::player::accessibility::reading_image(
                    image,
                    &format!("Sheet {}", n + 1),
                )?);
            }
            if !a.judgment.observation.is_empty() {
                body.push_str(&format!("<p>{}</p>", html(&a.judgment.observation)));
            }
        }
        if !self.desk.close.alternatives_open {
            body.push_str("<p>Explore other studies.</p>");
            return Ok((title, body));
        }
        body.push_str("<h2>Other studies</h2><ul>");
        if let Some(hint) = self.upcoming_lesson() {
            body.push_str(&format!("<li>{}</li>", html(&hint)));
        }
        for route in self
            .next_steps()
            .into_iter()
            .filter(|s| Some(s.lesson) != self.pinup_next_lesson())
        {
            body.push_str(&format!(
                "<li>{} · {}</li>",
                html(&route.eyebrow),
                html(&route.title)
            ));
        }
        body.push_str("</ul>");
        Ok((title, body))
    }

    /// The close's footer: record another drawing, or go back to the last step.
    pub(in crate::player) fn close_footer(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .gap(crate::theme::GAP_ROW)
            .items_center()
            .justify_end()
            .border_t_1()
            .border_color(rgb(crate::theme::BORDER))
            .px(crate::theme::GUTTER)
            .py(crate::theme::BAND_PAD_Y)
            .child(
                self.presentation
                    .keys
                    .control("record-drawing", "Record drawing")
                    .px(crate::theme::CONTROL_PAD_X)
                    .py(crate::theme::CONTROL_PAD_Y)
                    .border_1()
                    .border_color(rgb(crate::theme::BORDER))
                    .rounded(crate::theme::RADIUS_CONTROL)
                    .cursor_pointer()
                    .text_sm()
                    .on_click(cx.listener(|this, _, window, cx| this.open_capture(window, cx)))
                    .child("Record drawing"),
            )
            .child(self.key_button(
                "step-back",
                "Back",
                Some("←"),
                crate::player::Command::Back,
                false,
                cx,
            ))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{Direction, directions, session_attempts, workshop_prefix};
    use chrono::{DateTime, NaiveDate};
    use studio_curriculum::Pack;
    use studio_library::{Attempt, Judgment, JudgmentSource, Outcome, PracticeMode, Uuid};

    fn attempt(lesson: &str, at_ms: i64) -> Attempt {
        Attempt {
            practice_only: None,
            id: Uuid::new_v4(),
            captured_at_ms: at_ms,
            lesson_id: lesson.into(),
            version: 1,
            exercise_id: "first-draft".into(),
            criterion_id: "opening-landmarks".into(),
            criterion_prompt: "Point to the top.".into(),
            skill_id: "negative-space".into(),
            mode: PracticeMode::Guided,
            caption: String::new(),
            paper_page: Some("4".into()),
            project_id: None,
            media: None,
            judgment: Judgment {
                source: JudgmentSource::SelfReview,
                outcome: Outcome::Unreviewed,
                observation: String::new(),
            },
        }
    }

    fn utc_day(ms: i64) -> Option<NaiveDate> {
        DateTime::from_timestamp_millis(ms).map(|t| t.date_naive())
    }

    const HOUR: i64 = 3_600_000;
    const DAY: i64 = 24 * HOUR;

    #[test]
    fn pending_and_failed_sheet_reads_have_distinct_status_from_a_loaded_empty_wall() {
        let mut close = super::LessonClose::default();
        assert_eq!(close.sheet_status(), None);
        close.loading = true;
        assert_eq!(close.sheet_status(), Some("Finding today’s drawings…"));
        close.loading = false;
        close.error = Some("Could not load your session pin-up.".into());
        assert_eq!(close.sheet_status(), close.error.as_deref());
    }

    #[test]
    fn the_session_is_the_latest_day_of_this_lesson() {
        let monday = 20_000 * DAY;
        let saved = [
            attempt("mug", monday + 9 * HOUR),
            attempt("mug", monday + DAY + 10 * HOUR),
            attempt("marks", monday + DAY + 10 * HOUR + 5),
            attempt("mug", monday + DAY + 11 * HOUR),
            attempt("mug", monday + DAY + 10 * HOUR + 30),
        ];
        let ends = session_attempts(&saved, "mug", utc_day);
        assert_eq!(ends.len(), 3);
        assert_eq!(
            ends[0].id, saved[1].id,
            "first of the latest day, not of all time"
        );
        assert_eq!(ends[1].id, saved[4].id, "the middle drawing stays pinned");
        assert_eq!(ends[2].id, saved[3].id, "the latest drawing");
        let one = [attempt("mug", monday)];
        assert_eq!(session_attempts(&one, "mug", utc_day).len(), 1);
        assert!(session_attempts(&saved, "values", utc_day).is_empty());
    }

    #[test]
    fn bundled_closes_offer_distinct_ready_destinations_and_all_four_mug_routes() {
        let pack = Pack::load(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/studio"),
        )
        .unwrap();
        for (i, lesson) in pack.lessons.iter().enumerate() {
            let following = pack
                .lessons
                .iter()
                .enumerate()
                .filter(|(_, l)| l.prerequisites.contains(&lesson.id))
                .map(|(index, _)| index)
                .collect();
            let finished = pack
                .lessons
                .iter()
                .map(|lesson| lesson.id.clone())
                .collect();
            let cards = super::next_cards(&pack, i, following, &finished);
            let ids = cards
                .iter()
                .map(|card| card.lesson)
                .collect::<std::collections::HashSet<_>>();
            assert_eq!(
                cards.len(),
                if lesson.id == "mug" { 4 } else { 3 },
                "{}",
                lesson.id
            );
            assert_eq!(ids.len(), cards.len());
            assert!(!ids.contains(&i));
        }
    }

    #[test]
    fn atlas_recommendation_requires_all_four_projects() {
        let pack = Pack::load(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/studio"),
        )
        .unwrap();
        let i = pack
            .lessons
            .iter()
            .position(|l| l.id == "nature-project")
            .unwrap();
        let atlas = pack
            .lessons
            .iter()
            .position(|l| l.id == "atlas-block")
            .unwrap();
        let mut finished = std::collections::HashSet::from([pack.lessons[i].id.clone()]);
        assert!(
            !super::next_cards(&pack, i, vec![atlas], &finished)
                .iter()
                .any(|c| c.lesson == atlas)
        );
        finished.extend(pack.lessons[atlas].prerequisites.iter().cloned());
        assert_eq!(
            super::next_cards(&pack, i, vec![atlas], &finished)[0].lesson,
            atlas
        );
    }

    #[test]
    fn the_mug_reflection_offers_four_workshops_that_each_open_a_lesson() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/studio");
        let pack = Pack::load(root).unwrap();
        let mug = pack.lesson("mug").unwrap();
        let reflect = mug.steps.iter().find(|s| s.id == "next-study").unwrap();
        let found = directions(&reflect.prompt);
        let names: Vec<_> = found.iter().map(|d| d.workshop.as_str()).collect();
        assert_eq!(
            names,
            [
                "Escher",
                "Interface design",
                "Cartography",
                "Nature journaling"
            ]
        );
        assert_eq!(
            found[2],
            Direction {
                workshop: "Cartography".into(),
                instruction: "Map a fork in a route using the space between its paths.".into(),
            }
        );
        for direction in &found {
            let prefix = workshop_prefix(&direction.workshop).unwrap();
            let opens = pack
                .lessons
                .iter()
                .filter(|l| l.id.starts_with(prefix) && l.prerequisites.contains(&mug.id));
            assert_eq!(
                opens.count(),
                1,
                "{} opens one lesson after the mug",
                direction.workshop
            );
        }
        assert!(directions("Select the finished strip for your portfolio.").is_empty());
    }
}
