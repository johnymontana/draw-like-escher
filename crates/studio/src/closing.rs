//! The lesson close: after a lesson's last step, the learner's own drawings from the session,
//! the skill practised, and next steps that each open a lesson.
use crate::player::Player;
use crate::player::accessibility::{group, heading, picture, status, words};
use crate::theme::rgb;
use chrono::{Datelike, Local, NaiveDate, TimeZone};
use gpui::{prelude::*, *};
use std::path::PathBuf;
use studio_curriculum::{Lesson, StepKind};
use studio_library::Attempt;

/// Widest reading column of the lesson close, in multiples of the base text size.
const CLOSE_MEASURE_REMS: f32 = 66.;
/// Narrowest content width, in multiples of the base text size, at which the session's first
/// and last drawings sit side by side; below it they stack.
const CLOSE_PAIR_MIN_REMS: f32 = 34.;

/// The close of the lesson on show, and the session's drawings read for it.
#[derive(Default)]
pub(super) struct LessonClose {
    open: bool,
    loading: bool,
    /// The first and last drawing of the session, oldest first: none, one or two.
    drawings: Vec<SessionDrawing>,
    error: Option<String>,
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

/// The first and last of `lesson`'s drawings from its latest session, oldest first. A session
/// is the drawings saved on the same day, by `day`, as the most recent one.
fn session_ends<'a>(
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
    let first = mine
        .iter()
        .copied()
        .find(|a| day(a.captured_at_ms) == session)
        .unwrap_or(last);
    if first.id == last.id {
        vec![last]
    } else {
        vec![first, last]
    }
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

/// A next-step card: what to do, and the lesson it opens, or the catalog without one.
struct NextStep {
    eyebrow: String,
    title: String,
    body: Option<String>,
    lesson: Option<usize>,
}

impl Player {
    pub(in crate::player) fn closing(&self) -> bool {
        self.desk.close.open
    }

    pub(in crate::player) fn leave_close(&mut self) {
        self.desk.close.open = false;
    }

    /// Show the close of the current lesson and read the session's drawings for it.
    pub(in crate::player) fn open_close(&mut self, cx: &mut Context<Self>) {
        self.desk.close.open = true;
        self.checkpoint(cx);
        self.desk.close.drawings.clear();
        self.desk.close.error = None;
        self.scroll.set_offset(Default::default());
        self.load_close(cx);
        if self.stage < self.lesson().steps.len()
            && let Some(library) = self.desk.library.clone()
        {
            let practice = studio_library::suggestions::ReturnPractice {
                lesson: self.lesson().id.clone(),
                exercise: self.lesson().transfer.id.clone(),
                finished_day: Local::now().date_naive().num_days_from_ce(),
            };
            cx.spawn(async move |this, cx| {
                let result = library.finish_for_return(practice).await;
                let _ = this.update(cx, |this, cx| {
                    match result {
                        Ok(()) if this.rooms.room == crate::player::shell::Room::Desk => {
                            this.refresh_home(cx)
                        }
                        Err(error) => {
                            this.tool_error = Some(format!(
                                "Could not keep the return practice. {}",
                                crate::trouble::plain(&error)
                            ))
                        }
                        _ => {}
                    }
                    cx.notify();
                });
            })
            .detach();
        }
    }

