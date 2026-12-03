use super::{Draft, GREEN, Player, RULE, SavedDrawing, Screen};
use gpui::{prelude::*, *};
use studio_library::{Attempt, JudgmentSource, Outcome, SkillEvidence};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Level {
    Practiced,
    Independent,
    AcrossProjects,
    Pending,
}

impl Level {
    fn title(self) -> &'static str {
        match self {
            Self::Practiced => "Practiced",
            Self::Independent => "Used independently",
            Self::AcrossProjects => "Used across projects",
            Self::Pending => "Open checks",
        }
    }

    fn attempts(self, skill: &SkillEvidence) -> &[Attempt] {
        match self {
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

pub(super) fn workshop(lesson: &str) -> Option<String> {
    let (workshop, _) = lesson.split_once('-')?;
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

fn outcome_name(outcome: &Outcome) -> &'static str {
    match outcome {
        Outcome::Observed => "Observed",
        Outcome::Uncertain => "Uncertain",
        Outcome::Unreviewed => "Unreviewed",
    }
}

impl Player {
    pub(in crate::player) fn open_evidence(&mut self, cx: &mut Context<Self>) {
        self.desk.screen = Some(Screen::Evidence);
        let Some(library) = self.desk.library.clone() else {
            cx.notify();
            return;
        };
        if self.desk.evidence.loading {
            return;
        }
        self.desk.evidence.loading = true;
        cx.spawn(async move |this, cx| {
            let result = library.progress().await;
            let _ = this.update(cx, |this, cx| {
                this.desk.evidence.loading = false;
                match result {
                    Ok(rows) => this.desk.evidence.rows = rows,
                    Err(err) => {
                        this.desk.message =
                            Some(format!("Could not open the skill checks. {err:#}"))
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn show_supporting_drawing(&mut self, attempt: Attempt, cx: &mut Context<Self>) {
        let Some(library) = self.desk.library.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = match attempt.media.clone() {
                Some(media) => library.media_path(media).await.map(Some),
                None => Ok(None),
            };
            let _ = this.update(cx, |this, cx| {
                let (image, image_error) = match result {
                    Ok(path) => (path, None),
                    Err(err) => (None, Some(format!("{err:#}"))),
                };
                let id = attempt.id;
                if !this.desk.history.iter().any(|d| d.attempt.id == id) {
                    this.desk.history.insert(
                        0,
                        SavedDrawing {
                            attempt,
                            image,
                            image_error,
                        },
                    );
                }
                this.desk.right = Some(id);
                this.desk.screen = Some(Screen::Sketchbook);
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn evidence_view(&self, cx: &mut Context<Self>) -> Div {
        let evidence = &self.desk.evidence;
        let body = div().flex().flex_col().gap_4();
        if evidence.loading {
            return body.child("Reading your skill checks…");
        }
        if evidence.rows.is_empty() {
            return body
                .child("Save a drawing and its check to see the studies behind each skill.");
        }
        body.children(evidence.rows.iter().map(|skill| {
            let name = self
                .pack
                .skills
                .iter()
                .find(|item| item.id == skill.skill_id)
                .map(|item| &item.title)
                .unwrap_or(&skill.skill_id);
            let mut panel = div()
                .flex()
                .flex_col()
                .gap_2()
                .border_b_1()
                .border_color(rgb(RULE))
                .pb_4()
                .child(
                    div()
                        .font_family(crate::theme::DISPLAY_FAMILY)
                        .text_xl()
                        .child(name.clone()),
                );
            let levels = [
                Level::Practiced,
                Level::Independent,
                Level::AcrossProjects,
                Level::Pending,
            ];
            let mut buttons = div().flex().flex_wrap().gap_2();
            for level in levels {
                let rows = level.attempts(skill);
                if rows.is_empty() {
                    continue;
                }
                let key = skill.skill_id.clone();
                let text = format!("{} · {}", level.title(), rows.len());
                buttons = buttons.child(
                    self.link(SharedString::from(format!("{key}-{}", level.title())), text)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.desk.evidence.selected = Some((key.clone(), level));
                            cx.notify();
                        })),
                );
            }
            panel = panel.child(buttons);
            if let Some((key, level)) = &evidence.selected
                && key == &skill.skill_id
            {
                for attempt in level.attempts(skill) {
                    let selected = attempt.clone();
                    panel = panel.child(
                        div()
                            .pl_4()
                            .border_l_2()
                            .border_color(rgb(GREEN))
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(attempt.caption.clone())
                            .child(div().text_sm().child(format!(
                                "{} · v{} · {} · {} · {}",
                                attempt.lesson_id,
                                attempt.version,
                                attempt.exercise_id,
                                source_name(&attempt.judgment.source),
                                outcome_name(&attempt.judgment.outcome)
                            )))
                            .child(attempt.criterion_prompt.clone())
                            .when_some(attempt.paper_page.as_ref(), |el, page| {
                                el.child(format!("Notebook · {page}"))
                            })
                            .when(!attempt.judgment.observation.is_empty(), |el| {
                                el.child(attempt.judgment.observation.clone())
                            })
                            .child(
                                self.link(
                                    SharedString::from(format!("evidence-{}", attempt.id)),
                                    "Open saved drawing",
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

    pub(super) fn judgment_controls(&self, draft: &Draft, cx: &mut Context<Self>) -> Div {
        if draft.pending.is_some() {
            return div().text_sm().child(format!(
                "{} · {}",
                source_name(&draft.attempt.judgment.source),
                outcome_name(&draft.attempt.judgment.outcome)
            ));
        }
        let lesson = self
            .pack
            .lesson(&draft.attempt.lesson_id)
            .filter(|l| l.version == draft.attempt.version);
        let mut panel = div().flex().flex_col().gap_2();
        if let Some(lesson) = lesson
            && lesson.criteria.len() > 1
        {
            let mut choices = div().flex().flex_wrap().gap_2();
            for criterion in &lesson.criteria {
                let (id, skill, prompt) = (
                    criterion.id.clone(),
                    criterion.skill.clone(),
                    criterion.prompt.clone(),
                );
                let title = self
                    .pack
                    .skills
                    .iter()
                    .find(|s| s.id == skill)
                    .map(|s| s.title.clone())
                    .unwrap_or_else(|| skill.clone());
                let selected = id == draft.attempt.criterion_id;
                choices = choices.child(
                    self.link(SharedString::from(format!("criterion-{id}")), title)
                        .when(selected, |el| el.bg(rgb(crate::theme::SELECTED)))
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
        let mut sources = div().flex().gap_2().flex_wrap();
        for source in [
            JudgmentSource::SelfReview,
            JudgmentSource::ReaderTest,
            JudgmentSource::GeometricCheck,
        ] {
            let title = source_name(&source);
            let selected = draft.attempt.judgment.source == source;
            sources = sources.child(
                self.link(title, title)
                    .when(selected, |el| el.bg(rgb(crate::theme::SELECTED)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(draft) = &mut this.desk.draft {
                            draft.attempt.judgment.source = source.clone();
                        }
                        cx.notify();
                    })),
            );
        }
        let mut outcomes = div().flex().gap_2().flex_wrap();
        for outcome in [Outcome::Unreviewed, Outcome::Observed, Outcome::Uncertain] {
            let title = outcome_name(&outcome);
            let selected = draft.attempt.judgment.outcome == outcome;
            outcomes = outcomes.child(
                self.link(title, title)
                    .when(selected, |el| el.bg(rgb(crate::theme::SELECTED)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(draft) = &mut this.desk.draft {
                            draft.attempt.judgment.outcome = outcome.clone();
                        }
                        cx.notify();
                    })),
            );
        }
        panel
            .child(div().text_sm().child("Source of check"))
            .child(sources)
            .child(div().text_sm().child("Result"))
            .child(outcomes)
    }
}

#[cfg(test)]
mod tests {
    use super::workshop;
    #[test]
    fn foundations_and_workshops_have_distinct_practice_contexts() {
        assert_eq!(workshop("escher-edge").as_deref(), Some("escher-project"));
        assert_eq!(workshop("ui-project").as_deref(), Some("ui-project"));
        assert_eq!(workshop("mug"), None);
        assert_eq!(workshop("line-weight-warmup"), None);
    }
}
