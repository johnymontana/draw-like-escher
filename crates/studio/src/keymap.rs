//! Every studio shortcut: named actions, the key contexts they apply in, and their bindings.
//!
//! Views declare a key context and handle these actions; none of them match key names.
//! `qa/KEYBOARD_ACTIONS.md` is generated from [`shortcuts`] and checked by the tests below.
use gpui::{Action, App, KeyBinding, actions};

actions!(
    studio,
    [
        QuitStudio,
        ReadingView,
        DisplayControls,
        ShowKeycaps,
        LargerText,
        SmallerText,
        DefaultText,
        ScrollPageUp,
        ScrollPageDown,
        Dismiss,
        SaveDrawing,
        OpenSketchbook,
        AllLessons,
        Record,
        OpenPortfolio,
        OpenEvidence,
        PreviousStage,
        NextStage,
        ToggleExample,
        NextExampleStage,
        PreviousExampleStage,
        ReferenceView,
        AcrossDesk,
        DrawingHelp,
        TechniqueLibrary,
        FollowAlong,
        ZoomIn,
        ZoomOut,
        UseThisSkill,
        PrintExercise,
        PrintLessonPacket,
        ComparisonGuides,
        CycleComparison,
        ReviewDrawing,
        LessonTool,
        SelectPrevious,
        SelectNext,
        OpenLesson,
        IndependentPrompt,
        WorkedExample,
        PreviousSelection,
        MarkPoint,
        CheckWork,
        RepeatUnaided,
        StartAgain,
        ToggleZoom,
        UndoMark,
        WestEast,
        CopyProfiles,
        NextChoice,
        OpenSuggested,
        OpenProject,
        OpenEarlierStudy,
        DelayedRevisit,
        OpenOriginalStudy,
    ]
);

// The studio clock on a timed step (I-studio-clock): hide or show it for the session, pause or
// resume it, and add a minute. None of them moves the lesson.
actions!(studio, [ToggleClock, PauseClock, ExtendClock]);

// Secondary windows: Esc and the platform close shortcut close them; Tab moves focus. The close
// shortcut is bound globally with the menu bar commands below, so it closes the front window,
// the main window included.
actions!(studio, [CloseWindow, FocusNext, FocusPrevious]);

// The rooms of the one-window shell, in rail order (I-shell-frame).
actions!(studio, [ShowDesk, ShowEasel, ShowFlatFile, ShowBench]);

// Up and Down along the rail, as in a tab list: they move focus between rooms and show none
// (I-rail-arrows). Enter or Space on a room shows it.
actions!(studio, [RailPrevious, RailNext]);

/// Follow the numbered prerequisite of the selected catalog lesson, counting from zero.
#[derive(Clone, Copy, PartialEq, Debug, Action)]
#[action(namespace = studio, no_json)]
pub struct FollowPrerequisite(pub usize);

/// Choose one of the three comparison predictions, counting from zero.
#[derive(Clone, Copy, PartialEq, Debug, Action)]
#[action(namespace = studio, no_json)]
pub struct Predict(pub usize);

/// Move a tool cursor in grid steps, with y growing downward.
#[derive(Clone, Copy, PartialEq, Debug, Action)]
#[action(namespace = studio, no_json)]
pub struct MoveCursor(pub i8, pub i8);

/// Open the in-window menu bar's first menu, or close the open menu (I-menu-keyboard).
#[derive(Clone, Copy, PartialEq, Debug, Action)]
#[action(namespace = studio, no_json)]
pub struct OpenMenuBar;

/// Open the in-window menu whose name starts with this lower-case letter.
#[derive(Clone, Copy, PartialEq, Debug, Action)]
#[action(namespace = studio, no_json)]
pub struct OpenMenu(pub char);

actions!(studio, [PreviousMenu, NextMenu]);

// A step's technique demonstration (I-demo-player).
actions!(
    studio,
    [
        FocusDemonstration,
        DemoPlayPause,
        DemoPreviousStroke,
        DemoNextStroke,
        DemoBack,
        DemoForward,
        DemoStart,
        DemoEnd,
        DemoFaster,
        DemoSlower,
    ]
);

/// The actions that work the in-window menu bar itself. They are its own keys, as the arrow
/// keys inside an open menu are, so no menu lists them.
#[cfg(test)]
pub(crate) const MENU_BAR_KEYS: [&str; 4] = [
    "studio::OpenMenuBar",
    "studio::OpenMenu",
    "studio::PreviousMenu",
    "studio::NextMenu",
];

/// The main window with the in-window menu bar above the studio, while either has focus.
pub(crate) const MENU_SHELL: &str = "MenuShell";
/// The in-window menu bar while one of its menus is open.
pub(crate) const MENU_BAR: &str = "MenuBar";

/// Main studio window, all screens. Bindings here work even while a text field is focused.
const STUDIO: &str = "Studio";
/// Main studio window when no text field has focus: typed letters stay in the field.
const STUDIO_KEYS: &str = "Studio && !Input";
/// Sketchbook, record form, portfolio and skill evidence, outside text fields.
const DESK: &str = "Desk && !Input";
const LESSON: &str = "Lesson";
const LESSON_OR_REFERENCE: &str = "Lesson || Reference";
const LESSON_OR_CATALOG: &str = "Lesson || (Catalog && !Input)";
const CATALOG: &str = "Catalog && !Input";
const GUIDES: &str = "Guides";
const LIGHT_TABLE: &str = "LightTable && !Input";
const TERRAIN: &str = "Terrain";
const TILE: &str = "TileGrid";
const CHOICES: &str = "Choices";
/// A step's demonstration while focus is on its plate, scrubber or buttons.
const DEMO: &str = crate::demo_player::DEMO_CONTEXT;
/// The room rail at the main window's left edge, while one of its rooms has focus.
pub(crate) const RAIL: &str = "Rail";
/// An embedded tool or sheet and its control traversal within a studio room.
pub(crate) const TOOL_FRAME: &str = "ToolFrame";
const ROOM_TOOL: &str = "Studio > ToolFrame";

