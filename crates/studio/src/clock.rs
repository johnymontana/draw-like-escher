//! The studio clock (I-studio-clock): a silent hairline arc that drains over a timed step's
//! suggested minutes.
//!
//! The terms come from ADR-lesson-format-2 (accepted): on a timed step the clock is visible and
//! silent by default, and one key hides it for the session. It can be paused and extended. It
//! never advances the lesson, makes no sound and records no lateness: nothing here moves the
//! step, writes to the sketchbook or saves a preference, and a test below holds this module to
//! that. At zero the step stays where it is and its primary action is emphasised.
//!
//! The arc is sanguine, the learner's time. Its text equivalent counts down in 30-second steps
//! and is not announced; only a change the learner makes (pause, resume, a minute added, hide,
//! show) and reaching the suggested time are announced. Under reduced motion there is no arc,
//! only the text, redrawn every 30 seconds. Frames are requested only while a clock is running
//! and shown, at the arc's own resolution rather than every display frame.
use super::accessibility::{group, picture, status, words};
use super::{Player, step_text};
use crate::keymap::{ExtendClock, PauseClock, ToggleClock};
use crate::theme::rgb;
use gpui::{prelude::*, *};
use std::time::{Duration, Instant};
use studio_curriculum::Lesson;

/// What one "add a minute" adds.
const EXTENSION: Duration = Duration::from_secs(60);
/// The text equivalent counts down in steps of this length; under reduced motion it is also
/// how often the clock is redrawn.
const TEXT_STEP: Duration = Duration::from_secs(30);
/// The arc is redrawn this many times over its whole run, within the bounds below.
const ARC_STEPS: f64 = 360.;
const FASTEST_REDRAW: Duration = Duration::from_millis(16);
const SLOWEST_REDRAW: Duration = Duration::from_secs(1);
/// A redraw lands just after the moment it waits for, so the new text is already due.
const LANDING: Duration = Duration::from_millis(5);

/// The clock's state for the step on show. It lives only in memory: hiding lasts for the
/// session, and nothing about the clock is ever saved.
#[derive(Default)]
pub(super) struct StudioClock {
    /// The lesson and step being timed; a different step starts a fresh clock.
    step: Option<(usize, usize)>,
    /// The suggested time plus any minutes added; zero on an untimed step.
    total: Duration,
    /// Time counted before the current run.
    counted: Duration,
    /// When the current run began; `None` while paused.
    since: Option<Instant>,
    /// The learner hid the clock for the rest of the session.
    hidden: bool,
    /// The suggested time has been reached on this step.
    reached: bool,
    /// The clock's three actions are shown under its line. A new step folds them away.
    options: bool,
    /// The last change worth announcing. Empty announces nothing, so a new step is silent: the
    /// step position already says how long it suggests.
    news: &'static str,
    /// The pending redraw, while the clock runs and shows. Dropping it cancels it.
    repaint: Option<Task<()>>,
}

impl StudioClock {
    fn start(&mut self, step: (usize, usize), suggested: Option<Duration>, now: Instant) {
        self.step = Some(step);
        self.total = suggested.unwrap_or_default();
        self.counted = Duration::ZERO;
        self.since = suggested.map(|_| now);
        self.reached = false;
        self.options = false;
        self.news = "";
    }

    fn timed(&self) -> bool {
        !self.total.is_zero()
    }

    fn running(&self) -> bool {
        self.since.is_some()
    }

    fn elapsed(&self, now: Instant) -> Duration {
        self.counted
            + self
                .since
                .map_or(Duration::ZERO, |since| now.saturating_duration_since(since))
    }

    fn left(&self, now: Instant) -> Duration {
        self.total.saturating_sub(self.elapsed(now))
    }

    /// Note reaching the suggested time, once per step.
    fn tick(&mut self, now: Instant) {
        if self.timed() && !self.reached && self.left(now).is_zero() {
            self.reached = true;
            self.news = "Suggested time reached. Go on when you are ready.";
        }
    }

    /// Pause a running clock or resume a paused one. A clock at zero has nothing to pause.
    fn pause(&mut self, now: Instant) {
        if !self.timed() || self.left(now).is_zero() {
            return;
        }
        match self.since.take() {
            Some(since) => {
                self.counted += now.saturating_duration_since(since);
                self.news = "Studio clock paused";
            }
            None => {
                self.since = Some(now);
                self.news = "Studio clock running";
            }
        }
    }

