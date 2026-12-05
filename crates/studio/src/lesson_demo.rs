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
    pub(super) fn drill_target(&self) -> Option<u32> {
        self.lesson().steps.get(self.stage)?.repetitions
    }

    pub(super) fn drill_count(&self) -> u32 {
        self.drill_counts
            .get(&(self.lesson, self.stage))
            .copied()
            .unwrap_or(0)
    }

    pub(super) fn set_drill_count(&mut self, count: u32) {
        if let Some(target) = self.drill_target() {
            self.drill_counts
                .insert((self.lesson, self.stage), count.min(target));
        }
    }

    fn update_drill(&mut self, count: u32, cx: &mut Context<Self>) {
        self.set_drill_count(count);
        self.checkpoint(cx);
        cx.notify();
    }

    pub(super) fn drill_counter(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let target = self.drill_target()?;
        let count = self.drill_count();
        let count_focus = self.presentation.handle("drill-add", cx);
        let text = if count == target {
            format!("Set complete · {count} of {target} repetitions")
        } else {
            format!("{count} of {target} repetitions")
        };
        Some(
            super::accessibility::group("drill-tally", "Practice set")
                .flex()
                .flex_col()
                .gap(crate::theme::GAP_ROW)
                .child(super::accessibility::status("drill-progress", text))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(crate::theme::GAP_ROW)
                        // Keep counting and undoing in place when the set completes. Another
                        // click or key repeat on Count one must never restart or undo the set.
                        .when_else(
                            count < target,
                            |row| {
                                row.child(
                                    self.button_face("drill-add", "Count one", false).on_click(
                                        cx.listener(|this, _, _, cx| {
                                            this.update_drill(
                                                this.drill_count().saturating_add(1),
                                                cx,
                                            )
                                        }),
                                    ),
                                )
                            },
                            |row| {
                                row.child(
                                    div()
                                        .id("completed-drill-count")
                                        .track_focus(&count_focus)
                                        .role(Role::Label)
                                        .aria_label("Count one, set complete")
                                        .px(crate::theme::CONTROL_PAD_X)
                                        .py(crate::theme::CONTROL_PAD_Y)
                                        .border_1()
                                        .border_color(gpui::transparent_black())
                                        .text_sm()
                                        .child("Count one"),
                                )
                            },
                        )
                        .when(count > 0, |row| {
                            row.child(self.button_face("drill-undo", "Undo one", false).on_click(
                                cx.listener(|this, _, win, cx| {
                                    this.update_drill(this.drill_count().saturating_sub(1), cx);
                                    if this.drill_count() == 0 {
                                        this.presentation.handle("drill-add", cx).focus(win, cx);
                                    }
                                }),
                            ))
                        })
                        .when(count == target, |row| {
                            row.child(
                                self.button_face("drill-restart", "Start another set", false)
                                    .on_click(cx.listener(|this, _, win, cx| {
                                        this.update_drill(0, cx);
                                        this.presentation.handle("drill-add", cx).focus(win, cx);
                                    })),
                            )
                        }),
                )
                .into_any_element(),
        )
    }

    fn step_has_demo(&self) -> bool {
        self.lesson()
            .steps
            .get(self.stage)
            .is_some_and(|step| step.demo.is_some())
    }

    pub(super) fn demo_visible(&self) -> bool {
        self.step_has_demo()
            && self
                .demo_requested
                .unwrap_or_else(|| !self.rehearsed_lessons.contains(&self.lesson().id))
    }

    pub(super) fn demo_disclosure(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.step_has_demo() {
            return None;
        }
        let open = self.demo_visible();
        Some(
            self.button_face(
                "lesson-demo-disclosure",
                if open {
                    "Hide demonstration"
                } else {
                    "Show demonstration"
                },
                false,
            )
            .self_start()
            .aria_expanded(open)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.demo_requested = Some(!open);
                if open {
                    this.demo = None;
                }
                cx.notify();
            }))
            .into_any_element(),
        )
    }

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
            let source = Source::for_lesson(lesson, demo);
            cx.new(|cx| TechniqueDemo::new(source, start, cx))
        });
        self.demo = view.clone().map(|view| StepDemo {
            lesson: self.lesson,
            stage: self.stage,
            view,
        });
        view
    }

    /// D moves focus to the step's demonstration, wherever focus is in the lesson.
    pub(super) fn demo_actions(&self, el: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        if !crate::keymap::applies(FocusDemonstration::name_for_type(), self.key_context()) {
            return el;
        }
        el.on_action(cx.listener(|this, _: &FocusDemonstration, window, cx| {
            if this.closing() || !this.step_has_demo() {
                cx.propagate();
                return;
            }
            this.demo_requested = Some(true);
            if let Some(view) = this.step_demo(cx) {
                view.read(cx).plate_focus().focus(window, cx);
                cx.notify();
            }
        }))
    }
}

/// The demonstration laid out `width` pixels wide, its plate at most `max_plate_height` tall.
pub(super) fn mount(
    view: &Entity<TechniqueDemo>,
    width: f32,
    max_plate_height: f32,
    scroll: &ScrollHandle,
    cx: &mut App,
) -> AnyElement {
    view.update(cx, |demo, _| {
        demo.fit(width, max_plate_height);
        demo.set_scroll_region(scroll);
    });
    view.clone().into_any_element()
}

#[cfg(test)]
mod tests {
    use crate::printing::escape_html;
    use studio_curriculum::Pack;

    /// Every demonstration a bundled step shows reads as 4 to 8 stills, each with its text
    /// step, under that step, so its lesson can be completed from the stills alone. With
    /// `DLE_DEMO_STILLS_OUT` naming a folder, each one's stills are written there to look at.
    #[test]
    fn bundled_demonstrations_read_as_stills_with_text_steps() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../content/studio");
        let pack = Pack::load(root).unwrap();
        let out = std::env::var_os("DLE_DEMO_STILLS_OUT").map(std::path::PathBuf::from);
        let mut shown = 0;
        for lesson in &pack.lessons {
            for step in &lesson.steps {
                let Some(id) = step.demo.as_deref() else {
                    continue;
                };
                let demo = lesson.demo(id).unwrap();
                let file = &demo.demonstration;
                let reading = crate::demo_player::reading_html(demo, 3);
                assert_eq!(reading.matches("<figure>").count(), file.still_count());
                let captions = file
                    .stills
                    .iter()
                    .map(|s| &s.text)
                    .chain(file.photographs.iter().map(|p| &p.text));
                for caption in captions {
                    assert!(reading.contains(&escape_html(caption)), "{caption}");
                }
                assert_eq!(
                    reading.matches("data:image/").count(),
                    file.photographs.len() * 2
                        + if file.dissolve.is_some() {
                            file.stills.len() * 2
                        } else {
                            0
                        }
                );
                if let Some(dir) = &out {
                    let file = dir.join(format!("{}-{id}.html", lesson.id));
                    std::fs::write(file, &reading).unwrap();
                }
                shown += 1;
            }
        }
        let marks = pack.lesson("marks").unwrap();
        let with_demo = |step: &str| {
            marks
                .steps
                .iter()
                .find(|s| s.id == step)
                .and_then(|s| s.demo.clone())
        };
        assert_eq!(with_demo("sample").as_deref(), Some("ramp"));
        assert_eq!(with_demo("lift").as_deref(), Some("taper"));
        assert_eq!(with_demo("repeat").as_deref(), Some("hatching"));
        assert!(shown >= 3);
    }
}
