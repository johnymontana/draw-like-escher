# Keyboard and reading checks

In any room, press **F2** for the display controls. **Control/Command +** and **Control/Command −** adjust the studio text from 100% through 200%, and **Control/Command 0** restores 100%. The studio remembers type size, the reduced motion setting and the look for the next launch. The look is a radio group named **Look** in the display controls: **Daylight** (the default), **Dim**, **High contrast**, or **Match system**, which follows the system's light or dark appearance with daylight or dim. Dim and high contrast are proposals that await the project owner's decision (I-themes); daylight is the accepted look. Nothing in the studio moves on its own. A step's technique demonstration plays only when asked: **D** moves focus to it, **Space** plays and pauses, **Left** and **Right** step one stroke, **Shift+Left** and **Shift+Right** scrub, **Home** and **End** go to the start and end, and **Up** and **Down** change speed between a quarter and full speed. With reduced motion on, a demonstration shows its declared stills, each with its text step, and Left and Right step between them; the display controls say so beside the setting. The reading view and the printed card show every demonstration as its stills with their text steps. **Space** advances a worked example one still at a time. **H** reveals or hides the current example. **R** dims the window to its reference (lamp mode) and **Escape** returns to the drawing. **Page Up** and **Page Down** scroll the lesson or sketchbook. In a short window or at large type, the actions scroll with the lesson. Smaller screens stack the two study panels.

The main window is one window with four rooms on a rail at its left edge: the **Desk**, the **Easel** (the lesson, the catalog and the record form), the **Flat file** (the sketchbook, portfolio and skill evidence) and the **Bench** (the workshop tools). The rail's rooms are tabs with a name, an icon and a selected state; the selected room is also filled, set in bold and marked by a bar at the window's edge. **Tab** reaches the rail first, then the room, then the room's actions. **Command–1** to **Command–4** (Control on Linux) show the rooms, and the Go menu lists them. A breadcrumb at the top of the room, such as "Easel › All lessons › The shape inside a handle", names where you are. **Escape** goes back one level: from portfolio or skill evidence to the sketchbook, from the record form, lamp mode or the More tray to the lesson, and from the lesson to the catalog. On a room's first screen (the Desk, the Bench, the sketchbook or the catalog) Escape moves focus to that room on the rail, where it stops. The first launch opens on the mug lesson; a launch that finds a saved place opens on the Desk.

Every shortcut is a named action bound in a key context. [KEYBOARD_ACTIONS.md](KEYBOARD_ACTIONS.md) lists each action, its keys and its context. The table is generated from `crates/studio/src/keymap.rs`, and `cargo test -p drawing-studio` fails when it is stale. The sketchbook, record form, portfolio and skill evidence answer the same global keys as the lesson: **B** sketchbook, **L** all lessons, **S** record a drawing, **F1**, **F2**, the text-size keys, **Page Up**, **Page Down** and **Escape**. **P** opens the portfolio and **E** opens skill evidence from any desk screen. Letters typed into a text field stay in the field.

The table lists the default keys. Under **Display → Keyboard shortcuts**, turn off unmodified letter shortcuts or enter two letters and choose **Swap keys**. A swap applies in every room and survives restarting the studio. Hold **?** in a room to see its current keycaps, then release it to return to the drawing. **Help → Keyboard Shortcuts** lists the active bindings. Test with a disposable learner directory so the test preserves the learner’s keyboard layout.

A letter now means one thing in every window. These shortcuts changed:

| Window | Before | Now | Why |
| --- | --- | --- | --- |
| Comparison guides | R reveals the check | **Enter** reveals the check | R opens the reference view in the lesson |
| Terrain profile | R checks crossings | **Enter** checks crossings | R opens the reference view in the lesson |
| Practice choices | S shows another choice | **Down** shows another choice | S records a drawing; in the terrain profile it records a path |
| Practice choices | R tries a delayed revisit | **D** tries a delayed revisit | R opens the reference view in the lesson |
| Practice choices | B opens the lesson catalog | **L** opens the lesson catalog | B opens the sketchbook and L opens all lessons everywhere else |
| Desk screens | Only Escape, F1, F2, text size and paging worked; B only on portfolio and evidence; P and E only in the sketchbook | All global keys, plus P and E on every desk screen | Desk screens follow the lesson's keys |

