use crate::player::accessibility::{WindowKeys, heading, status, words};
use crate::theme::rgb;
use gpui::{prelude::*, *};
use gpui_component::input::InputState;
use std::path::PathBuf;
use studio_coach::{Cancel, Request, Review, workshops::Workshop};
use studio_curriculum::Lesson;
use studio_library::{Attempt, Library, SavedReview, Uuid};

pub(crate) struct SecondLook {
    criterion: String,
    workshop: Option<Workshop>,
    lesson_label: String,
    illustration: Option<PathBuf>,
    drawing: Entity<InputState>,
    reference: Entity<InputState>,
    intent: Entity<InputState>,
    pack: Entity<InputState>,
    pending: Option<Cancel>,
    result: Option<Review>,
    request_id: Uuid,
    request_intent: String,
    reference_used: bool,
    kept: Vec<SavedReview>,
    revisions: Vec<(Uuid, String)>,
    saving: bool,
    attached: std::collections::HashMap<Uuid, Vec<Uuid>>,
    status: String,
    linked: Option<(Attempt, Library)>,
    focus: FocusHandle,
    keys: WindowKeys,
}
impl Drop for SecondLook {
    fn drop(&mut self) {
        if let Some(job) = &self.pending {
            job.cancel()
        }
    }
}

impl Focusable for SecondLook {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

pub(crate) struct Subject {
    title: String,
    criterion: String,
    workshop: Option<Workshop>,
    illustration: Option<PathBuf>,
    image: Option<PathBuf>,
    linked: Option<(Attempt, Library)>,
}

impl Subject {
    pub(crate) fn lesson(lesson: &Lesson, stage: usize) -> Self {
        let check = lesson
            .steps
            .get(stage)
            .and_then(|s| s.criterion.as_deref())
            .or_else(|| (stage >= lesson.steps.len()).then_some(lesson.transfer.criterion.as_str()))
            .and_then(|id| lesson.criterion(id))
            .unwrap_or(&lesson.criteria[0]);
        Self {
            title: lesson.title.clone(),
            criterion: check.prompt.clone(),
            workshop: Workshop::for_lesson(&lesson.id),
            illustration: lesson.asset("compare").map(|asset| asset.file.clone()),
            image: None,
            linked: None,
        }
    }

    pub(crate) fn saved(
        attempt: Attempt,
        title: String,
        image: Option<PathBuf>,
        illustration: Option<PathBuf>,
        library: Library,
    ) -> Self {
        Self {
            title,
            criterion: attempt.criterion_prompt.clone(),
            workshop: Workshop::for_lesson(&attempt.lesson_id),
            illustration,
            image,
            linked: Some((attempt, library)),
        }
    }

