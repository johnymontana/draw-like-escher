//! The menu bar: every named action in `crate::keymap`, grouped by the place it applies.
//!
//! macOS gets the native menu bar. Linux has none, so the main window shows an in-window menu
//! bar ([`MenuBar`]) built from the same menus, with gpui-component's popup menus. For testing on
//! macOS, `DLE_STUDIO_INWINDOW_MENU=1` shows it too, and `=linux` lays it out as on Linux.
//! `qa/MENUS.md` is generated from [`menus`].
//!
//! The in-window bar works from the keyboard as a Linux desktop's does: F10 opens the first menu
//! and closes an open one, Alt with a menu's first letter opens that menu, Up and Down move
//! through its items, Left and Right move to the neighbouring menu (or into and out of a
//! submenu), Enter runs the item and Escape closes the menu. Closing gives focus back to where it
//! was before the menu opened, and an item runs there.
//!
//! A menu item shows one shortcut. Some letters mean different things in places that never
//! coincide: E opens skill evidence on the desk, a worked example in the catalog and an earlier
//! study among practice choices; P and C are shared the same way. Each of those actions is its
//! own item, and the menus follow the key contexts (Go, Lesson, Catalog, Tools, Practice), so a
//! shared letter appears once per menu and never twice in one menu. The keys themselves are
//! unchanged: the studio handles a letter in the context in front before the menu sees it.
use crate::keymap::*;
use crate::player::accessibility::{StudioControl, accessible_name};
use crate::theme::rgb;
use gpui::{
    Action, AnyView, App, AppContext as _, Context, DismissEvent, DispatchPhase, Entity,
    FocusHandle, Focusable, HighlightStyle, InteractiveElement, IntoElement, Keymap, Menu,
    MenuItem, MouseButton, MouseMoveEvent, ParentElement, PlatformInput, Render, Role,
    StatefulInteractiveElement, Styled, StyledText, Subscription, SystemMenuType, UnderlineStyle,
    Window, anchored, canvas, deferred, div, prelude::FluentBuilder, px,
};
use gpui_component::menu::{PopupMenu, PopupMenuItem};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Platform {
    Mac,
    Linux,
}

impl Platform {
    /// The running platform. `DLE_STUDIO_INWINDOW_MENU=linux` lays the menus out as on Linux,
    /// for testing on macOS.
    pub fn current() -> Self {
        let linux = std::env::var("DLE_STUDIO_INWINDOW_MENU").is_ok_and(|v| v == "linux");
        if cfg!(target_os = "macos") && !linux {
            Platform::Mac
        } else {
            Platform::Linux
        }
    }
}

