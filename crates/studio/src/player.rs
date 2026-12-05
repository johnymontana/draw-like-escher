#[path = "accessibility.rs"]
pub(crate) mod accessibility;
use accessibility::{Presentation, Settle, group, heading, picture, status, words};
#[path = "browser.rs"]
mod browser;
#[path = "clock.rs"]
mod clock;
pub(crate) use clock::clock_keys_html;
#[path = "commands.rs"]
mod commands;
#[path = "footer.rs"]
mod footer;
#[path = "lesson_demo.rs"]
mod lesson_demo;
#[path = "shell.rs"]
mod shell;
#[path = "step_words.rs"]
mod step_words;
pub(crate) use step_words::{html as step_html, lesson_step, lesson_step_for};
#[path = "study.rs"]
mod study;
use crate::theme::rgb;
use browser::Browser;
use gpui::{prelude::*, *};
use std::collections::HashMap;
use std::path::PathBuf;
use studio_curriculum::{Asset, Lesson, Pack, StepKind};
use study::StudyDesk;

#[derive(Clone, Copy, Debug)]
enum Command {
    Back,
    Next,
    Reveal,
    Reference,
    Return,
    Enlarge,
    Reduce,
    NextExampleStage,
    PreviousExampleStage,
}

pub struct Player {
    desk: StudyDesk,
    /// The room on show and the rail that moves between rooms.
    rooms: shell::Rooms,
    presentation: Presentation,
    browser: Option<Browser>,
    tool_error: Option<String>,
    pack: std::sync::Arc<Pack>,
    lesson: usize,
    stage: usize,
    hidden: bool,
    quiet: bool,
    across_desk: bool,
    /// The lesson footer's overflow tray is open.
    tray: bool,
    kit_open: bool,
    zoom: usize,
    /// The studio clock on a timed step, kept in memory only.
    clock: clock::StudioClock,
    focus: FocusHandle,
    refocus: bool,
    /// A control to focus at the next render, given back after a screen closes.
    restore_focus: Option<FocusHandle>,
    /// When the catalog opened a lesson on Enter's key-down. The lesson's settled primary
    /// action would take that same Enter's key-up as a click, so it is swallowed.
    opened_on_enter: Option<std::time::Instant>,
    scroll: ScrollHandle,
    /// The plate column beside the instructions, which scrolls under a demonstration.
    plate_scroll: ScrollHandle,
    display_scroll: ScrollHandle,
    /// Width-to-height ratio of each piece of lesson art, read once from its file header.
    art_ratios: HashMap<PathBuf, f32>,
    /// The current step's demonstration, if it has one.
    demo: Option<lesson_demo::StepDemo>,
    rehearsed_lessons: std::collections::HashSet<String>,
    /// Explicit choice for this lesson step. A new step uses its default.
    demo_requested: Option<bool>,
    /// Counts by lesson and step for this studio session. Only the active drill is checkpointed.
    drill_counts: HashMap<(usize, usize), u32>,
}

impl Player {
    pub fn new(pack: Pack, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let mut presentation = Presentation::load(cx);
        // The system's reduce-motion setting turns reduced motion on as well.
        presentation.follow_system_motion(cx);
        let mut player = Self {
            desk: StudyDesk::default(),
            rooms: shell::Rooms::new(&presentation.keys, cx),
            presentation,
            browser: None,
            tool_error: None,
            pack: std::sync::Arc::new(pack),
            lesson: 0,
            stage: 0,
            hidden: false,
            quiet: false,
            across_desk: false,
            tray: false,
            kit_open: false,
            zoom: 0,
            clock: Default::default(),
            focus,
            refocus: false,
            restore_focus: None,
            opened_on_enter: None,
            scroll: ScrollHandle::new(),
            plate_scroll: ScrollHandle::new(),
            display_scroll: ScrollHandle::new(),
            art_ratios: HashMap::new(),
            demo: None,
            rehearsed_lessons: Default::default(),
            demo_requested: None,
            drill_counts: HashMap::new(),
        };
        // The system's reduce-motion setting can change while the studio runs: read it again
        // whenever the window comes forward.
        cx.observe_window_activation(window, |this, window, cx| {
            if !window.is_window_active() {
                crate::shortcut_preferences::show_keycaps(false, cx);
            } else {
                this.refresh_home_day(cx);
                if this.presentation.follow_system_motion(cx) {
                    cx.notify();
                }
            }
        })
        .detach();
        player.open_library(window, cx);
        player
    }

    fn open_guides(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let image = self
            .asset()
            .filter(|_| !self.hidden)
            .map(|asset| asset.file.clone());
        let reflect = self
            .asset()
            .is_some_and(|a| a.reflects(self.presentation.left_handed()));
        self.guides_for(
            image,
            reflect,
            self.lesson().title.clone(),
            None,
            window,
            cx,
        );
    }

    fn open_review(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.review_for(
            crate::coach::Subject::lesson(self.lesson(), self.stage),
            window,
            cx,
        );
    }

