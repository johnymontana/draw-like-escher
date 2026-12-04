use crate::player::accessibility::{WindowKeys, heading, status, words};
use crate::theme::rgb;
use gpui::{prelude::*, *};
use gpui_component::{Root, input::InputState};
use std::path::PathBuf;
use studio_coach::{Cancel, ImageRole, Request, Review};
use studio_library::{Attempt, Library, RevisionNote, Uuid};

type Study = (Attempt, Option<PathBuf>);

/// `titles` names the earlier and the later drawing as the sketchbook does, and `skill` is the
/// title of the skill both practise.
pub(crate) fn open(
    earlier: Study,
    later: Study,
    titles: (String, String),
    skill: String,
    library: Library,
    cx: &mut App,
) {
    let bounds = Bounds::centered(None, size(px(780.), px(740.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: Some(TitlebarOptions {
            title: Some("Compare two studies".into()),
            ..Default::default()
        }),
        ..Default::default()
    };
    if let Err(error) = crate::open_window(cx, options, move |win, cx| {
        let focus = cx.focus_handle();
        focus.focus(win, cx);
        let view = cx.new(|cx| Comparison {
            earlier,
            later,
            titles,
            skill,
            library,
            reflection: cx.new(|cx| InputState::new(win, cx)),
            manifest: cx.new(|cx| {
                InputState::new(win, cx)
                    .default_value(std::env::var("DLE_VISION_PACK").unwrap_or_default())
            }),
            result: None,
            kept: Vec::new(),
            pending: None,
            saving: false,
            message: String::new(),
            focus,
            keys: WindowKeys::default(),
        });
        view.update(cx, |view, cx| view.history(cx));
        cx.new(|cx| Root::new(view, win, cx))
    }) {
        eprintln!("Open revision comparison: {error}");
    }
}

struct Comparison {
    earlier: Study,
    later: Study,
    titles: (String, String),
    skill: String,
    library: Library,
    reflection: Entity<InputState>,
    manifest: Entity<InputState>,
    result: Option<RevisionNote>,
    kept: Vec<RevisionNote>,
    pending: Option<Cancel>,
    saving: bool,
    message: String,
    focus: FocusHandle,
    keys: WindowKeys,
}

impl Drop for Comparison {
    fn drop(&mut self) {
        if let Some(signal) = &self.pending {
            signal.cancel();
        }
    }
}

impl Comparison {
    fn history(&mut self, cx: &mut Context<Self>) {
        let (first, second) = (self.earlier.0.id, self.later.0.id);
        let library = self.library.clone();
        cx.spawn(async move |this, cx| {
            let history = library.revision_notes(first, second).await;
            let _ = this.update(cx, |view, cx| {
                match history {
                    Ok(notes) => {
                        for note in notes {
                            if !view.kept.iter().any(|r| r.id == note.id) {
                                view.kept.push(note);
                            }
                        }
                    }
                    Err(e) => {
                        view.message = format!("Could not read the notes for these studies. {e}")
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn reveal(&mut self, cx: &mut Context<Self>) {
        let reflection = self.reflection.read(cx).value().trim().to_owned();
        if reflection.is_empty() {
            self.message =
                "Write what changed, or describe what you cannot tell from the two pages.".into();
        } else {
            self.message.clear();
            let later = &self.later.0;
            self.result = Some(RevisionNote {
                id: Uuid::new_v4(),
                earlier: self.earlier.0.id,
                later: later.id,
                skill: later.skill_id.clone(),
                criterion_key: format!(
                    "{}/{}/{}",
                    later.lesson_id, later.version, later.criterion_id
                ),
                reflection,
                comparison: format!(
                    "{} Locate the same feature on each page. Trace it with a finger and describe one difference you can point to, or record that the difference is unclear.",
                    later.criterion_prompt
                ),
                model: None,
                model_artifacts: None,
            });
        }
        cx.notify();
    }

    fn model(&mut self, cx: &mut Context<Self>) {
        if self.pending.is_some() || self.saving {
            return;
        }
        let (Some((reference, drawing)), Some(note)) = (
            self.earlier.1.as_ref().zip(self.later.1.as_ref()),
            self.result.as_ref(),
        ) else {
            return;
        };
        let path = self.manifest.read(cx).value();
        if path.trim().is_empty() {
            self.message = "Choose the local coach model file to compare the photographs.".into();
            cx.notify();
            return;
        }
        let request = Request {
            manifest: path.trim().into(),
            drawing: drawing.clone(),
            reference: Some(reference.clone()),
            role: ImageRole::EarlierStudy,
            criterion: self.later.0.criterion_prompt.clone(),
            intent: note.reflection.clone(),
        };
        let cancel = Cancel::default();
        self.pending = Some(cancel.clone());
        self.message = "Comparing the two photographs on this computer…".into();
        let task = cx
            .background_executor()
            .spawn(async move { studio_coach::review(&request, &cancel) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                view.pending = None;
                match result {
                    Ok(Review::Feedback {
                        advice,
                        model,
                        weights_hash,
                        projector_hash,
                    }) => {
                        if let Some(note) = &mut view.result {
                            note.comparison = format!(
                                "{}\n{}\n{}",
                                advice.observation, advice.experiment, advice.check
                            );
                            note.model = Some(model);
                            note.model_artifacts = Some([weights_hash, projector_hash]);
                        }
                        view.message =
                            "Check the suggested change against both pages before keeping it."
                                .into();
                    }
                    Ok(Review::ClearerView(reason) | Review::AuthoredCheck(reason)) => {
                        view.message = reason
                    }
                    Err(e) => view.message = format!("Local comparison ended. {e}"),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn keep(&mut self, cx: &mut Context<Self>) {
        let Some(note) = self.result.clone() else {
            return;
        };
        if self.pending.is_some() || self.saving {
            return;
        }
        self.saving = true;
        let library = self.library.clone();
        cx.spawn(async move |this, cx| {
            let result = library.keep_revision_note(note.clone()).await;
            let _ = this.update(cx, |view, cx| {
                view.saving = false;
                match result {
                    Ok(()) => {
                        if !view.kept.iter().any(|r| r.id == note.id) {
                            view.kept.push(note);
                        }
                        view.result = None;
                        view.message = "Saved with these two studies.".into();
                    }
                    Err(e) => view.message = format!("Could not save the comparison. {e}"),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}

fn action(keys: &WindowKeys, label: &'static str, cx: &mut App) -> Stateful<Div> {
    keys.control(label, label, cx)
        .px(crate::theme::CONTROL_PAD_X)
        .py(crate::theme::CONTROL_PAD_Y)
        .rounded(crate::theme::RADIUS_CONTROL)
        .border_1()
        .border_color(rgb(crate::theme::BORDER_REVIEW))
        .cursor_pointer()
        .child(label)
}
fn study(label: &'static str, title: &str, (_, image): &Study) -> Div {
    // `min_w_0` lets a long title wrap inside its half of the row.
    let mut card = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(crate::theme::GAP_TIGHT)
        .child(div().font_weight(FontWeight::BOLD).child(label))
        .child(title.to_owned());
    if let Some(path) = image {
        card = card.child(
            img(path.clone())
                .w_full()
                .h(px(135.))
                .object_fit(ObjectFit::Contain),
        );
    }
    card
}
fn note_view(note: &RevisionNote) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(crate::theme::GAP_TIGHT)
        .child(
            div()
                .italic()
                .child(format!("Your observation · {}", note.reflection)),
        )
        .child(
            div().font_weight(FontWeight::BOLD).child(
                note.model
                    .as_ref()
                    .map(|_| "Experimental comparison by the local coach".to_owned())
                    .unwrap_or_else(|| "Authored paper comparison".into()),
            ),
        )
        .child(note.comparison.clone())
}
impl Render for Comparison {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut body = div()
            .p(crate::theme::WINDOW_PAD)
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_BLOCK)
            .child(
                heading("compare-title", 1, "Compare two studies")
                    .text_3xl()
                    .font_family(crate::theme::DISPLAY_FAMILY),
            )
            .child(words(
                "compare-skill",
                format!("Both practise {}", self.skill),
            ))
            .child(
                div()
                    .flex()
                    .gap(crate::theme::GAP_BLOCK)
                    .child(study("Earlier", &self.titles.0, &self.earlier))
                    .child(study("Later", &self.titles.1, &self.later)),
            );
        if let Some(note) = &self.result {
            body = body.child(note_view(note));
            if self.pending.is_some() {
                body = body.child(action(&self.keys, "Cancel image comparison", cx).on_click(
                    cx.listener(|view, _, _, _| {
                        if let Some(c) = &view.pending {
                            c.cancel();
                        }
                    }),
                ));
            } else if !self.saving {
                if self.earlier.1.is_some() && self.later.1.is_some() && note.model.is_none() {
                    body = body
                        .child("Local coach model (optional)")
                        .child(
                            self.keys
                                .field(&self.manifest, "Local coach model (optional)", cx),
                        )
                        .child(
                            action(&self.keys, "Compare photographs with local model", cx)
                                .on_click(cx.listener(|view, _, _, cx| view.model(cx))),
                        );
                }
                body = body.child(
                    div()
                        .flex()
                        .gap(crate::theme::GAP_ROW)
                        .child(
                            action(&self.keys, "Keep this note", cx)
                                .on_click(cx.listener(|view, _, _, cx| view.keep(cx))),
                        )
                        .child(action(&self.keys, "Dismiss", cx).on_click(cx.listener(
                            |view, _, _, cx| {
                                view.result = None;
                                view.message = "Comparison dismissed.".into();
                                cx.notify();
                            },
                        ))),
                );
            }
        } else {
            body = body
                .child("What do you notice when you look from the earlier study to the later one?")
                .child(self.keys.field(
                    &self.reflection,
                    "What do you notice when you look from the earlier study to the later one?",
                    cx,
                ))
                .child(
                    action(&self.keys, "Reveal comparison", cx)
                        .on_click(cx.listener(|view, _, _, cx| view.reveal(cx))),
                );
        }
        if !self.message.is_empty() {
            body = body.child(status("compare-message", self.message.clone()));
        }
        if !self.kept.is_empty() {
            body = body.child(heading("kept-heading", 2, "Kept notes for these studies").text_xl());
        }
        for note in &self.kept {
            body = body.child(
                note_view(note)
                    .pt(crate::theme::SECTION_SPACE_SMALL)
                    .border_t_1()
                    .border_color(rgb(crate::theme::BORDER_REVIEW)),
            );
        }
        self.keys
            .frame("revision-scroll", &self.focus, None)
            .size_full()
            .bg(rgb(crate::theme::SURFACE))
            .text_color(rgb(crate::theme::TEXT_REVIEW))
            .child(
                body.child(
                    action(&self.keys, "Return to sketchbook", cx)
                        .on_click(|_, win, _| win.remove_window()),
                ),
            )
    }
}
