use super::Player;
use super::accessibility::{StudioControl, group, heading, max_offset, revealed, words};
use crate::theme::rgb;
use gpui::{prelude::*, *};
use gpui_component::input::{Input, InputEvent, InputState};
use std::{cell::Cell, collections::HashSet, rc::Rc, time::Duration};
use studio_curriculum::StepKind;

pub(super) fn finished_lessons(
    pack: &studio_curriculum::Pack,
    finishes: Vec<studio_library::suggestions::ReturnPractice>,
) -> HashSet<String> {
    finishes
        .into_iter()
        .filter(|item| {
            pack.lesson(&item.lesson)
                .is_some_and(|l| l.transfer.id == item.exercise)
        })
        .map(|item| item.lesson)
        .collect()
}

pub(super) fn ready(lesson: &studio_curriculum::Lesson, finished: &HashSet<String>) -> bool {
    lesson.prerequisites.iter().all(|id| finished.contains(id))
}

pub(super) fn next_guided(
    pack: &studio_curriculum::Pack,
    finished: &HashSet<String>,
) -> Option<usize> {
    pack.catalogue_order().into_iter().find(|&index| {
        let lesson = &pack.lessons[index];
        !finished.contains(&lesson.id) && ready(lesson, finished)
    })
}

/// A suggested guided pass can start in the lesson whose independent pin-up is open.
fn resume_selection(current: usize, selected: usize, pinup_suggestion: Option<usize>) -> bool {
    current == selected && pinup_suggestion != Some(selected)
}

#[derive(Clone, Copy)]
enum Launch {
    Continue,
    Restart,
    Independent,
}

#[derive(Default)]
struct LessonProgress {
    finished: bool,
    last_drawn: Option<i64>,
    // The strongest evidence attached to this particular lesson.
    evidence: Option<&'static str>,
}

#[derive(Default)]
struct CatalogueProgress {
    lessons: Vec<LessonProgress>,
    suggested: Option<usize>,
}

impl CatalogueProgress {
    fn from_library(
        pack: &studio_curriculum::Pack,
        finishes: Vec<studio_library::suggestions::ReturnPractice>,
        drawings: Vec<studio_library::Attempt>,
        skills: Vec<studio_library::SkillEvidence>,
    ) -> Self {
        let mut lessons: Vec<_> = pack
            .lessons
            .iter()
            .map(|_| LessonProgress::default())
            .collect();
        let finished = finished_lessons(pack, finishes);
        for (index, lesson) in pack.lessons.iter().enumerate() {
            lessons[index].finished = finished.contains(&lesson.id);
        }
        for a in drawings {
            if let Some(index) = crate::saved_work::lesson_index(pack, &a) {
                let last = &mut lessons[index].last_drawn;
                *last = Some(last.map_or(a.captured_at_ms, |old| old.max(a.captured_at_ms)));
            }
        }
        // Apply stronger levels last across all skills. The library decides which attempts qualify.
        for (label, level) in [
            ("Practiced", 0),
            ("Used independently", 1),
            ("Used across projects", 2),
        ] {
            for skill in &skills {
                let attempts = match level {
                    0 => &skill.practiced,
                    1 => &skill.independent,
                    _ => &skill.across_projects,
                };
                for a in attempts {
                    if let Some(index) = crate::saved_work::lesson_index(pack, a) {
                        lessons[index].evidence = Some(label);
                    }
                }
            }
        }
        let suggested = next_guided(pack, &finished);
        Self { lessons, suggested }
    }

    fn summary(&self, index: usize) -> String {
        let Some(progress) = self.lessons.get(index) else {
            return String::new();
        };
        let mut info = vec![];
        if progress.finished {
            info.push("Guided lesson finished".into());
        }
        if let Some(ms) = progress
            .last_drawn
            .and_then(chrono::DateTime::from_timestamp_millis)
        {
            info.push(format!(
                "Last drawn {}",
                ms.with_timezone(&chrono::Local).format("%-d %b %Y")
            ));
        }
        if let Some(level) = progress.evidence {
            info.push(level.into());
        }
        info.join(" · ")
    }
}

fn lesson_time(lesson: &studio_curriculum::Lesson) -> Option<String> {
    let total: Duration = (0..lesson.steps.len())
        .filter_map(|n| super::clock::authored_time(lesson, n))
        .sum();
    (!total.is_zero()).then(|| format!("{} of timed practice", super::clock::duration_words(total)))
}

pub(super) struct Browser {
    pub selected: usize,
    guide: Option<usize>,
    question: Option<Entity<InputState>>,
    question_events: Option<Subscription>,
    no_hint: bool,
    help_from_lesson: bool,
    choosing_problem: bool,
    progress: CatalogueProgress,
    progress_error: Option<String>,
    pub scroll: ScrollHandle,
    /// The whole catalogue, header to key hint, when it scrolls as one page at large text.
    page: ScrollHandle,
    trail: Vec<(usize, Option<usize>)>,
    source: Option<usize>,
    /// The lessons listed, in catalogue order: by topic, then in the pack's order.
    entries: Vec<usize>,
    /// Set when the selection changes, so the next frame scrolls it into view.
    reveal: Rc<Cell<bool>>,
}

impl Browser {
    pub(super) fn drawing_help_open(&self) -> bool {
        self.guide.is_some()
    }

    pub(super) fn page_scroll(&self) -> &ScrollHandle {
        &self.page
    }

    pub fn new(selected: usize, entries: Vec<usize>) -> Self {
        Self {
            selected,
            guide: None,
            question: None,
            question_events: None,
            no_hint: false,
            help_from_lesson: false,
            choosing_problem: false,
            progress: CatalogueProgress::default(),
            progress_error: None,
            scroll: ScrollHandle::new(),
            page: ScrollHandle::new(),
            trail: Vec::new(),
            source: None,
            entries,
            reveal: Rc::default(),
        }
    }
}

/// The catalog as the reading view shows it: `title`, the `listed` lessons under their topic
/// headings with `selected` marked, then the selected lesson's transcript.
/// Where the catalogue's reading view opens: the selected lesson, as the catalogue shows it,
/// with the list of lessons above it for anyone who scrolls up.
pub(super) const SELECTED_LESSON: &str = "selected-lesson";

