//! The one-window shell (ADR-single-window-shell): a rail at the window's left edge that moves
//! between four rooms, a breadcrumb at the top of the room, and the room itself.
//!
//! - **Desk** is home: where the learner stopped, and the way to everything else.
//! - **Easel** is the lesson, with the catalogue above it and the record form beside it.
//! - **Flat file** is the sketchbook, with the portfolio and skill evidence as views of it.
//! - **Bench** holds the workshop tools.
//!
//! The rooms keep one focus order, rail then room then the room's actions, because the rail's
//! focus handles sort ahead of the window root: settling focus from the root reaches the room's
//! first control, and Shift-Tab from there reaches the rail. Escape goes back one level, ending
//! on the rail, as [`Player::back_one_level`] describes.
//!
//! The first launch opens straight into the first lesson; a launch that finds a saved place
//! opens on the Desk.
use super::accessibility::{Settle, StudioControl, group, heading, status, words};
use super::study::Screen;
use super::{Command, Player, stage_name};
use crate::theme::rgb;
use crate::tool_reading::{ReadableTool, ToolReading};
use gpui::{prelude::*, *};

struct BenchTool {
    id: &'static str,
    title: &'static str,
    task: &'static str,
    example: (&'static str, &'static str),
    open: fn(&mut Player, &mut Window, &mut Context<Player>),
    needs_library: bool,
}

const BENCH_TOOLS: [BenchTool; 3] = [
    BenchTool {
        id: "bench-tile",
        title: "Tile preview",
        task: "Trace one tile and see where the neighboring edges meet.",
        example: ("escher-tile", "bird-predict"),
        open: Player::open_tile,
        needs_library: false,
    },
    BenchTool {
        id: "bench-terrain",
        title: "Terrain profile",
        task: "Mark a path across a hill and compare its rise with your pencil profile.",
        example: ("maps-contours", "profile"),
        open: Player::open_terrain,
        needs_library: false,
    },
    BenchTool {
        id: "bench-paper-screens",
        title: "Paper screens",
        task: "Arrange your pencil screens in order and hand the first one to a reader.",
        example: ("ui-alternatives", "field-thumbnails"),
        open: Player::open_paper_screens,
        needs_library: true,
    },
];

/// One of the studio's four rooms, in rail order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Room {
    Desk,
    #[default]
    Easel,
    FlatFile,
    Bench,
}

impl Room {
    pub(super) const ALL: [Room; 4] = [Room::Desk, Room::Easel, Room::FlatFile, Room::Bench];

    pub(super) fn label(self) -> &'static str {
        match self {
            Room::Desk => "Desk",
            Room::Easel => "Easel",
            Room::FlatFile => "Sketchbook",
            Room::Bench => "Bench",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Room::Desk => "pin",
            Room::Easel => "pencil",
            Room::FlatFile => "drawer",
            Room::Bench => "dividers",
        }
    }

    /// The element id of the room's rail item.
    fn id(self) -> &'static str {
        match self {
            Room::Desk => "room-desk",
            Room::Easel => "room-easel",
            Room::FlatFile => "room-flat-file",
            Room::Bench => "room-bench",
        }
    }
}

#[derive(Default)]
struct LessonLayers {
    across_desk: bool,
    reference: bool,
    tray: bool,
    clock: bool,
    demo_focused: bool,
}

#[derive(Debug, PartialEq)]
enum LessonBack {
    AcrossDesk,
    Reference,
    Tray,
    Clock,
    Demo,
    Catalogue,
}

impl LessonLayers {
    fn back(&self) -> LessonBack {
        if self.across_desk {
            LessonBack::AcrossDesk
        } else if self.reference {
            LessonBack::Reference
        } else if self.tray {
            LessonBack::Tray
        } else if self.clock {
            LessonBack::Clock
        } else if self.demo_focused {
            LessonBack::Demo
        } else {
            LessonBack::Catalogue
        }
    }
}

/// A tool takes its source and reading view with it, including when opened across rooms.
struct MountedTool {
    title: &'static str,
    origin: Room,
    screen: Option<Screen>,
    opener: Option<FocusHandle>,
    from_help: bool,
    previous_scroll: (ScrollHandle, Point<Pixels>),
    focus: FocusHandle,
    view: AnyView,
    read: Box<dyn Fn(&App) -> ToolReading>,
}

impl MountedTool {
    fn return_label(&self) -> &'static str {
        if self.from_help {
            return "Return to drawing help";
        }
        match (self.origin, self.screen) {
            (Room::Bench, _) => "Return to Bench",
            (Room::FlatFile, Some(Screen::Portfolio)) => "Return to portfolio",
            (Room::FlatFile, _) => "Return to sketchbook",
            (Room::Desk, _) => "Return to Desk",
            _ => "Return to lesson",
        }
    }
}

struct PaperSetup {
    stage: MountedTool,
    screens: Entity<crate::paper_screens::Screens>,
    return_after_save: bool,
}

/// The shell's own state: the room on show and where each room was left.
#[derive(Default)]
pub(super) struct Rooms {
    pub(super) room: Room,
    /// The Flat file view to show on return: the sketchbook, portfolio or skill evidence.
    shelf: Option<Screen>,
    bench: Option<MountedTool>,
    paper_setup: Option<PaperSetup>,
    easel_tool: Option<MountedTool>,
    /// The Desk's and the Bench's scroll area.
    pub(super) scroll: ScrollHandle,
}

impl Rooms {
    /// The rooms, with the rail's focus handles given to `keys` ahead of the window root in
    /// tab order, so Tab reaches the rail first and settling focus from the root skips it.
    pub(super) fn new(keys: &super::accessibility::MainFocus, cx: &mut App) -> Self {
        for room in Room::ALL {
            keys.seed(room.id(), &cx.focus_handle().tab_stop(true).tab_index(-1));
        }
        Self::default()
    }
}

