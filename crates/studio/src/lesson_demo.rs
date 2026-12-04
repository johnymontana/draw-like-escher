//! Where a lesson step mounts its demonstration (I-demo-player). The player itself is
//! `crate::demo_player`; the lesson only makes it, sizes it and moves focus to it.
use super::Player;
use crate::demo_player::{Source, TechniqueDemo};
use crate::keymap::FocusDemonstration;
use gpui::{prelude::*, *};

/// The demonstration on show and the lesson step it belongs to.
pub(super) struct StepDemo {
    lesson: usize,
    stage: usize,
    view: Entity<TechniqueDemo>,
}

impl StepDemo {
    /// Whether focus is anywhere in the demonstration.
    pub(super) fn holds_focus(&self, window: &Window, cx: &App) -> bool {
        self.view.read(cx).holds_focus(window)
    }
}

impl Player {
    /// The current step's demonstration, made when the step is first shown and dropped when the
    /// step changes, so every step's demonstration opens paused at its start, or at the still
    /// the step names.
    pub(super) fn step_demo(&mut self, cx: &mut Context<Self>) -> Option<Entity<TechniqueDemo>> {
        if let Some(shown) = &self.demo
            && (shown.lesson, shown.stage) == (self.lesson, self.stage)
        {
            return Some(shown.view.clone());
        }
        let lesson = self.lesson();
        let demo = lesson
            .steps
            .get(self.stage)
            .and_then(|step| step.demo.as_deref())
            .and_then(|id| lesson.demo(id));
        // A step that teaches a later part of a shared demonstration opens it at that still.
        let start = lesson
            .steps
            .get(self.stage)
            .and_then(|step| step.demo_still)
            .map(|still| still.saturating_sub(1));
        let view = demo.map(|demo| {
            let source = Source::strokes(demo);
            cx.new(|cx| TechniqueDemo::new(source, start, cx))
        });
        self.demo = view.clone().map(|view| StepDemo {
            lesson: self.lesson,
            stage: self.stage,
            view,
        });
        view
    }

    /// When focus comes into the demonstration, by D or Tab, scroll the plate column back to its
    /// top, where the demonstration sits, so the focused plate or control is in view after the
    /// learner has scrolled down to the reference art.
    pub(super) fn reveal_focused_demo(&mut self, window: &Window, cx: &App) {
        let focused = self
            .demo
            .as_ref()
            .is_some_and(|d| d.holds_focus(window, cx));
        if focused && !self.demo_focused {
            self.plate_scroll.set_offset(Point::default());
        }
        self.demo_focused = focused;
    }

    /// D moves focus to the step's demonstration, wherever focus is in the lesson.
    pub(super) fn demo_actions(&self, el: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        if !crate::keymap::applies(FocusDemonstration::name_for_type(), self.key_context()) {
            return el;
        }
        el.on_action(cx.listener(|this, _: &FocusDemonstration, window, cx| {
            match this.demo.as_ref().filter(|_| !this.closing()) {
                Some(shown) => {
                    let plate = shown.view.read(cx).plate_focus();
                    plate.focus(window, cx)
                }
                None => cx.propagate(),
            }
        }))
    }
}

/// The demonstration laid out `width` pixels wide, its plate at most `max_plate_height` tall.
pub(super) fn mount(
    view: &Entity<TechniqueDemo>,
    width: f32,
    max_plate_height: f32,
    cx: &mut App,
) -> AnyElement {
    view.update(cx, |demo, _| demo.fit(width, max_plate_height));
    view.clone().into_any_element()
}
