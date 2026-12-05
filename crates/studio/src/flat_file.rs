//! The Flat file mounts only the rows currently in view. Its small cached images are
//! disposable. Opening a sheet still reads the learner's full-size drawing.
use super::*;
use std::collections::{BTreeMap, HashMap};

#[derive(Default)]
pub(super) struct FlatFile {
    pub(super) recall: Option<super::study_recall::Recall>,
    drawers: BTreeMap<String, Vec<usize>>,
    labels: Vec<(String, String)>,
    active: String,
    previews: HashMap<Uuid, Preview>,
    scroll: UniformListScrollHandle,
    pub(super) inspecting: bool,
}

enum Preview {
    Loading,
    Ready(PathBuf),
    Missing,
}

impl Player {
    pub(in crate::player) fn drawer_scroll(&self) -> Option<ScrollHandle> {
        (self.desk.screen == Some(Screen::Sketchbook)
            && !self.desk.flat.inspecting
            && self.desk.flat.recall.is_none())
        .then(|| self.desk.flat.scroll.0.borrow().base_handle.clone())
    }

    pub(super) fn index_drawers(&mut self) {
        let mut drawers = BTreeMap::<String, Vec<usize>>::new();
        let mut labels = vec![(String::new(), String::new()); self.desk.history.len()];
        let mut counts = HashMap::new();
        // Count in capture order even if the library's edition order changes.
        let mut indices = (0..self.desk.history.len()).collect::<Vec<_>>();
        indices.sort_by_key(|&i| {
            let a = &self.desk.history[i].attempt;
            (a.captured_at_ms, a.id)
        });
        for i in indices {
            let a = &self.desk.history[i].attempt;
            let count = counts.entry(&a.lesson_id).or_insert(0);
            *count += 1;
            let subject = self
                .lesson_title(&a.lesson_id)
                .map(str::to_owned)
                .unwrap_or_else(|| labels::subject_from_id(&a.lesson_id));
            let dated = labels::dated_details(*count, a.paper_page.as_deref(), a.captured_at_ms);
            labels[i] = (subject, dated);
            drawers.entry(a.skill_id.clone()).or_default().push(i);
        }
        for entries in drawers.values_mut() {
            entries.reverse();
        }
        let flat = &mut self.desk.flat;
        if !drawers.contains_key(&flat.active) {
            flat.active = self
                .desk
                .history
                .first()
                .map(|d| d.attempt.skill_id.clone())
                .unwrap_or_default();
        }
        flat.labels = labels;
        flat.drawers = drawers;
    }

    pub(super) fn show_flat_sheet(&mut self, id: Uuid, cx: &mut Context<Self>) {
        self.open_drawers(Some(id), cx);
    }

    pub(in crate::player) fn back_to_drawers(&mut self, cx: &mut Context<Self>) -> bool {
        if self.desk.flat.recall.take().is_some() {
            self.refocus = true;
            cx.notify();
            return true;
        }
        if !self.desk.flat.inspecting {
            return false;
        }
        self.desk.flat.inspecting = false;
        self.desk.review = None;
        self.desk.right = None;
        self.desk.left = None;
        self.refocus = true;
        cx.notify();
        true
    }

    fn select_sheet(&mut self, id: Uuid, window: &mut Window, cx: &mut Context<Self>) {
        self.desk.review = None;
        match self.desk.left {
            Some(first) if first == id => {
                self.desk.left = self.desk.right.take();
            }
            Some(_) => {
                self.desk.right = Some(id);
                self.show_selected_pair(window, cx);
            }
            None => self.desk.left = Some(id),
        }
        cx.notify();
    }