/// The room shown from the Desk's resume card and from the Easel's place on the rail.
pub(super) const CONTINUE: &str = "desk-continue";
/// The breadcrumb's link to the catalogue, above a lesson.
const CRUMB_CATALOGUE: &str = "crumb-catalogue";
/// The breadcrumb's link to the sketchbook, above the portfolio or skill evidence.
const CRUMB_SKETCHBOOK: &str = "crumb-sketchbook";

impl Player {
    /// Show `room`. From the rail, focus stays on the room's rail item, where Tab goes on into
    /// the room; from a shortcut or a link, or from the rail item of the room already on show,
    /// focus settles in the room.
    pub(super) fn show_room(
        &mut self,
        room: Room,
        from_rail: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let moved = room != self.rooms.room;
        if moved {
            self.leave_room();
            match room {
                Room::FlatFile => match self.rooms.shelf {
                    Some(Screen::Portfolio) => self.open_portfolio(cx),
                    Some(Screen::Evidence) => self.open_evidence(cx),
                    _ => self.open_sketchbook(cx),
                },
                _ => self.rooms.room = room,
            }
            if room == Room::Desk {
                self.rooms.scroll.set_offset(Default::default());
                self.refresh_home(cx);
            }
            if room == Room::Easel && self.closing() {
                // A drawing saved meanwhile appears on the lesson close.
                self.load_close(cx);
            }
            // Leaving the Flat file from here never hands focus back to a lesson control.
            self.presentation.desk_origin = None;
        }
        if from_rail && moved {
            self.refocus = false;
            self.presentation
                .keys
                .handle(room.id(), cx)
                .focus(window, cx);
        } else {
            self.refocus = true;
        }
        cx.notify();
    }

    /// Close what belongs only to the room on show: the catalogue, lamp mode, the lesson's
    /// tray, the record form and a Flat file view. The lesson keeps its place.
    fn leave_room(&mut self) {
        self.rooms.paper_setup = None;
        self.rooms.bench = None;
        self.rooms.easel_tool = None;
        self.browser = None;
        self.quiet = false;
        self.across_desk = false;
        self.tray = false;
        self.presentation.catalog_origin = None;
        if self.desk.screen.take().is_some() {
            self.desk.message = None;
        }
    }

    /// Called when a desk screen opens: the record form belongs to the Easel and the other
    /// screens are the Flat file.
    pub(super) fn enter_screen(&mut self, screen: Screen) {
        if screen != Screen::Portfolio {
            self.rooms.paper_setup = None;
        }
        self.rooms.bench = None;
        self.across_desk = false;
        self.rooms.easel_tool = None;
        if screen == Screen::Capture {
            self.rooms.room = Room::Easel;
        } else {
            self.rooms.room = Room::FlatFile;
            self.rooms.shelf = Some(screen);
        }
    }

    /// Called when the library first opens. A saved place means the learner has drawn here
    /// before, so the studio opens on the Desk, unless the learner has already moved on.
    pub(super) fn open_on_desk(&mut self) {
        if self.rooms.room == Room::Easel
            && self.desk.screen.is_none()
            && self.browser.is_none()
            && !self.quiet
        {
            self.rooms.room = Room::Desk;
            self.refocus = true;
        }
    }

    /// Escape: back one level. A Flat file view returns to the sketchbook; on the Easel the
    /// record form, lamp mode, the tray and the clock's actions close, focus in a demonstration
    /// returns to the step, and the lesson rises to the catalogue. A room's top level, the Desk,
    /// the Bench, the sketchbook and the catalogue, returns to the room's place on the rail,
    /// where Escape stops.
    pub(super) fn back_one_level(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let in_demo = self
            .demo
            .as_ref()
            .is_some_and(|shown| shown.holds_focus(window, cx));
        if self.rooms.room == Room::FlatFile
            && self.desk.screen == Some(Screen::Portfolio)
            && self.close_guide_choices(cx)
        {
            return;
        }
        if self.desk.screen == Some(Screen::Portfolio) && self.rooms.paper_setup.is_some() {
            self.finish_paper_setup(cx);
            return;
        }
        if self.desk.screen == Some(Screen::Sketchbook) && self.back_to_drawers(cx) {
            return;
        }
        match self.rooms.room {
            Room::FlatFile
                if matches!(self.desk.screen, Some(Screen::Portfolio | Screen::Evidence)) =>
            {
                self.open_sketchbook(cx)
            }
            Room::Bench if self.rooms.bench.is_some() => self.close_bench_stage(cx),
            Room::Easel if self.rooms.easel_tool.is_some() => self.close_easel_tool(cx),
            Room::Easel if self.desk.screen.is_some() => self.leave_desk(window, cx),
            Room::Easel if self.drawing_help_open() => self.leave_drawing_help(cx),
            Room::Easel if self.browser.is_some() => self.focus_rail(window, cx),
            Room::Easel => {
                let layers = LessonLayers {
                    across_desk: self.across_desk,
                    reference: self.quiet,
                    tray: self.tray,
                    clock: self.clock_options_shown(),
                    demo_focused: in_demo,
                };
                match layers.back() {
                    LessonBack::AcrossDesk => self.toggle_across_desk(window, cx),
                    LessonBack::Reference => self.apply(Command::Return, window, cx),
                    LessonBack::Tray => self.close_tray(window, cx),
                    LessonBack::Clock => self.fold_clock_options(window, cx),
                    LessonBack::Demo => {
                        self.refocus = true;
                        cx.notify();
                    }
                    LessonBack::Catalogue => self.show_browser(cx),
                }
            }
            Room::Desk | Room::Bench | Room::FlatFile => self.focus_rail(window, cx),
        }
    }

