//! Optional practice choices derived from the installed curriculum and local page evidence.
use super::super::Player;
use crate::keymap::{
    DelayedRevisit, NextChoice, OpenEarlierStudy, OpenOriginalStudy, OpenProject, OpenSuggested,
};
use crate::paper_screens::{Namer, Names};
use crate::player::accessibility::{group, heading, picture, status, words};
use crate::player::shell::Room;
use crate::saved_work::practice_only;
use crate::theme::rgb;
use chrono::{Datelike, Local, NaiveDate};
use gpui::{prelude::*, *};
use std::path::PathBuf;
use std::{
    collections::{HashMap, HashSet},
    time::{SystemTime, UNIX_EPOCH},
};
use studio_curriculum::{Lesson, Pack, StepKind};
use studio_library::{
    Attempt, Library, Uuid,
    suggestions::{NotEvidence, PracticeMatch, PracticeRoute, ReturnPractice},
};

/// Where "Try the short exercise" opens `lesson` to practise `skill`. The rule is stated in the
/// lesson contract (content/schema/README.md, "Drills in practice choices"):
///
/// - The exercise is the (last) practice step checked against `skill`. A drill is its warm-up: when a
///   drill comes before that practice step with no other practice step between them, the
///   exercise starts at the nearest such drill, and the learner steps on to the practice.
/// - When no practice step checks `skill`, it starts at the lesson's first drill, else at its
///   first practice step, else at its first step.
///
/// A drill is never the checked exercise itself, even if it names a check, because it counts
/// repetitions rather than asking for a judgement.
fn short_exercise_stage(lesson: &Lesson, skill: Option<&str>) -> usize {
    let checks = |s: &studio_curriculum::Step| {
        s.kind == StepKind::Practice
            && s.criterion
                .as_deref()
                .and_then(|id| lesson.criterion(id))
                .is_some_and(|c| Some(c.skill.as_str()) == skill)
    };
    if let Some(target) = lesson.steps.iter().rposition(checks) {
        // Walk back from the practice step until another practice step; the first drill met
        // is the warm-up.
        let warm_up = lesson.steps[..target]
            .iter()
            .enumerate()
            .rev()
            .take_while(|(_, s)| s.kind != StepKind::Practice)
            .find(|(_, s)| s.kind == StepKind::Drill)
            .map(|(n, _)| n);
        return warm_up.unwrap_or(target);
    }
    let first = |kind: StepKind| lesson.steps.iter().position(|s| s.kind == kind);
    first(StepKind::Drill)
        .or_else(|| first(StepKind::Practice))
        .unwrap_or(0)
}

/// What the choice says about a drill the short exercise starts at, such as "It starts with a
/// warm-up: Pull thirty light lines. Repeat 30 times."
fn warm_up_words(lesson: &Lesson, stage: usize) -> String {
    let words = crate::player::lesson_step(lesson, stage);
    let mut text = format!("It starts with a warm-up: {}.", words.headline);
    if let Some(repetitions) = &words.repetitions {
        text.push_str(&format!(" {repetitions}."));
    }
    text
}

struct RecentPage {
    id: Uuid,
    lesson_id: String,
    skill_id: String,
    name: Names,
    thumbnail: Option<PathBuf>,
    has_photo: bool,
}

#[derive(Default)]
pub(super) struct DeskPractice {
    returns: Vec<ReturnPractice>,
    day: Option<NaiveDate>,
    options: Vec<PracticeMatch>,
    current: usize,
    revisit: Option<Attempt>,
    names: HashMap<Uuid, Names>,
    recent: Vec<RecentPage>,
    message: Option<String>,
}

fn routes(pack: &Pack) -> Vec<PracticeRoute> {
    let mut result = Vec::new();
    for p in &pack.lessons {
        if !p.id.ends_with("-project") {
            continue;
        }
        for prereq in &p.prerequisites {
            if let Some(lesson) = pack.lesson(prereq) {
                let mut seen = HashSet::new();
                for criterion in &lesson.criteria {
                    if seen.insert(&criterion.skill) {
                        result.push(PracticeRoute {
                            project: p.id.clone(),
                            lesson: lesson.id.clone(),
                            skill: criterion.skill.clone(),
                        });
                    }
                }
            }
        }
    }
    result
}