Every other window closes with **Escape** or the platform close shortcut: **Command–W** on Mac, **Control–W** on Linux. These windows are sketchbook archives, print export, review a drawing, compare two studies, paper screens, comparison guides, terrain profile, tile preview and practice choices. Escape and the close shortcut also work from inside a text field. The close shortcut is File > Close Window, so in the main window it closes the studio as well. **Tab** and **Shift–Tab** move through each window's buttons and fields. **Enter** or **Space** activates the focused button. A focused control shows a 2 px dark blue ring. The ring takes the place of the 1 px border, and the control keeps its size and its label stays still. A control that takes focus scrolls into view. A toggle such as "Inspect center seam" keeps focus when its label changes. Focus is always visible:

- Print export, sketchbook archives, review a drawing, compare two studies and paper screens open with their first field or button focused.
- Comparison guides, terrain profile and practice choices open with the window focused. The window shows the same ring at its edge, and their arrow keys, Space and Enter work at once. Tab moves to the buttons. A focused button takes Enter and Space, so Space on **About equal** chooses that prediction without marking a point.
- The tile preview opens with its outlined grid focused.
- When a focused button removes itself, focus moves to the control now in its place. After **Reveal comparison**, focus moves to **Keep this note**.
- In the main window, a sketchbook header link such as **Portfolio** opens a screen that does not have that link. Focus then moves to the first control of the new screen.

The lesson footer holds **Back** and one primary action: **Next stage** on a worked-example stage that has another after it, **Finish lesson** on the last step, and **Next** everywhere else. Every other lesson command is in the **More** tray at the footer's left: Record drawing, Use this skill (on reflection steps), Print exercise, Comparison guides, Review drawing (mug lesson), and Terrain profile or Tile preview. Each is also in the menu bar with its shortcut. Labels in the main window carry no shortcuts, because the menu bar and Help > Keyboard Shortcuts list them. Only **Space** on Next stage and **←** on Back show, as keycaps. Enter or Space on **More** opens the tray and focuses its first command. Tab walks the tray before Back and the primary action. Enter runs a command and closes the tray. Escape, or a step change, closes the tray and gives focus back to **More**. The footer stays one row at 980 by 720 and at 200% text.

Press **F1** in a lesson or sketchbook for the **Reading view**, a transcript of the screen rather than screen-reader support. Some Macs require **Fn–F1**. The system browser opens a private local HTML file with step headings, authored image descriptions, the active drawing criterion, and links to the two selected studies. Return to the native window for editing and press F1 again for its latest content. Opening a new reading view replaces the previous temporary document. The terminal, browser, and app can all run disconnected.

## Qualify a desktop

1. With networking disabled, start in a fresh library. Use Right to step to a paper exercise. Press S. Check that the notebook page field has focus and holds the next page number. Tab to the observation line and record a specific observation. Tab on to Choose photo and More details, and open More details to edit the caption. Press Control–Enter on Linux or Command–Enter on Mac. Read both the caption and page number in the sketchbook. Escape back to the lesson and check that the next arrow key advances one stage. Tab to a button and activate it with Enter. Verify the focus ring and that the button's label does not move. Press B, then P, E and B again, then L, and check that each desk screen and the catalog open. Press Escape in the catalog and check that focus moves to **Easel** on the rail, then press Command–2 (Control–2 on Linux) to return to the lesson. Tab from the last footer control and check that focus reaches **Desk** on the rail, then Tab on into the room.
2. Set type to 200%. Test both a short window and a maximized one. Scroll through the complete prompt, criterion, reference and actions. Return to the sketchbook and check both study panels. Quit and reopen to confirm the size setting.
3. Press F2 and check that the reduced motion control is followed by the note that demonstrations show their stills instead of moving. With reduced motion off, open a step with a demonstration, press D, then Space: it plays, and Space pauses it. Check that Left and Right step one stroke, that Up and Down change the spoken speed, and that it stops at the end unless Repeat is on. Turn reduced motion on: the demonstration shows a still and its text step, and Left and Right step through the stills. Advance to a worked example and press Space. Leave it open for six seconds. It should stay on that still until the next command. Hide and restore the example, open the quiet reference and return. Check that a window started in full-screen mode stays full-screen after leaving quiet view.
4. On Linux, start Orca and open the local reading view in a browser with AT-SPI support. On macOS, start VoiceOver and use Safari. Navigate the headings, named example images and both comparison links. State which landmark and which saved page the screen reader announced. Return to Studio, change the comparison, reopen the reading view and repeat. Keep private drawings out of the report.
5. Do not use a pointer for this step. Press K on a lesson, Tab to the path field and type a new path for the printable page. Tab to **Save print document** and press Enter, then close with Command/Control–W. From the sketchbook, Tab to **Backup / restore** and press Enter. Type a new ZIP path, Tab to **Export backup** and press Enter. Type an empty folder path, Tab to **Restore backup** and press Enter, then press Escape. On the mug lesson press C. Type a drawing path and an intent, Tab to **Try experimental review** and press Enter, then Tab to **Return to drawing**. Check that the window scrolls to keep it in view, then press Escape from a text field. In each other window, Tab through every control, check the focus style, and close it with each key.
6. Record the OS version, renderer, resolution, display system, browser and screen-reader version, commands attempted, announced names, and any missing or unreachable control. Record native-window access separately from the browser reading view. The studio windows expose their controls, headings, images, form fields and status messages to the platform accessibility tree through AccessKit. Check with the screen reader that the step position, saves and errors are announced in the native window.

