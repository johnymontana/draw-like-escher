use super::{Draft, Player, Review, SavedDrawing, Screen};
use crate::player::accessibility::{StudioControl, group, heading, words};
use crate::theme::rgb;
use gpui::{prelude::*, *};
use gpui_component::input::{Input, InputState};
use studio_library::{Attempt, JudgmentSource, Outcome, SkillEvidence};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Level {
    Saved,
    Practiced,
    Independent,
    AcrossProjects,
    Pending,
}

impl Level {
    fn title(self) -> &'static str {
        match self {
            Self::Saved => "Saved studies",
            Self::Practiced => "Practiced",
            Self::Independent => "Used independently",
            Self::AcrossProjects => "Used across projects",
            Self::Pending => "Open checks",
        }
    }

    const ALL: [Self; 5] = [
        Self::Saved,
        Self::Pending,
        Self::Practiced,
        Self::Independent,
        Self::AcrossProjects,
    ];

    fn attempts(self, skill: &SkillEvidence) -> &[Attempt] {
        match self {
            Self::Saved => &skill.saved,
            Self::Practiced => &skill.practiced,
            Self::Independent => &skill.independent,
            Self::AcrossProjects => &skill.across_projects,
            Self::Pending => &skill.pending,
        }
    }
}

#[derive(Default)]
pub(super) struct EvidenceView {
    rows: Vec<SkillEvidence>,
    selected: Option<(String, Level)>,
    loading: bool,
}

pub(super) fn project_for_lesson(lesson: &studio_curriculum::Lesson) -> Option<String> {
    // The format 1 workshop had no authored topic.
    let workshop = lesson
        .topic
        .as_deref()
        .or_else(|| lesson.id.split_once('-').map(|(name, _)| name))?;
    if workshop == "atlas" {
        return Some("atlas-block".to_owned());
    }
    ["escher", "ui", "maps", "nature"]
        .contains(&workshop)
        .then(|| format!("{workshop}-project"))
}

pub(super) fn source_name(source: &JudgmentSource) -> &'static str {
    match source {
        JudgmentSource::SelfReview => "Self-review",
        JudgmentSource::ReaderTest => "Reader test",
        JudgmentSource::GeometricCheck => "Geometric check",
    }
}

/// Who checked a drawing and what they found, or that nobody has yet.
pub(super) fn checked(judgment: &studio_library::Judgment) -> String {
    match judgment.outcome {
        Outcome::Unreviewed => "Not checked yet".into(),
        _ => format!(
            "{} · {}",
            source_name(&judgment.source),
            outcome_name(&judgment.outcome)
        ),
    }
}

pub(super) fn earlier_answer(previous: &studio_library::Judgment) -> String {
    let mut label = format!("Earlier answer · {}", checked(previous));
    if !previous.observation.is_empty() {
        label.push_str(" · ");
        label.push_str(&previous.observation);
    }
    label
}

fn outcome_name(outcome: &Outcome) -> &'static str {
    match outcome {
        Outcome::Observed => "Observed",
        Outcome::NotObserved => "Not observed",
        Outcome::Uncertain => "Uncertain",
        Outcome::Unreviewed => "Unreviewed",
    }
}