/// Portfolio pages arrive newest first, including any drawings kept only for practice.
fn delayed_study<'a>(
    saved: &'a [Attempt],
    cutoff: i64,
    excluded: &[NotEvidence],
) -> Option<&'a Attempt> {
    saved.iter().find(|attempt| {
        attempt.captured_at_ms <= cutoff && !NotEvidence::classifies(attempt, excluded)
    })
}

impl DeskPractice {
    async fn load(
        library: &Library,
        routes: Vec<PracticeRoute>,
        excluded: Vec<NotEvidence>,
        namer: Namer,
    ) -> anyhow::Result<Self> {
        let today = Local::now().date_naive();
        let saved = library.portfolio().await?;
        let mut returns = library.due_returns(today.num_days_from_ce()).await?;
        returns.retain(|invitation| {
            !saved.iter().any(|a| {
                invitation.answered_by(a)
                    && super::closing::local_day(a.captured_at_ms) == Some(today)
            })
        });

        let mut recent = Vec::new();
        for attempt in saved.iter().take(3) {
            let thumbnail = match attempt.media.clone() {
                Some(media) => library.drawing_thumbnail_path(attempt.id, media).await.ok(),
                None => None,
            };
            recent.push(RecentPage {
                id: attempt.id,
                lesson_id: attempt.lesson_id.clone(),
                skill_id: attempt.skill_id.clone(),
                name: namer(attempt, &saved),
                thumbnail,
                has_photo: attempt.media.is_some(),
            });
        }
        let mut desk = Self {
            returns,
            day: Some(today),
            recent,
            ..Default::default()
        };
        if saved.is_empty() {
            return Ok(desk);
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let cutoff = now.saturating_sub(7 * 24 * 60 * 60 * 1000) as i64;
        desk.revisit = delayed_study(&saved, cutoff, &excluded).cloned();
        match library.practice_matches_excluding(routes, excluded).await {
            Ok(mut rows) => {
                let mut seen = HashSet::new();
                rows.retain(|row| seen.insert(row.route.lesson.clone()));
                desk.options = rows;
            }
            Err(error) => {
                desk.message = Some(format!(
                    "Could not look up a practice. {}",
                    crate::trouble::plain(&error)
                ))
            }
        }
        let shown: Vec<_> = desk
            .options
            .iter()
            .map(|r| r.earlier.clone())
            .chain(desk.revisit.clone())
            .collect();
        desk.names = name_studies(&namer, &shown, &saved);
        Ok(desk)
    }
}

impl Player {
    pub(in crate::player) fn refresh_home(&mut self, cx: &mut Context<Self>) {
        let Some(library) = self.desk.library.clone() else {
            return;
        };
        let routes = routes(&self.pack);
        let excluded = practice_only(&self.pack);
        let namer = self.drawing_namer();
        self.desk.home_load = Some(cx.spawn(async move |this, cx| {
            let result = DeskPractice::load(&library, routes, excluded, namer).await;
            let _ = this.update(cx, |this, cx| {
                this.desk.practice = result.unwrap_or_else(|error| DeskPractice {
                    message: Some(format!(
                        "Could not read your recent pages. {}",
                        crate::trouble::plain(&error)
                    )),
                    ..Default::default()
                });
                this.desk.home_load = None;
                cx.notify();
            });
        }));
    }

    pub(in crate::player) fn refresh_home_day(&mut self, cx: &mut Context<Self>) {
        if self.rooms.room == Room::Desk
            && self.desk.home_load.is_none()
            && self.desk.practice.day != Some(Local::now().date_naive())
        {
            self.refresh_home(cx);
        }
    }

