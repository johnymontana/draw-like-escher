//! The menu bar: every named action in `crate::keymap`, grouped by the place it applies.
//!
//! macOS gets the native menu bar. Linux has none, so the main window shows gpui-component's
//! in-window menu bar built from the same menus. For testing on macOS, `DLE_STUDIO_INWINDOW_MENU=1`
//! shows it too, and `=linux` lays it out as on Linux. `qa/MENUS.md` is generated from [`menus`].
//!
//! A menu item shows one shortcut. Some letters mean different things in places that never
//! coincide: E opens skill evidence on the desk, a worked example in the catalog and an earlier
//! study among practice choices; P and C are shared the same way. Each of those actions is its
//! own item, and the menus follow the key contexts (Go, Lesson, Catalog, Tools, Practice), so a
//! shared letter appears once per menu and never twice in one menu. The keys themselves are
//! unchanged: the studio handles a letter in the context in front before the menu sees it.
use crate::keymap::*;
use gpui::{
    Action, AnyView, App, Entity, IntoElement, Keymap, Menu, MenuItem, ParentElement, Render,
    Styled, SystemMenuType, Window, div, prelude::FluentBuilder, px, rgb,
};
use gpui_component::{GlobalState, menu::AppMenuBar};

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
        Separator,
        item("Scroll Up a Page", ScrollPageUp),
        item("Scroll Down a Page", ScrollPageDown),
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
            item("Comparison Guides…", ComparisonGuides),
            item("Review Drawing…", ReviewDrawing),
            item("Terrain Profile or Tile Preview…", LessonTool),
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
            item("Start Again", StartAgain),
            Separator,
            item("West–East Example Path", WestEast),
            item("Copy Recorded Profiles", CopyProfiles),
        ],
    ));
    bar.push(section(
        "Practice",
        vec![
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
            item("Keyboard Shortcuts", KeyboardShortcuts),
            item("Reading View", ReadingView),
        ],
    ));
    bar
}

/// The rows of the keymap bound to `action`, in table order.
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
pub fn shortcut_for(action: &dyn Action, platform: Platform) -> Option<&'static str> {
    let rows = bindings_for(action);
    pick(&rows, platform).map(|i| rows[i].keys)
}

/// One keymap row per menu action: the one its item shows.
fn display_rows(platform: Platform) -> Vec<Shortcut> {
    let mut out = Vec::new();
    visit(&menus(platform), &mut |_, _, action| {
        let mut rows = bindings_for(action);
        if let Some(i) = pick(&rows, platform) {
            out.push(rows.swap_remove(i));
        }
    });
    out
}

fn display_bindings(platform: Platform) -> Vec<gpui::KeyBinding> {
    display_rows(platform)
        .into_iter()
        .map(|s| s.binding)
        .collect()
}

/// The bindings the native macOS menu reads. GPUI hands `enter` and `tab` to AppKit as the
/// literal words, which the menu shows as "ENTER" and "TAB"; the return and tab glyphs show as
/// ↩ and ⇥. This keymap only labels the menu: the studio handles Enter and Tab before AppKit
/// looks at a menu's key equivalents.
fn native_bindings(platform: Platform, cx: &App) -> Vec<gpui::KeyBinding> {
    display_rows(platform)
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
pub fn install(cx: &mut App) {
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
    let live = keymap.replace(Keymap::new(native_bindings(platform, cx)));
    cx.set_menus(bar());
    keymap.replace(live);
    if in_window() {
        // The in-window bar reads its menus from gpui-component's state, not the platform's.
        let owned = bar().into_iter().map(Menu::owned).collect();
        GlobalState::global_mut(cx).set_app_menus(owned);
        // The in-window menu shows the highest-precedence binding, which is the latest added.
        cx.bind_keys(display_bindings(platform));
    }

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
    cx.on_action(|_: &PrintDrillSheet, cx| crate::printing::open_drills(cx));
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
        _ => None,
    };
    match named {
        Some((glyph, word)) => out.push_str(if mac { glyph } else { word }),
        None => out.push_str(&key.to_uppercase()),
    }
    out
}

