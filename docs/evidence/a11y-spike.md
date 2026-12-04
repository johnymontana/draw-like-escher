# Accessibility spike: evidence for ADR-accessibility-architecture-e60c29ea

Issue `I-a11y-spike`, branch `issue/a11y-spike`, run on 2026-12-03 on one Mac (Apple M4 Max, 16 cores, macOS 26 / Darwin 25.6, Xcode Swift 6.4.2). Everything below was built and read on that machine. **Observed** marks what a dump, log or capture shows. **Inferred** marks a reading of source code or a conclusion drawn from what was observed.

Decision note: [ADR-accessibility-architecture-e60c29ea](../decisions/ADR/ADR-accessibility-architecture-e60c29ea.md). Prototypes, probe and raw dumps: [`spikes/a11y/`](../../spikes/a11y/).

## What was built

Each option shows one lesson step and the record form. The lesson step has the lesson title, the step position "Step 2 of 11", the headline, the prompt paragraph, the image with its text alternative, and Back and Next buttons. The record form has a "Notebook page" field pre-filled with 1, an optional one-line observation field, "Choose photo…", Save, and a status message after saving. Text and the image are taken from the bundled mug lesson (`content/studio/mug`, steps 1 to 3). The prototypes do not open a real file dialog: "Choose photo…" only sets the status text.

| Option | What | Where |
| --- | --- | --- |
| A, baseline | The current studio, built from this branch (gpui 0.2.2, gpui-component 0.5.1). The real "Step 2 of 11" screen and the real record form. | the shipping workspace, unchanged |
| B, newest GPUI | `gpui-pre` 0.3.15 with `gpui-pre-platform` 0.3.15 (feature `font-kit`) and `gpui-component` 0.12.0. Plain GPUI divs with `.role()` and `.aria_label()` for buttons, as the studio builds its own buttons; gpui-component `Input` for the fields; gpui-component `LiveRegion` for the step position and the status. | `spikes/a11y/gpui-next/` |
| C, AccessKit toolkit | egui/eframe 0.38.0 with eframe's default `accesskit` feature. Stock `Button`, `TextEdit` with `labelled_by`, `Image::alt_text`; headings and the two live regions set on the AccessKit node by hand. | `spikes/a11y/egui/` |
| D, local web view (optional) | tao 0.38.0 and wry 0.58.2 showing inline HTML (WKWebView), with native `<button>`, `<label for>`, `<input>`, `<img alt>`, `role="status" aria-live="polite"`. | `spikes/a11y/webview/` |

Each prototype has its own `Cargo.toml` with an empty `[workspace]` table and its own `Cargo.lock`. The root manifest, root lockfile, pins and `crates/` are unchanged.

