//! The lesson footer: Back and one primary action, with every other lesson command in an
//! overflow tray. Labels carry no shortcuts, because the menu bar lists them. Only Space and the
//! back arrow show, as keycaps, because the hand that is not drawing rests on them.
use super::{Command, Player};
use crate::player::accessibility::StudioControl;
use crate::theme::rgb;
use gpui::{prelude::*, *};
use studio_curriculum::StepKind;

/// A lesson command kept in the overflow tray. Each one also has a menu item and a shortcut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Overflow {
    Record,
    UseThisSkill,
    Print,
    Packet,
    Guides,
    Review,
    Terrain,
    Tile,
}

impl Overflow {
    const ALL: [Overflow; 8] = [
        Overflow::Record,
        Overflow::UseThisSkill,
        Overflow::Print,
        Overflow::Packet,
        Overflow::Guides,
        Overflow::Review,
        Overflow::Terrain,
        Overflow::Tile,
    ];

    fn label(self) -> &'static str {
        match self {
            Overflow::Record => "Record drawing",
            Overflow::UseThisSkill => "Use this skill",
            Overflow::Print => "Print exercise",
            Overflow::Packet => "Print lesson packet",
            Overflow::Guides => "Measure a proportion",
            Overflow::Review => "Review this drawing",
            Overflow::Terrain => "Terrain profile",
            Overflow::Tile => "Tile preview",
        }
    }

    fn id(self) -> &'static str {
        match self {
            Overflow::Record => "record-drawing",
            Overflow::UseThisSkill => "use-this-skill",
            Overflow::Print => "print-exercise",
            Overflow::Packet => "print-lesson-packet",
            Overflow::Guides => "comparison-guides",
            Overflow::Review => "drawing-review",
            Overflow::Terrain => "terrain-profile",
            Overflow::Tile => "tile-preview",
        }
    }

    /// The named action behind the command, which the menu bar and the keymap list.
    #[cfg(test)]
    fn action(self) -> Box<dyn Action> {
        use crate::keymap::*;
        match self {
            Overflow::Record => Box::new(Record),
            Overflow::UseThisSkill => Box::new(UseThisSkill),
            Overflow::Print => Box::new(PrintExercise),
            Overflow::Packet => Box::new(PrintLessonPacket),
            Overflow::Guides => Box::new(ComparisonGuides),
            Overflow::Review => Box::new(ReviewDrawing),
            Overflow::Terrain | Overflow::Tile => Box::new(LessonTool),
        }
    }
}

/// The tray toggle's element id.
pub(super) const MORE: &str = "lesson-more";
/// The primary action's element id.
pub(super) const PRIMARY: &str = "primary-action";

impl Player {
    /// Put recording beside the paper task where a learner makes or reviews their own drawing.
    fn record_in_footer(&self) -> bool {
        matches!(
            self.lesson().steps.get(self.stage).map(|step| &step.kind),
            None | Some(StepKind::Practice | StepKind::Revision | StepKind::SelfCheck)
        )
    }

    /// The tray's commands on the step on show, in tray order.
    pub(super) fn overflow(&self) -> Vec<Overflow> {
        let lesson = self.lesson();
        let reflecting = self.stage == lesson.steps.len()
            || lesson
                .steps
                .get(self.stage)
                .is_some_and(|s| s.kind == StepKind::Reflection);
        let mut items = Vec::new();
        if !self.record_in_footer() {
            items.push(Overflow::Record);
        }
        if reflecting && !self.next_lessons(self.lesson).is_empty() {
            items.push(Overflow::UseThisSkill);
        }
        items.extend([Overflow::Print, Overflow::Packet, Overflow::Guides]);
        if crate::coach::reviewable(&lesson.id) {
            items.push(Overflow::Review);
        }
        if self.terrain_lesson() {
            items.push(Overflow::Terrain);
        } else if self.tile_lesson() {
            items.push(Overflow::Tile);
        }
        items
    }

    fn overflow_focus(&self, item: Overflow, cx: &mut App) -> FocusHandle {
        self.presentation.handle(item.id(), cx)
    }

