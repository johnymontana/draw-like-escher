//! Presentation preferences, keyboard controls, and a local semantic reading view.
use super::{Player, stage_name};
use crate::keymap::{CheckWork, FocusNext, FocusPrevious, MarkPoint};
use crate::printing::escape_html as html;
use crate::theme::{LookChoice, rgb};
use anyhow::{Context as _, Result};
use gpui::{prelude::*, *};
use gpui_component::{
    Theme,
    input::{Input, InputState},
};
use serde::{Deserialize, Serialize};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use studio_curriculum::Lesson;
use tempfile::NamedTempFile;
use url::Url;

/// The accessible name of a control, which every control helper requires: assistive technology
/// announces it, and voice control users say it to press the control. A blank name panics, so a
/// control cannot be added without one.
pub(crate) fn accessible_name(name: impl Into<SharedString>) -> SharedString {
    let name = name.into();
    assert!(
        !name.trim().is_empty(),
        "every studio control needs an accessible name"
    );
    name
}

/// A heading at `level` (1 for a screen's title), exposed with its text as its name.
pub(crate) fn heading(
    id: impl Into<ElementId>,
    level: usize,
    text: impl Into<SharedString>,
) -> Stateful<Div> {
    let text = accessible_name(text);
    div()
        .id(id)
        .role(Role::Heading)
        .aria_level(level)
        .aria_label(text.clone())
        .child(text)
}

/// A picture with its authored text alternative as its accessible name. Put the image inside.
pub(crate) fn picture(
    id: impl Into<ElementId>,
    alternative: impl Into<SharedString>,
) -> Stateful<Div> {
    // It stands in for the image it wraps, which never shrinks below its own size in a column.
    div()
        .id(id)
        .flex_shrink_0()
        .overflow_hidden()
        .role(Role::Image)
        .aria_label(accessible_name(alternative))
}

/// A group of controls or text, such as a card or a form, with a name.
pub(crate) fn group(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Group)
        .aria_label(accessible_name(name))
}

/// Text that assistive technology reads as a paragraph. `id` must be unique on the screen.
pub(crate) fn words(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Text {
    Text::new(id.into(), text.into())
}

/// Status text, such as the step position, a save or an error, that assistive technology
/// announces whenever it changes. Keep `id` stable so a change is announced as a change.
pub(crate) fn status(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
) -> gpui_component::live_region::LiveRegion {
    gpui_component::live_region::LiveRegion::new(id, text)
}

/// Where a control was last laid out in the window, kept so assistive technology can press it.
type Placement = Rc<Cell<Option<Bounds<Pixels>>>>;

/// Records the part of its parent, which must be `relative`, that the clip in force leaves
/// visible at each paint. A control scrolled out of a list is clipped even where it lies inside
/// the window, so a press waits for it to scroll into view rather than clicking what covers it.
fn placement(at: &Placement) -> impl IntoElement {
    let at = at.clone();
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| at.set(Some(bounds.intersect(&window.content_mask().bounds))),
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// An explicit accessibility action targets this window even when another app has focus.
pub(crate) fn activate_for_accessibility(window: &mut Window, cx: &mut App) {
    if !window.is_window_active() {
        cx.activate(true);
        window.activate_window();
    }
}

/// Presses a control for assistive technology. GPUI's own fallback clicks the mouse at the
/// centre the control had in the last frame, which misses a control scrolled out of the window.
/// This focuses the control instead, which scrolls it into view like any focused control, then
/// clicks the part of it inside the window once frames show it focused and no longer moving. `shown` is focus
/// as of the last painted frame.
fn press(
    focus: FocusHandle,
    shown: Rc<RefCell<Option<FocusHandle>>>,
    at: Placement,
) -> impl FnMut(Option<&gpui::accesskit::ActionData>, &mut Window, &mut App) + 'static {
    move |_, window, cx| {
        activate_for_accessibility(window, cx);
        focus.focus(window, cx);
        // Long enough for a scroll to settle, short enough that a stale press never lands late.
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(1500);
        click_when_shown(
            focus.clone(),
            shown.clone(),
            at.clone(),
            None,
            deadline,
            window,
            cx,
        );
    }
}

fn click_when_shown(
    focus: FocusHandle,
    shown: Rc<RefCell<Option<FocusHandle>>>,
    at: Placement,
    before: Option<Bounds<Pixels>>,
    deadline: std::time::Instant,
    window: &mut Window,
    cx: &mut App,
) {
    let last = std::time::Instant::now() >= deadline;
    if !focus.is_focused(window) {
        // Something else took focus meanwhile; the press is abandoned.
        return;
    }
    let window_bounds = Bounds::new(Point::default(), window.viewport_size());
    let now = at.get();
    // Focus may scroll the control: wait until two frames agree on where it is.
    let settled = now.is_some() && now == before;
    let ready = settled && shown.borrow().as_ref() == Some(&focus);
    // Wait for the whole control to be in the window; at the deadline, settle for the part of it
    // that is.
    let Some(position) = now
        .filter(|bounds| {
            last || window_bounds.contains(&bounds.origin)
                && bounds.bottom() <= window_bounds.bottom()
        })
        .map(|bounds| bounds.intersect(&window_bounds))
        .filter(|visible| ready && visible.size.width > px(1.) && visible.size.height > px(1.))
        .map(|visible| visible.center())
    else {
        if !last {
            window.refresh();
            window.on_next_frame(move |window, cx| {
                click_when_shown(focus, shown, at, now, deadline, window, cx)
            });
        }
        return;
    };
    window.dispatch_event(
        PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            position,
            modifiers: Modifiers::default(),
            click_count: 1,
            first_mouse: false,
        }),
        cx,
    );
    window.dispatch_event(
        PlatformInput::MouseUp(MouseUpEvent {
            button: MouseButton::Left,
            position,
            modifiers: Modifiers::default(),
            click_count: 1,
        }),
        cx,
    );
}

pub(crate) trait StudioControl {
    /// A button: a tab stop with the studio focus style and the accessible `name`.
    fn studio_control(self, name: impl Into<SharedString>) -> Self;
    /// A selected row, chip or prediction: the accent fill with light text, so the choice
    /// stands 6.75:1 from the ground rather than as a faint tint. Give a selected item no hover
    /// fill, which would sit under its light text.
    fn studio_selected(self) -> Self;
    /// One choice of a set, such as a skill or a prediction: a radio button, checked or not.
    fn studio_choice(self, chosen: bool) -> Self;
    /// A button that stays pressed while its state is on, such as the More tray toggle.
    fn studio_pressed(self, pressed: bool) -> Self;
    /// A control that leads to another screen or window and reads as a link.
    fn studio_link(self) -> Self;
}
impl StudioControl for Stateful<Div> {
    fn studio_choice(self, chosen: bool) -> Self {
        self.role(Role::RadioButton).aria_toggled(chosen.into())
    }

    fn studio_pressed(self, pressed: bool) -> Self {
        self.aria_toggled(pressed.into())
    }

    fn studio_link(self) -> Self {
        self.role(Role::Link)
    }

    fn studio_control(self, name: impl Into<SharedString>) -> Self {
        // The focus ring is drawn outside the control, so focus never changes the control's
        // border, size or label position (a wider focused border moved the label).
        //
        // A child cannot ask whether its parent holds focus, so the focus style gives the child
        // a sign it can read: it clips the control to its own bounds. `focus_ring` sees that
        // clip and draws the ring above the window. Clipping changes nothing that is drawn,
        // since a control's content stays inside it; `flex_shrink_0` keeps the clip's zero
        // minimum size from letting a focused control shrink in a crowded row. The focus style
        // sets no text property: in this GPUI a focus text style replaces the control's own,
        // which resized `text_sm` labels.
        self.role(Role::Button)
            .aria_label(accessible_name(name))
            .tab_index(0)
            .focus(|style| style.overflow_hidden().flex_shrink_0())
            .child(focus_ring())
    }