    fn terrain_lesson(&self) -> bool {
        matches!(
            self.lesson().id.as_str(),
            "maps-contours" | "maps-project" | "atlas-block"
        )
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

    /// Whether the current step is a worked-example stage with an earlier stage before it.
    fn example_precedes(&self) -> bool {
        let steps = &self.lesson().steps;
        self.stage > 0
            && steps
                .get(self.stage)
                .is_some_and(|step| step.kind == StepKind::Example)
            && steps
                .get(self.stage - 1)
                .is_some_and(|step| step.kind == StepKind::Example)
    }

    /// The independent exercise is reached from the Desk or catalogue. The guided pass
    /// ends on its last authored step.
    fn finish_label(&self) -> &'static str {
        if self.stage >= self.lesson().steps.len() {
            "Finish independent drawing"
        } else {
            "Finish lesson"
        }
    }

    fn at_finish(&self) -> bool {
        self.stage + 1 >= self.lesson().steps.len()
    }

    fn linked_prompt(&self, id: &'static str, prompt: &str, cx: &mut Context<Self>) -> AnyElement {
        let matches = self.pack.terms_in(prompt);
        if matches.is_empty() {
            return words(id, prompt.to_string()).into_any_element();
        }
        let style = HighlightStyle {
            underline: Some(UnderlineStyle {
                thickness: px(1.),
                color: None,
                wavy: false,
            }),
            ..Default::default()
        };
        let text = StyledText::new(prompt.to_owned())
            .with_highlights(matches.iter().map(|(range, _)| (range.clone(), style)));
        let ranges = matches.iter().map(|(range, _)| range.clone()).collect();
        let player = cx.weak_entity();
        InteractiveText::new(id, text)
            .on_click(ranges, move |selected, window, cx| {
                let index = matches[selected].1;
                let _ = player.update(cx, |this, cx| this.open_glossary_term(index, window, cx));
            })
            .into_any_element()
    }

    fn stage_position(&self) -> String {
        if self.stage < self.lesson().steps.len() {
            format!("Step {} of {}", self.stage + 1, self.lesson().steps.len())
        } else {
            "Independent drawing".into()
        }
    }

    fn go_to(&mut self, stage: usize) {
        self.desk.saved_page = None;
        self.demo_requested = None;
        self.demo = None;
        self.stage = stage.min(self.lesson().steps.len());
        self.leave_close();
        self.tool_error = None;
        self.hidden = false;
        self.tray = false;
        self.zoom = 0;
        self.scroll.set_offset(Default::default());
        self.plate_scroll.set_offset(Default::default());
    }

    fn apply(&mut self, command: Command, window: &mut Window, cx: &mut Context<Self>) {
        // Nothing advances by itself: every stage of a worked example waits for the learner.
        let origin = self.stage;
        let was_closing = self.closing();
        let tray = self.tray;
        match command {
            // After the last step, Next opens the lesson close; Back leaves it for that step.
            Command::Back if self.closing() => self.leave_close(),
            Command::Next if self.closing() => {}
            Command::Next if !self.quiet && self.at_finish() => {
                self.across_desk = false;
                self.open_close(cx);
            }
            Command::Back if !self.quiet => self.go_to(self.stage.saturating_sub(1)),
            Command::Next if !self.quiet => self.go_to(self.stage + 1),
            Command::Reveal if !self.quiet && self.asset().is_some() => self.hidden = !self.hidden,
            Command::Reference if self.asset().is_some() && !self.hidden => {
                self.set_quiet(!self.quiet, window, cx)
            }
            Command::Return => self.set_quiet(false, window, cx),
            Command::NextExampleStage if !self.quiet && self.example_follows() => {
                self.go_to(self.stage + 1)
            }
            Command::PreviousExampleStage if !self.quiet && self.example_precedes() => {
                self.go_to(self.stage - 1)
            }
            Command::Enlarge if self.asset().is_some() && !self.hidden => {
                self.zoom = (self.zoom + 1).min(crate::theme::REFERENCE_SCALES.len() - 1);
            }
            Command::Reduce => self.zoom = self.zoom.saturating_sub(1),
            _ => {}
        }
        if origin != self.stage || (was_closing && !self.closing()) {
            self.checkpoint(cx);
        }
        if tray && !self.tray {
            // The step changed under the open tray: focus inside it goes back to its toggle.
            self.tray = true;
            self.close_tray(window, cx);
        }
        cx.notify();
    }

    /// A lesson button. `id` stays the same while the label changes, so focus stays on it.
    fn button(
        &self,
        id: &'static str,
        label: &'static str,
        command: Command,
        primary: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.button_face(id, label, primary)
            .on_click(cx.listener(move |this, _, window, cx| this.apply(command, window, cx)))
    }

