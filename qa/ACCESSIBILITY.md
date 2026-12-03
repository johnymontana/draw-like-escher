# Keyboard and reading checks

From the drawing desk, press **F2** for presentation controls. **Control/Command +** and **Control/Command −** adjust the studio text from 100% through 200%, and **Control/Command 0** restores 100%. The studio remembers type size and reduced motion for the next launch. With reduced motion enabled, **Space** advances a worked example one still at a time. **H** reveals or hides the current example. **R** opens its quiet full-screen reference and **Escape** returns to the drawing. **Page Up** and **Page Down** scroll the lesson or sketchbook. In a short window or at large type, the actions scroll with the lesson. Smaller screens stack the two study panels.

Every shortcut is a named action bound in a key context. [KEYBOARD_ACTIONS.md](KEYBOARD_ACTIONS.md) lists each action, its keys and its context. The table is generated from `crates/studio/src/keymap.rs`, and `cargo test -p drawing-studio` fails when it is stale. The sketchbook, record form, portfolio and skill evidence answer the same global keys as the lesson: **B** sketchbook, **L** all lessons, **S** record a drawing, **F1**, **F2**, the text-size keys, **Page Up**, **Page Down** and **Escape**. **P** opens the portfolio and **E** opens skill evidence from any desk screen. Letters typed into a text field stay in the field.

A letter now means one thing in every window. These shortcuts changed:

| Window | Before | Now | Why |
| --- | --- | --- | --- |
| Comparison guides | R reveals the check | **Enter** reveals the check | R opens the reference view in the lesson |
| Terrain profile | R checks crossings | **Enter** checks crossings | R opens the reference view in the lesson |
| Practice choices | S shows another choice | **Down** shows another choice | S records a drawing; in the terrain profile it records a path |
| Practice choices | R tries a delayed revisit | **D** tries a delayed revisit | R opens the reference view in the lesson |
| Practice choices | B opens the lesson catalog | **L** opens the lesson catalog | B opens the sketchbook and L opens all lessons everywhere else |
| Desk screens | Only Escape, F1, F2, text size and paging worked; B only on portfolio and evidence; P and E only in the sketchbook | All global keys, plus P and E on every desk screen | Desk screens follow the lesson's keys |

Every other window closes with **Escape** or the platform close shortcut: **Command–W** on Mac, **Control–W** on Linux. These windows are sketchbook archives, print export, review a drawing, compare two studies, paper screens, comparison guides, terrain profile, tile preview and practice choices. Escape and the close shortcut also work from inside a text field. The close shortcut is File > Close Window, so in the main window it closes the studio as well. **Tab** and **Shift–Tab** move through each window's buttons and fields. **Enter** or **Space** activates the focused button. Each button shows the focus border, fill and underline, and a control that takes focus scrolls into view. A toggle such as "Inspect center seam" keeps focus when its label changes. When a focused button removes itself, as "Reveal comparison" does, focus returns to the window. No control is outlined until the next Tab, which starts again at the first control. Each window opens with focus on the window rather than on a control. Enter and the letter keys keep their window meanings until you Tab to a button.

Press **F1** in a lesson or sketchbook for the local screen-reader view. Some Macs require **Fn–F1**. The system browser opens a private local HTML file with stage headings, authored image descriptions, the active drawing criterion, and links to the two selected studies. Return to the native window for editing and press F1 again for its latest content. Opening a new reading view replaces the previous temporary document. The terminal, browser, and app can all run disconnected.

## Qualify a desktop

1. With networking disabled, start in a fresh library. Use Right to step to a paper exercise. Press S. Check that the notebook page field has focus and holds the next page number. Tab to the observation line and record a specific observation. Tab on to Choose photo and More details, and open More details to edit the caption. Press Control–Enter on Linux or Command–Enter on Mac. Read both the caption and page number in the sketchbook. Escape back to the lesson and check that the next arrow key advances one stage. Tab to a button and activate it with Enter. Verify the focus border and text underline. Press B, then P, E and B again, then L, and check that each desk screen and the catalog open. Press Escape to return to the lesson.
2. Set type to 200%. Test both a short window and a maximized one. Scroll through the complete prompt, criterion, reference and actions. Return to the sketchbook and check both study panels. Quit and reopen to confirm the size setting.
3. Enable reduced motion, advance to a worked example and press Space. Leave it open for six seconds. It should stay on that still until the next command. Hide and restore the example, open the quiet reference and return. Check that a window started in full-screen mode stays full-screen after leaving quiet view.
4. On Linux, start Orca and open the local reading view in a browser with AT-SPI support. On macOS, start VoiceOver and use Safari. Navigate the headings, named example images and both comparison links. State which landmark and which saved page the screen reader announced. Return to Studio, change the comparison, reopen the reading view and repeat. Keep private drawings out of the report.
5. Do not use a pointer for this step. Press K on a lesson, Tab to the path field and type a new HTML path. Tab to **Save print document** and press Enter, then close with Command/Control–W. From the sketchbook, Tab to **Backup / restore** and press Enter. Type a new ZIP path, Tab to **Export backup** and press Enter. Type an empty folder path, Tab to **Restore backup** and press Enter, then press Escape. On the mug lesson press C. Type a drawing path and an intent, Tab to **Try experimental review** and press Enter, then Tab to **Return to drawing**. Check that the window scrolls to keep it in view, then press Escape from a text field. In each other window, Tab through every control, check the focus style, and close it with each key.
6. Record the OS version, renderer, resolution, display system, browser and screen-reader version, commands attempted, announced names, and any missing or unreachable control. Record native-window access separately from the browser reading view. The pinned GPUI release exposes keyboard focus and canvas rendering. The semantic reading surface is the local browser document.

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
