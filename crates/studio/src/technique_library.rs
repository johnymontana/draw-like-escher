//! Browse the pack's demonstrations without changing the learner's place on the Easel.
#[path = "illustrated_glossary.rs"]
mod glossary;
use crate::demo_player::{Source, TechniqueDemo};
use crate::player::accessibility::{WindowKeys, heading, picture, words};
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

const WARMUP_INSTRUCTIONS: &str = "Three lines, then three ellipses. Rehearse twice in the air and draw on three. Choose Play when ready, or advance the counted stills at your own pace.";

pub(crate) struct Techniques {
    pack: Arc<Pack>,
    selected: Option<Entry>,
    demo: Option<Entity<TechniqueDemo>>,
    listing: bool,
    master_study: Option<usize>,
    glossary: Option<glossary::Page>,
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
            master_study: None,
            glossary: None,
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

impl crate::tool_reading::ReadableTool for Techniques {
    fn reading(&self, cx: &App) -> crate::tool_reading::ToolReading {
        if let Some(glossary) = self.glossary {
            let mut page = crate::tool_reading::ToolReading::new("Illustrated glossary");
            match glossary {
                glossary::Page::Index => {
                    for (term, _) in self.pack.glossary() {
                        page.paragraph(&term.term);
                    }
                }
                glossary::Page::Term(index) => {
                    if let Some((term, asset)) = self.pack.glossary().nth(index) {
                        page.heading(&term.term);
                        page.paragraph(&term.definition);
                        page.image(&asset.file, &asset.description);
                        page.paragraph(&term.observation);
                        page.paragraph(&asset.attribution);
                    }
                }
            }
            return page;
        }
        if let Some(index) = self.master_study {
            let mut page = crate::tool_reading::ToolReading::new("Master studies");
            if let Some((asset, study)) = self
                .pack
                .lessons
                .iter()
                .flat_map(|unit| &unit.assets)
                .filter_map(|a| a.master_study.as_ref().map(|s| (a, s)))
                .nth(index)
            {
                page.heading(&study.title);
                page.paragraph("Copy a 5 cm detail.");
                page.image(&asset.file, &asset.description);
                page.paragraph(&study.prompt);
                page.paragraph(&asset.attribution);
                page.paragraph(&asset.rights);
                page.paragraph(&asset.source);
            }
            return page;
        }
        let mut page = crate::tool_reading::ToolReading::new(if self.warmup {
            "One-minute warm-up"
        } else {
            "Technique library"
        });
        if self.warmup {
            page.paragraph(WARMUP_INSTRUCTIONS);
        }
        if self.listing {
            for unit in self.pack.lessons.iter().filter(|l| !l.demos.is_empty()) {
                page.heading(&unit.title);
                for demo in &unit.demos {
                    page.paragraph(&demo.demonstration.title);
                }
            }
        } else if let Some(demo) = &self.demo {
            demo.read(cx).read_current(&mut page, cx);
        } else {
            page.paragraph("This lesson pack has no demonstrations.");
        }
        page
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
                    if self.glossary.is_some() {
                        "Illustrated glossary"
                    } else if self.warmup {
                        "One-minute warm-up"
                    } else {
                        "Technique library"
                    },
                )
                .font_family(theme::DISPLAY_FAMILY)
                .text_2xl(),
            );
        if let Some(page) = self.glossary {
            return self.glossary_page(body, page, window, cx);
        }
        if !self.warmup && self.master_study.is_none() && self.pack.glossary().len() > 0 {
            body = body.child(
                self.keys
                    .control("open-glossary", "Illustrated glossary", cx)
                    .map(button)
                    .self_start()
                    .child("Illustrated glossary")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.change_page(Some(glossary::Page::Index), window, cx);
                    })),
            );
        }
        let studies: Vec<_> = self
            .pack
            .lessons
            .iter()
            .flat_map(|l| &l.assets)
            .filter_map(|a| a.master_study.as_ref().map(|s| (a, s)))
            .collect();
        if !self.warmup && !studies.is_empty() {
            let reading = self.master_study.is_some();
            let label = if reading {
                "Return to techniques"
            } else {
                "Master studies"
            };
            body = body.child(
                self.keys
                    .control("master-studies", label, cx)
                    .map(button)
                    .self_start()
                    .aria_expanded(reading)
                    .child(label)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.master_study = this.master_study.is_none().then_some(0);
                        this.scroll.set_offset(Default::default());
                        cx.notify();
                    })),
            );
        }
        if let Some(selected) = self.master_study {
            let (asset, study) = studies[selected];
            let mut choices = div().flex().flex_wrap().gap(theme::GAP_ROW);
            for (i, (_, item)) in studies.iter().enumerate() {
                choices = choices.child(
                    self.keys
                        .control(
                            SharedString::from(format!("master-study-{i}")),
                            item.title.clone(),
                            cx,
                        )
                        .map(button)
                        .aria_expanded(i == selected)
                        .when(i == selected, |control| {
                            control
                                .bg(rgb(theme::PRIMARY))
                                .text_color(rgb(theme::ON_PRIMARY))
                                .hover(|el| el.bg(rgb(theme::PRIMARY_HOVER)))
                        })
                        .child(item.title.clone())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.master_study = Some(i);
                            this.scroll.set_offset(Default::default());
                            cx.notify();
                        })),
                );
            }
            let room_width = crate::player::framed_room_width(window);
            let side = (f32::from(window.viewport_size().height) * 0.44)
                .min(room_width * 0.87)
                .max(64.);
            let plate = picture("master-study-image", asset.description.clone())
                .relative()
                .w(px(side))
                .h(px(side))
                .overflow_hidden()
                .child(
                    img(asset.file.clone())
                        .absolute()
                        .inset_0()
                        .w(px(side))
                        .h(px(side))
                        .object_fit(ObjectFit::Contain),
                );
            let instructions = div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap(theme::GAP_BLOCK)
                .child(heading("master-study-title", 3, study.title.clone()).text_lg())
                .child(words("master-study-prompt", study.prompt.clone()))
                .child(
                    div()
                        .text_sm()
                        .child(words("master-study-credit", asset.attribution.clone())),
                )
                .child(
                    div()
                        .text_sm()
                        .child(words("master-study-rights", asset.rights.clone())),
                );
            return body
                .child(heading("study-collection", 2, "Copy a 5 cm detail").text_xl())
                .child(choices)
                .child(
                    div()
                        .flex()
                        .when(room_width < 640., |el| el.flex_col())
                        .gap(theme::GAP_SECTION)
                        .child(plate)
                        .child(instructions),
                )
                .child(
                    div()
                        .text_sm()
                        .child(words("master-study-source", asset.source.clone())),
                );
        }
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
            body = body.child(words("warmup-instructions", WARMUP_INSTRUCTIONS));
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
        .text_color(rgb(theme::ON_CONTROL))
        .hover(|el| el.bg(rgb(theme::HOVER_CONTROL)))
}
