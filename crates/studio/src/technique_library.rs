//! Browse the pack's demonstrations without changing the learner's place on the Easel.
use crate::demo_player::{Source, TechniqueDemo};
use crate::player::accessibility::{WindowKeys, heading, words};
use crate::theme::{self, rgb};
use gpui::{prelude::*, *};
use std::sync::Arc;
use studio_curriculum::Pack;

type Entry = (usize, usize);

fn relevant(pack: &Pack, lesson: usize, stage: usize) -> Option<Entry> {
    let origin = &pack.lessons[lesson];
    if let Some(index) = origin
        .steps
        .iter()
        .enumerate()
        .filter_map(|(n, step)| {
            let id = step.demo.as_ref()?;
            let demo = origin.demos.iter().position(|demo| &demo.id == id)?;
            Some((n.abs_diff(stage), demo))
        })
        .min_by_key(|(distance, _)| *distance)
        .map(|(_, demo)| demo)
    {
        return Some((lesson, index));
    }
    pack.lessons
        .iter()
        .enumerate()
        .filter(|(_, l)| !l.demos.is_empty())
        .max_by_key(|(i, l)| {
            (
                l.skills
                    .iter()
                    .filter(|s| origin.skills.contains(s))
                    .count(),
                std::cmp::Reverse(*i),
            )
        })
        .map(|(i, _)| (i, 0))
}

pub(crate) struct Techniques {
    pack: Arc<Pack>,
    selected: Option<Entry>,
    demo: Option<Entity<TechniqueDemo>>,
    listing: bool,
    warmup: bool,
    focus: FocusHandle,
    keys: WindowKeys,
    scroll: ScrollHandle,
}

impl Techniques {
    pub(crate) fn new(
        pack: Arc<Pack>,
        lesson: usize,
        stage: usize,
        scroll: ScrollHandle,
        cx: &mut Context<Self>,
    ) -> Self {
        let selected = relevant(&pack, lesson, stage);
        let start = selected.and_then(|(i, j)| {
            let step = pack.lessons[lesson].steps.get(stage)?;
            (i == lesson && step.demo.as_ref() == Some(&pack.lessons[i].demos[j].id))
                .then_some(step.demo_still)
                .flatten()
                .map(|n| n.saturating_sub(1))
        });
        Self::at(pack, selected, start, false, scroll, cx)
    }

    pub(crate) fn warmup(
        pack: Arc<Pack>,
        entry: Entry,
        scroll: ScrollHandle,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::at(pack, Some(entry), None, true, scroll, cx)
    }

    fn at(
        pack: Arc<Pack>,
        selected: Option<Entry>,
        start: Option<usize>,
        warmup: bool,
        scroll: ScrollHandle,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut view = Self {
            pack,
            selected: None,
            demo: None,
            listing: false,
            warmup,
            focus: cx.focus_handle(),
            keys: WindowKeys::for_room(scroll.clone()),
            scroll,
        };
        if let Some(entry) = selected {
            view.select(entry, start, cx);
        }
        view
    }

    fn select(&mut self, entry: Entry, start: Option<usize>, cx: &mut Context<Self>) {
        let lesson = &self.pack.lessons[entry.0];
        let source = Source::for_lesson(lesson, &lesson.demos[entry.1]);
        self.demo = Some(cx.new(|cx| TechniqueDemo::new(source, start, cx)));
        self.selected = Some(entry);
        self.listing = false;
        self.scroll.set_offset(Default::default());
        cx.notify();
    }
}

impl Focusable for Techniques {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Techniques {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count: usize = self.pack.lessons.iter().map(|l| l.demos.len()).sum();
        let mut body = self
            .keys
            .embedded_frame("technique-library", &self.focus, None)
            .size_full()
            .flex()
            .flex_col()
            .p(theme::SHEET_PAD)
            .gap(theme::GAP_SECTION)
            .bg(rgb(theme::SHEET))
            .text_color(rgb(theme::TEXT))
            .child(
                heading(
                    "technique-title",
                    1,
                    if self.warmup {
                        "One-minute warm-up"
                    } else {
                        "Technique library"
                    },
                )
                .font_family(theme::DISPLAY_FAMILY)
                .text_2xl(),
            );
        let Some((lesson, index)) = self.selected else {
            return body.child(words(
                "no-techniques",
                "This lesson pack has no demonstrations.",
            ));
        };
        let label = if self.listing {
            "Return to the demonstration".to_string()
        } else {
            format!("Choose a technique · {count}")
        };
        if self.warmup {
            body = body.child(words("warmup-instructions", "Three lines, then three ellipses. Rehearse twice in the air and draw on three. Choose Play when ready, or advance the counted stills at your own pace."));
        } else {
            body = body.child(
                self.keys
                    .control("browse-techniques", label.clone(), cx)
                    .map(button)
                    .self_start()
                    .aria_expanded(self.listing)
                    .child(label)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.listing = !this.listing;
                        this.scroll.set_offset(Default::default());
                        cx.notify();
                    })),
            );
        }
        if self.listing {
            for (i, unit) in self
                .pack
                .lessons
                .iter()
                .enumerate()
                .filter(|(_, l)| !l.demos.is_empty())
            {
                body =
                    body.child(heading(("technique-lesson", i), 2, unit.title.clone()).text_xl());
                for (j, demo) in unit.demos.iter().enumerate() {
                    let title = &demo.demonstration.title;
                    let frames =
                        demo.demonstration.stills.len() + demo.demonstration.photographs.len();
                    let text = format!("{title} · {frames} stills");
                    body = body.child(
                        self.keys
                            .control(
                                SharedString::from(format!("technique-{i}-{j}")),
                                text.clone(),
                                cx,
                            )
                            .map(button)
                            .self_start()
                            .child(text)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.select((i, j), None, cx);
                                this.focus.focus(window, cx);
                            })),
                    );
                }
            }
        } else if let Some(player) = &self.demo {
            let current = &self.pack.lessons[lesson];
            if !self.warmup {
                body = body.child(
                    div()
                        .text_sm()
                        .child(words("technique-lesson-title", current.title.clone())),
                );
            }
            let rem = f32::from(window.rem_size());
            let width = (crate::player::framed_room_width(window) - 4. * rem).max(4. * rem);
            let height = f32::from(window.viewport_size().height) * theme::TECHNIQUE_PLATE_HEIGHT;
            player.update(cx, |view, _| view.fit(width, height));
            body = body
                .child(player.clone())
                .child(div().text_sm().child(words(
                    "technique-attribution",
                    current.demos[index].attribution.clone(),
                )));
        }
        body
    }
}

fn button(el: Stateful<Div>) -> Stateful<Div> {
    el.cursor_pointer()
        .px(theme::CONTROL_PAD_X)
        .py(theme::CONTROL_PAD_Y)
        .bg(rgb(theme::CONTROL_FILL))
        .border_1()
        .border_color(rgb(theme::BORDER))
        .rounded(theme::RADIUS_CONTROL)
        .hover(|el| {
            el.bg(rgb(theme::PRIMARY_HOVER))
                .text_color(rgb(theme::ON_PRIMARY))
        })
}
