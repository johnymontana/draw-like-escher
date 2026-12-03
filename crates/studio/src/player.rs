#[path = "accessibility.rs"]
pub(crate) mod accessibility;
use accessibility::{Presentation, StudioControl};
#[path = "browser.rs"]
mod browser;
#[path = "study.rs"]
mod study;
use browser::Browser;
use gpui::{prelude::*, *};
use std::time::Duration;
use studio_curriculum::{Asset, Lesson, Pack, StepKind};
use study::StudyDesk;

const PAPER: u32 = crate::theme::SURFACE;
const INK: u32 = crate::theme::TEXT;
const GREEN: u32 = crate::theme::ACCENT;
const RULE: u32 = crate::theme::BORDER;

#[derive(Clone, Copy, Debug)]
enum Command {
    Back,
    Next,
    Reveal,
    Reference,
    Return,
    Enlarge,
    Reduce,
    Play,
}

pub struct Player {
    desk: StudyDesk,
    presentation: Presentation,
    browser: Option<Browser>,
    tool_error: Option<String>,
    pack: Pack,
    lesson: usize,
    stage: usize,
    hidden: bool,
    quiet: bool,
    zoom: usize,
    playback: Option<Task<()>>,
    focus: FocusHandle,
    refocus: bool,
    scroll: ScrollHandle,
}

