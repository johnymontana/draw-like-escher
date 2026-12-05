//! The Flat file mounts only the rows currently in view. Its small cached images are
//! disposable. Opening a sheet still reads the learner's full-size drawing.
use super::*;
use std::collections::{BTreeMap, HashMap};

#[derive(Default)]
pub(super) struct FlatFile {
    pub(super) recall: Option<super::study_recall::Recall>,
    drawers: BTreeMap<String, Vec<usize>>,
    labels: Vec<SheetLabel>,
    pub(super) find: Option<PageFind>,
    origin_find: Option<PageFind>,
    pub(super) choosing_partner: bool,
    pub(super) from_receipt: bool,
    columns: std::cell::Cell<usize>,
    active: String,
    previews: HashMap<Uuid, Preview>,
    scroll: UniformListScrollHandle,
    pub(super) inspecting: bool,
    pub(super) focus_sheet: bool,
    pub(super) tools_open: bool,
}

#[derive(Clone, Default)]
struct SheetLabel {
    title: String,
    details: String,
    search: String,
    page: String,
}

impl SheetLabel {
    fn matches(&self, query: &str) -> bool {
        let numeric = query
            .strip_prefix("page ")
            .or_else(|| query.strip_prefix("p. "))
            .unwrap_or(query)
            .trim();
        if !numeric.is_empty() && numeric.bytes().all(|b| b.is_ascii_digit()) {
            return self.page == numeric;
        }
        query
            .split_whitespace()
            .all(|word| self.search.contains(word))
    }
}

pub(super) struct PageFind {
    input: Entity<InputState>,
    _events: Subscription,
    query: String,
    matches: Vec<usize>,
}

impl FlatFile {
    pub(super) fn back_label(&self, closing: bool) -> &'static str {
        if self.from_receipt {
            if closing {
                "Back to pin-up"
            } else {
                "Back to lesson"
            }
        } else if self.find.is_some() {
            "Back to results"
        } else {
            "Back to drawers"
        }
    }

    pub(super) fn reset_find(&mut self) {
        self.from_receipt = false;
        self.find = None;
        self.origin_find = None;
    }

    fn visible_entries(&self) -> &[usize] {
        if let Some(find) = &self.find {
            &find.matches
        } else {
            self.drawers.get(&self.active).map_or(&[], Vec::as_slice)
        }
    }
}

enum Preview {
    Loading,
    Ready(PathBuf),
    Missing,
}

impl Player {
    pub(in crate::player) fn populated_drawer(&self) -> bool {
        self.desk.screen == Some(Screen::Sketchbook)
            && !self.desk.flat.inspecting
            && self.desk.flat.recall.is_none()
            && !self.desk.history.is_empty()
    }

    pub(in crate::player) fn browsing_sheets(&self, window: &Window) -> bool {
        self.populated_drawer() && !(self.compact_studio(window) && self.desk.flat.tools_open)
    }

    pub(in crate::player) fn drawer_scroll(&self, window: &Window) -> Option<ScrollHandle> {
        self.browsing_sheets(window)
            .then(|| self.desk.flat.scroll.0.borrow().base_handle.clone())
    }