fn catalog_transcript(
    pack: &studio_curriculum::Pack,
    listed: &[usize],
    selected: usize,
    title: &str,
    progress: &CatalogueProgress,
    launch: &str,
    left_hand: bool,
) -> anyhow::Result<String> {
    use crate::printing::escape_html as html;
    let lesson = &pack.lessons[selected];
    let summary = progress.summary(selected);
    let mut details = vec![format!("Enter · {launch}")];
    if let Some(time) = lesson_time(lesson) {
        details.push(time);
    }
    if !summary.is_empty() {
        details.push(summary);
    }
    if let Some(index) = progress.suggested {
        details.push(format!("Suggested next: {}", pack.lessons[index].title));
    }
    let transcript = super::accessibility::lesson_body(lesson, 0, false, 2, left_hand)?;
    let details = details
        .into_iter()
        .map(|detail| format!("<p>{}</p>", html(&detail)))
        .collect::<String>();
    Ok(format!(
        "<h1>{}</h1><p>The selected lesson is <a href=\"#{SELECTED_LESSON}\">{}</a>. Up and Down choose a lesson, and Enter opens it.</p><nav aria-label=\"Lessons by topic\">{}</nav><article id=\"{SELECTED_LESSON}\" tabindex=\"-1\" aria-label=\"Selected lesson\">{details}{transcript}</article>",
        html(title),
        html(&lesson.title),
        crate::printing::lessons_by_topic(pack, listed, Some(selected), 2),
    ))
}