**Which GPUI.** The newest published `gpui` on crates.io is still 0.2.2 (2025-10-22, owned by zed-industries), the version the studio pinned then. Zed added AccessKit support to GPUI on its main branch on 2026-05-27 (zed-industries/zed#56065), with the macOS bridge in `crates/gpui_macos` (`accesskit_macos::SubclassingAdapter`). The published 0.2.2 crate has none of it. `gpui-component` 0.12.0 (2026-11-30) depends on `gpui-pre` 0.3.15, a crates.io snapshot of `zed@a36d485` (2026-11-29) published weekly by the gpui-component maintainer, with matching `gpui-pre-platform` and `gpui-pre-macos` crates. **Observed:** `src/window/a11y.rs`, `src/elements/div.rs`, `src/elements/text.rs`, `src/window.rs` and `src/_accessibility.rs` in `gpui-pre` 0.3.15 match `zed@a36d485` apart from 3 renamed lines each in two files. Between `a36d485` and Zed main on the day of the spike (`6bf2ec8`, 2026-12-03, 103 commits), the only change to accessibility code is a 4-line dependency rename in `window/a11y.rs`. B therefore uses `gpui-pre` 0.3.15: it carries the same accessibility code as Zed main, and it is the version gpui-component 0.12 is built against. A git dependency on Zed main was not built.

**How it was measured.** `spikes/a11y/axprobe/axprobe.swift` is a Swift tool that uses only `AXUIElement` calls on the pid of a process started for the spike. It dumps the tree (role, subrole, role description, title, description, value, placeholder, linked title, enabled, focused, actions, and whether the value is settable) to JSON and text. It also performs `AXPress`, sets `kAXValueAttribute` and `kAXFocusedAttribute`, and logs notifications from an `AXObserver` (AXValueChanged, AXFocusedUIElementChanged, AXLayoutChanged, AXAnnouncementRequested, AXLiveRegionChanged, AXTitleChanged, AXCreated, AXUIElementDestroyed and 15 others). It never posts key or mouse events and never descends into the Apple menu, which holds the user's recent items. No System Events keystrokes and no pointer clicks were used.

Exceptions, all on spike processes only:

- On A, the window content has no accessibility elements, so the project's `drive` tool sent pid-targeted keys (`CGEventPostToPid`) to reach step 2 and open the record form, and took window captures. The measurements themselves used AX only.
- Short foreground tests set `AXFrontmost` on the spike's own application element and then `AXHidden` to hand activation back.
- D came to the front by itself when AX focused a web field. The ported studio came to the front at launch (`cx.activate(true)` in `main.rs`).

Every process was killed by its own pid.

**To reproduce:**

1. Build the probe with `swiftc -O -o axprobe spikes/a11y/axprobe/axprobe.swift -framework ApplicationServices -framework AppKit`. The terminal that runs it needs Accessibility permission.
2. Run `cargo build` from inside each prototype directory, so that `gpui-next/rust-toolchain.toml` selects Rust 1.100.1.
3. Start the prototype and run, for example, `axprobe <pid> <outdir> observe-app-only dump:launch press:Next wait:1500 dump:after-next 'set:Notebook page=7' press:Save wait:1500 find:Saved`.

## Results: every control, as the macOS tree exposes it

Read from `*-launch` dumps (B, C, D), the A dumps on the real screens, and the step-1 dumps for the disabled state. "Focused" is false for every control at launch in all options. Focus is covered under State below. Abbreviations: `t=` AXTitle, `v=` AXValue, `d=` AXDescription.

| Control | A: studio on gpui 0.2.2 | B: gpui-pre 0.3.15 + gpui-component 0.12 | C: egui 0.38 | D: wry 0.58 web view |
| --- | --- | --- | --- | --- |
| Lesson title | absent | `Heading` with child AXStaticText v="The shape inside a handle" | `Heading` v="The shape inside a handle" | AXHeading t=title, v="1" (level) |
| Step position | absent | AXGroup/AXApplicationStatus t=v="Step 2 of 11 · Worked example · 30 seconds" | AXStaticText v="Step 2 of 11 · …" (live set on node) | AXGroup/AXApplicationStatus › AXStaticText v="Step 2 of 11 · …" |
| Headline | absent | `Heading` › AXStaticText v=headline | `Heading` v=headline | AXHeading t=headline, v="2" |
| Prompt paragraph | absent | AXStaticText v=prompt (needs `text!()`) | AXStaticText v=prompt | AXGroup › AXStaticText v=prompt |
| Image + alt | absent | AXImage t=alt text | AXImage t=alt text | AXImage d=alt text |
| Back | absent | AXButton t="Back", AXPress; enabled=false on step 1 (via raw AccessKit node) | AXButton t="Back", AXPress; enabled=false on step 1 | AXButton t="Back", AXPress; enabled=false on step 1 |
| Next | absent | AXButton t="Next", AXPress, enabled=true | AXButton t="Next", AXPress, enabled=true | AXButton t="Next", AXPress, enabled=true |
| Notebook page | absent | AXTextField t="Notebook page" v="1", value settable | AXTextField t="Notebook page" v="1", value settable | AXTextField t="Notebook page", titled by the label, v="1", value settable |
| Observation | absent | AXTextField t="One thing you noticed (optional)", placeholder "Optional", v="" | same as B | same as B, titled by the label |
| Choose photo… | absent | AXButton t="Choose photo…", AXPress | AXButton t="Choose photo…", AXPress | AXButton t="Choose photo…", AXPress |
| Save | absent | AXButton t="Save", AXPress | AXButton t="Save", AXPress | AXButton t="Save", AXPress |
| Status message | absent | AXGroup/AXApplicationStatus, after save t=v="Saved …" | AXStaticText, after save v="Saved …" | AXGroup/AXApplicationStatus › AXStaticText v="Saved …" |

**A, observed.** The window holds only the title bar: close, full-screen and minimise buttons and an AXStaticText "Drawing Studio". The same tree appears on step 1, on step 2 and on the record form (`A-step1.txt`, `A-step2.txt` and `A-record.txt` are identical). The native menu bar is exposed in full: File, View, Go, Lesson ("Previous Step", "Next Step" …), Catalog, Tools, Practice, Help. Its items carry AXPress and enabled states.

**State.**

- *Observed, B, C and D:* `AXEnabled` follows the disabled Back button on step 1. B has no `aria_disabled` API. The prototype sets `disabled` on the raw AccessKit node through `a11y_synthetic_children(|b| b.parent_node().set_disabled())`.
- *Observed, B and C in the foreground:* setting `AXFocused` moves focus. The tree reports `focused=true` on that control, and AXFocusedUIElementChanged is posted.
- *Observed, B in the background:* the same request returns success and nothing is focused. *Inferred:* AccessKit reports focus only for the key window.
- *Not tested:* C in the background.
- *Observed, D:* focus works but activates the app.
- *Observed:* B and C report every AccessKit node's value as settable, including static text and buttons, so that flag means nothing there.
- *Observed:* the heading role differs. In B and C it is the literal string `Heading`, which `accesskit_macos` 0.27.2 maps from `Role::Heading` (`node.rs:125`), with no level attribute visible to the probe. WebKit (D) uses `AXHeading` with the level as its value. Whether VoiceOver treats B's and C's headings as headings was not checked.
- *Observed:* the first query wakes the AccessKit tree in B and C. The first AX query, about 4 s after launch, returned 8 nodes on one run of B, 29 on another, and 46 on C. A read 1.5 s later returned the full tree each time (30 nodes for B, 47 for C).

## Step change through accessibility alone

The probe pressed Next with `AXPress`, waited, dumped, pressed Back twice to reach step 1, then pressed Next again.

| | A | B | C | D |
| --- | --- | --- | --- | --- |
| Next reachable by AX | No: the window's Next is not in the tree. The native menu item "Lesson › Next Step" is. | Yes, AXButton "Next" | Yes | Yes |
| AXPress result | Menu item: returns success but does nothing while the app is in the background (captures `A-step2.png`, `A-afterAXprev.png`). With the app frontmost it moves the step from 2 to 3 (`A-fg-before.png` → `A-fg-after.png`). | Success in the background; step changes | Success in the background; step changes | Success in the background; step changes; focus moves to the pressed button |
| Tree changed | No: window subtree identical before and after | Yes: position, headline, prompt and image title change | Yes: same nodes change | Yes: same nodes change |
| Notifications | None in the background. Foreground: one AXUIElementDestroyed from an unresolvable element, nothing naming the step. | AXValueChanged and AXTitleChanged on the changed nodes, plus **AXAnnouncementRequested** with `AXAnnouncementKey="Step 3 of 11 · Worked example · 1 minute"`, `AXPriorityKey=50` | Same pattern: AXValueChanged, plus **AXAnnouncementRequested** with the new position text | AXUIElementDestroyed, AXLayoutComplete, AXFocusedUIElementChanged and **AXLiveRegionChanged** from the status group; no AXAnnouncementRequested |

Logs: `dumps/A-baseline/A-step1.events.log`, `dumps/A-baseline-foreground/run.events.log`, `dumps/B-gpui-next/run.txt`, `dumps/C-egui/run.txt`, `dumps/D-webview/run.txt` and `run2-focus-then-set.txt`.

**Probe notes, observed.**

- In B and C each AXAnnouncementRequested appears twice in the logs. On C, an observer on the application element alone received each announcement once, along with the value changes. An observer on the window alone received only the announcements. Registering on both duplicated the announcements, so the duplicates come from the probe.
- A hidden app posted no notifications at all.
- C posts some AXValueChanged twice even with one registration.
- In D the very first press after the observer was registered produced no notifications. Later presses did.
- Only the last of the three C registration runs is saved (`dumps/C-egui-observer-registration/run.events.log`). The counts from the other two (window only: 2 notifications; application only: 14) are from the session output.

## Record form through accessibility alone

The probe set "Notebook page" to 7 and the observation to "The opening is a trapezoid" with `kAXValueAttribute`, pressed "Choose photo…" and Save with `AXPress`, then searched the tree for "Saved".

| Step | A | B | C | D |
| --- | --- | --- | --- | --- |
| Set Notebook page | Failed: no such element | Worked. The read-back straight after the set still said "1"; AXValueChanged with "7" followed about 10 ms later. | Worked; immediate read-back "7" | Without focus: the call returned success but the value stayed "1" (silently ignored). After setting `AXFocused` first: worked. |
| Set observation | Failed: no such element | Worked | Worked | Same as Notebook page |
| Press Choose photo… | Failed: no such element | Worked (prototype stub) | Worked | Worked |
| Press Save | Failed: no such element. Menu "File › Save Drawing" returned success with no visible effect in the background. | Worked | Worked | Worked |
| Read status from tree | Failed: no element contains "Saved" | Worked: AXApplicationStatus t=v="Saved The shape inside a handle, page 7, “The opening is a trapezoid”." | Worked: AXStaticText v="Saved …, page 7, …" | Worked: AXStaticText in the status group (first run "page 1, no observation" because the sets were ignored; second run "page 8, …") |
| Save announced | No | AXAnnouncementRequested with the status text | AXAnnouncementRequested with the status text | AXLiveRegionChanged |

Screen captures confirm the B, C and D windows showed the saved values (`B-record-after.png`, `C-after-save.png`, `D-after-save2.png`, kept in the local evidence folder).

## The studio itself on the newer GPUI

A throwaway copy of the workspace was pointed at `gpui-pre` 0.3.15, `gpui-pre-platform` 0.3.15 (font-kit) and `gpui-component` 0.12.0, with `Application::new()` replaced by `gpui_platform::application()`. It was built with Rust 1.100.1. This copy is not committed. Its diff is in `spikes/a11y/studio-port/port.diff`.

- **First `cargo check`:** 36 errors in 15 files (`studio-port/first-pass-errors.txt`):
  - `FocusHandle::focus(window)` now also takes `cx`: 24 sites.
  - `Window::focus_next()` and `focus_prev()` take `cx`: 4.
  - `Styled::flex_shrink()` takes an `f32`: 1.
  - `ScrollHandle::max_offset()` returns `Point`, not `Size`: 1.
  - `KeyBinding::load` takes `&App` instead of a keyboard mapper: 1.
  - `MenuItem::Action` gained `checked` and `disabled`, and `Menu` gained `disabled`: 3.
  - gpui-component `AppMenuBar::new` dropped its `Window` argument: 1.
  - `on_window_closed` callbacks take two arguments: 1.
- **After fixing those** (41 lines removed, 43 added, across 15 source files and 2 manifests, all mechanical): `cargo check` and `cargo build` pass. The clean debug build took 40.6 s and the lockfile has 750 crates. The test targets show 2 more compile errors (one borrow, one `Debug` bound), not fixed (`studio-port/test-target-errors.txt`).
- **At run time:** `KeyBinding::new("secondary-q", …)` panics with `InvalidKeystrokeError`. The `secondary` modifier now needs an operating system passed to the parser. Two bindings were rewritten to `cmd-` for the throwaway run.
- **Observed tree of the unmodified views on the new GPUI:** on the lesson screen the window gains one empty AXGroup and nothing else (`dumps/P-studio-on-gpui-next/P-1-launch.txt`). On the record form, the two gpui-component fields appear as AXTextFields with values and focus but **no names** (`P-2-record.txt`). No button, text or image appears. The screen renders as before (`P-launch.png`).
- **Inferred:** the upgrade on its own does not make the studio accessible. The tree in B comes from annotating each control.

## Build facts

Clean builds use an empty target directory, with crates already in the local Cargo registry, so download time is excluded. A is the whole studio workspace. B, C and D are the prototypes only, so their numbers are a toolkit floor, not the size of a full studio.

| | A: studio | B: gpui-pre | C: egui | D: wry web view |
| --- | --- | --- | --- | --- |
| Versions | gpui 0.2.2, gpui-component 0.5.1 | gpui-pre 0.3.15 (zed@a36d485), gpui-pre-platform 0.3.15 +font-kit, gpui-component 0.12.0, accesskit 0.25.2, accesskit_macos 0.27.2 | eframe/egui 0.38.0, accesskit 0.25.2, accesskit_macos 0.27.2, accesskit_winit 0.34.2, winit 0.30.13 | wry 0.58.2, tao 0.38.0, system WKWebView |
| Rust 1.99.1 (project pin) | builds | **does not build**: `gpui-pre-macros` 0.3.15 uses `str::trim_prefix` (unstable, `trim_prefix_suffix`). Zed moved to Rust 1.100 on 2026-11-23. Built with a separately installed 1.100.1 through `spikes/a11y/gpui-next/rust-toolchain.toml`. | builds (declared MSRV 1.95) | builds (declared MSRV 1.92) |
| Clean debug build | 50.3 s | 42.3 s (before font-kit was added; incremental rebuild with it 25.1 s) | 16.1 s | 9.7 s |
| Clean release build | 70.9 s | 68.1 s | 29.7 s | 10.7 s |
| Release binary | 27,773,456 B (27.8 MB) | 26,864,912 B (26.9 MB) | 14,630,464 B (14.6 MB) | 1,553,904 B (1.6 MB) |
| Crates in lockfile | 765 (whole workspace) | 747 | 426 | 261 |
| Network at run time | none observed: 0 inet sockets after launch and one AX read (release build) | none observed: 0 inet sockets | none observed: 0 inet sockets | 0 inet sockets in the app process. WebKit's networking runs in a separate process, which was not inspected. The page is inline with CSP `default-src 'none'`. |

A's debug binary is 108,488,096 B. Offline was not tested with the network disconnected. The gpui-pre dependency tree includes an HTTP client (`gpui-pre-http-client`) that the prototype never calls.

## Migration cost, grounded in this repository

Counts are from `wc` and `grep` over `crates/studio/src` on this branch:

- 23 files and 11,007 lines. 22 files (10,764 lines) use GPUI.
- 11 `impl Render` views and 11 `open_window` call sites (secondary windows).
- 116 `.on_click(` handlers, 37 `.on_action(` handlers and 229 `div()` calls.
- 72 `.child("…")` string literals, 30 `.child(format!…)` and 16 other text children.
- 5 `Input::new` and 11 `InputState::new`.
- 7 `canvas(`, 7 low-level paint calls and 8 `img(`.
- 5 file prompts and 52 unit tests.
- The `studio-curriculum` and `studio-library` crates (2,432 lines) do not depend on GPUI.

**Stay on gpui 0.2.2.** No code changes. The tree stays the title bar plus the native menu bar. Menu items can be pressed through AX when the app is frontmost, which moved a step on A. Nothing in the window can be read, no step change is announced, and the record form cannot be filled.

**Upgrade GPUI (B).** Two parts:

1. *Compile migration, measured:* the 36 first-pass errors and 2 test errors above, the `secondary-` keystroke change, and a Rust 1.99.1 → 1.100 toolchain bump. About 43 changed lines in this spike, done in well under a day.
2. *Accessibility annotation, counted but not built:* role and name for each of the 116 click handlers. Most go through shared helpers: `accessibility.rs` `control()` and `studio_control()`, plus `button()` helpers in archive, coach, guides, terrain, paper_screens, player, suggestions and tile. Much of the role work can sit in about ten helpers, but every call site has to pass a name. A `text!()` or label for each of the roughly 118 text children, because bare strings are kept out of the tree. Names for the 5 fields. Live regions for step changes, saves and errors. Raw AccessKit nodes for disabled state. Synthetic children or labels for the 7 canvas-drawn surfaces.

*Unknown for B:*

- VoiceOver and Orca behaviour.
- Linux. Zed's `gpui_linux` declares AccessKit, but it was not built here.
- Whether gpui-component 0.12's other changes alter visuals beyond the launch screen, which looked the same.
- How long `gpui-pre` will be published. It is a third-party weekly snapshot, not a Zed-owned release.
- How often its APIs will break. They moved between 0.2.2 and 0.3.15 as listed above.

**Change toolkit (C, egui; or D, web view).** Every view is replaced: up to 10,764 lines in 22 files, plus the keymap and action layer (`keymap.rs` 524 lines, `commands.rs` 212) and the menus (`menus.rs` 758). The curriculum and library crates carry over. Specific to C: egui is immediate-mode, which is a different model from GPUI entities and actions. eframe has no native macOS menu bar, so the menu would need another crate (inferred from eframe's API, not tested). Canvas drawing maps to egui's `Painter`. Specific to D: HTML, CSS and JavaScript views plus an IPC layer between the page and the Rust crates, with native menus through tao/muda (not built). *Unknown:* the effort in weeks, which this spike did not measure.

## Checks not made

- Listening with VoiceOver, and any Orca, AT-SPI or Linux test. Both were removed from scope by the project owner on 2026-12-03. **No option is claimed usable with a screen reader.** An exposed tree is necessary, not sufficient.
- Windows (UI Automation).
- Keyboard-only operation and tab order in B, C and D. The rules allowed no synthetic keys there.
- The real file chooser (NSOpenPanel) in any option.
- The studio's canvas-drawn views (demonstration player, light table) on B.
- B and C in the background for focus (C), and a git dependency on Zed main for B.
- Running with the network physically disconnected.
- Text-editing detail in fields beyond value and focus: caret, selection and character ranges.

## Reading against the selection rule

The rule: *choose the GPUI upgrade if its tree exposes role, name and state for every control, announces a step change, and lets a person complete the record form without sight* (the ADR adds *on both platforms*).

On macOS, at the level of the programmatic tree, prototype B met every part that this spike could measure:

- Every control exposed a role and a name.
- Enabled state was exposed (disabled needs a raw-node workaround), and focus was exposed when the window was in front.
- A step change produced a tree change and an AXAnnouncementRequested carrying the new position.
- The record form was completed and its result read back through AX alone.

C and D met the same criteria. D gave the richest semantics without extra work: heading levels and linked labels. It needed AX focus before a value could be set, and it activated the app when doing so.

**The evidence favours the GPUI upgrade, moderately, and on macOS tree evidence only.** Three findings support it:

- B passes the measurable parts of the rule.
- The compile migration of the real studio was small and mechanical.
- B keeps the Rust and GPUI investment, where C or D would replace about 10.8k lines of views.

Three findings temper it:

- The tree comes from per-control annotation, not from the upgrade itself: the unmodified studio on the new GPUI exposed only two unnamed text fields.
- "Without sight" and "on both platforms" were not tested at all.
- B depends on a third-party snapshot crate that needs Rust 1.100, while the official `gpui` crate has not been published since 0.2.2.

**What would change this reading:**

- VoiceOver failing to treat B's `Heading` nodes as headings, or failing to speak its announcements.
- Orca or AT-SPI failing with GPUI's Linux backend.
- `gpui-pre` publication stopping or breaking APIs faster than the project can follow.
- The canvas-drawn player and light table proving impractical to annotate.

Any of these would move the comparison towards D or C. An official GPUI release with the same accessibility code would strengthen B.

This file records evidence. The decision belongs to the project owner.
