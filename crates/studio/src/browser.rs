use super::Player;
use super::accessibility::{StudioControl, heading, words};
use gpui::{prelude::*, *};
use studio_curriculum::StepKind;

pub(super) struct Browser {
    pub selected: usize,
    pub scroll: ScrollHandle,
    trail: Vec<(usize, Option<usize>)>,
    source: Option<usize>,
    entries: Vec<usize>,
}

impl Browser {
    pub fn new(selected: usize, total: usize) -> Self {
        Self {
            selected,
            scroll: ScrollHandle::new(),
            trail: Vec::new(),
            source: None,
            entries: (0..total).collect(),
        }
    }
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

impl Player {
    pub(super) fn show_browser(&mut self, cx: &mut Context<Self>) {
        if self.browser.is_none() && self.desk.screen.is_none() {
            self.presentation.catalog_origin = self.presentation.keys.opener(&self.focus);
        }
        self.quiet = false;
        self.refocus = true;
        self.browser = Some(Browser::new(self.lesson, self.pack.lessons.len()));
        self.select_catalog(self.lesson, cx);
    }

    fn select_catalog(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(browser) = &mut self.browser {
            browser.selected = index;
            if let Some(row) = browser.entries.iter().position(|&item| item == index) {
                browser.scroll.scroll_to_item(row);
            }
        }
        cx.notify();
    }

    fn open_catalog_lesson(&mut self, independent: bool, cx: &mut Context<Self>) {
        self.refocus = true;
        if let Some(browser) = self.browser.take() {
            self.lesson = browser.selected;
            self.go_to(if independent {
                self.lesson().steps.len()
            } else {
                0
            });
        }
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
        let entries = match source {
            Some(index) => self.next_lessons(index),
            None => (0..self.pack.lessons.len()).collect(),
        };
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
        if let Some(first) = self.next_lessons(origin).first().copied() {
            self.browser.as_mut().unwrap().trail.push(previous);
            self.change_catalog_scope(first, Some(origin), cx);
        }
    }

    fn open_reference_exercise(&mut self, cx: &mut Context<Self>) {
        let selected = self.browser.as_ref().unwrap().selected;
        let stage = self.pack.lessons[selected]
            .steps
            .iter()
            .position(|step| step.kind == StepKind::Example)
            .unwrap_or(0);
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
        let row = browser
            .entries
            .iter()
            .position(|&index| index == browser.selected)
            .unwrap_or(0);
        let adjacent = |n: usize| browser.entries[n.min(browser.entries.len() - 1)];
        match command {
            CatalogCommand::Previous => self.select_catalog(adjacent(row.saturating_sub(1)), cx),
            CatalogCommand::Next => self.select_catalog(adjacent(row + 1), cx),
            CatalogCommand::Open => self.open_catalog_lesson(false, cx),
            CatalogCommand::Independent => self.open_catalog_lesson(true, cx),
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

    fn catalog_button(
        &self,
        id: &'static str,
        label: &'static str,
        primary: bool,
    ) -> Stateful<Div> {
        div()
            .id(id)
            .studio_control(label)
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

    pub(super) fn catalog(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let browser = self.browser.as_ref().unwrap();
        let selected = browser.selected;
        let lesson = &self.pack.lessons[selected];
        let skills = lesson
            .skills
            .iter()
            .filter_map(|id| self.pack.skills.iter().find(|s| &s.id == id))
            .map(|s| s.title.as_str())
            .collect::<Vec<_>>()
            .join("  ·  ");
        let width = f32::from(window.viewport_size().width);
        let narrow = width / f32::from(window.rem_size()) < 41.;
        let list_width = (width * 0.36).min(390.);
        let list = div()
            .id("catalog-list")
            .track_scroll(&browser.scroll)
            .overflow_y_scroll()
            .when_else(
                narrow,
                |el| el.max_h(px(210.)).w_full(),
                |el| el.h_full().flex_shrink_0().w(px(list_width)),
            )
            .children(browser.entries.iter().copied().map(|index| {
                let item = &self.pack.lessons[index];
                let active = selected == index;
                // A lasting focus handle, so a press from assistive technology reaches a row
                // scrolled out of the list.
                self.presentation
                    .keys
                    .control(("lesson", index), item.title.clone())
                    .studio_choice(active)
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
            }));
        // The lesson's detail is a sheet on the bench, a margin in from the list and the edges.
        let margin = crate::theme::GAP_BLOCK;
        let details = div()
            .id("catalog-detail")
            .min_w_0()
            .when(!narrow, |el| {
                el.w(px(width
                    - list_width
                    - 2. * margin.0 * f32::from(window.rem_size())))
            })
            .m(margin)
            .map(crate::theme::sheet)
            .overflow_y_scroll()
            .flex_1()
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
                    .child(
                        div()
                            .w_full()
                            .child(words("catalog-prompt", lesson.steps[0].prompt.clone())),
                    )
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .flex_wrap()
                            .gap(crate::theme::GAP_ROW)
                            .child(self.catalog_button("open", "Open lesson", true).on_click(
                                cx.listener(|this, _, _, cx| this.open_catalog_lesson(false, cx)),
                            ))
                            .child(
                                self.catalog_button("independent", "Independent prompt", false)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.open_catalog_lesson(true, cx)
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(crate::theme::GAP_ROW)
                            .child(
                                self.catalog_button("reference-exercise", "Worked example", false)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.open_reference_exercise(cx)
                                    })),
                            )
                            .when(!self.next_lessons(selected).is_empty(), |row| {
                                row.child(
                                    self.catalog_button("next-studies", "Use this skill", false)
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
                                    Some(
                                        div()
                                            .id(("prerequisite", index))
                                            .studio_control(prerequisite.title.clone())
                                            .studio_link()
                                            .cursor_pointer()
                                            .underline()
                                            .text_color(rgb(crate::theme::ACCENT))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.follow_prerequisite(index, cx)
                                            }))
                                            .child(prerequisite.title.clone()),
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
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .border_b_1()
                    .border_color(rgb(crate::theme::BORDER))
                    .px(crate::theme::DESK_BAND_PAD_X)
                    .py(crate::theme::DESK_BAND_PAD_Y)
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        heading(
                            "catalog-title",
                            1,
                            browser
                                .source
                                .map(|source| format!("From {}", self.pack.lessons[source].title))
                                .unwrap_or_else(|| "Your lessons".into()),
                        )
                        .font_family(crate::theme::DISPLAY_FAMILY)
                        .text_2xl(),
                    )
                    .child(
                        self.catalog_button("resume", "Return to drawing", false)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.catalog_command(CatalogCommand::Close, cx)
                            })),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .when(narrow, |el| el.flex_col())
                    .child(list)
                    .child(details),
            )
            .child(
                div()
                    .border_t_1()
                    .border_color(rgb(crate::theme::BORDER))
                    .px(crate::theme::DESK_BAND_PAD_X)
                    .py(crate::theme::HINT_BAND_PAD_Y)
                    .text_sm()
                    .child("↑ ↓  Choose lesson      Enter  Open lesson      I  Independent prompt"),
            )
    }
}