    fn studio_selected(self) -> Self {
        self.bg(rgb(crate::theme::SELECTED))
            .text_color(rgb(crate::theme::ON_SELECTED))
    }
}

/// The studio focus ring for the control that holds this element: 2 px of the focus colour
/// with a 1 px light halo on each side, starting 1 px outside the control's edge, so the ring
/// reads on any ground, beside any fill and on the lamp bench. See [`StudioControl`].
fn focus_ring() -> impl IntoElement {
    canvas(
        |bounds, window, cx| {
            // While the control is unfocused, the clip in force is an ancestor's, far larger
            // than the control; while it is focused, the clip is the control's own inner box.
            let clip = window.content_mask().bounds;
            let slack = px(1.5);
            let own = (clip.origin.x - bounds.origin.x).abs() <= slack
                && (clip.origin.y - bounds.origin.y).abs() <= slack
                && (clip.size.width - bounds.size.width).abs() <= slack * 2.
                && (clip.size.height - bounds.size.height).abs() <= slack * 2.
                && bounds.size.width > px(0.);
            if own {
                // The clip is the box inside the control's border; the border is at most 1 px.
                paint_ring_later(bounds.dilate(px(1.)), window, cx);
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// Draws the focus ring around `edge` after the rest of the window, outside any clip, so
/// nothing covers it and it may extend past the control's own bounds. Call during prepaint.
fn paint_ring_later(edge: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    let (ring, halo) = (rgb(crate::theme::FOCUS_RING), rgb(crate::theme::FOCUS_HALO));
    let outer = edge.dilate(crate::theme::FOCUS_RING_OUTSET);
    let radius = crate::theme::FOCUS_RING_RADIUS;
    let ring = div()
        .w(outer.size.width)
        .h(outer.size.height)
        .rounded(px(radius))
        .border_1()
        .border_color(halo)
        .child(
            div()
                .size_full()
                .rounded(px(radius - 1.))
                .border_2()
                .border_color(ring)
                .child(
                    div()
                        .size_full()
                        .rounded(px(radius - 3.))
                        .border_1()
                        .border_color(halo),
                ),
        );
    let mut ring = ring.into_any_element();
    ring.layout_as_root(outer.size.map(AvailableSpace::Definite), window, cx);
    window.defer_draw(ring, outer.origin, 1, None);
}

/// Where focus goes in the main window when no control of the screen on show holds it.
pub(crate) enum Settle {
    /// Focus this control: the lesson's primary action, or the lesson close's record button.
    Control(FocusHandle),
    /// Focus the screen's first control.
    First,
    /// Leave the window root focused, where the catalog and lamp mode answer Enter and Space;
    /// only repair focus that has gone.
    Lost,
}

/// Keyboard focus in the main window.
///
/// A control built with [`MainFocus::control`] keeps a lasting focus handle for its element id,
/// so it keeps focus while its label changes, and focus can be given back to it after a screen
/// or mode change. A control that takes focus from the learner scrolls into view inside the
/// scroll area it was built in, named with [`MainFocus::region`]. [`MainFocus::settle`] keeps one
/// control focused, and so outlined, after every screen change.
#[derive(Default)]
pub(crate) struct MainFocus {
    pub(super) keycaps: Option<crate::shortcut_preferences::Keycaps>,
    controls: RefCell<HashMap<ElementId, FocusHandle>>,
    /// Controls first met in this frame, which get their handle before the next.
    wanted: RefCell<Vec<ElementId>>,
    /// The scroll area that the controls being built now sit in, if any.
    region: RefCell<Option<ScrollHandle>>,
    /// Focus as of the last painted frame.
    shown: Rc<RefCell<Option<FocusHandle>>>,
    /// A control that `settle` focused, rather than the learner; it does not scroll into view.
    placed: Rc<RefCell<Option<FocusHandle>>>,
    /// Where each control was last painted, kept across frames so a press can wait for its
    /// control to scroll into view.
    placements: RefCell<HashMap<ElementId, Placement>>,
}

impl MainFocus {
    /// The lasting focus handle of control `id`, a tab stop.
    pub(crate) fn handle(&self, id: impl Into<ElementId>, cx: &mut App) -> FocusHandle {
        self.controls
            .borrow_mut()
            .entry(id.into())
            .or_insert_with(|| cx.focus_handle().tab_stop(true))
            .clone()
    }

    pub(crate) fn seed(&self, id: &'static str, focus: &FocusHandle) {
        self.controls.borrow_mut().insert(id.into(), focus.clone());
    }

    /// Name the scroll area that the controls built next sit in; `None` outside any.
    pub(crate) fn region(&self, scroll: Option<&ScrollHandle>) {
        *self.region.borrow_mut() = scroll.cloned();
    }

    /// Give a handle to every control first met while rendering; true when there were some, so
    /// the window draws once more with them.
    pub(crate) fn fill(&self, cx: &mut App) -> bool {
        let wanted = std::mem::take(&mut *self.wanted.borrow_mut());
        for id in &wanted {
            self.handle(id.clone(), cx);
        }
        !wanted.is_empty()
    }

    /// The control that held focus in the last painted frame, if any: the one that opened the
    /// screen or mode that is opening now.
    pub(crate) fn opener(&self, root: &FocusHandle) -> Option<FocusHandle> {
        self.shown.borrow().clone().filter(|focus| focus != root)
    }

    /// A button named `name`: a tab stop with the studio focus style and a lasting focus handle,
    /// which scrolls into view when the learner moves focus to it.
    pub(crate) fn control(
        &self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
    ) -> Stateful<Div> {
        let id = id.into();
        let hint = self.keycaps.as_ref().and_then(|map| map.get(&id)).cloned();
        let known = self.controls.borrow().get(&id).cloned();
        let control = div().id(id.clone());
        let control = match known {
            Some(focus) => {
                let at = self
                    .placements
                    .borrow_mut()
                    .entry(id.clone())
                    .or_default()
                    .clone();
                control
                    .track_focus(&focus)
                    .on_a11y_action(
                        AccessibleAction::Click,
                        press(focus.clone(), self.shown.clone(), at.clone()),
                    )
                    .relative()
                    .child(self.follow(&focus))
                    .child(placement(&at))
            }
            None => {
                self.wanted.borrow_mut().push(id);
                control
            }
        };
        control.studio_control(name).when_some(hint, |el, key| {
            el.flex()
                .items_center()
                .gap(crate::theme::GAP_TIGHT)
                .child(crate::shortcut_preferences::badge(key))
        })
    }

    /// An invisible overlay that scrolls the current region to show its parent when `focus`
    /// newly takes focus from the learner. The parent must be `relative`.
    fn follow(&self, focus: &FocusHandle) -> impl IntoElement {
        let scroll = self.region.borrow().clone();
        let (focus, shown, placed) = (focus.clone(), self.shown.clone(), self.placed.clone());
        canvas(
            move |bounds, window, _| {
                let Some(scroll) = &scroll else {
                    return;
                };
                let newly = focus.is_focused(window) && shown.borrow().as_ref() != Some(&focus);
                if !newly || placed.borrow().as_ref() == Some(&focus) {
                    return;
                }
                let offset = revealed(scroll.bounds(), bounds, scroll.offset(), max_offset(scroll));
                if let Some(offset) = offset {
                    scroll.set_offset(offset);
                    window.on_next_frame(|window, _| window.refresh());
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    /// For the main window's root. Once a frame is drawn, if focus rests on the root, on nothing,
    /// or on one of these controls that the frame no longer shows, focus moves to `target`, so a
    /// control is outlined and Tab, Escape and the letter keys keep working. Focus elsewhere, such
    /// as in a text field or the in-window menu bar, is left alone.
    pub(crate) fn settle(&self, root: &FocusHandle, target: Settle) -> impl IntoElement {
        let (root, shown, placed) = (root.clone(), self.shown.clone(), self.placed.clone());
        let mine: Vec<FocusHandle> = self.controls.borrow().values().cloned().collect();
        canvas(
            |_, _, _| {},
            move |_, _, window, cx| {
                let focused = window.focused(cx);
                if placed.borrow().as_ref() != focused.as_ref() {
                    *placed.borrow_mut() = None;
                }
                *shown.borrow_mut() = focused.clone();
                let painted = focused;
                // Once this frame is the rendered one, focus queries see what it shows.
                window.on_next_frame(move |window, cx| {
                    let focused = window.focused(cx);
                    // A key handled since this frame was painted, such as Escape from a desk
                    // screen, moved focus on purpose: the frame it causes settles focus instead.
                    // GPUI may run this before drawing that frame, while this one still shows.
                    if focused != painted {
                        return;
                    }
                    let gone = match &focused {
                        None => true,
                        Some(focus) => mine.contains(focus) && !root.contains_focused(window, cx),
                    };
                    let idle = focused.as_ref() == Some(&root);
                    match target {
                        Settle::Lost if gone => {
                            root.focus(window, cx);
                            window.focus_next(cx);
                        }
                        _ if !gone && !idle => {}
                        Settle::Lost => {}
                        Settle::Control(focus) => {
                            focus.focus(window, cx);
                            *placed.borrow_mut() = Some(focus);
                        }
                        Settle::First => {
                            root.focus(window, cx);
                            window.focus_next(cx);
                            *placed.borrow_mut() = window.focused(cx);
                        }
                    }
                });
            },
        )
        .absolute()
        .size_0()
    }
}

/// Present an export or a sketchbook archive inside the invoking studio window.
pub(crate) fn present_sheet<V: Render>(
    title: &str,
    view: Entity<V>,
    first: FocusHandle,
    window: &mut Window,
    cx: &mut App,
) {
    use gpui_component::WindowExt as _;
    let title = title.to_owned();
    window.open_sheet(cx, move |sheet, window, _| {
        let width = (f32::from(window.viewport_size().width) - 12.).clamp(1., 720.);
        sheet
            .title(
                heading("sheet-title", 1, title.clone())
                    .font_family(crate::theme::DISPLAY_FAMILY)
                    .text_2xl(),
            )
            .size(px(width))
            .overlay_closable(false)
            .child(
                div()
                    .size_full()
                    .id("studio-sheet")
                    .role(Role::Dialog)
                    .aria_label(title.clone())
                    .child(view.clone()),
            )
    });
    first.focus(window, cx);
}

type FocusStop = (FocusHandle, Point<Pixels>);

/// A room tool or sheet owns its scroll position, tab stops and focus ring.
/// A tool with its own keys takes focus at its frame so its controls work immediately.
/// A form gives focus to its first field. If a control disappears, its successor takes focus.
#[derive(Clone, Default)]
pub(crate) struct WindowKeys {
    scroll: ScrollHandle,
    controls: Rc<RefCell<HashMap<ElementId, FocusHandle>>>,
    placements: Rc<RefCell<HashMap<ElementId, Placement>>>,
    /// Focus as of the last painted frame; a control scrolls into view when focus moves to it.
    shown: Rc<RefCell<Option<FocusHandle>>>,
    /// Controls and fields in the order the last frame painted them, which is the tab order,
    /// each with its top-left corner in the scrolled content.
    stops: Rc<RefCell<Vec<FocusStop>>>,
    /// Where the focused stop was, kept for when it disappears.
    place: Rc<Cell<Option<Point<Pixels>>>>,
    /// Whether focus has settled since the window opened.
    settled: Rc<Cell<bool>>,
}

/// Withholds the action `A` while one of the frame's buttons has focus. A focused button takes
/// Enter and Space on key-up, so the frame does this for every action that a tool window binds
/// to Enter or Space (a test below lists them).
fn yield_to_button<A: Action>(
    frame: Stateful<Div>,
    controls: &Rc<RefCell<HashMap<ElementId, FocusHandle>>>,
) -> Stateful<Div> {
    let controls = controls.clone();
    frame.capture_action(move |_: &A, window, cx| {
        let focused = window.focused(cx);
        if focused.is_some_and(|f| controls.borrow().values().any(|c| *c == f)) {
            cx.stop_propagation();
        }
    })
}

impl WindowKeys {
    pub(crate) fn for_room(scroll: ScrollHandle) -> Self {
        Self {
            scroll,
            ..Self::default()
        }
    }

    /// A tool shares the room's scrolling and leaves navigation to the studio shell.
    pub(crate) fn embedded_frame(
        &self,
        id: impl Into<ElementId>,
        root: &FocusHandle,
        tool: Option<&'static str>,
    ) -> Stateful<Div> {
        let mut context = KeyContext::default();
        context.add(crate::keymap::TOOL_FRAME);
        if let Some(tool) = tool {
            context.add(tool);
        }
        let (shown, root_focus) = (self.shown.clone(), root.clone());
        let (stops, place, settled) =
            (self.stops.clone(), self.place.clone(), self.settled.clone());
        let clear = self.stops.clone();
        let controls = self.controls.clone();
        let frame = div()
            .id(id)
            .key_context(context)
            .track_focus(root)
            .track_scroll(&self.scroll)
            .overflow_y_scroll()
            // The window's own outline while it holds focus; the space is always reserved.
            .border_2()
            .border_color(transparent_black())
            .focus(|style| style.border_color(rgb(crate::theme::FOCUS_RING)))
            .on_action(|_: &FocusNext, window, cx| window.focus_next(cx))
            .on_action(|_: &FocusPrevious, window, cx| window.focus_prev(cx));
        let frame = yield_to_button::<MarkPoint>(frame, &self.controls);
        let frame = yield_to_button::<CheckWork>(frame, &self.controls);
        frame.child(
            // The first child: it clears the tab order before the controls' overlays record it.
            canvas(
                move |_, _, _| clear.borrow_mut().clear(),
                move |_, _, window, cx| {
                    let painted = window.focused(cx);
                    let controls = controls.clone();
                    *shown.borrow_mut() = painted.clone();
                    let (root, stops, place, settled) = (
                        root_focus.clone(),
                        stops.clone(),
                        place.clone(),
                        settled.clone(),
                    );
                    // Once this frame is the rendered one, focus queries see what it shows.
                    window.on_next_frame(move |window, cx| {
                        let focused = window.focused(cx);
                        // A key handled since this frame was painted moved focus on purpose, and
                        // GPUI may run this before drawing the frame that key causes: that frame
                        // settles focus instead, as MainFocus::settle does.
                        if focused != painted {
                            return;
                        }
                        let stops = stops.borrow().clone();
                        if let Some((_, at)) =
                            stops.iter().find(|(s, _)| Some(s) == focused.as_ref())
                        {
                            place.set(Some(*at));
                            settled.set(true);
                            return;
                        }
                        if root.is_focused(window) {
                            if !settled.get() && tool.is_some() {
                                settled.set(true);
                            } else if let Some((first, _)) =
                                stops.first().filter(|_| !settled.get())
                            {
                                settled.set(true);
                                first.focus(window, cx);
                            }
                            return;
                        }
                        if root.contains_focused(window, cx) {
                            settled.set(true);
                            return;
                        }
                        // A removed button can still be the window's focused handle. Give
                        // that button a successor while respecting focus outside this tool.
                        if let Some(focus) = focused
                            && !controls.borrow().values().any(|owned| *owned == focus)
                        {
                            return;
                        }
                        // The focused control removed itself, which would leave focus nowhere, and
                        // with it Esc and Tab: focus the control that took its place.
                        settled.set(true);
                        let corners = stops.iter().map(|(_, at)| *at).collect::<Vec<_>>();
                        match place.get().and_then(|gone| successor(&corners, gone)) {
                            Some(next) => stops[next].0.focus(window, cx),
                            None => root.focus(window, cx),
                        }
                    });
                },
            )
            .absolute()
            .size_0(),
        )
    }

    /// A button named `name`: a tab stop with the studio focus style that scrolls into view on
    /// focus.
    pub(crate) fn control(
        &self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        cx: &mut App,
    ) -> Stateful<Div> {
        let id = id.into();
        let focus = self
            .controls
            .borrow_mut()
            .entry(id.clone())
            .or_insert_with(|| cx.focus_handle().tab_stop(true))
            .clone();
        let hint = crate::shortcut_preferences::keycaps(cx).and_then(|map| map.get(&id).cloned());
        let at = self
            .placements
            .borrow_mut()
            .entry(id.clone())
            .or_default()
            .clone();
        div()
            .id(id)
            .track_focus(&focus)
            .on_a11y_action(
                AccessibleAction::Click,
                press(focus.clone(), self.shown.clone(), at.clone()),
            )
            .studio_control(name)
            .relative()
            .child(self.follow(&focus))
            .child(placement(&at))
            .when_some(hint, |el, key| {
                el.flex()
                    .items_center()
                    .gap(crate::theme::GAP_TIGHT)
                    .child(crate::shortcut_preferences::badge(key))
            })
    }

    /// A text field labelled `label` that scrolls into view when it takes focus, and shows the
    /// studio focus ring around its edge while it has focus.
    pub(crate) fn field(
        &self,
        state: &Entity<InputState>,
        label: impl Into<SharedString>,
        cx: &App,
    ) -> Div {
        let focus = state.focus_handle(cx);
        let ring = focus.clone();
        div()
            .relative()
            .child(
                Input::new(state)
                    .aria_label(accessible_name(label))
                    .px(px(crate::theme::INPUT_INSET)),
            )
            .child(self.follow(&focus))
            .child(
                canvas(
                    move |bounds, window, cx| {
                        if ring.is_focused(window) {
                            paint_ring_later(bounds, window, cx);
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
    }

    /// An invisible overlay that scrolls its parent into view when `focus` newly takes focus.
    /// The parent must be `relative`.
    pub(crate) fn follow(&self, focus: &FocusHandle) -> impl IntoElement {
        let (focus, scroll, shown) = (focus.clone(), self.scroll.clone(), self.shown.clone());
        let stops = self.stops.clone();
        canvas(
            move |bounds, window, _| {
                stops
                    .borrow_mut()
                    .push((focus.clone(), bounds.origin - scroll.offset()));
                if !focus.is_focused(window) || shown.borrow().as_ref() == Some(&focus) {
                    return;
                }
                let offset = revealed(
                    scroll.bounds(),
                    bounds,
                    scroll.offset(),
                    max_offset(&scroll),
                );
                if let Some(offset) = offset {
                    scroll.set_offset(offset);
                    window.on_next_frame(|window, _| window.refresh());
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}

/// Which of the window's tab stops, given by their top-left corners in tab order, took the place
/// of a control that was at `gone`: the first one at or after it in reading order, or else the
/// last one.
fn successor(stops: &[Point<Pixels>], gone: Point<Pixels>) -> Option<usize> {
    let slack = px(1.);
    stops
        .iter()
        .position(|at| at.y >= gone.y - slack && (at.y > gone.y + slack || at.x >= gone.x - slack))
        .or(stops.len().checked_sub(1))
}

/// How far the content can scroll on each axis. GPUI gives the amounts as a point.
pub(crate) fn max_offset(scroll: &ScrollHandle) -> Size<Pixels> {
    let max = scroll.max_offset();
    size(max.x, max.y)
}

/// The scroll offset that brings `item` fully into `view` with a small margin, or `None`
/// when it is already visible. Offsets grow more negative as the content scrolls down.
pub(crate) fn revealed(
    view: Bounds<Pixels>,
    item: Bounds<Pixels>,
    offset: Point<Pixels>,
    max: Size<Pixels>,
) -> Option<Point<Pixels>> {
    let margin = px(12.);
    if view.size.height <= px(0.) {
        return None;
    }
    let y = if item.top() < view.top() {
        offset.y + (view.top() - item.top()) + margin
    } else if item.bottom() > view.bottom() {
        let below = item.bottom() - view.bottom() + margin;
        offset.y - below.min(item.top() - view.top())
    } else {
        return None;
    };
    Some(point(offset.x, y.clamp(-max.height, px(0.))))
}

const FONT_SIZES: [f32; 5] = crate::theme::TEXT_SIZE_STEPS;
#[derive(Default, Deserialize, Serialize)]
struct Preferences {
    size: usize,
    reduced_motion: bool,
    #[serde(default)]
    left_handed: bool,
    /// The look chosen under Display; a file from before there was a choice reads as daylight.
    #[serde(default)]
    look: LookChoice,
}

/// The name of each look on its control under Display, and the control's id.
fn look_control(choice: LookChoice) -> (&'static str, &'static str) {
    match choice {
        LookChoice::Daylight => ("look-daylight", "Daylight"),
        LookChoice::Dim => ("look-dim", "Dim"),
        LookChoice::HighContrast => ("look-high-contrast", "High contrast"),
        LookChoice::System => ("look-system", "Match system"),
    }
}

pub(super) struct Presentation {
    prefs: Preferences,
    /// The operating system asks for reduced motion (`crate::system_motion`).
    system_reduced_motion: bool,
    pub(super) controls_open: bool,
    /// Where focus was when lamp mode began; Esc gives it back.
    lamp_origin: Option<FocusHandle>,
    /// Lamp mode has just ended: check, once the lesson is drawn, that focus landed in it.
    lamp_returning: bool,
    panel_origin: Option<FocusHandle>,
    pub(super) record_button: FocusHandle,
    pub(super) book_button: FocusHandle,
    pub(super) reference_button: FocusHandle,
    pub(super) desk_origin: Option<FocusHandle>,
    /// Where focus was when the catalog opened; closing it gives focus back.
    pub(super) catalog_origin: Option<FocusHandle>,
    /// Lasting focus handles and scroll-into-view for main-window controls.
    pub(super) keys: MainFocus,
    reader: Option<NamedTempFile>,
    status: Option<String>,
}

impl Presentation {
    fn path() -> Result<PathBuf> {
        Ok(studio_library::data_directory()?.join("presentation.json"))
    }
    pub(super) fn load(cx: &mut App) -> Self {
        let mut prefs: Preferences = Self::path()
            .ok()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        prefs.size = prefs.size.min(FONT_SIZES.len() - 1);
        Theme::global_mut(cx).font_size = px(FONT_SIZES[prefs.size]);
        // Demonstrations, and GPUI's own animations, read the setting from here.
        cx.set_global(crate::handedness::DrawingHand(prefs.left_handed));
        cx.set_reduce_motion(prefs.reduced_motion);
        crate::theme::choose_look(prefs.look, cx);
        let keys = MainFocus::default();
        let presentation = Self {
            prefs,
            // Read by `follow_system_motion` once the presentation exists.
            system_reduced_motion: false,
            controls_open: false,
            lamp_origin: None,
            lamp_returning: false,
            panel_origin: None,
            record_button: cx.focus_handle().tab_stop(true),
            book_button: cx.focus_handle().tab_stop(true),
            reference_button: cx.focus_handle().tab_stop(true),
            desk_origin: None,
            catalog_origin: None,
            keys,
            reader: None,
            status: None,
        };
        let keys = &presentation.keys;
        keys.seed("record-drawing", &presentation.record_button);
        keys.seed("open-sketchbook", &presentation.book_button);
        keys.seed(super::REFERENCE_VIEW, &presentation.reference_button);
        presentation
    }
    fn store(&self) -> Result<()> {
        let path = Self::path()?;
        let parent = path.parent().context("Missing preferences directory")?;
        std::fs::create_dir_all(parent)?;
        let mut tmp = NamedTempFile::new_in(parent)?;
        serde_json::to_writer(&mut tmp, &self.prefs)?;
        tmp.as_file().sync_all()?;
        tmp.persist(path)?;
        Ok(())
    }
    /// The lasting focus handle of the main-window control `id`, a tab stop.
    pub(super) fn handle(&self, id: &'static str, cx: &mut App) -> FocusHandle {
        self.keys.handle(id, cx)
    }
    /// Reduced motion is on: the learner turned it on, or the system asks for it.
    pub(super) fn left_handed(&self) -> bool {
        self.prefs.left_handed
    }

    pub(super) fn reduced_motion(&self) -> bool {
        self.prefs.reduced_motion || self.system_reduced_motion
    }
    /// Read the system's reduce-motion setting again, as when the window becomes active, and
    /// follow it. Returns whether reduced motion changed.
    pub(super) fn follow_system_motion(&mut self, cx: &mut App) -> bool {
        let was = self.reduced_motion();
        if let Some(system) = crate::system_motion::reduce_motion() {
            self.system_reduced_motion = system;
        }
        cx.set_reduce_motion(self.reduced_motion());
        was != self.reduced_motion()
    }
}

pub(crate) fn reading_image(path: &Path, description: &str) -> Result<String> {
    let url = Url::from_file_path(path)
        .map_err(|_| anyhow::anyhow!("Expected an absolute local drawing path"))?;
    Ok(format!(
        "<img src=\"{}\" alt=\"{}\">",
        html(url.as_str()),
        html(description)
    ))
}

/// A lesson's transcript with its title at heading `level` and its steps one level below.
pub(super) fn lesson_body(
    lesson: &Lesson,
    index: usize,
    hidden: bool,
    level: usize,
    left_hand: bool,
) -> Result<String> {
    let len = lesson.steps.len() + 1;
    let step_level = level + 1;
    let position = if index < lesson.steps.len() {
        format!("You are on step {} of {}.", index + 1, lesson.steps.len())
    } else {
        "You are on the independent drawing.".into()
    };
    let mut body = format!(
        "<h{level}>{}</h{level}><p>{position}</p><nav aria-label=\"Lesson steps\"><ol>",
        html(&lesson.title)
    );
    for (i, step) in lesson.steps.iter().enumerate() {
        body.push_str(&format!(
            "<li><a href=\"#stage-{i}\">Step {} · {}</a></li>",
            i + 1,
            stage_name(&step.kind)
        ));
    }
    body.push_str(&format!(
        "<li><a href=\"#stage-{}\">Independent drawing</a></li></ol></nav>",
        len - 1
    ));
    for n in 0..len {
        let step = lesson.steps.get(n);
        let (name, criterion) = step
            .map(|s| (stage_name(&s.kind), s.criterion.as_deref()))
            .unwrap_or(("Independent drawing", Some(&lesson.transfer.criterion)));
        let section = if step.is_some() {
            format!("Step {} · {name}", n + 1)
        } else {
            name.to_owned()
        };
        body.push_str(&format!("<section aria-labelledby=\"stage-{n}\"><h{step_level} id=\"stage-{n}\" tabindex=\"-1\">{section}</h{step_level}>"));
        // The step's words as the lesson screen shows them; the clock paragraph below says the
        // suggested time, so it is not repeated here.
        body.push_str(&super::step_html(&super::lesson_step_for(
            lesson, n, left_hand,
        )));
        if let Some(clock) = super::clock_keys_html(lesson, n) {
            body.push_str(&clock);
        }
        if let Some(c) = criterion.and_then(|id| lesson.criterion(id)) {
            body.push_str(&format!(
                "<p><strong>Check your drawing.</strong> {}</p>",
                html(&c.prompt)
            ));
        }
        if let Some(asset) = step
            .and_then(|s| s.asset.as_ref())
            .and_then(|id| lesson.asset(id))
        {
            if n == index && hidden {
                body.push_str("<p>The example is hidden in the studio.</p>");
            } else {
                body.push_str(&format!(
                    "<figure>{}<figcaption>{}</figcaption></figure>",
                    crate::handedness::orient_html(
                        reading_image(&asset.file, asset.description_for(left_hand))?,
                        asset.reflects(left_hand)
                    ),
                    html(asset.description_for(left_hand))
                ));
            }
        }
        // A demonstration reads as its stills with their text steps, and its captions.
        if let Some(demo) = step
            .and_then(|s| s.demo.as_deref())
            .and_then(|id| lesson.demo(id))
        {
            body.push_str(&crate::demo_player::lesson_transcript(
                lesson,
                demo,
                step_level + 1,
                left_hand,
            ));
        }
        body.push_str("</section>");
    }
    body.push_str(&crate::kit::reading_html());
    Ok(body)
}

impl Player {
    /// Lamp mode: dim the studio to the reference inside the window. The window keeps its
    /// size, position and space; leaving gives focus back to where it was, or to the lesson
    /// when that control is no longer on screen.
    pub(super) fn set_quiet(&mut self, quiet: bool, window: &mut Window, cx: &mut Context<Self>) {
        if quiet == self.quiet {
            return;
        }
        self.quiet = quiet;
        if quiet {
            self.presentation.lamp_origin = window.focused(cx);
            self.focus.focus(window, cx);
            return;
        }
        let origin = self.presentation.lamp_origin.take();
        origin.as_ref().unwrap_or(&self.focus).focus(window, cx);
        self.presentation.lamp_returning = true;
    }

    /// Called while the studio renders. A control focused before lamp mode keeps its focus only
    /// if it is drawn again; when it is not, the lesson takes focus so its keys still work.
    pub(super) fn settle_lamp_focus(&mut self, window: &mut Window) {
        if !std::mem::take(&mut self.presentation.lamp_returning) {
            return;
        }
        let root = self.focus.clone();
        // Runs after this frame is drawn, so it sees the lesson rather than the lamp.
        window.on_next_frame(move |window, cx| {
            if !root.contains_focused(window, cx) {
                root.focus(window, cx);
            }
        });
    }

    fn save_preferences(&mut self, cx: &mut Context<Self>) {
        self.presentation.status = self.presentation.store().err().map(|err| {
            format!(
                "Preferences could not be saved. {}",
                crate::trouble::plain(&err)
            )
        });
        Theme::global_mut(cx).font_size = px(FONT_SIZES[self.presentation.prefs.size]);
        cx.refresh_windows();
        cx.notify();
    }
    pub(super) fn font(&mut self, direction: isize, cx: &mut Context<Self>) {
        self.presentation.prefs.size = self
            .presentation
            .prefs
            .size
            .saturating_add_signed(direction)
            .min(FONT_SIZES.len() - 1);
        self.save_preferences(cx);
    }
    fn choose_look(&mut self, choice: LookChoice, cx: &mut Context<Self>) {
        self.presentation.prefs.look = choice;
        crate::theme::choose_look(choice, cx);
        self.save_preferences(cx);
    }
    fn change_hand(&mut self, cx: &mut Context<Self>) {
        let left = !self.presentation.prefs.left_handed;
        self.presentation.prefs.left_handed = left;
        cx.set_global(crate::handedness::DrawingHand(left));
        self.save_preferences(cx);
    }
    fn motion(&mut self, cx: &mut Context<Self>) {
        self.presentation.follow_system_motion(cx);
        let system = self.presentation.system_reduced_motion;
        // While the computer asks for reduced motion, pressing the control explains why it
        // stays on; it never turns the studio's own setting on unseen, which would keep
        // reduced motion on after the computer stops asking. A setting the learner turned on
        // earlier can still be turned off.
        let mut saved = true;
        if !system || self.presentation.prefs.reduced_motion {
            self.presentation.prefs.reduced_motion = !self.presentation.prefs.reduced_motion;
            cx.set_reduce_motion(self.presentation.reduced_motion());
            self.save_preferences(cx);
            saved = self.presentation.status.is_none();
        }
        if system && saved {
            self.presentation.status = Some(
                "Your computer's settings ask for reduced motion, so it stays on here while they do."
                    .into(),
            );
            cx.notify();
        }
    }
    pub(super) fn open_reader(&mut self, window: &Window, cx: &mut Context<Self>) {
        let result: Result<()> = (|| {
            let (title, mut body, fragment) =
                if let Some((title, body)) = self.room_reading_view(cx) {
                    (title, body, String::new())
                } else if self.desk.screen.is_some() {
                    let (title, body) = self.desk_reading_view(self.compact_studio(window))?;
                    (title, body, String::new())
                } else if self.browser.is_some() {
                    // Opens at the selected lesson, as before the catalogue had topics.
                    self.catalog_reading_view()?
                } else if self.closing() {
                    let (title, body) = self.pinup_reading_view()?;
                    (title, body, String::new())
                } else {
                    let lesson = self.lesson();
                    (
                        lesson.title.clone(),
                        lesson_body(
                            lesson,
                            self.stage,
                            self.hidden,
                            1,
                            self.presentation.left_handed(),
                        )?,
                        format!("stage-{}", self.stage),
                    )
                };
            if self.rooms.room == super::shell::Room::Easel
                && self.room_key_context().is_none()
                && self.browser.is_none()
                && self.desk.screen.is_none()
                && let Some((_, message)) = &self.desk.saved_page
            {
                body.push_str(&format!(
                    "<p>{} View saved page opens the drawing in your sketchbook.</p>",
                    crate::printing::escape_html(message)
                ));
            }
            let mut file = tempfile::Builder::new()
                .prefix("drawing-studio-reading-")
                .suffix(".html")
                .tempfile()?;
            write!(
                file,
                r##"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src file: data:; style-src 'unsafe-inline'"><title>{}</title><style>{}</style></head><body><a href="#instructions">Studio keyboard instructions</a><main>{body}</main><aside aria-labelledby="instructions"><h2 id="instructions">Studio keyboard instructions</h2><p>This page is a reading view of the studio. To work in the studio, return to the Drawing Studio window. The rail at the window's left edge moves between four rooms: the Desk, the Easel with the lesson, the Sketchbook with your saved drawings, and the Bench with the workshop tools. Tab moves from the rail into the room, and Escape goes back one level. Tab and Shift–Tab move between controls, and Enter or Space activates a focused button. The menu bar lists every command with its shortcut. On Linux, F10 opens the first menu. Alt and an underlined menu letter open that menu. Use the arrows to move, Enter to choose, and Escape to close.</p><p>On the lesson, Left and Right move one step at a time, and Space moves through the stages of a worked example. On a step with a demonstration, D moves to it; there Space plays and pauses, Left and Right step one stroke, and Up and Down change the speed. With reduced motion on, it shows the stills listed on this page. F8 shows only the current instruction in large type with a Next button. F8 again returns to the same step. H hides and shows the example, and R dims the window to the reference until you press Escape or R again. The footer holds Back and one main action: Next stage, Next, or Finish lesson on the last guided step. An independent prompt ends with Finish independent drawing. Practice, revision, self-check and independent drawing steps have a Record drawing button in the footer. On other steps, More includes Record drawing. Drawing help or F5 offers a paper exercise for a drawing problem and opens the technique library. More includes printing, measurement guides and the lesson’s own tools.</p><p>Press S to record a drawing. The notebook page field offers the next page. Leave it untouched to use that number, or select No notebook page for a loose sheet. Save with Control–Enter on Linux or Command–Enter on Mac. You may add one thing you noticed and a photo of your page first. A successful save returns you to the same drawing task. View saved page opens that sheet, where you can answer its check or choose another drawing to compare.</p><p>Finishing a guided sequence or an independent drawing opens its pin-up, where you can review saved pages and choose your next study. B opens your sketchbook and L lists all lessons. F2 shows display controls for type size, and F1 opens a fresh reading view.</p></aside></body></html>"##,
                html(&title),
                crate::theme::reading_sheet()
            )?;
            file.flush()?;
            let mut url = Url::from_file_path(file.path())
                .map_err(|_| anyhow::anyhow!("Could not create local reading URL"))?;
            if !fragment.is_empty() {
                url.set_fragment(Some(&fragment));
            }
            cx.open_url(url.as_str());
            self.presentation.reader = Some(file);
            Ok(())
        })();
        self.presentation.status = result
            .err()
            .map(|err| format!("Reading view unavailable. {}", crate::trouble::plain(&err)));
        if self.presentation.status.is_some() {
            self.presentation.controls_open = true;
        }
        cx.notify();
    }
    pub(super) fn default_text(&mut self, cx: &mut Context<Self>) {
        self.presentation.prefs.size = 0;
        self.save_preferences(cx);
    }
    pub(super) fn page(&mut self, down: bool, window: &mut Window, cx: &mut Context<Self>) {
        let drawer_scroll = self.drawer_scroll(window);
        let scroll = self
            .catalogue_scroll(window)
            .or(drawer_scroll.as_ref())
            .unwrap_or_else(|| self.page_scroll());
        let mut offset = scroll.offset();
        let delta = window.viewport_size().height * 0.68;
        offset.y = if down {
            offset.y - delta
        } else {
            offset.y + delta
        };
        scroll.set_offset(offset);
        cx.notify();
    }
    pub(super) fn toggle_presentation(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.presentation.controls_open = !self.presentation.controls_open;
        if self.presentation.controls_open {
            self.presentation.panel_origin = window.focused(cx);
            self.focus.focus(window, cx);
            window.on_next_frame(|win, cx| win.focus_next(cx));
        } else {
            self.presentation
                .panel_origin
                .take()
                .unwrap_or_else(|| self.focus.clone())
                .focus(window, cx);
        }
        cx.notify();
    }
    pub(super) fn display_toggle(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        self.display_link("display-options", "Display")
            .studio_pressed(self.presentation.controls_open)
            .on_click(cx.listener(|this, _, win, cx| this.toggle_presentation(win, cx)))
    }
    fn display_link(&self, id: &'static str, label: impl Into<SharedString>) -> Stateful<Div> {
        let label: SharedString = label.into();
        self.presentation
            .keys
            .control(id, label.clone())
            .border_1()
            .border_color(rgb(crate::theme::BORDER))
            .rounded(crate::theme::RADIUS_CONTROL)
            .px(crate::theme::SMALL_CONTROL_PAD_X)
            .py(crate::theme::SMALL_CONTROL_PAD_Y)
            .text_sm()
            .cursor_pointer()
            .child(label)
    }
    pub(super) fn display_controls(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let i = self.presentation.prefs.size;
        group("display-controls", "Display controls")
            .flex()
            .flex_wrap()
            .items_center()
            .gap(crate::theme::GAP_ROW)
            .px(crate::theme::TOOLBAR_PAD_X)
            .py(crate::theme::TOOLBAR_PAD_Y)
            .border_b_1()
            .border_color(rgb(crate::theme::BORDER))
            .child(words(
                "text-size",
                format!(
                    "Text {}%",
                    (100. * FONT_SIZES[i] / crate::theme::TEXT_SIZE_REFERENCE) as u32
                ),
            ))
            .when(i > 0, |row| {
                row.child(
                    self.display_link("smaller-type", "Smaller type")
                        .on_click(cx.listener(|this, _, _, cx| this.font(-1, cx))),
                )
            })
            .when(i + 1 < FONT_SIZES.len(), |row| {
                row.child(
                    self.display_link("larger-type", "Larger type")
                        .on_click(cx.listener(|this, _, _, cx| this.font(1, cx))),
                )
            })
            .child(self.display_link("drawing-hand", if self.presentation.left_handed() { "Left-handed drawing on" } else { "Left-handed drawing off" })
                .studio_pressed(self.presentation.left_handed())
                .on_click(cx.listener(|this, _, _, cx| this.change_hand(cx))))
            .child(
                self.display_link(
                    "reduced-motion",
                    if self.presentation.system_reduced_motion && !self.presentation.prefs.reduced_motion {
                        "Reduced motion on, as your computer asks"
                    } else if self.presentation.reduced_motion() {
                        "Reduced motion on"
                    } else {
                        "Reduced motion off"
                    },
                )
                .studio_pressed(self.presentation.reduced_motion())
                .on_click(cx.listener(|this, _, _, cx| this.motion(cx))),
            )
            // Say what the setting changes: demonstrations show their stills instead of moving,
            // and the studio clock drops its arc for words. The note takes the row's full width,
            // a definite width, so it wraps on its own line instead of running off the edge.
            .child(div().w_full().text_sm().child(words(
                "motion-note",
                "With reduced motion on, demonstrations show their stills, each with its text step, instead of moving, and the studio clock shows its time in words, without the draining arc.",
            )))
            // The look: daylight, dim, high contrast, or the system's light or dark. One choice
            // of four, so a radio group; the chosen one is filled and bold as well as checked.
            .child(
                group("look", "Look")
                    .role(Role::RadioGroup)
                    .w_full()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(crate::theme::GAP_ROW)
                    .child(words("look-label", "Look"))
                    .children(LookChoice::ALL.into_iter().map(|choice| {
                        let chosen = self.presentation.prefs.look == choice;
                        let (id, label) = look_control(choice);
                        self.display_link(id, label)
                            .studio_choice(chosen)
                            .when(chosen, |el| {
                                el.studio_selected().font_weight(FontWeight::BOLD)
                            })
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.choose_look(choice, cx)),
                            )
                    })),
            )
            .child(
                self.display_link("reader", "Reading view")
                    .on_click(cx.listener(|this, _, window, cx| this.open_reader(window, cx))),
            )
            .child(self.display_link("keyboard-settings", "Keyboard shortcuts")
                .on_click(|_, window, cx| crate::shortcut_preferences::open(window, cx)))
            .when_some(self.presentation.status.clone(), |row, message| {
                row.child(status("display-status", message))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::{revealed, successor};
    use gpui::{Bounds, point, px, size};

    #[test]
    fn focus_scrolls_the_least_distance_into_view() {
        let view = Bounds::new(point(px(0.), px(100.)), size(px(600.), px(400.)));
        let max = size(px(0.), px(900.));
        let at = |y: f32, h: f32| Bounds::new(point(px(20.), px(y)), size(px(120.), px(h)));
        let still = point(px(0.), px(-200.));
        assert_eq!(revealed(view, at(300., 40.), still, max), None);
        // Below the fold: scroll down until the bottom edge clears the margin.
        assert_eq!(
            revealed(view, at(520., 40.), still, max),
            Some(point(px(0.), px(-272.)))
        );
        // Above the top: scroll up until the top edge clears the margin.
        assert_eq!(
            revealed(view, at(60., 40.), still, max),
            Some(point(px(0.), px(-148.)))
        );
        // Never past either end, and a control taller than the view shows its top.
        assert_eq!(
            revealed(view, at(90., 40.), point(px(0.), px(-5.)), max),
            Some(point(px(0.), px(0.)))
        );
        assert_eq!(
            revealed(view, at(450., 600.), still, max),
            Some(point(px(0.), px(-550.)))
        );
        assert_eq!(
            revealed(view, at(1400., 40.), still, max),
            Some(point(px(0.), px(-900.)))
        );
        // Nothing to do before the first layout.
        assert_eq!(revealed(Bounds::default(), at(520., 40.), still, max), None);
    }

    #[test]
    fn focus_moves_to_the_control_that_took_the_removed_ones_place() {
        let at = |x: f32, y: f32| point(px(x), px(y));
        // "Reveal comparison" below its field gives way to "Keep this note" and "Dismiss".
        let after_reveal = [at(560., 10.), at(37., 666.), at(150., 666.), at(37., 760.)];
        assert_eq!(successor(&after_reveal, at(37., 553.)), Some(1));
        // A button in a row: the one that followed it slides into its place.
        assert_eq!(
            successor(&[at(0., 40.), at(100., 40.)], at(100., 40.)),
            Some(1)
        );
        // The last control: focus stays on the new last one.
        assert_eq!(
            successor(&[at(37., 10.), at(37., 100.)], at(37., 900.)),
            Some(1)
        );
        assert_eq!(successor(&[], at(37., 100.)), None);
    }

    #[test]
    fn a_focused_button_keeps_enter_and_space_in_tool_windows() {
        use crate::keymap::{CheckWork, MarkPoint};
        use gpui::Action as _;
        let withheld = [MarkPoint.name(), CheckWork.name()];
        for s in crate::keymap::shortcuts() {
            if matches!(s.keys, "enter" | "space")
                && matches!(s.context, Some("Guides" | "Terrain"))
            {
                let action = s.binding.action().name();
                assert!(
                    withheld.contains(&action),
                    "WindowKeys::embedded_frame must withhold {action}"
                );
            }
        }
    }

    #[test]
    fn left_hand_reading_keeps_spatial_words_in_register_and_lettered_sheets_readable() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/studio");
        let pack = studio_curriculum::Pack::load(root).unwrap();
        let mug = pack.lesson("mug").unwrap();
        let left = super::lesson_body(mug, 0, false, 1, true).unwrap();
        let right = super::lesson_body(mug, 0, false, 1, false).unwrap();
        assert!(left.contains("left-hand handle") && left.contains("sloping left side"));
        assert!(right.contains("right-hand handle") && right.contains("sloping right side"));
        assert!(left.contains("Right, the mug; left, your page."));
        assert!(!right.contains("transform:scaleX"));
        assert!(!mug.asset("record").unwrap().reflects(true));
        assert!(left.contains("transform:scaleX(-1)"));
    }

    /// The reading view names steps as the lesson screen does and shows no version label.
    #[test]
    fn reading_view_speaks_of_steps_not_versions() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/studio");
        let pack = studio_curriculum::Pack::load(root).unwrap();
        let lesson = pack.lesson("mug").unwrap();
        let body = super::lesson_body(lesson, 1, false, 1, false).unwrap();
        assert!(body.contains("You are on step 2 of"));
        assert!(body.contains("Step 1 · Practice"));
        assert!(body.contains(crate::kit::TITLE));
        assert!(
            !body.contains("Lesson version") && !body.contains(">Stage "),
            "{body}"
        );
    }

    /// A format 2 lesson's reading view leads each step with its authored headline, gives a
    /// drill's repetition target, and says the authored minutes once, in the clock paragraph.
    #[test]
    fn reading_view_shows_authored_headlines_minutes_and_drills() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../content/schema/fixtures/format-2");
        let pack = studio_curriculum::Pack::load(root).unwrap();
        let lesson = &pack.lessons[0];
        let body = super::lesson_body(lesson, 0, false, 1, false).unwrap();
        let drill =
            &body[body.find("id=\"stage-1\"").unwrap()..body.find("id=\"stage-2\"").unwrap()];
        assert!(drill.contains("Step 2 · Drill"), "{drill}");
        assert!(drill.contains("<p><strong>Pull thirty light lines</strong></p><p>Fill a margin"));
        assert!(drill.contains("<p>Repeat 30 times.</p>"));
        assert_eq!(drill.matches("2 minutes").count(), 1, "{drill}");
        assert!(body.contains("<p><strong>Find the nearer edge</strong></p>"));
        // The shipped ellipses lesson opens prompts with their headlines: each is said once.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/studio");
        let pack = studio_curriculum::Pack::load(root).unwrap();
        let ellipses = pack.lesson("ellipses").unwrap();
        let body = super::lesson_body(ellipses, 0, false, 1, false).unwrap();
        assert_eq!(body.matches("Fill a page with twenty ellipses").count(), 1);
        assert!(body.contains("<p>Repeat 20 times.</p>"));
        if let Some(path) = std::env::var_os("DLE_DRILL_READING_OUT") {
            let fixture = super::lesson_body(lesson, 1, false, 1, false).unwrap();
            std::fs::write(path, format!("{fixture}\n<hr>\n{body}")).unwrap();
        }
    }

    /// A step with a demonstration reads as its stills, each with its text step, so the lesson
    /// can be followed and completed without the demonstration moving.
    #[test]
    fn reading_view_shows_a_demonstration_as_stills_with_text_steps() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../content/schema/fixtures/demo-player");
        let pack = studio_curriculum::Pack::load(root).unwrap();
        let lesson = pack.lesson("demo-marks").unwrap();
        // The reading view is the whole lesson: both demonstrations' stills, under their steps.
        let body = super::lesson_body(lesson, 0, false, 1, false).unwrap();
        let stills = |id: &str| {
            let stills = &lesson.demo(id).unwrap().demonstration.stills;
            stills
                .iter()
                .map(|s| super::html(&s.text))
                .collect::<Vec<_>>()
        };
        let (taper, hatching) = (stills("taper"), stills("hatching"));
        assert_eq!(
            body.matches("<figure>").count(),
            taper.len() + hatching.len(),
            "{body}"
        );
        for still in taper.iter().chain(&hatching) {
            assert!(body.contains(still.as_str()), "{still}");
        }
        let second = body.find("id=\"stage-1\"").unwrap();
        let third = body.find("id=\"stage-2\"").unwrap();
        assert!(body[..second].contains(taper[0].as_str()));
        assert!(body[second..third].contains(hatching[0].as_str()));
        assert!(!body[third..].contains("<figure>"));
        if let Some(path) = std::env::var_os("DLE_DEMO_READING_OUT") {
            std::fs::write(path, &body).unwrap();
        }
    }

    /// Button labels in the catalog and the tool windows carry no shortcuts, as in the lesson
    /// footer: the menu bar and Help > Keyboard Shortcuts list them.
    #[test]
    fn labels_carry_no_shortcuts() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
        let keys: Vec<String> = [
            "Esc",
            "Enter",
            "Space",
            "Backspace",
            "↵",
            "↓",
            "↑",
            "F1",
            "F2",
        ]
        .into_iter()
        .map(str::to_owned)
        .chain(('A'..='Z').map(String::from))
        .collect();
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let source = std::fs::read_to_string(&path).unwrap();
            for key in &keys {
                let shown = format!(" · {key}\"");
                assert!(
                    !source.contains(&shown),
                    "{} has a label ending in the shortcut{shown}",
                    path.display()
                );
            }
            assert!(
                !source.contains(" ↵\""),
                "{} has a label ending in the return arrow",
                path.display()
            );
        }
    }

    /// Learner-facing text names no raw coordinate pair, no stored caption beside "Notebook ·",
    /// no map units and no error chain with file paths (I-craft-wording, qa/PLAIN_LANGUAGE.md).
    /// The tile preview, the terrain profile, the paper screens and the atlas booklet have their
    /// own tests of the words they now use.
    #[test]
    fn learner_text_names_no_coordinates_captions_or_paths() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
        // Built from pieces, so this test does not find itself.
        let banned = [
            ["grid point ", "{"].concat(),
            ["Grid point ", "({"].concat(),
            ["From ", "({"].concat(),
            ["map ", "units"].concat(),
            ["Notebook · ", "{"].concat(),
            // The stored caption, which can be an older automatic one, printed as it is.
            ["card.study", ".caption"].concat(),
            ["escape_html(&a", ".caption)"].concat(),
            ["earlier", ".caption"].concat(),
            ["older", ".caption"].concat(),
        ];
        let alternate = [":#", "}"].concat();
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let source = std::fs::read_to_string(&path).unwrap();
            // Comments may speak of units and coordinates; code may not show them.
            let code: Vec<&str> = source
                .lines()
                .filter(|line| !line.trim_start().starts_with("//"))
                .collect();
            for needle in &banned {
                assert!(
                    !code.iter().any(|line| line.contains(needle.as_str())),
                    "{} shows learners `{needle}`",
                    path.display()
                );
            }
            // An error's full chain can name files: it goes to the log or a copyable details
            // line through `trouble`. The print export's save status names only the destination
            // the learner typed.
            if path.ends_with("trouble.rs") {
                continue;
            }
            for (n, line) in source.lines().enumerate() {
                let allowed = line.contains("eprintln!")
                    || (path.ends_with("printing.rs")
                        && line.contains("Err(err) => this.status = format!("));
                assert!(
                    allowed || !line.contains(&alternate),
                    "{}:{} shows an error chain; use crate::trouble::plain",
                    path.display(),
                    n + 1
                );
            }
        }
    }

    #[test]
    #[should_panic(expected = "every studio control needs an accessible name")]
    fn a_control_cannot_be_unnamed() {
        super::accessible_name("  ");
    }

    #[test]
    fn a_named_control_keeps_its_name() {
        assert_eq!(
            super::accessible_name("Save drawing").as_ref(),
            "Save drawing"
        );
    }

    /// Tab stops come only from the named helpers, and every text field carries a label, so
    /// assistive technology never meets an unnamed control (I-a11y-names).
    #[test]
    fn every_control_and_field_is_named() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let source = std::fs::read_to_string(&path).unwrap();
            let lines: Vec<&str> = source.lines().collect();
            for (n, line) in lines.iter().enumerate() {
                if line.contains("Input::new(") {
                    let next = lines[n..(n + 4).min(lines.len())].join("\n");
                    assert!(
                        next.contains(".aria_label("),
                        "{}:{} has a text field without a label",
                        path.display(),
                        n + 1
                    );
                }
            }
            if path.ends_with("accessibility.rs") {
                continue;
            }
            for raw in [".tab_index(0)", ".focusable()"] {
                assert!(
                    !source.contains(raw),
                    "{} makes a tab stop with {raw}; use a named control helper",
                    path.display()
                );
            }
        }
    }

    #[test]
    fn every_secondary_window_is_framed_for_the_keyboard() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.ends_with("main.rs") || path.ends_with("accessibility.rs") {
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap();
            if !source.contains("open_window(") {
                continue;
            }
            assert!(
                source.contains(".frame(")
                    && (source.contains(".focus(win, cx)")
                        || source.contains(".focus(window, cx)")),
                "{} opens a window without a keyboard frame that takes focus on open",
                path.display()
            );
        }
    }
}