    /// A lesson button's look, without its action.
    fn button_face(&self, id: &'static str, label: &'static str, primary: bool) -> Stateful<Div> {
        let button = self
            .presentation
            .keys
            .control(id, label)
            .cursor_pointer()
            .px(crate::theme::CONTROL_PAD_X)
            .py(crate::theme::CONTROL_PAD_Y)
            .text_sm()
            .whitespace_nowrap()
            .rounded(crate::theme::RADIUS_CONTROL)
            .border_1()
            .when_some(
                match id {
                    "zoom-in" => Some("zoom-in"),
                    "zoom-out" => Some("zoom-out"),
                    REFERENCE_VIEW => Some("lamp"),
                    _ => None,
                },
                |el, name| {
                    el.flex().items_center().gap(crate::theme::GAP_TIGHT).child(
                        crate::icons::icon(name).text_color(rgb(if self.quiet {
                            crate::theme::LAMP_TEXT
                        } else {
                            crate::theme::ON_CONTROL
                        })),
                    )
                },
            )
            .child(label);
        if self.quiet {
            // Lamp mode: every control is dimmed to the bench so only the reference is lit.
            return button
                .border_color(rgb(crate::theme::LAMP_RULE))
                .text_color(rgb(crate::theme::LAMP_TEXT))
                .hover(|el| el.bg(rgb(crate::theme::LAMP_HOVER)));
        }
        button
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
            .hover(|el| {
                el.bg(rgb(if primary {
                    crate::theme::PRIMARY_HOVER
                } else {
                    crate::theme::HOVER_CONTROL
                }))
            })
    }

    /// The width-to-height ratio of the current step's art, or `None` without art.
    fn art_ratio(&mut self) -> Option<f32> {
        let file = self.asset()?.file.clone();
        Some(*self.art_ratios.entry(file).or_insert_with_key(|file| {
            image::image_dimensions(file)
                .ok()
                .filter(|&(w, h)| w > 0 && h > 0)
                .map_or(crate::theme::ART_FALLBACK_RATIO, |(w, h)| {
                    w as f32 / h as f32
                })
        }))
    }

    /// The current step's art on its plate. `plate` gives the plate its size; the art scales
    /// to fit inside it with its aspect ratio kept, so nothing is cropped, and zoom enlarges
    /// it within the plate's scroll area.
    ///
    /// The image is positioned absolutely so both of its percentage sizes resolve against the
    /// plate. In normal flow the layout engine lets the image's own aspect ratio override its
    /// height, and the art overflows the plate and is cut off.
    fn reference(&self, plate: Div) -> impl IntoElement {
        let asset = self.asset().expect("visible reference has an asset");
        let scale = crate::theme::REFERENCE_SCALES[self.zoom];
        let left = self.presentation.left_handed();
        let caption = asset.description_for(left).to_owned();
        plate
            .id("reference-scroll")
            .relative()
            .overflow_scroll()
            // The plate is a sheet on the bench; the art keeps its own baked paper colour.
            .map(crate::theme::sheet)
            .bg(rgb(crate::theme::SURFACE_STAGE))
            .child(
                // The picture takes the image's place and size, so zoom and scrolling are as
                // before; the image fills it.
                picture("reference-art", caption.clone())
                    .absolute()
                    .top_0()
                    .left_0()
                    .w(relative(scale))
                    .h(relative(scale))
                    .child(
                        img(crate::handedness::raster(
                            asset.file.clone(),
                            asset.reflects(left),
                        ))
                        .absolute()
                        .inset_0()
                        .size_full()
                        .min_h_0()
                        .min_w_0()
                        .object_fit(ObjectFit::Contain)
                        .with_fallback(move || {
                            div()
                                .p(crate::theme::CARD_PAD)
                                .child(caption.clone())
                                .into_any_element()
                        }),
                    ),
            )
    }

    fn reference_controls(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .gap(crate::theme::GAP_ROW)
            .items_center()
            .flex_wrap()
            .when(self.zoom > 0, |row| {
                row.child(self.button("zoom-out", "Zoom out", Command::Reduce, false, cx))
            })
            .when(
                self.zoom + 1 < crate::theme::REFERENCE_SCALES.len(),
                |row| row.child(self.button("zoom-in", "Zoom in", Command::Enlarge, false, cx)),
            )
            .when(!self.quiet, |row| {
                row.child(self.button(
                    REFERENCE_VIEW,
                    "Reference view",
                    Command::Reference,
                    false,
                    cx,
                ))
            })
    }
}

/// The element id of the button that opens lamp mode.
const REFERENCE_VIEW: &str = "reference-view";

impl Render for Player {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Resolve the library before showing a lesson so a returning learner never briefly
        // lands on the first mug step, or sends a key to the wrong room.
        if self.finding_starting_place() {
            return div()
                .id("opening-studio")
                .track_focus(&self.focus)
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(rgb(crate::theme::SURFACE))
                .text_color(rgb(crate::theme::TEXT))
                .child(accessibility::status(
                    "finding-place",
                    "Finding your place…",
                ));
        }
        self.presentation.keys.keycaps = crate::shortcut_preferences::keycaps(cx);
        let studio = self.studio(window, cx);
        let studio = self.frame(studio, window, cx);
        // A control met for the first time gets its lasting focus handle, and the window draws
        // once more so the control carries it before the learner can reach it.
        if self.presentation.keys.fill(cx) {
            cx.on_next_frame(window, |_, _, cx| cx.notify());
        }
        studio
    }
}

impl Player {
    fn toggle_across_desk(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.across_desk = !self.across_desk;
        self.tray = false;
        self.scroll.set_offset(Default::default());
        self.focus.focus(window, cx);
        cx.notify();
    }