/// Every menu item with the shortcut it shows: (menu, item, shortcut keys, action name).
pub fn rows(platform: Platform) -> Vec<(String, &'static str, Option<&'static str>, &'static str)> {
    let mut out = Vec::new();
    visit(&menus(platform), &mut |menu, label, action| {
        out.push((
            menu.to_string(),
            label,
            shortcut_for(action, platform),
            action.name(),
        ));
    });
    out
}

/// Help > Keyboard Shortcuts: the menus and their shortcuts as a local page in the browser.
fn open_keyboard_help(cx: &mut App) -> anyhow::Result<()> {
    use std::io::Write;
    let mut file = tempfile::Builder::new()
        .prefix("drawing-studio-shortcuts-")
        .suffix(".html")
        .tempfile()?;
    file.write_all(keyboard_help(Platform::current()).as_bytes())?;
    file.flush()?;
    let (_, path) = file.keep()?;
    let url = url::Url::from_file_path(&path)
        .map_err(|_| anyhow::anyhow!("Could not create a local URL for {}", path.display()))?;
    cx.open_url(url.as_str());
    Ok(())
}

/// The keyboard shortcuts page: every menu, its items and their shortcuts.
fn keyboard_help(platform: Platform) -> String {
    use crate::printing::{document, escape_html};
    let mut body = String::from(
        "<h1>Keyboard shortcuts</h1><p>Every studio command is in the menu bar. A letter acts in the place named by its menu: the same letter can mean one thing in the catalog and another on the desk.</p>",
    );
    let mut current = String::new();
    for (menu, label, keys, _) in rows(platform) {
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

/// The main window's content with the in-window menu bar above it.
pub struct Shell {
    bar: Option<Entity<AppMenuBar>>,
    studio: AnyView,
}

impl Shell {
    pub fn new(studio: AnyView, cx: &mut App) -> Self {
        let bar = in_window().then(|| AppMenuBar::new(cx));
        Self { bar, studio }
    }
}

impl Render for Shell {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .when_some(self.bar.clone(), |el, bar| {
                el.child(
                    div()
                        .flex_none()
                        .h(px(34.))
                        .px(crate::theme::SMALL_CONTROL_PAD_X)
                        .py(crate::theme::SMALL_CONTROL_PAD_Y)
                        .bg(rgb(crate::theme::SURFACE))
                        .border_b_1()
                        .border_color(rgb(crate::theme::BORDER))
                        .child(bar),
                )
            })
            .child(div().flex_1().min_h_0().child(self.studio.clone()))
    }
}

#[cfg(test)]
const PREAMBLE: &str = "# Menu bar

<!-- Generated from crates/studio/src/menus.rs. Regenerate with:
     UPDATE_MENU_TABLE=1 cargo test --locked --offline -p drawing-studio menu_table -->

Every named action in `crates/studio/src/keymap.rs` appears in exactly one menu, with the shortcut shown below. macOS uses the native menu bar; Linux shows the same menus in a bar inside the main window (gpui-component's `AppMenuBar`). The two differ only where the platforms' conventions do: macOS has the application menu (Hide, Quit) and a Window menu, and full screen is Control–Command–F; on Linux, Quit ends the File menu and full screen is F11.

A menu item shows one shortcut. Some letters mean different things in places that never coincide: E opens skill evidence on the desk, a worked example in the catalog and an earlier study among practice choices; P opens the portfolio, the first prerequisite and a project; C reviews the drawing on the lesson and copies terrain profiles. Each of those actions is its own item, and the menus follow the key contexts (Go, Lesson, Catalog, Tools, Practice), so a shared letter appears once per menu and never twice in one menu. Choosing an item acts on the window in front; items whose window is not in front are disabled on macOS.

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
            let keymap = Keymap::new(display_bindings(platform));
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
            bindings.extend(display_bindings(platform));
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
            let page = keyboard_help(platform);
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
        assert!(keyboard_help(Platform::Linux).contains("<td>Ctrl+Q</td>"));
        assert!(keyboard_help(Platform::Mac).contains("<td>⌘Q</td>"));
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