pub enum Entry {
    Item(&'static str, Box<dyn Action>),
    Submenu(&'static str, Vec<Entry>),
    Separator,
    Services,
}

pub struct Section {
    pub name: &'static str,
    pub entries: Vec<Entry>,
}

fn item(label: &'static str, action: impl Action) -> Entry {
    Entry::Item(label, Box::new(action))
}

fn section(name: &'static str, entries: Vec<Entry>) -> Section {
    Section { name, entries }
}

/// The menu bar for a platform, in order.
pub fn menus(platform: Platform) -> Vec<Section> {
    use Entry::Separator;
    let mac = platform == Platform::Mac;
    let mut bar = Vec::new();
    if mac {
        bar.push(section(
            "Drawing Studio",
            vec![
                Entry::Services,
                Separator,
                item("Hide Drawing Studio", HideStudio),
                item("Hide Others", HideOtherApps),
                item("Show All", ShowAllApps),
                Separator,
                item("Quit Drawing Studio", QuitStudio),
            ],
        ));
    }
    let mut file = vec![
        item("Record Drawing…", Record),
        item("Save Drawing", SaveDrawing),
        Separator,
        item("Print Exercise Card…", PrintExercise),
        item("Print Lesson Packet…", PrintLessonPacket),
        item("Print Warm-up Drill Sheet…", PrintDrillSheet),
        item("Back Up or Restore Sketchbook…", SketchbookArchives),
        Separator,
        item("Close Window", CloseWindow),
    ];
    if !mac {
        file.extend([Separator, item("Quit", QuitStudio)]);
    }
    bar.push(section("File", file));
    let mut view = vec![
        item("Display Settings…", DisplayControls),
        Separator,
        item("Larger Text", LargerText),
        item("Smaller Text", SmallerText),
        item("Default Text Size", DefaultText),
        Separator,
        item("Reference View", ReferenceView),
        item("Across the Desk", AcrossDesk),
        item("Technique Library", TechniqueLibrary),
        Separator,
        item("Scroll Up a Page", ScrollPageUp),
        item("Scroll Down a Page", ScrollPageDown),
        Separator,
        // A step's demonstration: its Space and arrow keys work while it has focus, so they
        // sit apart from the Lesson menu's.
        Entry::Submenu(
            "Demonstration",
            vec![
                item("Go to Demonstration", FocusDemonstration),
                item("Play or Pause", DemoPlayPause),
                item("Previous Stroke", DemoPreviousStroke),
                item("Next Stroke", DemoNextStroke),
                item("Scrub Back", DemoBack),
                item("Scrub Forward", DemoForward),
                item("Go to Start", DemoStart),
                item("Go to End", DemoEnd),
                item("Faster", DemoFaster),
                item("Slower", DemoSlower),
            ],
        ),
    ];
    // macOS appends its own Enter Full Screen item (fn-F) to a menu named View, with a title
    // that follows the window; Control-Command-F still reaches `ToggleFullScreen` there.
    view.push(Separator);
    if !mac {
        view.push(item("Full Screen", ToggleFullScreen));
    }
    bar.push(section("View", view));
    bar.push(section(
        "Go",
        vec![
            item("Desk", ShowDesk),
            item("Easel", ShowEasel),
            item("Sketchbook Room", ShowFlatFile),
            item("Bench", ShowBench),
            item("Room Above on the Rail", RailPrevious),
            item("Room Below on the Rail", RailNext),
            Separator,
            item("All Lessons", AllLessons),
            item("Sketchbook", OpenSketchbook),
            item("Portfolio", OpenPortfolio),
            item("Skill Evidence", OpenEvidence),
            Separator,
            item("Back", Dismiss),
            item("Next Control", FocusNext),
            item("Previous Control", FocusPrevious),
        ],
    ));
    bar.push(section(
        "Lesson",
        vec![
            item("Previous Step", PreviousStage),
            item("Next Step", NextStage),
            item("Previous Stage of Example", PreviousExampleStage),
            item("Next Stage of Example", NextExampleStage),
            Separator,
            item("Hide or Show Example", ToggleExample),
            item("Zoom Example In", ZoomIn),
            item("Zoom Example Out", ZoomOut),
            Separator,
            item("Lessons Using This Skill", UseThisSkill),
            item("Measure a Proportion…", ComparisonGuides),
            item("Review This Drawing…", ReviewDrawing),
            item("Terrain Profile or Tile Preview…", LessonTool),
            Separator,
            item("Hide or Show Studio Clock", ToggleClock),
            item("Pause or Resume Studio Clock", PauseClock),
            item("Add a Minute to Studio Clock", ExtendClock),
        ],
    ));
    const PREREQUISITES: [&str; 9] = [
        "Prerequisite 1",
        "Prerequisite 2",
        "Prerequisite 3",
        "Prerequisite 4",
        "Prerequisite 5",
        "Prerequisite 6",
        "Prerequisite 7",
        "Prerequisite 8",
        "Prerequisite 9",
    ];
    bar.push(section(
        "Catalog",
        vec![
            item("Previous Lesson", SelectPrevious),
            item("Next Lesson", SelectNext),
            item("Open Lesson", OpenLesson),
            item("Independent Prompt", IndependentPrompt),
            item("Worked Example", WorkedExample),
            Entry::Submenu(
                "Follow Prerequisite",
                (0..9)
                    .map(|n| item(PREREQUISITES[n], FollowPrerequisite(n)))
                    .collect(),
            ),
            item("Previous Selection", PreviousSelection),
        ],
    ));
    bar.push(section(
        "Tools",
        vec![
            Entry::Submenu(
                "Move Cursor",
                vec![
                    item("Left", MoveCursor(-1, 0)),
                    item("Right", MoveCursor(1, 0)),
                    item("Up", MoveCursor(0, -1)),
                    item("Down", MoveCursor(0, 1)),
                    item("Four steps left", MoveCursor(-4, 0)),
                    item("Four steps right", MoveCursor(4, 0)),
                    item("Four steps up", MoveCursor(0, -4)),
                    item("Four steps down", MoveCursor(0, 4)),
                ],
            ),
            item("Mark Point", MarkPoint),
            item("Undo Mark", UndoMark),
            item("Check", CheckWork),
            Entry::Submenu(
                "Predict",
                vec![
                    item("AC Is Shorter", Predict(0)),
                    item("About Equal", Predict(1)),
                    item("AC Is Longer", Predict(2)),
                ],
            ),
            item("Repeat Unaided", RepeatUnaided),
            item("Change Zoom", ToggleZoom),
            item("Next Light Table View", CycleComparison),
            item("Start Again", StartAgain),
            Separator,
            item("West–East Example Path", WestEast),
            item("Copy Recorded Profiles", CopyProfiles),
        ],
    ));
    bar.push(section(
        "Practice",
        vec![
            item("Follow-along Warm-up", FollowAlong),
            item("Show Another Choice", NextChoice),
            item("Open Suggestion", OpenSuggested),
            item("Open Project", OpenProject),
            item("Open Earlier Study", OpenEarlierStudy),
            item("Try a Delayed Revisit", DelayedRevisit),
            item("Open Original Study", OpenOriginalStudy),
        ],
    ));
    if mac {
        bar.push(section("Window", vec![item("Minimize", MinimizeWindow)]));
    }
    bar.push(section(
        "Help",
        vec![
            item("Drawing Help", DrawingHelp),
            item("Keyboard Shortcuts", KeyboardShortcuts),
            item("Reading View", ReadingView),
            item("Show Keycaps", ShowKeycaps),
        ],
    ));
    bar
}

/// The rows of the keymap bound to `action`, in table order.
#[cfg(test)]
fn bindings_for(action: &dyn Action) -> Vec<Shortcut> {
    shortcuts()
        .into_iter()
        .filter(|s| s.binding.action().partial_eq(action))
        .collect()
}

/// Which of an action's bindings its menu item shows on a platform. macOS shows the Command
/// variant and Linux the Control one; otherwise the first row in the table wins.
fn pick(rows: &[Shortcut], platform: Platform) -> Option<usize> {
    let modified = |keys: &str| match platform {
        Platform::Mac => keys.contains("cmd-") || keys.starts_with("secondary-"),
        Platform::Linux => {
            !keys.contains("cmd-") && (keys.starts_with("ctrl-") || keys.starts_with("secondary-"))
        }
    };
    let foreign = |keys: &str| match platform {
        Platform::Mac => keys.starts_with("ctrl-") || keys == "f11",
        Platform::Linux => keys.contains("cmd-"),
    };
    rows.iter()
        .position(|s| modified(s.keys))
        .or_else(|| rows.iter().position(|s| !foreign(s.keys)))
}

/// The shortcut a menu item shows, as written in the keymap.
fn chosen(action: &dyn Action, platform: Platform, table: &[Shortcut]) -> Option<Shortcut> {
    let rows: Vec<_> = table
        .iter()
        .filter(|row| row.binding.action().partial_eq(action))
        .cloned()
        .collect();
    pick(&rows, platform).map(|i| rows[i].clone())
}

#[cfg(test)]
pub fn shortcut_for(action: &dyn Action, platform: Platform) -> Option<&'static str> {
    chosen(action, platform, &shortcuts()).map(|s| s.keys)
}

pub(crate) fn live_label(action: &dyn Action, table: &[Shortcut]) -> Option<String> {
    let platform = Platform::current();
    chosen(action, platform, table).map(|row| spoken(row.keys, platform))
}

fn display_rows(platform: Platform, table: &[Shortcut]) -> Vec<Shortcut> {
    let mut out = Vec::new();
    visit(&menus(platform), &mut |_, _, action| {
        if let Some(row) = chosen(action, platform, table) {
            out.push(row);
        }
    });
    out
}

fn display_bindings(platform: Platform, table: &[Shortcut]) -> Vec<gpui::KeyBinding> {
    display_rows(platform, table)
        .into_iter()
        .map(|s| s.binding)
        .collect()
}

/// The bindings the native macOS menu reads. GPUI hands `enter` and `tab` to AppKit as the
/// literal words, which the menu shows as "ENTER" and "TAB"; the return and tab glyphs show as
/// ↩ and ⇥. This keymap only labels the menu: the studio handles Enter and Tab before AppKit
/// looks at a menu's key equivalents.
fn native_bindings(platform: Platform, table: &[Shortcut], cx: &App) -> Vec<gpui::KeyBinding> {
    display_rows(platform, table)
        .into_iter()
        .map(|s| {
            let glyph = [("enter", "↩"), ("tab", "⇥")]
                .into_iter()
                .find_map(|(key, glyph)| s.keys.strip_suffix(key).map(|m| format!("{m}{glyph}")));
            match glyph {
                Some(keys) => gpui::KeyBinding::load(
                    &keys,
                    s.binding.action().boxed_clone(),
                    None,
                    false,
                    None,
                    cx,
                )
                .unwrap_or(s.binding),
                None => s.binding,
            }
        })
        .collect()
}

/// Call `f(menu, label, action)` for every action item; a submenu item's menu reads
/// `Catalog › Follow Prerequisite`.
pub fn visit(bar: &[Section], f: &mut impl FnMut(&str, &'static str, &dyn Action)) {
    fn walk(menu: &str, entries: &[Entry], f: &mut impl FnMut(&str, &'static str, &dyn Action)) {
        for entry in entries {
            match entry {
                Entry::Item(label, action) => f(menu, label, action.as_ref()),
                Entry::Submenu(name, entries) => walk(&format!("{menu} › {name}"), entries, f),
                Entry::Separator | Entry::Services => {}
            }
        }
    }
    for section in bar {
        walk(section.name, &section.entries, f);
    }
}

fn gpui_items(entries: Vec<Entry>) -> Vec<MenuItem> {
    entries
        .into_iter()
        .map(|entry| match entry {
            Entry::Item(label, action) => MenuItem::Action {
                name: label.into(),
                action,
                os_action: None,
                checked: false,
                disabled: false,
            },
            Entry::Submenu(name, entries) => MenuItem::submenu(Menu {
                name: name.into(),
                items: gpui_items(entries),
                disabled: false,
            }),
            Entry::Separator => MenuItem::separator(),
            Entry::Services => MenuItem::os_submenu("Services", SystemMenuType::Services),
        })
        .collect()
}

/// Whether the main window shows the in-window menu bar.
pub fn in_window() -> bool {
    cfg!(not(target_os = "macos")) || std::env::var_os("DLE_STUDIO_INWINDOW_MENU").is_some()
}

/// Install the menu bar and the handlers for the window and application commands. Call after
/// `keymap::bind`.
pub fn refresh(cx: &mut App) {
    let table = configured(cx);
    let platform = Platform::current();
    let bar = || -> Vec<Menu> {
        menus(platform)
            .into_iter()
            .map(|s| Menu {
                name: s.name.into(),
                items: gpui_items(s.entries),
                disabled: false,
            })
            .collect()
    };
    // The native menu shows the first binding it finds for an action, so build it against a
    // keymap that holds only the binding each item should show, then restore the real one.
    let keymap = cx.key_bindings();
    let live = keymap.replace(Keymap::new(native_bindings(platform, &table, cx)));
    cx.set_menus(bar());
    keymap.replace(live);
    if in_window() {
        // The in-window menu shows the highest-precedence binding, which is the latest added.
        cx.bind_keys(display_bindings(platform, &table));
    }
}

pub fn install(cx: &mut App) {
    refresh(cx);
    cx.on_action(|_: &CloseWindow, cx| {
        front_window(cx, |window| window.remove_window());
    });
    cx.on_action(|_: &ToggleFullScreen, cx| {
        front_window(cx, |window| window.toggle_fullscreen());
    });
    cx.on_action(|_: &MinimizeWindow, cx| {
        front_window(cx, |window| window.minimize_window());
    });
    cx.on_action(|_: &HideStudio, cx| cx.hide());
    cx.on_action(|_: &HideOtherApps, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAllApps, cx| cx.unhide_other_apps());
    cx.on_action(|_: &KeyboardShortcuts, cx| {
        if let Err(error) = open_keyboard_help(cx) {
            eprintln!("Could not open the keyboard shortcuts page: {error:#}");
        }
    });
}

/// Act on the window in front. A key dispatch still holds that window, so wait until it ends.
fn front_window(cx: &mut App, f: impl FnOnce(&mut Window) + 'static) {
    let Some(handle) = in_front(cx.active_window(), cx.window_stack()) else {
        return;
    };
    cx.defer(move |cx| {
        let _ = handle.update(cx, |_, window, _| f(window));
    });
}

/// The window a window command acts on: the active window, or else the frontmost in the
/// platform's window order (macOS reports it while another application is active). With
/// neither, no window: the first window opened is the studio's main window, and a stray
/// Close Window must not close it.
fn in_front<W>(active: Option<W>, stack: Option<Vec<W>>) -> Option<W> {
    active.or_else(|| stack.and_then(|stack| stack.into_iter().next()))
}

/// A shortcut written for people: `⌘=` on macOS, `Ctrl+=` on Linux.
pub fn spoken(keys: &str, platform: Platform) -> String {
    let (modifiers, key) = if keys == "-" {
        ("", "-")
    } else if let Some(prefix) = keys.strip_suffix("--") {
        (prefix, "-")
    } else {
        keys.rsplit_once('-').unwrap_or(("", keys))
    };
    let mac = platform == Platform::Mac;
    let mut out = String::new();
    for (name, glyph, word) in [
        ("ctrl", "⌃", "Ctrl+"),
        ("alt", "⌥", "Alt+"),
        ("shift", "⇧", "Shift+"),
        ("cmd", "⌘", "Super+"),
        ("secondary", "⌘", "Ctrl+"),
    ] {
        if modifiers.split('-').any(|m| m == name) {
            out.push_str(if mac { glyph } else { word });
        }
    }
    let named = match key {
        "left" => Some(("←", "Left")),
        "right" => Some(("→", "Right")),
        "up" => Some(("↑", "Up")),
        "down" => Some(("↓", "Down")),
        "enter" => Some(("↩", "Enter")),
        "escape" => Some(("⎋", "Esc")),
        "tab" => Some(("⇥", "Tab")),
        "backspace" => Some(("⌫", "Backspace")),
        "space" => Some(("Space", "Space")),
        "pageup" => Some(("Page Up", "Page Up")),
        "pagedown" => Some(("Page Down", "Page Down")),
        "home" => Some(("↖", "Home")),
        "end" => Some(("↘", "End")),
        _ => None,
    };
    match named {
        Some((glyph, word)) => out.push_str(if mac { glyph } else { word }),
        None => out.push_str(&key.to_uppercase()),
    }
    out
}

/// Every menu item with the shortcut it shows: (menu, item, shortcut keys, action name).
fn rows_from(
    platform: Platform,
    table: &[Shortcut],
) -> Vec<(String, &'static str, Option<&'static str>, &'static str)> {
    let mut out = Vec::new();
    visit(&menus(platform), &mut |menu, label, action| {
        out.push((
            menu.to_string(),
            label,
            chosen(action, platform, table).map(|row| row.keys),
            action.name(),
        ));
    });
    out
}

#[cfg(test)]
fn rows(platform: Platform) -> Vec<(String, &'static str, Option<&'static str>, &'static str)> {
    rows_from(platform, &shortcuts())
}

/// Help > Keyboard Shortcuts: the menus and their shortcuts as a local page in the browser.
fn open_keyboard_help(cx: &mut App) -> anyhow::Result<()> {
    use std::io::Write;
    let mut file = tempfile::Builder::new()
        .prefix("drawing-studio-shortcuts-")
        .suffix(".html")
        .tempfile()?;
    file.write_all(keyboard_help(Platform::current(), &configured(cx)).as_bytes())?;
    file.flush()?;
    let (_, path) = file.keep()?;
    let url = url::Url::from_file_path(&path)
        .map_err(|_| anyhow::anyhow!("Could not create a local URL for {}", path.display()))?;
    cx.open_url(url.as_str());
    Ok(())
}

/// The keyboard shortcuts page: every menu, its items and their shortcuts.
fn keyboard_help(platform: Platform, table: &[Shortcut]) -> String {
    use crate::printing::{document, escape_html};
    let mut body = String::from(
        "<h1>Keyboard shortcuts</h1><p>Every studio command is in the menu bar. A letter acts in the place named by its menu: the same letter can mean one thing in the catalog and another on the desk.</p>",
    );
    if platform == Platform::Linux {
        body.push_str("<p>The menu bar is at the top of the studio window. F10 opens the first menu, and Alt with the underlined letter of a menu's name opens that menu. Up and Down move through a menu, Left and Right move to the next menu, Enter chooses the highlighted command and Escape closes the menu.</p>");
    }
    let mut current = String::new();
    for (menu, label, keys, _) in rows_from(platform, table) {
        if menu != current {
            if !current.is_empty() {
                body.push_str("</tbody></table>");
            }
            body.push_str(&format!("<h2>{}</h2><table><tbody>", escape_html(&menu)));
            current = menu;
        }
        body.push_str(&format!(
            "<tr><td>{}</td><td>{}</td></tr>",
            escape_html(label),
            escape_html(&keys.map(|k| spoken(k, platform)).unwrap_or_default())
        ));
    }
    body.push_str("</tbody></table>");
    document("Keyboard shortcuts", &body)
}

/// The letter that opens a menu with Alt on the in-window bar: the first letter of its name.
pub fn mnemonic(name: &str) -> char {
    name.chars()
        .next()
        .map(|c| c.to_ascii_lowercase())
        .unwrap_or_default()
}

/// The menu bar inside the main window, for Linux, which has no native one.
///
/// gpui-component's `AppMenuBar` can be opened only with the pointer, so the studio keeps its
/// own bar and reuses gpui-component's popup menus, which already move with Up and Down, run
/// an item with Enter, close with Escape and enter a submenu with Right. The bar adds the keys
/// that open a menu and move between menus (see [`crate::keymap`]).
pub struct MenuBar {
    platform: Platform,
    names: Vec<&'static str>,
    /// The menu that is open, by its place in the bar.
    open: Option<usize>,
    popup: Option<Entity<PopupMenu>>,
    /// What had focus before the first menu opened. Items run there, and focus returns there.
    origin: Option<FocusHandle>,
    /// Alt is held, so each menu's letter is underlined.
    alt: bool,
    _dismiss: Option<Subscription>,
}

impl MenuBar {
    pub fn new(cx: &mut App) -> Entity<Self> {
        let platform = Platform::current();
        cx.new(|_| Self {
            platform,
            names: menus(platform).iter().map(|s| s.name).collect(),
            open: None,
            popup: None,
            origin: None,
            alt: false,
            _dismiss: None,
        })
    }

    /// F10: open the first menu, or close the open one.
    fn toggle_first(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open.is_some() {
            self.show(None, window, cx);
        } else {
            self.show_from_keys(0, window, cx);
        }
    }

    /// Alt with a letter: open the menu whose name starts with it.
    fn open_letter(&mut self, letter: char, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(ix) = self.names.iter().position(|name| mnemonic(name) == letter) {
            self.show_from_keys(ix, window, cx);
        }
    }

    /// Left and Right: open the neighbouring menu, wrapping at either end.
    fn step(&mut self, by: isize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = self.open else {
            return;
        };
        let count = self.names.len() as isize;
        let next = (open as isize + by).rem_euclid(count) as usize;
        self.show_from_keys(next, window, cx);
    }

    /// Open menu `ix` from the keyboard with its first item highlighted, as a Linux desktop
    /// does, so Enter runs it and assistive technology announces it.
    fn show_from_keys(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.show(Some(ix), window, cx);
        if let Some(popup) = &self.popup {
            highlight_first_when_shown(popup.read(cx).focus_handle(cx), FIRST_ITEM_FRAMES, window);
        }
    }

    /// A pointer or assistive technology pressed menu `ix`'s title.
    fn toggle(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let target = if self.open == Some(ix) {
            None
        } else {
            Some(ix)
        };
        self.show(target, window, cx);
    }

    /// Open menu `ix`, or with `None` close the open menu and give focus back to where it was.
    fn show(&mut self, ix: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        if self.open.is_none() && ix.is_some() {
            self.origin = window.focused(cx);
        }
        // Dropping the subscription first keeps the old menu's dismissal from closing the bar.
        self._dismiss = None;
        self.popup = None;
        self.open = ix;
        match ix {
            Some(ix) => {
                let popup = self.build(ix, window, cx);
                popup.read(cx).focus_handle(cx).focus(window, cx);
                self._dismiss = Some(cx.subscribe_in(&popup, window, Self::dismissed));
                self.popup = Some(popup);
            }
            None => {
                if let Some(origin) = self.origin.take() {
                    origin.focus(window, cx);
                }
            }
        }
        cx.notify();
    }

    /// The open menu closed itself: Escape, a chosen item, or a click outside. It has already
    /// given focus back to the origin, and a chosen item has run there.
    fn dismissed(
        &mut self,
        _: &Entity<PopupMenu>,
        _: &DismissEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self._dismiss = None;
        self.popup = None;
        self.open = None;
        self.origin = None;
        cx.notify();
    }

    fn build(&self, ix: usize, window: &mut Window, cx: &mut Context<Self>) -> Entity<PopupMenu> {
        let section = menus(self.platform).into_iter().nth(ix);
        let (name, entries) = section.map_or(("", Vec::new()), |s| (s.name, s.entries));
        let origin = self.origin.clone();
        let platform = self.platform;
        PopupMenu::build(window, cx, move |menu, window, cx| {
            let menu = menu.accessibility_label(name);
            let menu = match origin {
                Some(origin) => menu.action_context(origin),
                None => menu,
            };
            popup_items(menu, entries, platform, window, cx)
        })
    }

    fn trigger(
        &self,
        ix: usize,
        name: &'static str,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let open = self.open == Some(ix);
        let letter = mnemonic(name).to_ascii_uppercase();
        let label = StyledText::new(name).when(self.alt || self.open.is_some(), |text| {
            // The menu's letter, underlined while Alt is held or a menu is open.
            let first = name.chars().next().map_or(0, char::len_utf8);
            text.with_highlights([(
                0..first,
                HighlightStyle {
                    underline: Some(UnderlineStyle {
                        thickness: px(1.),
                        color: None,
                        wavy: false,
                    }),
                    ..Default::default()
                },
            )])
        });
        div()
            .id(("menu", ix))
            .flex_none()
            .relative()
            .child(
                div()
                    .id(("menu-title", ix))
                    .role(Role::MenuItem)
                    .aria_label(accessible_name(name))
                    .aria_expanded(open)
                    .aria_keyshortcuts(format!("Alt+{letter}"))
                    .px(if compact {
                        crate::theme::GAP_TIGHT
                    } else {
                        crate::theme::MENU_TITLE_PAD_X
                    })
                    .py(crate::theme::MENU_TITLE_PAD_Y)
                    .rounded(crate::theme::RADIUS_CONTROL)
                    .text_sm()
                    .cursor_pointer()
                    .text_color(rgb(crate::theme::TEXT))
                    // The open menu's title takes the studio's selected fill.
                    .when_else(
                        open,
                        |title| title.studio_selected(),
                        |title| title.hover(|el| el.bg(rgb(crate::theme::HOVER_CONTROL))),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, window, cx| {
                            // Keep the press from reaching the window behind the bar.
                            window.prevent_default();
                            cx.stop_propagation();
                            this.toggle(ix, window, cx);
                        }),
                    )
                    // Assistive technology presses the title without the pointer.
                    .on_a11y_action(gpui::AccessibleAction::Click, {
                        let bar = cx.entity().downgrade();
                        move |_, window, cx| {
                            crate::player::accessibility::activate_for_accessibility(window, cx);
                            let _ = bar.update(cx, |this, cx| this.toggle(ix, window, cx));
                        }
                    })
                    .child(label),
            )
            .on_hover(cx.listener(move |this, hovered: &bool, window, cx| {
                // While a menu is open, pointing at another title opens that menu instead.
                if *hovered && this.open.is_some() && this.open != Some(ix) {
                    this.show(Some(ix), window, cx);
                }
            }))
            .when_some(self.popup.clone().filter(|_| open), |el, popup| {
                el.child(deferred(
                    anchored()
                        .anchor(gpui::Anchor::TopLeft)
                        .snap_to_window_with_margin(px(8.))
                        .child(div().occlude().top_1().child(popup)),
                ))
            })
    }
}

/// How many frames a newly opened menu may take to appear before its first item is highlighted.
const FIRST_ITEM_FRAMES: u8 = 4;

/// Highlight the first item of the menu that `menu` focuses, once a frame shows the menu.
///
/// gpui-component's menu highlights its first item on Down when none is highlighted, and offers
/// no other way, so this sends it Down. The action is sent to the focused element as the last
/// drawn frame placed it, so it waits until a frame shows the menu, and does nothing if focus
/// has left the menu meanwhile.
fn highlight_first_when_shown(menu: FocusHandle, frames: u8, window: &mut Window) {
    window.on_next_frame(move |window, cx| {
        if !menu.is_focused(window) {
            return;
        }
        if !menu.is_rendered(window) {
            if frames > 0 {
                window.refresh();
                highlight_first_when_shown(menu, frames - 1, window);
            }
            return;
        }
        window.dispatch_action(Box::new(gpui_base::actions::SelectDown), cx);
    });
}

/// `menu` with `entries` as its items. A submenu builds its own items once, when it is made.
fn popup_items(
    menu: PopupMenu,
    entries: Vec<Entry>,
    platform: Platform,
    window: &mut Window,
    cx: &mut Context<PopupMenu>,
) -> PopupMenu {
    let width = (window.rem_size() * crate::theme::MENU_READING_WIDTH.0)
        .min(window.viewport_size().width - px(16.));
    let table = configured(cx);
    entries
        .into_iter()
        .fold(menu.min_w(width), |menu, entry| match entry {
            Entry::Item(label, action) => {
                let shortcut =
                    chosen(action.as_ref(), platform, &table).map(|row| spoken(row.keys, platform));
                let item = PopupMenuItem::element(move |_, _| {
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(crate::theme::GAP_SECTION)
                        .child(div().min_w_0().child(label))
                        .when_some(shortcut.clone(), |row, key| {
                            row.child(crate::theme::mono(div()).flex_none().text_sm().child(key))
                        })
                })
                .accessibility_label(label)
                .action(action);
                menu.item(item)
            }
            Entry::Submenu(name, entries) => {
                let entries = std::cell::RefCell::new(Some(entries));
                menu.submenu(name, window, cx, move |menu, window, cx| {
                    let entries = entries.borrow_mut().take().unwrap_or_default();
                    popup_items(menu, entries, platform, window, cx)
                })
            }
            Entry::Separator => menu.separator(),
            // The Services menu belongs to the native macOS bar.
            Entry::Services => menu,
        })
}

impl Render for MenuBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let compact = window.viewport_size().width < window.rem_size() * 32.;
        let names = self.names.clone();
        div()
            .id("menu-bar")
            .role(Role::MenuBar)
            .aria_label(accessible_name("Menu bar"))
            .key_context(MENU_BAR)
            .on_action(cx.listener(|this, _: &PreviousMenu, window, cx| this.step(-1, window, cx)))
            .on_action(cx.listener(|this, _: &NextMenu, window, cx| this.step(1, window, cx)))
            .w_full()
            .flex()
            .flex_wrap()
            .items_center()
            .when(!compact, |bar| bar.gap(crate::theme::GAP_TIGHT))
            .children({
                let titles: Vec<_> = names
                    .into_iter()
                    .enumerate()
                    .map(|(ix, name)| self.trigger(ix, name, compact, cx))
                    .collect();
                titles
            })
    }
}