    fn skip_today(&mut self, practice: ReturnPractice, cx: &mut Context<Self>) {
        let Some(library) = self.desk.library.clone() else {
            return;
        };
        let Some(day) = self.desk.practice.day else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = library.skip_return(practice, day.num_days_from_ce()).await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(()) => this.refresh_home(cx),
                    Err(error) => {
                        this.desk.practice.message = Some(format!(
                            "Could not skip today's practice. {}",
                            crate::trouble::plain(&error)
                        ))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn return_lessons(&self) -> impl Iterator<Item = (&ReturnPractice, &Lesson)> {
        self.desk.practice.returns.iter().filter_map(|r| {
            let lesson = self.pack.lesson(&r.lesson)?;
            (lesson.transfer.id == r.exercise).then_some((r, lesson))
        })
    }

    pub(in crate::player) fn home_returns(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let day = self.desk.practice.day?.num_days_from_ce();
        let mut invitations = self.return_lessons().peekable();
        invitations.peek()?;
        Some(group("desk-returns", "Draw from memory")
            .flex().flex_col().gap(crate::theme::GAP_ROW)
            .pt(crate::theme::GAP_SECTION).border_t_1().border_color(rgb(crate::theme::RULE_ON_PAPER))
            .child(heading("return-heading", 2, "Draw from memory").font_family(crate::theme::DISPLAY_FAMILY).text_xl())
            .children(invitations.enumerate().map(|(n,(r, lesson))| {
                let days = day - r.finished_day;
                let when = if days == 1 {"yesterday".to_owned()} else {format!("{days} days ago")};
                let note = format!("You finished “{}” {when}. Try its independent drawing with the example put away.", lesson.title);
                let practice = r.clone();
                let id = lesson.id.clone();
                let stage = lesson.steps.len();
                div().flex().flex_col().gap(crate::theme::GAP_ROW)
                    .child(words(("return-why",n), note))
                    .child(words(("return-task",n), lesson.transfer.prompt.clone()))
                    .child(div().flex().flex_wrap().gap(crate::theme::GAP_ROW)
                        .child(self.link(("return-start",n),format!("Draw from memory · {}",lesson.title))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_practice_lesson(&id, stage, cx);
                                this.hidden = true;
                            })))
                        .child(self.link(("return-skip",n),"Skip today")
                            .on_click(cx.listener(move |this, _, _, cx| this.skip_today(practice.clone(),cx)))))
            })))
    }

    fn open_home_page(&mut self, id: Uuid, cx: &mut Context<Self>) {
        self.show_flat_sheet(id, cx);
    }

    fn practice_lesson(&self) -> (&Lesson, usize) {
        if let Some(row) = self.desk.practice.options.get(self.desk.practice.current)
            && let Some(lesson) = self.pack.lesson(&row.route.lesson)
        {
            return (lesson, short_exercise_stage(lesson, Some(&row.route.skill)));
        }
        if let Some(page) = self.desk.practice.recent.first()
            && let Some(lesson) = self.pack.lesson(&page.lesson_id)
        {
            return (lesson, short_exercise_stage(lesson, Some(&page.skill_id)));
        }
        (self.pack.lesson("mug").unwrap_or(&self.pack.lessons[0]), 0)
    }

    fn practice_words(&self) -> (String, String) {
        let (lesson, stage) = self.practice_lesson();
        let duration = crate::player::lesson_step(lesson, stage)
            .duration
            .map(|time| format!("Start with {time}."))
            .unwrap_or_else(|| "Set aside five minutes to start.".into());
        if let Some(row) = self.desk.practice.options.get(self.desk.practice.current) {
            let project = &self
                .pack
                .lesson(&row.route.project)
                .expect("route from pack")
                .title;
            let name = study_title(self.desk.practice.names.get(&row.earlier.id));
            (
                duration,
                format!(
                    "Your study “{name}” records {}. Use that skill again before “{project}”.",
                    self.skill_title(&row.route.skill).to_lowercase()
                ),
            )
        } else if let Some(page) = self
            .desk
            .practice
            .recent
            .first()
            .filter(|p| p.lesson_id == lesson.id)
        {
            (
                duration,
                format!(
                    "Return to the skill on your latest page, “{}”. Draw another attempt and compare the two.",
                    page.name.title
                ),
            )
        } else {
            (duration, "Start with a drawing from life. Keep your first sketch so you can compare it with your revision.".into())
        }
    }

    fn open_practice_lesson(&mut self, id: &str, stage: usize, cx: &mut Context<Self>) {
        if let Some(index) = self.pack.lessons.iter().position(|lesson| lesson.id == id) {
            self.rooms.room = Room::Easel;
            self.desk.screen = None;
            self.browser = None;
            self.quiet = false;
            self.lesson = index;
            self.go_to(stage);
            self.checkpoint(cx);
            self.refocus = true;
            cx.notify();
        }
    }

    fn try_suggested(&mut self, cx: &mut Context<Self>) {
        let (lesson, stage) = self.practice_lesson();
        self.open_practice_lesson(&lesson.id.clone(), stage, cx);
    }