### Keyboard exit pass, 3 December 2026 (macOS only)

Build `issue/window-exits` on macOS 26.7.3 (arm64), at the default 100% text size. The run used a disposable library and synthetic drawings. Keys were posted to the studio's process, which delivers them to its key window, and each window was captured after a forced repaint. Captures are in `.studio-state/evidence/I-keyboard-exits/shots`.

| Window | Pointer-free task | Closed with |
| --- | --- | --- |
| Print export | Typed a new path, Tab to **Save print document**, Enter. The file was written, then Tab reached **Show saved file** | Escape; Command–W |
| Sketchbook archives | Exported a backup and restored it into an empty folder; Tab reached every button | Escape |
| Review a drawing | Typed drawing path and intent, tried the review without a pack and got the authored self-check. Tab scrolled **Return to drawing** into view in a 560 pt tall window | Escape from a text field |
| Compare two studies | Typed an observation, revealed the authored comparison, Tab to **Keep this note** | Escape |
| Practice choices | Tab reached **Return** and **Open foundation**; Tab did nothing here before this change | Command–W |
| Paper screens | Tab reached **Back to portfolio** with the focus style | Escape |
| Comparison guides | Tab reached **Close · Esc** with the focus style | Command–W |
| Terrain profile | Tab to **Record path · S**, Enter recorded the path and kept focus | Command–W |
| Tile preview | Arrow keys on the grid; Tab to **Inspect center seam**, Enter toggled it and kept focus | Escape; Command–W |

Not yet checked: Linux under Wayland and X11, Control–W, text at 200%, and a pass by a person using only the keyboard on an installed package. Main-window problem found during the run: activating a sketchbook header link such as **Portfolio · P** or **Practice suggestions** from the keyboard leaves focus on a link that the next screen no longer shows. After that, Tab, Escape and L do nothing in the main window until it is clicked or the studio is reopened. The secondary windows hand focus back to the window in this case. The main window does not.

### Focus repair pass, 3 December 2026 (macOS only)

Build `issue/focus-repair` on macOS 26.7.3 (arm64), at the default 100% text size. The run used a disposable library and a synthetic drawing. Keys were posted to the studio's process, and each window was captured after a forced repaint. No pointer was used. Captures are in `.studio-state/evidence/I-keyboard-exits/focus-repair/shots`.