impl Player {
    pub fn new(pack: Pack, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window);
        let mut player = Self {
            desk: StudyDesk::default(),
            presentation: Presentation::load(cx),
            browser: None,
            tool_error: None,
            pack,
            lesson: 0,
            stage: 0,
            hidden: false,
            quiet: false,
            zoom: 0,
            playback: None,
            focus,
            refocus: false,
            scroll: ScrollHandle::new(),
        };
        player.open_library(window, cx);
        player
    }

    fn open_guides(&mut self, cx: &mut Context<Self>) {
        self.playback.take();
        let image = self
            .asset()
            .filter(|_| !self.hidden)
            .map(|a| a.file.clone());
        if let Err(err) = crate::guides::open(cx, image, self.lesson().title.clone()) {
            self.tool_error = Some(format!("Could not open the comparison guides. {err:#}"));
            cx.notify();
        }
    }

    fn terrain_lesson(&self) -> bool {
        matches!(
            self.lesson().id.as_str(),
            "maps-contours" | "maps-project" | "atlas-block"
        )
    }
    fn open_terrain(&mut self, cx: &mut Context<Self>) {
        self.playback.take();
        if let Err(error) = crate::terrain::open(cx) {
            self.tool_error = Some(format!("Could not open the terrain profile. {error:#}"));
            cx.notify();
        }
    }
    fn tile_lesson(&self) -> bool {
        matches!(
            self.lesson().id.as_str(),
            "escher-project" | "escher-tile" | "escher-pivot"
        )
    }

    fn lesson(&self) -> &Lesson {
        &self.pack.lessons[self.lesson]
    }

    fn asset(&self) -> Option<&Asset> {
        let lesson = self.lesson();
        let step = lesson.steps.get(self.stage)?;
        lesson.asset(step.asset.as_deref()?)
    }

    fn example_follows(&self) -> bool {
        let steps = &self.lesson().steps;
        steps
            .get(self.stage)
            .is_some_and(|step| step.kind == StepKind::Example)
            && steps
                .get(self.stage + 1)
                .is_some_and(|step| step.kind == StepKind::Example)
    }

    fn go_to(&mut self, stage: usize) {
        self.stage = stage.min(self.lesson().steps.len());
        self.tool_error = None;
        self.hidden = false;
        self.zoom = 0;
        self.scroll.set_offset(Default::default());
    }

    fn apply(&mut self, command: Command, window: &mut Window, cx: &mut Context<Self>) {
        // Dropping the task cancels a pending automatic advance, even if the
        // learner pauses and starts again before the original timer expires.
        let origin = self.stage;
        let was_playing = self.playback.take().is_some();
        match command {
            Command::Back if !self.quiet => self.go_to(self.stage.saturating_sub(1)),
            Command::Next if !self.quiet => self.go_to(self.stage + 1),
            Command::Reveal if !self.quiet && self.asset().is_some() => self.hidden = !self.hidden,
            Command::Reference if self.asset().is_some() && !self.hidden => {
                self.set_quiet(!self.quiet, window)
            }
            Command::Return => self.set_quiet(false, window),
            Command::Play
                if self.presentation.reduced_motion() && !self.quiet && self.example_follows() =>
            {
                self.go_to(self.stage + 1)
            }
            Command::Enlarge if self.asset().is_some() && !self.hidden => {
                self.zoom = (self.zoom + 1).min(3);
            }
            Command::Reduce => self.zoom = self.zoom.saturating_sub(1),
            Command::Play if !was_playing && !self.quiet && self.example_follows() => {
                self.playback = Some(cx.spawn(async |player, cx| {
                    loop {
                        Timer::after(Duration::from_secs(5)).await;
                        let advance = player.update(cx, |this, cx| {
                            this.go_to(this.stage + 1);
                            this.checkpoint(cx);
                            cx.notify();
                            if this.example_follows() {
                                true
                            } else {
                                this.playback.take();
                                false
                            }
                        });
                        if !matches!(advance, Ok(true)) {
                            break;
                        }
                    }
                }));
            }
            _ => {}
        }
        if origin != self.stage {
            self.checkpoint(cx);
        }
        cx.notify();
    }

    fn key_pressed(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keys = &event.keystroke;
        if self.presentation_key(keys, window, cx) {
            cx.stop_propagation();
            return;
        }
        // Focused buttons handle Enter and Space on key-up.
        if matches!(keys.key.as_str(), "space" | "enter")
            && !keys.modifiers.modified()
            && !self.focus.is_focused(window)
        {
            return;
        }
        if self.desk.screen == Some(study::Screen::Capture)
            && keys.key == "enter"
            && (keys.modifiers.control || keys.modifiers.platform)
        {
            self.save_drawing(cx);
            cx.stop_propagation();
            return;
        }
        if keys.modifiers.control || keys.modifiers.platform || keys.modifiers.alt {
            return;
        }
        if let Some(screen) = self.desk.screen {
            if screen == study::Screen::Sketchbook && keys.key == "p" {
                self.open_portfolio(cx);
                cx.stop_propagation();
                return;
            }
            if screen == study::Screen::Sketchbook && keys.key == "e" {
                self.open_evidence(cx);
                cx.stop_propagation();
                return;
            }
            if matches!(screen, study::Screen::Evidence | study::Screen::Portfolio)
                && keys.key == "b"
                && self.focus.is_focused(window)
            {
                self.open_sketchbook(cx);
                cx.stop_propagation();
                return;
            }
            if keys.key == "escape" {
                self.leave_desk(window, cx);
            }
            return;
        }
        if !self.quiet && (keys.key == "b" || (keys.key == "s" && self.browser.is_none())) {
            if keys.key == "b" {
                self.open_sketchbook(cx);
            } else {
                self.open_capture(window, cx);
            }
            cx.stop_propagation();
            return;
        }
        if self.browser.is_some() {
            self.browser_key(&keys.key, cx);
            cx.stop_propagation();
            return;
        }
        if !self.quiet && matches!(keys.key.as_str(), "l" | "escape") {
            self.show_browser(cx);
            cx.stop_propagation();
            return;
        }
        if keys.key == "g" && !self.quiet && !self.next_lessons(self.lesson).is_empty() {
            self.show_next_lessons(cx);
            cx.stop_propagation();
            return;
        }
        if keys.key == "k" && !self.quiet {
            crate::printing::open_lesson(self.lesson(), self.stage, cx);
            cx.stop_propagation();
            return;
        }
        if keys.key == "v" && !self.quiet {
            self.open_guides(cx);
            cx.stop_propagation();
            return;
        }
        if keys.key == "c" && self.lesson().id == "mug" && !self.quiet {
            self.playback.take();
            crate::coach::lesson(self.lesson(), cx);
            cx.stop_propagation();
            return;
        }
        if keys.key == "t" && self.terrain_lesson() && !self.quiet {
            self.open_terrain(cx);
            cx.stop_propagation();
            return;
        }
        if keys.key == "t" && self.tile_lesson() && !self.quiet {
            self.playback.take();
            crate::tile::open(cx);
            cx.stop_propagation();
            return;
        }
        let command = match keys.key.as_str() {
            "left" => Command::Back,
            "right" => Command::Next,
            "h" => Command::Reveal,
            "r" => Command::Reference,
            "escape" => Command::Return,
            "+" | "=" => Command::Enlarge,
            "-" => Command::Reduce,
            "space" => Command::Play,
            _ => return,
        };
        self.apply(command, window, cx);
        cx.stop_propagation();
    }

    fn button(
        &self,
        label: &'static str,
        command: Command,
        primary: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        div()
            .id(label)
            .studio_control()
            .cursor_pointer()
            .px_3()
            .py_2()
            .text_sm()
            .rounded_md()
            .border_1()
            .border_color(rgb(if primary { GREEN } else { RULE }))
            .bg(rgb(if primary { GREEN } else { PAPER }))
            .text_color(rgb(if primary { crate::theme::ON_ACCENT } else { INK }))
            .hover(|el| el.bg(rgb(if primary { crate::theme::ACCENT_HOVER } else { crate::theme::HOVER_CONTROL })))
            .on_click(cx.listener(move |this, _, window, cx| this.apply(command, window, cx)))
            .child(label)
    }

    fn reference(&self, height: f32) -> impl IntoElement {
        let asset = self.asset().expect("visible reference has an asset");
        let scale = 1. + self.zoom as f32 * 0.5;
        let caption = asset.description.clone();
        div()
            .id("reference-scroll")
            .w_full()
            .h(px(height))
            .overflow_scroll()
            .bg(rgb(crate::theme::SURFACE_STAGE))
            .child(
                img(asset.file.clone())
                    .w(relative(scale))
                    .h(px(height * scale))
                    .object_fit(ObjectFit::Contain)
                    .with_fallback(move || div().p_4().child(caption.clone()).into_any_element()),
            )
    }

    fn reference_controls(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .gap_2()
            .items_center()
            .flex_wrap()
            .when(self.zoom > 0, |row| {
                row.child(self.button("Zoom out −", Command::Reduce, false, cx))
            })
            .when(self.zoom < 3, |row| {
                row.child(self.button("Zoom in +", Command::Enlarge, false, cx))
            })
            .when(!self.quiet, |row| {
                row.child(self.button("Reference view · R", Command::Reference, false, cx))
            })
    }
}