    fn next_choice(&mut self, cx: &mut Context<Self>) {
        let practice = &mut self.desk.practice;
        practice.current = (practice.current + 1) % (practice.options.len() + 1);
        cx.notify();
    }

    fn open_project_choice(&mut self, cx: &mut Context<Self>) {
        if let Some(row) = self.desk.practice.options.get(self.desk.practice.current) {
            self.open_practice_lesson(&row.route.project.clone(), 0, cx);
        }
    }

    fn open_earlier_choice(&mut self, cx: &mut Context<Self>) {
        if let Some(row) = self.desk.practice.options.get(self.desk.practice.current) {
            self.open_home_page(row.earlier.id, cx);
        }
    }

    fn revisit(&self) -> Option<(&Attempt, &Lesson)> {
        let attempt = self.desk.practice.revisit.as_ref()?;
        Some((attempt, self.pack.lesson(&attempt.lesson_id)?))
    }

    fn open_revisit(&mut self, cx: &mut Context<Self>) {
        if let Some((_, lesson)) = self.revisit() {
            self.open_practice_lesson(&lesson.id.clone(), lesson.steps.len(), cx);
        }
    }

    fn open_original(&mut self, cx: &mut Context<Self>) {
        if let Some((attempt, _)) = self.revisit() {
            self.open_home_page(attempt.id, cx);
        }
    }

    fn practice_button(
        &self,
        id: &'static str,
        label: &'static str,
        run: fn(&mut Self, &mut Context<Self>),
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.button_face(id, label, false)
            .border_color(rgb(crate::theme::BORDER_SUGGESTIONS_CONTROL))
            .on_click(cx.listener(move |this, _, _, cx| run(this, cx)))
    }

    pub(in crate::player) fn suggestion_at_easel(&self) -> bool {
        let (lesson, stage) = self.practice_lesson();
        !self.closing() && lesson.id == self.lesson().id && stage == self.stage
    }