    /// Open or close the tray. Opening moves focus to its first command; closing gives it back
    /// to the toggle.
    pub(super) fn toggle_tray(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.tray {
            return self.close_tray(window, cx);
        }
        self.tray = true;
        if let Some(&first) = self.overflow().first() {
            self.overflow_focus(first, cx).focus(window, cx);
        }
        cx.notify();
    }

    /// Close the tray, giving focus back to the toggle if it was inside.
    pub(super) fn close_tray(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let inside = window.focused(cx).is_some_and(|focused| {
            Overflow::ALL
                .into_iter()
                .any(|item| self.overflow_focus(item, cx) == focused)
        });
        self.tray = false;
        if inside {
            self.presentation.handle(MORE, cx).focus(window, cx);
        }
        cx.notify();
    }

    fn run_overflow(&mut self, item: Overflow, window: &mut Window, cx: &mut Context<Self>) {
        self.close_tray(window, cx);
        match item {
            Overflow::Record => self.open_capture(window, cx),
            Overflow::UseThisSkill => self.show_next_lessons(cx),
            Overflow::Print => crate::printing::open_lesson(self.lesson(), self.stage, window, cx),
            Overflow::Packet => {
                crate::lesson_packet::open(self.pack.clone(), self.lesson, window, cx)
            }
            Overflow::Guides => self.open_guides(window, cx),
            Overflow::Review => self.open_review(window, cx),
            Overflow::Terrain => self.open_terrain(window, cx),
            Overflow::Tile => self.open_tile(window, cx),
        }
    }

    /// A small key label beside a button's text.
    fn keycap(key: &'static str, primary: bool) -> Div {
        crate::theme::mono(div())
            .px(crate::theme::TAG_PAD_X)
            .rounded(crate::theme::RADIUS_KEYCAP)
            .border_1()
            .border_color(rgb(if primary {
                crate::theme::ON_PRIMARY
            } else {
                crate::theme::BORDER
            }))
            .text_xs()
            .child(key)
    }

    /// A lesson button with an optional keycap.
    pub(super) fn key_button(
        &self,
        id: &'static str,
        label: &'static str,
        keycap: Option<&'static str>,
        command: Command,
        primary: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.button(id, label, command, primary, cx)
            .when_some(keycap, |el, key| {
                el.flex()
                    .items_center()
                    .gap(crate::theme::GAP_ROW)
                    .child(Self::keycap(key, primary))
            })
    }

