use super::Player;
use super::accessibility::{StudioControl, group, heading, max_offset, revealed, words};
use crate::theme::rgb;
use gpui::{prelude::*, *};
use std::{cell::Cell, rc::Rc};
use studio_curriculum::StepKind;

pub(super) struct Browser {
    pub selected: usize,
    pub scroll: ScrollHandle,
    /// The whole catalogue, header to key hint, when it scrolls as one page at large text.
    page: ScrollHandle,
    trail: Vec<(usize, Option<usize>)>,
    source: Option<usize>,
    /// The lessons listed, in catalogue order: by topic, then in the pack's order.
    entries: Vec<usize>,
    /// Set when the selection changes, so the next frame scrolls it into view.
    reveal: Rc<Cell<bool>>,
}

impl Browser {
    pub fn new(selected: usize, entries: Vec<usize>) -> Self {
        Self {
            selected,
            scroll: ScrollHandle::new(),
            page: ScrollHandle::new(),
            trail: Vec::new(),
            source: None,
            entries,
            reveal: Rc::default(),
        }
    }
}

/// The catalog as the reading view shows it: `title`, the `listed` lessons under their topic
/// headings with `selected` marked, then the selected lesson's transcript.
/// Where the catalogue's reading view opens: the selected lesson, as the catalogue shows it,
/// with the list of lessons above it for anyone who scrolls up.
pub(super) const SELECTED_LESSON: &str = "selected-lesson";

fn catalog_transcript(
    pack: &studio_curriculum::Pack,
    listed: &[usize],
    selected: usize,
    title: &str,
) -> anyhow::Result<String> {
    use crate::printing::escape_html as html;
    let lesson = &pack.lessons[selected];
    Ok(format!(
        "<h1>{}</h1><p>The selected lesson is <a href=\"#{SELECTED_LESSON}\">{}</a>. Up and Down choose a lesson, and Enter opens it.</p><nav aria-label=\"Lessons by topic\">{}</nav><article id=\"{SELECTED_LESSON}\" tabindex=\"-1\" aria-label=\"Selected lesson\">{}</article>",
        html(title),
        html(&lesson.title),
        crate::printing::lessons_by_topic(pack, listed, Some(selected), 2),
        super::accessibility::lesson_body(lesson, 0, false, 2)?
    ))
}

