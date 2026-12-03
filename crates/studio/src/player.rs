#[path = "accessibility.rs"]
pub(crate) mod accessibility;
use accessibility::{Presentation, StudioControl};
#[path = "browser.rs"]
mod browser;
#[path = "commands.rs"]
mod commands;
#[path = "study.rs"]
mod study;
use browser::Browser;
use gpui::{prelude::*, *};
use std::collections::HashMap;
use std::path::PathBuf;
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
    /// Width-to-height ratio of each piece of lesson art, read once from its file header.
    art_ratios: HashMap<PathBuf, f32>,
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
            art_ratios: HashMap::new(),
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
        self.leave_close();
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
            // After the last step, Next opens the lesson close; Back leaves it for that step.
            Command::Back if self.closing() => self.leave_close(),
            Command::Next if self.closing() => {}
            Command::Next if !self.quiet && self.stage == self.lesson().steps.len() => {
                self.open_close(cx)
            }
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

    /// The width-to-height ratio of the current step's art, or `None` without art.
    fn art_ratio(&mut self) -> Option<f32> {
        let file = self.asset()?.file.clone();
        Some(*self.art_ratios.entry(file).or_insert_with_key(|file| {
            image::image_dimensions(file)
                .ok()
                .filter(|&(w, h)| w > 0 && h > 0)
                .map_or(crate::theme::ART_FALLBACK_RATIO, |(w, h)| w as f32 / h as f32)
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
        let scale = 1. + self.zoom as f32 * 0.5;
        let caption = asset.description.clone();
        plate
            .id("reference-scroll")
            .relative()
            .overflow_scroll()
            .bg(rgb(crate::theme::SURFACE_STAGE))
            .child(
                img(asset.file.clone())
                    .absolute()
                    .top_0()
                    .left_0()
                    .w(relative(scale))
                    .h(relative(scale))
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
            .key_context(self.key_context())
            .map(|el| self.studio_actions(el, cx))
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(PAPER))
            .text_color(rgb(INK))
            .child(accessibility::keep_focus(&self.focus));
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
                .child(self.reference(div().w_full().flex_1().min_h_0()))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(self.button("Return · Esc", Command::Return, true, cx))
                        .child(self.reference_controls(cx)),
                );
        }
        let art_ratio = self.art_ratio();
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
        let beside = active_reference
            .then(|| instruction_column(f32::from(size.width), text, compact))
            .flatten();
        // The lesson title leads only the opening step; afterwards it is a small breadcrumb and
        // the step's own instruction is the largest text on screen.
        let opening = self.stage == 0;
        let words = step_text(prompt);
        let mut position = format!(
            "{phase}    ·    Step {} of {}",
            self.stage + 1,
            lesson.steps.len() + 1
        );
        if let Some(duration) = words.duration {
            position.push_str("    ·    ");
            position.push_str(duration);
        }
        let instructions = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .when_else(
                        opening,
                        |el| {
                            el.font_family(crate::theme::DISPLAY_FAMILY)
                                .text_size(crate::theme::LESSON_TITLE_SIZE)
                        },
                        |el| el.text_sm(),
                    )
                    .child(lesson.title.clone()),
            )
            .child(div().text_sm().text_color(rgb(GREEN)).child(position))
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .text_size(crate::theme::STEP_HEADLINE_SIZE)
                    .line_height(relative(crate::theme::STEP_HEADLINE_LEADING))
                    .child(words.headline.to_string()),
            )
            .when(!words.body.is_empty(), |el| {
                el.child(div().text_xl().child(words.body.to_string()))
            });
        let check_card = criterion.and_then(|id| lesson.criterion(id)).map(|c| {
            self_check_card(
                self.skill_title(&c.skill),
                c.prompt.clone(),
                f32::from(size.width),
                text,
                compact,
            )
        });
        let caption = active_reference
            .then(|| div().text_sm().child(self.asset().unwrap().description.clone()));
        let example_controls = self.asset().is_some().then(|| {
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
                .when(active_reference, |row| row.child(self.reference_controls(cx)))
        });
        let stage = if let Some(instruction_width) = beside {
            // The plate starts at the art's own height at the plate's width and gives up height
            // first when the stage is short, so the caption and example controls under it stay
            // in view. The instruction column beside it scrolls on its own.
            let plate_width = f32::from(size.width) - STAGE_MARGINS_REMS * text - instruction_width;
            let ratio = art_ratio.unwrap_or(crate::theme::ART_FALLBACK_RATIO);
            div()
                .id("lesson-stage")
                .flex_1()
                .min_h_0()
                .flex()
                .gap_8()
                .px_8()
                .py_5()
                .child(
                    div()
                        .id("stage-scroll")
                        .flex_none()
                        .w(px(instruction_width))
                        .overflow_y_scroll()
                        .track_scroll(&self.scroll)
                        .child(instructions.w(px(instruction_width))),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(self.reference(
                            div().w_full().h(px(plate_width / ratio)).flex_shrink().min_h_0(),
                        ))
                        .children(caption.map(|c| c.flex_none()))
                        .children(example_controls.map(|c| c.flex_none())),
                )
        } else {
            let column = column_width(window, 920.);
            let gutters = if compact { 1.5 } else { 4. } * text;
            let art_width = f32::from(column) - gutters;
            let art_height = (art_width / art_ratio.unwrap_or(crate::theme::ART_FALLBACK_RATIO))
                .min(f32::from(size.height) * crate::theme::STACKED_ART_HEIGHT_SHARE);
            div()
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
                        .w(column)
                        .when_else(compact, |el| el.px_3(), |el| el.px_8())
                        .py_5()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(instructions)
                        .when(active_reference, |el| {
                            el.child(self.reference(div().w_full().h(px(art_height.max(0.)))))
                        })
                        .children(caption)
                        .children(example_controls),
                )
        };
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
            })
            .when(self.stage == lesson.steps.len(), |row| {
                row.child(self.button("Finish lesson →", Command::Next, true, cx))
            });
        // After the last step the lesson close takes the place of the stage and its footer.
        let (stage, footer, check_card) = if self.closing() {
            (self.lesson_close(whole_page, window, cx), self.close_footer(cx), None)
        } else {
            (stage.into_any_element(), footer.into_any_element(), check_card)
        };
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
        .children(check_card)
        .child(footer)
    }
}