    /// Add a minute. At zero the minute counts from now, not from when zero was reached.
    fn extend(&mut self, now: Instant) {
        if !self.timed() {
            return;
        }
        self.counted = self.elapsed(now).min(self.total);
        if self.since.is_some() {
            self.since = Some(now);
        }
        self.total += EXTENSION;
        self.reached = false;
        self.news = "A minute added to the studio clock";
    }

    /// Hide the clock for the session, or show it again.
    fn toggle_hidden(&mut self) {
        self.hidden = !self.hidden;
        self.options = false;
        self.news = if self.hidden {
            "Studio clock hidden"
        } else {
            "Studio clock shown"
        };
    }

    /// How long to wait before the clock next needs drawing.
    fn next_redraw(&self, now: Instant, reduced_motion: bool) -> Duration {
        let left = self.left(now);
        let step = TEXT_STEP.as_nanos();
        let to_text = match left.as_nanos() % step {
            0 => TEXT_STEP,
            rest => Duration::from_nanos(rest as u64),
        };
        let wait = if reduced_motion {
            to_text
        } else {
            self.total
                .div_f64(ARC_STEPS)
                .clamp(FASTEST_REDRAW, SLOWEST_REDRAW)
                .min(to_text)
        };
        wait.min(left) + LANDING
    }
}

/// `duration` as words, such as "2 minutes 30 seconds", rounded up to the text step.
pub(super) fn duration_words(duration: Duration) -> String {
    let halves = duration.as_secs_f64() / TEXT_STEP.as_secs_f64();
    let halves = halves.ceil() as u64;
    let (minutes, half) = (halves / 2, halves % 2 == 1);
    let minutes = match minutes {
        0 => String::new(),
        1 => "1 minute".into(),
        n => format!("{n} minutes"),
    };
    match (minutes.is_empty(), half) {
        (true, _) => "30 seconds".into(),
        (false, true) => format!("{minutes} 30 seconds"),
        (false, false) => minutes,
    }
}

/// The clock's text equivalent.
fn time_words(left: Duration, running: bool) -> String {
    if left.is_zero() {
        return "Suggested time reached".into();
    }
    let left = format!("{} left", duration_words(left));
    if running {
        left
    } else {
        format!("Paused · {left}")
    }
}

/// A duration as the step line writes it, such as "3 minutes" or "30 seconds".
fn parse_duration(text: &str) -> Option<Duration> {
    let (count, unit) = text.split_once(' ')?;
    let count: u64 = count.parse().ok()?;
    let seconds = match unit {
        "second" | "seconds" => 1,
        "minute" | "minutes" => 60,
        "hour" | "hours" => 3600,
        _ => return None,
    };
    Some(Duration::from_secs(count * seconds)).filter(|d| !d.is_zero())
}

/// The suggested time for step `stage` of `lesson` (the independent drawing after its last
/// step): the authored format 2 `minutes` when present, otherwise the duration the step line
/// shows from the prompt, such as "3 minutes". `None` on an untimed step.
fn suggested_time(lesson: &Lesson, stage: usize) -> Option<Duration> {
    authored_time(lesson, stage).map(test_duration)
}

/// The suggested time as the lesson gives it, without the debug override.
pub(super) fn authored_time(lesson: &Lesson, stage: usize) -> Option<Duration> {
    let step = lesson.steps.get(stage);
    let prompt = step.map_or(&lesson.transfer.prompt, |s| &s.prompt);
    let authored = step
        .and_then(|s| s.minutes)
        .filter(|m| m.is_finite() && *m > 0.)
        .map(|m| Duration::from_secs_f32(m * 60.));
    authored.or_else(|| step_text(prompt).duration.and_then(parse_duration))
}

/// The key bound to the clock action `name` on the lesson, as the reading view writes it.
fn clock_key(name: &str) -> String {
    crate::keymap::shortcuts()
        .into_iter()
        .find(|s| s.binding.action().name() == name)
        .map(|s| s.keys.to_uppercase())
        .unwrap_or_default()
}

/// What the reading view and the printed card say about the clock on step `stage` of `lesson`:
/// its suggested time and the keys that hide, pause and extend it. `None` on an untimed step.
pub(crate) fn clock_keys_html(lesson: &Lesson, stage: usize) -> Option<String> {
    let suggested = authored_time(lesson, stage)?;
    Some(format!(
        "<p><strong>Studio clock.</strong> On this step a silent clock in the studio counts down the suggested {}. It never moves the lesson on. {} hides it or shows it again, {} pauses or resumes it, and {} adds a minute.</p>",
        duration_words(suggested),
        clock_key(ToggleClock::name_for_type()),
        clock_key(PauseClock::name_for_type()),
        clock_key(ExtendClock::name_for_type()),
    ))
}