/// An invisible overlay that scrolls `scroll` to show its parent, which must be `relative`,
/// once after `reveal` is set: arrow keys move the selection, not focus, so focus does not
/// scroll the list.
fn reveal_when(
    reveal: Rc<Cell<bool>>,
    scroll: ScrollHandle,
    page: Option<ScrollHandle>,
) -> impl IntoElement {
    canvas(
        move |bounds, window, _| {
            if !reveal.take() {
                return;
            }
            // In the stacked layout the selected row and the list containing it
            // have independent scroll positions. Reveal the list on the page too.
            if let Some(page) = &page
                && let Some(offset) = revealed(
                    page.bounds(),
                    scroll.bounds(),
                    page.offset(),
                    max_offset(page),
                )
            {
                page.set_offset(offset);
                window.on_next_frame(|window, _| window.refresh());
            }
            if let Some(offset) = revealed(
                scroll.bounds(),
                bounds,
                scroll.offset(),
                max_offset(&scroll),
            ) {
                scroll.set_offset(offset);
                window.on_next_frame(|window, _| window.refresh());
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// Catalog commands reached through the actions in `crate::keymap` and the catalog buttons.
#[derive(Clone, Copy)]
pub(super) enum CatalogCommand {
    Previous,
    Next,
    Open,
    Independent,
    Prerequisite(usize),
    WorkedExample,
    Back,
    Close,
}

fn paper_exercise(
    lesson: &studio_curriculum::Lesson,
    step: &studio_curriculum::Step,
    title: &str,
    left: bool,
) -> Div {
    let reference = step.asset.as_deref().and_then(|id| lesson.asset(id));
    div()
        .flex()
        .flex_col()
        .gap(crate::theme::GAP_BLOCK)
        .child(heading("help-paper-task", 3, title.to_owned()).font_weight(FontWeight::BOLD))
        .child(words(
            "help-paper-instruction",
            lesson.oriented_text(&step.prompt, left).to_owned(),
        ))
        .when_some(reference, |card, asset| {
            card.child(
                img(crate::handedness::raster(
                    asset.file.clone(),
                    asset.reflects(left),
                ))
                .w_full()
                .max_h(crate::theme::BENCH_PLATE_HEIGHT)
                .object_fit(ObjectFit::Contain),
            )
            .child(div().text_sm().child(words(
                "help-paper-reference",
                asset.description_for(left).to_owned(),
            )))
        })
}

impl Player {
    pub(super) fn show_browser(&mut self, cx: &mut Context<Self>) {
        self.discard_easel_tool();
        if self.browser.is_none() && self.desk.screen.is_none() {
            self.presentation.catalog_origin = self.presentation.keys.opener(&self.focus);
        }
        self.quiet = false;
        self.across_desk = false;
        self.refocus = true;
        self.rooms.room = super::shell::Room::Easel;
        let selected = if self.closing() {
            self.pinup_next_lesson().unwrap_or(self.lesson)
        } else {
            self.lesson
        };
        self.browser = Some(Browser::new(selected, self.pack.catalogue_order()));
        self.select_catalog(selected, cx);
        self.load_catalogue_progress(cx);
    }

    pub(super) fn load_catalogue_progress(&mut self, cx: &mut Context<Self>) {
        let Some(library) = self.desk.library.clone() else {
            return;
        };
        let Some(browser) = &self.browser else {
            return;
        };
        let scope = browser.reveal.clone();
        let excluded = crate::saved_work::practice_only(&self.pack);
        cx.spawn(async move |this, cx| {
            let result = async {
                Ok::<_, anyhow::Error>((
                    library.guided_finishes().await?,
                    library.portfolio().await?,
                    library.progress_excluding(excluded).await?,
                ))
            }
            .await;
            let _ = this.update(cx, |this, cx| {
                let Some(browser) = &mut this.browser else {
                    return;
                };
                if Rc::ptr_eq(&scope, &browser.reveal) {
                    match result {
                        Ok((finished, drawn, skills)) => {
                            browser.progress =
                                CatalogueProgress::from_library(&this.pack, finished, drawn, skills)
                        }
                        Err(error) => {
                            browser.progress_error = Some(format!(
                                "Could not read your lesson history. {}",
                                crate::trouble::plain(&error)
                            ))
                        }
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn select_catalog(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(browser) = &mut self.browser {
            browser.selected = index;
            browser.reveal.set(true);
        }
        cx.notify();
    }

    fn resume_catalog_selection(&self, selected: usize) -> bool {
        let next = self.closing().then(|| self.pinup_next_lesson()).flatten();
        resume_selection(self.lesson, selected, next)
    }

    fn launch_label(&self, selected: usize) -> String {
        if selected == self.lesson {
            if self.closing() {
                return if self.resume_catalog_selection(selected) {
                    "View session pin-up"
                } else {
                    "Start guided lesson"
                }
                .into();
            }
            if self.stage >= self.lesson().steps.len() {
                return "Resume independent drawing".into();
            }
            if self.stage > 0 {
                return format!("Resume at step {}", self.stage + 1);
            }
        } else if self
            .browser
            .as_ref()
            .and_then(|b| b.progress.lessons.get(selected))
            .is_some_and(|p| p.finished)
        {
            return "Start lesson again".into();
        }
        "Start lesson".into()
    }

    fn catalog_alternatives(&self, selected: usize) -> (bool, bool, bool) {
        let current = selected == self.lesson;
        let closing = current && self.closing();
        let lesson = &self.pack.lessons[selected];
        let restart = self.resume_catalog_selection(selected) && (self.stage > 0 || closing);
        let independent = !current || self.stage < lesson.steps.len() || closing;
        let example = lesson
            .steps
            .iter()
            .position(|step| step.kind == StepKind::Example)
            .is_some_and(|stage| stage != 0 && (!current || stage != self.stage || closing));
        (restart, independent, example)
    }

    fn catalog_launch(&self, selected: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let label = self.launch_label(selected);
        self.catalog_button("open", label.clone(), true)
            .aria_label(format!("{} · {}", label, self.pack.lessons[selected].title))
            .on_click(cx.listener(|this, _, _, cx| this.open_catalog_lesson(Launch::Continue, cx)))
    }

    fn open_catalog_lesson(&mut self, launch: Launch, cx: &mut Context<Self>) {
        let Some(browser) = self.browser.take() else {
            return;
        };
        let resume =
            matches!(launch, Launch::Continue) && self.resume_catalog_selection(browser.selected);
        self.lesson = browser.selected;
        if !resume {
            self.go_to(if matches!(launch, Launch::Independent) {
                self.lesson().steps.len()
            } else {
                0
            });
        }
        self.refocus = true;
        self.checkpoint(cx);
        cx.notify();
    }

    pub(super) fn next_lessons(&self, source: usize) -> Vec<usize> {
        let origin = &self.pack.lessons[source].id;
        self.pack
            .lessons
            .iter()
            .enumerate()
            .filter(|(_, item)| item.prerequisites.contains(origin))
            .map(|(index, _)| index)
            .collect()
    }

    fn change_catalog_scope(
        &mut self,
        selected: usize,
        source: Option<usize>,
        cx: &mut Context<Self>,
    ) {
        let mut entries = self.pack.catalogue_order();
        if let Some(index) = source {
            let next = self.next_lessons(index);
            entries.retain(|lesson| next.contains(lesson));
        }
        if let Some(browser) = &mut self.browser {
            browser.entries = entries;
            browser.source = source;
        }
        self.select_catalog(selected, cx);
    }

    pub(super) fn show_next_lessons(&mut self, cx: &mut Context<Self>) {
        if self.browser.is_none() {
            self.show_browser(cx);
        }
        let browser = self.browser.as_ref().unwrap();
        let origin = browser.selected;
        let previous = (origin, browser.source);
        let next = self.next_lessons(origin);
        let first = self
            .pack
            .catalogue_order()
            .into_iter()
            .find(|i| next.contains(i));
        if let Some(first) = first {
            self.browser.as_mut().unwrap().trail.push(previous);
            self.change_catalog_scope(first, Some(origin), cx);
        }
    }

    fn open_reference_exercise(&mut self, cx: &mut Context<Self>) {
        let selected = self.browser.as_ref().unwrap().selected;
        let Some(stage) = self.pack.lessons[selected]
            .steps
            .iter()
            .position(|step| step.kind == StepKind::Example)
        else {
            return;
        };
        self.refocus = true;
        self.browser = None;
        self.lesson = selected;
        self.go_to(stage);
        self.checkpoint(cx);
        cx.notify();
    }

    fn follow_prerequisite(&mut self, prerequisite: usize, cx: &mut Context<Self>) {
        let Some(browser) = self.browser.as_mut() else {
            return;
        };
        let origin = browser.selected;
        let Some(id) = self.pack.lessons[origin].prerequisites.get(prerequisite) else {
            return;
        };
        if let Some(index) = self.pack.lessons.iter().position(|lesson| &lesson.id == id) {
            browser.trail.push((origin, browser.source));
            self.change_catalog_scope(index, None, cx);
        }
    }

    pub(super) fn catalog_command(&mut self, command: CatalogCommand, cx: &mut Context<Self>) {
        let browser = self.browser.as_ref().unwrap();
        if let Some(index) = browser.guide {
            let count = self.pack.troubleshooting().count();
            match command {
                CatalogCommand::Close | CatalogCommand::Back => self.leave_drawing_help(cx),
                CatalogCommand::Next => self.show_guide(Some((index + 1).min(count - 1)), cx),
                CatalogCommand::Previous => self.show_guide(Some(index.saturating_sub(1)), cx),
                CatalogCommand::Open if !browser.no_hint && !browser.help_from_lesson => {
                    self.start_guide_drill(index, cx)
                }
                _ => {}
            }
            return;
        }
        let row = browser
            .entries
            .iter()
            .position(|&index| index == browser.selected)
            .unwrap_or(0);
        let adjacent = |n: usize| browser.entries[n.min(browser.entries.len() - 1)];
        match command {
            CatalogCommand::Previous => self.select_catalog(adjacent(row.saturating_sub(1)), cx),
            CatalogCommand::Next => self.select_catalog(adjacent(row + 1), cx),
            CatalogCommand::Open => self.open_catalog_lesson(Launch::Continue, cx),
            CatalogCommand::Independent => self.open_catalog_lesson(Launch::Independent, cx),
            CatalogCommand::Prerequisite(index) => self.follow_prerequisite(index, cx),
            CatalogCommand::WorkedExample => self.open_reference_exercise(cx),
            CatalogCommand::Back => {
                if let Some((previous, scope)) = self.browser.as_mut().unwrap().trail.pop() {
                    self.change_catalog_scope(previous, scope, cx);
                }
            }
            CatalogCommand::Close => {
                self.browser = None;
                // Focus goes back to the control that opened the catalog, if it is still shown.
                match self.presentation.catalog_origin.take() {
                    Some(origin) => self.restore_focus = Some(origin),
                    None => self.refocus = true,
                }
                cx.notify();
            }
        }
    }

    /// The catalog's reading view: the list under its topic headings, then the selected lesson.
    /// The catalogue's reading view: its title, its body and the fragment it opens at.
    pub(super) fn catalog_reading_view(&self) -> anyhow::Result<(String, String, String)> {
        let browser = self.browser.as_ref().unwrap();
        if let Some(index) = browser.guide {
            let title = if browser.help_from_lesson {
                "Drawing help"
            } else {
                "Drawing troubleshooting"
            };
            let mut body = format!("<h1>{title}</h1>");
            if browser.help_from_lesson {
                body.push_str("<p>Try the selected exercise on paper. Choose a drawing problem to see other symptoms, or use Up and Down to change the exercise. Return to drawing takes you back to your step. Technique library opens the illustrated glossary, demonstrations and master studies.</p>");
            }
            if browser.no_hint {
                body.push_str(
                    "<p id='no-hint'>No single authored check matched. Choose a symptom below.</p>",
                );
            }
            for (n, (lesson, stage, guide)) in self.pack.troubleshooting().enumerate() {
                let unit = &self.pack.lessons[lesson];
                let step = &unit.steps[stage];
                use crate::printing::escape_html;
                body.push_str(&format!(
                    "<article id='symptom-{n}'><h2>{}</h2><p>{}</p><h3>{}</h3><p>{}</p></article>",
                    escape_html(&guide.symptom),
                    escape_html(&guide.cause),
                    escape_html(&guide.drill),
                    escape_html(unit.oriented_text(&step.prompt, self.presentation.left_handed()))
                ));
            }
            return Ok((
                title.into(),
                body,
                if browser.no_hint {
                    "no-hint".into()
                } else {
                    format!("symptom-{index}")
                },
            ));
        }
        let title = self.catalog_title();
        let selected = browser.selected;
        let mut actions = self.launch_label(selected);
        let (restart, independent, example) = self.catalog_alternatives(selected);
        for (available, label) in [
            (restart, "Restart from step 1"),
            (independent, "I · Independent prompt"),
            (example, "E · Worked example"),
        ] {
            if available {
                actions.push_str(". ");
                actions.push_str(label);
            }
        }
        if self.closing() {
            actions.push_str(". Return to pin-up");
        }
        let body = catalog_transcript(
            &self.pack,
            &browser.entries,
            browser.selected,
            &title,
            &browser.progress,
            &actions,
            self.presentation.left_handed(),
        )?;
        Ok((title, body, SELECTED_LESSON.to_owned()))
    }

    /// "Your lessons", or the lesson whose next lessons are listed.
    fn catalog_title(&self) -> String {
        self.browser
            .as_ref()
            .and_then(|b| b.source)
            .map(|source| format!("From {}", self.pack.lessons[source].title))
            .unwrap_or_else(|| "Your lessons".into())
    }

    fn catalog_button(
        &self,
        id: &'static str,
        label: impl Into<SharedString>,
        primary: bool,
    ) -> Stateful<Div> {
        let label = label.into();
        // A lasting focus handle, so a button reached by Tab scrolls into view when the
        // catalogue scrolls as one page.
        self.presentation
            .keys
            .control(id, label.clone())
            .cursor_pointer()
            .rounded(crate::theme::RADIUS_CONTROL)
            .border_1()
            .px(crate::theme::CONTROL_PAD_X)
            .py(crate::theme::CONTROL_PAD_Y)
            .text_sm()
            .border_color(rgb(if primary {
                crate::theme::PRIMARY
            } else {
                crate::theme::BORDER
            }))
            .bg(rgb(if primary {
                crate::theme::PRIMARY
            } else {
                crate::theme::CONTROL_FILL
            }))
            .text_color(rgb(if primary {
                crate::theme::ON_PRIMARY
            } else {
                crate::theme::ON_CONTROL
            }))
            .hover(|el| el.opacity(0.8))
            .child(label)
    }

    /// One lesson in the list: a radio button that selects it.
    fn catalog_row(&self, index: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let browser = self.browser.as_ref().unwrap();
        let item = &self.pack.lessons[index];
        let active = browser.selected == index;
        let progress = browser.progress.lessons.get(index);
        let state = if progress.is_some_and(|p| p.finished) {
            Some("Finished")
        } else if browser.progress.suggested == Some(index) {
            Some("Suggested next")
        } else if progress.is_some_and(|p| p.last_drawn.is_some()) {
            Some("Started")
        } else {
            None
        };
        // A lasting focus handle, so a press from assistive technology reaches a row
        // scrolled out of the list.
        self.presentation
            .keys
            .control(
                ("lesson", index),
                state.map_or_else(|| item.title.clone(), |s| format!("{} · {s}", item.title)),
            )
            .studio_choice(active)
            .relative()
            .cursor_pointer()
            .px(crate::theme::CATALOG_ROW_PAD_X)
            .py(crate::theme::CATALOG_ROW_PAD_Y)
            .border_b_1()
            .border_color(rgb(crate::theme::BORDER))
            .map(|el| match active {
                true => el.studio_selected(),
                false => el.hover(|el| el.bg(rgb(crate::theme::HOVER_ROW))),
            })
            .on_click(cx.listener(move |this, _, _, cx| this.select_catalog(index, cx)))
            .child(item.title.clone())
            .when_some(state, |row, state| {
                row.child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(state),
                )
            })
    }

    /// The list under topic headings, each topic a named group. The selected lesson scrolls
    /// into view, with its topic heading when it is the topic's first lesson.
    fn catalog_topics(&self, stacked: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let browser = self.browser.as_ref().unwrap();
        let (selected, scroll) = (browser.selected, browser.scroll.clone());
        let reveal = browser.reveal.clone();
        let outer = stacked.then(|| browser.page.clone());
        // A row that takes focus, as a press from assistive technology gives it, scrolls into
        // view inside the list, so a row below the fold can be pressed.
        self.presentation.keys.region(Some(&scroll));
        let mut groups = Vec::new();
        for (n, group_of) in self
            .pack
            .group_by_topic(&browser.entries)
            .into_iter()
            .enumerate()
        {
            let (topic, lessons) = (group_of.topic, group_of.lessons);
            let leads = topic.is_some() && lessons.first() == Some(&selected);
            let mut rows = Vec::new();
            for index in lessons {
                let row = self.catalog_row(index, cx);
                rows.push(match index == selected && !leads {
                    true => row.child(reveal_when(reveal.clone(), scroll.clone(), outer.clone())),
                    false => row,
                });
            }
            groups.push(match topic {
                Some(topic) => group(("topic", n), topic.title.clone())
                    .relative()
                    .child(
                        heading(("topic-heading", n), 2, topic.title.clone())
                            .px(crate::theme::CATALOG_ROW_PAD_X)
                            .pt(crate::theme::GAP_SECTION)
                            .pb(crate::theme::GAP_ROW)
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            // The list sits on the bench, where accent text is not used.
                            .text_color(rgb(crate::theme::TEXT_ON_BENCH))
                            .border_b_1()
                            .border_color(rgb(crate::theme::BORDER)),
                    )
                    .children(rows)
                    .when(leads, |el| {
                        el.child(reveal_when(reveal.clone(), scroll.clone(), outer.clone()))
                    })
                    .into_any_element(),
                None => div().children(rows).into_any_element(),
            });
        }
        self.presentation.keys.region(None);
        groups
    }

    fn stacked_catalog(&self, window: &Window) -> bool {
        self.room_width(window) / f32::from(window.rem_size()) < 41.
    }

    pub(super) fn catalogue_scroll(&self, window: &Window) -> Option<&ScrollHandle> {
        self.browser.as_ref().map(|browser| {
            if browser.guide.is_some() || self.stacked_catalog(window) {
                &browser.page
            } else {
                &browser.scroll
            }
        })
    }

    fn show_guide(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        if let Some(browser) = &mut self.browser {
            browser.guide = index;
            browser.choosing_problem = false;
            browser.no_hint = false;
            if index.is_none() {
                browser.question_events = None;
                browser.question = None;
            }
            browser.page.set_offset(Default::default());
        }
        self.refocus = true;
        cx.notify();
    }

    pub(super) fn open_drawing_help(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.pack.troubleshooting().next().is_none() {
            self.open_techniques(window, cx);
            return;
        }
        self.show_browser(cx);
        if let Some(browser) = &mut self.browser {
            browser.help_from_lesson = true;
        }
        self.open_guide(window, cx);
        self.restore_focus = Some(self.presentation.keys.handle("leave-drawing-help", cx));
    }

    pub(super) fn drawing_help_open(&self) -> bool {
        self.browser
            .as_ref()
            .is_some_and(|browser| browser.guide.is_some())
    }

    pub(super) fn leave_drawing_help(&mut self, cx: &mut Context<Self>) {
        if self
            .browser
            .as_ref()
            .is_some_and(|browser| browser.help_from_lesson)
        {
            self.browser = None;
            self.restore_focus = self.presentation.catalog_origin.take();
            self.refocus = true;
            cx.notify();
        } else {
            self.show_guide(None, cx);
        }
    }

    fn open_guide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if crate::pilot_lookup_enabled() {
            let field = cx.new(|cx| InputState::new(window, cx).placeholder("My cup looks flat"));
            let events = cx.subscribe(&field, |this, _, event, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.find_hint(cx);
                }
            });
            if let Some(browser) = &mut self.browser {
                browser.question = Some(field);
                browser.question_events = Some(events);
            }
        }
        let index = self.browser.as_ref().and_then(|browser| {
            let selected = browser.selected;
            let topic = &self.pack.lessons[selected].topic;
            self.pack
                .troubleshooting()
                .enumerate()
                .min_by_key(|(_, (lesson, _, _))| {
                    if *lesson == selected {
                        0
                    } else if topic.is_some() && &self.pack.lessons[*lesson].topic == topic {
                        1
                    } else {
                        2
                    }
                })
                .map(|(index, _)| index)
        });
        self.show_guide(index, cx);
    }

    fn find_hint(&mut self, cx: &mut Context<Self>) {
        let Some(browser) = &mut self.browser else {
            return;
        };
        let Some(field) = &browser.question else {
            return;
        };
        let matched = self.pack.question_hint(&field.read(cx).value());
        browser.no_hint = matched.is_none();
        self.restore_focus = Some(if let Some(index) = matched {
            browser.guide = Some(index);
            browser.choosing_problem = false;
            self.presentation.keys.handle(
                if browser.help_from_lesson {
                    "choose-problem"
                } else {
                    "open-drill"
                },
                cx,
            )
        } else {
            field.focus_handle(cx)
        });
        cx.notify();
    }

    fn start_guide_drill(&mut self, index: usize, cx: &mut Context<Self>) {
        let target = self
            .pack
            .troubleshooting()
            .nth(index)
            .map(|(lesson, stage, _)| (lesson, stage));
        if let Some((lesson, stage)) = target {
            self.browser = None;
            self.refocus = true;
            self.lesson = lesson;
            self.go_to(stage);
            self.checkpoint(cx);
            cx.notify();
        }
    }

    fn drawing_help(&self, index: usize, browser: &Browser, cx: &mut Context<Self>) -> Div {
        self.presentation.keys.region(Some(&browser.page));
        let guides: Vec<_> = self.pack.troubleshooting().collect();
        let (lesson_index, stage, guide) = guides[index];
        let unit = &self.pack.lessons[lesson_index];
        let step = &unit.steps[stage];
        let choices = guides
            .iter()
            .enumerate()
            .map(|(n, (_, _, entry))| {
                self.presentation
                    .keys
                    .control(("symptom", n), entry.symptom.clone())
                    .studio_choice(index == n && !browser.no_hint)
                    .cursor_pointer()
                    .map(crate::theme::sheet)
                    .px(crate::theme::CONTROL_PAD_X)
                    .py(crate::theme::CONTROL_PAD_Y)
                    .when(index == n && !browser.no_hint, |el| {
                        el.font_weight(FontWeight::BOLD)
                            .border_color(rgb(crate::theme::ACCENT))
                    })
                    .child(entry.symptom.clone())
                    .on_click(cx.listener(move |this, _, _, cx| this.show_guide(Some(n), cx)))
            })
            .collect::<Vec<_>>();
        let panel = div()
            .id("drawing-help")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&browser.page)
            .p(crate::theme::SHEET_PAD)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(crate::theme::GAP_SECTION)
                    .child(
                        heading(
                            "help-title",
                            1,
                            if browser.help_from_lesson {
                                "Drawing help"
                            } else {
                                "Drawing troubleshooting"
                            },
                        )
                        .font_family(crate::theme::DISPLAY_FAMILY)
                        .text_2xl(),
                    )
                    .when(browser.help_from_lesson, |panel| {
                        panel.child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap(crate::theme::GAP_ROW)
                                .child(
                                    self.catalog_button(
                                        "leave-drawing-help",
                                        "Return to drawing",
                                        false,
                                    )
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.leave_drawing_help(cx)),
                                    ),
                                )
                                .child(
                                    self.catalog_button(
                                        "choose-problem",
                                        "Choose a drawing problem",
                                        browser.choosing_problem,
                                    )
                                    .on_click(cx.listener(
                                        |this, _, _, cx| {
                                            if let Some(browser) = &mut this.browser {
                                                browser.choosing_problem =
                                                    !browser.choosing_problem;
                                            }
                                            cx.notify();
                                        },
                                    )),
                                )
                                .child(
                                    self.catalog_button(
                                        "help-techniques",
                                        "Technique library",
                                        false,
                                    )
                                    .on_click(cx.listener(
                                        |this, _, window, cx| this.open_techniques(window, cx),
                                    )),
                                ),
                        )
                    })
                    .when_some(browser.question.as_ref(), |panel, field| {
                        panel.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(crate::theme::GAP_ROW)
                                .child(words("hint-label", "What looks wrong in your drawing?"))
                                .child(
                                    Input::new(field)
                                        .aria_label("What looks wrong in your drawing?"),
                                )
                                .child(
                                    self.catalog_button("find-hint", "Find one check", false)
                                        .self_start()
                                        .on_click(cx.listener(|this, _, _, cx| this.find_hint(cx))),
                                ),
                        )
                    })
                    .when(browser.no_hint, |panel| {
                        panel.child(super::accessibility::status(
                            "unmatched-question",
                            "No single authored check matched. Choose a symptom below.",
                        ))
                    })
                    .when(
                        !browser.help_from_lesson || browser.choosing_problem || browser.no_hint,
                        |panel| {
                            panel.child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap(crate::theme::GAP_ROW)
                                    .children(choices),
                            )
                        },
                    )
                    .when(!browser.no_hint, |panel| {
                        panel.child(
                            div()
                                .map(crate::theme::sheet)
                                .p(crate::theme::SHEET_PAD)
                                .flex()
                                .flex_col()
                                .gap(crate::theme::GAP_BLOCK)
                                .child(heading("symptom-title", 2, guide.symptom.clone()).text_xl())
                                .child(super::accessibility::status(
                                    "likely-cause",
                                    guide.cause.clone(),
                                ))
                                .when(browser.help_from_lesson, |card| {
                                    card.child(paper_exercise(
                                        unit,
                                        step,
                                        &guide.drill,
                                        self.presentation.left_handed(),
                                    ))
                                })
                                .when(!browser.help_from_lesson, |card| {
                                    card.child(
                                        self.presentation
                                            .keys
                                            .control("open-drill", guide.drill.clone())
                                            .self_start()
                                            .cursor_pointer()
                                            .px(crate::theme::CONTROL_PAD_X)
                                            .py(crate::theme::CONTROL_PAD_Y)
                                            .bg(rgb(crate::theme::PRIMARY))
                                            .text_color(rgb(crate::theme::ON_PRIMARY))
                                            .child(guide.drill.clone())
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.start_guide_drill(index, cx)
                                            })),
                                    )
                                }),
                        )
                    })
                    .when(!browser.help_from_lesson, |panel| {
                        panel.child(
                            self.catalog_button("back-to-catalog", "Return to lessons", false)
                                .self_start()
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.leave_drawing_help(cx)),
                                ),
                        )
                    }),
            );
        self.presentation.keys.region(None);
        div().size_full().child(panel)
    }

    pub(super) fn catalog(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let browser = self.browser.as_ref().unwrap();
        if let Some(index) = browser.guide {
            return self.drawing_help(index, browser, cx);
        }
        let selected = browser.selected;
        let lesson = &self.pack.lessons[selected];
        let skills = lesson
            .skills
            .iter()
            .filter_map(|id| self.pack.skills.iter().find(|s| &s.id == id))
            .map(|s| s.title.as_str())
            .collect::<Vec<_>>()
            .join("  ·  ");
        let width = self.room_width(window);
        let rem = f32::from(window.rem_size());
        // In a narrow room, as at large text, the list stacks over the lesson's detail and the
        // whole catalogue scrolls as one page, so the header wraps and no part is clipped.
        let narrow = self.stacked_catalog(window);
        let list_width = (width * 0.36).min(390.);
        let list_height =
            f32::from(window.viewport_size().height) * crate::theme::CATALOG_STACKED_LIST_SHARE;
        let list = div()
            .id("catalog-list")
            .track_scroll(&browser.scroll)
            .overflow_y_scroll()
            .when_else(
                narrow,
                |el| el.flex_none().max_h(px(list_height)).w_full(),
                |el| el.h_full().flex_shrink_0().w(px(list_width)),
            )
            .children(self.catalog_topics(narrow, cx));
        // Controls built from here on sit in the page when the catalogue scrolls as one.
        self.presentation
            .keys
            .region(narrow.then_some(&browser.page));
        // The lesson's detail is a sheet on the bench, a margin in from the list and the edges.
        let margin = crate::theme::GAP_BLOCK;
        let beside = if narrow { 0. } else { list_width };
        let plate = lesson
            .steps
            .iter()
            .find_map(|step| step.asset.as_ref().and_then(|id| lesson.asset(id)));
        let progress = browser.progress.summary(selected);
        let (restart, independent, separate_example) = self.catalog_alternatives(selected);
        let details = div()
            .id("catalog-detail")
            .min_w_0()
            .w(px((width - beside - 2. * margin.0 * rem).max(rem)))
            .m(margin)
            .map(crate::theme::sheet)
            .when(!narrow, |el| el.overflow_y_scroll().flex_1())
            .when(narrow, |el| el.flex_none())
            .p(crate::theme::WINDOW_PAD)
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(crate::theme::GAP_SECTION)
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(crate::theme::ACCENT))
                            .child(skills),
                    )
                    .child(
                        heading("catalog-lesson", 2, lesson.title.clone())
                            .font_family(crate::theme::DISPLAY_FAMILY)
                            .text_size(crate::theme::CATALOG_TITLE_SIZE),
                    )
                    .when(!narrow || restart, |col| {
                        col.child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap(crate::theme::GAP_ROW)
                                .when(!narrow, |row| row.child(self.catalog_launch(selected, cx)))
                                .when(restart, |row| {
                                    row.child(
                                        self.catalog_button(
                                            "restart",
                                            "Restart from step 1",
                                            false,
                                        )
                                        .on_click(
                                            cx.listener(|this, _, _, cx| {
                                                this.open_catalog_lesson(Launch::Restart, cx)
                                            }),
                                        ),
                                    )
                                }),
                        )
                    })
                    .when_some(plate, |column, art| {
                        column.child(
                            super::accessibility::picture("catalog-plate", art.description.clone())
                                .w_full()
                                .h(px((width * 0.22).clamp(120., 210.)))
                                .relative()
                                .bg(rgb(crate::theme::SURFACE_STAGE))
                                .child(
                                    img(art.file.clone())
                                        .absolute()
                                        .inset_0()
                                        .size_full()
                                        .object_fit(ObjectFit::Contain),
                                ),
                        )
                    })
                    .child(words(
                        "catalog-prompt",
                        super::lesson_step(lesson, 0).headline.to_string(),
                    ))
                    .when_some(lesson_time(lesson), |el, time| {
                        el.child(div().text_sm().child(words("catalog-duration", time)))
                    })
                    .when(!progress.is_empty(), |el| {
                        el.child(div().text_sm().child(words("catalog-progress", progress)))
                    })
                    .when_some(browser.progress_error.clone(), |el, error| {
                        el.child(words("catalog-progress-error", error))
                    })
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .flex_wrap()
                            .gap(crate::theme::GAP_ROW)
                            .when(independent, |row| {
                                row.child(
                                    self.catalog_button("independent", "Independent prompt", false)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.open_catalog_lesson(Launch::Independent, cx)
                                        })),
                                )
                            })
                            .when(separate_example, |row| {
                                row.child(
                                    self.catalog_button(
                                        "reference-exercise",
                                        "Worked example",
                                        false,
                                    )
                                    .on_click(cx.listener(
                                        |this, _, _, cx| this.open_reference_exercise(cx),
                                    )),
                                )
                            })
                            .when(!self.next_lessons(selected).is_empty(), |row| {
                                row.child(
                                    self.catalog_button("next-studies", "Related lessons", false)
                                        .on_click(
                                            cx.listener(|this, _, _, cx| {
                                                this.show_next_lessons(cx)
                                            }),
                                        ),
                                )
                            }),
                    )
                    .when(!lesson.prerequisites.is_empty(), |el| {
                        el.child(
                            div()
                                .text_sm()
                                .text_color(rgb(crate::theme::ACCENT))
                                .child("Prepare with"),
                        )
                        .children(
                            lesson
                                .prerequisites
                                .iter()
                                .enumerate()
                                .filter_map(|(index, id)| {
                                    let prerequisite = self.pack.lesson(id)?;
                                    let complete = self
                                        .pack
                                        .lessons
                                        .iter()
                                        .position(|l| &l.id == id)
                                        .and_then(|i| browser.progress.lessons.get(i))
                                        .is_some_and(|p| p.finished);
                                    let label = if complete {
                                        format!("{} · finished", prerequisite.title)
                                    } else {
                                        prerequisite.title.clone()
                                    };
                                    Some(
                                        self.presentation
                                            .keys
                                            .control(("prerequisite", index), label.clone())
                                            .studio_link()
                                            .cursor_pointer()
                                            .underline()
                                            .text_color(rgb(crate::theme::ACCENT))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.follow_prerequisite(index, cx)
                                            }))
                                            .child(label),
                                    )
                                }),
                        )
                    })
                    .when(!browser.trail.is_empty(), |el| {
                        el.child(
                            self.catalog_button("previous-lesson", "Previous selection", false)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.catalog_command(CatalogCommand::Back, cx)
                                })),
                        )
                    }),
            );
        let header = div()
            .flex_none()
            .border_b_1()
            .border_color(rgb(crate::theme::BORDER))
            .px(crate::theme::DESK_BAND_PAD_X)
            .py(crate::theme::DESK_BAND_PAD_Y)
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(crate::theme::GAP_ROW)
            .child(
                heading("catalog-title", 1, self.catalog_title())
                    .font_family(crate::theme::DISPLAY_FAMILY)
                    .text_2xl(),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(crate::theme::GAP_ROW)
                    .when_some(
                        browser
                            .progress
                            .suggested
                            .filter(|&next| next != selected && browser.entries.contains(&next)),
                        |row, next| {
                            row.child(
                                self.catalog_button("suggested-next", "Suggested next", false)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.select_catalog(next, cx)
                                    })),
                            )
                        },
                    )
                    .when(self.pack.troubleshooting().next().is_some(), |row| {
                        row.child(
                            self.catalog_button(
                                "troubleshooting",
                                "Drawing troubleshooting",
                                false,
                            )
                            .on_click(
                                cx.listener(|this, _, window, cx| this.open_guide(window, cx)),
                            ),
                        )
                    })
                    .child(
                        self.catalog_button("print-lessons", "Print lesson list", false)
                            .on_click(cx.listener(|this, _, window, cx| {
                                crate::printing::open_lesson_list(&this.pack, window, cx)
                            })),
                    )
                    .child(
                        self.catalog_button(
                            "resume",
                            if self.closing() {
                                "Return to pin-up"
                            } else {
                                "Return to drawing"
                            },
                            false,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.catalog_command(CatalogCommand::Close, cx)
                        })),
                    ),
            );
        self.presentation.keys.region(None);
        let hint = div()
            .flex_none()
            .border_t_1()
            .border_color(rgb(crate::theme::BORDER))
            .px(crate::theme::DESK_BAND_PAD_X)
            .py(crate::theme::HINT_BAND_PAD_Y)
            .text_sm()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(crate::theme::GAP_BLOCK)
            .children(
                [
                    ("↑ ↓", "Choose lesson"),
                    ("Enter", "Open lesson"),
                    ("I", "Independent prompt"),
                ]
                .map(|(key, action)| {
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap(crate::theme::GAP_TIGHT)
                        .child(crate::theme::mono(div().child(key)))
                        .child(action)
                }),
            );
        if narrow {
            return div()
                .size_full()
                .flex()
                .flex_col()
                .child(
                    div()
                        .id("catalog-page")
                        .track_scroll(&browser.page)
                        .overflow_y_scroll()
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .flex_col()
                        .child(header)
                        .child(list)
                        .child(details),
                )
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap(crate::theme::GAP_TIGHT)
                        .border_t_1()
                        .border_color(rgb(crate::theme::BORDER))
                        .px(crate::theme::DESK_BAND_PAD_X)
                        .py(crate::theme::HINT_BAND_PAD_Y)
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_sm()
                                .child(lesson.title.clone()),
                        )
                        .child(self.catalog_launch(selected, cx)),
                );
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(header)
            .child(div().flex_1().min_h_0().flex().child(list).child(details))
            .child(hint)
    }
}

