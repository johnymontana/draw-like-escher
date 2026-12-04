use super::{Player, SavedDrawing, Screen};
use crate::player::accessibility::{StudioControl, group, heading, words};
use crate::theme::rgb;
use gpui::{prelude::*, *};
use gpui_component::input::{Input, InputState};
use std::collections::BTreeSet;
use studio_library::Uuid;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Skill,
    Project,
}

#[derive(Default)]
pub(super) struct Portfolio {
    skill: Option<String>,
    project: Option<String>,
    choosing: Option<Field>,
    edition: Vec<Uuid>,
    updating: bool,
    reader: Option<(Uuid, Entity<InputState>)>,
    notes: Vec<String>,
    submitting_note: bool,
}

fn date(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .map(|value| {
            value
                .with_timezone(&chrono::Local)
                .format("%-d %B %Y")
                .to_string()
        })
        .unwrap_or_else(|| "Date unavailable".into())
}

impl Player {
    pub(in crate::player) fn open_portfolio(&mut self, cx: &mut Context<Self>) {
        self.show_screen(Screen::Portfolio);
        self.load_history(cx);
        let Some(library) = self.desk.library.clone() else {
            cx.notify();
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = library.edition().await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(ids) => this.desk.portfolio.edition = ids,
                    Err(err) => {
                        this.desk.message = Some(format!(
                            "Could not read the edition. {}",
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

    fn update_edition(&mut self, ids: Vec<Uuid>, cx: &mut Context<Self>) {
        if self.desk.portfolio.updating {
            return;
        }
        let Some(library) = self.desk.library.clone() else {
            return;
        };
        self.desk.portfolio.updating = true;
        cx.spawn(async move |this, cx| {
            let result = library.set_edition(ids.clone()).await;
            let _ = this.update(cx, |this, cx| {
                this.desk.portfolio.updating = false;
                match result {
                    Ok(()) => this.desk.portfolio.edition = ids,
                    Err(error) => {
                        this.desk.message = Some(format!(
                            "Could not save the edition order. {}",
                            crate::trouble::plain(&error)
                        ))
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn toggle_edition(&mut self, id: Uuid, cx: &mut Context<Self>) {
        let mut ids = self.desk.portfolio.edition.clone();
        if let Some(index) = ids.iter().position(|item| *item == id) {
            ids.remove(index);
        } else {
            ids.push(id);
        }
        self.update_edition(ids, cx);
    }

    fn move_study(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        let mut ids = self.desk.portfolio.edition.clone();
        if from < ids.len() && to < ids.len() {
            ids.swap(from, to);
            self.update_edition(ids, cx);
        }
    }

    fn filter_controls(&self, cx: &mut Context<Self>) -> Div {
        let filters = &self.desk.portfolio;
        let row = div()
            .flex()
            .flex_wrap()
            .gap(crate::theme::GAP_ROW)
            .child(
                self.link(
                    "skill-filter",
                    format!(
                        "Skill: {}",
                        filters
                            .skill
                            .as_deref()
                            .map_or("All".into(), |id| self.skill_title(id))
                    ),
                )
                .aria_expanded(filters.choosing == Some(Field::Skill))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.desk.portfolio.choosing = (this.desk.portfolio.choosing
                        != Some(Field::Skill))
                    .then_some(Field::Skill);
                    cx.notify();
                })),
            )
            .child(
                self.link(
                    "project-filter",
                    format!(
                        "Project: {}",
                        filters
                            .project
                            .as_deref()
                            .map_or("All".into(), |id| self.project_title(id))
                    ),
                )
                .aria_expanded(filters.choosing == Some(Field::Project))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.desk.portfolio.choosing = (this.desk.portfolio.choosing
                        != Some(Field::Project))
                    .then_some(Field::Project);
                    cx.notify();
                })),
            );
        let mut panel = div()
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_ROW)
            .child(row);
        if let Some(field) = filters.choosing {
            let values: BTreeSet<_> = self
                .desk
                .history
                .iter()
                .map(|drawing| match field {
                    Field::Skill => drawing.attempt.skill_id.clone(),
                    Field::Project => drawing
                        .attempt
                        .project_id
                        .clone()
                        .unwrap_or_else(|| "Foundations".into()),
                })
                .collect();
            let current = match field {
                Field::Skill => filters.skill.clone(),
                Field::Project => filters.project.clone(),
            };
            let mut choices = group(
                "filter-choices",
                match field {
                    Field::Skill => "Show drawings of skill",
                    Field::Project => "Show drawings of project",
                },
            )
            .role(Role::RadioGroup)
            .flex()
            .flex_wrap()
            .gap(crate::theme::GAP_ROW);
            for item in std::iter::once(None).chain(values.into_iter().map(Some)) {
                let value = item.clone().unwrap_or_else(|| "All".into());
                let label = match (&item, field) {
                    (None, _) => "All".to_owned(),
                    (Some(id), Field::Skill) => self.skill_title(id),
                    (Some(id), Field::Project) => self.project_title(id),
                };
                let chosen = item == current;
                choices = choices.child(
                    self.link(SharedString::from(format!("filter-{value}")), label)
                        .studio_choice(chosen)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            match field {
                                Field::Skill => this.desk.portfolio.skill = item.clone(),
                                Field::Project => this.desk.portfolio.project = item.clone(),
                            }
                            this.desk.portfolio.choosing = None;
                            cx.notify();
                        })),
                );
            }
            panel = panel.child(choices);
        }
        panel
    }

    fn print_studies(
        &mut self,
        cx: &mut Context<Self>,
    ) -> Option<Vec<crate::printing::PrintStudy>> {
        let studies = self
            .desk
            .portfolio
            .edition
            .iter()
            .map(|id| {
                self.desk
                    .history
                    .iter()
                    .find(|drawing| drawing.attempt.id == *id)
                    .map(|drawing| crate::printing::PrintStudy {
                        attempt: drawing.attempt.clone(),
                        title: self.printed_title(&drawing.attempt),
                        caption: self.own_caption(&drawing.attempt),
                        image: drawing.image.clone(),
                    })
            })
            .collect::<Option<Vec<_>>>();
        if studies.is_none() {
            self.desk.message =
                Some("Wait for all edition drawings to load before printing.".into());
            cx.notify();
        }
        studies
    }

    fn edition_view(&self, cx: &mut Context<Self>) -> Div {
        let ids = &self.desk.portfolio.edition;
        let mut edition = div().flex().flex_col().gap(crate::theme::GAP_ROW).child(
            heading(
                "edition-heading",
                2,
                match ids.len() {
                    1 => "Edition · 1 study".to_owned(),
                    n => format!("Edition · {n} studies"),
                },
            )
            .font_family(crate::theme::DISPLAY_FAMILY)
            .text_xl(),
        );
        edition = edition.child(self.link("atlas-booklet", "Foldable field guide").on_click(
            cx.listener(|this, _, _, cx| {
                if let Some(studies) = this.print_studies(cx) {
                    crate::atlas_booklet::open(studies, cx);
                }
            }),
        ));
        if ids.is_empty() {
            return edition.child(words(
                "edition-empty",
                "Choose drawings below in the order you want to share them.",
            ));
        }
        edition = edition.child(
            self.link("print-edition", "Print edition")
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(studies) = this.print_studies(cx) {
                        crate::printing::open_edition(studies, cx);
                    }
                })),
        );
        for (position, id) in ids.iter().copied().enumerate() {
            let Some(drawing) = self.desk.history.iter().find(|d| d.attempt.id == id) else {
                continue;
            };
            let title = self.attempt_title(&drawing.attempt);
            let place = format!("{}   {title}", position + 1);
            let row = group(SharedString::from(format!("edition-{id}")), place.clone())
                .flex()
                .items_center()
                .gap(crate::theme::GAP_ROW)
                .border_b_1()
                .border_color(rgb(crate::theme::BORDER))
                .py(crate::theme::LINE_ROW_PAD_Y)
                .child(div().flex_1().child(words("place", place)))
                .when(position > 0, |row| {
                    row.child(
                        self.link(
                            SharedString::from(format!("earlier-{id}")),
                            format!("Earlier: {title}"),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.move_study(position, position - 1, cx)
                        })),
                    )
                })
                .when(position + 1 < ids.len(), |row| {
                    row.child(
                        self.link(
                            SharedString::from(format!("later-{id}")),
                            format!("Later: {title}"),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.move_study(position, position + 1, cx)
                        })),
                    )
                })
                .child(
                    self.link(
                        SharedString::from(format!("remove-{id}")),
                        format!("Remove: {title}"),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| this.toggle_edition(id, cx))),
                );
            edition = edition.child(row);
        }
        edition
    }

    fn read_notes(&mut self, id: Uuid, window: &mut Window, cx: &mut Context<Self>) {
        let Some(library) = self.desk.library.clone() else {
            return;
        };
        let editor = cx.new(|cx| {
            InputState::new(window, cx).placeholder("What did the reader try, and what happened?")
        });
        self.desk.portfolio.reader = Some((id, editor));
        self.desk.portfolio.notes.clear();
        cx.spawn(async move |this, cx| {
            let notes = library.reader_notes(id).await;
            let _ = this.update(cx, |this, cx| {
                if this
                    .desk
                    .portfolio
                    .reader
                    .as_ref()
                    .is_some_and(|(key, _)| *key == id)
                {
                    match notes {
                        Ok(notes) => this.desk.portfolio.notes = notes,
                        Err(err) => {
                            this.desk.message = Some(format!(
                                "Could not read feedback. {}",
                                crate::trouble::plain(&err)
                            ))
                        }
                    }
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn save_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.desk.portfolio.submitting_note {
            return;
        }
        let Some((id, editor)) = &self.desk.portfolio.reader else {
            return;
        };
        let id = *id;
        let text = editor.read(cx).value().trim().to_owned();
        if text.is_empty() {
            self.desk.message = Some("Write a reader observation before saving.".into());
            cx.notify();
            return;
        }
        let Some(library) = self.desk.library.clone() else {
            return;
        };
        self.desk.portfolio.submitting_note = true;
        cx.spawn_in(window, async move |this, cx| {
            let saved = library.add_reader_note(id, text).await;
            let _ = cx.update(|window, cx| {
                this.update(cx, |this, cx| {
                    this.desk.portfolio.submitting_note = false;
                    match saved {
                        Ok(()) => {
                            if this
                                .desk
                                .portfolio
                                .reader
                                .as_ref()
                                .is_some_and(|(current, _)| *current == id)
                            {
                                this.read_notes(id, window, cx)
                            }
                        }
                        Err(err) => {
                            this.desk.message = Some(format!(
                                "Could not save the reader note. {}",
                                crate::trouble::plain(&err)
                            ))
                        }
                    }
                    cx.notify();
                })
            });
        })
        .detach();
        cx.notify();
    }

    /// A drawing's title for paper, with its calendar date rather than "today".
    fn printed_title(&self, a: &studio_library::Attempt) -> String {
        let subject = self
            .pack
            .lesson(&a.lesson_id)
            .map(|lesson| lesson.title.clone())
            .unwrap_or_else(|| super::labels::subject_from_id(&a.lesson_id));
        let number = super::labels::attempt_number(self.desk.history.iter().map(|d| &d.attempt), a);
        super::labels::dated_title(&subject, number, a.paper_page.as_deref(), a.captured_at_ms)
    }

    /// The caption the learner wrote, or none when it is an older automatic caption.
    pub(super) fn own_caption(&self, a: &studio_library::Attempt) -> Option<String> {
        let lesson = self.pack.lesson(&a.lesson_id).map(|l| l.title.as_str());
        super::labels::own_caption(a, lesson).map(str::to_owned)
    }

    /// Names drawings for the paper screens, which open from the Portfolio and the Bench and
    /// load their own drawings: titles as in the sketchbook, never a stored caption alone.
    pub(in crate::player) fn drawing_namer(&self) -> crate::paper_screens::Namer {
        pack_namer(&self.pack)
    }

    /// A project's name: its lesson's title, or the slug in plain words.
    fn project_title(&self, id: &str) -> String {
        match self.pack.lesson(id) {
            Some(lesson) => lesson.title.clone(),
            None => super::labels::subject_from_id(id),
        }
    }

    fn portfolio_row(&self, drawing: &SavedDrawing, cx: &mut Context<Self>) -> Stateful<Div> {
        let a = &drawing.attempt;
        let id = a.id;
        let example = crate::saved_work::lesson_index(&self.pack, a);
        let title = self.attempt_title(a);
        let reading = self
            .desk
            .portfolio
            .reader
            .as_ref()
            .is_some_and(|(open, _)| *open == id);
        let mut row=group(SharedString::from(format!("portfolio-{id}")), title.clone()).border_t_1().border_color(rgb(crate::theme::BORDER)).py(crate::theme::ENTRY_PAD_Y).flex().flex_col().gap(crate::theme::GAP_ROW)
            .child(heading("title", 3, title.clone()).font_family(crate::theme::DISPLAY_FAMILY).text_lg())
            .child(div().text_sm().text_color(rgb(crate::theme::LEARNER)).child(words("meta", format!("{} · {} · {}",date(a.captured_at_ms),self.skill_title(&a.skill_id),super::closing::made_at(crate::saved_work::lesson_of(&self.pack, a),&a.exercise_id)))))
            .child(div().flex().items_start().flex_wrap().gap(crate::theme::GAP_ROW)
                .child(self.link(SharedString::from(format!("portfolio-study-{id}")),format!("Open study: {title}")).on_click(cx.listener(move|this,_,_,cx|{
                    this.desk.right=Some(id);this.show_screen(Screen::Sketchbook);cx.notify();
                })))
                .child(self.link(SharedString::from(format!("portfolio-example-{id}")),format!("Worked example: {title}")).on_click(cx.listener(move|this,_,window,cx|{
                    if let Some(index)=example{
                        this.lesson=index;let stage=this.lesson().steps.iter().position(|step|step.kind==studio_curriculum::StepKind::Example).unwrap_or(0);
                        this.go_to(stage);this.leave_desk(window,cx);this.checkpoint(cx);
                    }else{this.desk.message=Some("This drawing's lesson has changed, so its worked example is no longer here. The drawing and its check are kept on the study.".into());cx.notify();}
                })))
                .child(self.link(SharedString::from(format!("edition-{id}")),format!("{}: {title}", if self.desk.portfolio.edition.contains(&id){"Remove from edition"}else{"Add to edition"}))
                    .on_click(cx.listener(move|this,_,_,cx|this.toggle_edition(id,cx))))
                .child(self.link(SharedString::from(format!("reader-{id}")),format!("Reader feedback: {title}")).aria_expanded(reading)
                    .on_click(cx.listener(move|this,_,win,cx|this.read_notes(id,win,cx)))));
        if let Some((selected, editor)) = &self.desk.portfolio.reader
            && *selected == id
        {
            row = row
                .children(
                    self.desk
                        .portfolio
                        .notes
                        .iter()
                        .enumerate()
                        .map(|(n, text)| {
                            div()
                                .border_l_2()
                                .border_color(rgb(crate::theme::QUOTE_BAR_NOTES))
                                .pl(crate::theme::INDENT)
                                .child(words(("note", n), text.clone()))
                        }),
                )
                .child(
                    Input::new(editor)
                        .aria_label("Reader note")
                        .disabled(self.desk.portfolio.submitting_note)
                        .px(px(crate::theme::INPUT_INSET)),
                )
                .child(
                    self.link("save-reader-note", "Save reader note")
                        .on_click(cx.listener(|this, _, win, cx| this.save_note(win, cx))),
                );
        }
        row
    }

    pub(super) fn portfolio_view(&self, cx: &mut Context<Self>) -> Div {
        let filters = &self.desk.portfolio;
        let visible: Vec<_> = self
            .desk
            .history
            .iter()
            .filter(|s| {
                filters
                    .skill
                    .as_ref()
                    .is_none_or(|skill| s.attempt.skill_id == *skill)
                    && filters.project.as_ref().is_none_or(|project| {
                        s.attempt.project_id.as_deref().unwrap_or("Foundations") == project
                    })
            })
            .collect();
        let panel = div()
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_BLOCK)
            .when_some(self.desk.library.clone(), |panel, library| {
                let namer = self.drawing_namer();
                panel.child(
                    self.link("paper-screens", "Paper screen prototype")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Err(err) =
                                crate::paper_screens::open(library.clone(), namer.clone(), cx)
                            {
                                this.desk.message = Some(format!(
                                    "Could not open the paper prototype. {}",
                                    crate::trouble::plain(&err)
                                ));
                                cx.notify();
                            }
                        })),
                )
            })
            .child(self.edition_view(cx))
            .child(
                heading("all-drawings", 2, "All drawings")
                    .mt(crate::theme::SECTION_SPACE)
                    .font_family(crate::theme::DISPLAY_FAMILY)
                    .text_xl(),
            )
            .child(self.filter_controls(cx));
        if self.desk.loading_history {
            return panel.child(words("loading", "Reading your drawings…"));
        }
        if visible.is_empty() {
            return panel.child(words("no-match", "No drawings match these filters."));
        }
        panel.children(
            visible
                .into_iter()
                .map(|drawing| self.portfolio_row(drawing, cx)),
        )
    }
}

/// Names drawings as the sketchbook does, for windows that load their own drawings (the paper
/// screens and the practice choices): the title with page and day, and the caption only when
/// the learner wrote one, never an older automatic caption.
pub(super) fn pack_namer(pack: &studio_curriculum::Pack) -> crate::paper_screens::Namer {
    use super::labels;
    let titles: std::collections::HashMap<String, String> = pack
        .lessons
        .iter()
        .map(|lesson| (lesson.id.clone(), lesson.title.clone()))
        .collect();
    std::rc::Rc::new(move |a, saved| {
        let lesson = titles.get(&a.lesson_id).map(String::as_str);
        let subject = lesson
            .map(str::to_owned)
            .unwrap_or_else(|| labels::subject_from_id(&a.lesson_id));
        let number = labels::attempt_number(saved, a);
        let page = a.paper_page.as_deref();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64;
        crate::paper_screens::Names {
            title: labels::title(&subject, number, page, a.captured_at_ms, now),
            printed: labels::dated_title(&subject, number, page, a.captured_at_ms),
            caption: labels::own_caption(a, lesson).map(str::to_owned),
        }
    })
}