    fn compact_studio(&self, window: &Window) -> bool {
        let size = self.room_size(window);
        let text = f32::from(window.rem_size());
        f32::from(size.width) / text < 42. || f32::from(size.height) / text < 27.
    }

    fn studio(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        if std::mem::take(&mut self.refocus) {
            self.focus.focus(window, cx);
        }
        if let Some(focus) = self.restore_focus.take() {
            focus.focus(window, cx);
        }
        self.settle_lamp_focus(window);
        if self.desk.screen.is_some() || self.browser.is_some() {
            self.tray = false;
        }
        let size = self.room_size(window);
        let text = f32::from(window.rem_size());
        let compact = self.compact_studio(window);
        let keys = &self.presentation.keys;
        // After a screen change one control holds focus: the lesson's primary action, the
        // close's record button, or a desk screen's first control.
        let settle = if let Some(settle) = self.room_settle(cx) {
            settle
        } else if compact && self.populated_drawer() {
            Settle::Control(keys.handle("drawer-tools", cx))
        } else if self.desk.screen.is_some() {
            Settle::First
        } else if self.browser.is_some() || self.quiet {
            Settle::Lost
        } else if self.closing() {
            Settle::Control(keys.handle("close-continue", cx))
        } else {
            Settle::Control(keys.handle(footer::PRIMARY, cx))
        };
        let base = div()
            .id("paper-practice")
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_col()
            .bg(rgb(crate::theme::BENCH))
            .text_color(rgb(crate::theme::TEXT_ON_BENCH))
            .child(self.presentation.keys.settle(&self.focus, settle));
        // The Desk and the Bench keep their title band and scroll their sheet below it.
        let whole_page = !self.across_desk
            && compact
            && !self.browsing_sheets(window)
            && self.browser.is_none()
            && !self.quiet
            && self.room_key_context().is_none()
            && (self.desk.screen.is_some() || self.closing() || f32::from(size.height) < 310.);
        // In a small window the whole page scrolls, header and footer included.
        let page = whole_page.then(|| {
            if self.desk.screen.is_some() {
                self.desk.scroll.clone()
            } else {
                self.scroll.clone()
            }
        });
        self.presentation.keys.region(page.as_ref());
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
            self.presentation.keys.region(Some(&self.display_scroll));
            let display = self.display_controls(cx);
            self.presentation.keys.region(page.as_ref());
            el.child(
                div()
                    .id("display-scroll")
                    .flex_none()
                    .max_h(size.height * 0.34)
                    .overflow_y_scroll()
                    .track_scroll(&self.display_scroll)
                    .child(display),
            )
        });
        if self.room_key_context().is_some() {
            return base.child(self.room_view(window, cx));
        }
        if self.desk.screen.is_some() {
            return base.child(self.study_view(
                whole_page || (compact && self.populated_drawer()),
                window,
                cx,
            ));
        }
        if self.browser.is_some() {
            return base.child(self.catalog(window, cx));
        }
        if self.across_desk {
            self.presentation.keys.region(Some(&self.scroll));
            let instruction = step_words::lesson_step_for(
                self.lesson(),
                self.stage,
                self.presentation.left_handed(),
            );
            let next = if self.at_finish() {
                self.finish_label()
            } else {
                "Next"
            };
            return base
                .bg(rgb(crate::theme::SHEET))
                .text_color(rgb(crate::theme::TEXT))
                .p(crate::theme::SHEET_PAD)
                .gap(crate::theme::GAP_SECTION)
                .child(status(
                    "across-position",
                    format!("{}   ·   F8 to return", self.stage_position()),
                ))
                .child(
                    div()
                        .id("across-instruction")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .track_scroll(&self.scroll)
                        .child(
                            heading("across-headline", 1, instruction.headline.to_string())
                                .font_family(crate::theme::DISPLAY_FAMILY)
                                .text_size(crate::theme::ACROSS_DESK_SIZE)
                                .line_height(relative(crate::theme::STEP_HEADLINE_LEADING)),
                        ),
                )
                .child(
                    self.button(footer::PRIMARY, next, Command::Next, true, cx)
                        .self_start()
                        .text_xl(),
                );
        }
        if self.quiet {
            // Lamp mode stays inside the window: the chrome goes, the bench dims and only the
            // reference stays lit. The window's size, position and space never change.
            self.presentation.keys.region(None);
            return base
                .bg(rgb(crate::theme::LAMP_BENCH))
                .text_color(rgb(crate::theme::LAMP_TEXT))
                .p(crate::theme::LAMP_PAD)
                .gap(crate::theme::GAP_ROW)
                .child(self.reference(div().w_full().flex_1().min_h_0()))
                .child(
                    div()
                        .flex()
                        .gap(crate::theme::GAP_ROW)
                        .child(self.button("lamp-return", "Return", Command::Return, true, cx))
                        .child(self.reference_controls(cx)),
                );
        }
        let art_ratio = self.art_ratio();
        let clock = self.studio_clock(cx);
        let demo = self.demo_visible().then(|| self.step_demo(cx)).flatten();
        let demo_control = self.demo_disclosure(cx);
        let drill_counter = self.drill_counter(cx);
        let lesson = self.lesson();
        let step = lesson.steps.get(self.stage);
        let (phase, criterion) = match step {
            Some(s) => (stage_name(&s.kind), s.criterion.as_deref()),
            None => (
                "Independent drawing",
                Some(lesson.transfer.criterion.as_str()),
            ),
        };
        let active_reference = self.asset().is_some() && !self.hidden;
        let beside = (active_reference || demo.is_some())
            .then(|| instruction_column(f32::from(size.width), text, compact))
            .flatten();
        // The lesson title leads only the opening step; afterwards it is a small breadcrumb and
        // the step's own instruction is the largest text on screen.
        let opening = self.stage == 0;
        let show_kit = opening && matches!(lesson.id.as_str(), "mug" | "materials");
        let step_words =
            step_words::lesson_step_for(lesson, self.stage, self.presentation.left_handed());
        let position = std::iter::once(phase.to_string())
            .chain(
                step_words
                    .line_parts()
                    .map(|part| part.replace(' ', "\u{a0}")),
            )
            .collect::<Vec<_>>()
            .join("   ·   ");
        let phase_line = || {
            status("step-position", position.clone())
                .text_sm()
                .text_color(rgb(crate::theme::ACCENT))
        };
        let heading_block = div()
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_TIGHT)
            .when(!compact, |block| block.child(phase_line()))
            .child(
                div()
                    .id("step-headline")
                    .role(Role::Heading)
                    .aria_level(1)
                    .aria_label(step_words.headline.to_owned())
                    .child(self.linked_prompt("step-headline-words", step_words.headline, cx))
                    .font_family(crate::theme::DISPLAY_FAMILY)
                    .text_size(if compact {
                        crate::theme::LESSON_TITLE_SIZE
                    } else {
                        crate::theme::STEP_HEADLINE_SIZE
                    })
                    .line_height(relative(crate::theme::STEP_HEADLINE_LEADING)),
            )
            .when(!step_words.body.is_empty(), |el| {
                el.child(div().text_lg().child(self.linked_prompt(
                    "step-body",
                    step_words.body,
                    cx,
                )))
            })
            .when(compact, |block| block.child(phase_line()));
        let details = div()
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_BLOCK)
            .when(show_kit, |el| {
                let label = if self.kit_open {
                    "Hide drawing kit"
                } else {
                    "Show drawing kit"
                };
                el.child(
                    self.button_face("kit-toggle", label, false)
                        .self_start()
                        .aria_expanded(self.kit_open)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.kit_open = !this.kit_open;
                            cx.notify();
                        })),
                )
                .when(self.kit_open, |column| column.child(kit_list()))
            })
            .children(drill_counter)
            .children(demo_control)
            .children(clock);

        let details = details.children(
            criterion
                .and_then(|id| lesson.criterion(id))
                .map(|c| self_check_card(self.criterion_title(c), c.prompt.clone())),
        );
        let caption = active_reference.then(|| {
            div().text_sm().child(
                self.asset()
                    .unwrap()
                    .description_for(self.presentation.left_handed())
                    .to_owned(),
            )
        });
        // Beside the instructions the example controls stay in view under the plate; stacked,
        // they scroll with the stage. Under a demonstration the plate column scrolls, and a
        // control focused there scrolls into view in it.
        let region = match beside {
            None => Some(&self.scroll),
            Some(_) if demo.is_some() => Some(&self.plate_scroll),
            Some(_) => None,
        };
        self.presentation.keys.region(region);
        let example_controls = self.asset().is_some().then(|| {
            div()
                .flex()
                .gap(crate::theme::GAP_ROW)
                .flex_wrap()
                .child(self.button(
                    "toggle-example",
                    if self.hidden {
                        "Show example"
                    } else {
                        "Hide example"
                    },
                    Command::Reveal,
                    false,
                    cx,
                ))
                .when(active_reference, |row| {
                    row.child(self.reference_controls(cx))
                })
        });
        let stage = if let Some(instruction_width) = beside {
            // The plate starts at the art's own height at the plate's width and gives up height
            // first when the stage is short, so the caption and example controls under it stay
            // in view. The instruction column beside it scrolls on its own.
            let plate_width = f32::from(size.width) - STAGE_MARGINS_REMS * text - instruction_width;
            let ratio = art_ratio.unwrap_or(crate::theme::ART_FALLBACK_RATIO);
            let demo_height = f32::from(size.height) * crate::theme::DEMO_PLATE_HEIGHT_SHARE;
            let demo = demo.as_ref().map(|view| {
                lesson_demo::mount(view, plate_width, demo_height, &self.plate_scroll, cx)
            });
            let art_shrinks = reference_gives_up_height(demo.is_some());
            div()
                .id("lesson-stage")
                .when(self.presentation.left_handed(), |el| el.flex_row_reverse())
                .flex_1()
                .min_h_0()
                .flex()
                .gap(crate::theme::GAP_STAGE)
                .px(crate::theme::GUTTER)
                .py(crate::theme::STAGE_PAD_Y)
                .child(
                    // The instructions lie on a sheet; their text keeps a definite width
                    // inside its hairline and margin.
                    div()
                        .id("stage-scroll")
                        .flex_none()
                        .w(px(instruction_width))
                        .overflow_y_scroll()
                        .track_scroll(&self.scroll)
                        .map(crate::theme::sheet)
                        .p(crate::theme::SHEET_PAD)
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(crate::theme::GAP_BLOCK)
                                .child(heading_block)
                                .child(details)
                                .w(px((instruction_width
                                    - 2.
                                    - 2. * crate::theme::SHEET_PAD.0 * text)
                                    .max(text))),
                        ),
                )
                .child(
                    div()
                        .id("plate-column")
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(crate::theme::GAP_BLOCK)
                        // A demonstration's controls scroll into reach in a short window.
                        .when(demo.is_some(), |el| {
                            el.overflow_y_scroll().track_scroll(&self.plate_scroll)
                        })
                        .children(demo)
                        .when(active_reference, |el| {
                            el.child(self.reference(
                                div().w_full().h(px(plate_width / ratio)).when_else(
                                    art_shrinks,
                                    |el| el.flex_shrink(1.).min_h_0(),
                                    |el| el.flex_none(),
                                ),
                            ))
                        })
                        .children(caption.map(|c| c.flex_none()))
                        .children(example_controls.map(|c| c.flex_none())),
                )
        } else {
            let column = if compact {
                px(self.room_width(window))
            } else {
                self.room_column(window, 920.)
            };
            let gutter = if compact {
                crate::theme::GUTTER_COMPACT
            } else {
                crate::theme::GUTTER
            };
            let gutters = 2. * gutter.0 * text;
            let art_width = f32::from(column) - gutters;
            let art_height = (art_width / art_ratio.unwrap_or(crate::theme::ART_FALLBACK_RATIO))
                .min(f32::from(size.height) * crate::theme::STACKED_ART_HEIGHT_SHARE);
            let demo_height = f32::from(size.height) * crate::theme::STACKED_ART_HEIGHT_SHARE;
            let demo = demo
                .as_ref()
                .map(|view| lesson_demo::mount(view, art_width, demo_height, &self.scroll, cx));
            div()
                .id("stage-scroll")
                .when(!whole_page, |el| {
                    el.flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .track_scroll(&self.scroll)
                })
                .when(compact && !self.closing(), |el| {
                    el.children(self.saved_page_notice(cx))
                })
                .child(
                    div()
                        .mx_auto()
                        .my(if compact {
                            crate::theme::GAP_TIGHT
                        } else {
                            crate::theme::GAP_SECTION
                        })
                        .w(column)
                        .map(crate::theme::sheet)
                        .when_else(
                            compact,
                            |el| el.px(crate::theme::GUTTER_COMPACT),
                            |el| el.px(crate::theme::GUTTER),
                        )
                        .py(if compact {
                            crate::theme::CARD_PAD
                        } else {
                            crate::theme::STAGE_PAD_Y
                        })
                        .flex()
                        .flex_col()
                        .gap(crate::theme::GAP_BLOCK)
                        .child(heading_block)
                        .children(demo)
                        .when(active_reference, |el| {
                            el.child(self.reference(div().w_full().h(px(art_height.max(0.)))))
                        })
                        .children(caption)
                        .children(example_controls)
                        .child(details),
                )
        };
        // After the last step the lesson close takes the place of the stage and its footer.
        let (stage, footer) = if self.closing() {
            self.presentation.keys.region(Some(&self.scroll));
            let close = self.lesson_close(whole_page, window, cx);
            self.presentation.keys.region(page.as_ref());
            (close, self.close_footer(cx))
        } else {
            self.presentation.keys.region(page.as_ref());
            (
                stage.into_any_element(),
                self.lesson_footer(compact, cx).into_any_element(),
            )
        };
        // The lesson keeps no band of its own: the rail reaches the sketchbook, the breadcrumb
        // reaches the catalogue and holds the Display toggle.
        base
            // A tool that could not open says so, and assistive technology announces it.
            .when_some(self.tool_error.clone(), |el, error| {
                el.child(
                    status("tool-error", error)
                        .px(crate::theme::GUTTER)
                        .text_sm(),
                )
            })
            .child(stage)
            .when(!compact || self.closing(), |el| {
                el.children(self.saved_page_notice(cx))
            })
            .child(footer)
    }
}