/// The element id of the clock's one compact control, which shows and folds its actions.
const CLOCK_OPTIONS: &str = "studio-clock-options";

/// Debug builds only: `DLE_STUDIO_CLOCK_SECONDS` replaces every timed step's suggested time, so
/// the clock can be checked without waiting minutes. Release builds ignore it.
fn test_duration(suggested: Duration) -> Duration {
    #[cfg(debug_assertions)]
    if let Some(seconds) = std::env::var("DLE_STUDIO_CLOCK_SECONDS")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|&s| s > 0)
    {
        return Duration::from_secs(seconds);
    }
    suggested
}

/// Paint the arc of time left, a `fraction` of a full turn, over a faint full ring. The arc
/// starts at twelve o'clock and its leading end sweeps clockwise as time passes.
fn paint_arc(window: &mut Window, bounds: Bounds<Pixels>, fraction: f32) {
    let width = crate::theme::CLOCK_STROKE;
    let radius = (f32::from(bounds.size.width).min(f32::from(bounds.size.height)) - width) / 2.;
    let center = bounds.center();
    let at = |turn: f32| {
        let angle = (turn - 0.25) * std::f32::consts::TAU;
        center + point(px(radius * angle.cos()), px(radius * angle.sin()))
    };
    let ring: Vec<_> = (0..=64).map(|i| at(i as f32 / 64.)).collect();
    crate::canvas::stroke(window, &ring, crate::theme::CLOCK_TRACK, width);
    if fraction > 0. {
        let segments = ((fraction * 64.).ceil() as usize).max(2);
        let arc: Vec<_> = (0..=segments)
            .map(|i| at(1. - fraction + fraction * i as f32 / segments as f32))
            .collect();
        crate::canvas::stroke(window, &arc, crate::theme::CLOCK_ARC, width);
    }
}