#[cfg(test)]
mod tests {
    use studio_curriculum::Pack;

    #[test]
    fn recommended_guided_pass_starts_after_the_same_lessons_independent_pinup() {
        let pack = Pack::load(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/studio"),
        )
        .unwrap();
        let unfinished = Default::default();
        let current = super::next_guided(&pack, &unfinished).unwrap();
        assert!(super::resume_selection(current, current, None));
        assert!(!super::resume_selection(current, current, Some(current)));
        let finished = std::collections::HashSet::from([pack.lessons[current].id.clone()]);
        let next = super::next_guided(&pack, &finished).unwrap();
        assert!(super::resume_selection(current, current, Some(next)));
        assert!(!super::resume_selection(current, next, Some(next)));
    }

    #[test]
    fn two_finished_guided_lessons_leave_the_next_ready_lesson_selected_for_suggestion() {
        let pack = Pack::load(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/studio"),
        )
        .unwrap();
        let mut finishes = vec![];
        let mut before = vec![];
        for _ in 0..2 {
            let progress =
                super::CatalogueProgress::from_library(&pack, finishes.clone(), vec![], vec![]);
            let index = progress.suggested.unwrap();
            before.push(index);
            let lesson = &pack.lessons[index];
            finishes.push(studio_library::suggestions::ReturnPractice {
                lesson: lesson.id.clone(),
                exercise: lesson.transfer.id.clone(),
                finished_day: 5,
            });
        }
        let progress = super::CatalogueProgress::from_library(&pack, finishes, vec![], vec![]);
        let next = progress.suggested.unwrap();
        assert!(!before.contains(&next));
        assert!(before.iter().all(|&i| progress.lessons[i].finished));
        assert!(
            pack.lessons[next]
                .prerequisites
                .iter()
                .all(|p| before.iter().any(|&i| pack.lessons[i].id == *p))
        );
        let reader = super::catalog_transcript(
            &pack,
            &pack.catalogue_order(),
            before[0],
            "Your lessons",
            &progress,
            "Start lesson again",
            false,
        )
        .unwrap();
        assert!(reader.contains("Guided lesson finished") && reader.contains("Suggested next"));
        assert!(reader.contains("Enter · Start lesson again"));
        assert!(
            super::next_guided(
                &pack,
                &pack
                    .lessons
                    .iter()
                    .map(|lesson| lesson.id.clone())
                    .collect()
            )
            .is_none()
        );
    }