/// Makes a file held over the window count as pointer input. GPUI turns an OS file drag
/// into mouse moves but leaves the input modality as it was, and while the last input was a
/// key no element counts as hovered: a learner who saved or opened the sketchbook by keyboard
/// could drop a photo and see nothing happen. The first move of the drag is replayed as an
/// ordinary mouse move, which switches the modality, so `on_drop` and the drop area's
/// highlight answer wherever the file is released.
fn file_drags_count_as_pointer() -> impl IntoElement {
    canvas(
        |_, _, _| {},
        |_, _, window, _| {
            window.on_mouse_event(|event: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble
                    && event.pressed_button == Some(MouseButton::Left)
                    && cx.has_active_drag()
                    && window.last_input_was_keyboard()
                {
                    let event = event.clone();
                    window.defer(cx, move |window, cx| {
                        window.dispatch_event(PlatformInput::MouseMove(event), cx);
                    });
                }
            });
        },
    )
    .absolute()
    .size_full()
}

/// The main window's content with the in-window menu bar above it.
pub struct Shell {
    bar: Option<Entity<MenuBar>>,
    studio: AnyView,
}

impl Shell {
    pub fn new(studio: AnyView, cx: &mut App) -> Self {
        let bar = in_window().then(|| MenuBar::new(cx));
        Self { bar, studio }
    }
}