| Window | Pointer-free task and focus seen | Closed with |
| --- | --- | --- |
| Sketchbook archives | Opened from **Backup / restore** with the archive field focused. Typed a ZIP path, then Tab to **Export backup** and Enter. The backup was written. Tab to the restore field, typed an empty folder path, Tab to **Restore backup** and Enter. The library was restored there. On close, focus returned to **Backup / restore** | Escape; Command–W after reopening |
| Print export | Opened with K, path field focused. Replaced the path, Tab to **Save print document** and Enter. The file was written and the button kept focus | Escape; Command–W after reopening |
| Foldable field guide export | Opened from the portfolio with the path field focused | Command–W |
| Review a drawing | Opened with C, drawing field focused. Typed a drawing path and an intent, Tab to **Try experimental review** and Enter. The authored self-check showed because no model pack was given. Tab scrolled **Return to drawing** into view. Shift–Tab returned to the pack field | Escape from a field; Command–W after reopening |
| Compare two studies | Opened from **Review revision** with the observation field focused. Typed an observation, Tab to **Reveal comparison** and Enter. Focus moved to **Keep this note**, and the next Tab reached **Dismiss** | Escape; Command–W after reopening |
| Practice choices | Opened with the window ring. Tab reached **Return · Esc**, then **Open foundation · Enter** | Escape |
| Paper screens | Opened with **Back to portfolio** focused | Escape |
| Comparison guides | Opened with the window ring. Arrows and Space marked A. Tab to **About equal** and Space chose the prediction. No point was marked | Escape; Command–W after reopening |
| Terrain profile | Opened with the window ring. Tab to **Record path · S** and Enter ran that button only. Crossings were not checked | Command–W |
| Tile preview | Opened with the grid outlined. Right and Enter added a point, and Tab reached **New outline** | Escape |

In the main window, Enter on **Skill evidence · E** and on **Portfolio · P** in the sketchbook header moved focus to **Display · F2** on the new screen. Tab went on to **Backup / restore**. Focusing **Display · F2** in the lesson header moved neither the label nor the header rule.

Command–W was also sent twice while another application was in front. Each time it closed the main window, not the secondary window that had just opened. With the studio in front, Command–W closed the secondary window every time. Not yet checked: Linux under Wayland and X11, Control–W, text at 200%, and a pass by a person using only the keyboard on an installed package.

### Lesson footer pass, 3 December 2026 (macOS only)

Build `issue/footer-focus` on macOS 26.7.3 (arm64), in a 980 by 720 window, at 100% and at 200% text. The run used a disposable library. Keys were posted to the studio's process and no pointer was used. Captures are in `.studio-state/evidence/I-primary-action`. At both sizes, all 11 mug steps, the record form and the lesson close were captured. At 200% the page was scrolled to the footer with Page Down. On every step the footer was one row: **More** on the left, then **Back ←** and the primary action. The footer never covered the stage or the self-check card. Tab reached **More**, and Enter opened the tray with **Record drawing** focused. The tray listed Use this skill on step 10. Escape closed it with **More** focused. Enter on **Record drawing** opened the record form, and Escape returned to the lesson with **More** focused. Right, pressed with the tray open, moved to the next step, closed the tray and left **More** focused. Labels quoted in the earlier pass records above are as they were then. **Portfolio · P**, **Skill evidence · E** and **Display · F2** now read **Portfolio**, **Skill evidence** and **Display**. Not yet checked: Linux under Wayland and X11.

### Main-window focus pass, 3 December 2026 (macOS only)

Build `issue/footer-focus` on macOS 26.7.3 (arm64), in a 980 by 720 window, at 100% text and at 200%. The run used a disposable library and a synthetic drawing. Keys were posted to the studio's process and no pointer was used. Captures are in `.studio-state/evidence/I-main-focus`. Each screen change below left one control outlined without Tab:

| Change | Control outlined |
| --- | --- |
| Lesson opened, and each step change by Right, Space or Shift–Space | The primary action (**Next**, **Next stage** or **Finish lesson**) |
| Space on **Next stage** at the last stage of the worked example | **Next**; the step did not change |
| B, then Escape | **Display** in the sketchbook, then the lesson control that had focus before B |
| S | The notebook page field of the record form |
| Command–Return to save | **Display** in the sketchbook, which said the drawing was saved |
| P, E and B in the sketchbook | **Display** in the portfolio, skill evidence and sketchbook |
| Escape from the sketchbook | The lesson control that opened the record form |
| Right past the last step | **Record drawing** in the lesson close |
| Enter on **Hide example** | **Show example**, under its new label |

In the lesson close, Tab from **Record drawing** went through **Back** and the header to the three next-step cards. The cards scrolled into view as they took focus. At 200% the whole page scrolls. Shift–Tab from the primary action to **More** scrolled the footer into view. At this size the primary action is focused when a step opens, but it sits below the fold, so the outline is not visible until Tab or Page Down. R was pressed in three places: with **Print exercise** focused in the open tray, with **Back** focused, and with **Reference view** focused. Each time Escape left lamp mode and gave focus back to the same control. In the tray case, the tray stayed open. Escape then closed the tray.