impl Player {
    pub(in crate::player) fn open_evidence(&mut self, cx: &mut Context<Self>) {
        if self.desk.screen != Some(Screen::Evidence) {
            self.restore_focus = Some(self.presentation.keys.handle("return-sketchbook", cx));
        }
        self.show_screen(Screen::Evidence);
        let Some(library) = self.desk.library.clone() else {
            cx.notify();
            return;
        };
        if self.desk.evidence.loading {
            return;
        }
        self.desk.evidence.loading = true;
        let excluded = crate::saved_work::practice_only(&self.pack);
        cx.spawn(async move |this, cx| {
            let result = library.progress_excluding(excluded).await;
            let _ = this.update(cx, |this, cx| {
                this.desk.evidence.loading = false;
                match result {
                    Ok(mut rows) => {
                        // Studies from removed packs keep their rows. Installed skills with
                        // no saved studies follow the learner's active skills.
                        for skill in &this.pack.skills {
                            if !rows.iter().any(|row| row.skill_id == skill.id) {
                                rows.push(SkillEvidence {
                                    skill_id: skill.id.clone(),
                                    ..Default::default()
                                });
                            }
                        }
                        this.desk.evidence.rows = rows;
                    }
                    Err(err) => {
                        this.desk.message = Some(format!(
                            "Could not open the skill checks. {}",
                            crate::trouble::plain(&err)
                        ))
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn show_supporting_drawing(&mut self, attempt: Attempt, cx: &mut Context<Self>) {
        self.show_flat_sheet(attempt.id, cx);
    }

    pub(super) fn evidence_reading(&self) -> (String, String) {
        use crate::printing::escape_html as html;
        let evidence = &self.desk.evidence;
        let mut body = String::from("<h1>Skill evidence</h1>");
        if evidence.loading {
            body.push_str("<p>Reading your skill checks…</p>");
        } else if evidence.rows.is_empty() {
            body.push_str(
                "<p>Save a drawing and its check to see the studies behind each skill.</p>",
            );
        }
        for skill in evidence.rows.iter().filter(|_| !evidence.loading) {
            let name = html(&self.skill_title(&skill.skill_id));
            body.push_str(&format!("<h2>{name}</h2>"));
            if skill.saved.is_empty() {
                body.push_str("<p>No studies yet.</p>");
                continue;
            }
            body.push_str("<ul>");
            for level in Level::ALL {
                body.push_str(&format!(
                    "<li>{} · {}</li>",
                    level.title(),
                    level.attempts(skill).len()
                ));
            }
            body.push_str("</ul>");
            let Some((key, level)) = &evidence.selected else {
                continue;
            };
            if key != &skill.skill_id {
                continue;
            }
            body.push_str(&format!("<h3>{}</h3>", level.title()));
            let attempts = level.attempts(skill);
            if attempts.is_empty() {
                body.push_str(&format!("<p>{name} has no drawings here yet.</p>"));
            }
            for attempt in attempts {
                let stage = super::closing::made_at(
                    crate::saved_work::lesson_of(&self.pack, attempt),
                    &attempt.exercise_id,
                );
                body.push_str(&format!(
                    "<h4>{}</h4><p>{} · {}</p><p>{}</p>",
                    html(&self.attempt_title(attempt)),
                    html(&stage),
                    html(&checked(&attempt.judgment)),
                    html(&attempt.criterion_prompt)
                ));
                if !attempt.judgment.observation.is_empty() {
                    body.push_str(&format!("<p>{}</p>", html(&attempt.judgment.observation)));
                }
            }
        }
        if let Some(message) = &self.desk.message {
            body.push_str(&format!("<p>{}</p>", html(message)));
        }
        body.push_str("<p>Choose a level in the studio to see its supporting drawings, then choose Open saved drawing to inspect a sheet.</p>");
        ("Skill evidence".into(), body)
    }

    pub(super) fn evidence_view(&self, cx: &mut Context<Self>) -> Div {
        let evidence = &self.desk.evidence;
        let body = div().flex().flex_col().gap(crate::theme::GAP_SECTION);
        if evidence.loading {
            return body.child(words("loading", "Reading your skill checks…"));
        }
        if evidence.rows.is_empty() {
            return body.child(words(
                "empty",
                "Save a drawing and its check to see the studies behind each skill.",
            ));
        }
        body.children(evidence.rows.iter().map(|skill| {
            let name = self.skill_title(&skill.skill_id);
            let mut panel = group(
                SharedString::from(format!("skill-{}", skill.skill_id)),
                name.clone(),
            )
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_ROW)
            .border_b_1()
            .border_color(rgb(crate::theme::BORDER))
            .pb(crate::theme::SECTION_SPACE_LARGE)
            .child(
                heading("name", 2, name.clone())
                    .font_family(crate::theme::DISPLAY_FAMILY)
                    .text_xl(),
            );
            if skill.saved.is_empty() {
                let empty_strip = div()
                    .flex()
                    .gap(crate::theme::GAP_TIGHT)
                    .children((0..5).map(|_| {
                        div()
                            .flex_1()
                            .h(crate::theme::EVIDENCE_SWATCH_HEIGHT)
                            .border_1()
                            .border_color(rgb(crate::theme::RULE_ON_PAPER))
                    }));
                return panel
                    .child(empty_strip)
                    .child(words("empty-skill", "No studies yet."));
            }
            let mut strip = div().flex().flex_wrap().gap(crate::theme::GAP_TIGHT);
            for (index, level) in Level::ALL.into_iter().enumerate() {
                let count = level.attempts(skill).len();
                let key = skill.skill_id.clone();
                let label = format!("{} · {count}", level.title());
                let open = evidence.selected.as_ref() == Some(&(key.clone(), level));
                let tone = if count > 0 {
                    crate::theme::EVIDENCE_TONES[index]
                } else {
                    crate::theme::SHEET
                };
                let id = SharedString::from(format!("evidence-{key}-{}", level.title()));
                strip = strip.child(
                    self.presentation
                        .keys
                        .control(id, format!("{name}, {label}"))
                        .studio_pressed(open)
                        .aria_expanded(open)
                        .cursor_pointer()
                        .min_w(crate::theme::EVIDENCE_STOP_WIDTH)
                        .flex_1()
                        .flex()
                        .flex_col()
                        .border_1()
                        .border_color(rgb(crate::theme::BORDER))
                        .bg(rgb(crate::theme::SHEET))
                        .child(
                            div()
                                .h(crate::theme::EVIDENCE_SWATCH_HEIGHT)
                                .bg(rgb(tone))
                                .border_b_1()
                                .border_color(rgb(crate::theme::BORDER)),
                        )
                        .child(
                            div()
                                .p(crate::theme::SMALL_CONTROL_PAD_X)
                                .text_sm()
                                .child(label),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.desk.evidence.selected = (!open).then(|| (key.clone(), level));
                            cx.notify();
                        })),
                );
            }
            panel = panel.child(strip);
            if let Some((key, level)) = &evidence.selected
                && key == &skill.skill_id
            {
                if level.attempts(skill).is_empty() {
                    panel = panel.child(words(
                        "empty-evidence-level",
                        format!("{} has no drawings here yet.", name),
                    ));
                }
                for attempt in level.attempts(skill) {
                    let selected = attempt.clone();
                    let title = self.attempt_title(attempt);
                    panel = panel.child(
                        group(
                            SharedString::from(format!("study-{}", attempt.id)),
                            title.clone(),
                        )
                        .pl(crate::theme::INDENT_WIDE)
                        .border_l_2()
                        .border_color(rgb(crate::theme::LEARNER))
                        .flex()
                        .flex_col()
                        .gap(crate::theme::GAP_TIGHT)
                        .child(words("title", title.clone()))
                        .child(div().text_sm().child(words(
                            "made",
                            format!(
                                "{} · {}",
                                super::closing::made_at(
                                    crate::saved_work::lesson_of(&self.pack, attempt),
                                    &attempt.exercise_id
                                ),
                                checked(&attempt.judgment)
                            ),
                        )))
                        .child(words("question", attempt.criterion_prompt.clone()))
                        .when(!attempt.judgment.observation.is_empty(), |el| {
                            el.child(words("observation", attempt.judgment.observation.clone()))
                        })
                        .child(
                            self.link(
                                SharedString::from(format!("evidence-{}", attempt.id)),
                                format!("Open saved drawing: {title}"),
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.show_supporting_drawing(selected.clone(), cx)
                                },
                            )),
                        ),
                    );
                }
            }
            panel
        }))
    }

    /// The record form's choice of skill, when the lesson checks more than one.
    pub(super) fn criterion_choices(&self, draft: &Draft, cx: &mut Context<Self>) -> Div {
        if draft.pending.is_some() {
            return div().text_sm().child(format!(
                "{} · {}",
                source_name(&draft.attempt.judgment.source),
                outcome_name(&draft.attempt.judgment.outcome)
            ));
        }
        let lesson = crate::saved_work::lesson_of(&self.pack, &draft.attempt);
        let mut panel = div().flex().flex_col().gap(crate::theme::GAP_ROW);
        if let Some(lesson) = lesson
            && lesson.criteria.len() > 1
        {
            let mut choices = group("skill-choices", "Skill to check")
                .role(Role::RadioGroup)
                .flex()
                .flex_wrap()
                .gap(crate::theme::GAP_ROW);
            for criterion in &lesson.criteria {
                let (id, skill, prompt) = (
                    criterion.id.clone(),
                    criterion.skill.clone(),
                    criterion.prompt.clone(),
                );
                let title = self.criterion_title(criterion);
                let selected = id == draft.attempt.criterion_id;
                choices = choices.child(
                    self.choice(
                        SharedString::from(format!("criterion-{id}")),
                        title,
                        selected,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(draft) = &mut this.desk.draft {
                            draft.attempt.criterion_id = id.clone();
                            draft.attempt.skill_id = skill.clone();
                            draft.attempt.criterion_prompt = prompt.clone();
                        }
                        cx.notify();
                    })),
                );
            }
            panel = panel
                .child(div().text_sm().child("Skill to check"))
                .child(choices);
        }
        panel
    }