impl Render for Shell {
    fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
            .id("menu-shell")
            .key_context(MENU_SHELL)
            .on_action(cx.listener(|this, _: &OpenMenuBar, window, cx| {
                if let Some(bar) = &this.bar {
                    bar.update(cx, |bar, cx| bar.toggle_first(window, cx));
                }
            }))
            .on_action(cx.listener(|this, letter: &OpenMenu, window, cx| {
                if let Some(bar) = &this.bar {
                    bar.update(cx, |bar, cx| bar.open_letter(letter.0, window, cx));
                }
            }))
            .on_modifiers_changed(cx.listener(
                |this, event: &gpui::ModifiersChangedEvent, _, cx| {
                    if let Some(bar) = &this.bar {
                        bar.update(cx, |bar, cx| {
                            if bar.alt != event.modifiers.alt {
                                bar.alt = event.modifiers.alt;
                                cx.notify();
                            }
                        });
                    }
                },
            ))
            .size_full()
            .flex()
            .flex_col()
            .when_some(self.bar.clone(), |el, bar| {
                el.child(
                    div()
                        .flex_none()
                        .min_h(px(34.))
                        .px(crate::theme::SMALL_CONTROL_PAD_X)
                        .py(crate::theme::SMALL_CONTROL_PAD_Y)
                        .bg(rgb(crate::theme::SURFACE))
                        .border_b_1()
                        .border_color(rgb(crate::theme::BORDER))
                        .child(bar),
                )
            })
            .child(div().flex_1().min_h_0().child(self.studio.clone()))
            .child(file_drags_count_as_pointer())
    }
}