    pub(in crate::player) fn load_close(&mut self, cx: &mut Context<Self>) {
        let Some(library) = self.desk.library.clone() else {
            return;
        };
        let lesson = self.lesson().id.clone();
        self.desk.close.loading = true;
        cx.spawn(async move |this, cx| {
            let result: anyhow::Result<Vec<SessionDrawing>> = async {
                let attempts = library.portfolio().await?;
                let mut drawings = vec![];
                for attempt in session_ends(&attempts, &lesson, local_day) {
                    let image = match attempt.media.clone() {
                        // Straightened photos line up side by side; others show as taken.
                        Some(media) => library.display_path(media).await.ok(),
                        None => None,
                    };
                    drawings.push(SessionDrawing {
                        attempt: attempt.clone(),
                        image,
                    });
                }
                Ok(drawings)
            }
            .await;
            let _ = this.update(cx, |this, cx| {
                // A late answer for a lesson the learner has since left is not this close's.
                if this.lesson().id != lesson {
                    return;
                }
                let close = &mut this.desk.close;
                close.loading = false;
                match result {
                    Ok(drawings) => {
                        close.drawings = drawings;
                        close.error = None;
                    }
                    Err(error) => {
                        close.drawings.clear();
                        close.error = Some(format!(
                            "Could not read your drawings. {}",
                            crate::trouble::plain(&error)
                        ));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// The workshop directions of the lesson's reflection steps, each opening the workshop's
    /// next lesson, then every other lesson that builds on this one.
    fn next_steps(&self) -> Vec<NextStep> {
        let lesson = self.lesson();
        let mut following = self.next_lessons(self.lesson);
        let mut steps = Vec::new();
        for step in lesson
            .steps
            .iter()
            .filter(|s| s.kind == StepKind::Reflection)
        {
            for direction in directions(&step.prompt) {
                let opens = workshop_prefix(&direction.workshop).and_then(|prefix| {
                    let at = following
                        .iter()
                        .position(|&i| self.pack.lessons[i].id.starts_with(prefix))?;
                    Some(following.remove(at))
                });
                steps.push(NextStep {
                    eyebrow: direction.workshop,
                    title: direction.instruction,
                    body: opens.map(|i| format!("Opens “{}”", self.pack.lessons[i].title)),
                    lesson: opens,
                });
            }
        }
        for index in following {
            steps.push(NextStep {
                eyebrow: "Next lesson".into(),
                title: self.pack.lessons[index].title.clone(),
                body: None,
                lesson: Some(index),
            });
        }
        if steps.is_empty() {
            steps.push(NextStep {
                eyebrow: "Next lesson".into(),
                title: "Choose any lesson".into(),
                body: Some("Opens the lesson list".into()),
                lesson: None,
            });
        }
        steps
    }

    fn open_next_step(&mut self, lesson: Option<usize>, cx: &mut Context<Self>) {
        let Some(index) = lesson else {
            return self.show_browser(cx);
        };
        self.lesson = index;
        self.go_to(0);
        self.refocus = true;
        self.checkpoint(cx);
        cx.notify();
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
                .h_48()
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
                .h_48()
                .flex()
                .flex_col()
                .justify_center()
                .items_center()
                .gap(crate::theme::GAP_TIGHT)
                .border_1()
                .border_dashed()
                .border_color(rgb(crate::theme::BORDER))
                .child(words("on-paper-label", "On paper"))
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
        let skill_line = match skills.as_slice() {
            [one] => format!("Skill practised · {one}"),
            [rest @ .., last] => format!("Skills practised · {} and {last}", rest.join(", ")),
            [] => "Lesson practised".into(),
        };
        let close = &self.desk.close;
        // Two drawings sit side by side when each still has a readable width.
        let paired = content >= CLOSE_PAIR_MIN_REMS * rem;
        let panel_width = if paired {
            (content - rem) / 2.
        } else {
            content
        };
        let drawings = div()
            .w(px(content))
            .flex()
            .gap(crate::theme::GAP_SECTION)
            .when(!paired, |row| row.flex_col())
            .children(close.drawings.iter().enumerate().map(|(n, drawing)| {
                let label = match (close.drawings.len(), n) {
                    (1, _) => "Your drawing",
                    (_, 0) => "First drawing",
                    _ => "Latest drawing",
                };
                self.drawing_panel(label, drawing, panel_width, rem)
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
            )))
            .child(
                div().flex().child(
                    self.presentation
                        .keys
                        .control("close-record", "Record drawing")
                        .cursor_pointer()
                        .px(crate::theme::CONTROL_PAD_X)
                        .py(crate::theme::CONTROL_PAD_Y)
                        .rounded(crate::theme::RADIUS_CONTROL)
                        .border_1()
                        .border_color(rgb(crate::theme::BORDER))
                        .bg(rgb(crate::theme::SURFACE))
                        .text_sm()
                        .child("Record drawing")
                        .on_click(cx.listener(|this, _, window, cx| this.open_capture(window, cx))),
                ),
            );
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
            .children(self.next_steps().into_iter().enumerate().map(|(n, step)| {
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
                    .on_click(cx.listener(move |this, _, _, cx| this.open_next_step(opens, cx)))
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
            }));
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
                        status("lesson-complete", "Lesson complete")
                            .text_sm()
                            .text_color(rgb(crate::theme::ACCENT)),
                    )
                    .child(
                        heading("close-title", 1, lesson.title.clone())
                            .w(px(content))
                            .font_family(crate::theme::DISPLAY_FAMILY)
                            .text_size(crate::theme::LESSON_TITLE_SIZE),
                    )
                    .child(
                        div()
                            .w(px(content))
                            .text_xl()
                            .child(words("skill-line", skill_line)),
                    )
                    .when(close.loading, |el| {
                        el.child(status("close-status", "Finding today’s drawings…"))
                    })
                    .when(self.stage < lesson.steps.len(), |el| el.child(words("close-return", "Come back to the Desk in one, three or seven days to draw this from memory.")))
                    .when_some(close.error.clone().or_else(|| self.tool_error.clone()), |el, error| {
                        el.child(status("close-status", error))
                    })
                    .when(!close.loading && !close.drawings.is_empty(), |el| {
                        el.child(drawings)
                    })
                    .when(!close.loading && close.drawings.is_empty(), |el| {
                        el.child(keep_page)
                    })
                    .child(
                        heading("next-heading", 2, "Choose what to draw next")
                            .pt(crate::theme::SECTION_SPACE_SMALL)
                            .font_weight(FontWeight::BOLD)
                            .text_size(crate::theme::STEP_HEADLINE_SIZE),
                    )
                    .child(cards),
            )
            .into_any_element()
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
    use super::{Direction, directions, session_ends, workshop_prefix};
    use chrono::{DateTime, NaiveDate};
    use studio_curriculum::Pack;
    use studio_library::{Attempt, Judgment, JudgmentSource, Outcome, PracticeMode, Uuid};

    fn attempt(lesson: &str, at_ms: i64) -> Attempt {
        Attempt {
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
    fn the_session_is_the_latest_day_of_this_lesson() {
        let monday = 20_000 * DAY;
        let saved = [
            attempt("mug", monday + 9 * HOUR),
            attempt("mug", monday + DAY + 10 * HOUR),
            attempt("marks", monday + DAY + 10 * HOUR + 5),
            attempt("mug", monday + DAY + 11 * HOUR),
            attempt("mug", monday + DAY + 10 * HOUR + 30),
        ];
        let ends = session_ends(&saved, "mug", utc_day);
        assert_eq!(ends.len(), 2);
        assert_eq!(
            ends[0].id, saved[1].id,
            "first of the latest day, not of all time"
        );
        assert_eq!(ends[1].id, saved[3].id, "the latest drawing");
        let one = [attempt("mug", monday)];
        assert_eq!(session_ends(&one, "mug", utc_day).len(), 1);
        assert!(session_ends(&saved, "values", utc_day).is_empty());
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