With the studio in front, V opened Pencil comparison, and Command–W closed that window and left the main window open. This was done twice. A unit test checks the window that Close Window acts on: the active window, or else the studio's frontmost window. With neither, it acts on no window and never falls back to the first window opened. The catalog keeps focus on the window root, as before, so Enter opens the selected lesson.

Not yet checked: Linux under Wayland and X11, Control–W, and Command–W while another application is in front.

### Plain-language pass, 3 December 2026 (macOS only)

Build `issue/words-names`. Labels quoted in the pass records above are as they were then. Button labels in the catalog and the tool windows no longer carry shortcuts, as the lesson footer's labels did not: **Close · Esc** now reads **Close**, **Record path · S** reads **Record path**, **Return · Esc** reads **Return**, **Open foundation · Enter** reads **Open foundation**, and **Open lesson ↵**, **Independent prompt · I**, **Worked example · E**, **Use this skill · G**, **Previous selection · Backspace** and **Return to drawing · Esc** in the catalog lose their keys. The F1 view is named **Reading view** in the display controls and in Help. Not yet checked: Linux under Wayland and X11.

### Accessible names pass, 3 December 2026 (macOS only)

Build `issue/words-names` on macOS 26.7.3 (arm64), in a 980 by 930 window at 100% text. The run used a disposable library and a synthetic page photo. No keys or pointer were used, except where noted below. The probe in `spikes/a11y/axprobe` read the accessibility tree and pressed controls and set fields through accessibility actions alone. It logged announcement notifications. Tree dumps and logs are in `.studio-state/evidence/I-a11y-names/dumps`. Before this change the main window exposed an empty tree (`dumps/baseline`).

- **Every control has a name and role.** The shared helpers in `accessibility.rs` take a name and assert that it is not blank. A test fails when a text field has no label, or when a control outside those helpers takes focus. Toggles such as **More**, **Display**, **Show left** and the skill evidence filters are check boxes with a value. Lesson rows, predictions and review answers are radio buttons in named groups. Buttons that repeat on each drawing carry its title, as in "Review drawing: The shape inside a handle, 1st attempt · p. 12 · today".
- **Each screen has headings.** The lesson, record form, sketchbook, portfolio, skill evidence, catalog, lesson close and every tool window have a level 1 title. Sections and drawings use levels 2 and 3. The step position ("Practice · Step 1 of 11 · 3 minutes") is a status.
- **Images have text alternatives.** The reference art carries its authored description, and page photos read "Photo of the page", followed by the drawing's title. The comparison guides, terrain plan and profile, tile grid and tile preview describe their marks and cursor. The cursor is given as a share of the width and height, for example "10% of the way east and 50% of the way south".
- **Changes are announced.** These were logged as announcements: each step change from Step 1 to Step 11, then "Lesson complete"; "Drawing saved to your sketchbook."; "Check answered."; the print and tool-window status lines. Error lines use the same status region, but no error was raised in this run.
- **Record form by accessibility alone.** The form is a landmark named "Record your drawing". The notebook page, observation, caption and photo path are named text fields. The probe set their values and pressed **Save drawing**, and the sketchbook announced the save. A second drawing with a photo, the self-check answer, a portfolio edition and filter, skill evidence and all secondary windows were reached the same way.
- **Pressing a control off screen.** An accessibility press focuses the control and waits up to 1.5 seconds for it to scroll fully into view. It then clicks its centre. GPUI's own press clicks where the control was last drawn, and missed controls that had scrolled away.

The hill lesson sits below the fold of the catalog list. A press on its row did not land, because the row did not scroll into view. Arrow keys posted to the studio's process selected it instead. This is listed as follow-up work. Not yet checked: listening with VoiceOver, Linux with Orca over AT-SPI under Wayland and X11, and a pass by a screen-reader user on an installed package.

### Catalogue topics, 3 December 2026 (macOS only)

Build `issue/format2` (I-catalogue-topics) on macOS 26.7.3 (arm64), in a 980 by 752 window and a 620 by 720 window at 100% text, with a disposable library. The catalogue lists lessons under six topic headings, Foundations first. Each topic is a group named by its title, holding a level 2 heading and the topic's lessons as radio buttons. Up and Down move through the lessons in the order shown, crossing from the last lesson of one topic to the first of the next, and the list scrolls the selection into view with its topic heading when it leads the topic. Stepping down from the first lesson selected all 30 in catalogue order. The catalogue's reading view and the printed lesson list use the same headings and order.

