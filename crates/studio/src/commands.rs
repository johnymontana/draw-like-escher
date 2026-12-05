//! The studio window's key context and its handlers for the actions in `crate::keymap`.
use super::browser::CatalogCommand;
use super::shell::Room;
use super::study::Screen;
use super::{Command, Player};
use crate::keymap::{
    AllLessons, ComparisonGuides, DefaultText, Dismiss, DisplayControls, FollowPrerequisite,
    IndependentPrompt, LargerText, LessonTool, NextExampleStage, NextStage, OpenEvidence,
    OpenLesson, OpenPortfolio, OpenSketchbook, PreviousExampleStage, PreviousSelection,
    PreviousStage, PrintExercise, ReadingView, Record, ReferenceView, ReviewDrawing, SaveDrawing,
    ScrollPageDown, ScrollPageUp, SelectNext, SelectPrevious, ShowBench, ShowDesk, ShowEasel,
    ShowFlatFile, SmallerText, ToggleExample, UseThisSkill, WorkedExample, ZoomIn, ZoomOut,
};
use gpui::{prelude::*, *};

/// Register a handler only in the key contexts where `crate::keymap` binds its action, so the
/// menu bar disables the action elsewhere.
trait OnActionIn {
    fn on_action_in<A: Action>(
        self,
        context: &'static str,
        listener: impl Fn(&A, &mut Window, &mut App) + 'static,
    ) -> Self;
}

impl OnActionIn for Stateful<Div> {
    fn on_action_in<A: Action>(
        self,
        context: &'static str,
        listener: impl Fn(&A, &mut Window, &mut App) + 'static,
    ) -> Self {
        if crate::keymap::applies(A::name_for_type(), context) {
            self.on_action(listener)
        } else {
            self
        }
    }
}