    /// The step's primary action. It is focused after each step change, so Space on it keeps
    /// Space's own meaning, the next stage of a worked example, and never leaves the example;
    /// Enter runs the action shown.
    fn primary_button(
        &self,
        label: &'static str,
        keycap: Option<&'static str>,
        command: Command,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.button_face(PRIMARY, label, true)
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                let space = matches!(
                    event,
                    ClickEvent::Keyboard(click) if click.button == KeyboardButton::Space
                );
                let command = if space {
                    Command::NextExampleStage
                } else {
                    command
                };
                this.apply(command, window, cx)
            }))
            // The studio clock reached the step's suggested time: the step stays, and the way on
            // stands out.
            .when(self.clock_reached(), |el| {
                el.px(crate::theme::PRIMARY_EMPHASIS_PAD_X)
                    .font_weight(FontWeight::BOLD)
            })
            .when_some(keycap, |el, key| {
                el.flex()
                    .items_center()
                    .gap(crate::theme::GAP_ROW)
                    .child(Self::keycap(key, true))
            })
    }

    /// The tray toggle, shown pressed while the tray is open.
    fn tray_toggle(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        self.presentation
            .keys
            .control(MORE, "More")
            .studio_pressed(self.tray)
            .aria_expanded(self.tray)
            .cursor_pointer()
            .px(crate::theme::CONTROL_PAD_X)
            .py(crate::theme::CONTROL_PAD_Y)
            .text_sm()
            .whitespace_nowrap()
            .rounded(crate::theme::RADIUS_CONTROL)
            .border_1()
            .border_color(rgb(crate::theme::BORDER))
            // Pressed while open: the selected fill with its light text, and no hover fill under
            // that text (I-state-contrast).
            .map(|el| match self.tray {
                true => el.studio_selected(),
                false => el
                    .bg(rgb(crate::theme::CONTROL_FILL))
                    .hover(|el| el.bg(rgb(crate::theme::HOVER_CONTROL))),
            })
            .on_click(cx.listener(|this, _, window, cx| this.toggle_tray(window, cx)))
            .flex()
            .items_center()
            .gap(crate::theme::GAP_TIGHT)
            .child(crate::icons::icon("drawer").text_color(rgb(if self.tray {
                crate::theme::ON_SELECTED
            } else {
                crate::theme::ON_CONTROL
            })))
            .child("More")
    }

    /// The open tray: a list that rises from the toggle, above the footer. It follows the
    /// toggle in the tab order, so Tab walks its commands before Back and the primary action.
    fn tray(&self, cx: &mut Context<Self>) -> Div {
        let items = self.overflow();
        div()
            .absolute()
            .bottom_full()
            .left_8()
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_TIGHT)
            .p(crate::theme::TRAY_PAD)
            .rounded(crate::theme::RADIUS_CARD)
            .border_1()
            .border_color(rgb(crate::theme::BORDER))
            .bg(rgb(crate::theme::CONTROL_FILL))
            .shadow_md()
            .children(items.into_iter().map(|item| {
                self.presentation
                    .keys
                    .control(item.id(), item.label())
                    .cursor_pointer()
                    .px(crate::theme::CONTROL_PAD_X)
                    .py(crate::theme::CONTROL_PAD_Y)
                    .text_sm()
                    .whitespace_nowrap()
                    .rounded(crate::theme::RADIUS_CONTROL)
                    .border_1()
                    .border_color(transparent_black())
                    .hover(|el| el.bg(rgb(crate::theme::HOVER_CONTROL)))
                    .on_click(
                        cx.listener(move |this, _, window, cx| this.run_overflow(item, window, cx)),
                    )
                    .child(item.label())
            }))
    }

    /// One tab stop for the lesson's steps. The active segment is taller as well as darker.
    fn step_strip(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let count = self.lesson().steps.len();
        let current = self.stage;
        let focus = self.presentation.keys.handle("lesson-step-strip", cx);
        let increment = cx.entity().downgrade();
        let decrement = increment.clone();
        let label = format!("Step {} of {count}", current + 1);
        div()
            .id("lesson-step-strip")
            .role(Role::Slider)
            .aria_label("Lesson steps")
            .aria_value(label.clone())
            .aria_numeric_value((current + 1) as f64)
            .aria_min_numeric_value(1.)
            .aria_max_numeric_value(count as f64)
            .aria_numeric_value_step(1.)
            .track_focus(&focus)
            .on_a11y_action(AccessibleAction::Increment, move |_, _, cx| {
                let _ = increment.update(cx, |this, cx| this.select_strip_step(current + 1, cx));
            })
            .on_a11y_action(AccessibleAction::Decrement, move |_, _, cx| {
                let _ = decrement.update(cx, |this, cx| {
                    this.select_strip_step(current.saturating_sub(1), cx)
                });
            })
            .on_action(cx.listener(|this, _: &crate::keymap::NextStage, _, cx| {
                this.select_strip_step(this.stage + 1, cx);
                cx.stop_propagation();
            }))
            .on_action(
                cx.listener(|this, _: &crate::keymap::PreviousStage, _, cx| {
                    this.select_strip_step(this.stage.saturating_sub(1), cx);
                    cx.stop_propagation();
                }),
            )
            .w_full()
            .flex()
            .items_center()
            .gap(crate::theme::GAP_ROW)
            .px(crate::theme::TAG_PAD_X)
            .border_2()
            .border_color(transparent_black())
            .rounded(crate::theme::RADIUS_CONTROL)
            .focus(|style| style.border_color(rgb(crate::theme::FOCUS_RING)))
            .child(div().text_sm().whitespace_nowrap().child(label))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .children((0..count).map(|step| {
                        let focus = focus.clone();
                        div()
                            .id(("step-segment", step))
                            .flex_1()
                            .h(crate::theme::STEP_STRIP_HIT)
                            .flex()
                            .items_center()
                            .px(crate::theme::STEP_DIVIDER_INSET)
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, window, cx| {
                                    focus.focus(window, cx);
                                    this.select_strip_step(step, cx);
                                }),
                            )
                            .child(
                                div()
                                    .w_full()
                                    .h(if step == current { px(10.) } else { px(4.) })
                                    .rounded(crate::theme::RADIUS_KEYCAP)
                                    .border_1()
                                    .border_color(rgb(crate::theme::BORDER))
                                    .when(step <= current, |mark| {
                                        mark.bg(rgb(crate::theme::TEXT_ON_BENCH))
                                    }),
                            )
                    })),
            )
    }

    fn select_strip_step(&mut self, target: usize, cx: &mut Context<Self>) {
        let target = target.min(self.lesson().steps.len().saturating_sub(1));
        if target != self.stage {
            self.go_to(target);
            self.checkpoint(cx);
            cx.notify();
        }
    }

    /// The lesson footer: the tray toggle on the left, Back and the step's one primary action on
    /// the right. The row wraps when the window or type size leaves too little space.
    pub(super) fn lesson_footer(&self, compact: bool, cx: &mut Context<Self>) -> Div {
        let (label, command, keycap) = if self.example_follows() {
            ("Next stage", Command::NextExampleStage, Some("Space"))
        } else if self.at_finish() {
            (self.finish_label(), Command::Next, None)
        } else {
            ("Next", Command::Next, None)
        };
        let compact_button = |button: Stateful<Div>| {
            button.when(compact, |el| {
                el.px(crate::theme::GAP_TIGHT)
                    .py(crate::theme::SMALL_CONTROL_PAD_Y)
            })
        };
        let navigation = div()
            .relative()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(if compact {
                crate::theme::GAP_TIGHT
            } else {
                crate::theme::GAP_ROW
            })
            .child(compact_button(self.tray_toggle(cx)))
            .when(
                self.tray || self.presentation.keys.keycaps.is_some(),
                |row| row.child(self.tray(cx)),
            )
            .when(self.record_in_footer(), |row| {
                row.child(compact_button(
                    self.button_face(
                        "record-step-drawing",
                        if compact { "Record" } else { "Record drawing" },
                        false,
                    )
                    .aria_label("Record drawing")
                    .on_click(cx.listener(|this, _, win, cx| this.open_capture(win, cx))),
                ))
            })
            .child(div().flex_1())
            .when(self.stage > 0, |row| {
                row.child(compact_button(self.key_button(
                    "step-back",
                    "Back",
                    (!compact).then_some("←"),
                    Command::Back,
                    false,
                    cx,
                )))
            })
            .child(compact_button(
                self.primary_button(label, keycap, command, cx),
            ));
        div()
            .flex_none()
            .flex()
            .flex_col()
            .border_t_1()
            .border_color(rgb(crate::theme::BORDER))
            .px(if compact {
                crate::theme::GUTTER_COMPACT
            } else {
                crate::theme::GUTTER
            })
            .py(if compact {
                crate::theme::SMALL_CONTROL_PAD_Y
            } else {
                crate::theme::BAND_PAD_Y
            })
            .when(self.stage < self.lesson().steps.len(), |el| {
                el.child(self.step_strip(cx))
            })
            .child(navigation)
    }
}

#[cfg(test)]
mod tests {
    use super::Overflow;
    use crate::menus::{Platform, menus, shortcut_for, visit};

    #[test]
    fn every_tray_command_has_a_menu_item_and_a_shortcut() {
        for platform in [Platform::Mac, Platform::Linux] {
            let mut listed = Vec::new();
            visit(&menus(platform), &mut |_, _, action| {
                listed.push(action.boxed_clone())
            });
            for item in Overflow::ALL {
                let action = item.action();
                assert!(
                    listed.iter().any(|a| a.partial_eq(action.as_ref())),
                    "{item:?} has no menu item"
                );
                assert!(
                    shortcut_for(action.as_ref(), platform).is_some(),
                    "{item:?} has no shortcut"
                );
            }
        }
    }

    #[test]
    fn labels_carry_no_shortcuts() {
        for item in Overflow::ALL {
            assert!(!item.label().contains('·'), "{}", item.label());
        }
    }
}
