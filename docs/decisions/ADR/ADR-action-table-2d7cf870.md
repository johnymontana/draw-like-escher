---
type: ADR
decided_by: Project owner
decided_on: 2026-12-04
decision_ref: Owner's answer to the planning coordinator on 2026-12-04, after the note was written to record a choice the code already made; recorded with the wave 13 verification pass
issue_ids:
  - I-journey-aid
  - I-journey-print
  - I-action-layer
  - I-menu-bar
  - I-menu-keyboard
  - I-rail-arrows
  - I-shortcut-settings
name: ADR-action-table-2d7cf870
proposed_on: 2026-12-04
status: accepted
title: Derive every key, menu item and shortcut table from one action table
RELATES_TO:
  - "[[ADR/ADR-accessibility-architecture-e60c29ea]]"
  - "[[ADR/ADR-single-window-shell-c273288f]]"
---

## Context

Before the redesign, the studio bound one GPUI action and matched every other key as a string inside `player.rs`, `tile.rs`, `guides.rs` and `terrain.rs`. R and S changed meaning between windows, and the desk screens ignored the lesson's global keys (I-action-layer). The single-window shell decision then required one set of keys for every room and a menu bar on both platforms, and the accessibility decision required every command to be reachable without a pointer. Linux has no native menu bar, so the studio has to draw one in the window (I-menu-bar).

A learner who reads a shortcut in a menu, in Help or in the QA tables must find that it works, and works in the same place. That is only reliable if the keys, the menus and their documentation cannot drift apart.

This note records a choice the code already makes. The action table has existed since the merge of I-action-layer at `44ec43f` on 2026-12-03, and the menus have been built against it since the merge of I-menu-bar at `75490f2` the same day. The studio's own in-window `MenuBar` replaced gpui-component's `AppMenuBar` at `dcb4abe` (I-menu-keyboard). The rail's key context and guards followed at `c2148a9` (I-rail-arrows). No decision note covered the rule, so the owner has not yet accepted it.

## Options considered

**Keep matching key names in each view.** This needs no change. Every new view repeats the conflicts, and nothing can list or check the studio's shortcuts.

**Name actions per view, with each view's bindings, menus and help written separately.** This removes key-name matching but keeps several sources for one fact. A changed binding would leave a stale menu label or help page that no test catches.

**Keep one table of named actions, bindings and key contexts, and derive or check everything else against it.** This means more up-front structure and tests that fail on any drift.

For the menu bar on Linux, three options were available:

- Use gpui-component's `AppMenuBar`, as I-menu-bar first did. In gpui-component 0.5.1 and in the 0.12.0 now pinned, its only key bindings are Escape, Left and Right inside the bar's own key context. It has no key or public method that opens a menu, so a keyboard-only learner cannot reach it.
- Patch or fork gpui-component. This means carrying changes to an exact-pinned, pre-1.0 crate through every upgrade.
- Draw the bar in the studio and reuse gpui-component's `PopupMenu` for the open menu, which already handles Up, Down, Enter, Escape and submenus.

## Decision and rationale

We propose the single table, and the studio's own in-window bar, which is what the code does.