The follow-up above is fixed. The catalogue list is now the scroll area its rows scroll into view in. A main-window control keeps its last painted place across frames, recorded as the part that its scroll area does not clip. A press therefore waits until the row has scrolled into view and clicks it there. Before, it clicked where the row had been drawn while hidden. The probe pressed all 30 lesson rows by name, from the last to the first. Each press selected its lesson, including the hill lesson and the atlas below the fold. Records are in `.studio-state/evidence/I-catalogue-topics` (`ax-press-every-lesson.txt`, `keyboard-down-order.txt`, `dumps/`, `shots/`). Not yet checked: VoiceOver, and Linux with Orca over AT-SPI under Wayland and X11.

### In-window menu bar keyboard pass, 3 December 2026 (macOS only)

Build `issue/kit-menus` on macOS, in a 980 by 720 window at 100% text, with `DLE_STUDIO_INWINDOW_MENU=linux` so the main window shows the Linux menu bar and layout. The run used a disposable library. Keys were posted to the studio's process only, and the probe in `spikes/a11y/axprobe` read the accessibility tree. No pointer was used. Captures, tree dumps and the walk log are in `.studio-state/evidence/I-menu-keyboard`.

- **Opening.** With focus on **Next**, F10 opened File with **Record Drawing…** highlighted, and F10 again closed it. Alt with a menu's first letter opened that menu: Alt–L Lesson, Alt–C Catalog, Alt–H Help, also from inside the notebook page field. The letters are underlined while a menu is open; the bar also underlines them while Alt is held, which the key-posting tool could not show. In the macOS layout (`DLE_STUDIO_INWINDOW_MENU=1`), F10 opened Drawing Studio, Left wrapped to Help and Alt–W opened Window. With the native macOS menu, F10 and Alt–F do nothing.
- **Moving.** Right and Left opened the neighbouring menu. A scripted walk (`walk.log`) pressed Down through every menu and read the highlighted item from the tree each time. It reached every item in all eight menus, and every item of the Follow Prerequisite, Move Cursor and Predict submenus, entered with Right and left with Left. Down wraps from the last item to the first. In the first walk, one Down in the Lesson menu was not seen; a second walk of that menu reached all eleven items in order.
- **Running and leaving.** Enter on Lesson > Next Step moved the lesson to step 2. Enter on File > Record Drawing… opened the record form with focus in the notebook page field. Escape closed the menu and gave focus back to where it was before the menu opened: **Next**, with its ring, or the notebook page field, where typing went on.
- **Names.** The bar is an `AXMenuBar` named "Menu bar". Each title is a named `AXMenuItem`, which reports whether its menu is open and its Alt shortcut, and offers a press. An accessibility press on Help opened the Help menu. The open menu is an `AXMenu` named after its title, with each item a named `AXMenuItem` and the highlighted one `AXSelected`.