/// One row of the keyboard table. The app reads only the binding; the table reads the rest.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone)]
pub struct Shortcut {
    pub keys: &'static str,
    pub context: Option<&'static str>,
    pub does: &'static str,
    pub binding: KeyBinding,
}

fn row<A: Action>(
    keys: &'static str,
    action: A,
    context: &'static str,
    does: &'static str,
) -> Shortcut {
    let context = (!context.is_empty()).then_some(context);
    Shortcut {
        keys,
        context,
        does,
        binding: KeyBinding::new(host_keys(keys), action, context),
    }
}

/// `keys` with `secondary-` written as this system's modifier: Command on macOS, Control
/// elsewhere. This GPUI reads `secondary-` only when given the host system, which
/// `KeyBinding::new` is not, so the table's two `secondary-` rows are resolved here.
pub(crate) fn host_keys(keys: &'static str) -> &'static str {
    const MAC: bool = cfg!(target_os = "macos");
    match keys {
        "secondary-q" if MAC => "cmd-q",
        "secondary-q" => "ctrl-q",
        "secondary-w" if MAC => "cmd-w",
        "secondary-w" => "ctrl-w",
        other if other.contains("secondary-") => panic!("resolve {other} in host_keys"),
        other => other,
    }
}

/// The complete keymap, in the order of the generated table.
pub fn shortcuts() -> Vec<Shortcut> {
    let mut rows = vec![
        row(
            "?",
            ShowKeycaps,
            STUDIO_KEYS,
            "Show the current shortcuts on controls while held",
        ),
        row(
            "shift-/",
            ShowKeycaps,
            STUDIO_KEYS,
            "Show keycaps on layouts that report Shift and slash",
        ),
        row("secondary-q", QuitStudio, "", "Quit the studio"),
        row(
            "f1",
            ReadingView,
            STUDIO,
            "Open the reading view, a transcript of the screen, in the browser",
        ),
        row(
            "f2",
            DisplayControls,
            STUDIO,
            "Show or hide display controls",
        ),
        row(
            "f8",
            AcrossDesk,
            "Lesson || AcrossDesk",
            "Show the current instruction in large type or return to the Easel",
        ),
        row(
            "f5",
            DrawingHelp,
            LESSON,
            "Find help with the marks on your page",
        ),
        row(
            "f6",
            TechniqueLibrary,
            LESSON,
            "Browse the techniques in this lesson pack",
        ),
        row(
            "f9",
            FollowAlong,
            LESSON,
            "Open the one-minute line and ellipse warm-up",
        ),
        row("ctrl-=", LargerText, STUDIO, "Larger studio text"),
        row("ctrl-+", LargerText, STUDIO, "Larger studio text"),
        row("cmd-=", LargerText, STUDIO, "Larger studio text"),
        row("cmd-+", LargerText, STUDIO, "Larger studio text"),
        row("ctrl--", SmallerText, STUDIO, "Smaller studio text"),
        row("cmd--", SmallerText, STUDIO, "Smaller studio text"),
        row("ctrl-0", DefaultText, STUDIO, "Restore 100% text"),
        row("cmd-0", DefaultText, STUDIO, "Restore 100% text"),
        row(
            "pageup",
            ScrollPageUp,
            STUDIO,
            "Scroll the lesson or desk up (not the catalog)",
        ),
        row(
            "pagedown",
            ScrollPageDown,
            STUDIO,
            "Scroll the lesson or desk down (not the catalog)",
        ),
        row(
            "escape",
            Dismiss,
            STUDIO,
            "Back one level: close display controls or the active tool; else return from portfolio or skill evidence to the sketchbook, close the record form, leave reference view, close the More tray or fold the clock's actions; from a demonstration, return focus to the step; on the lesson, open the catalog; on a room's first screen, move focus to the rail",
        ),
        row("ctrl-enter", SaveDrawing, STUDIO, "Save the record form"),
        row("cmd-enter", SaveDrawing, STUDIO, "Save the record form"),
        row(
            "b",
            OpenSketchbook,
            STUDIO_KEYS,
            "Open the sketchbook (not in reference view)",
        ),
        row(
            "l",
            AllLessons,
            STUDIO_KEYS,
            "Open the lesson catalog, or close it (not in reference view)",
        ),
        row(
            "s",
            Record,
            STUDIO_KEYS,
            "Record a drawing for the current lesson (not in the catalog or reference view)",
        ),
        row("p", OpenPortfolio, DESK, "Open the portfolio"),
        row("e", OpenEvidence, DESK, "Open skill evidence"),
        row(
            "left",
            PreviousStage,
            LESSON,
            "Previous step, including each stage of a worked example",
        ),
        row(
            "right",
            NextStage,
            LESSON,
            "Next step, including each stage of a worked example",
        ),
        row("h", ToggleExample, LESSON, "Hide or show the example"),
        row(
            "space",
            NextExampleStage,
            LESSON,
            "Next stage of the worked example; stops at its last stage (a focused button takes Space)",
        ),
        row(
            "shift-space",
            PreviousExampleStage,
            LESSON,
            "Previous stage of the worked example; stops at its first stage",
        ),
        row(
            "r",
            ReferenceView,
            LESSON_OR_REFERENCE,
            "Dim the window to the reference, or return to the step",
        ),
        row("=", ZoomIn, LESSON_OR_REFERENCE, "Zoom the example in"),
        row("+", ZoomIn, LESSON_OR_REFERENCE, "Zoom the example in"),
        row("-", ZoomOut, LESSON_OR_REFERENCE, "Zoom the example out"),
        row(
            "g",
            UseThisSkill,
            LESSON_OR_CATALOG,
            "Show lessons that use this skill",
        ),
        row("k", PrintExercise, LESSON, "Print the exercise card"),
        row(
            "shift-k",
            PrintLessonPacket,
            LESSON,
            "Print the whole lesson with its captioned storyboards",
        ),
        row("v", ComparisonGuides, LESSON, "Open the comparison guides"),
        row(
            "c",
            ReviewDrawing,
            LESSON,
            "Review the drawing against its available criterion",
        ),
        row(
            "t",
            LessonTool,
            LESSON,
            "Open the terrain profile or tile preview (map and tessellation lessons)",
        ),
        row("up", SelectPrevious, CATALOG, "Select the previous lesson"),
        row("down", SelectNext, CATALOG, "Select the next lesson"),
        row(
            "enter",
            OpenLesson,
            CATALOG,
            "Open the selected lesson (a focused button takes Enter)",
        ),
        row(
            "i",
            IndependentPrompt,
            CATALOG,
            "Open the selected lesson's independent prompt",
        ),
        row(
            "e",
            WorkedExample,
            CATALOG,
            "Open the selected lesson's worked example",
        ),
        row(
            "p",
            FollowPrerequisite(0),
            CATALOG,
            "Follow the first prerequisite",
        ),
    ];
    const NUMBERED: [&str; 9] = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];
    const PREREQUISITES: [&str; 9] = [
        "Follow prerequisite 1",
        "Follow prerequisite 2",
        "Follow prerequisite 3",
        "Follow prerequisite 4",
        "Follow prerequisite 5",
        "Follow prerequisite 6",
        "Follow prerequisite 7",
        "Follow prerequisite 8",
        "Follow prerequisite 9",
    ];
    for (n, keys) in NUMBERED.into_iter().enumerate() {
        rows.push(row(keys, FollowPrerequisite(n), CATALOG, PREREQUISITES[n]));
    }
    rows.push(row(
        "backspace",
        PreviousSelection,
        CATALOG,
        "Return to the previous selection",
    ));
    rows.extend([
        row(
            "m",
            CycleComparison,
            LIGHT_TABLE,
            "Cycle split, onion skin and A/B blink",
        ),
        row(
            "left",
            MoveCursor(-1, 0),
            LIGHT_TABLE,
            "Move the divider left, reduce opacity or show the earlier drawing",
        ),
        row(
            "right",
            MoveCursor(1, 0),
            LIGHT_TABLE,
            "Move the divider right, increase opacity or show the later drawing",
        ),
        row("escape", Dismiss, GUIDES, "Close the comparison guides"),
        row("left", MoveCursor(-1, 0), GUIDES, "Move the cursor left"),
        row("right", MoveCursor(1, 0), GUIDES, "Move the cursor right"),
        row("up", MoveCursor(0, -1), GUIDES, "Move the cursor up"),
        row("down", MoveCursor(0, 1), GUIDES, "Move the cursor down"),
        row("space", MarkPoint, GUIDES, "Mark the cursor position"),
        row("1", Predict(0), GUIDES, "Predict: AC is shorter"),
        row("2", Predict(1), GUIDES, "Predict: about equal"),
        row("3", Predict(2), GUIDES, "Predict: AC is longer"),
        row("backspace", UndoMark, GUIDES, "Undo the last mark"),
        row("enter", CheckWork, GUIDES, "Reveal the check"),
        row(
            "h",
            RepeatUnaided,
            GUIDES,
            "Dismiss the check and repeat unaided",
        ),
        row("z", ToggleZoom, GUIDES, "Change zoom"),
        row("n", StartAgain, GUIDES, "Start again"),
        row("escape", Dismiss, TERRAIN, "Close the terrain profile"),
        row("left", MoveCursor(-1, 0), TERRAIN, "Move the cursor left"),
        row("right", MoveCursor(1, 0), TERRAIN, "Move the cursor right"),
        row("up", MoveCursor(0, -1), TERRAIN, "Move the cursor up"),
        row("down", MoveCursor(0, 1), TERRAIN, "Move the cursor down"),
        row(
            "shift-left",
            MoveCursor(-4, 0),
            TERRAIN,
            "Move four steps left",
        ),
        row(
            "shift-right",
            MoveCursor(4, 0),
            TERRAIN,
            "Move four steps right",
        ),
        row("shift-up", MoveCursor(0, -4), TERRAIN, "Move four steps up"),
        row(
            "shift-down",
            MoveCursor(0, 4),
            TERRAIN,
            "Move four steps down",
        ),
        row("space", MarkPoint, TERRAIN, "Mark the cursor position"),
        row("w", WestEast, TERRAIN, "Use the west–east example path"),
        row("n", StartAgain, TERRAIN, "Start a new path"),
        row("enter", CheckWork, TERRAIN, "Check crossings"),
        row("s", Record, TERRAIN, "Record the path"),
        row("c", CopyProfiles, TERRAIN, "Copy recorded profiles"),
        row(
            "left",
            MoveCursor(-1, 0),
            TILE,
            "Move the outlined point left",
        ),
        row(
            "right",
            MoveCursor(1, 0),
            TILE,
            "Move the outlined point right",
        ),
        row("up", MoveCursor(0, -1), TILE, "Move the outlined point up"),
        row(
            "down",
            MoveCursor(0, 1),
            TILE,
            "Move the outlined point down",
        ),
        row(
            "shift-left",
            MoveCursor(-4, 0),
            TILE,
            "Move four steps left",
        ),
        row(
            "shift-right",
            MoveCursor(4, 0),
            TILE,
            "Move four steps right",
        ),
        row("shift-up", MoveCursor(0, -4), TILE, "Move four steps up"),
        row("shift-down", MoveCursor(0, 4), TILE, "Move four steps down"),
        row("enter", MarkPoint, TILE, "Add the outlined point"),
        row("space", MarkPoint, TILE, "Add the outlined point"),
        row("down", NextChoice, CHOICES, "Show another choice"),
        row(
            "t",
            OpenSuggested,
            CHOICES,
            "Try the short exercise, or open the foundation",
        ),
        row("p", OpenProject, CHOICES, "Open the project"),
        row("e", OpenEarlierStudy, CHOICES, "Open the earlier study"),
        row("d", DelayedRevisit, CHOICES, "Try a delayed revisit"),
        row("o", OpenOriginalStudy, CHOICES, "Open the original study"),
        row("l", AllLessons, CHOICES, "Choose any lesson in the catalog"),
    ]);
    rows.extend(demonstration_rows());
    rows.extend([
        row(
            "tab",
            FocusNext,
            ROOM_TOOL,
            "Move focus to the next control",
        ),
        row(
            "shift-tab",
            FocusPrevious,
            ROOM_TOOL,
            "Move focus to the previous control",
        ),
    ]);
    rows.extend(clock_rows());
    rows.extend(room_rows());
    rows.extend(in_window_menu_rows());
    rows.extend(menu_bar_rows());
    rows
}

