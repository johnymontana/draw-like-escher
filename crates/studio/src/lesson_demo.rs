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