/// An invisible overlay that scrolls `scroll` to show its parent, which must be `relative`,
/// once after `reveal` is set: arrow keys move the selection, not focus, so focus does not
/// scroll the list.
fn reveal_when(reveal: Rc<Cell<bool>>, scroll: ScrollHandle) -> impl IntoElement {
    canvas(
        move |bounds, window, _| {
            if !reveal.take() {
                return;
            }
            if let Some(offset) = revealed(
                scroll.bounds(),
                bounds,
                scroll.offset(),
                max_offset(&scroll),
            ) {
                scroll.set_offset(offset);
                window.on_next_frame(|window, _| window.refresh());
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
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
        self.discard_easel_tool();
        if self.browser.is_none() && self.desk.screen.is_none() {
            self.presentation.catalog_origin = self.presentation.keys.opener(&self.focus);
        }
        self.quiet = false;
        self.refocus = true;
        self.rooms.room = super::shell::Room::Easel;
        self.browser = Some(Browser::new(self.lesson, self.pack.catalogue_order()));
        self.select_catalog(self.lesson, cx);
    }

    fn select_catalog(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(browser) = &mut self.browser {
            browser.selected = index;
            browser.reveal.set(true);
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
        let mut entries = self.pack.catalogue_order();
        if let Some(index) = source {
            let next = self.next_lessons(index);
            entries.retain(|lesson| next.contains(lesson));
        }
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
        let next = self.next_lessons(origin);
        let first = self
            .pack
            .catalogue_order()
            .into_iter()
            .find(|i| next.contains(i));
        if let Some(first) = first {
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

    /// The catalog's reading view: the list under its topic headings, then the selected lesson.
    /// The catalogue's reading view: its title, its body and the fragment it opens at.
    pub(super) fn catalog_reading_view(&self) -> anyhow::Result<(String, String, String)> {
        let browser = self.browser.as_ref().unwrap();
        let title = self.catalog_title();
        let body = catalog_transcript(&self.pack, &browser.entries, browser.selected, &title)?;
        Ok((title, body, SELECTED_LESSON.to_owned()))
    }

    /// "Your lessons", or the lesson whose next lessons are listed.
    fn catalog_title(&self) -> String {
        self.browser
            .as_ref()
            .and_then(|b| b.source)
            .map(|source| format!("From {}", self.pack.lessons[source].title))
            .unwrap_or_else(|| "Your lessons".into())
    }

    fn catalog_button(
        &self,
        id: &'static str,
        label: &'static str,
        primary: bool,
    ) -> Stateful<Div> {
        // A lasting focus handle, so a button reached by Tab scrolls into view when the
        // catalogue scrolls as one page.
        self.presentation
            .keys
            .control(id, label)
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

    /// One lesson in the list: a radio button that selects it.
    fn catalog_row(&self, index: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let browser = self.browser.as_ref().unwrap();
        let item = &self.pack.lessons[index];
        let active = browser.selected == index;
        // A lasting focus handle, so a press from assistive technology reaches a row
        // scrolled out of the list.
        self.presentation
            .keys
            .control(("lesson", index), item.title.clone())
            .studio_choice(active)
            .relative()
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
    }

    /// The list under topic headings, each topic a named group. The selected lesson scrolls
    /// into view, with its topic heading when it is the topic's first lesson.
    fn catalog_topics(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let browser = self.browser.as_ref().unwrap();
        let (selected, scroll) = (browser.selected, browser.scroll.clone());
        let reveal = browser.reveal.clone();
        // A row that takes focus, as a press from assistive technology gives it, scrolls into
        // view inside the list, so a row below the fold can be pressed.
        self.presentation.keys.region(Some(&scroll));
        let mut groups = Vec::new();
        for (n, group_of) in self
            .pack
            .group_by_topic(&browser.entries)
            .into_iter()
            .enumerate()
        {
            let (topic, lessons) = (group_of.topic, group_of.lessons);
            let leads = topic.is_some() && lessons.first() == Some(&selected);
            let mut rows = Vec::new();
            for index in lessons {
                let row = self.catalog_row(index, cx);
                rows.push(match index == selected && !leads {
                    true => row.child(reveal_when(reveal.clone(), scroll.clone())),
                    false => row,
                });
            }
            groups.push(match topic {
                Some(topic) => group(("topic", n), topic.title.clone())
                    .relative()
                    .child(
                        heading(("topic-heading", n), 2, topic.title.clone())
                            .px(crate::theme::CATALOG_ROW_PAD_X)
                            .pt(crate::theme::GAP_SECTION)
                            .pb(crate::theme::GAP_ROW)
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            // The list sits on the bench, where accent text is not used.
                            .text_color(rgb(crate::theme::TEXT_ON_BENCH))
                            .border_b_1()
                            .border_color(rgb(crate::theme::BORDER)),
                    )
                    .children(rows)
                    .when(leads, |el| {
                        el.child(reveal_when(reveal.clone(), scroll.clone()))
                    })
                    .into_any_element(),
                None => div().children(rows).into_any_element(),
            });
        }
        self.presentation.keys.region(None);
        groups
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
        let width = self.room_width(window);
        let rem = f32::from(window.rem_size());
        // In a narrow room, as at large text, the list stacks over the lesson's detail and the
        // whole catalogue scrolls as one page, so the header wraps and no part is clipped.
        let narrow = width / rem < 41.;
        let list_width = (width * 0.36).min(390.);
        let list_height =
            f32::from(window.viewport_size().height) * crate::theme::CATALOG_STACKED_LIST_SHARE;
        let list = div()
            .id("catalog-list")
            .track_scroll(&browser.scroll)
            .overflow_y_scroll()
            .when_else(
                narrow,
                |el| el.flex_none().max_h(px(list_height)).w_full(),
                |el| el.h_full().flex_shrink_0().w(px(list_width)),
            )
            .children(self.catalog_topics(cx));
        // Controls built from here on sit in the page when the catalogue scrolls as one.
        self.presentation
            .keys
            .region(narrow.then_some(&browser.page));
        // The lesson's detail is a sheet on the bench, a margin in from the list and the edges.
        let margin = crate::theme::GAP_BLOCK;
        let beside = if narrow { 0. } else { list_width };
        let details = div()
            .id("catalog-detail")
            .min_w_0()
            .w(px((width - beside - 2. * margin.0 * rem).max(rem)))
            .m(margin)
            .map(crate::theme::sheet)
            .when(!narrow, |el| el.overflow_y_scroll().flex_1())
            .when(narrow, |el| el.flex_none())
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
        let header = div()
            .flex_none()
            .border_b_1()
            .border_color(rgb(crate::theme::BORDER))
            .px(crate::theme::DESK_BAND_PAD_X)
            .py(crate::theme::DESK_BAND_PAD_Y)
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(crate::theme::GAP_ROW)
            .child(
                heading("catalog-title", 1, self.catalog_title())
                    .font_family(crate::theme::DISPLAY_FAMILY)
                    .text_2xl(),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(crate::theme::GAP_ROW)
                    .child(
                        self.catalog_button("print-lessons", "Print lesson list", false)
                            .on_click(cx.listener(|this, _, window, cx| {
                                crate::printing::open_lesson_list(&this.pack, window, cx)
                            })),
                    )
                    .child(
                        self.catalog_button("resume", "Return to drawing", false)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.catalog_command(CatalogCommand::Close, cx)
                            })),
                    ),
            );
        self.presentation.keys.region(None);
        let hint = div()
            .flex_none()
            .border_t_1()
            .border_color(rgb(crate::theme::BORDER))
            .px(crate::theme::DESK_BAND_PAD_X)
            .py(crate::theme::HINT_BAND_PAD_Y)
            .text_sm()
            .child("↑ ↓  Choose lesson      Enter  Open lesson      I  Independent prompt");
        if narrow {
            return div().size_full().flex().flex_col().child(
                div()
                    .id("catalog-page")
                    .track_scroll(&browser.page)
                    .overflow_y_scroll()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(header)
                    .child(list)
                    .child(details)
                    .child(hint),
            );
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(header)
            .child(div().flex_1().min_h_0().flex().child(list).child(details))
            .child(hint)
    }
}

#[cfg(test)]
mod tests {
    use studio_curriculum::Pack;

    #[test]
    fn the_catalog_reading_view_lists_lessons_under_the_catalog_topics() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/studio");
        let pack = Pack::load(root).unwrap();
        let order = pack.catalogue_order();
        let edge = pack
            .lessons
            .iter()
            .position(|l| l.id == "escher-edge")
            .unwrap();
        let html = super::catalog_transcript(&pack, &order, edge, "Your lessons").unwrap();
        // One top-level heading, topics at level 2, the selected lesson at level 2 below them.
        assert_eq!(html.matches("<h1>").count(), 1);
        // The page opens at the selected lesson, which the catalogue shows, below the list.
        let anchor = format!("<article id=\"{}\"", super::SELECTED_LESSON);
        assert_eq!(html.matches(&anchor).count(), 1);
        let article = html.find(&anchor).unwrap();
        let edge_title = crate::printing::escape_html(&pack.lessons[edge].title);
        assert!(html[article..].starts_with(&format!(
            "{anchor} tabindex=\"-1\" aria-label=\"Selected lesson\"><h2>{edge_title}</h2>"
        )));
        assert!(html.contains(&format!(
            "The selected lesson is <a href=\"#{}\">{edge_title}</a>.",
            super::SELECTED_LESSON
        )));
        assert!(html.find("Lessons by topic").unwrap() < article);
        if let Some(path) = std::env::var_os("DLE_CATALOG_READING_OUT") {
            std::fs::write(path, &html).unwrap();
        }
        let foundations = html.find(">Foundations</h2>").unwrap();
        let escher = html.find(">Escher</h2>").unwrap();
        let selected = html.find("aria-current=\"true\"").unwrap();
        assert!(foundations < escher && escher < selected);
        assert!(html.contains("<h3 id=\"stage-0\""));
        // A narrowed list, such as the lessons that use a skill, keeps only their topics.
        let maps: Vec<usize> = order
            .iter()
            .copied()
            .filter(|&i| pack.lessons[i].topic.as_deref() == Some("maps"))
            .collect();
        let html = super::catalog_transcript(&pack, &maps, maps[0], "From X").unwrap();
        assert!(html.contains(">Maps</h2>") && !html.contains(">Foundations</h2>"));
    }
}