Secondary windows still have no menu bar; their commands are on their own buttons and keys. Not yet checked: Linux under Wayland and X11 with no pointer, as the issue requires (F10 and Alt letters through the desktop's input methods and window manager), and Orca announcing the menus.

### One-window shell pass, 3 December 2026 (macOS only)

Build `issue/shell` (I-shell-frame) on macOS 26.7.3 (arm64), in a 980 by 720 window (980 by 752 with the title bar) at 100% and 200% text, with a disposable library and one synthetic drawing. Keys were posted to the studio's process only; the probe in `spikes/a11y/axprobe` read the tree and pressed one rail item. No pointer was used. Captures and tree dumps are in `.studio-state/evidence/I-shell-frame` (`shots/`, `dumps/`).

- **Rooms.** The rail is an `AXTabGroup` named "Rooms" with four `AXTabButton` items, Desk, Easel, Flat file and Bench, whose value is true for the room on show. The breadcrumb is a group named "You are here". An accessibility press on **Bench** showed the Bench. The first launch in a fresh library opened on the mug lesson in the Easel; the next launch, after one step, opened on the Desk with **Continue lesson** focused, and Enter on it returned to step 2.
- **Focus order.** From **Next**, Tab reached Desk, Easel, Flat file and Bench on the rail, then **Display** in the room. Shift–Tab from **Display** reached Bench, then Flat file, and Enter there showed the sketchbook with focus left on **Flat file**.
- **Escape.** Lesson → catalog → **Easel** on the rail. Portfolio → sketchbook → **Flat file** on the rail. Record form → lesson. Lamp mode → lesson, with the rail and breadcrumb back. Bench and Desk → their rail item. Right on the Desk did not move the lesson.
- **Keys.** Command–1 to Command–4 showed each room; with `DLE_STUDIO_INWINDOW_MENU=linux`, Alt–G opened Go with the four rooms and their Control shortcuts, and Down, Down, Enter showed the Flat file. B, L, S, P and E work as before from any room; S from the Desk opens the record form on the Easel.
- **200% text.** Every room, the lesson, the catalog, the sketchbook and the record form were captured at 200% in 980 by 720. The rail labels and the breadcrumb wrap inside the window. The lesson scrolls as one page under the fixed rail and breadcrumb. The catalog is cramped: its header buttons and key hint wrap, and its lesson sheet shows only the skill line above the fold. Up, Down, Enter and I work, and the sheet scrolls with the wheel. Before the rail, the same window showed the lesson title too (`shots/b1-baseline-200-catalog.png`).

The nine tool windows still open as their own windows: the Bench and the Desk link to the tile preview, terrain profile, paper screens and practice suggestions. Not yet checked: Linux under Wayland and X11 (rail, Control–1 to Control–4, Escape levels and focus order with no pointer), VoiceOver listening, and Orca over AT-SPI.

## Across-the-desk reading

On the Easel, press F8 or choose **View → Across the Desk**. The current instruction uses 48 logical pixels at the default text size and 96 at 200%. Enter activates the single Next control. F8 or Escape returns to the regular lesson at the step now on screen.

On December 4, 2026, the Linux Wayland keyboard pass opened the mug lesson at step one, advanced to the handle instruction, returned to that same step and repeated the check at 200%. A physical one-metre reading check on a 13-inch laptop remains open. [Default size](../docs/evidence/studio/across-desk.webp) · [200%](../docs/evidence/studio/across-desk-200.webp)

At 980 by 720 and 200% text on Linux Wayland, D brought the mug demonstration plate into view. Tab then revealed the scrubber and Previous still. Escape returned focus to the lesson footer. With Display open and reduced motion on, the pressure ramp's final still showed both navigation buttons and “Still 5 of 5” on one row. Display settings scroll separately so the lesson controls remain reachable. Reopening a copy of the earlier mug library restored step two and all three saved pages. [Focused demonstration](../docs/evidence/studio/demo-focus-200.webp) · [Pressure ramp with Display open](../docs/evidence/studio/pressure-ramp-200.webp)


### Native accessible actions, 4 December 2026 (Linux Wayland)

The pinned GPUI studio was exercised through an isolated AT-SPI registry with a disposable learner library. The probe called the named control's `click` action, read the updated tree and subscribed to `object:announcement`. The regular lesson window was 900 × 740. The Bench test used 600 × 430.

- From All lessons, the last radio button, **An atlas of one square block**, was selected by name while below the fold. Its updated AT-SPI state was checked.
- On the Desk, **Start this study** opened the suggested exercise. In a second library containing a fictional reader observation, the Desk exposed the earlier study, its line-weight rationale and the quoted observation. **Try the short exercise** opened the recommended exercise and its lesson slider.
- AT-SPI reported the studio frame inactive. Pressing **File** and **Record Drawing…** opened the record form. Pressing the named details button exposed the advanced photo path and caption fields.
- In the form, dropping a text file posted an `object:announcement` giving the PNG/JPEG requirement. The same words were exposed by a status bar.
- In Tile preview, three Page Downs moved **New outline** above the viewport. An accessible press cleared all ten sample boundary points. An accessible press on **Outline grid** marked the cursor's top-left point.

The compositor can suspend frames for a fully covered window. A request to activate the window lets GPUI draw the next tree when the desktop grants it. Until then, assistive technology sees the last completed frame and changes to live regions wait for a repaint. The inactive-frame test exercised action delivery on Wayland. A current macOS tree/action capture with a fully covered window, VoiceOver listening and a screen-reader participant remain external follow-ups. [Recorded AT-SPI actions and results](../docs/evidence/studio/atspi-actions.json)