    fn request_preview(
        &mut self,
        id: Uuid,
        media: studio_library::MediaRef,
        cx: &mut Context<Self>,
    ) {
        let Some(library) = self.desk.library.clone() else {
            return;
        };
        if self.desk.flat.previews.contains_key(&id) {
            return;
        }
        self.desk.flat.previews.insert(id, Preview::Loading);
        cx.spawn(async move |this, cx| {
            let preview = match library.drawing_thumbnail_path(id, media).await {
                Ok(path) => Preview::Ready(path),
                Err(_) => Preview::Missing,
            };
            let _ = this.update(cx, |this, cx| {
                this.desk.flat.previews.insert(id, preview);
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn file_preview(&self, a: &Attempt, cx: &mut Context<Self>) -> Div {
        let id = a.id;
        let media = a.media.clone();
        let paper = a.paper_page.clone().unwrap_or_else(|| "Paper study".into());
        let thumb = media
            .as_ref()
            .and_then(|_| self.desk.flat.previews.get(&id));
        let preview = div()
            .relative()
            .w_full()
            .h(crate::theme::FLAT_PREVIEW_HEIGHT)
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(crate::theme::BENCH));
        if let Some(Preview::Ready(path)) = thumb {
            preview.child(
                img(path.clone())
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .object_fit(ObjectFit::Contain),
            )
        } else if matches!(thumb, Some(Preview::Missing)) {
            preview.child(div().text_sm().child("Preview unavailable"))
        } else if let Some(media) = media {
            if thumb.is_none() {
                let player = cx.weak_entity();
                cx.defer(move |cx| {
                    let _ = player.update(cx, |this, cx| this.request_preview(id, media, cx));
                });
            }
            preview.child(div().text_sm().child("Photo preview"))
        } else {
            preview.child(
                div()
                    .w(crate::theme::PAPER_PAGE_WIDTH)
                    .h(crate::theme::PAPER_PAGE_HEIGHT)
                    .bg(rgb(crate::theme::SHEET))
                    .border_1()
                    .border_color(rgb(crate::theme::SHEET_EDGE))
                    .flex()
                    .flex_col()
                    .justify_end()
                    .px(crate::theme::LINE_ROW_PAD_Y)
                    .py(crate::theme::LINE_ROW_PAD_Y)
                    .child(div().text_xs().child(paper))
                    .child(div().text_xs().child("Paper only")),
            )
        }
    }

    fn sheet_tile(&mut self, index: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let drawing = &self.desk.history[index];
        let a = &drawing.attempt;
        let id = a.id;
        let (subject, details) = self.desk.flat.labels[index].clone();
        let label = format!("{subject}, {details}");
        let selected = self.desk.left == Some(id) || self.desk.right == Some(id);
        let preview = self.file_preview(a, cx);
        let key = SharedString::from(format!("flat-page-{id}"));
        self.presentation.keys.handle(key.clone(), cx);
        self.presentation
            .keys
            .control(key, label)
            .studio_pressed(selected)
            .cursor_pointer()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .border_1()
            .border_color(rgb(if selected {
                crate::theme::ACCENT
            } else {
                crate::theme::SHEET_EDGE
            }))
            .bg(rgb(crate::theme::SHEET))
            .hover(|e| e.border_color(rgb(crate::theme::ACCENT)))
            .child(preview)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .px(crate::theme::CONTROL_PAD_X)
                    .py(crate::theme::LINE_ROW_PAD_Y)
                    .child(
                        div()
                            .font_family(crate::theme::DISPLAY_FAMILY)
                            .text_base()
                            .child(subject),
                    )
                    .child(div().text_xs().child(details))
                    .when(selected, |e| {
                        e.child(
                            div()
                                .text_xs()
                                .text_color(rgb(crate::theme::ACCENT))
                                .child("Selected"),
                        )
                    }),
            )
            .on_click(cx.listener(move |this, _, window, cx| this.select_sheet(id, window, cx)))
    }

    pub(super) fn flat_grid(&self, compact: bool, window: &Window, cx: &mut Context<Self>) -> Div {
        let flat = &self.desk.flat;
        let room = self.room_column(window, 1180.);
        let rem = f32::from(window.rem_size());
        let columns = ((f32::from(room) / (13.0 * rem)).floor() as usize).clamp(1, 5);
        let sheets = flat.drawers.get(&flat.active).map_or(0, Vec::len);
        let rows = sheets.div_ceil(columns);
        let tabs = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(crate::theme::GAP_ROW)
            .children(flat.drawers.iter().map(|(id, indices)| {
                let active = id == &flat.active;
                let skill = id.clone();
                self.choice(
                    SharedString::from(format!("drawer-{id}")),
                    format!("{} · {}", self.skill_title(id), indices.len()),
                    active,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.desk.flat.active = skill.clone();
                    this.desk
                        .flat
                        .scroll
                        .scroll_to_item_strict(0, ScrollStrategy::Top);
                    cx.notify();
                }))
            }));
        let toolbar = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(crate::theme::GAP_ROW)
            .child(words(
                "flat-instruction",
                if self.desk.right.is_some() {
                    "Two sheets selected."
                } else if self.desk.left.is_some() {
                    "Choose a second sheet to compare."
                } else {
                    "Select two sheets to compare."
                },
            ))
            .when(self.desk.right.is_some(), |el| {
                el.child(self.revision_control(cx))
            })
            .when(self.desk.left.is_some(), |el| {
                el.child(
                    self.link(
                        "flat-inspect",
                        if self.desk.right.is_some() {
                            "Inspect selected sheets"
                        } else {
                            "Open selected sheet"
                        },
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.desk.flat.inspecting = true;
                        this.refocus = true;
                        this.load_history(cx);
                        cx.notify();
                    })),
                )
                .child(
                    self.link("flat-clear", "Clear selection")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.desk.left = None;
                            this.desk.right = None;
                            cx.notify();
                        })),
                )
            });
        let drawer = div()
            .w(room)
            .mx_auto()
            .flex()
            .flex_1()
            .min_h_0()
            .flex_col()
            .gap(crate::theme::GAP_ROW)
            .py(crate::theme::INSET_PAD)
            .child(tabs)
            .child(toolbar);
        self.presentation
            .keys
            .region(Some(&flat.scroll.0.borrow().base_handle));
        let list = uniform_list(
            "flat-sheet-grid",
            rows,
            cx.processor(move |this, range, _, cx| {
                let mut rendered = vec![];
                for row in range {
                    let indices = this
                        .desk
                        .flat
                        .drawers
                        .get(&this.desk.flat.active)
                        .map(|entries| {
                            entries
                                .iter()
                                .skip(row * columns)
                                .take(columns)
                                .copied()
                                .collect::<Vec<_>>()
                        })
                        .unwrap_or_default();
                    let count = indices.len();
                    let tiles = indices
                        .into_iter()
                        .map(|i| this.sheet_tile(i, cx))
                        .collect::<Vec<_>>();
                    rendered.push(
                        div()
                            .flex()
                            .w_full()
                            .h(crate::theme::FLAT_ROW_HEIGHT)
                            .gap(crate::theme::GAP_ROW)
                            .pb(crate::theme::GAP_ROW)
                            .children(tiles)
                            .children((count..columns).map(|_| div().flex_1().min_w_0())),
                    );
                }
                rendered
            }),
        )
        .track_scroll(&flat.scroll)
        .flex_1()
        .min_h_0()
        .w_full();
        drawer.child(list).when(compact, |el| {
            el.h(window.viewport_size().height.max(px(480.)) * 0.85)
        })
    }

    pub(super) fn flat_index_reading(&self) -> (String, String) {
        use crate::printing::escape_html as html;
        if self.desk.history.is_empty() {
            let hint = if let Some(hint) = self.empty_drawer_hint() {
                format!(
                    "{} In the studio, choose {FIRST_DRAWING_ACTION}.",
                    html(&hint)
                )
            } else if let Some(message) = &self.desk.message {
                html(message)
            } else if let Some((message, _)) = &self.desk.opening_error {
                html(message)
            } else {
                "Opening your drawings…".into()
            };
            return (
                "Flat file".into(),
                format!("<h1>Flat file</h1><p>{hint}</p>"),
            );
        }
        let mut body = String::from(
            "<h1>Flat file</h1><p>Select two sheets to compare. Page Up and Page Down move through a drawer.</p>",
        );
        for (id, entries) in &self.desk.flat.drawers {
            body.push_str(&format!("<h2>{}</h2><ul>", html(&self.skill_title(id))));
            for &index in entries {
                let a = &self.desk.history[index].attempt;
                let (subject, details) = &self.desk.flat.labels[index];
                let medium = if a.media.is_some() {
                    "Photo"
                } else {
                    "Paper only"
                };
                body.push_str(&format!(
                    "<li>{}, {} · {medium}</li>",
                    html(subject),
                    html(details)
                ));
            }
            body.push_str("</ul>");
        }
        ("Flat file".into(), body)
    }
}