    pub(super) fn drawer_tools_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let open = self.desk.flat.tools_open;
        self.link(
            "drawer-tools",
            if open {
                "Back to sheets"
            } else {
                "Drawers & tools"
            },
        )
        .studio_pressed(open)
        .on_click(cx.listener(|this, _, _, cx| {
            this.desk.flat.tools_open = !this.desk.flat.tools_open;
            this.desk.scroll.set_offset(Default::default());
            this.restore_focus = Some(this.presentation.keys.handle("drawer-tools", cx));
            cx.notify();
        }))
    }

    pub(super) fn index_drawers(&mut self) {
        let mut drawers = BTreeMap::<String, Vec<usize>>::new();
        let mut labels = vec![SheetLabel::default(); self.desk.history.len()];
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
            let caption = labels::own_caption(a, self.lesson_title(&a.lesson_id));
            let page = a.paper_page.as_deref().unwrap_or("").trim();
            let title = caption
                .map(str::to_owned)
                .or_else(|| (!page.is_empty()).then(|| format!("Notebook page {page}")))
                .unwrap_or_else(|| subject.clone());
            let details = if title == subject {
                dated
            } else {
                format!("{subject} · {dated}")
            };
            labels[i] = SheetLabel {
                search: format!("{title} {subject} {page}").to_lowercase(),
                title,
                details,
                page: page.to_lowercase(),
            };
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
        self.update_page_matches();
    }

    fn update_page_matches(&mut self) {
        let flat = &mut self.desk.flat;
        let Some(find) = &mut flat.find else { return };
        find.matches = (0..flat.labels.len())
            .filter(|&i| {
                (!flat.choosing_partner || Some(self.desk.history[i].attempt.id) != self.desk.sheet)
                    && flat.labels[i].matches(&find.query)
            })
            .collect();
        find.matches.sort_unstable_by_key(|&i| {
            let attempt = &self.desk.history[i].attempt;
            std::cmp::Reverse((attempt.captured_at_ms, attempt.id))
        });
    }

    fn open_page_find(&mut self, partner: bool, window: &mut Window, cx: &mut Context<Self>) {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Page, caption or lesson"));
        let events = cx.subscribe(&input, |this, input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change)
                && let Some(find) = &mut this.desk.flat.find
                && find.input == input
            {
                find.query = input.read(cx).value().trim().to_lowercase();
                this.update_page_matches();
                this.desk
                    .flat
                    .scroll
                    .scroll_to_item_strict(0, ScrollStrategy::Top);
                cx.notify();
            } else if matches!(event, InputEvent::PressEnter { .. })
                && let Some(&index) = this.desk.flat.visible_entries().first()
            {
                let key = SharedString::from(format!(
                    "flat-page-{}",
                    this.desk.history[index].attempt.id
                ));
                this.restore_focus = Some(this.presentation.keys.handle(key, cx));
                cx.notify();
            }
        });
        if partner {
            self.desk.flat.origin_find = self.desk.flat.find.take();
        }
        self.restore_focus = Some(input.focus_handle(cx));
        self.desk.flat.find = Some(PageFind {
            input,
            _events: events,
            query: String::new(),
            matches: vec![],
        });
        self.desk.flat.choosing_partner = partner;
        self.desk.flat.tools_open = false;
        self.desk.flat.inspecting = false;
        self.update_page_matches();
        self.desk
            .flat
            .scroll
            .scroll_to_item_strict(0, ScrollStrategy::Top);
        cx.notify();
    }

    pub(super) fn compare_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        self.link("flat-compare", "Compare with another drawing")
            .on_click(cx.listener(|this, _, window, cx| {
                this.open_page_find(true, window, cx);
            }))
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
        if self.desk.flat.tools_open && !self.desk.flat.inspecting {
            self.desk.flat.tools_open = false;
            self.restore_focus = Some(self.presentation.keys.handle("drawer-tools", cx));
            cx.notify();
            return true;
        }
        if self.desk.flat.inspecting && self.desk.flat.from_receipt {
            self.desk.flat.from_receipt = false;
            self.desk.screen = None;
            self.desk.review = None;
            self.desk.message = None;
            self.rooms.room = crate::player::shell::Room::Easel;
            self.presentation.desk_origin = None;
            self.restore_focus = Some(self.presentation.keys.handle("view-saved-page", cx));
            if self.closing() {
                self.load_close(cx);
            }
            cx.notify();
            return true;
        }
        if self.desk.flat.inspecting {
            self.desk.flat.inspecting = false;
            self.desk.review = None;
            if let Some(id) = self.desk.sheet.take() {
                // Direct links from the lesson may open a sheet in a different drawer.
                if self.desk.flat.find.is_none()
                    && let Some(drawing) = self.desk.history.iter().find(|d| d.attempt.id == id)
                {
                    self.desk.flat.active = drawing.attempt.skill_id.clone();
                }
                self.reveal_sheet(id, cx);
            }
        } else if self.desk.flat.choosing_partner {
            self.desk.flat.choosing_partner = false;
            self.desk.flat.find = self.desk.flat.origin_find.take();
            self.update_page_matches();
            self.desk.flat.inspecting = true;
            self.desk.scroll.set_offset(Default::default());
            self.restore_focus = Some(self.presentation.keys.handle("flat-compare", cx));
        } else if self.desk.flat.find.take().is_some() {
            self.restore_focus = Some(self.presentation.keys.handle("flat-find", cx));
        } else {
            return false;
        }
        cx.notify();
        true
    }

    fn reveal_sheet(&mut self, id: Uuid, cx: &mut Context<Self>) {
        let flat = &self.desk.flat;
        if let Some(position) = flat
            .visible_entries()
            .iter()
            .position(|&i| self.desk.history[i].attempt.id == id)
        {
            flat.scroll.scroll_to_item_strict(
                position / flat.columns.get().max(1),
                ScrollStrategy::Center,
            );
            self.restore_focus = Some(
                self.presentation
                    .keys
                    .handle(SharedString::from(format!("flat-page-{id}")), cx),
            );
        }
    }

    fn select_sheet(&mut self, id: Uuid, window: &mut Window, cx: &mut Context<Self>) {
        if self.desk.flat.choosing_partner {
            if self.desk.sheet != Some(id) {
                self.compare_sheet(id, window, cx);
            }
            return;
        }
        self.desk.review = None;
        self.desk.sheet = Some(id);
        self.desk.flat.inspecting = true;
        self.desk.flat.focus_sheet = true;
        self.desk.scroll.set_offset(Default::default());
        self.load_history(cx);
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

    fn sheet_tile(&mut self, index: usize, compact: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let drawing = &self.desk.history[index];
        let a = &drawing.attempt;
        let id = a.id;
        let SheetLabel {
            title: subject,
            details,
            ..
        } = &self.desk.flat.labels[index];
        let label = format!("{subject}, {details}");
        let preview = (!compact || a.media.is_some()).then(|| self.file_preview(a, cx));
        let medium = if a.media.is_some() {
            "Photo"
        } else {
            "Paper only"
        };
        let key = SharedString::from(format!("flat-page-{id}"));
        self.presentation.keys.handle(key.clone(), cx);
        self.presentation
            .keys
            .control(key, label)
            .cursor_pointer()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .border_1()
            .border_color(rgb(crate::theme::SHEET_EDGE))
            .bg(rgb(crate::theme::SHEET))
            .hover(|e| e.border_color(rgb(crate::theme::ACCENT)))
            .when_some(preview, |el, preview| {
                if compact {
                    el.flex_row_reverse()
                        .items_center()
                        .child(div().w(relative(0.26)).overflow_hidden().child(preview))
                } else {
                    el.child(preview)
                }
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .flex_1()
                    .px(crate::theme::CONTROL_PAD_X)
                    .py(crate::theme::LINE_ROW_PAD_Y)
                    .child(
                        div()
                            .font_family(crate::theme::DISPLAY_FAMILY)
                            .text_base()
                            .line_clamp(2)
                            .child(subject.clone()),
                    )
                    .child(div().text_xs().line_clamp(2).child(details.clone()))
                    .when(compact, |el| el.child(div().text_xs().child(medium))),
            )
            .on_click(cx.listener(move |this, _, window, cx| this.select_sheet(id, window, cx)))
    }

    pub(super) fn flat_grid(&self, compact: bool, window: &Window, cx: &mut Context<Self>) -> Div {
        let flat = &self.desk.flat;
        let room = self.room_column(window, 1180.);
        let rem = f32::from(window.rem_size());
        let columns = ((f32::from(room) / (13.0 * rem)).floor() as usize).clamp(1, 5);
        flat.columns.set(columns);
        let sheets = flat.visible_entries().len();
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
                    if compact {
                        this.desk.flat.tools_open = false;
                        this.restore_focus =
                            Some(this.presentation.keys.handle("drawer-tools", cx));
                    }
                    this.desk
                        .flat
                        .scroll
                        .scroll_to_item_strict(0, ScrollStrategy::Top);
                    cx.notify();
                }))
            }));
        let find_button = || {
            self.link("flat-find", "Find a page")
                .on_click(cx.listener(|this, _, window, cx| this.open_page_find(false, window, cx)))
        };
        let drawer = div()
            .w(room)
            .mx_auto()
            .flex()
            .flex_1()
            .min_h_0()
            .flex_col()
            .gap(crate::theme::GAP_ROW)
            .py(crate::theme::INSET_PAD);
        let drawer = if let Some(find) = &flat.find {
            let action = if flat.choosing_partner {
                "Cancel comparison"
            } else {
                "Back to drawers"
            };
            let name = if flat.choosing_partner {
                "Choose a drawing to compare"
            } else {
                "Find a page"
            };
            drawer
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(crate::theme::GAP_ROW)
                        .child(heading("find-title", 2, name).text_base())
                        .child(self.link("flat-search-back", action).on_click(cx.listener(
                            |this, _, _, cx| {
                                this.back_to_drawers(cx);
                            },
                        ))),
                )
                .child(
                    Input::new(&find.input)
                        .aria_label("Find across all drawers by page, caption or lesson"),
                )
                .when(sheets == 0, |el| {
                    el.child(status(
                        "no-page-match",
                        "No matching drawings. Try another page, caption or lesson.",
                    ))
                })
        } else if compact && flat.tools_open {
            return drawer.child(tabs);
        } else if compact {
            drawer.child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(crate::theme::GAP_TIGHT)
                    .child(
                        heading(
                            "active-drawer",
                            1,
                            format!("{} · {sheets}", self.skill_title(&flat.active)),
                        )
                        .font_family(crate::theme::DISPLAY_FAMILY)
                        .text_base(),
                    )
                    .child(find_button())
                    .child(self.drawer_tools_button(cx)),
            )
        } else {
            drawer.child(tabs.child(find_button()))
        };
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
                        .visible_entries()
                        .iter()
                        .skip(row * columns)
                        .take(columns)
                        .copied()
                        .collect::<Vec<_>>();
                    let count = indices.len();
                    let tiles = indices
                        .into_iter()
                        .map(|i| this.sheet_tile(i, compact, cx))
                        .collect::<Vec<_>>();
                    rendered.push(
                        div()
                            .flex()
                            .w_full()
                            .h(if compact {
                                crate::theme::FLAT_COMPACT_ROW_HEIGHT
                            } else {
                                crate::theme::FLAT_ROW_HEIGHT
                            })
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
        drawer.child(list)
    }

    pub(super) fn flat_index_reading(&self, compact: bool) -> (String, String) {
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
                "Sketchbook".into(),
                format!("<h1>Sketchbook</h1><p>{hint}</p>"),
            );
        }
        let flat = &self.desk.flat;
        let tools_open = compact && flat.tools_open;
        let mut body = format!(
            "<h1>Sketchbook</h1><h2>{}</h2>",
            html(&if flat.find.is_some() {
                "All drawers".to_owned()
            } else {
                self.skill_title(&flat.active)
            })
        );
        if tools_open {
            body.push_str("<p>Drawers &amp; tools. Choose a drawer, or use Back to sheets.</p>");
        } else {
            if let Some(find) = &flat.find {
                let action = if flat.choosing_partner {
                    "Choose a drawing to compare. Cancel comparison returns to your first drawing."
                } else {
                    "Find a page across all drawers."
                };
                body.push_str(&format!(
                    "<p>{action} Search by page, caption or lesson. Current search: {}.</p>",
                    html(&find.query)
                ));
                if find.matches.is_empty() {
                    body.push_str("<p>No matching drawings.</p>");
                }
            } else {
                body.push_str("<p>Open a drawing to see its notes and checks or compare it with another drawing. Find a page searches across all drawers.</p>");
            }
            let entries = flat.visible_entries();
            let count = entries.len();
            let unit = if count == 1 { "sheet" } else { "sheets" };
            body.push_str(&format!(
                "<p>{count} {unit}. Page Up and Page Down move through the list.</p><ul>"
            ));
            for &index in entries {
                self.read_sheet(index, &mut body);
            }
            body.push_str("</ul>");
        }
        body.push_str("<h2>Drawers</h2><ul>");
        for (id, entries) in &flat.drawers {
            body.push_str(&format!(
                "<li>{} · {}</li>",
                html(&self.skill_title(id)),
                entries.len()
            ));
        }
        body.push_str("</ul>");
        if tools_open {
            body.push_str("<p>Display, Backup / restore, Practice suggestions, Portfolio, Skill evidence, and Return to drawing are available in the studio.</p>");
        }
        ("Sketchbook".into(), body)
    }

    fn read_sheet(&self, index: usize, body: &mut String) {
        use crate::printing::escape_html as html;
        let SheetLabel {
            title: subject,
            details,
            ..
        } = &self.desk.flat.labels[index];
        let medium = if self.desk.history[index].attempt.media.is_some() {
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
}

#[cfg(test)]
mod tests {
    use super::SheetLabel;

    #[test]
    fn numeric_page_lookup_is_exact_and_caption_words_can_cross_the_lesson_name() {
        let label = SheetLabel {
            page: "300".into(),
            search: "winter fern margin notes the shape inside a handle 300".into(),
            ..Default::default()
        };
        for term in [
            "300",
            "p. 300",
            "page 300",
            "fern handle",
            "winter margin",
            "",
        ] {
            assert!(label.matches(term), "{term}");
        }
        for term in ["3", "30", "page 30", "winter pebble"] {
            assert!(!label.matches(term), "{term}");
        }
    }
}
