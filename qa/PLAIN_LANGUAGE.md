# Plain-language string inventory (I-plain-language)

Learner-facing text that showed slugs, version labels, file names, pixel sizes, coordinates or shortcut keys, and what it says now. Slugs such as `mug`, `first-draft` and `negative-space` stay in the library and the lesson pack; only the words on screen changed. Button labels in the main window, the catalog and the tool windows carry no shortcuts: the menu bar and Help > Keyboard Shortcuts list them, and a test (`labels_carry_no_shortcuts` in `accessibility.rs`) fails when a label ends in one.

| Screen | Before | Now | Source |
| --- | --- | --- | --- |
| Display controls (F2) | Screen-reader view | Reading view | `accessibility.rs` |
| Display controls (F2) | Reduced motion on / off, with no effect | The same toggle, followed by "With reduced motion on, demonstrations show their stills, each with its text step, instead of moving, and the studio clock shows its time in words, without the draining arc." | `accessibility.rs` |
| Menu bar, Help | Screen-Reader View | Reading View | `menus.rs` |
| Keyboard table | Open the local screen-reader view in the browser | Open the reading view, a transcript of the screen, in the browser | `keymap.rs` |
| Reading view | Lesson version 1. Current stage 2 of 11. | You are on step 2 of 11. | `accessibility.rs` |
| Reading view | Stage N · Worked example (navigation and headings) | Step N · Worked example, as on the lesson screen | `accessibility.rs` |
| Reading view | Keyboard notes: "enter a notebook and page number", "reduced motion" | Describes the footer and its More tray, the record form's pre-filled page and one-key save, answering the check later, and the lesson close | `accessibility.rs` |
| Reading view, sketchbook | mug, version 1, exercise first-draft. | Drawn at Step 1 · Practice. | `study.rs` |
| Sketchbook card | Notebook · 4 under a title that already ends "· p. 4" | Removed; the title carries the page | `study.rs` |
| Sketchbook card | Choose a drawing below. (also when there is only one drawing) | "Record another drawing of this lesson to compare it here." with fewer than two drawings; otherwise "Choose a drawing from the list below." | `study.rs` |
| Sketchbook | Skill · negative-space | Both practise Negative space | `study.rs` |
| Sketchbook | These drawings check negative-space and contour. | These drawings practise Negative space and Contour. | `study.rs` |
| Record form | photo.png (the chosen file's name); photo.png · not found yet | Page photo added; The photo is not there yet. Choose it again or drop it here. | `study.rs` |
| Skill evidence row | the caption, then mug · v1 · first-draft · Self-review · Unreviewed, then Notebook · 4 | The drawing's title (with its page), then Step 1 · Practice · Not checked yet (or the source and finding once checked) | `evidence.rs` |
| Portfolio row | 2026-12-03 · mug · v1 · negative-space, then Notebook · 4 | 3 December 2026 · Negative space · Step 1 · Practice; the title carries the page | `portfolio.rs` |
| Portfolio filters | Skill · negative-space, Project · escher-project, and slug choices | Skill: Negative space, Project: (the project lesson's title), and titled choices | `portfolio.rs` |
| Portfolio | Edition · 1 studies | Edition · 1 study | `portfolio.rs` |
| Compare two studies | Shared skill · negative-space | Both practise Negative space | `revision.rs` |
| Compare two studies | Paper page · 4 under a title that ends "· p. 4" | Removed | `revision.rs` |
| Compare two studies | Local vision pack path (optional); "Enter the path to the installed vision-pack.json …"; Experimental local comparison · (model name) | Local coach model (optional); "Choose the local coach model file to compare the photographs."; Experimental comparison by the local coach | `revision.rs` |
| Review a drawing | Window label from the raw caption, such as "Mug · first-draft" on older drawings | The drawing's title as in the sketchbook | `coach.rs`, `study.rs` |
| Review a drawing | Local vision pack (vision-pack.json), Choose pack | Local coach model (optional), Choose model | `coach.rs` |
| Review a drawing | Local suggestion · (model name); Kept suggestion · (model name) | Suggestion from the local coach; Kept suggestion | `coach.rs` |
| Review a drawing | Attach revision · (raw caption) | Attach revision: the drawing of 3 December, 14:05, page 4 | `coach.rs` |
| Comparison guides | Original raster orientation · 600 × 360 px · fitted view · … | The whole picture, as it was drawn. (or "Enlarged twice around your marks.") The arrow keys move the cursor; Space marks a point. | `guides.rs` |
| Comparison guides | B is 12.0 source pixels left of the vertical through A. | B is 0.20 × AB left of the vertical through A. | `guides.rs` |
| Comparison guides | Close · Esc, Reveal check · Enter, Dismiss and repeat unaided · H, Change zoom · Z, Start again · N | Close, Reveal check, Hide the check and repeat unaided, Change zoom, Start again | `guides.rs` |
| Terrain profile | Close · Esc, West–east · W, New path · N, Check crossings · Enter, Record path · S, Copy recorded profiles · C | Close, West to east, New path, Check crossings, Record path, Copy recorded profiles | `terrain.rs` |
| Practice choices | Open foundation · Enter, Open earlier study · E, Try the short exercise · Enter, Open the project · P, Return · Esc, Show another choice · ↓, Try a delayed revisit · D, Open the original study · O, Choose any lesson · L | The same labels without the keys | `suggestions.rs` |
| Catalog | Open lesson ↵, Independent prompt · I, Worked example · E, Use this skill · G, Previous selection · Backspace, Return to drawing · Esc; prerequisites as "Title · 1" | The same labels without the keys; prerequisites by title | `browser.rs` |
| Print exercise card | Drawing Studio · Exercise card · version 1, then the step slug (first-draft) | Drawing Studio · Exercise card, then Step 2 · Worked example (or Independent drawing) | `printing.rs` |
| Print exercise card | Suggested file mug-card.html | The shape inside a handle - exercise card.html | `printing.rs` |
| Print edition | Study 1 · mug · v1 · first-draft, the raw caption as heading and image text, Notebook · 4 | Study 1, the drawing's title with its calendar date (not "today") and page | `printing.rs`, `portfolio.rs` |
| Print edition | Suggested file sketchbook-edition.html | Sketchbook edition.html | `printing.rs` |
| Print warm-up drill sheet | Suggested file warm-up-drills-4821.html | Warm-up drill sheet 4821.html (the sheet number printed on the sheet) | `printing.rs` |
| Desk, when the resume point no longer matches | The saved lesson version is unavailable. Your drawings remain in the sketchbook. | The step you stopped at is no longer in this lesson, so it starts from the beginning. Your drawings are still in your sketchbook. | `study.rs` |
| Sketchbook card, Revisit lesson | The saved lesson version is unavailable. The original drawing and criterion are preserved here. | The step this drawing was made at is no longer in the lesson. The drawing and its check are kept here. | `study.rs` |
| Portfolio, Worked example | The worked example for this version is unavailable. Your saved criterion is on the study. | This drawing's lesson has changed, so its worked example is no longer here. The drawing and its check are kept on the study. | `portfolio.rs` |
| Print export | Choose a new HTML file. Open the saved document …; Saved /full/path/file.html; Enter an absolute path for the new HTML document | Choose where to save the printable page, then open it to print or save it as a PDF.; Saved. Show saved file finds it, ready to print or save as a PDF.; Choose a folder and a name for the printable page | `printing.rs` |

Left as they are, and why:

- The save field in print export shows the path the learner is saving to. It is the learner's own choice of place, not an internal name.
- "Or type the photo's full path (advanced)" stays behind More details on the record form, as the fallback when the file picker cannot open.
- The terrain profile reports map positions as "From (x, y) to (x, y)" and the tile preview names grid points by coordinates. Both are part of the map and tessellation exercises and are not on the screens this issue covers; they are listed as follow-up work.
- Paper screens (portfolio) show the stored caption and "Notebook · page" on cards; the atlas booklet prints "Notebook · page" beside a caption. Neither repeats a title, but paper screens can show an older automatic caption. Listed as follow-up work.
- An error from the embedded library engine shows its file paths on the desk. That is diagnostic text for a broken installation.