impl Player {
    /// The clock for the step on show, or `None` on an untimed step. Called while the lesson
    /// renders; it starts a fresh clock when the step has changed and keeps one redraw pending
    /// while the clock runs and shows.
    pub(super) fn studio_clock(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.closing() {
            // The lesson close covers the stage: the clock is not shown, so it asks for no frames.
            self.clock.repaint = None;
            return None;
        }
        let now = Instant::now();
        let here = (self.lesson, self.stage);
        if self.clock.step != Some(here) {
            let suggested = suggested_time(self.lesson(), self.stage);
            self.clock.start(here, suggested, now);
        }
        self.clock.tick(now);
        let clock = &self.clock;
        let left = clock.left(now);
        let reduced_motion = self.presentation.reduced_motion() || cx.reduce_motion();
        let wanted = clock.timed() && !clock.hidden && clock.running() && !left.is_zero();
        self.clock.repaint = wanted.then(|| {
            let wait = self.clock.next_redraw(now, reduced_motion);
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(wait).await;
                let _ = this.update(cx, |_, cx| cx.notify());
            })
        });
        let clock = &self.clock;
        if !clock.timed() {
            return None;
        }
        // Announces what the learner changed, and reaching the suggested time; never a tick.
        let news = div()
            .absolute()
            .size_0()
            .overflow_hidden()
            .child(status("studio-clock-news", clock.news));
        if clock.hidden {
            return Some(news.into_any_element());
        }
        let text = time_words(left, clock.running());
        let fraction = if clock.total.is_zero() {
            0.
        } else {
            left.as_secs_f32() / clock.total.as_secs_f32()
        };
        let control = |id: &'static str, label: &'static str| {
            self.presentation
                .keys
                .control(id, label)
                .cursor_pointer()
                .px(crate::theme::SMALL_CONTROL_PAD_X)
                .py(crate::theme::SMALL_CONTROL_PAD_Y)
                .text_sm()
                .whitespace_nowrap()
                .rounded(crate::theme::RADIUS_CONTROL)
                .border_1()
                .border_color(rgb(crate::theme::BORDER))
                .bg(rgb(crate::theme::CONTROL_FILL))
                .text_color(rgb(crate::theme::ON_CONTROL))
                .hover(|el| el.bg(rgb(crate::theme::HOVER_CONTROL)))
                .child(label)
        };
        let pause_label = if clock.running() {
            "Pause clock"
        } else {
            "Resume clock"
        };
        let options = clock.options;
        // One line: the arc, the time left and the one control that shows the clock's actions.
        let line = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(crate::theme::GAP_ROW)
            .when(!reduced_motion, |row| {
                row.child(
                    picture("studio-clock-arc", format!("Studio clock: {text}"))
                        .flex_none()
                        .size(crate::theme::CLOCK_DIAMETER)
                        .child(
                            canvas(
                                |_, _, _| {},
                                move |bounds, _, window, _| paint_arc(window, bounds, fraction),
                            )
                            .size_full(),
                        ),
                )
            })
            .child(
                crate::theme::mono(div())
                    .text_sm()
                    .child(words("studio-clock-time", text)),
            )
            .child(
                control(CLOCK_OPTIONS, "Clock options")
                    .aria_expanded(options)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clock.options = !this.clock.options;
                        cx.notify();
                    })),
            );
        let actions = options.then(|| {
            div()
                .flex()
                .flex_wrap()
                .gap(crate::theme::GAP_ROW)
                .when(!left.is_zero(), |row| {
                    row.child(
                        control("studio-clock-pause", pause_label)
                            .on_click(cx.listener(|this, _, _, cx| this.pause_clock(cx))),
                    )
                })
                .child(
                    control("studio-clock-extend", "Add a minute")
                        .on_click(cx.listener(|this, _, _, cx| this.extend_clock(cx))),
                )
                .child(
                    control("studio-clock-hide", "Hide clock")
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_clock(cx))),
                )
        });
        Some(
            group("studio-clock", "Studio clock")
                .flex()
                .flex_col()
                .gap(crate::theme::GAP_TIGHT)
                .child(line)
                .children(actions)
                .child(news)
                .into_any_element(),
        )
    }

    /// The clock's actions are shown under its line on the step on show.
    pub(super) fn clock_options_shown(&self) -> bool {
        self.clock.options && !self.closing() && self.clock.step == Some((self.lesson, self.stage))
    }

    /// Escape with the clock's actions shown: fold them away and give focus back to the control
    /// that shows them.
    pub(super) fn fold_clock_options(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.clock.options = false;
        self.presentation
            .keys
            .handle(CLOCK_OPTIONS, cx)
            .focus(window, cx);
        cx.notify();
    }

    /// The suggested time is reached on a shown clock: the footer emphasises the primary action.
    pub(super) fn clock_reached(&self) -> bool {
        self.clock.step == Some((self.lesson, self.stage))
            && self.clock.timed()
            && self.clock.reached
            && !self.clock.hidden
    }

    fn pause_clock(&mut self, cx: &mut Context<Self>) {
        self.clock.pause(Instant::now());
        cx.notify();
    }

    fn extend_clock(&mut self, cx: &mut Context<Self>) {
        self.clock.extend(Instant::now());
        cx.notify();
    }

    fn toggle_clock(&mut self, cx: &mut Context<Self>) {
        self.clock.toggle_hidden();
        cx.notify();
    }

    /// The clock's actions, on the lesson only, where `crate::keymap` binds them.
    pub(super) fn clock_actions(&self, el: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let context = self.key_context();
        let here = |name: &'static str| crate::keymap::applies(name, context);
        el.when(here(ToggleClock::name_for_type()), |el| {
            el.on_action(cx.listener(|this, _: &ToggleClock, _, cx| this.toggle_clock(cx)))
        })
        .when(here(PauseClock::name_for_type()), |el| {
            el.on_action(cx.listener(|this, _: &PauseClock, _, cx| this.pause_clock(cx)))
        })
        .when(here(ExtendClock::name_for_type()), |el| {
            el.on_action(cx.listener(|this, _: &ExtendClock, _, cx| this.extend_clock(cx)))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        LANDING, StudioClock, clock_keys_html, parse_duration, step_text, suggested_time,
        time_words,
    };
    use std::time::{Duration, Instant};

    fn secs(s: u64) -> Duration {
        Duration::from_secs(s)
    }

    #[test]
    fn the_clock_reads_the_step_line_and_the_authored_minutes() {
        assert_eq!(parse_duration("3 minutes"), Some(secs(180)));
        assert_eq!(parse_duration("1 minute"), Some(secs(60)));
        assert_eq!(parse_duration("30 seconds"), Some(secs(30)));
        assert_eq!(parse_duration("Panel 1"), None);
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/studio");
        let pack = studio_curriculum::Pack::load(root).unwrap();
        let mug = pack.lesson("mug").unwrap();
        if std::env::var_os("DLE_STUDIO_CLOCK_SECONDS").is_none() {
            assert_eq!(suggested_time(mug, 0), Some(secs(180)));
        }
        let untimed = pack
            .lessons
            .iter()
            .flat_map(|l| (0..l.steps.len()).map(move |n| (l, n)))
            .find(|(l, n)| {
                l.steps[*n].minutes.is_none() && step_text(&l.steps[*n].prompt).duration.is_none()
            })
            .expect("some step has no duration");
        assert_eq!(suggested_time(untimed.0, untimed.1), None);
    }

    /// The reading view names the clock's keys on every timed step, from the keymap.
    #[test]
    fn the_reading_view_names_the_clock_keys() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/studio");
        let pack = studio_curriculum::Pack::load(root).unwrap();
        let mug = pack.lesson("mug").unwrap();
        let note = clock_keys_html(mug, 0).expect("the first mug step is timed");
        for words in [
            "3 minutes",
            "M hides it",
            "W pauses or resumes it",
            "X adds a minute",
        ] {
            assert!(note.contains(words), "{words} in {note}");
        }
        let reading = super::super::accessibility::lesson_body(mug, 0, false, 1, false).unwrap();
        assert!(reading.contains(&note));
        let untimed = pack
            .lessons
            .iter()
            .flat_map(|l| (0..l.steps.len()).map(move |n| (l, n)))
            .find(|(l, n)| suggested_time(l, *n).is_none())
            .expect("some step has no suggested time");
        assert_eq!(clock_keys_html(untimed.0, untimed.1), None);
    }

    #[test]
    fn the_clock_counts_down_pauses_extends_and_stops_at_zero() {
        let t0 = Instant::now();
        let mut clock = StudioClock::default();
        clock.start((0, 0), Some(secs(180)), t0);
        assert_eq!(clock.news, "", "a new step is not announced by the clock");
        assert_eq!(time_words(clock.left(t0), true), "3 minutes left");
        let t1 = t0 + secs(31);
        assert_eq!(
            time_words(clock.left(t1), true),
            "2 minutes 30 seconds left"
        );
        clock.pause(t1);
        assert!(!clock.running());
        let t2 = t1 + secs(600);
        assert_eq!(clock.left(t2), secs(149), "a paused clock keeps its time");
        assert_eq!(
            time_words(clock.left(t2), false),
            "Paused · 2 minutes 30 seconds left"
        );
        clock.pause(t2);
        assert!(clock.running());
        let t3 = t2 + secs(149);
        clock.tick(t3);
        assert!(clock.reached && clock.left(t3).is_zero());
        assert_eq!(time_words(clock.left(t3), true), "Suggested time reached");
        // Zero stays put: pausing does nothing, and the clock never runs below zero.
        clock.pause(t3);
        assert!(clock.running());
        let t4 = t3 + secs(300);
        assert!(clock.left(t4).is_zero());
        // A minute added at zero counts from now.
        clock.extend(t4);
        assert!(!clock.reached);
        assert_eq!(clock.left(t4), secs(60));
        assert_eq!(time_words(clock.left(t4 + secs(1)), true), "1 minute left");
    }

    #[test]
    fn hiding_lasts_for_the_session() {
        let t0 = Instant::now();
        let mut clock = StudioClock::default();
        clock.toggle_hidden();
        clock.start((0, 1), Some(secs(60)), t0);
        assert!(clock.hidden, "a new step keeps the clock hidden");
        clock.toggle_hidden();
        assert!(!clock.hidden);
    }

    #[test]
    fn redraws_follow_the_arc_or_the_thirty_second_text() {
        let t0 = Instant::now();
        let mut clock = StudioClock::default();
        clock.start((0, 0), Some(secs(180)), t0);
        // Reduced motion: only when the text changes, every 30 seconds.
        assert_eq!(clock.next_redraw(t0, true), secs(30) + LANDING);
        assert_eq!(clock.next_redraw(t0 + secs(10), true), secs(20) + LANDING);
        // With motion: at the arc's resolution, half a second over three minutes.
        assert_eq!(
            clock.next_redraw(t0, false),
            Duration::from_millis(500) + LANDING
        );
        // Never past zero.
        assert_eq!(
            clock.next_redraw(t0 + Duration::from_millis(179_900), false),
            Duration::from_millis(100) + LANDING
        );
    }

    #[test]
    fn the_clock_never_moves_the_lesson_sounds_or_records_anything() {
        let source = include_str!("clock.rs");
        let code = &source[..source.find("#[cfg(test)]").unwrap()];
        for forbidden in [
            "go_to(",
            "apply(",
            "Command::",
            "checkpoint",
            "studio_library",
            "Library",
            "save",
            "store(",
            "std::fs",
            "beep",
            "sound",
        ] {
            let found = code
                .lines()
                .filter(|l| !l.trim_start().starts_with("//"))
                .any(|l| l.contains(forbidden));
            assert!(!found, "the clock must not use {forbidden}");
        }
    }
}
