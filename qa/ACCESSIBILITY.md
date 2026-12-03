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

Press **F1** in a lesson or sketchbook for the local screen-reader view. Some Macs require **Fn–F1**. The system browser opens a private local HTML file with stage headings, authored image descriptions, the active drawing criterion, and links to the two selected studies. Return to the native window for editing and press F1 again for its latest content. Opening a new reading view replaces the previous temporary document. The terminal, browser, and app can all run disconnected.

## Qualify a desktop

1. With networking disabled, start in a fresh library. Use Right to step to a paper exercise. Press S. Check that the notebook page field has focus and holds the next page number. Tab to the observation line and record a specific observation. Tab on to Choose photo and More details, and open More details to edit the caption. Press Control–Enter on Linux or Command–Enter on Mac. Read both the caption and page number in the sketchbook. Escape back to the lesson and check that the next arrow key advances one stage. Tab to a button and activate it with Enter. Verify the focus border and text underline. Press B, then P, E and B again, then L, and check that each desk screen and the catalog open. Press Escape to return to the lesson.
2. Set type to 200%. Test both a short window and a maximized one. Scroll through the complete prompt, criterion, reference and actions. Return to the sketchbook and check both study panels. Quit and reopen to confirm the size setting.
3. Enable reduced motion, advance to a worked example and press Space. Leave it open for six seconds. It should stay on that still until the next command. Hide and restore the example, open the quiet reference and return. Check that a window started in full-screen mode stays full-screen after leaving quiet view.
4. On Linux, start Orca and open the local reading view in a browser with AT-SPI support. On macOS, start VoiceOver and use Safari. Navigate the headings, named example images and both comparison links. State which landmark and which saved page the screen reader announced. Return to Studio, change the comparison, reopen the reading view and repeat. Keep private drawings out of the report.
5. Record the OS version, renderer, resolution, display system, browser and screen-reader version, commands attempted, announced names, and any missing or unreachable control. Record native-window access separately from the browser reading view. The pinned GPUI release exposes keyboard focus and canvas rendering. The semantic reading surface is the local browser document.