    fn suggestion_title<'a>(&self, lesson: &'a Lesson, stage: usize) -> &'a str {
        if lesson.id == self.lesson().id && stage != self.stage {
            crate::player::lesson_step_for(lesson, stage, self.presentation.left_handed()).headline
        } else {
            &lesson.title
        }
    }

    pub(in crate::player) fn suggested_action_id(&self) -> &'static str {
        if self.suggestion_at_easel() {
            crate::player::shell::CONTINUE
        } else {
            "try-practice"
        }
    }

    pub(in crate::player) fn home_practice(
        &self,
        combined: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let practice = &self.desk.practice;
        let section = group("desk-practice", "Practice idea")
            .key_context("Choices")
            .text_color(rgb(crate::theme::TEXT_SUGGESTIONS))
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_ROW)
            .when(!combined, |el| {
                el.pt(crate::theme::GAP_SECTION)
                    .border_t_1()
                    .border_color(rgb(crate::theme::RULE_SUGGESTIONS))
            })
            .on_action(cx.listener(|this, _: &NextChoice, _, cx| this.next_choice(cx)))
            .on_action(cx.listener(|this, _: &OpenSuggested, _, cx| this.try_suggested(cx)))
            .on_action(cx.listener(|this, _: &OpenProject, _, cx| this.open_project_choice(cx)))
            .on_action(
                cx.listener(|this, _: &OpenEarlierStudy, _, cx| this.open_earlier_choice(cx)),
            )
            .on_action(cx.listener(|this, _: &DelayedRevisit, _, cx| this.open_revisit(cx)))
            .on_action(cx.listener(|this, _: &OpenOriginalStudy, _, cx| this.open_original(cx)))
            .when(!combined, |el| {
                el.child(
                    heading("practice-heading", 2, "Practice idea")
                        .text_sm()
                        .font_weight(FontWeight::BOLD),
                )
            });
        let (lesson, stage) = self.practice_lesson();
        let (duration, reason) = self.practice_words();
        let row = practice.options.get(practice.current);
        let actions = div()
            .flex()
            .flex_wrap()
            .gap(crate::theme::GAP_ROW)
            .when(!combined, |el| {
                el.child(self.practice_button(
                    "try-practice",
                    if row.is_some() {
                        "Try the short exercise"
                    } else {
                        "Start this study"
                    },
                    Self::try_suggested,
                    cx,
                ))
            })
            .when(row.is_some(), |el| {
                el.child(self.practice_button(
                    "practice-earlier",
                    "Open earlier study",
                    Self::open_earlier_choice,
                    cx,
                ))
                .child(self.practice_button(
                    "practice-project",
                    "Open the project",
                    Self::open_project_choice,
                    cx,
                ))
            })
            .when(!practice.options.is_empty(), |el| {
                el.child(self.practice_button(
                    "practice-next",
                    "Show another choice",
                    Self::next_choice,
                    cx,
                ))
            });
        section.when(!combined, |el| el.child(heading("practice-title", 3, self.suggestion_title(lesson, stage).to_owned()).font_family(crate::theme::DISPLAY_FAMILY).text_xl()))
            .child(words("practice-time", duration))
            .child(words("practice-reason", reason))
            .when_some(row, |el, row| {
                let names = practice.names.get(&row.earlier.id);
                el.children(names.and_then(|n| n.caption.clone()).map(|s| words("earlier-caption",s)))
                    .child(div().border_l_2().border_color(rgb(crate::theme::QUOTE_BAR_STUDY)).pl(crate::theme::INDENT).child(words("earlier-observation", row.earlier.judgment.observation.clone())))
            })
            .when(lesson.steps.get(stage).is_some_and(|s| s.kind == StepKind::Drill), |el|
                el.child(words("short-warm-up",warm_up_words(lesson, stage))))
            .when(!combined || !practice.options.is_empty(), |el| el.child(actions))
            .when_some(self.revisit(), |el, (older, _)| {
                let names = practice.names.get(&older.id);
                let label = format!("Try the independent prompt again, then compare it with “{}”, saved at least a week ago.", study_title(names));
                el.child(words("revisit-reason", label))
                    .children(names.and_then(|n|n.caption.clone()).map(|s|words("revisit-caption",s)))
                    .child(div().flex().flex_wrap().gap(crate::theme::GAP_ROW)
                        .child(self.practice_button("delayed", "Try a delayed revisit", Self::open_revisit, cx))
                        .child(self.practice_button("old-page", "Open the original study", Self::open_original, cx)))
            })
            .when_some(practice.message.clone(), |el, message| el.child(status("practice-message",message)))
    }

    fn recent_pages_status(&self) -> Option<&'static str> {
        if self.desk.opening || self.desk.home_load.is_some() {
            Some("Looking through your sketchbook…")
        } else if self.desk.library.is_none() || self.desk.practice.message.is_some() {
            Some("Your recent pages are unavailable.")
        } else {
            None
        }
    }

    pub(in crate::player) fn recent_pages(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let pages = &self.desk.practice.recent;
        let status = self.recent_pages_status().filter(|_| pages.is_empty());
        if pages.is_empty() && status.is_none() {
            return None;
        }
        Some(
            group("desk-pages", "Last three pages")
                .flex()
                .flex_col()
                .gap(crate::theme::GAP_ROW)
                .pt(crate::theme::GAP_SECTION)
                .border_t_1()
                .border_color(rgb(crate::theme::RULE_ON_PAPER))
                .child(
                    heading("recent-heading", 2, "Last three pages")
                        .text_sm()
                        .font_weight(FontWeight::BOLD),
                )
                .when_some(status, |el, message| {
                    el.child(words("recent-empty", message))
                })
                .children(pages.iter().enumerate().map(|(n, page)| {
                    let id = page.id;
                    div()
                        .flex()
                        .flex_col()
                        .gap(crate::theme::GAP_TIGHT)
                        .when_some(page.thumbnail.clone(), |el, image| {
                            el.child(
                                picture(("desk-photo", n), format!("Photo of {}", page.name.title))
                                    .h(crate::theme::DESK_PHOTO_HEIGHT)
                                    .w(crate::theme::DESK_PHOTO_WIDTH)
                                    .child(img(image).size_full().object_fit(ObjectFit::Contain)),
                            )
                        })
                        .when(page.thumbnail.is_none(), |el| {
                            el.child(words(
                                ("desk-paper", n),
                                if page.has_photo {
                                    "Photo preview unavailable"
                                } else {
                                    "On paper"
                                },
                            ))
                        })
                        .children(
                            page.name
                                .caption
                                .clone()
                                .map(|s| words(("desk-caption", n), s)),
                        )
                        .child(
                            self.link(("recent-page", n), page.name.title.clone())
                                .on_click(
                                    cx.listener(move |this, _, _, cx| this.open_home_page(id, cx)),
                                ),
                        )
                })),
        )
    }

    pub(in crate::player) fn practice_disclosure_label(&self) -> &'static str {
        if self.desk.practice_open {
            "Hide other practice"
        } else if self.return_lessons().next().is_some() {
            "Other practice · draw from memory"
        } else {
            "Other practice"
        }
    }

    pub(in crate::player) fn home_transcript(&self) -> String {
        use crate::printing::escape_html as html;
        let (lesson, stage) = self.practice_lesson();
        let (time, reason) = self.practice_words();
        let mut returns = String::new();
        for (_, lesson) in self.return_lessons() {
            if returns.is_empty() {
                returns.push_str("<h2>Draw from memory</h2>");
            }
            returns.push_str(&format!(
                "<h3>{}</h3><p>{}</p>",
                html(&lesson.title),
                html(&lesson.transfer.prompt)
            ));
        }
        let pages = self
            .desk
            .practice
            .recent
            .iter()
            .map(|p| format!("<li>{}</li>", html(&p.name.title)))
            .collect::<String>();
        let recent = if !pages.is_empty() {
            format!("<h2>Last three pages</h2><ol>{pages}</ol>")
        } else {
            self.recent_pages_status()
                .map(|message| format!("<p>{message}</p>"))
                .unwrap_or_default()
        };
        let mut desk = String::from("<h1>Desk</h1>");
        if self.closing() {
            if let Some(index) = self.pinup_next_lesson() {
                desk.push_str(&format!(
                    "<h2>Your next study</h2><p>{}</p>",
                    html(&self.pack.lessons[index].title)
                ));
            } else {
                desk.push_str(&format!(
                    "<h2>At your easel</h2><p>{}</p>",
                    html(&self.lesson().title)
                ));
            }
            desk.push_str(&format!(
                "<p>{}. View session pin-up.</p>",
                self.pinup_next_label()
            ));
        } else {
            desk.push_str(&format!(
                "<h2>At your easel</h2><p>{} · {}.</p><p>{}.</p>",
                html(&self.lesson().title),
                self.stage_position(),
                if self.stage >= self.lesson().steps.len() {
                    "Resume independent drawing"
                } else {
                    "Continue lesson"
                }
            ));
        }
        desk.push_str(&recent);
        desk.push_str(&format!(
            "<p>{}. All lessons. Sketchbook.</p>",
            self.practice_disclosure_label()
        ));
        if !self.desk.practice_open {
            return desk;
        }
        let combined = self.suggestion_at_easel();
        let mut practice = format!("<p>{} {}</p>", html(&time), html(&reason));
        if let Some(row) = self.desk.practice.options.get(self.desk.practice.current) {
            if !combined {
                practice.push_str("<p>Try the short exercise.</p>");
            }
            practice.push_str(&format!(
                "<p>{}</p><p>Open earlier study. Open the project.</p>",
                html(&row.earlier.judgment.observation)
            ));
        } else if !combined {
            practice.push_str("<p>Start this study.</p>");
        }
        if !self.desk.practice.options.is_empty() {
            practice.push_str("<p>Show another choice.</p>");
        }
        if let Some((older, _)) = self.revisit() {
            practice.push_str(&format!(
                "<p>Try a delayed revisit. Open the original study: {}.</p>",
                html(&study_title(self.desk.practice.names.get(&older.id)))
            ));
        }
        desk.push_str(&returns);
        if !combined {
            desk.push_str(&format!(
                "<h2>Practice idea</h2><h3>{}</h3>",
                html(self.suggestion_title(lesson, stage))
            ));
        }
        desk.push_str(&practice);
        desk
    }
}