/// The studio clock's keys, on the lesson. M (minutes) hides it for the session or shows it
/// again, W (wait) pauses or resumes it, and X adds an extra minute.
fn clock_rows() -> Vec<Shortcut> {
    vec![
        row(
            "m",
            ToggleClock,
            LESSON,
            "Hide the studio clock for this session, or show it again",
        ),
        row("w", PauseClock, LESSON, "Pause or resume the studio clock"),
        row("x", ExtendClock, LESSON, "Add a minute to the studio clock"),
    ]
}

/// Keys of a step's demonstration. D reaches it from anywhere in the lesson; inside it, Space
/// plays and pauses and the arrows step one stroke, as the lesson's own keys step one step.
fn demonstration_rows() -> Vec<Shortcut> {
    vec![
        row(
            "d",
            FocusDemonstration,
            LESSON,
            "Move focus to the step's demonstration",
        ),
        row(
            "space",
            DemoPlayPause,
            DEMO,
            "Play or pause the demonstration (a focused button takes Space)",
        ),
        row(
            "left",
            DemoPreviousStroke,
            DEMO,
            "Back one stroke, or to the previous still",
        ),
        row(
            "right",
            DemoNextStroke,
            DEMO,
            "Forward one stroke, or to the next still",
        ),
        row(
            "shift-left",
            DemoBack,
            DEMO,
            "Scrub back a twentieth of the demonstration",
        ),
        row(
            "shift-right",
            DemoForward,
            DEMO,
            "Scrub forward a twentieth of the demonstration",
        ),
        row(
            "home",
            DemoStart,
            DEMO,
            "Go to the start, or the first still",
        ),
        row("end", DemoEnd, DEMO, "Go to the end, or the last still"),
        row("up", DemoFaster, DEMO, "Faster, up to full speed"),
        row("down", DemoSlower, DEMO, "Slower, down to a quarter speed"),
    ]
}