- **One table.** `keymap::shortcuts()` in [keymap.rs](../../../crates/studio/src/keymap.rs) lists every shortcut as a key string, a named GPUI action, a key context and a one-line description. `keymap::bind` registers those bindings and the rail guards derived from them. Views declare a key context and handle actions; the test `no_view_matches_key_names` fails if any other source file in the studio matches key names. Key contexts cover the studio window, the lesson, lamp mode, the catalogue, the desk screens, a demonstration, the rail, each tool window, every secondary window, the window with the in-window menu bar, and an open menu.
- **Handlers follow the table.** `keymap::applies` lets a view handle an action only in a context where one of its bindings applies, or anywhere if it is a menu-only command. A menu item is therefore offered only where its shortcut works. On the rail, `keymap::rail_guards` binds every key of the lesson, lamp-mode, catalogue and desk contexts, except the rail's own, to `NoAction`. Up and Down then move between rooms, and a room's own keys do nothing there.
- **Menus are checked against the table.** [menus.rs](../../../crates/studio/src/menus.rs) groups the actions into File, View, Go, Lesson, Catalog, Tools, Practice and Help, plus the application and Window menus on macOS. The grouping and labels are written there. The shortcut each item shows comes from the keymap. A test fails unless every named action appears in exactly one menu, showing one of its own bindings. The exceptions are the keys that work the bar itself and the few commands one platform's conventions leave out. On macOS the same menus become the native menu bar through `cx.set_menus`. On Linux they fill `MenuBar`, the studio's own bar inside the main window. Help > Keyboard Shortcuts writes a page from the same menu rows.
- **Documents are generated.** `qa/KEYBOARD_ACTIONS.md` and `qa/MENUS.md` are produced from the table and the menus. `keyboard_table_matches_the_checked_in_document` and `menu_table_matches_the_checked_in_document` fail when either file is stale.
- **The in-window bar works from the keyboard.** In `MenuBar`, F10 opens the first menu and closes an open one, and Alt with a menu's first letter opens that menu. Left and Right move between menus, and the popup handles the rest. Closing returns focus to where it was, and an item runs there. The bar is a named menu bar, each title a named menu item with its expanded state. The comment on `MenuBar` gives the reason for building it: gpui-component's `AppMenuBar` can be opened only with the pointer.

This gives one place to change a key and one test run to find everything it affects. It serves the shell decision's single set of keys and the accessibility decision's keyboard route to every command. It affects anyone adding a view, a command or a binding: the work starts in the keymap.

## Consequences and verification

Adding a command takes three steps: a row in the table, a place in a menu, and regenerated tables. The tests fail until all three are done. A letter means one thing wherever it is bound, which `reserved_keys_name_one_action_everywhere` checks. The in-window bar is studio code to maintain, so improvements to gpui-component's `AppMenuBar` will not reach it. Revisit if a later gpui-component release gives `AppMenuBar` a keyboard way to open menus and accessible names. On macOS a test layout of the in-window bar is available with `DLE_STUDIO_INWINDOW_MENU=linux`.

Verified on macOS, as recorded on the four issues: the workspace tests above pass, the native menus were read back through accessibility dumps with their key equivalents, and the in-window bar was driven with keys only under `DLE_STUDIO_INWINDOW_MENU=linux`, with captures of F10, Right, Escape and Alt+L.

Not yet verified:

- Nothing has been run on Linux. The in-window bar has not been seen on Wayland or X11. It is not known whether a desktop or window manager takes F10 or Alt with a letter before the studio does. The Ctrl bindings have not been checked there.
- No screen reader has been used. VoiceOver and Orca announcements of the bar, the menus and the rail are unchecked.
- I-rail-arrows remains open until its on-screen check is run on the Mac.
- No test guards the `ui::SelectDown` action name that `MenuBar` uses to highlight a menu's first item.

Outcome (2026-12-04): accepted by the project owner as a record of what the studio already does. Since this note was written, I-rail-arrows was closed on its macOS on-screen check. Linux, Wayland, X11 and screen-reader checks stay outstanding.

Shortcut preferences (2026-12-04, I-shortcut-settings). Display → Keyboard shortcuts lets a learner switch off bare letters or swap two letters across rooms. The studio stores the letter layout in `shortcuts.json` under its application data directory. At startup and after each edit, the action table supplies the active bindings, native and in-window menu labels, keyboard help and keycaps. Command availability still follows each action's room context. Holding ? reveals the live control labels and the lesson tray. Releasing it restores the drawing view.

A private Wayland session swapped S and Z and reopened the studio. Z then opened Record drawing. Turning letters off suppressed B, S, Z and L, while the Lesson menu opened the comparison guides. The captured lesson shows Z on the Record drawing control. [Preference sheet and held keycaps](../../evidence/studio/letter-shortcuts.webp)


Installed footing exit (2026-12-04, I-footing-exit). On the optimized Linux package, Alt and the eight menu mnemonics opened each heading. The native AT-SPI selected state followed the arrow keys through all 100 command entries, including four submenus. The generated action table, menu table and action-to-menu uniqueness check passed. [Observed command names](../../evidence/studio/installed-menu-walk.json)

The Help menu and Easel both open Drawing help. The F5 binding belongs to the lesson context. Saved print documents offer an explicit local browser handoff and a file location control. [Learning journey redesign](../../reviews/2026-12-05-learning-journey.md)