    #[test]
    fn the_catalog_reading_view_lists_lessons_under_the_catalog_topics() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/studio");
        let pack = Pack::load(root).unwrap();
        let order = pack.catalogue_order();
        let edge = pack
            .lessons
            .iter()
            .position(|l| l.id == "escher-edge")
            .unwrap();
        let html = super::catalog_transcript(
            &pack,
            &order,
            edge,
            "Your lessons",
            &Default::default(),
            "Start lesson",
            false,
        )
        .unwrap();
        // One top-level heading, topics at level 2, the selected lesson at level 2 below them.
        assert_eq!(html.matches("<h1>").count(), 1);
        // The page opens at the selected lesson, which the catalogue shows, below the list.
        let anchor = format!("<article id=\"{}\"", super::SELECTED_LESSON);
        assert_eq!(html.matches(&anchor).count(), 1);
        let article = html.find(&anchor).unwrap();
        let edge_title = crate::printing::escape_html(&pack.lessons[edge].title);
        assert!(html[article..].contains(&format!("<h2>{edge_title}</h2>")));
        assert!(html.contains(&format!(
            "The selected lesson is <a href=\"#{}\">{edge_title}</a>.",
            super::SELECTED_LESSON
        )));
        assert!(html.find("Lessons by topic").unwrap() < article);
        if let Some(path) = std::env::var_os("DLE_CATALOG_READING_OUT") {
            std::fs::write(path, &html).unwrap();
        }
        let foundations = html.find(">Foundations</h2>").unwrap();
        let escher = html.find(">Escher</h2>").unwrap();
        let selected = html.find("aria-current=\"true\"").unwrap();
        assert!(foundations < escher && escher < selected);
        assert!(html.contains("<h3 id=\"stage-0\""));
        // A narrowed list, such as the lessons that use a skill, keeps only their topics.
        let maps: Vec<usize> = order
            .iter()
            .copied()
            .filter(|&i| pack.lessons[i].topic.as_deref() == Some("maps"))
            .collect();
        let html = super::catalog_transcript(
            &pack,
            &maps,
            maps[0],
            "From X",
            &Default::default(),
            "Start lesson",
            false,
        )
        .unwrap();
        assert!(html.contains(">Maps</h2>") && !html.contains(">Foundations</h2>"));
    }
}