/// The gutters either side of the self-check card (`px_8`), in multiples of the base text size.
const CHECK_MARGINS_REMS: f32 = 4.;
/// Width of the card's label column, in multiples of the base text size.
const CHECK_LABEL_REMS: f32 = 8.;
/// The card's padding (`p_3`), left border and the gap after its label (`gap_4`), together,
/// in multiples of the base text size, with a little to spare for the border.
const CHECK_INSET_REMS: f32 = 2.75;

/// The lesson's self-check as one card, pinned between the stage and the footer on every step
/// that uses it. It keeps the same place and width whether the step shows art or only text, so
/// it reads as a card that stays put from step to step, and it never takes the art's place.
///
/// The question gets a definite width so it wraps once, at the width it is painted: with only a
/// maximum, this GPUI version can wrap a closing "?" onto a line of its own.
fn self_check_card(skill: String, prompt: String, window_width: f32, rem: f32, compact: bool) -> Div {
    let width = (window_width - CHECK_MARGINS_REMS * rem).max(rem);
    // A narrow window stacks the label over the question, so no gap sits beside the label.
    let (label_width, question) = if compact {
        let inner = width - (CHECK_INSET_REMS - 1.) * rem;
        (inner, inner)
    } else {
        let label = CHECK_LABEL_REMS * rem;
        (label, width - label - CHECK_INSET_REMS * rem)
    };
    div().flex_none().px_8().pb_3().child(
        div()
            .w(px(width))
            .flex()
            .when(compact, |card| card.flex_col())
            .gap_4()
            .p_3()
            .rounded_md()
            .border_l_2()
            .border_color(rgb(GREEN))
            .bg(rgb(crate::theme::SURFACE_STAGE))
            .child(
                div()
                    .flex_none()
                    .w(px(label_width.max(0.)))
                    .flex()
                    .flex_col()
                    .text_sm()
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(GREEN))
                            .child("Self-check"),
                    )
                    .child(skill),
            )
            .child(div().w(px(question.max(rem))).child(prompt)),
    )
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
/// "Panel 1", stays part of the headline. Authored headlines replace this rule when lessons
/// gain a headline field.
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
            && matches!(unit, "second" | "seconds" | "minute" | "minutes" | "hour" | "hours")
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
        while chars.next_if(|&(_, q)| matches!(q, '”' | '’' | '"' | '\'')).is_some() {}
        match chars.peek() {
            None => return text.len(),
            Some(&(at, next)) if next.is_whitespace() => return at,
            Some(_) => {}
        }
    }
    text.len()
}