/// Names each study shown as the sketchbook does: its title with page and day, and the caption
/// only when the learner wrote one (I-craft-wording).
fn name_studies(namer: &Namer, shown: &[Attempt], saved: &[Attempt]) -> HashMap<Uuid, Names> {
    shown.iter().map(|a| (a.id, namer(a, saved))).collect()
}

/// A study's sketchbook title, or plain words while it is still being named.
fn study_title(names: Option<&Names>) -> &str {
    names.map_or("Untitled study", |n| n.title.as_str())
}

#[cfg(test)]
mod tests {
    use super::{name_studies, practice_only, short_exercise_stage, study_title, warm_up_words};
    use studio_curriculum::{Pack, StepKind};
    use studio_library::{Attempt, Judgment, JudgmentSource, Outcome, PracticeMode, Uuid};

    fn study(lesson: &str, at: i64, caption: String, page: Option<&str>) -> Attempt {
        Attempt {
            practice_only: None,
            id: Uuid::new_v4(),
            captured_at_ms: at,
            lesson_id: lesson.into(),
            version: 1,
            exercise_id: "first-draft".into(),
            criterion_id: "opening".into(),
            criterion_prompt: "Which edge changed?".into(),
            skill_id: "negative-space".into(),
            mode: PracticeMode::Guided,
            caption,
            paper_page: page.map(Into::into),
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
    fn a_delayed_revisit_skips_practice_drawings_across_profiles() {
        // This installed fixture has no mug lesson. The same bundled step was an
        // assessed format 1 example in version 1 and a format 2 rehearsal in version 3.
        let small_pack = pack("../../content/schema/fixtures/format-2");
        let excluded = practice_only(&small_pack);
        let mut old_example = study("mug", 10, "Format 1 drawing".into(), None);
        old_example.exercise_id = "locate".into();
        let mut rehearsal = old_example.clone();
        rehearsal.version = 3;
        rehearsal.captured_at_ms = 20;
        let mut new_practice = study("custom-lesson", 30, "Custom drill".into(), None);
        new_practice.practice_only = Some(true);
        let mut new_assessed = rehearsal.clone();
        new_assessed.practice_only = Some(false);
        new_assessed.captured_at_ms = 40;
        let pages = [new_assessed, new_practice, rehearsal, old_example];
        assert!(super::delayed_study(&pages, 9, &excluded).is_none());
        assert_eq!(super::delayed_study(&pages, 30, &excluded), Some(&pages[3]));
        assert_eq!(super::delayed_study(&pages, 40, &excluded), Some(&pages[0]));
    }

    /// The practice choices name an earlier study and an older page by their sketchbook titles,
    /// never by an older automatic caption; a caption the learner wrote follows the title.
    #[test]
    fn practice_choices_name_studies_by_title_not_automatic_caption() {
        let pack =
            Pack::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../../content/studio")).unwrap();
        let mug = pack.lesson("mug").unwrap().title.clone();
        let namer = super::super::portfolio::pack_namer(&pack);
        let day = 86_400_000;
        let first = study(
            "mug",
            10 * day,
            format!("{mug} · independent drawing"),
            None,
        );
        let earlier = study("mug", 20 * day, format!("{mug} · first-draft"), Some("4"));
        let mut own = study("mug", 30 * day, "Angular handle".into(), Some("9"));
        let saved = [own.clone(), earlier.clone(), first.clone()];
        let names = name_studies(&namer, &[earlier.clone(), first.clone()], &saved);

        let title = study_title(names.get(&earlier.id));
        assert!(
            title.starts_with(&format!("{mug}, 2nd attempt · p. 4 · ")),
            "{title}"
        );
        assert!(!title.contains("first-draft"), "{title}");
        assert_eq!(names[&earlier.id].caption, None);
        let older = study_title(names.get(&first.id));
        assert!(
            older.starts_with(&format!("{mug}, 1st attempt · ")),
            "{older}"
        );
        assert!(!older.contains("independent drawing"), "{older}");
        assert_eq!(names[&first.id].caption, None);

        own.caption = " Angular handle ".into();
        let names = name_studies(&namer, std::slice::from_ref(&own), &saved);
        assert!(
            names[&own.id]
                .title
                .starts_with(&format!("{mug}, 3rd attempt · p. 9"))
        );
        assert_eq!(names[&own.id].caption.as_deref(), Some("Angular handle"));
        assert_eq!(study_title(None), "Untitled study");
    }

    fn pack(dir: &str) -> Pack {
        Pack::load(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(dir)).unwrap()
    }

    /// Without drills the short exercise is where it always was: the practice step checked
    /// against the skill, else the first practice step.
    #[test]
    fn without_drills_the_short_exercise_is_the_checked_practice_step() {
        let pack = pack("../../content/studio");
        for lesson in &pack.lessons {
            if lesson.steps.iter().any(|s| s.kind == StepKind::Drill) {
                continue;
            }
            for criterion in &lesson.criteria {
                let checked = lesson.steps.iter().rposition(|s| {
                    s.kind == StepKind::Practice
                        && s.criterion
                            .as_deref()
                            .and_then(|id| lesson.criterion(id))
                            .is_some_and(|c| c.skill == criterion.skill)
                });
                let first = lesson
                    .steps
                    .iter()
                    .position(|s| s.kind == StepKind::Practice)
                    .unwrap_or(0);
                assert_eq!(
                    short_exercise_stage(lesson, Some(&criterion.skill)),
                    checked.unwrap_or(first),
                    "{} {}",
                    lesson.id,
                    criterion.skill
                );
            }
        }
    }

    /// A drill is the warm-up of the practice step it leads into, and the whole exercise when no
    /// practice step checks the skill; it is never the checked exercise.
    #[test]
    fn a_drill_warms_up_the_practice_it_leads_into() {
        let mut pack = pack("../../content/schema/fixtures/format-2");
        let lesson = &mut pack.lessons[0];
        // look (example), tapers (drill), draw (practice), reverse, repair, check.
        assert_eq!(lesson.steps[1].kind, StepKind::Drill);
        // No practice step checks line weight: the first drill.
        assert_eq!(short_exercise_stage(lesson, Some("line-weight")), 1);
        // The drawing step checks it: its warm-up drill comes first.
        lesson.steps[2].criterion = Some("near-edge".into());
        assert_eq!(short_exercise_stage(lesson, Some("line-weight")), 1);
        // A later practice step checks it, with another practice step between: no warm-up.
        lesson.steps[2].criterion = None;
        lesson.steps[3].kind = StepKind::Practice;
        lesson.steps[3].criterion = Some("near-edge".into());
        assert_eq!(short_exercise_stage(lesson, Some("line-weight")), 3);
        // Only examples between: the drill still warms up.
        lesson.steps[2].kind = StepKind::Example;
        assert_eq!(short_exercise_stage(lesson, Some("line-weight")), 1);
        // A drill that names a check is not the checked exercise.
        lesson.steps[3].kind = StepKind::Error;
        lesson.steps[1].criterion = Some("near-edge".into());
        lesson.steps[4].kind = StepKind::Practice;
        lesson.steps[4].criterion = Some("near-edge".into());
        assert_eq!(short_exercise_stage(lesson, Some("line-weight")), 1);
        lesson.steps[3].kind = StepKind::Practice;
        assert_eq!(short_exercise_stage(lesson, Some("line-weight")), 4);
        assert_eq!(
            warm_up_words(lesson, 1),
            "It starts with a warm-up: Pull thirty light lines. Repeat 30 times."
        );
    }

    /// The two shipped format 2 lessons start their short exercise at their drill, and every
    /// drill in the pack, and nothing else, is kept out of the evidence.
    #[test]
    fn shipped_drills_are_warm_ups_and_never_evidence() {
        let pack = pack("../../content/studio");
        for (lesson, drill) in [("ellipses", "twenty"), ("edges", "feather")] {
            let lesson = pack.lesson(lesson).unwrap();
            let stage = lesson.steps.iter().position(|s| s.id == drill).unwrap();
            for criterion in &lesson.criteria {
                assert_eq!(
                    short_exercise_stage(lesson, Some(&criterion.skill)),
                    stage,
                    "{}",
                    lesson.id
                );
            }
            assert_eq!(short_exercise_stage(lesson, None), stage);
        }
        let excluded = practice_only(&pack);
        assert!(
            excluded
                .iter()
                .any(|e| e.lesson == "ellipses" && e.exercise == "twenty")
        );
        assert!(
            excluded
                .iter()
                .any(|e| e.lesson == "edges" && e.exercise == "feather")
        );
        for lesson in &pack.lessons {
            for step in &lesson.steps {
                assert_eq!(
                    excluded.iter().any(|e| e.lesson == lesson.id
                        && e.version == Some(lesson.version)
                        && e.exercise == step.id),
                    matches!(step.kind, StepKind::Drill | StepKind::Example),
                    "{}/{} at version {}",
                    lesson.id,
                    step.id,
                    lesson.version,
                );
            }
        }
    }
}