    pub(crate) fn stage(
        self,
        keys: WindowKeys,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<SecondLook> {
        let tool = cx.new(|cx| {
            let mut field =
                |value: String| cx.new(|cx| InputState::new(window, cx).default_value(value));
            SecondLook {
                criterion: self.criterion,
                workshop: self.workshop,
                lesson_label: self.title,
                illustration: self.illustration,
                drawing: field(
                    self.image
                        .map(|p| p.display().to_string())
                        .unwrap_or_default(),
                ),
                reference: field(String::new()),
                intent: field(String::new()),
                pack: field(std::env::var("DLE_VISION_PACK").unwrap_or_default()),
                pending: None,
                result: None,
                request_id: Uuid::new_v4(),
                request_intent: String::new(),
                reference_used: false,
                kept: Vec::new(),
                revisions: Vec::new(),
                saving: false,
                attached: Default::default(),
                status: String::new(),
                linked: self.linked,
                focus: cx.focus_handle(),
                keys,
            }
        });
        tool.update(cx, |tool, cx| tool.load_kept(cx));
        tool
    }
}
/// A later drawing offered as a revision, named by when it was drawn and its page.
fn later_drawing(a: &Attempt) -> String {
    let day = chrono::DateTime::from_timestamp_millis(a.captured_at_ms)
        .map(|t| {
            t.with_timezone(&chrono::Local)
                .format("%-d %B, %H:%M")
                .to_string()
        })
        .unwrap_or_else(|| "a later day".into());
    match a.paper_page.as_deref().map(str::trim) {
        Some(page) if !page.is_empty() => format!("the drawing of {day}, page {page}"),
        _ => format!("the drawing of {day}"),
    }
}
fn button(keys: &WindowKeys, name: &'static str, cx: &mut App) -> Stateful<Div> {
    button_with_id(keys, name, name, cx)
}
/// `id` stays the same when the review button changes its label, so it keeps keyboard focus.
fn button_with_id(
    keys: &WindowKeys,
    id: &'static str,
    name: &'static str,
    cx: &mut App,
) -> Stateful<Div> {
    keys.control(id, name, cx)
        .px(crate::theme::CONTROL_PAD_X)
        .py(crate::theme::CONTROL_PAD_Y)
        .border_1()
        .border_color(rgb(crate::theme::BORDER_REVIEW_CONTROL))
        .rounded(crate::theme::RADIUS_CONTROL)
        .cursor_pointer()
        .child(name)
}
impl SecondLook {
    fn choose(&self, field: Entity<InputState>, window: &mut Window, cx: &mut Context<Self>) {
        let pick = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Choose a local file".into()),
        });
        cx.spawn_in(window, async move |this, cx| match pick.await {
            Ok(Ok(Some(paths))) => {
                if let Some(p) = paths.first() {
                    let _ = cx.update(|win, cx| {
                        field.update(cx, |f, cx| {
                            f.set_value(p.to_string_lossy().to_string(), win, cx)
                        })
                    });
                }
            }
            Ok(Ok(None)) => {}
            _ => {
                let _ = this.update(cx, |this, cx| {
                    this.status = "Enter the absolute local file path in the field.".into();
                    cx.notify()
                });
            }
        })
        .detach();
    }
    fn file_row(
        &self,
        label: &'static str,
        picker: &'static str,
        field: &Entity<InputState>,
        cx: &mut Context<Self>,
    ) -> Div {
        let field = field.clone();
        div().child(label).child(
            div()
                .flex()
                .items_center()
                .gap(crate::theme::GAP_ROW)
                .child(div().flex_1().child(self.keys.field(&field, label, cx)))
                .child(button(&self.keys, picker, cx).on_click(
                    cx.listener(move |this, _, win, cx| this.choose(field.clone(), win, cx)),
                )),
        )
    }
    fn load_kept(&mut self, cx: &mut Context<Self>) {
        let Some((attempt, library)) = self.linked.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let reviews = library.kept_reviews(attempt.id).await;
            let mut attached = std::collections::HashMap::new();
            if let Ok(rows) = &reviews {
                for r in rows {
                    if let Ok(revisions) = library.review_revisions(r.id).await {
                        attached.insert(r.id, revisions.into_iter().map(|a| a.id).collect());
                    }
                }
            }
            let history = library.history(100).await;
            let _ = this.update(cx, |this, cx| {
                this.attached = attached;
                match reviews {
                    Ok(rows) => this.kept = rows,
                    Err(e) => this.status = format!("Read kept suggestions: {e}"),
                };
                match history {
                    Ok(rows) => {
                        this.revisions = rows
                            .into_iter()
                            .filter(|a| {
                                a.id != attempt.id
                                    && a.captured_at_ms >= attempt.captured_at_ms
                                    && crate::saved_work::same_check(a, &attempt)
                            })
                            .map(|a| (a.id, later_drawing(&a)))
                            .collect()
                    }
                    Err(e) => this.status = format!("Read revision choices: {e}"),
                };
                cx.notify()
            });
        })
        .detach();
    }
    fn keep(&mut self, cx: &mut Context<Self>) {
        let Some((a, lib)) = &self.linked else { return };
        let Some(Review::Feedback {
            advice,
            model,
            weights_hash,
            projector_hash,
        }) = &self.result
        else {
            return;
        };
        if self.saving {
            return;
        }
        self.saving = true;
        let library = lib.clone();
        let record = SavedReview {
            id: self.request_id,
            attempt: a.id,
            lesson: a.lesson_id.clone(),
            version: a.version,
            criterion: a.criterion_id.clone(),
            model: model.clone(),
            weights_hash: weights_hash.clone(),
            projector_hash: projector_hash.clone(),
            matching_reference: self.reference_used,
            intent: self.request_intent.clone(),
            observation: advice.observation.clone(),
            experiment: advice.experiment.clone(),
            check: advice.check.clone(),
        };
        cx.spawn(async move |this, cx| {
            let result = library.keep_review(record.clone()).await;
            let _ = this.update(cx, |this, cx| {
                this.saving = false;
                match result {
                    Ok(()) => {
                        if !this.kept.iter().any(|r| r.id == record.id) {
                            this.kept.push(record);
                        }
                        this.result = None;
                        this.status = "Suggestion kept with this drawing.".into()
                    }
                    Err(e) => {
                        this.status =
                            format!("Could not keep suggestion: {}", crate::trouble::plain(&e))
                    }
                };
                cx.notify()
            });
        })
        .detach();
        cx.notify();
    }
    fn attach(&mut self, review: Uuid, revision: Uuid, cx: &mut Context<Self>) {
        let Some((_, lib)) = &self.linked else { return };
        let lib = lib.clone();
        cx.spawn(async move |this, cx| {
            let r = lib.link_review_revision(review, revision).await;
            let _ = this.update(cx, |this, cx| {
                this.status = match r {
                    Ok(()) => {
                        let links = this.attached.entry(review).or_default();
                        if !links.contains(&revision) {
                            links.push(revision);
                        }
                        "Revision attached to the kept suggestion.".into()
                    }
                    Err(e) => format!("Attach revision: {}", crate::trouble::plain(&e)),
                };
                cx.notify()
            });
        })
        .detach();
    }
    fn start(&mut self, cx: &mut Context<Self>) {
        if self.pending.is_some() || self.saving {
            return;
        }
        self.result = None;
        let val = |field: &Entity<InputState>| field.read(cx).value().trim().to_owned();
        let manifest = val(&self.pack);
        let drawing = val(&self.drawing);
        let reference = val(&self.reference);
        let intent = val(&self.intent);
        if manifest.is_empty() {
            self.status="Choose the local coach model to try the optional coach. The authored check is available below.".into();
            cx.notify();
            return;
        }
        if drawing.is_empty() {
            self.status = "Choose the drawing or a saved crop to review.".into();
            cx.notify();
            return;
        }
        let req = Request {
            manifest: manifest.into(),
            drawing: drawing.into(),
            reference: (!reference.is_empty()).then(|| reference.into()),
            role: studio_coach::ImageRole::SubjectReference,
            criterion: self.criterion.clone(),
            intent,
        };
        self.request_id = Uuid::new_v4();
        self.request_intent = req.intent.clone();
        self.reference_used = req.reference.is_some();
        let cancel = Cancel::default();
        self.pending = Some(cancel.clone());
        self.status = "Looking at the selected images on this computer…".into();
        let workshop = self.workshop;
        let task = cx.background_executor().spawn(async move {
            match workshop {
                Some(rubric) => studio_coach::review_workshop(&req, rubric, &cancel),
                None => studio_coach::review(&req, &cancel),
            }
        });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            let _ = this.update(cx, |this, cx| {
                this.pending = None;
                match r {
                    Ok(output) => {
                        this.status.clear();
                        this.result = Some(output)
                    }
                    Err(err) => {
                        this.status = format!(
                            "{}. The authored check is available below.",
                            crate::trouble::plain(&err)
                        )
                    }
                };
                cx.notify()
            });
        })
        .detach();
        cx.notify();
    }
}
impl crate::tool_reading::ReadableTool for SecondLook {
    fn reading(&self, cx: &App) -> crate::tool_reading::ToolReading {
        let mut page = crate::tool_reading::ToolReading::new("Review this drawing");
        page.paragraph(&self.lesson_label);
        if let Some(workshop) = self.workshop {
            page.paragraph(workshop.paper_test());
        }
        for (name, input) in [
            ("Drawing", &self.drawing),
            ("Matching reference", &self.reference),
            ("Local coach model", &self.pack),
        ] {
            let selected = !input.read(cx).value().trim().is_empty();
            page.paragraph(format!(
                "{name}: {}.",
                if selected {
                    "selected"
                } else {
                    "none selected"
                }
            ));
        }
        page.paragraph(format!(
            "What were you trying to show? {}",
            self.intent.read(cx).value()
        ));
        page.paragraph(&self.status);
        match &self.result {
            Some(Review::Feedback { advice, .. }) => {
                page.heading("Suggestion from the local coach");
                page.paragraph(&advice.observation);
                page.paragraph(&advice.experiment);
                page.paragraph(&advice.check);
            }
            Some(Review::ClearerView(message) | Review::AuthoredCheck(message)) => {
                page.paragraph(message)
            }
            None => {}
        }
        page.heading("Authored self-check");
        page.paragraph(&self.criterion);
        if let Some(image) = &self.illustration {
            page.image(image, "Self-check illustration");
        }
        for review in &self.kept {
            page.heading("Kept suggestion");
            page.paragraph(&review.observation);
            page.paragraph(&review.experiment);
            page.paragraph(&review.check);
            for (id, caption) in &self.revisions {
                if self
                    .attached
                    .get(&review.id)
                    .is_some_and(|ids| ids.contains(id))
                {
                    page.paragraph(format!("Revision attached: {caption}"));
                }
            }
        }
        page
    }
}