/// The gutters either side of the lesson stage (`px_8`) and the gap between its columns
/// (`gap_8`), together, in multiples of the base text size.
const STAGE_MARGINS_REMS: f32 = 6.;

/// How the lesson stage divides a window `window_width` wide at base text size `rem`: the
/// instruction column's width when the art stands on its own plate beside it, or `None` when
/// the window cannot spare a readable column and the art stacks under the instructions.
fn instruction_column(window_width: f32, rem: f32, compact: bool) -> Option<f32> {
    let stage = window_width - STAGE_MARGINS_REMS * rem;
    let width = (stage * (1. - crate::theme::STAGE_PLATE_SHARE))
        .min(crate::theme::INSTRUCTION_MEASURE_REMS * rem);
    (!compact && width >= crate::theme::INSTRUCTION_MIN_REMS * rem).then_some(width)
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

#[cfg(test)]
mod tests {
    use super::{STAGE_MARGINS_REMS, StepText, instruction_column, step_text};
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
        assert_eq!(step_text("1 minute · Draw only the opening.").duration, Some("1 minute"));
        let panel = step_text("Panel 1 · Route. Open your walking-map project.");
        assert_eq!((panel.duration, panel.headline), (None, "Panel 1 · Route"));
    }

    #[test]
    fn the_headline_is_the_first_whole_sentence() {
        let one = step_text("Draw four thumb-length boxes");
        assert_eq!((one.headline, one.body), ("Draw four thumb-length boxes", ""));
        let question = step_text("Where does it turn? Mark the point.");
        assert_eq!((question.headline, question.body), ("Where does it turn?", "Mark the point."));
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
            let prompts = lesson.steps.iter().map(|s| &s.prompt).chain([&lesson.transfer.prompt]);
            let headlines: Vec<_> = prompts.map(|p| step_text(p).headline).collect();
            for (n, headline) in headlines.iter().enumerate() {
                assert!(!headline.is_empty(), "{} step {} has no headline", lesson.id, n + 1);
            }
            for (n, pair) in headlines.windows(2).enumerate() {
                assert_ne!(pair[0], pair[1], "{} steps {} and {}", lesson.id, n + 1, n + 2);
            }
        }
        let mug = pack.lesson("mug").unwrap();
        let first = step_text(&mug.steps[0].prompt);
        assert_eq!(first.duration, Some("3 minutes"));
        assert_eq!(first.headline, "Stand a mug on the table so you can see through the handle");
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
                let title = skill.map(|s| s.title.as_str()).unwrap_or_default();
                assert!(!title.is_empty(), "{} {} has no skill title", lesson.id, criterion.id);
                assert!(labels.insert(title), "{} has two checks named {title}", lesson.id);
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
    fn instructions_keep_a_reading_measure() {
        let widest = crate::theme::INSTRUCTION_MEASURE_REMS * 16.;
        assert_eq!(instruction_column(2560., 16., false), Some(widest));
        assert_eq!(instruction_column(980., 16., true), None);
        assert_eq!(instruction_column(800., 16., false), None);
        assert_eq!(instruction_column(980., 24., false), None);
    }
}