impl Render for Player {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if std::mem::take(&mut self.refocus) {
            self.focus.focus(window);
        }
        let size = window.viewport_size();
        let text = f32::from(window.rem_size());
        let compact = f32::from(size.width) / text < 42. || f32::from(size.height) / text < 27.;
        let base = div()
            .id("paper-practice")
            .track_focus(&self.focus)
            .tab_group()
            .on_key_down(cx.listener(Self::key_pressed))
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(PAPER))
            .text_color(rgb(INK));
        let whole_page = compact && self.browser.is_none() && !self.quiet;
        let base = base.when(whole_page, |el| {
            el.block()
                .overflow_y_scroll()
                .track_scroll(if self.desk.screen.is_some() {
                    &self.desk.scroll
                } else {
                    &self.scroll
                })
        });
        let base = base.when(self.presentation.controls_open, |el| {
            el.child(self.display_controls(cx))
        });
        if self.desk.screen.is_some() {
            return base.child(self.study_view(whole_page, window, cx));
        }
        if self.browser.is_some() {
            return base.child(self.catalog(window, cx));
        }
        if self.quiet {
            return base
                .p_4()
                .gap_2()
                .child(self.reference((f32::from(window.viewport_size().height) - 90.).max(140.)))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(self.button("Return · Esc", Command::Return, true, cx))
                        .child(self.reference_controls(cx)),
                );
        }
        let lesson = self.lesson();
        let step = lesson.steps.get(self.stage);
        let (phase, prompt, criterion) = match step {
            Some(s) => (stage_name(&s.kind), &s.prompt, s.criterion.as_deref()),
            None => (
                "Independent drawing",
                &lesson.transfer.prompt,
                Some(lesson.transfer.criterion.as_str()),
            ),
        };
        let active_reference = self.asset().is_some() && !self.hidden;
        let stage = div()
            .id("stage-scroll")
            .when(!whole_page, |el| {
                el.flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
            })
            .child(
                div()
                    .mx_auto()
                    .w(column_width(window, 920.))
                    .when_else(compact, |el| el.px_3(), |el| el.px_8())
                    .py_5()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(div().text_sm().text_color(rgb(GREEN)).child(format!(
                        "{phase}    ·    Step {} of {}",
                        self.stage + 1,
                        lesson.steps.len() + 1
                    )))
                    .child(
                        div()
                            .font_family(crate::theme::DISPLAY_FAMILY)
                            .text_size(crate::theme::LESSON_TITLE_SIZE)
                            .child(lesson.title.clone()),
                    )
                    .child(div().text_xl().child(prompt.clone()))
                    .when_some(criterion.and_then(|id| lesson.criterion(id)), |el, c| {
                        el.child(
                            div()
                                .pl_4()
                                .border_l_2()
                                .border_color(rgb(GREEN))
                                .child(c.prompt.clone()),
                        )
                    })
                    .when(active_reference, |el| {
                        el.child(self.reference(280.)).child(
                            div()
                                .text_sm()
                                .child(self.asset().unwrap().description.clone()),
                        )
                    })
                    .when(self.asset().is_some(), |el| {
                        el.child(
                            div()
                                .flex()
                                .gap_2()
                                .flex_wrap()
                                .child(self.button(
                                    if self.hidden {
                                        "Show example · H"
                                    } else {
                                        "Hide example · H"
                                    },
                                    Command::Reveal,
                                    false,
                                    cx,
                                ))
                                .when(active_reference, |row| {
                                    row.child(self.reference_controls(cx))
                                }),
                        )
                    }),
            );
        let footer = div()
            .flex()
            .gap_2()
            .items_center()
            .flex_wrap()
            .justify_end()
            .border_t_1()
            .border_color(rgb(RULE))
            .px_8()
            .py_3()
            .child(
                div()
                    .id("record-drawing")
                    .track_focus(&self.presentation.record_button)
                    .studio_control()
                    .px_3()
                    .py_2()
                    .border_1()
                    .border_color(rgb(RULE))
                    .rounded_md()
                    .cursor_pointer()
                    .text_sm()
                    .on_click(cx.listener(|this, _, window, cx| this.open_capture(window, cx)))
                    .child("Record drawing · S"),
            )
            .when(
                !self.next_lessons(self.lesson).is_empty()
                    && (self.stage == self.lesson().steps.len()
                        || self
                            .lesson()
                            .steps
                            .get(self.stage)
                            .is_some_and(|s| s.kind == StepKind::Reflection)),
                |row| {
                    row.child(
                        div()
                            .id("use-this-skill")
                            .studio_control()
                            .cursor_pointer()
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .border_1()
                            .border_color(rgb(RULE))
                            .text_sm()
                            .child("Use this skill · G")
                            .on_click(cx.listener(|this, _, _, cx| this.show_next_lessons(cx))),
                    )
                },
            )
            .child(
                div()
                    .id("print-exercise")
                    .studio_control()
                    .cursor_pointer()
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(RULE))
                    .text_sm()
                    .child("Print exercise · K")
                    .on_click(cx.listener(|this, _, _, cx| {
                        crate::printing::open_lesson(this.lesson(), this.stage, cx)
                    })),
            )
            .child(
                div()
                    .id("comparison-guides")
                    .studio_control()
                    .cursor_pointer()
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(RULE))
                    .text_sm()
                    .child("Comparison guides · V")
                    .on_click(cx.listener(|this, _, _, cx| this.open_guides(cx))),
            )
            .when(self.lesson().id == "mug", |row| {
                row.child(
                    div()
                        .id("drawing-review")
                        .studio_control()
                        .cursor_pointer()
                        .px_3()
                        .py_2()
                        .rounded_md()
                        .border_1()
                        .border_color(rgb(RULE))
                        .text_sm()
                        .child("Review drawing · C")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.playback.take();
                            crate::coach::lesson(this.lesson(), cx);
                        })),
                )
            })
            .when(self.terrain_lesson(), |row| {
                row.child(
                    div()
                        .id("terrain-profile")
                        .studio_control()
                        .cursor_pointer()
                        .px_3()
                        .py_2()
                        .rounded_md()
                        .border_1()
                        .border_color(rgb(RULE))
                        .text_sm()
                        .child("Terrain profile · T")
                        .on_click(cx.listener(|this, _, _, cx| this.open_terrain(cx))),
                )
            })
            .when(self.tile_lesson(), |row| {
                row.child(
                    div()
                        .id("tile-preview")
                        .studio_control()
                        .cursor_pointer()
                        .px_3()
                        .py_2()
                        .rounded_md()
                        .border_1()
                        .border_color(rgb(RULE))
                        .text_sm()
                        .child("Tile preview · T")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.playback.take();
                            crate::tile::open(cx);
                        })),
                )
            })
            .when(self.example_follows(), |row| {
                row.child(self.button(
                    if self.presentation.reduced_motion() {
                        "Next still · Space"
                    } else if self.playback.is_some() {
                        "Pause · Space"
                    } else {
                        "Play stages · Space"
                    },
                    Command::Play,
                    false,
                    cx,
                ))
            })
            .when(self.stage > 0, |row| {
                row.child(self.button("Back ←", Command::Back, false, cx))
            })
            .when(self.stage < lesson.steps.len(), |row| {
                row.child(self.button("Next →", Command::Next, true, cx))
            });
        base.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .flex_wrap()
                .border_b_1()
                .border_color(rgb(RULE))
                .px_8()
                .py_3()
                .child(div().text_color(rgb(GREEN)).child("Drawing studio"))
                .child(self.display_toggle(cx))
                .child(
                    div()
                        .id("open-sketchbook")
                        .track_focus(&self.presentation.book_button)
                        .studio_control()
                        .cursor_pointer()
                        .text_sm()
                        .text_color(rgb(GREEN))
                        .underline()
                        .on_click(cx.listener(|this, _, _, cx| this.open_sketchbook(cx)))
                        .child("Sketchbook · B"),
                )
                .child(
                    div()
                        .id("open-catalog")
                        .studio_control()
                        .cursor_pointer()
                        .text_sm()
                        .text_color(rgb(GREEN))
                        .underline()
                        .on_click(cx.listener(|this, _, _, cx| this.show_browser(cx)))
                        .child("All lessons · L"),
                ),
        )
        .when_some(self.tool_error.as_ref(), |el, error| {
            el.child(div().px_8().text_sm().child(error.clone()))
        })
        .child(stage)
        .child(footer)
    }
}

/// The width of a centred reading column: the window width, up to `max`.
///
/// Wrapping columns need a definite width. With only a maximum, the layout
/// engine measures a paragraph at more than one width, and GPUI paints the
/// lines from its last measurement, so text can overflow its box sideways or
/// downward. A definite width makes every measurement agree.
pub(crate) fn column_width(window: &Window, max: f32) -> Pixels {
    px(f32::from(window.viewport_size().width).min(max))
}

fn stage_name(kind: &StepKind) -> &'static str {
    match kind {
        StepKind::Example => "Worked example",
        StepKind::Practice => "Practice",
        StepKind::Error => "Compare",
        StepKind::Revision => "Revise",
        StepKind::SelfCheck => "Check your drawing",
        StepKind::Reflection => "Reflect",
    }
}