/// Keys that show each room of the shell, in rail order: Command (Control on Linux) with the
/// room's place on the rail. They work in every room and in text fields.
fn room_rows() -> Vec<Shortcut> {
    vec![
        row("cmd-1", ShowDesk, STUDIO, "Show the Desk"),
        row("ctrl-1", ShowDesk, STUDIO, "Show the Desk"),
        row("cmd-2", ShowEasel, STUDIO, "Show the Easel: the lesson"),
        row("ctrl-2", ShowEasel, STUDIO, "Show the Easel: the lesson"),
        row("cmd-3", ShowFlatFile, STUDIO, "Go to the Sketchbook room"),
        row("ctrl-3", ShowFlatFile, STUDIO, "Go to the Sketchbook room"),
        row(
            "cmd-4",
            ShowBench,
            STUDIO,
            "Show the Bench: the workshop tools",
        ),
        row(
            "ctrl-4",
            ShowBench,
            STUDIO,
            "Show the Bench: the workshop tools",
        ),
        row(
            "up",
            RailPrevious,
            RAIL,
            "Move to the room above on the rail, without showing it",
        ),
        row(
            "down",
            RailNext,
            RAIL,
            "Move to the room below on the rail, without showing it",
        ),
    ]
}

/// Keys of the in-window menu bar, which Linux shows in place of a native one: F10 opens the
/// first menu and Alt with a menu's first letter opens that menu, as on a Linux desktop. Inside
/// an open menu, Up, Down, Enter and Escape are gpui-component's menu keys; Left and Right move
/// to the neighbouring menu when the item has no submenu.
fn in_window_menu_rows() -> Vec<Shortcut> {
    vec![
        row(
            "f10",
            OpenMenuBar,
            MENU_SHELL,
            "Open the first menu of the in-window menu bar, or close the open menu",
        ),
        row(
            "alt-d",
            OpenMenu('d'),
            MENU_SHELL,
            "Open the Drawing Studio menu (in-window menu bar on macOS)",
        ),
        row("alt-f", OpenMenu('f'), MENU_SHELL, "Open the File menu"),
        row("alt-v", OpenMenu('v'), MENU_SHELL, "Open the View menu"),
        row("alt-g", OpenMenu('g'), MENU_SHELL, "Open the Go menu"),
        row("alt-l", OpenMenu('l'), MENU_SHELL, "Open the Lesson menu"),
        row("alt-c", OpenMenu('c'), MENU_SHELL, "Open the Catalog menu"),
        row("alt-t", OpenMenu('t'), MENU_SHELL, "Open the Tools menu"),
        row("alt-p", OpenMenu('p'), MENU_SHELL, "Open the Practice menu"),
        row(
            "alt-w",
            OpenMenu('w'),
            MENU_SHELL,
            "Open the Window menu (in-window menu bar on macOS)",
        ),
        row("alt-h", OpenMenu('h'), MENU_SHELL, "Open the Help menu"),
        row(
            "left",
            PreviousMenu,
            MENU_BAR,
            "Open the menu to the left (from an item without a submenu)",
        ),
        row(
            "right",
            NextMenu,
            MENU_BAR,
            "Open the menu to the right (from an item without a submenu)",
        ),
    ]
}