/// The check stays with the instruction when the stage reflows or the type grows.
fn self_check_card(skill: String, prompt: String) -> Stateful<Div> {
    group("self-check", format!("Self-check · {skill}"))
        .w_full()
        .flex()
        .flex_col()
        .gap(crate::theme::GAP_TIGHT)
        .border_l_2()
        .border_color(rgb(crate::theme::ACCENT))
        .pl(crate::theme::INDENT_NARROW)
        .child(
            heading("self-check-title", 2, format!("Self-check · {skill}"))
                .font_weight(FontWeight::BOLD)
                .text_sm(),
        )
        .child(words("self-check-question", prompt))
}

/// The drawing kit from [`crate::kit`], one line per kind of supply, under the first lesson's
/// opening instructions. The reading view gives the reason for each item.
fn kit_list() -> Stateful<Div> {
    group("drawing-kit", crate::kit::TITLE)
        .flex()
        .flex_col()
        .gap(crate::theme::GAP_TIGHT)
        .pt(crate::theme::GAP_BLOCK)
        .border_t_1()
        .border_color(rgb(crate::theme::BORDER))
        .text_sm()
        .child(
            // The kit sits in the instruction column, a sheet, where accent text is allowed.
            heading("drawing-kit-title", 2, crate::kit::TITLE)
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(crate::theme::ACCENT)),
        )
        .child(words("drawing-kit-introduction", crate::kit::INTRODUCTION))
        .children(crate::kit::KIT.iter().enumerate().map(|(n, group)| {
            words(
                ("drawing-kit-group", n),
                format!("{}: {}.", group.name, group.items_phrase()),
            )
        }))
}