    /// The questions a quick save leaves for later, asked on a saved drawing.
    pub(super) fn review_controls(&self, review: &Review, cx: &mut Context<Self>) -> Stateful<Div> {
        let mut sources = group("review-sources", "Who checked it?")
            .role(Role::RadioGroup)
            .flex()
            .gap(crate::theme::GAP_ROW)
            .flex_wrap();
        for source in [
            JudgmentSource::SelfReview,
            JudgmentSource::ReaderTest,
            JudgmentSource::GeometricCheck,
        ] {
            let title = source_name(&source);
            let selected = review.source == source;
            sources = sources.child(
                self.choice(
                    SharedString::from(format!("review-source-{title}")),
                    title,
                    selected,
                )
                .when(source == JudgmentSource::SelfReview, |el| {
                    el.track_focus(&review.first)
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(review) = &mut this.desk.review {
                        review.source = source.clone();
                    }
                    cx.notify();
                })),
            );
        }
        let mut outcomes = group("review-outcomes", "What did you find?")
            .role(Role::RadioGroup)
            .flex()
            .gap(crate::theme::GAP_ROW)
            .flex_wrap();
        for outcome in [Outcome::Observed, Outcome::NotObserved, Outcome::Uncertain] {
            let title = outcome_name(&outcome);
            let selected = review.outcome.as_ref() == Some(&outcome);
            outcomes = outcomes.child(
                self.choice(
                    SharedString::from(format!("review-outcome-{title}")),
                    title,
                    selected,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(review) = &mut this.desk.review {
                        review.outcome = Some(outcome.clone());
                    }
                    cx.notify();
                })),
            );
        }
        group("review", "Answer the check")
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_ROW)
            .border_l_2()
            .border_color(rgb(crate::theme::ACCENT))
            .pl(crate::theme::INDENT)
            .child(div().text_sm().child("Who checked it?"))
            .child(sources)
            .child(div().text_sm().child("What did you find?"))
            .child(outcomes)
            .child(div().text_sm().child("What you observed"))
            .child(
                Input::new(&review.observation)
                    .aria_label("What you observed")
                    .px(px(crate::theme::INPUT_INSET)),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(crate::theme::GAP_ROW)
                    .child(
                        self.link("keep-review", "Keep answer")
                            .on_click(cx.listener(|this, _, _, cx| this.keep_review(cx))),
                    )
                    .child(self.link("cancel-review", "Not now").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.desk.review = None;
                            this.refocus = true;
                            cx.notify();
                        },
                    ))),
            )
    }

    /// A saved drawing's check: its answer, or the way to give one.
    pub(super) fn check_status(
        &self,
        saved: &SavedDrawing,
        side: &'static str,
        cx: &mut Context<Self>,
    ) -> Div {
        let judgment = &saved.attempt.judgment;
        let previous_answers = saved
            .previous_answers
            .iter()
            .enumerate()
            .map(|(index, previous)| words(("previous-check", index), earlier_answer(previous)));
        let summary = div()
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_TIGHT)
            .text_sm()
            .child(words("checked", checked(judgment)))
            .children(previous_answers);
        if !matches!(judgment.outcome, Outcome::Unreviewed | Outcome::Uncertain) {
            return summary;
        }
        if let Some(review) = self
            .desk
            .review
            .as_ref()
            .filter(|r| r.id == saved.attempt.id && r.side == side)
        {
            return summary.child(self.review_controls(review, cx));
        }
        let id = saved.attempt.id;
        let previous = judgment.clone();
        let reassessing = previous.outcome == Outcome::Uncertain;
        let label = if reassessing {
            "Reassess this check"
        } else {
            "Answer the check"
        };
        summary
            .flex()
            .flex_wrap()
            .items_center()
            .gap(crate::theme::GAP_ROW)
            .child(
                self.link(SharedString::from(format!("answer-{side}")), label)
                    .aria_label(format!("{label}: {}", self.attempt_title(&saved.attempt)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let observation = cx.new(|cx| {
                            let field = InputState::new(window, cx);
                            if reassessing {
                                field
                            } else {
                                field.default_value(previous.observation.clone())
                            }
                        });
                        let first = cx.focus_handle().tab_stop(true);
                        first.focus(window, cx);
                        this.desk.review = Some(Review {
                            id,
                            side,
                            source: JudgmentSource::SelfReview,
                            previous: previous.clone(),
                            outcome: None,
                            observation,
                            first,
                        });
                        cx.notify();
                    })),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::project_for_lesson;

    #[test]
    fn foundations_workshops_and_atlas_have_distinct_contexts() {
        let pack = studio_curriculum::Pack::load(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../content/studio"
        ))
        .unwrap();
        for (id, project) in [
            ("escher-edge", Some("escher-project")),
            ("ui-project", Some("ui-project")),
            ("atlas-block", Some("atlas-block")),
            ("mug", None),
            ("line-weight-warmup", None),
        ] {
            assert_eq!(
                project_for_lesson(pack.lesson(id).unwrap()).as_deref(),
                project
            );
        }
    }
}