// Menu bar commands (I-menu-bar). These act on whichever window is in front, so they are
// global; `crate::menus` places every action in this file in the menu bar.
actions!(
    studio,
    [
        ToggleFullScreen,
        MinimizeWindow,
        HideStudio,
        HideOtherApps,
        ShowAllApps,
        SketchbookArchives,
        KeyboardShortcuts,
        PrintDrillSheet,
    ]
);

/// Window and application shortcuts that follow each platform's conventions. `secondary` is
/// Command on macOS and Control on Linux; the menus show only the row for their platform.
fn menu_bar_rows() -> Vec<Shortcut> {
    vec![
        row("secondary-w", CloseWindow, "", "Close the front window"),
        row(
            "ctrl-cmd-f",
            ToggleFullScreen,
            "",
            "Enter or leave full screen (macOS)",
        ),
        row(
            "f11",
            ToggleFullScreen,
            "",
            "Enter or leave full screen (Linux)",
        ),
        row(
            "cmd-m",
            MinimizeWindow,
            "",
            "Minimize the front window (macOS)",
        ),
        row("cmd-h", HideStudio, "", "Hide the studio (macOS)"),
        row(
            "alt-cmd-h",
            HideOtherApps,
            "",
            "Hide other applications (macOS)",
        ),
    ]
}

/// Whether a window in key context `context` (such as `Studio Desk`) should handle the action
/// named `action`: some binding of it applies there, or it has none (a menu-only command).
/// Views register handlers this way so that a menu offers an action only where its shortcut
/// works; macOS also gives unhandled arrow and Return keys to the menu, which then stays inert.
pub fn applies(action: &'static str, context: &'static str) -> bool {
    use std::cell::RefCell;
    use std::collections::{HashMap, HashSet};
    type Names = HashSet<&'static str>;
    thread_local! {
        static CONTEXTS: RefCell<HashMap<&'static str, (Names, Names)>> = Default::default();
    }
    CONTEXTS.with(|contexts| {
        let mut contexts = contexts.borrow_mut();
        let (bound, here) = contexts.entry(context).or_insert_with(|| {
            let stack = [gpui::KeyContext::parse(context).unwrap_or_default()];
            let (mut bound, mut here) = (Names::new(), Names::new());
            for s in shortcuts() {
                let name = s.binding.action().name();
                bound.insert(name);
                if s.binding
                    .predicate()
                    .is_none_or(|p| p.depth_of(&stack).is_some())
                {
                    here.insert(name);
                }
            }
            (bound, here)
        });
        !bound.contains(action) || here.contains(action)
    })
}

/// The contexts of a room's own keys: the lesson, lamp mode, the catalog and the desk screens.
const ROOM_CONTEXTS: [&str; 4] = ["Lesson", "Reference", "Catalog", "Desk"];

/// While the rail has focus, a room's own keys do nothing: each key bound in a room context
/// is bound to `NoAction` on the rail, which outranks the room's binding on the window root.
/// The keys of every room (the `Studio` contexts) still work, and the rail's own Up and Down
/// keep their actions.
#[cfg(test)]
pub fn rail_guards() -> Vec<KeyBinding> {
    guards_for(&shortcuts())
}

fn guards_for(all: &[Shortcut]) -> Vec<KeyBinding> {
    let rail_keys: Vec<&str> = all
        .iter()
        .filter(|s| s.context == Some(RAIL))
        .map(|s| s.keys)
        .collect();
    let mut guarded: Vec<&'static str> = Vec::new();
    for s in all {
        let in_room = s
            .context
            .is_some_and(|c| ROOM_CONTEXTS.iter().any(|room| c.contains(room)));
        if in_room && !rail_keys.contains(&s.keys) && !guarded.contains(&s.keys) {
            guarded.push(s.keys);
        }
    }
    guarded
        .into_iter()
        .map(|keys| KeyBinding::new(host_keys(keys), gpui::NoAction, Some(RAIL)))
        .collect()
}

/// Apply only bare-letter preferences. Menu availability still follows the canonical
/// action table in `applies`, even when a command no longer has a shortcut.
pub fn configured(cx: &App) -> Vec<Shortcut> {
    let layout = crate::shortcut_preferences::current(cx);
    shortcuts()
        .into_iter()
        .filter_map(|mut row| {
            let key = layout.resolve(row.keys)?;
            if key != row.keys {
                row.binding = KeyBinding::load(
                    key,
                    row.binding.action().boxed_clone(),
                    row.binding.predicate(),
                    false,
                    None,
                    cx,
                )
                .expect("validated shortcut letter");
                row.keys = key;
            }
            Some(row)
        })
        .collect()
}

pub fn bind(cx: &mut App) {
    let rows = configured(cx);
    let guards = guards_for(&rows);
    cx.bind_keys(rows.into_iter().map(|s| s.binding));
    cx.bind_keys(guards);
}

