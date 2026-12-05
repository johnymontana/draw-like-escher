---
type: ADR
decided_by: Project owner
decided_on: 2026-12-03
decision_ref: Owner's answer to the planning coordinator on 2026-12-03, recorded on issue I-shell-decision
issue_ids:
  - I-journey-save
  - I-journey-next
  - I-journey-return
  - I-journey-project
  - I-dec-desk-choice
  - I-dec-record-on-paper
  - I-shell-decision
  - I-shell-frame
  - I-desk-home
  - I-easel-layout
  - I-easel-tools
  - I-bench-tools
  - I-sheets
  - I-flat-file
  - I-light-table
name: ADR-single-window-shell-c273288f
proposed_on: 2026-12-03
status: accepted
title: Hold the studio in one window with four rooms
REFINES:
  - "[[ADR/ADR-offline-studio-5cb7ce60]]"
---

## Context

The studio opens directly on step 1 of the first lesson and has no home screen. Nine features open their own OS window through `open_window`: backup and restore, drawing review, comparison guides, paper screens, print, revision comparison, terrain, practice suggestions and the tile tool. Each window has its own size, keys and exit. One of them could not be closed from the keyboard during the review. The reference view takes over the whole display through OS full screen.

A learner holds a pencil and glances at the screen. Hunting for a second window, or losing the lesson to a full-screen transition, breaks the session. The project plan names a Desk that the app never built. [Current experience](../../../STUDIO_REDESIGN_PLAN.md#current-experience-screen-by-screen) · [Design direction](../../../STUDIO_REDESIGN_PLAN.md#design-direction-lit-sheets-on-a-studio-bench)

## Options considered

Keep a window per feature and repair each one. This is the smallest change. It keeps nine sets of focus and key handling, and it keeps the learner managing windows.

Use a dock of tabs and panels, as an editor would. gpui-component provides the parts. It suits people who arrange a workspace and is more interface than a paper-first learner needs.

Use one window with a small number of rooms. A rail switches between them, tools come to the work as panels and sheets, and Esc always goes back one level.

## Decision and rationale

We propose one window with four rooms on a left rail.

- **Desk** is home: a resume card, a suggested study with its duration and reason, and the last three pages. It absorbs the practice-suggestions window.
- **Easel** is the lesson: a stage plate and an instruction column. Comparison guides, drawing review and the light table are modes of its stage.
- **Flat file** is the sketchbook: dated sheets, with portfolio and skill evidence as views.
- **Bench** holds the tile, terrain and paper-screen tools on the same stage.

Backup, restore and print become sheets opened from a menu bar. The reference view becomes an in-window lamp mode. The first launch opens straight into the mug session, as the project plan promises; later launches open on the Desk.

One spatial model gives one focus order, one set of keys and one way back. It fits a learner whose attention belongs on the paper, and it gives a returning learner a place to resume. It affects every view in `crates/studio/src` and the prompts in the packaging checks that describe the interface.

## Consequences and verification

Focus and key routing currently assume one window per tool, so the action layer lands first and the tools move one at a time behind the same shortcuts. gpui-component's sidebar, resizable panels, sheets and dialogs are used for the first time. Linux has no native menu bar, so it uses the in-window menu component.

The shell also depends on the accessibility decision, because the choice of toolkit determines what the frame is built from.

Verify on macOS, Wayland and X11 that no feature opens a second OS window, that Esc returns one level from everywhere, that a pointer-free pass reaches every command, and that the Mac qualification script passes with updated prompts. Revisit if learners in the pilot ask to see a reference and a tool side by side in separate windows.

Outcome (2026-12-03): accepted by the project owner. Building the shell waits for the GPUI upgrade selected under ADR-accessibility-architecture-e60c29ea, so that the frame is built once, on the framework that exposes an accessibility tree.

Implementation record (2026-12-04), appended with the project owner's agreement; the decision is unchanged. The code differs from this note's wording in two places. The rail is the studio's own element in `crates/studio/src/shell.rs`, built from plain GPUI elements with tab-list and tab roles. The in-window menu bar is the studio's own `MenuBar` in `crates/studio/src/menus.rs`, which reuses only gpui-component's popup menu, because that library's menu bar cannot be opened from the keyboard (see ADR-action-table-2d7cf870); no gpui-component sidebar, resizable panel, sheet or dialog is used yet. The nine tool windows still open as separate OS windows: practice suggestions until I-desk-home, comparison guides and drawing review until I-easel-tools, the tile, terrain and paper-screen tools until I-bench-tools, backup, restore and print until I-sheets, and the revision comparison until I-flat-file. The shell frame (I-shell-frame) was verified on screen on macOS on 2026-12-04; none of this note's checks has been run on Wayland or X11.

Desk implementation (2026-12-04, I-desk-home). Practice suggestions now share the Desk’s window, focus order and scrolling sheet. Its recent pages use the library’s rebuildable thumbnails. A library with drawings and no resume point falls back to the newest drawing’s exercise. A private Linux Wayland run verified a fresh mug lesson, a paper-page save, a returning Desk and Enter resuming the same step.

Implementation record (2026-12-04, I-bench-tools and I-sheets). Tile preview, terrain profile and paper screens now mount on the Bench. The lesson shortcuts and the portfolio open the same tools there. Escape returns focus to the tool's button. Backup, restore and the printable document exports use gpui-component's modal Sheet. The sheet keeps the invoking room in view, confines Tab to its controls and restores focus on Escape. Both export workflows retain native file pickers. Reopening a restored library builds the same studio root as startup, including the Linux menu.

The 980 × 720 private Wayland run exercised the three Bench tools, fine and coarse tile movement and the terrain check. A separate Linux run saved an exercise document by keyboard and returned to the original lesson. With an unsaved drawing open, the archive sheet exported a ZIP, restored it into a fresh directory and declined to switch sketchbooks. The macOS installation and Safari print qualification for these sheets still requires a Mac.

Easel implementation (2026-12-04, I-easel-tools). Pencil comparison and drawing review share the studio stage. Opening a saved page temporarily moves from the Flat file to the Easel. Escape restores the selected sketchbook page and its invoking control. A private Wayland session exercised landmark keys, the paper-only comparison, the authored mug review with no vision pack and the return to the same lesson step. Reopening a saved paper comparison with Enter after Escape confirmed focus restoration.

Light table implementation (2026-12-04, I-light-table). Two selected drawings open on the Easel. Split clips the earlier photograph at an adjustable divider, onion skin superimposes the later photograph at adjustable opacity, and blink switches instantly between the two. Reduced motion selects blink on entry and every change is learner-driven. Mixed and paper-only pairs show their page references alongside any available photograph. Authored reflection and the optional local model remain available for two studies of the same skill. Private Wayland runs exercised all three views and returned focus to the selected pair. The keyboard-only run selected two drawer tiles with Tab and Enter, switched each mode, returned to the same focused tile with Escape and opened the pair again with Enter. [Wayland captures of split, onion skin, blink and two paper pages](../../evidence/studio/light-table.webp)

File-drop implementation (2026-12-04, I-drop-modality). All windows and restored sketchbooks mount the same input shell. Its file-drag handling restores hover after keyboard input on the pinned GPUI. A private Wayland session exercised external file offers in the record form and a populated Flat file, including a rejected file and two saved photo attempts. The package prompt covers the corresponding Finder check. [Protocol and reproduction](../../evidence/linux-studio-qualification.md#file-drops-after-keyboard-use)


Installed shell exit (2026-12-04, I-shell-exit). The optimized full Linux package reopened saved page 1 on the Desk. Continue lesson resumed the mug at step 2. F8 showed its across-desk instruction and Escape restored the lesson. The native accessibility tree contained one top-level studio frame at each of 18 observed transitions, including the three Bench tools and the archive and print sheets. Escape from each Bench tool restored focus to its own button. The Mac script now prompts for the corresponding keyboard walk. [Installed qualification](../../evidence/linux-studio-qualification.md#installed-redesign-footing-and-studio-shell)

Desk and Easel refinement (2026-12-05). The Desk offers one action when the resume point and suggested study open the same exercise. It retains the reason and duration with that action. When the suggestion opens a different step of the same lesson, its headline identifies that step. Recent drawings precede other suggestions. On the Easel, practice, revision, self-check and independent steps put Record drawing in the footer. Other steps keep recording in More. Both routes use the existing record form and capture the same exercise provenance. [Native Desk and practice checks](../../evidence/december-desk-and-practice.md)

The room that launches a drawing or project tool supplies its return destination. A learner can save a drawing, read its receipt and continue on the same exercise. The Desk, catalog and pin-up share a next-study calculation against the installed pack. [Learning journey redesign](../../reviews/2026-12-05-learning-journey.md)