    /// Up or Down on the rail: move focus to the room above or below, wrapping at the ends, as
    /// in a tab list. The room on show and everything in it stay as they are.
    fn move_along_rail(&mut self, step: isize, window: &mut Window, cx: &mut Context<Self>) {
        let keys = &self.presentation.keys;
        let Some(at) = Room::ALL
            .iter()
            .position(|room| keys.handle(room.id(), cx).is_focused(window))
        else {
            return cx.propagate();
        };
        let next = (at as isize + step).rem_euclid(Room::ALL.len() as isize) as usize;
        keys.handle(Room::ALL[next].id(), cx).focus(window, cx);
        cx.notify();
    }

    /// Focus the rail item of the room on show; on the rail already, Escape does nothing.
    fn focus_rail(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.presentation
            .keys
            .handle(self.rooms.room.id(), cx)
            .focus(window, cx);
        cx.notify();
    }

    /// The key context of the Desk and the Bench, which answer only the keys of every room.
    pub(super) fn room_key_context(&self) -> Option<&'static str> {
        match self.rooms.room {
            Room::Desk => Some("Studio Home"),
            Room::Bench => Some("Studio Bench"),
            Room::Easel if self.rooms.easel_tool.is_some() => Some("Studio EaselTool"),
            Room::Easel | Room::FlatFile => None,
        }
    }

    /// Where focus settles on the Desk (its resume button) and on the Bench (its first control).
    pub(super) fn room_settle(&self, cx: &mut App) -> Option<Settle> {
        match self.rooms.room {
            Room::Desk => Some(Settle::Control(self.presentation.keys.handle(CONTINUE, cx))),
            Room::Bench => Some(match &self.rooms.bench {
                Some(stage) => Settle::Control(stage.focus.clone()),
                None => Settle::Control(self.presentation.keys.handle("bench-tile", cx)),
            }),
            Room::Easel => self
                .rooms
                .easel_tool
                .as_ref()
                .map(|tool| Settle::Control(tool.focus.clone())),
            Room::FlatFile => None,
        }
    }

    /// Whether the rail and the breadcrumb show: everywhere but lamp mode, which dims the
    /// window to the reference.
    fn framed(&self) -> bool {
        !self.quiet && !self.across_desk
    }

    /// The room's width: the window's, less the rail's.
    pub(super) fn room_width(&self, window: &Window) -> f32 {
        if !self.framed() {
            return super::client_width(window);
        }
        super::framed_room_width(window)
    }

    /// The room's size: the window's, less the rail's width.
    pub(super) fn room_size(&self, window: &Window) -> Size<Pixels> {
        size(px(self.room_width(window)), window.viewport_size().height)
    }

    /// The width of a centred reading column in the room: the room's width less a margin
    /// either side, up to `max`. A definite width keeps GPUI's paragraph measurements consistent.
    pub(super) fn room_column(&self, window: &Window, max: f32) -> Pixels {
        let rem = f32::from(window.rem_size());
        let room = self.room_width(window) - 2. * crate::theme::GAP_SECTION.0 * rem;
        px(room.max(rem).min(max))
    }

    /// The scroll area that Page Up and Page Down move.
    pub(super) fn page_scroll(&self) -> &ScrollHandle {
        match self.rooms.room {
            Room::Desk | Room::Bench => &self.rooms.scroll,
            Room::Easel if self.rooms.easel_tool.is_some() => &self.rooms.scroll,
            _ if self.desk.screen.is_some() => &self.desk.scroll,
            _ => &self.scroll,
        }
    }

    /// The window: the rail and the breadcrumb beside and above `room`. The window root holds
    /// the focus, the key context and the actions, so every room and the rail answer the same
    /// keys.
    pub(super) fn frame(
        &self,
        room: Stateful<Div>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let root = div()
            .id("studio")
            .track_focus(&self.focus)
            .tab_group()
            .key_context(self.key_context())
            .map(|el| self.studio_actions(el, cx))
            .map(|el| self.clock_actions(el, cx))
            .map(|el| self.demo_actions(el, cx))
            .size_full()
            .flex()
            .bg(rgb(crate::theme::BENCH))
            .text_color(rgb(crate::theme::TEXT_ON_BENCH));
        if !self.framed() {
            return root.child(room);
        }
        // The rail lies outside every scroll area.
        self.presentation.keys.region(None);
        root.child(self.rail(cx)).child(
            div()
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .flex_col()
                .child(self.breadcrumb(window, cx))
                .child(room),
        )
    }

    /// The four rooms, one above the other, each an icon over its name. The room on show is
    /// filled, set in bold, marked by a bar at the window's edge and exposed as selected.
    fn rail(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let current = self.rooms.room;
        group("rooms", "Rooms")
            .role(Role::TabList)
            // Up and Down move along the rail; a room's own keys do nothing here.
            .key_context(crate::keymap::RAIL)
            .on_action(
                cx.listener(|this, _: &crate::keymap::RailPrevious, window, cx| {
                    this.move_along_rail(-1, window, cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &crate::keymap::RailNext, window, cx| {
                    this.move_along_rail(1, window, cx)
                }),
            )
            .flex_none()
            .w(crate::theme::RAIL_WIDTH)
            .h_full()
            .flex()
            .flex_col()
            .gap(crate::theme::RAIL_PAD)
            .py(crate::theme::RAIL_PAD)
            .pr(crate::theme::RAIL_PAD)
            .border_r_1()
            .border_color(rgb(crate::theme::BORDER))
            .children(Room::ALL.into_iter().map(|room| {
                let selected = room == current;
                let (text, marker) = if selected {
                    (crate::theme::ON_SELECTED, crate::theme::TEXT_ON_BENCH)
                } else {
                    (crate::theme::TEXT_ON_BENCH, crate::theme::BENCH)
                };
                let item = self
                    .presentation
                    .keys
                    .control(room.id(), room.label())
                    .role(Role::Tab)
                    .aria_selected(selected)
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(crate::theme::GAP_TIGHT)
                    .py(crate::theme::RAIL_ITEM_PAD_Y)
                    .rounded(crate::theme::RADIUS_CONTROL)
                    .cursor_pointer()
                    .text_color(rgb(text))
                    .map(|el| match selected {
                        true => el.studio_selected().font_weight(FontWeight::BOLD),
                        false => el.hover(|el| el.bg(rgb(crate::theme::HOVER_ROW))),
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.show_room(room, true, window, cx)
                    }))
                    .child(crate::icons::icon(room.icon()).text_color(rgb(text)))
                    .child(div().w_full().text_xs().text_center().child(room.label()));
                div()
                    .flex()
                    .gap(crate::theme::RAIL_PAD)
                    .child(
                        div()
                            .flex_none()
                            .w(crate::theme::RAIL_MARKER)
                            .rounded_r(crate::theme::RADIUS_KEYCAP)
                            .bg(rgb(marker)),
                    )
                    .child(item)
            }))
    }

    /// Where the learner is, from the room down: "Easel › The shape inside a handle".
    pub(super) fn breadcrumb_trail(&self) -> Vec<String> {
        let mut trail = vec![self.rooms.room.label().to_string()];
        match self.rooms.room {
            Room::Desk => {}
            Room::Bench => {
                if let Some(stage) = &self.rooms.bench {
                    trail.push(stage.title.into());
                }
            }
            Room::FlatFile => match self.desk.screen {
                Some(Screen::Portfolio) => trail.push("Portfolio".into()),
                Some(Screen::Evidence) => trail.push("Skill evidence".into()),
                _ => {}
            },
            Room::Easel => {
                if let Some(tool) = &self.rooms.easel_tool {
                    if tool.from_help {
                        trail.push("Drawing help".into());
                    } else if tool.origin == Room::FlatFile {
                        trail.push("Sketchbook".into());
                    } else if self.drawing_help_open() {
                        trail.push("Drawing help".into());
                    } else {
                        trail.push("All lessons".into());
                        trail.push(self.lesson().title.clone());
                    }
                    trail.push(tool.title.into());
                    return trail;
                }
                trail.push("All lessons".into());
                if self.drawing_help_open() {
                    trail.push("Drawing help".into());
                }
                if self.browser.is_none() {
                    if self.desk.screen == Some(Screen::Capture) {
                        trail.push(
                            self.capture_subject()
                                .unwrap_or(&self.lesson().title)
                                .to_owned(),
                        );
                        trail.push("Record your drawing".into());
                    } else {
                        trail.push(self.lesson().title.clone());
                    }
                }
            }
        }
        trail
    }

    /// Whether the Easel shows the lesson or its close, which keep no title band of their own.
    fn lesson_on_show(&self) -> bool {
        self.rooms.room == Room::Easel
            && self.rooms.easel_tool.is_none()
            && self.browser.is_none()
            && self.desk.screen.is_none()
            && !self.quiet
    }

    /// The trail, with each level above the one on show that the rail does not reach as a
    /// link: the catalogue above a lesson, the sketchbook above a Flat file view. On the lesson
    /// the Display toggle sits at its end.
    fn breadcrumb(&self, window: &Window, cx: &mut Context<Self>) -> Stateful<Div> {
        // On a magnified Easel the rail already names the room. Reserve the band for the
        // two routes away from the paper and let the step headline occupy the rest.
        let drawing = self.lesson_on_show() && !self.closing();
        if drawing && self.compact_studio(window) {
            return group("breadcrumb", "Lesson navigation")
                .flex_none()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .px(crate::theme::GUTTER_COMPACT)
                .border_b_1()
                .border_color(rgb(crate::theme::BORDER))
                .child(
                    self.button_face(CRUMB_CATALOGUE, "All lessons", false)
                        .on_click(cx.listener(|this, _, _, cx| this.show_browser(cx))),
                )
                .child(self.drawing_help_link(cx));
        }
        let trail = self.breadcrumb_trail();
        let last = trail.len().saturating_sub(1);
        let mut crumbs: Vec<AnyElement> = Vec::new();
        for (n, crumb) in trail.into_iter().enumerate() {
            if n > 0 {
                crumbs.push(div().child("›").into_any_element());
            }
            let link = |id: &'static str, label: String| {
                self.presentation
                    .keys
                    .control(id, label.clone())
                    .studio_link()
                    .cursor_pointer()
                    .underline()
                    .child(label)
            };
            let item = match (n < last, n, self.rooms.room) {
                (true, 0, Room::Bench) => link("crumb-bench", crumb)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.rooms.bench = None;
                        this.rooms.scroll.set_offset(Default::default());
                        this.refocus = true;
                        cx.notify();
                    }))
                    .into_any_element(),
                (true, _, Room::Easel) if self.rooms.easel_tool.is_some() && n + 1 == last => {
                    link("crumb-easel-tool-origin", crumb)
                        .on_click(cx.listener(|this, _, _, cx| this.close_easel_tool(cx)))
                        .into_any_element()
                }
                (true, 1, Room::Easel) => link(CRUMB_CATALOGUE, crumb)
                    .on_click(cx.listener(|this, _, _, cx| {
                        // As the All lessons key does, from the lesson or its record form.
                        this.desk.screen = None;
                        this.show_browser(cx)
                    }))
                    .into_any_element(),
                (true, 0, Room::FlatFile) => link(CRUMB_SKETCHBOOK, crumb)
                    .on_click(cx.listener(|this, _, _, cx| this.open_sketchbook(cx)))
                    .into_any_element(),
                _ => words(("breadcrumb-crumb", n), crumb).into_any_element(),
            };
            crumbs.push(item);
        }
        let tool = self.rooms.bench.as_ref().or(self.rooms.easel_tool.as_ref());
        group("breadcrumb", "You are here")
            .flex_none()
            .flex()
            .items_center()
            .justify_between()
            .gap(crate::theme::GAP_ROW)
            .px(crate::theme::BREADCRUMB_PAD_X)
            .py(crate::theme::BREADCRUMB_PAD_Y)
            .border_b_1()
            .border_color(rgb(crate::theme::BORDER))
            .text_sm()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(crate::theme::GAP_ROW)
                    .children(crumbs),
            )
            .when(drawing, |el| el.child(self.drawing_help_link(cx)))
            .when_some(
                tool.filter(|tool| tool.origin != Room::Bench),
                |el, tool| {
                    el.child(
                        self.button_face("tool-return", tool.return_label(), false)
                            .on_click(
                                cx.listener(|this, _, window, cx| this.back_one_level(window, cx)),
                            ),
                    )
                },
            )
            .when(self.lesson_on_show(), |el| {
                el.child(self.display_toggle(cx).flex_none())
            })
    }

    fn drawing_help_link(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        self.button_face("lesson-drawing-help", "Drawing help", false)
            .on_click(cx.listener(|this, _, window, cx| this.open_drawing_help(window, cx)))
    }

    /// A room's title band: its heading and the display toggle, as on the other screens.
    fn room_header(&self, title: &'static str, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .justify_between()
            .flex_wrap()
            .items_center()
            .gap(crate::theme::GAP_ROW)
            .px(crate::theme::DESK_BAND_PAD_X)
            .py(crate::theme::DESK_BAND_PAD_Y)
            .border_b_1()
            .border_color(rgb(crate::theme::BORDER))
            .child(
                heading("room-title", 1, title)
                    .font_family(crate::theme::DISPLAY_FAMILY)
                    .text_2xl(),
            )
            .child(self.display_toggle(cx))
    }

    /// The Desk or the Bench: a title band over one scrolling sheet.
    pub(super) fn room_view(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        if let Some(tool) = &self.rooms.easel_tool {
            return div().size_full().min_h_0().child(tool.view.clone());
        }
        if self.rooms.room == Room::Bench
            && let Some(stage) = &self.rooms.bench
        {
            return div().size_full().min_h_0().child(stage.view.clone());
        }
        self.presentation.keys.region(Some(&self.rooms.scroll));
        let (title, body) = match self.rooms.room {
            Room::Bench => ("Bench", self.bench(window, cx)),
            _ => ("Desk", self.desk_home(cx)),
        };
        let rem = f32::from(window.rem_size());
        let measure = if self.rooms.room == Room::Bench {
            crate::theme::BENCH_MEASURE_REMS
        } else {
            crate::theme::ROOM_MEASURE_REMS
        };
        let column = self.room_column(window, measure * rem);
        let sheet = div()
            .w(column)
            .mx_auto()
            .my(crate::theme::GAP_SECTION)
            .map(crate::theme::sheet)
            .px(crate::theme::DESK_PAD_X)
            .py(crate::theme::DESK_PAD_Y)
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_SECTION)
            .child(body);
        div()
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .child(self.room_header(title, cx))
            .child(
                div()
                    .id("room-scroll")
                    .track_scroll(&self.rooms.scroll)
                    .overflow_y_scroll()
                    .flex_1()
                    .min_h_0()
                    .child(sheet),
            )
    }

    /// The current lesson, a practice grounded in earlier work, and the latest saved pages.
    fn desk_home(&self, cx: &mut Context<Self>) -> Div {
        let lesson = self.lesson();
        let steps = lesson.steps.len();
        let place = match lesson.steps.get(self.stage) {
            Some(step) => format!(
                "{}    ·    Step {} of {steps}",
                stage_name(&step.kind),
                self.stage + 1
            ),
            None => "Independent drawing".into(),
        };
        let closing = self.closing();
        let next = closing.then(|| self.pinup_next_lesson()).flatten();
        let title = next.map_or(&lesson.title, |i| &self.pack.lessons[i].title);
        let place = if let Some(index) = next {
            super::lesson_step_for(
                &self.pack.lessons[index],
                0,
                self.presentation.left_handed(),
            )
            .headline
            .to_owned()
        } else if closing {
            "Your session pin-up".into()
        } else {
            place
        };
        let section = if closing && next.is_some() {
            "Your next study"
        } else {
            "At your easel"
        };
        let action = if closing {
            self.pinup_next_label()
        } else if self.stage >= steps {
            "Resume independent drawing"
        } else {
            "Continue lesson"
        };
        let resume = group("desk-resume", section)
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_ROW)
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(crate::theme::ACCENT))
                    .child(section),
            )
            .child(
                heading("desk-lesson", 2, title.clone())
                    .font_family(crate::theme::DISPLAY_FAMILY)
                    .text_xl(),
            )
            .child(words("desk-place", place))
            .child(
                div().flex().child(
                    self.button_face(CONTINUE, action, true)
                        .on_click(cx.listener(|this, _, window, cx| {
                            if this.closing() {
                                this.continue_from_pinup(cx);
                            } else {
                                this.show_room(Room::Easel, false, window, cx);
                            }
                        })),
                ),
            );
        let elsewhere = group("desk-elsewhere", "Elsewhere in the studio")
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_ROW)
            .pt(crate::theme::GAP_SECTION)
            .border_t_1()
            .border_color(rgb(crate::theme::RULE_ON_PAPER))
            .child(
                heading("desk-elsewhere-title", 2, "Elsewhere in the studio")
                    .text_sm()
                    .font_weight(FontWeight::BOLD),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(crate::theme::GAP_ROW)
                    .when(closing, |row| {
                        row.child(
                            self.button_face("desk-pinup", "View session pin-up", false)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.show_room(Room::Easel, false, window, cx)
                                })),
                        )
                    })
                    .child(
                        self.button_face("desk-catalog", "All lessons", false)
                            .on_click(cx.listener(|this, _, _, cx| this.show_browser(cx))),
                    )
                    .child(
                        self.button_face("desk-sketchbook", "Sketchbook", false)
                            .on_click(cx.listener(|this, _, _, cx| this.open_sketchbook(cx))),
                    ),
            );
        div()
            .flex()
            .flex_col()
            .gap(crate::theme::GAP_SECTION)
            .child(resume)
            .children(self.recent_pages(cx))
            .child(
                div().flex().child(
                    self.button_face(
                        "desk-more-practice",
                        self.practice_disclosure_label(),
                        false,
                    )
                    .aria_expanded(self.desk.practice_open)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.desk.practice_open = !this.desk.practice_open;
                        cx.notify();
                    })),
                ),
            )
            .when(self.desk.practice_open, |el| {
                el.children(self.home_returns(cx))
                    .child(self.home_practice(self.suggestion_at_easel(), cx))
            })
            .child(elsewhere)
            .when_some(self.tool_error.clone(), |el, error| {
                el.child(status("room-error", error))
            })
    }

    pub(super) fn discard_easel_tool(&mut self) {
        self.rooms.easel_tool = None;
    }

    fn mount_tool<V: Render + Focusable + ReadableTool>(
        &mut self,
        room: Room,
        title: &'static str,
        view: Entity<V>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let read_view = view.clone();
        let help = self
            .browser
            .as_ref()
            .filter(|browser| browser.drawing_help_open());
        let scroll = help
            .map_or_else(|| self.page_scroll(), |browser| browser.page_scroll())
            .clone();
        let offset = scroll.offset();
        let from_help = help.is_some();
        let stage = MountedTool {
            title,
            origin: self.rooms.room,
            screen: self.desk.screen.take(),
            opener: window.focused(cx),
            from_help,
            previous_scroll: (scroll, offset),
            focus: view.focus_handle(cx),
            view: view.into(),
            read: Box::new(move |cx| read_view.read(cx).reading(cx)),
        };
        if room == Room::Bench {
            self.rooms.bench = Some(stage);
        } else {
            self.rooms.easel_tool = Some(stage);
        }
        self.rooms.room = room;
        self.rooms.scroll.set_offset(Default::default());
        self.restore_focus = None;
        self.refocus = true;
        cx.notify();
    }

    fn restore_tool_origin(&mut self, tool: MountedTool, cx: &mut Context<Self>) {
        self.rooms.room = tool.origin;
        self.desk.screen = tool.screen;
        tool.previous_scroll.0.set_offset(tool.previous_scroll.1);
        self.refocus = true;
        self.restore_focus = tool.opener;
        cx.notify();
    }

    fn close_easel_tool(&mut self, cx: &mut Context<Self>) {
        if let Some(tool) = self.rooms.easel_tool.take() {
            self.restore_tool_origin(tool, cx);
        }
    }

    pub(super) fn guides_for(
        &mut self,
        image: Option<std::path::PathBuf>,
        reflect: bool,
        title: String,
        reference: Option<(std::path::PathBuf, String)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let keys = super::accessibility::WindowKeys::for_room(self.rooms.scroll.clone());
        let view = crate::guides::stage(image, reflect, title, reference, keys, cx);
        self.mount_tool(Room::Easel, "Measure a proportion", view, window, cx);
    }

    pub(super) fn open_warmup(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((lesson, index)) =
            self.pack
                .lessons
                .iter()
                .enumerate()
                .find_map(|(lesson, unit)| {
                    unit.demos
                        .iter()
                        .position(|d| unit.id == "marks" && d.id == "follow-along")
                        .map(|index| (lesson, index))
                })
        else {
            self.tool_error = Some("This pack does not include the one-minute warm-up.".into());
            cx.notify();
            return;
        };
        let view = cx.new(|cx| {
            crate::technique_library::Techniques::warmup(
                self.pack.clone(),
                (lesson, index),
                self.rooms.scroll.clone(),
                cx,
            )
        });
        self.mount_tool(Room::Easel, "Follow-along warm-up", view, window, cx);
    }

    pub(super) fn open_techniques(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.new(|cx| {
            crate::technique_library::Techniques::new(
                self.pack.clone(),
                self.lesson,
                self.stage,
                self.rooms.scroll.clone(),
                cx,
            )
        });
        self.mount_tool(Room::Easel, "Technique library", view, window, cx);
    }

    pub(super) fn open_glossary_term(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let view = cx.new(|cx| {
            let mut library = crate::technique_library::Techniques::new(
                self.pack.clone(),
                self.lesson,
                self.stage,
                self.rooms.scroll.clone(),
                cx,
            );
            library.show_term(index);
            library
        });
        self.mount_tool(Room::Easel, "Illustrated glossary", view, window, cx);
    }

    pub(super) fn review_for(
        &mut self,
        subject: crate::coach::Subject,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let keys = super::accessibility::WindowKeys::for_room(self.rooms.scroll.clone());
        let view = subject.stage(keys, window, cx);
        self.mount_tool(Room::Easel, "Review this drawing", view, window, cx);
    }

    pub(super) fn open_light_table(
        &mut self,
        pair: crate::revision::Pair,
        library: studio_library::Library,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let keys = super::accessibility::WindowKeys::for_room(self.rooms.scroll.clone());
        let view = crate::revision::stage(
            pair,
            library,
            keys,
            self.presentation.reduced_motion(),
            window,
            cx,
        );
        self.mount_tool(Room::Easel, "Light table", view, window, cx);
    }

    fn close_bench_stage(&mut self, cx: &mut Context<Self>) {
        if let Some(tool) = self.rooms.bench.take() {
            self.restore_tool_origin(tool, cx);
        }
    }

    pub(super) fn arranging_paper_screens(&self) -> bool {
        self.rooms.paper_setup.is_some()
    }

    pub(super) fn finish_paper_setup(&mut self, cx: &mut Context<Self>) {
        if self.edition_saving() {
            if let Some(setup) = &mut self.rooms.paper_setup {
                setup.return_after_save = true;
                cx.notify();
                return;
            }
        }
        if let Some(setup) = self.rooms.paper_setup.take() {
            setup.screens.update(cx, |screens, cx| screens.refresh(cx));
            self.desk.screen = None;
            self.rooms.room = Room::Bench;
            self.rooms.bench = Some(setup.stage);
            self.rooms.scroll.set_offset(Default::default());
            self.restore_focus = None;
            self.refocus = true;
            cx.notify();
        }
    }

    pub(super) fn paper_edition_saved(&mut self, successful: bool, cx: &mut Context<Self>) {
        if let Some(setup) = &mut self.rooms.paper_setup {
            if !successful {
                setup.return_after_save = false;
            } else if setup.return_after_save {
                self.finish_paper_setup(cx);
            }
        }
    }

    pub(super) fn open_tile(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let keys = super::accessibility::WindowKeys::for_room(self.rooms.scroll.clone());
        let view = crate::tile::stage(keys, cx);
        self.mount_tool(Room::Bench, "Tile preview", view, window, cx);
    }

    pub(super) fn open_terrain(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let keys = super::accessibility::WindowKeys::for_room(self.rooms.scroll.clone());
        let view = crate::terrain::stage(keys, cx);
        self.mount_tool(Room::Bench, "Terrain profile", view, window, cx);
    }

    pub(super) fn open_paper_screens(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(library) = self.desk.library.clone() {
            let keys = super::accessibility::WindowKeys::for_room(self.rooms.scroll.clone());
            let view = crate::paper_screens::stage(library, self.drawing_namer(), keys, window, cx);
            cx.subscribe(
                &view,
                |this, screens, _: &crate::paper_screens::ArrangeEdition, cx| {
                    if let Some(stage) = this.rooms.bench.take() {
                        this.open_portfolio(cx);
                        this.rooms.paper_setup = Some(PaperSetup {
                            stage,
                            screens,
                            return_after_save: false,
                        });
                        this.desk.scroll.set_offset(Default::default());
                        this.refocus = true;
                        this.restore_focus =
                            Some(this.presentation.keys.handle("resume-paper-screens", cx));
                        cx.notify();
                    }
                },
            )
            .detach();
            self.mount_tool(Room::Bench, "Paper screens", view, window, cx);
        }
    }

    fn bench_tools(&self) -> impl Iterator<Item = &'static BenchTool> {
        BENCH_TOOLS
            .iter()
            .filter(|t| !t.needs_library || self.desk.library.is_some())
    }

    fn bench(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let width_rems = self.room_width(window) / f32::from(window.rem_size());
        let gallery = width_rems >= 52.;
        let narrow = width_rems < 29.;
        let stacked_card = gallery || narrow;
        let short = f32::from(window.viewport_size().height) / f32::from(window.rem_size()) < 22.;
        div()
            .flex()
            .when(!gallery, |el| el.flex_col())
            .gap(crate::theme::GAP_BLOCK)
            .children(self.bench_tools().map(|tool| {
                let art = self
                    .pack
                    .lesson(tool.example.0)
                    .and_then(|l| l.asset(tool.example.1))
                    .filter(|_| !(narrow && short));
                self.presentation
                    .keys
                    .control(tool.id, tool.title)
                    .when(gallery, |el| el.flex_1().min_w_0())
                    .aria_description(tool.task)
                    .cursor_pointer()
                    .map(crate::theme::sheet)
                    .focus(|el| el.border_color(rgb(crate::theme::FOCUS_RING)))
                    .hover(|el| el.bg(rgb(crate::theme::HOVER_CONTROL)))
                    .p(crate::theme::INSET_PAD)
                    .flex()
                    .gap(crate::theme::GAP_BLOCK)
                    .map(|el| {
                        if narrow {
                            el.flex_col_reverse()
                        } else if gallery {
                            el.flex_col()
                        } else {
                            el.items_center()
                        }
                    })
                    .when_some(art, |el, art| {
                        el.child(
                            div()
                                .relative()
                                .flex_none()
                                .map(|el| {
                                    if stacked_card {
                                        el.w_full()
                                    } else {
                                        el.w(crate::theme::DESK_PHOTO_WIDTH)
                                    }
                                })
                                .h(if gallery {
                                    crate::theme::BENCH_PLATE_HEIGHT
                                } else {
                                    crate::theme::DESK_PHOTO_HEIGHT
                                })
                                .child(
                                    img(art.file.clone())
                                        .absolute()
                                        .inset_0()
                                        .size_full()
                                        .object_fit(ObjectFit::Contain),
                                ),
                        )
                    })
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(crate::theme::GAP_TIGHT)
                            .child(
                                div()
                                    .font_family(crate::theme::DISPLAY_FAMILY)
                                    .text_xl()
                                    .child(tool.title),
                            )
                            .child(div().text_sm().child(tool.task)),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| (tool.open)(this, window, cx)))
            }))
    }

    /// A mounted comparison reads its own state, including edits made after opening it.
    pub(super) fn room_reading_view(&self, cx: &App) -> Option<(String, String)> {
        use crate::printing::escape_html as html;
        let active = match self.rooms.room {
            Room::Bench => self.rooms.bench.as_ref(),
            Room::Easel => self.rooms.easel_tool.as_ref(),
            _ => None,
        };
        if let Some(tool) = active {
            let mut page = (tool.read)(cx);
            page.paragraph(format!("{}. Escape returns there.", tool.return_label()));
            return Some((page.title, page.body));
        }
        match self.rooms.room {
            Room::Desk => Some(("Desk".into(), self.home_transcript())),
            Room::Bench => {
                let mut page = String::from("<h1>Bench</h1>");
                for tool in self.bench_tools() {
                    page.push_str(&format!(
                        "<h2>{}</h2><p>{}</p>",
                        html(tool.title),
                        html(tool.task)
                    ));
                }
                page.push_str("<p>Escape returns to the tool list.</p>");
                Some(("Bench".into(), page))
            }
            Room::Easel | Room::FlatFile => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Room;
    use gpui::{KeyContext, Keymap, Keystroke};

    #[test]
    fn escape_leaves_the_focused_demonstration_before_opening_the_catalogue() {
        use super::{LessonBack, LessonLayers};
        let mut layers = LessonLayers {
            across_desk: true,
            reference: true,
            tray: true,
            clock: true,
            demo_focused: true,
        };
        assert_eq!(layers.back(), LessonBack::AcrossDesk);
        layers.across_desk = false;
        assert_eq!(layers.back(), LessonBack::Reference);
        layers.reference = false;
        assert_eq!(layers.back(), LessonBack::Tray);
        layers.tray = false;
        assert_eq!(layers.back(), LessonBack::Clock);
        layers.clock = false;
        assert_eq!(layers.back(), LessonBack::Demo);
        layers.demo_focused = false;
        assert_eq!(layers.back(), LessonBack::Catalogue);
    }

    /// Actions a keystroke dispatches in a context stack, highest precedence first, with the
    /// keymap as `crate::keymap::bind` registers it.
    fn dispatched(keys: &'static str, stack: &[&str]) -> Vec<&'static str> {
        let keymap = Keymap::new(
            crate::keymap::shortcuts()
                .into_iter()
                .map(|s| s.binding)
                .chain(crate::keymap::rail_guards())
                .collect(),
        );
        let stack: Vec<KeyContext> = stack
            .iter()
            .map(|c| KeyContext::parse(c).unwrap())
            .collect();
        keymap
            .bindings_for_input(&[Keystroke::parse(keys).unwrap()], &stack)
            .0
            .iter()
            .map(|b| b.action().name())
            .collect()
    }

    #[test]
    fn every_room_answers_the_room_keys_and_only_the_easel_steps_the_lesson() {
        let rooms = [
            "studio::ShowDesk",
            "studio::ShowEasel",
            "studio::ShowFlatFile",
            "studio::ShowBench",
        ];
        for screen in [
            "Studio Home",
            "Studio Lesson",
            "Studio Catalog",
            "Studio Desk",
            "Studio Bench",
            "Studio Reference",
        ] {
            for (room, keys) in rooms.iter().zip([
                ["cmd-1", "ctrl-1"],
                ["cmd-2", "ctrl-2"],
                ["cmd-3", "ctrl-3"],
                ["cmd-4", "ctrl-4"],
            ]) {
                for keys in keys {
                    assert_eq!(
                        dispatched(keys, &["Root", screen]),
                        [*room],
                        "{keys} {screen}"
                    );
                }
            }
            for keys in ["b", "l", "s", "escape", "f1", "f2"] {
                assert!(
                    !dispatched(keys, &["Root", screen]).is_empty(),
                    "{keys} {screen}"
                );
            }
        }
        // A text field keeps typed letters but still answers the room keys.
        assert_eq!(
            dispatched("cmd-1", &["Root", "Studio Desk", "Input"]),
            ["studio::ShowDesk"]
        );
        for screen in ["Studio Home", "Studio Bench"] {
            for keys in ["left", "right", "space", "r", "h", "up", "enter", "p", "e"] {
                assert!(
                    dispatched(keys, &["Root", screen]).is_empty(),
                    "{keys} {screen}"
                );
            }
        }
    }

    #[test]
    fn on_the_rail_up_and_down_move_between_rooms_and_room_keys_do_nothing() {
        for screen in [
            "Studio Home",
            "Studio Lesson",
            "Studio Catalog",
            "Studio Desk",
            "Studio Bench",
        ] {
            let rail = ["Root", screen, "Rail"];
            // The rail's own action comes first, and its handler stops there: in the catalogue
            // the selection does not move.
            assert_eq!(
                dispatched("up", &rail)[0],
                "studio::RailPrevious",
                "{screen}"
            );
            assert_eq!(dispatched("down", &rail)[0], "studio::RailNext", "{screen}");
            // Enter and Space are left to the focused room, which shows on key-up.
            for keys in [
                "left",
                "right",
                "space",
                "shift-space",
                "enter",
                "h",
                "r",
                "=",
                "-",
                "g",
                "k",
                "v",
                "c",
                "t",
                "i",
                "e",
                "p",
                "1",
                "backspace",
                "m",
                "w",
                "x",
                "d",
            ] {
                assert!(
                    dispatched(keys, &rail).is_empty(),
                    "{keys} acts on the rail over {screen}"
                );
            }
            // The keys of every room still act.
            for (keys, action) in [
                ("cmd-1", "studio::ShowDesk"),
                ("ctrl-3", "studio::ShowFlatFile"),
                ("escape", "studio::Dismiss"),
                ("l", "studio::AllLessons"),
                ("b", "studio::OpenSketchbook"),
                ("f1", "studio::ReadingView"),
            ] {
                assert_eq!(dispatched(keys, &rail), [action], "{keys} over {screen}");
            }
        }
        // Off the rail, the catalogue and the lesson keep their keys.
        assert_eq!(
            dispatched("up", &["Root", "Studio Catalog"]),
            ["studio::SelectPrevious"]
        );
        assert_eq!(
            dispatched("right", &["Root", "Studio Lesson"]),
            ["studio::NextStage"]
        );
    }

    #[test]
    fn the_rail_names_four_rooms_in_order() {
        let labels: Vec<_> = Room::ALL.iter().map(|r| r.label()).collect();
        assert_eq!(labels, ["Desk", "Easel", "Sketchbook", "Bench"]);
        assert_eq!(
            Room::default(),
            Room::Easel,
            "the first launch opens the lesson"
        );
    }

    #[test]
    fn every_room_has_an_icon_that_ships() {
        for room in Room::ALL {
            let path = format!("icons/{}.svg", room.icon());
            assert!(
                crate::icons::ICONS.iter().any(|(p, _)| *p == path),
                "{path}"
            );
        }
    }
}