/// GPUI dispatches bound actions on press; the matching release ends the transient overlay.
pub fn releases_keycaps(event: &gpui::KeyUpEvent) -> bool {
    matches!(event.keystroke.key.as_str(), "?" | "/")
        || event.keystroke.key_char.as_deref() == Some("?")
}

#[cfg(test)]
const PREAMBLE: &str = "# Keyboard actions

<!-- Generated from crates/studio/src/keymap.rs. Regenerate with:
     UPDATE_KEYBOARD_TABLE=1 cargo test --locked --offline -p drawing-studio keyboard_table -->

Every studio shortcut is a named GPUI action bound in a key context. Each view declares its context and handles the actions; no view matches key names. `secondary` means Command on macOS and Control on Linux. Where both `ctrl` and `cmd` rows appear, either modifier works on either system.

| Context | Where it applies |
| --- | --- |
| `Studio` | The main studio window on every screen, including while a text field has focus |
| `Studio && !Input` | The main studio window when no text field has focus, so typed letters stay in the field |
| `Lesson` | The lesson stage |
| `Reference` | Lamp mode: the window dimmed to the reference, at the same size and place |
| `AcrossDesk` | The current instruction in large type; F8 returns to the Easel |
| `Catalog && !Input` | The lesson catalogue outside its question field |
| `Demo` | A step's demonstration, while focus is on its plate, scrubber or buttons |
| `Rail` | The room rail at the main window's left edge, while one of its rooms has focus |
| `Desk && !Input` | Sketchbook, record form, portfolio and skill evidence, outside text fields |
| `Guides` | The comparison guides on the Easel |
| `LightTable && !Input` | The light table on the Easel, outside its text fields |
| `Terrain` | The terrain profile on the Bench |
| `TileGrid` | The tile preview's outline grid |
| `Choices` | Tonight’s study on the Desk, while one of its controls has focus |
| `Studio > ToolFrame` | A mounted room tool while its frame, buttons or fields hold focus |
| `MenuShell` | The main window with its in-window menu bar (Linux, or macOS with `DLE_STUDIO_INWINDOW_MENU`), wherever focus is inside it |
| `MenuBar` | The in-window menu bar while one of its menus is open |

The main window is one window with four rooms on a rail at its left edge: the Desk, the Easel (the lesson, with the catalog above it), the Sketchbook (saved drawings, portfolio and skill evidence) and the Bench (the workshop tools). The Desk and the Bench are the key contexts `Studio Home` and `Studio Bench`, which answer the `Studio` keys only. Tab moves from the rail into the room and on to the room's actions. Escape goes back one level and ends on the rail. On the rail, Up and Down move between rooms as in a tab list without showing them, and Enter or Space shows the room with focus; while the rail has focus, the keys of the `Lesson`, `Reference`, `Catalog` and `Desk` contexts do nothing, and only the `Studio` keys still act.

A letter means one thing wherever it is bound: B, L, S, R, Escape, F1 and F2 each name a single action. The record action (S) records a drawing in the studio and a path in the terrain profile.

Nothing in a lesson advances on a timer. Left and Right move one step at a time through the whole lesson, and each stage of a worked example is a step. Space and Shift–Space move forward and back through the stages of the worked example on screen and stop at its first and last stage, so they never leave the example.

A demonstration plays only when the learner asks. D moves focus to the step's demonstration; there Space plays and pauses, Left and Right step one stroke, Up and Down change the speed, Escape returns focus to the step, and the letter keys still work as on the lesson.

";