impl Render for SecondLook {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut body = div()
            .mx_auto()
            .w(px(crate::player::framed_room_width(window).min(740.)))
            .p(crate::theme::WINDOW_PAD)
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_BLOCK)
            .child(
                heading("review-title", 1, "Review this drawing")
                    .font_family(crate::theme::DISPLAY_FAMILY)
                    .text_3xl(),
            )
            .child(words("drawing-title", self.lesson_label.clone()))
            .child(words(
                "pilot-note",
                "This local model is a pilot. Check any suggestion against the marks on your page.",
            ))
            .child(words(
                "look-first",
                "Look at your page first. Name an edge or mark you want to investigate.",
            ))
            .when_some(self.workshop, |body, workshop| {
                body.child(words("workshop-paper-test", workshop.paper_test()))
            })
            .child(self.file_row("Drawing or saved crop", "Choose drawing", &self.drawing, cx))
            .child(self.file_row(
                "Matching reference from the same viewpoint (optional)",
                "Choose reference",
                &self.reference,
                cx,
            ))
            .child(
                div()
                    .child("What were you trying to show?")
                    .child(
                        self.keys
                            .field(&self.intent, "What were you trying to show?", cx),
                    ),
            )
            .child(self.file_row(
                "Local coach model (optional)",
                "Choose model",
                &self.pack,
                cx,
            ))
            .child(if self.pending.is_some() {
                button_with_id(&self.keys, "review", "Cancel review", cx).on_click(cx.listener(
                    |this, _, _, cx| {
                        if let Some(job) = &this.pending {
                            job.cancel()
                        }
                        this.status = "Cancelling…".into();
                        cx.notify()
                    },
                ))
            } else {
                button_with_id(&self.keys, "review", "Try experimental review", cx)
                    .on_click(cx.listener(|this, _, _, cx| this.start(cx)))
            });
        if !self.status.is_empty() {
            body = body.child(status("review-status", self.status.clone()))
        }
        match &self.result {
            Some(Review::Feedback { advice, .. }) => {
                body = body
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .child("Suggestion from the local coach"),
                    )
                    .child(advice.observation.clone())
                    .child(format!("Try this on paper. {}", advice.experiment))
                    .child(format!("Check your result. {}", advice.check));
            }
            Some(Review::ClearerView(message)) | Some(Review::AuthoredCheck(message)) => {
                body = body.child(message.clone())
            }
            None => {}
        }
        if matches!(self.result, Some(Review::Feedback { .. }))
            && self.linked.is_some()
            && !self.saving
        {
            body = body.child(
                button(&self.keys, "Keep with this drawing", cx)
                    .on_click(cx.listener(|this, _, _, cx| this.keep(cx))),
            );
        }
        if self.result.is_some() {
            body = body.child(
                button(&self.keys, "Dismiss suggestion", cx).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.result = None;
                        this.status.clear();
                        cx.notify()
                    },
                )),
            )
        }
        body = body
            .child(
                div()
                    .border_t_1()
                    .border_color(rgb(crate::theme::BORDER_REVIEW))
                    .pt(crate::theme::SECTION_SPACE)
                    .font_weight(FontWeight::BOLD)
                    .child("Authored self-check"),
            )
            .child(self.criterion.clone());
        if let Some(img_path) = &self.illustration {
            body = body.child(
                img(img_path.clone())
                    .h(px(180.))
                    .w_full()
                    .object_fit(ObjectFit::Contain),
            )
        }
        for review in &self.kept {
            let mut card = div()
                .border_t_1()
                .border_color(rgb(crate::theme::BORDER_REVIEW))
                .py(crate::theme::ENTRY_PAD_Y)
                .flex()
                .flex_col()
                .gap(crate::theme::GAP_TIGHT)
                .child("Kept suggestion")
                .child(review.observation.clone())
                .child(review.experiment.clone())
                .child(review.check.clone());
            for (revision, caption) in &self.revisions {
                let rid = review.id;
                let aid = *revision;
                if self
                    .attached
                    .get(&rid)
                    .is_some_and(|ids| ids.contains(&aid))
                {
                    card = card.child(format!("Revision attached: {caption}"));
                    continue;
                }
                let action = format!("Attach revision: {caption}");
                card = card.child(
                    self.keys
                        .control(
                            SharedString::from(format!("{rid}-{aid}")),
                            action.clone(),
                            cx,
                        )
                        .cursor_pointer()
                        .text_color(rgb(crate::theme::ACCENT_REVIEW_LINK))
                        .child(action)
                        .on_click(cx.listener(move |this, _, _, cx| this.attach(rid, aid, cx))),
                );
            }
            body = body.child(card);
        }
        self.keys
            .embedded_frame("review-scroll", &self.focus, None)
            .size_full()
            .bg(rgb(crate::theme::SURFACE))
            .text_color(rgb(crate::theme::TEXT_REVIEW))
            .child(
                body.child(button(&self.keys, "Return to drawing", cx).on_click(
                    |_, window, cx| window.dispatch_action(Box::new(crate::keymap::Dismiss), cx),
                )),
            )
    }
}

pub(crate) fn reviewable(lesson: &str) -> bool {
    lesson == "mug" || Workshop::for_lesson(lesson).is_some()
}