#[cfg(test)]
const PREAMBLE: &str = "# Menu bar

<!-- Generated from crates/studio/src/menus.rs. Regenerate with:
     UPDATE_MENU_TABLE=1 cargo test --locked --offline -p drawing-studio menu_table -->

Every named action in `crates/studio/src/keymap.rs` appears in exactly one menu, with the shortcut shown below. macOS uses the native menu bar; Linux shows the same menus in a bar inside the main window (the studio's `MenuBar`, with gpui-component's popup menus). The two differ only where the platforms' conventions do: macOS has the application menu (Hide, Quit) and a Window menu, and full screen is Control–Command–F; on Linux, Quit ends the File menu and full screen is F11.

A menu item shows one shortcut. Some letters mean different things in places that never coincide: E opens skill evidence on the desk, a worked example in the catalog and an earlier study among practice choices; P opens the portfolio, the first prerequisite and a project; C reviews the drawing on the lesson and copies terrain profiles. Each of those actions is its own item, and the menus follow the key contexts (Go, Lesson, Catalog, Tools, Practice), so a shared letter appears once per menu and never twice in one menu. Choosing an item acts on the window in front; items whose window is not in front are disabled on macOS.

The in-window bar works without a pointer, as menu bars do on Linux desktops. F10 opens the first menu with its first item highlighted, and F10 again closes it. Alt with a menu's first letter opens that menu; the letters are underlined while Alt is held or a menu is open (on the Linux layout: File, View, Go, Lesson, Catalog, Tools, Practice, Help; the macOS test layout adds Drawing Studio and Window). Up and Down move through the items and wrap at either end, Right enters a submenu and Left leaves it, and from an item without a submenu Left and Right open the neighbouring menu. Enter runs the highlighted item where focus was before the menu opened; Escape closes the menu and gives focus back there. The bar is a named menu bar for assistive technology, each title a named menu item that reports whether it is open and its Alt shortcut, and each open menu a named menu. These keys work the bar itself, so no menu lists them; `qa/KEYBOARD_ACTIONS.md` does.