/// A step prompt read as a headline and the text that supports it.
#[derive(Debug, PartialEq)]
struct StepText<'a> {
    /// How long the step takes, such as "30 seconds", when the prompt opens with it.
    duration: Option<&'a str>,
    /// The instruction to act on, shown as the step's headline.
    headline: &'a str,
    /// The rest of the prompt, which may be empty.
    body: &'a str,
}

/// Split a lesson format 1 prompt into its headline and supporting text.
///
/// Format 1 has no headline field, so the headline is the prompt's first sentence without its
/// closing full stop. Some prompts open with a duration, as in "30 seconds · Look at ...". The
/// duration is not the instruction: it is lifted out and shown beside the phase and step
/// position, so the headline begins with the action. Any other lead-in before a " · ", such as
/// "Panel 1", stays part of the headline. A format 2 step's authored headline and minutes
/// replace this rule (`step_words::lesson_step`).
fn step_text(prompt: &str) -> StepText<'_> {
    let prompt = prompt.trim();
    let (duration, rest) = match prompt.split_once(" · ") {
        Some((lead, rest)) if is_duration(lead) => (Some(lead), rest.trim_start()),
        _ => (None, prompt),
    };
    let (headline, body) = rest.split_at(first_sentence_end(rest));
    let headline = headline.trim_end();
    StepText {
        duration,
        headline: headline.strip_suffix('.').unwrap_or(headline),
        body: body.trim(),
    }
}