/// The Markdown table checked in as `qa/KEYBOARD_ACTIONS.md`.
#[cfg(test)]
pub fn keyboard_table() -> String {
    let mut out = String::from(PREAMBLE);
    out.push_str("| Keys | Action | Context | What it does |\n| --- | --- | --- | --- |\n");
    for s in shortcuts() {
        let name = s.binding.action().name();
        out.push_str(&format!(
            "| `{}` | `{}` | {} | {} |\n",
            s.keys,
            name,
            s.context
                .map(|c| format!("`{c}`"))
                .unwrap_or_else(|| "global".into()),
            s.does
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{KeyContext, Keymap, Keystroke};
    use std::collections::{BTreeMap, BTreeSet};

    fn keymap() -> Keymap {
        Keymap::new(shortcuts().into_iter().map(|s| s.binding).collect())
    }

    /// Actions a keystroke dispatches in a context stack, highest precedence first.
    fn dispatched(keys: &'static str, stack: &[&str]) -> Vec<&'static str> {
        let stack: Vec<KeyContext> = stack
            .iter()
            .map(|c| KeyContext::parse(c).unwrap())
            .collect();
        let keystroke = Keystroke::parse(keys).unwrap();
        keymap()
            .bindings_for_input(&[keystroke], &stack)
            .0
            .iter()
            .map(|b| b.action().name())
            .collect()
    }

    #[test]
    fn keyboard_table_matches_the_checked_in_document() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../qa/KEYBOARD_ACTIONS.md");
        let table = keyboard_table();
        if std::env::var_os("UPDATE_KEYBOARD_TABLE").is_some() {
            std::fs::write(path, &table).unwrap();
        }
        let checked_in = std::fs::read_to_string(path).unwrap_or_default();
        assert!(
            checked_in == table,
            "qa/KEYBOARD_ACTIONS.md is stale; regenerate it with UPDATE_KEYBOARD_TABLE=1 cargo test -p drawing-studio keyboard_table"
        );
    }

    #[test]
    fn reserved_keys_name_one_action_everywhere() {
        let mut meanings: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for s in shortcuts() {
            meanings
                .entry(s.keys)
                .or_default()
                .insert(s.binding.action().name());
        }
        for keys in ["b", "l", "s", "r", "escape", "f1", "f2"] {
            assert_eq!(meanings[keys].len(), 1, "{keys} means {:?}", meanings[keys]);
        }
    }

    #[test]
    fn desk_screens_answer_the_lesson_global_keys() {
        for keys in [
            "b", "l", "s", "escape", "f1", "f2", "cmd-=", "ctrl--", "cmd-0", "pagedown",
        ] {
            let lesson = dispatched(keys, &["Root", "Studio Lesson"]);
            assert!(!lesson.is_empty(), "{keys} does nothing on the lesson");
            assert_eq!(lesson, dispatched(keys, &["Root", "Studio Desk"]), "{keys}");
        }
        assert_eq!(
            dispatched("p", &["Root", "Studio Desk"]),
            ["studio::OpenPortfolio"]
        );
        assert_eq!(
            dispatched("e", &["Root", "Studio Desk"]),
            ["studio::OpenEvidence"]
        );
    }

    #[test]
    fn text_fields_keep_typed_letters_but_not_studio_commands() {
        for keys in ["b", "l", "s", "p", "e"] {
            assert!(
                dispatched(keys, &["Root", "Studio Desk", "Input"]).is_empty(),
                "{keys}"
            );
        }
        assert_eq!(
            dispatched("cmd-enter", &["Root", "Studio Desk", "Input"]),
            ["studio::SaveDrawing"]
        );
        assert_eq!(
            dispatched("escape", &["Root", "Studio Desk", "Input"]),
            ["studio::Dismiss"]
        );
        assert_eq!(
            dispatched("f2", &["Root", "Studio Desk", "Input"]),
            ["studio::DisplayControls"]
        );
    }

    #[test]
    fn lesson_keys_stay_on_the_lesson() {
        assert_eq!(
            dispatched("right", &["Root", "Studio Lesson"]),
            ["studio::NextStage"]
        );
        assert!(dispatched("right", &["Root", "Studio Desk"]).is_empty());
        assert_eq!(
            dispatched("r", &["Root", "Studio Reference"]),
            ["studio::ReferenceView"]
        );
        assert!(dispatched("h", &["Root", "Studio Reference"]).is_empty());
        assert_eq!(
            dispatched("e", &["Root", "Studio Catalog"]),
            ["studio::WorkedExample"]
        );
        assert_eq!(
            dispatched("3", &["Root", "Studio Catalog"]),
            ["studio::FollowPrerequisite"]
        );
    }

    #[test]
    fn space_and_the_arrows_step_stages_by_hand() {
        let lesson = &["Root", "Studio Lesson"];
        assert_eq!(dispatched("left", lesson), ["studio::PreviousStage"]);
        assert_eq!(dispatched("right", lesson), ["studio::NextStage"]);
        assert_eq!(dispatched("space", lesson), ["studio::NextExampleStage"]);
        assert_eq!(
            dispatched("shift-space", lesson),
            ["studio::PreviousExampleStage"]
        );
        for keys in ["space", "shift-space", "left", "right"] {
            assert!(
                dispatched(keys, &["Root", "Studio Reference"]).is_empty(),
                "{keys}"
            );
        }
        // Nothing in the studio advances on a timer.
        let player = include_str!("player.rs");
        assert!(!player.contains("Timer::after") && !player.contains("Duration::from_secs"));
    }

    #[test]
    fn demonstration_keys_work_inside_the_demonstration_only() {
        let demo = &["Root", "Studio Lesson", "Demo"];
        assert_eq!(dispatched("space", demo)[0], "studio::DemoPlayPause");
        assert_eq!(dispatched("left", demo)[0], "studio::DemoPreviousStroke");
        assert_eq!(dispatched("right", demo)[0], "studio::DemoNextStroke");
        assert_eq!(dispatched("shift-right", demo), ["studio::DemoForward"]);
        assert_eq!(dispatched("up", demo), ["studio::DemoFaster"]);
        assert_eq!(dispatched("down", demo), ["studio::DemoSlower"]);
        assert_eq!(dispatched("home", demo), ["studio::DemoStart"]);
        assert_eq!(dispatched("end", demo), ["studio::DemoEnd"]);
        // The lesson's own keys and letters still reach it from inside the demonstration.
        assert_eq!(dispatched("escape", demo), ["studio::Dismiss"]);
        assert_eq!(dispatched("s", demo), ["studio::Record"]);
        // Outside it the arrows and Space step the lesson as before, and D reaches it.
        let lesson = &["Root", "Studio Lesson"];
        assert_eq!(dispatched("right", lesson), ["studio::NextStage"]);
        assert_eq!(dispatched("space", lesson), ["studio::NextExampleStage"]);
        assert_eq!(dispatched("d", lesson), ["studio::FocusDemonstration"]);
        assert!(dispatched("up", lesson).is_empty());
    }

    #[test]
    fn lamp_mode_stays_in_the_window() {
        // R dims the window to the reference; only View > Full Screen changes the window.
        for source in [include_str!("player.rs"), include_str!("accessibility.rs")] {
            assert!(!source.contains("toggle_fullscreen"));
        }
        assert_eq!(
            dispatched("r", &["Root", "Studio Lesson"]),
            ["studio::ReferenceView"]
        );
        assert_eq!(
            dispatched("escape", &["Root", "Studio Reference"]),
            ["studio::Dismiss"]
        );
        let full_screen = dispatched("ctrl-cmd-f", &["Root", "Studio Reference"]);
        assert_eq!(full_screen, ["studio::ToggleFullScreen"]);
    }

    #[test]
    fn easel_tools_keep_the_lesson_in_place() {
        assert!(
            dispatched(
                "m",
                &["Root", "Studio EaselTool", "ToolFrame LightTable", "Input"]
            )
            .is_empty()
        );
        assert!(
            dispatched(
                "right",
                &["Root", "Studio EaselTool", "ToolFrame LightTable", "Input"]
            )
            .is_empty()
        );
        let guides = &["Root", "Studio EaselTool", "Guides"];
        assert_eq!(dispatched("right", guides)[0], "studio::MoveCursor");
        assert_eq!(dispatched("escape", guides)[0], "studio::Dismiss");
        assert_eq!(
            dispatched("escape", &["Root", "Studio EaselTool", "Input"])[0],
            "studio::Dismiss"
        );
        assert!(dispatched("right", &["Root", "Studio EaselTool"]).is_empty());
    }

    #[test]
    fn tool_windows_moved_check_and_choices_off_r_s_and_b() {
        assert!(dispatched("r", &["Root", "Guides"]).is_empty());
        assert!(dispatched("r", &["Root", "Terrain"]).is_empty());
        assert_eq!(
            dispatched("enter", &["Root", "Guides"]),
            ["studio::CheckWork"]
        );
        assert_eq!(
            dispatched("enter", &["Root", "Terrain"]),
            ["studio::CheckWork"]
        );
        assert_eq!(dispatched("s", &["Root", "Terrain"]), ["studio::Record"]);
        assert!(dispatched("r", &["Root", "Choices"]).is_empty());
        assert!(dispatched("s", &["Root", "Choices"]).is_empty());
        assert!(dispatched("b", &["Root", "Choices"]).is_empty());
        assert_eq!(
            dispatched("down", &["Root", "Choices"]),
            ["studio::NextChoice"]
        );
        assert_eq!(
            dispatched("l", &["Root", "Choices"]),
            ["studio::AllLessons"]
        );
    }

    #[test]
    fn bench_tools_keep_the_studio_escape_and_different_cursor_steps() {
        for tool in [TILE, TERRAIN] {
            let stack = ["Root", "Studio Bench", tool];
            assert_eq!(dispatched("escape", &stack)[0], "studio::Dismiss");
            for (key, expected) in [
                ("left", MoveCursor(-1, 0)),
                ("shift-left", MoveCursor(-4, 0)),
                ("down", MoveCursor(0, 1)),
                ("shift-down", MoveCursor(0, 4)),
            ] {
                assert_eq!(dispatched(key, &stack)[0], "studio::MoveCursor");
                let row = shortcuts()
                    .into_iter()
                    .find(|r| r.keys == key && r.context == Some(tool))
                    .unwrap();
                assert_eq!(
                    row.binding.action().as_any().downcast_ref::<MoveCursor>(),
                    Some(&expected)
                );
            }
        }
    }

    #[test]
    fn mounted_tools_return_and_move_focus_from_the_keyboard() {
        let close = if cfg!(target_os = "macos") {
            "cmd-w"
        } else {
            "ctrl-w"
        };
        for stack in [
            &["Root", "Studio Bench", "ToolFrame"][..],
            &["Root", "Studio EaselTool", "ToolFrame", "Input"],
            &["Root", "Studio EaselTool", "ToolFrame Guides"],
            &["Root", "Studio EaselTool", "ToolFrame LightTable"],
        ] {
            assert_eq!(
                dispatched("escape", stack)[0],
                "studio::Dismiss",
                "{stack:?}"
            );
            assert_eq!(
                dispatched(close, stack),
                ["studio::CloseWindow"],
                "{stack:?}"
            );
            assert_eq!(dispatched("tab", stack), ["studio::FocusNext"], "{stack:?}");
            assert_eq!(
                dispatched("shift-tab", stack),
                ["studio::FocusPrevious"],
                "{stack:?}"
            );
        }
        // File > Close Window: the global close shortcut closes the main window too (P0-5).
        assert_eq!(
            dispatched(close, &["Root", "Studio Lesson"]),
            ["studio::CloseWindow"]
        );
        assert!(dispatched("tab", &["Root", "Studio Desk"]).is_empty());
    }

    #[test]
    fn the_in_window_menu_bar_opens_from_the_keyboard_without_taking_lesson_keys() {
        let lesson = &["Root", "MenuShell", "Studio Lesson"];
        assert_eq!(dispatched("f10", lesson), ["studio::OpenMenuBar"]);
        assert_eq!(dispatched("alt-f", lesson), ["studio::OpenMenu"]);
        let field = &["Root", "MenuShell", "Studio Desk", "Input"];
        assert_eq!(dispatched("alt-h", field), ["studio::OpenMenu"]);
        // The arrows still step the lesson; they move between menus only while one is open.
        assert_eq!(dispatched("left", lesson), ["studio::PreviousStage"]);
        let open = &["Root", "MenuShell", "MenuBar", "PopupMenu"];
        assert_eq!(dispatched("left", open), ["studio::PreviousMenu"]);
        assert_eq!(dispatched("right", open), ["studio::NextMenu"]);
        assert_eq!(dispatched("f10", open), ["studio::OpenMenuBar"]);
        // With the native macOS menu there is no in-window bar, and F10 does nothing.
        assert!(dispatched("f10", &["Root", "Studio Lesson"]).is_empty());
        assert!(dispatched("alt-f", &["Root", "Studio Lesson"]).is_empty());
    }

    #[test]
    fn no_view_matches_key_names() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.ends_with("keymap.rs") {
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap();
            for pattern in [
                "on_key_down",
                "KeyDownEvent",
                "keystroke.key",
                ".key.as_str()",
                "key == \"",
            ] {
                assert!(
                    !source.contains(pattern),
                    "{} still matches keys with {pattern}",
                    path.display()
                );
            }
        }
    }
}