On December 4, 2026 the Linux x86-64 Wayland check opened File with F10 and activated its first item with Enter to reach Record your drawing. Alt+C and Alt+T opened the Catalog and Tools menus with their Linux shortcuts. File was also inspected in dim and high contrast. To repeat the first-item regression check, run the Wayland smoke command in the README with the inputs `f10 wait enter wait 'expect=Record your drawing'`. It exits with an error and captures the rendered frame if Enter fails to open the record form.

";

/// The Markdown checked in as `qa/MENUS.md`.
#[cfg(test)]
pub fn menu_table() -> String {
    let mut out = String::from(PREAMBLE);
    for (platform, title) in [(Platform::Mac, "macOS"), (Platform::Linux, "Linux")] {
        out.push_str(&format!(
            "## {title}\n\n| Menu | Item | Shortcut | Keys | Action |\n| --- | --- | --- | --- | --- |\n"
        ));
        for (menu, label, keys, action) in rows(platform) {
            out.push_str(&format!(
                "| {menu} | {label} | {} | {} | `{action}` |\n",
                keys.map(|k| spoken(k, platform)).unwrap_or_default(),
                keys.map(|k| format!("`{k}`")).unwrap_or_default(),
            ));
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    const MAC_ONLY: [&str; 4] = [
        "studio::HideStudio",
        "studio::HideOtherApps",
        "studio::ShowAllApps",
        "studio::MinimizeWindow",
    ];
    /// macOS supplies View > Enter Full Screen itself.
    const LINUX_ONLY: [&str; 1] = ["studio::ToggleFullScreen"];

    fn items(platform: Platform) -> Vec<(String, &'static str, Box<dyn Action>)> {
        let mut out = Vec::new();
        visit(&menus(platform), &mut |menu, label, action| {
            out.push((menu.to_string(), label, action.boxed_clone()))
        });
        out
    }

    #[test]
    fn every_named_action_appears_in_exactly_one_menu_with_its_shortcut() {
        for platform in [Platform::Mac, Platform::Linux] {
            let items = items(platform);
            for s in shortcuts() {
                let action = s.binding.action();
                let homes: Vec<_> = items
                    .iter()
                    .filter(|(_, _, a)| a.partial_eq(action))
                    .map(|(menu, label, _)| format!("{menu} > {label}"))
                    .collect();
                if MENU_BAR_KEYS.contains(&action.name()) {
                    assert!(homes.is_empty(), "{} works the menu bar", action.name());
                    continue;
                }
                let absent = match platform {
                    Platform::Mac => LINUX_ONLY.as_slice(),
                    Platform::Linux => MAC_ONLY.as_slice(),
                };
                if absent.contains(&action.name()) {
                    assert!(
                        homes.is_empty(),
                        "{} is not in the {platform:?} menus: {homes:?}",
                        action.name()
                    );
                    continue;
                }
                assert_eq!(
                    homes.len(),
                    1,
                    "{:?} {} ({}) is in {homes:?}",
                    platform,
                    action.name(),
                    s.keys
                );
                let shown = shortcut_for(action, platform)
                    .unwrap_or_else(|| panic!("{} shows no shortcut", action.name()));
                assert!(
                    bindings_for(action).iter().any(|b| b.keys == shown),
                    "{} shows {shown}",
                    action.name()
                );
            }
            // No item is listed twice.
            for (i, (_, label, a)) in items.iter().enumerate() {
                assert!(
                    !items[i + 1..]
                        .iter()
                        .any(|(_, _, b)| b.partial_eq(a.as_ref())),
                    "{label} is listed twice"
                );
            }
        }
    }

    #[test]
    fn menu_only_commands_are_present() {
        for platform in [Platform::Mac, Platform::Linux] {
            let names: BTreeSet<_> = rows(platform).into_iter().map(|r| r.3).collect();
            for name in [
                "studio::SketchbookArchives",
                "studio::PrintExercise",
                "studio::PrintDrillSheet",
                "studio::DisplayControls",
                "studio::KeyboardShortcuts",
                "studio::ReadingView",
                "studio::CloseWindow",
                "studio::QuitStudio",
            ] {
                assert!(names.contains(name), "{platform:?} has no {name}");
            }
        }
        let linux: BTreeSet<_> = rows(Platform::Linux).into_iter().map(|r| r.3).collect();
        assert!(linux.contains("studio::ToggleFullScreen"));
    }

    #[test]
    fn no_menu_shows_a_shortcut_twice() {
        for platform in [Platform::Mac, Platform::Linux] {
            for section in menus(platform) {
                let mut seen = BTreeSet::new();
                visit(
                    std::slice::from_ref(&section),
                    &mut |menu, label, action| {
                        if let Some(keys) = shortcut_for(action, platform) {
                            assert!(
                                seen.insert(keys),
                                "{platform:?} {menu} shows {keys} twice ({label})"
                            );
                        }
                    },
                );
            }
        }
    }

    #[test]
    fn quit_close_and_full_screen_follow_each_platform() {
        let mac = menus(Platform::Mac);
        let names: Vec<_> = mac.iter().map(|s| s.name).collect();
        assert_eq!(names.first(), Some(&"Drawing Studio"));
        assert!(names.contains(&"Window") && names.last() == Some(&"Help"));
        let quit = rows(Platform::Mac)
            .into_iter()
            .find(|r| r.3 == "studio::QuitStudio")
            .unwrap();
        assert_eq!(
            (quit.0.as_str(), quit.2),
            ("Drawing Studio", Some("secondary-q"))
        );
        assert_eq!(spoken("secondary-q", Platform::Mac), "⌘Q");
        // AppKit appends Enter Full Screen to View; the studio still binds Control-Command-F.
        assert!(
            !rows(Platform::Mac)
                .iter()
                .any(|r| r.3 == "studio::ToggleFullScreen")
        );
        assert!(
            bindings_for(&ToggleFullScreen)
                .iter()
                .any(|b| b.keys == "ctrl-cmd-f")
        );
        assert_eq!(
            mac.iter().find(|s| s.name == "View").map(|s| s.name),
            Some("View")
        );
        assert_eq!(shortcut_for(&LargerText, Platform::Mac), Some("cmd-="));

        let linux = rows(Platform::Linux);
        assert!(
            !linux
                .iter()
                .any(|r| r.0 == "Drawing Studio" || r.0 == "Window")
        );
        let file: Vec<_> = linux.iter().filter(|r| r.0 == "File").collect();
        assert_eq!(
            file.last().map(|r| (r.1, r.2)),
            Some(("Quit", Some("secondary-q")))
        );
        assert_eq!(spoken("secondary-q", Platform::Linux), "Ctrl+Q");
        let view: Vec<_> = linux.iter().filter(|r| r.0 == "View").collect();
        assert_eq!(
            view.last().map(|r| (r.1, r.2)),
            Some(("Full Screen", Some("f11")))
        );
        assert_eq!(shortcut_for(&LargerText, Platform::Linux), Some("ctrl-="));
        assert_eq!(spoken("ctrl--", Platform::Linux), "Ctrl+-");
        for platform in [Platform::Mac, Platform::Linux] {
            assert_eq!(shortcut_for(&CloseWindow, platform), Some("secondary-w"));
        }
    }

    #[test]
    fn the_native_menu_sees_one_binding_per_action() {
        for platform in [Platform::Mac, Platform::Linux] {
            let keymap = Keymap::new(display_bindings(platform, &shortcuts()));
            visit(&menus(platform), &mut |_, label, action| {
                let shown: Vec<_> = keymap.bindings_for_action(action).collect();
                let expected = shortcut_for(action, platform).is_some() as usize;
                assert_eq!(shown.len(), expected, "{label}");
            });
        }
    }

    #[test]
    fn the_studio_offers_an_action_only_where_its_shortcut_works() {
        use crate::keymap::applies;
        for screen in [
            "Studio Lesson",
            "Studio Desk",
            "Studio Catalog",
            "Studio Reference",
        ] {
            for always in [
                "studio::Dismiss",
                "studio::AllLessons",
                "studio::SketchbookArchives",
            ] {
                assert!(applies(always, screen), "{always} on {screen}");
            }
        }
        assert!(applies("studio::PreviousStage", "Studio Lesson"));
        for screen in ["Studio Desk", "Studio Catalog", "Studio Reference"] {
            assert!(!applies("studio::PreviousStage", screen), "{screen}");
            assert!(!applies("studio::NextStage", screen), "{screen}");
        }
        assert!(applies("studio::ReferenceView", "Studio Reference"));
        assert!(applies("studio::OpenPortfolio", "Studio Desk"));
        assert!(!applies("studio::OpenPortfolio", "Studio Lesson"));
        assert!(applies("studio::FollowPrerequisite", "Studio Catalog"));
        assert!(!applies("studio::SelectPrevious", "Studio Lesson"));
        assert!(!applies("studio::OpenLesson", "Studio Lesson"));
    }

    #[test]
    fn the_in_window_menu_shows_the_platform_binding() {
        // The in-window menu shows an action's highest-precedence binding: the last one added.
        for platform in [Platform::Mac, Platform::Linux] {
            let mut bindings: Vec<_> = shortcuts().into_iter().map(|s| s.binding).collect();
            bindings.extend(display_bindings(platform, &shortcuts()));
            let keymap = Keymap::new(bindings);
            visit(&menus(platform), &mut |_, label, action| {
                let Some(keys) = shortcut_for(action, platform) else {
                    return;
                };
                let expected =
                    gpui::KeyBinding::new(crate::keymap::host_keys(keys), NextStage, None);
                let shown = keymap.bindings_for_action(action).last().unwrap();
                let text = |b: &gpui::KeyBinding| b.keystrokes()[0].inner().clone();
                assert_eq!(text(shown), text(&expected), "{platform:?} {label}");
            });
        }
    }

    #[test]
    fn help_lists_every_menu_item_and_shortcut() {
        for platform in [Platform::Mac, Platform::Linux] {
            let page = keyboard_help(platform, &shortcuts());
            for (menu, label, keys, _) in rows(platform) {
                let label = crate::printing::escape_html(label);
                assert!(
                    page.contains(&format!("<td>{label}</td>")),
                    "{platform:?} {menu} {label}"
                );
                if let Some(keys) = keys {
                    let shown = crate::printing::escape_html(&spoken(keys, platform));
                    assert!(
                        page.contains(&format!("<td>{shown}</td>")),
                        "{label} {shown}"
                    );
                }
            }
        }
        assert!(keyboard_help(Platform::Linux, &shortcuts()).contains("<td>Ctrl+Q</td>"));
        assert!(keyboard_help(Platform::Mac, &shortcuts()).contains("<td>⌘Q</td>"));
    }

    #[test]
    fn close_window_acts_only_on_the_window_in_front() {
        // Windows in the order they opened: the main window first, then a secondary window.
        let (main, secondary) = ("main", "secondary");
        assert_eq!(
            in_front(Some(secondary), Some(vec![secondary, main])),
            Some(secondary)
        );
        assert_eq!(
            in_front(Some(main), Some(vec![secondary, main])),
            Some(main)
        );
        // Another application is active: the studio's frontmost window, not the first opened.
        assert_eq!(in_front(None, Some(vec![secondary, main])), Some(secondary));
        // No active window and no window order (Linux): nothing closes.
        assert_eq!(in_front(None::<&str>, None), None);
        assert_eq!(in_front(None::<&str>, Some(vec![])), None);
        let source = include_str!("menus.rs");
        let body = &source[source.find("fn front_window").unwrap()..];
        let body = &body[..body.find("\n}").unwrap()];
        assert!(
            !body.contains("windows()"),
            "front_window must not fall back to the first window"
        );
    }

    #[test]
    fn every_in_window_menu_opens_with_alt_and_its_letter() {
        for platform in [Platform::Mac, Platform::Linux] {
            let mut letters = BTreeSet::new();
            for section in menus(platform) {
                let letter = mnemonic(section.name);
                assert!(
                    letters.insert(letter),
                    "{platform:?}: two menus start with {letter}"
                );
                let keys = format!("alt-{letter}");
                assert!(
                    shortcuts().iter().any(|s| s.keys == keys
                        && s.context == Some(MENU_SHELL)
                        && s.binding.action().partial_eq(&OpenMenu(letter))),
                    "{platform:?} {} has no {keys}",
                    section.name
                );
            }
        }
        let f10: Vec<_> = shortcuts()
            .into_iter()
            .filter(|s| s.keys == "f10")
            .collect();
        assert_eq!(f10.len(), 1);
        assert!(f10[0].binding.action().partial_eq(&OpenMenuBar));
        assert!(keyboard_help(Platform::Linux, &shortcuts()).contains("F10 opens the first menu"));
    }

    #[test]
    fn menu_table_matches_the_checked_in_document() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../qa/MENUS.md");
        let table = menu_table();
        if std::env::var_os("UPDATE_MENU_TABLE").is_some() {
            std::fs::write(path, &table).unwrap();
        }
        let checked_in = std::fs::read_to_string(path).unwrap_or_default();
        assert!(
            checked_in == table,
            "qa/MENUS.md is stale; regenerate it with UPDATE_MENU_TABLE=1 cargo test -p drawing-studio menu_table"
        );
    }
}