/// Whether `text` is a whole number of seconds, minutes or hours, such as "1 minute".
fn is_duration(text: &str) -> bool {
    text.split_once(' ').is_some_and(|(count, unit)| {
        !count.is_empty()
            && count.bytes().all(|b| b.is_ascii_digit())
            && matches!(
                unit,
                "second" | "seconds" | "minute" | "minutes" | "hour" | "hours"
            )
    })
}

/// The byte offset just past the first sentence of `text`: after the first full stop,
/// question mark or exclamation mark, with any closing quotation marks, that ends the text or
/// is followed by white space. Without one the whole text is a single sentence.
fn first_sentence_end(text: &str) -> usize {
    let mut chars = text.char_indices().peekable();
    while let Some((_, c)) = chars.next() {
        if !matches!(c, '.' | '?' | '!') {
            continue;
        }
        while chars
            .next_if(|&(_, q)| matches!(q, '”' | '’' | '"' | '\''))
            .is_some()
        {}
        match chars.peek() {
            None => return text.len(),
            Some(&(at, next)) if next.is_whitespace() => return at,
            Some(_) => {}
        }
    }
    text.len()
}

/// The gutters either side of the lesson stage and the gap between its columns, together, in
/// multiples of the base text size.
const STAGE_MARGINS_REMS: f32 = 2. * crate::theme::GUTTER.0 + crate::theme::GAP_STAGE.0;

/// How the lesson stage divides a window `window_width` wide at base text size `rem`: the
/// instruction column's width when the art stands on its own plate beside it, or `None` when
/// the window cannot spare a readable column and the art stacks under the instructions.
fn instruction_column(window_width: f32, rem: f32, compact: bool) -> Option<f32> {
    let stage = window_width - STAGE_MARGINS_REMS * rem;
    let width = (stage * (1. - crate::theme::STAGE_PLATE_SHARE))
        .min(crate::theme::INSTRUCTION_MEASURE_REMS * rem);
    (!compact && width >= crate::theme::INSTRUCTION_MIN_REMS * rem).then_some(width)
}

/// Available stage width beside the shell rail and its one-pixel border.
/// GPUI's viewport includes the compositor shadow on a client-decorated window.
pub(crate) fn client_width(window: &Window) -> f32 {
    let inset = gpui_component::window_paddings(window);
    f32::from(window.viewport_size().width - inset.left - inset.right).max(0.)
}
pub(crate) fn framed_room_width(window: &Window) -> f32 {
    let rail = crate::theme::RAIL_WIDTH.0 * f32::from(window.rem_size()) + 1.;
    (client_width(window) - rail).max(0.)
}

pub(crate) fn stage_name(kind: &StepKind) -> &'static str {
    match kind {
        StepKind::Example => "Worked example",
        StepKind::Practice => "Practice",
        StepKind::Error => "Compare",
        StepKind::Revision => "Revise",
        StepKind::SelfCheck => "Check your drawing",
        StepKind::Reflection => "Reflect",
        StepKind::Drill => "Drill",
    }
}

