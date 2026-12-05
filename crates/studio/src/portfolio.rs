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
    guide_panels: Option<Vec<Uuid>>,
    updating: bool,
    saved_order: Vec<Uuid>,
    loaded: bool,
    page: usize,
    detail: Option<Uuid>,
    reader: Option<(Uuid, Entity<InputState>)>,
    notes: Vec<String>,
    submitting_note: bool,
}

/// Drag data names the study instead of retaining its old position in a changing wall.
#[derive(Clone)]
struct EditionDrag {
    id: Uuid,
    title: String,
}

impl Render for EditionDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .bg(rgb(crate::theme::SHEET))
            .border_1()
            .border_color(rgb(crate::theme::ACCENT))
            .px(crate::theme::CONTROL_PAD_X)
            .py(crate::theme::CONTROL_PAD_Y)
            .child(self.title.clone())
    }
}

fn move_to_slot(order: &[Uuid], from: Uuid, to: Uuid) -> Option<Vec<Uuid>> {
    let a = order.iter().position(|id| *id == from)?;
    let b = order.iter().position(|id| *id == to)?;
    if a == b {
        return None;
    }
    let mut result = order.to_owned();
    result.remove(a);
    result.insert(b, from);
    Some(result)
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
        self.desk.portfolio.guide_panels = None;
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
                    Ok(ids) if !this.desk.portfolio.loaded => {
                        this.desk.portfolio.saved_order = ids.clone();
                        this.desk.portfolio.edition = ids;
                        this.desk.portfolio.loaded = true;
                    }
                    Ok(_) => {}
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
        if !self.desk.portfolio.loaded {
            return;
        }
        self.desk.portfolio.edition = ids;
        self.flush_edition(cx);
        cx.notify();
    }

    pub(in crate::player) fn edition_saving(&self) -> bool {
        self.desk.portfolio.updating
    }

    fn flush_edition(&mut self, cx: &mut Context<Self>) {
        let wall = &mut self.desk.portfolio;
        if wall.updating || wall.edition == wall.saved_order {
            return;
        }
        let Some(library) = self.desk.library.clone() else {
            return;
        };
        wall.updating = true;
        let order = wall.edition.clone();
        cx.spawn(async move |this, cx| {
            let result = library.set_edition(order.clone()).await;
            let _ = this.update(cx, |this, cx| {
                let wall = &mut this.desk.portfolio;
                wall.updating = false;
                let success = result.is_ok();
                match result {
                    Ok(()) => wall.saved_order = order,
                    Err(error) => {
                        if wall.edition == order {
                            wall.edition = wall.saved_order.clone();
                        }
                        this.desk.message = Some(format!(
                            "Could not save the edition order. {}",
                            crate::trouble::plain(&error)
                        ));
                    }
                }
                this.flush_edition(cx);
                this.paper_edition_saved(success, cx);
                cx.notify();
            });
        })
        .detach();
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

    fn move_study(&mut self, from: Uuid, to: Uuid, cx: &mut Context<Self>) {
        if let Some(order) = move_to_slot(&self.desk.portfolio.edition, from, to) {
            self.update_edition(order, cx);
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
                        .project_context()
                        .unwrap_or("Foundations")
                        .to_owned(),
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
                            this.desk.portfolio.page = 0;
                            this.desk.portfolio.detail = None;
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
        field_guide: bool,
        cx: &mut Context<Self>,
    ) -> Option<Vec<crate::printing::PrintStudy>> {
        let wall = &self.desk.portfolio;
        let ids = if field_guide {
            wall.guide_panels.as_ref().unwrap_or(&wall.edition)
        } else {
            &wall.edition
        };
        let studies = ids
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

    fn guide_study_name(&self, id: Uuid) -> Option<String> {
        let drawing = self
            .desk
            .history
            .iter()
            .find(|drawing| drawing.attempt.id == id)?;
        let title = self.printed_title(&drawing.attempt);
        Some(match self.own_caption(&drawing.attempt) {
            Some(caption) => format!("{caption} · {title}"),
            None => title,
        })
    }

    fn focus_guide_choice(&mut self, cx: &mut Context<Self>) {
        let wall = &self.desk.portfolio;
        let Some(picks) = &wall.guide_panels else {
            return;
        };
        let next = wall.edition.iter().find(|id| !picks.contains(id));
        let target = match next {
            Some(id) if picks.len() < crate::atlas_booklet::ROLES.len() => {
                SharedString::from(format!("atlas-pick-{id}"))
            }
            _ => SharedString::from("atlas-export"),
        };
        self.restore_focus = Some(self.presentation.keys.handle(target, cx));
        cx.notify();
    }

    pub(in crate::player) fn close_guide_choices(&mut self, cx: &mut Context<Self>) -> bool {
        if self.desk.portfolio.guide_panels.take().is_none() {
            return false;
        }
        self.restore_focus = Some(self.presentation.keys.handle("atlas-booklet", cx));
        cx.notify();
        true
    }

    fn export_field_guide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wall = &mut self.desk.portfolio;
        if !wall.loaded {
            return;
        }
        if wall.guide_panels.is_none() && wall.edition.len() > crate::atlas_booklet::ROLES.len() {
            wall.guide_panels = Some(Vec::new());
            self.desk.scroll.set_offset(Default::default());
            self.focus_guide_choice(cx);
        } else if let Some(studies) = self.print_studies(true, cx) {
            crate::atlas_booklet::open(studies, window, cx);
        }
    }

    fn guide_choices(&self, picks: &[Uuid], cx: &mut Context<Self>) -> Div {
        let roles = &crate::atlas_booklet::ROLES;
        let mut page = div().flex().flex_col().gap(crate::theme::GAP_BLOCK).child(
            heading("guide-heading", 2, "Choose field guide panels")
                .font_family(crate::theme::DISPLAY_FAMILY)
                .text_xl(),
        );
        for (index, id) in picks.iter().enumerate() {
            if let Some(name) = self.guide_study_name(*id) {
                page = page.child(words(
                    ("guide-slot", index),
                    format!("{}. {} · {name}", index + 1, roles[index].0),
                ));
            }
        }
        let buttons = div()
            .flex()
            .flex_wrap()
            .gap(crate::theme::GAP_ROW)
            .child(
                self.link("atlas-cancel", "Return to portfolio")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.close_guide_choices(cx);
                    })),
            )
            .when(!picks.is_empty(), |row| {
                row.child(
                    self.link("atlas-undo", "Undo last choice")
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some(picks) = &mut this.desk.portfolio.guide_panels {
                                picks.pop();
                            }
                            this.focus_guide_choice(cx);
                        })),
                )
            })
            .child(
                self.link(
                    "atlas-export",
                    match picks.len() {
                        0 => "Export blank guide",
                        4 => "Export field guide",
                        _ => "Export with remaining panels blank",
                    },
                )
                .on_click(cx.listener(|this, _, window, cx| this.export_field_guide(window, cx))),
            );
        page = page.child(buttons);
        if let Some((role, _)) = roles.get(picks.len()) {
            page = page.child(heading(
                "guide-next",
                3,
                format!("Panel {} · {role}", picks.len() + 1),
            ));
            for &id in &self.desk.portfolio.edition {
                if !picks.contains(&id)
                    && let Some(name) = self.guide_study_name(id)
                {
                    page = page.child(
                        self.link(
                            SharedString::from(format!("atlas-pick-{id}")),
                            format!("{role} · {name}"),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(picks) = &mut this.desk.portfolio.guide_panels
                                && picks.len() < crate::atlas_booklet::ROLES.len()
                                && !picks.contains(&id)
                            {
                                picks.push(id);
                            }
                            this.focus_guide_choice(cx);
                        })),
                    );
                }
            }
        }
        page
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
        if self.desk.portfolio.loaded {
            edition =
                edition.child(self.link("atlas-booklet", "Foldable field guide").on_click(
                    cx.listener(|this, _, window, cx| this.export_field_guide(window, cx)),
                ));
        }
        if ids.is_empty() {
            return edition.child(words(
                "edition-empty",
                "Choose drawings below in the order you want to share them.",
            ));
        }
        edition = edition.child(
            self.link("print-edition", "Print edition")
                .on_click(cx.listener(|this, _, window, cx| {
                    if let Some(studies) = this.print_studies(false, cx) {
                        crate::printing::open_edition(studies, window, cx);
                    }
                })),
        );
        edition = edition.when(ids.len() >= 3 && !self.arranging_paper_screens(), |panel| {
            panel.child(
                self.link("paper-screens", "Paper screen prototype")
                    .on_click(
                        cx.listener(|this, _, window, cx| this.open_paper_screens(window, cx)),
                    ),
            )
        });
        let mut wall = div().flex().flex_wrap().gap(crate::theme::GAP_ROW);
        for (position, &id) in ids.iter().enumerate() {
            let Some(drawing) = self.desk.history.iter().find(|d| d.attempt.id == id) else {
                continue;
            };
            let title = self.attempt_title(&drawing.attempt);
            let drag = EditionDrag {
                id,
                title: title.clone(),
            };
            let mut controls = div().flex().flex_wrap().gap(crate::theme::GAP_TIGHT);
            for (direction, to) in [
                ("Earlier", position.checked_sub(1).and_then(|n| ids.get(n))),
                ("Later", ids.get(position + 1)),
            ] {
                if let Some(&to) = to {
                    controls = controls.child(
                        self.link(
                            SharedString::from(format!("wall-{direction}-{id}")),
                            direction,
                        )
                        .aria_label(format!("Move {title} {direction}"))
                        .on_click(cx.listener(move |this, _, _, cx| this.move_study(id, to, cx))),
                    );
                }
            }
            let card =
                group(
                    SharedString::from(format!("wall-{id}")),
                    format!("Edition position {}: {title}", position + 1),
                )
                .w(crate::theme::EDITION_TILE_WIDTH)
                .max_w_full()
                .flex()
                .flex_col()
                .gap(crate::theme::GAP_TIGHT)
                .bg(rgb(crate::theme::SHEET))
                .border_1()
                .border_color(rgb(crate::theme::SHEET_EDGE))
                .drag_over::<EditionDrag>(|style, _, _, _| {
                    style.border_color(rgb(crate::theme::ACCENT)).border_2()
                })
                .on_drop(cx.listener(move |this, drag: &EditionDrag, _, cx| {
                    this.move_study(drag.id, id, cx)
                }))
                .child(
                    div()
                        .id(SharedString::from(format!("edition-photo-{id}")))
                        .cursor_move()
                        .child(self.file_preview(&drawing.attempt, cx))
                        .on_drag(drag, |data, _, _, cx| cx.new(|_| data.clone())),
                )
                .child(
                    div()
                        .px(crate::theme::CONTROL_PAD_X)
                        .flex()
                        .flex_col()
                        .gap(crate::theme::GAP_TIGHT)
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(crate::theme::LEARNER))
                                .child(format!("Print position {}", position + 1)),
                        )
                        .child(
                            div()
                                .font_family(crate::theme::DISPLAY_FAMILY)
                                .child(title.clone()),
                        )
                        .child(
                            controls.child(
                                self.link(SharedString::from(format!("remove-{id}")), "Remove")
                                    .aria_label(format!("Remove {title} from edition"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.toggle_edition(id, cx)
                                    })),
                            ),
                        ),
                );
            wall = wall.child(card);
        }
        edition
            .child(words(
                "wall-help",
                "Drag a sheet onto another position, or use Earlier and Later.",
            ))
            .child(wall)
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
                    this.show_flat_sheet(id,cx);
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

    pub(super) fn edition_reading_view(&self) -> (String, String) {
        use crate::printing::escape_html as html;
        if let Some(picks) = &self.desk.portfolio.guide_panels {
            let mut body = String::from("<h1>Choose field guide panels</h1><ol>");
            for (index, (role, _)) in crate::atlas_booklet::ROLES.iter().enumerate() {
                let name = picks.get(index).and_then(|id| self.guide_study_name(*id));
                body.push_str(&format!(
                    "<li>{role} · {}</li>",
                    html(name.as_deref().unwrap_or("Blank"))
                ));
            }
            body.push_str("</ol><p>The guide uses your choices in this order. Undo last choice revises the sequence. Return to portfolio leaves the edition as you arranged it.</p>");
            if let Some((role, _)) = crate::atlas_booklet::ROLES.get(picks.len()) {
                body.push_str(&format!("<h2>Choose a study for {role}</h2><ul>"));
                for id in &self.desk.portfolio.edition {
                    if !picks.contains(id)
                        && let Some(name) = self.guide_study_name(*id)
                    {
                        body.push_str(&format!("<li>{}</li>", html(&name)));
                    }
                }
                body.push_str("</ul>");
            }
            return ("Field guide panels".into(), body);
        }
        let mut body = String::from("<h1>Your portfolio</h1>");
        if self.arranging_paper_screens() {
            body.push_str(&format!("<h2>Choose drawings for paper screens</h2><p>{}</p><p>Return to paper screens when ready.</p>", crate::paper_screens::edition_instruction(self.desk.portfolio.edition.len())));
        }
        if self.desk.loading_history {
            body.push_str("<p>Reading your drawings…</p>");
            return ("Your portfolio".into(), body);
        }
        if self.desk.history.is_empty() {
            body.push_str("<p>Save a drawing from a lesson to start your portfolio. Open lesson on Easel.</p>");
            if self.desk.portfolio.loaded {
                body.push_str("<p>Foldable field guide · blank</p>");
            }
            return ("Your portfolio".into(), body);
        }
        body.push_str("<h2>Edition order</h2>");
        let ids = &self.desk.portfolio.edition;
        if ids.is_empty() {
            body.push_str("<p>Choose drawings for the edition from the portfolio.</p>");
        } else {
            body.push_str("<p>The edition prints in this order. Drag a sheet to a new position, or focus Earlier or Later and press Enter.</p><ol>");
            for id in ids {
                if let Some(drawing) = self.desk.history.iter().find(|d| d.attempt.id == *id) {
                    body.push_str(&format!(
                        "<li>{}</li>",
                        html(&self.printed_title(&drawing.attempt))
                    ));
                }
            }
            body.push_str("</ol>");
        }
        ("Your portfolio".into(), body)
    }

    pub(super) fn portfolio_view(&self, cx: &mut Context<Self>) -> Div {
        let filters = &self.desk.portfolio;
        if let Some(picks) = &filters.guide_panels {
            return self.guide_choices(picks, cx);
        }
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
                        s.attempt.project_context().unwrap_or("Foundations") == project
                    })
            })
            .collect();
        let mut panel = div().flex().flex_col().gap(crate::theme::GAP_BLOCK);
        if self.arranging_paper_screens() {
            panel = panel
                .child(heading(
                    "setup-paper-screens",
                    2,
                    "Choose drawings for paper screens",
                ))
                .child(words(
                    "paper-progress",
                    crate::paper_screens::edition_instruction(filters.edition.len()),
                ))
                .child(
                    self.link("resume-paper-screens", "Return to paper screens")
                        .on_click(cx.listener(|this, _, _, cx| this.finish_paper_setup(cx))),
                );
        }
        if self.desk.loading_history {
            return panel.child(words("loading", "Reading your drawings…"));
        }
        if self.desk.history.is_empty() {
            return panel
                .child(words(
                    "portfolio-first-drawing",
                    "Save a drawing from a lesson to start your portfolio.",
                ))
                .child(
                    self.link("portfolio-easel", "Open lesson on Easel")
                        .on_click(cx.listener(|this, _, win, cx| {
                            this.show_room(crate::player::shell::Room::Easel, false, win, cx)
                        })),
                )
                .when(filters.loaded, |panel| {
                    panel.child(
                        self.link("atlas-booklet", "Foldable field guide · blank")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.export_field_guide(window, cx)
                            })),
                    )
                });
        }
        panel = panel
            .child(self.edition_view(cx))
            .child(
                heading("all-drawings", 2, "All drawings")
                    .mt(crate::theme::SECTION_SPACE)
                    .font_family(crate::theme::DISPLAY_FAMILY)
                    .text_xl(),
            )
            .child(self.filter_controls(cx));
        if visible.is_empty() {
            return panel.child(words("no-match", "No drawings match these filters."));
        }
        const PER_PAGE: usize = 6;
        let pages = visible.len().div_ceil(PER_PAGE);
        let page = filters.page.min(pages - 1);
        let mut picker = div().flex().flex_wrap().gap(crate::theme::GAP_ROW);
        for drawing in visible.iter().skip(page * PER_PAGE).take(PER_PAGE) {
            let a = &drawing.attempt;
            let id = a.id;
            let title = self.attempt_title(a);
            let in_edition = filters.edition.contains(&id);
            picker = picker.child(
                group(SharedString::from(format!("picker-{id}")), title.clone())
                    .w(crate::theme::EDITION_TILE_WIDTH)
                    .max_w_full()
                    .flex()
                    .flex_col()
                    .border_1()
                    .border_color(rgb(crate::theme::BORDER))
                    .child(self.file_preview(a, cx))
                    .child(
                        div()
                            .px(crate::theme::CONTROL_PAD_X)
                            .flex()
                            .flex_col()
                            .gap(crate::theme::GAP_TIGHT)
                            .child(
                                div()
                                    .font_family(crate::theme::DISPLAY_FAMILY)
                                    .child(title.clone()),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap(crate::theme::GAP_TIGHT)
                                    .child(
                                        self.link(
                                            SharedString::from(format!("pick-{id}")),
                                            if in_edition {
                                                "In edition"
                                            } else {
                                                "Add to edition"
                                            },
                                        )
                                        .studio_pressed(in_edition)
                                        .aria_label(format!(
                                            "{}: {title}",
                                            if in_edition {
                                                "Remove from edition"
                                            } else {
                                                "Add to edition"
                                            }
                                        ))
                                        .on_click(
                                            cx.listener(move |this, _, _, cx| {
                                                this.toggle_edition(id, cx)
                                            }),
                                        ),
                                    )
                                    .child(
                                        self.link(
                                            SharedString::from(format!("detail-{id}")),
                                            "Study details",
                                        )
                                        .aria_label(format!("Study details: {title}"))
                                        .on_click(
                                            cx.listener(move |this, _, _, cx| {
                                                this.desk.portfolio.detail = Some(id);
                                                this.restore_focus =
                                                    Some(this.presentation.keys.handle(
                                                        SharedString::from(format!(
                                                            "portfolio-study-{id}"
                                                        )),
                                                        cx,
                                                    ));
                                                cx.notify();
                                            }),
                                        ),
                                    ),
                            ),
                    ),
            );
        }
        let controls = div()
            .flex()
            .flex_wrap()
            .gap(crate::theme::GAP_ROW)
            .items_center()
            .child(words(
                "portfolio-page",
                format!(
                    "Drawings {}–{} of {}",
                    page * PER_PAGE + 1,
                    ((page + 1) * PER_PAGE).min(visible.len()),
                    visible.len()
                ),
            ))
            .when(page > 0, |row| {
                row.child(
                    self.link("portfolio-newer", "Newer drawings")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.desk.portfolio.page = page - 1;
                            cx.notify();
                        })),
                )
            })
            .when(page + 1 < pages, |row| {
                row.child(
                    self.link("portfolio-older", "Older drawings")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.desk.portfolio.page = page + 1;
                            cx.notify();
                        })),
                )
            });
        panel.child(controls).child(picker).when_some(
            filters
                .detail
                .and_then(|id| visible.iter().find(|d| d.attempt.id == id)),
            |panel, d| panel.child(self.portfolio_row(d, cx)),
        )
    }
}

#[cfg(test)]
mod wall_tests {
    use super::move_to_slot;
    use studio_library::Uuid;
    #[test]
    fn moving_a_sheet_places_it_in_the_target_slot_without_reversing_other_sheets() {
        let [a, b, c, d] = std::array::from_fn(|_| Uuid::new_v4());
        assert_eq!(move_to_slot(&[a, b, c, d], a, c), Some(vec![b, c, a, d]));
        assert_eq!(move_to_slot(&[a, b, c, d], d, b), Some(vec![a, d, b, c]));
        assert_eq!(move_to_slot(&[a, b], a, a), None);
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