impl Player {
    /// `Studio` plus the screen on show: `Home` (the Desk room), `Bench`, `Desk` (the Flat file
    /// and the record form), `Catalog`, `Reference` or `Lesson`.
    pub(super) fn key_context(&self) -> &'static str {
        if let Some(context) = self.room_key_context() {
            context
        } else if self.desk.screen.is_some() {
            "Studio Desk"
        } else if self.browser.is_some() {
            "Studio Catalog"
        } else if self.across_desk {
            "Studio AcrossDesk"
        } else if self.quiet {
            "Studio Reference"
        } else {
            "Studio Lesson"
        }
    }

    pub(super) fn studio_actions(
        &self,
        el: Stateful<Div>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let ctx = self.key_context();
        // The lesson opened from the catalog settles focus on its primary action before the
        // Enter that opened it is released; that key-up, the first one after the opening, must
        // not click the primary as well.
        let el = el
            .on_action_in(
                ctx,
                cx.listener(|_, _: &crate::keymap::ShowKeycaps, _, cx| {
                    crate::shortcut_preferences::show_keycaps(true, cx);
                }),
            )
            .capture_key_up(cx.listener(|this, event: &KeyUpEvent, window, cx| {
                if crate::keymap::releases_keycaps(event) {
                    crate::shortcut_preferences::show_keycaps(false, cx);
                }
                if let Some(at) = this.opened_on_enter.take()
                    && at.elapsed() < std::time::Duration::from_secs(2)
                {
                    window.prevent_default();
                }
            }));
        el.on_action_in(
            ctx,
            cx.listener(|this, _: &crate::keymap::DrawingHelp, window, cx| {
                this.open_drawing_help(window, cx)
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &crate::keymap::FollowAlong, window, cx| {
                this.open_warmup(window, cx)
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &crate::keymap::TechniqueLibrary, window, cx| {
                this.open_techniques(window, cx);
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &crate::keymap::AcrossDesk, window, cx| {
                if !this.closing() {
                    this.toggle_across_desk(window, cx);
                }
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &ReadingView, window, cx| this.open_reader(window, cx)),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &DisplayControls, window, cx| {
                this.toggle_presentation(window, cx)
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &LargerText, _, cx| this.font(1, cx)),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &SmallerText, _, cx| this.font(-1, cx)),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &DefaultText, _, cx| this.default_text(cx)),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &ScrollPageUp, window, cx| this.scroll_page(false, window, cx)),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &ScrollPageDown, window, cx| this.scroll_page(true, window, cx)),
        )
        .on_action_in(ctx, cx.listener(Self::dismiss))
        .on_action_in(
            ctx,
            cx.listener(|this, _: &SaveDrawing, _, cx| {
                if this.desk.screen == Some(Screen::Capture) {
                    this.save_drawing(cx);
                } else {
                    cx.propagate();
                }
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &OpenSketchbook, _, cx| {
                if this.quiet {
                    return cx.propagate();
                }
                this.open_sketchbook(cx);
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &AllLessons, _, cx| {
                if this.quiet {
                    return cx.propagate();
                }
                if this.browser.is_some() && this.rooms.room == Room::Easel {
                    this.catalog_command(CatalogCommand::Close, cx);
                } else {
                    this.desk.screen = None;
                    this.show_browser(cx);
                }
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &Record, window, cx| {
                if this.quiet || this.browser.is_some() {
                    return cx.propagate();
                }
                this.open_capture(window, cx);
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &OpenPortfolio, _, cx| this.open_portfolio(cx)),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &OpenEvidence, _, cx| this.open_evidence(cx)),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &PreviousStage, window, cx| {
                this.apply(Command::Back, window, cx)
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &NextStage, window, cx| this.apply(Command::Next, window, cx)),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &ToggleExample, window, cx| {
                this.apply(Command::Reveal, window, cx)
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &ReferenceView, window, cx| {
                this.apply(Command::Reference, window, cx)
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &ZoomIn, window, cx| this.apply(Command::Enlarge, window, cx)),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &ZoomOut, window, cx| this.apply(Command::Reduce, window, cx)),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &NextExampleStage, window, cx| {
                // A focused button takes Space on key-up.
                if !this.focus.is_focused(window) {
                    return cx.propagate();
                }
                this.apply(Command::NextExampleStage, window, cx)
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &PreviousExampleStage, window, cx| {
                // A focused button ignores Shift-Space, so this works wherever focus is.
                this.apply(Command::PreviousExampleStage, window, cx)
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &UseThisSkill, _, cx| {
                if this.browser.is_none() && this.next_lessons(this.lesson).is_empty() {
                    return cx.propagate();
                }
                this.show_next_lessons(cx);
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &PrintExercise, window, cx| {
                crate::printing::open_lesson(this.lesson(), this.stage, window, cx)
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &crate::keymap::PrintLessonPacket, window, cx| {
                crate::lesson_packet::open(this.pack.clone(), this.lesson, window, cx)
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &ComparisonGuides, window, cx| {
                if this.key_context() != "Studio Lesson" {
                    return cx.propagate();
                }
                this.open_guides(window, cx);
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &ReviewDrawing, window, cx| {
                if this.key_context() != "Studio Lesson"
                    || !crate::coach::reviewable(&this.lesson().id)
                {
                    return cx.propagate();
                }
                this.open_review(window, cx);
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &LessonTool, window, cx| {
                if this.terrain_lesson() {
                    this.open_terrain(window, cx);
                } else if this.tile_lesson() {
                    this.open_tile(window, cx);
                } else {
                    cx.propagate();
                }
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &SelectPrevious, _, cx| {
                this.catalog_command(CatalogCommand::Previous, cx)
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &SelectNext, _, cx| {
                this.catalog_command(CatalogCommand::Next, cx)
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &OpenLesson, window, cx| {
                // A focused button takes Enter on key-up.
                if !this.focus.is_focused(window) {
                    return cx.propagate();
                }
                this.opened_on_enter = Some(std::time::Instant::now());
                this.catalog_command(CatalogCommand::Open, cx)
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &IndependentPrompt, _, cx| {
                this.catalog_command(CatalogCommand::Independent, cx)
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &WorkedExample, _, cx| {
                this.catalog_command(CatalogCommand::WorkedExample, cx)
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, action: &FollowPrerequisite, _, cx| {
                this.catalog_command(CatalogCommand::Prerequisite(action.0), cx)
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &PreviousSelection, _, cx| {
                this.catalog_command(CatalogCommand::Back, cx)
            }),
        )
        .on_action(
            cx.listener(|_, _: &crate::keymap::PrintDrillSheet, window, cx| {
                crate::printing::open_drills(window, cx)
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &crate::keymap::SketchbookArchives, window, cx| {
                this.open_archive(window, cx)
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &ShowDesk, window, cx| {
                this.show_room(Room::Desk, false, window, cx)
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &ShowEasel, window, cx| {
                this.show_room(Room::Easel, false, window, cx)
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &ShowFlatFile, window, cx| {
                this.show_room(Room::FlatFile, false, window, cx)
            }),
        )
        .on_action_in(
            ctx,
            cx.listener(|this, _: &ShowBench, window, cx| {
                this.show_room(Room::Bench, false, window, cx)
            }),
        )
    }

    /// Escape backs out one level at a time: the display controls first, then the room's own
    /// levels (see `Player::back_one_level`).
    fn dismiss(&mut self, _: &Dismiss, window: &mut Window, cx: &mut Context<Self>) {
        if crate::shortcut_preferences::keycaps(cx).is_some() {
            crate::shortcut_preferences::show_keycaps(false, cx);
        } else if self.presentation.controls_open {
            self.toggle_presentation(window, cx);
        } else {
            self.back_one_level(window, cx);
        }
    }

    fn scroll_page(&mut self, down: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.page(down, window, cx);
    }
}