/// Whether the reference plate beside the instructions gives up height when the stage is
/// short. Alone it does, so its caption and controls stay in view. Under a demonstration the
/// column scrolls instead: a shrinking plate there was squeezed to nothing at 980 by 720 and
/// cropped the art in taller windows, so it keeps the art's own height and scrolls with the rest.
fn reference_gives_up_height(demo_mounted: bool) -> bool {
    !demo_mounted
}

#[cfg(test)]
mod tests {
    use super::{
        STAGE_MARGINS_REMS, StepText, instruction_column, reference_gives_up_height, step_text,
    };
    use studio_curriculum::Pack;

    #[test]
    fn a_leading_duration_moves_out_of_the_headline() {
        assert_eq!(
            step_text("30 seconds · Look at the small patch. Trace its boundary in the air."),
            StepText {
                duration: Some("30 seconds"),
                headline: "Look at the small patch",
                body: "Trace its boundary in the air.",
            }
        );
        assert_eq!(
            step_text("1 minute · Draw only the opening.").duration,
            Some("1 minute")
        );
        let panel = step_text("Panel 1 · Route. Open your walking-map project.");
        assert_eq!((panel.duration, panel.headline), (None, "Panel 1 · Route"));
    }

    #[test]
    fn the_headline_is_the_first_whole_sentence() {
        let one = step_text("Draw four thumb-length boxes");
        assert_eq!(
            (one.headline, one.body),
            ("Draw four thumb-length boxes", "")
        );
        let question = step_text("Where does it turn? Mark the point.");
        assert_eq!(
            (question.headline, question.body),
            ("Where does it turn?", "Mark the point.")
        );
        let quoted = step_text("Write “I moved it.” Keep both drawings. Scale is 1.5 cm.");
        assert_eq!(quoted.headline, "Write “I moved it.”");
        let decimal = step_text("Mark 1.5 cm from the edge. Then stop.");
        assert_eq!(decimal.headline, "Mark 1.5 cm from the edge");
    }

    #[test]
    fn every_step_leads_with_its_own_headline() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/studio");
        let pack = Pack::load(root).unwrap();
        for lesson in &pack.lessons {
            // The headline the step shows: authored, or read from the prompt.
            let headlines: Vec<_> = (0..=lesson.steps.len())
                .map(|n| super::lesson_step(lesson, n).headline)
                .collect();
            for (n, headline) in headlines.iter().enumerate() {
                assert!(
                    !headline.is_empty(),
                    "{} step {} has no headline",
                    lesson.id,
                    n + 1
                );
            }
            for (n, pair) in headlines.windows(2).enumerate() {
                assert_ne!(
                    pair[0],
                    pair[1],
                    "{} steps {} and {}",
                    lesson.id,
                    n + 1,
                    n + 2
                );
            }
        }
        let mug = pack.lesson("mug").unwrap();
        let first = step_text(&mug.steps[0].prompt);
        assert_eq!(first.duration, None);
        assert_eq!(mug.steps[0].minutes, Some(3.));
        assert_eq!(first.headline, "Divide one sheet into four spaces");
        let visible = super::lesson_step(mug, 0);
        assert!(visible.body.contains("see through the handle"));
        assert!(
            visible
                .body
                .contains("Draw the whole mug in the first space")
        );
    }

    #[test]
    fn every_self_check_has_a_short_label() {
        // The record form and sketchbook cards name a self-check by its skill's title, so each
        // criterion's skill needs one, and within a lesson the titles must tell criteria apart.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/studio");
        let pack = Pack::load(root).unwrap();
        for lesson in &pack.lessons {
            let mut labels = std::collections::HashSet::new();
            for criterion in &lesson.criteria {
                let skill = pack.skills.iter().find(|s| s.id == criterion.skill);
                let title = criterion
                    .label
                    .as_deref()
                    .or_else(|| skill.map(|s| s.title.as_str()))
                    .unwrap_or_default();
                assert!(
                    !title.is_empty(),
                    "{} {} has no skill title",
                    lesson.id,
                    criterion.id
                );
                assert!(
                    labels.insert(title),
                    "{} has two checks named {title}",
                    lesson.id
                );
            }
        }
    }

    #[test]
    fn art_takes_more_than_half_a_small_window() {
        let column = instruction_column(980., 16., false).expect("art beside the text at 980 px");
        let plate = 980. - STAGE_MARGINS_REMS * 16. - column;
        assert!(plate >= 490., "the plate is {plate} px of 980");
        assert!(column >= crate::theme::INSTRUCTION_MIN_REMS * 16.);
    }

    #[test]
    fn reference_art_under_a_demonstration_keeps_its_height() {
        // The demonstration column scrolls, so the art beneath it is never squeezed away.
        assert!(!reference_gives_up_height(true));
        // Without a demonstration the plate yields height to keep its controls in view.
        assert!(reference_gives_up_height(false));
    }

    #[test]
    fn instructions_keep_a_reading_measure() {
        let widest = crate::theme::INSTRUCTION_MEASURE_REMS * 16.;
        assert_eq!(instruction_column(2560., 16., false), Some(widest));
        assert_eq!(instruction_column(980., 16., true), None);
        assert_eq!(instruction_column(800., 16., false), None);
        assert_eq!(instruction_column(980., 24., false), None);
    }
}
