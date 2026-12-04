# Drawing Studio: design and UX improvement plan

December 3, 2026 · A review and proposal. The work is tracked in the Relate issue graph under milestones `M-footing`, `M-player-repair`, `M-studio-shell`, `M-demonstrations`, `M-work-reward` and `M-hand-curriculum`, and its four architectural choices were proposed under [docs/decisions/ADR](docs/decisions/ADR/); all four have since been accepted, the visual system for the daylight look only. See [Tracking this work](#tracking-this-work).

## Verdict

Drawing Studio has sound teaching goals and a working storage layer, but its interface is a set of forms and text pages, not a studio. It tells the learner what a mark should look like and never shows the pencil making it.

No source or app changes were made for this review. Everything below is a proposal.

### The five things wrong

1. **Nothing moves.** Every illustration is a still, and "Play stages" is a 5-second slideshow. The project plan promises to animate where an illustrator looks.
2. **The drawing is the smallest thing on screen.** Art is fixed at 280 px high beside an empty half-window, and 114 of 193 steps have no picture at all.
3. **There is no place.** The app opens on step 1 of lesson 1, has no home, and ends each lesson on a dead end. Nine features open separate windows.
4. **It speaks database, not drawing.** The learner sees "mug · version 1 · first-draft", "Source of check" and a typed file path.
5. **The body is missing.** No lesson mentions grip, wrist, elbow, posture or sharpening.

### The five things to do

1. **Build a demonstration player.** Recorded strokes play on a GPUI canvas with pause, step, scrub and speed, and a still storyboard for reduced motion. Twenty demonstrations are specified.
2. **Rebuild as one window with four rooms.** Desk, Easel, Flat file and Bench, on a bench-and-paper visual system with a real type and colour scale.
3. **Make the learner's own work the reward.** Dated sheets, a light table for comparing attempts, and a pin-up at the end of every lesson.
4. **Add the missing teaching.** Seven foundation lessons, a technique library, a glossary, troubleshooting guides and printable drills.
5. **Decide the accessibility architecture first.** The pinned GPUI exposes nothing to screen readers, and every custom-drawn feature raises the cost of fixing that later.

### Start here

Three items come first: fix the text-wrap defect (P0-1), run the accessibility spike (P0-2), and repair the current lesson player (Phase 1). Phase 1 is twelve changes, eleven of them small, that remove most of what feels poor today without waiting for the rebuild.

The pinned framework can do nearly all of this. Its hard limits are no accessibility tree, no video, no stylus pressure and no blend modes; each has a workaround in the GPUI section.

## What the app is meant to be

The project plan describes a companion that sits beside an open sketchbook and helps an adult beginner look more closely, make a mark deliberately, and decide what to change next. Every recommendation below is measured against these commitments from `PROJECT_PLAN.md`.

| Commitment in the plan | What it demands of the design |
| --- | --- |
| Pencil, paper, a household object and the app are enough | The screen is a reference and a coach, never the drawing surface. Hands are busy and eyes are on paper. |
| Success is using a technique with the laptop closed | Each screen should teach one observable decision, then get out of the way. |
| "Animate where an illustrator looks, chooses a segment, and checks its angle" | Demonstrations are meant to move. Static stills fall short of the plan's own teaching decision. |
| Lesson rhythm: worked example, constrained exercise, check, independent use | The interface should make these four beats visible and distinct. |
| "Use the sketchbook as the reward" | Saved studies and side-by-side revisions should be the most attractive surface in the app. |
| Evidence per skill: practiced, used independently, used across projects | Progress needs a readable map that gives a reason to pick up the pencil again. |
| Offline, local, Linux and macOS, reduced motion, keyboard access, adjustable type | Richer visuals must keep an accessible, motion-free, fully offline path. |
| New lessons editable without touching view code | Animations and new techniques should be authored as data in the lesson pack. |

## How this was evaluated

I ran the packaged macOS build at its default 980 by 720 window on 3 December 2026, with a disposable learner library, and captured about 50 screens. The desktop computer-use toolkit was not available in this session, so I drove the app with synthetic key events and per-window captures instead.

| Area | Covered hands-on | Limit |
| --- | --- | --- |
| Lesson player | All 11 steps of the mug lesson, 4 steps of the pencil-marks lesson, the bottle and contours examples | 4 of 30 lessons opened |
| Catalog | List, related lessons, worked-example entry |  |
| Record and sketchbook | Two studies saved with imported images, sketchbook scrolled, portfolio, skill evidence | Reader feedback and edition ordering not exercised |
| Secondary windows | First state of comparison guides, drawing review, revision compare, tile, terrain, print | Synthetic keys did not reach these windows, so later states come from reading the source |
| Display settings | Settings bar, focus ring | Larger type sizes not captured |
| Accessibility | macOS accessibility tree inspected through System Events | No live VoiceOver or Orca session |
| Not exercised | Reading view (F1 opens the default browser), backup and restore, practice suggestions, paper screens, atlas booklet, vision coach with a model, Linux |  |

Five independent reviewers then critiqued the same captures and source, each from one adversarial persona. One of them read the pinned GPUI 0.2.2 and gpui-component 0.5.1 source for each framework capability, without running anything. I spot-checked the reviewers' counts and file references against the repository before using them.

## Current experience, screen by screen

The app works, but it presents a careful teaching sequence as a series of text pages and database forms. These are the defects I observed directly; severity is for a first-time learner.

| Screen | What happens now | Severity |
| --- | --- | --- |
| First launch | Opens straight onto step 1 of lesson 1. No welcome, no desk, no explanation that you draw on paper, no materials check. | Major |
| Lesson player: layout | The lesson title repeats in 36 px serif on every step. The illustration sits in a box about 470 by 280 px at the left; nearly half the window width beside it is empty. Steps 7 to 11 of the mug lesson are text only. | Major |
| Lesson player: demonstrations | Every illustration is a static picture of a finished result. "Play stages" only advances to the next still every 5 seconds. The marks lesson says "Pull the pencil toward you. Let it rise gradually from the paper" beside a still of the finished taper. No hand, pencil or motion appears anywhere. | Blocker for the plan's own teaching decision |
| Lesson player: pacing | Steps say "3 minutes" or "30 seconds" but there is no timer and no sense of progress beyond "Step 5 of 11". | Major |
| Lesson player: controls | Six or seven equal-weight buttons in the footer, with shortcuts printed inside the labels. The row wraps and leaves "Next" alone on a second line. Example controls are cut in half by the footer with no scroll hint. | Major |
| Lesson player: self-check | The same criterion sentence is repeated verbatim on five consecutive steps. | Minor |
| End of lesson | The last step has no Next, no summary, no prompt to record, no celebration. The "Reflect" step lists four workshop choices as one paragraph of prose. | Major |
| Catalog | A flat list of 30 titles titled "Your lessons". No grouping into foundations and workshops, no thumbnails, durations, progress or recommended next lesson. | Major |
| Reference view | Pressing R puts the whole window into OS full screen, a jarring transition on a large display. | Minor |
| Comparison guides | Opens a separate window. Instructions read "A is the corner. Place B and C on the two edges" with buttons "AC is shorter", and a developer line "Original raster orientation · 600 × 360 px · fitted view". | Major |
| Review a drawing | Opens a separate window with four file-path fields, including "Local vision pack (vision-pack.json)". It ignored Esc and Cmd-W; the only exit is a button at the bottom of the scroll. | Major |
| Record your drawing | A six-field form headed "mug · version 1 · first-draft", with "Source of check" and "Result: Unreviewed / Observed / Uncertain". The photo is a typed absolute path. No drop target, no preview. | Major |
| Sketchbook | Not a sketchbook: a two-slot comparison form with rows of "Show left / Show right". Thumbnails are about 220 px. No dates in view, no grid of pages. Two saves both carry the caption "first-draft". | Blocker for "the sketchbook is the reward" |
| Compare two studies | The product's pivotal moment shows two 195 px thumbnails in a 780 px window, one text field and two full-width buttons. | Blocker |
| Portfolio and skill evidence | Text rows with metadata such as "2026-12-03 · mug · v1 · negative-space". Skill evidence is one line with two chips. A stale "Drawing saved" message persists across screens. | Major |
| Workshop tools | The tile boundary is entered by moving a grid cursor with arrow keys and pressing Enter. No pointer drawing. | Major |
| Print | A dialog that saves an HTML file to a typed path; the learner then opens it in a browser to print. | Minor |
| Windowing | Nine features each open their own OS window with different sizes and no shared navigation. | Major |
| Layout defect | Paragraphs are wrapped at the wrong width, so text touches the window edge, runs under images, or is clipped. It reproduces outside the app and is not Mac-specific. | Major |
| Assistive technology | The macOS accessibility tree exposes only the title bar. VoiceOver cannot read any lesson content in the app window. | Blocker for screen-reader users |

Internal identifiers leak into learner-facing text throughout: "mug · version 1 · first-draft", "Skill · negative-space", "Shared skill · negative-space".

## Persona reviews

Five reviewers attacked the app from different seats, and they converged on one failure: nothing shows the pencil moving. The learner and the instructor ranked it a blocker, and the other three each proposed the same remedy. Each was asked for ranked failures, a wish list, and where the other reviewers would disagree. They worked from my screenshots, the plan, the lesson files and the source; none of them ran the app.

### What each reviewer said

| Reviewer | Verdict in one line | Top three failures | What they asked for first |
| --- | --- | --- | --- |
| Adult beginner, pencil in hand | "The first screen is a chore list with no picture." | No picture on step 1. Nothing moves in an app about moving a pencil. Nobody shows how to hold it. | A hand on screen, one picture and one short line per step, saving with one key |
| Drawing instructor | "Learners copy the product with the cramped writing stroke they arrived with." | No process is ever shown. The body is absent from every lesson. The stated tools cannot reach the targets. | Twenty moving demonstrations, a materials lesson, drills counted in repetitions |
| Design director | "There is no place, only a page." | The drawing is the smallest thing on screen. No home to return to. Nine orphan windows. | One window, four rooms, a stage plate, a real type and colour system |
| GPUI engineer | "The framework can do the demonstrations; the app has never asked it to." | No animation frame is requested anywhere in the app. Keys are string-matched, not actions. Colours are hard-coded per file. | Fix text wrap, add an action layer, then a single-window shell |
| Accessibility specialist | "Body text contrast is fine. Everything that communicates state or boundary is not." | Nothing reaches assistive technology. Whole windows are mouse-only. Text and controls clip at 100%. | An accessibility-tree decision before any canvas work; learner-controlled motion |

The engineer's one-line verdict is my paraphrase of the report. The other four are quoted.

### Where they agree

- **Show the process.** All five want stroke-by-stroke demonstrations that the learner can pause, step and slow down.
- **One window.** Three of five rate the separate tool windows a blocker or major failure, and the engineer confirms a single-window shell is feasible.
- **Make the drawing big and the text short.** The learner, designer and accessibility reviewer each measured the same problem differently and reached the same layout.
- **Remove database language.** "first-draft", "Source of check", "vision-pack.json" and file paths all have to go.
- **End the lesson.** A first-against-last comparison and a next step replace the current dead end.
- **Kill the 5-second slideshow.** Nobody defended "Play stages" as it is.

### Where they disagree

| Question | One side | Other side | Recommended resolution |
| --- | --- | --- | --- |
| Should demonstrations loop? | Learner and designer want silent loops to copy the rhythm from | Accessibility: nothing moves until the learner presses play, and nothing loops | Play on request. A "repeat" toggle is off by default and remembered. Reduced motion always shows stills. |
| Timers | Instructor: a visible timer on every step, with hard limits on block-in steps | Accessibility: timers are opt-in, pausable and never record a "late" result | One studio clock that is visible, silent and never advances the lesson. Whether it starts on or off is an open decision. |
| Filmed hands or vector strokes | Instructor: grip, sharpening and the measuring arm cannot be drawn honestly as vectors | Engineer: GPUI has no video decoder, so film means frame sequences that the learner cannot pause or scrub | Vector strokes for marks. Photographed still sequences for hands, stepped by the same player. See the next section. |
| Typed reflection | Learner: no typing with a pencil in hand | Instructor: the committed prediction before a reveal is the pedagogy | Keep the commitment, change the input: tap a choice or tap the edge you changed. Typing stays optional. |
| Drills or purpose first | Instructor wants grip and materials before anything else | The plan and the learner want to draw a mug in the first two minutes | Keep the mug session first. Insert a 60-second grip demonstration inside it and put drills in warm-ups. |
| Workshops | Instructor would shrink the twenty workshop lessons | The plan treats them as the product's reason to exist | Keep the workshops. Strengthen the foundations they depend on. |
| Bench-coloured ground | Designer wants a mid-tone bench under the paper | Accessibility: accents lose contrast on it | Keep the bench, and keep accent-coloured text on paper only. The numbers are in the design direction. |
| Single-letter keys | Learner and power users want them for hands-busy work | Accessibility: unmodified letters break speech input | Keep them, make them consistent across rooms, remappable, and possible to switch off. |

## Design direction: lit sheets on a studio bench

Rebuild the app as one window with four rooms, where the drawing is always the largest thing on screen and the text can be read from the paper. The concept, from the design review, is "North Light": paper stops being the window background and becomes an object, a lit sheet on a mid-tone bench. No wood grain, torn edges or pencil cursors.

### One window, four rooms

| Room | What it is | Replaces |
| --- | --- | --- |
| Desk | Home. A resume card, tonight's suggested study with its duration, the last three pages, and the spaced-return invitation. | Opening on step 1 of lesson 1; the practice-suggestions window |
| Easel | The lesson. A stage plate for the demonstration and an instruction column. Light-table mode lives here. | Lesson player, comparison-guides window, review window, revision-compare window, full-screen reference |
| Flat file | The sketchbook: dated sheets in drawers by skill, with portfolio and skill evidence as views. | Sketchbook form, portfolio list, skill-evidence page |
| Bench | Workshop tools on the same stage: tile repeat, terrain profile, paper screens. | Three tool windows |

Backup, restore and print move to a native menu bar and an in-window sheet. A 56 px left rail switches rooms. Esc always goes back one level.

### Layout for a glance from the paper

- The stage plate takes about 64% of the width at full height, with art scaled to fit. Today the art is fixed at 280 px high (`crates/studio/src/player.rs:458`).
- The instruction column carries a phase label, one verb-first headline of at most nine words, at most two supporting lines, and the self-check once as a persistent card.
- A segmented step strip and one primary action sit at the bottom. Everything else moves to an overflow tray.
- An "across the desk" mode shows one instruction at 48 px or larger and one large Next, readable from one metre. The accessibility review estimates today's 14 px captions subtend about 6 arcminutes at 80 cm, well under comfortable reading size.

### Type

| Role | Face | Size | Why |
| --- | --- | --- | --- |
| Lesson and plate titles | Newsreader Display | 40/44 | Used only on the Desk and at lesson open, so it stops repeating on every step |
| Instruction headline, body, controls | Atkinson Hyperlegible | 30/36 bold, 20/28, 15/20 | Designed for letter differentiation at distance |
| Plate numbers, dates, page references, timers, keycaps | IBM Plex Mono | 12/16 | Gives metadata one quiet, consistent voice |

All three are published under the SIL Open Font License; confirm the licence files when bundling. Cap the measure at about 46 characters. This retires Liberation Serif, the only face bundled today.

### Palette and materials

I computed these WCAG contrast ratios from the proposed hex values.

| Token | Daylight | Lamp (dim) | Verified contrast |
| --- | --- | --- | --- |
| Bench (window ground) | `#C9C6BE` | `#171614` | Paper on bench is only 1.61:1, so every sheet needs a graphite hairline edge |
| Paper (sheets and plates) | `#FBF8F1` | `#E6DFCF` | Lamp paper on lamp bench 13.62:1 |
| Text | `#1E1E1D`, `#3B3A38` | `#D8D4CA` | 15.73 and 10.71 on paper; 12.22 in lamp mode |
| Secondary text | `#5F5E5A` |  | 6.12 on paper. `#8A8883` is 3.34 and is for rules only |
| Construction blue | `#1F6FA8` | `#7DB9E0` | 5.08 on paper, 8.51 in lamp mode, but 3.16 on the bench |
| Sanguine | `#B5432A` | `#E0714F` | 5.21 on paper, 5.72 in lamp mode, but 3.24 on the bench |

Two rules follow from the numbers. Accent-coloured text appears only on paper, never directly on the bench. The daylight accents fall to about 4.1:1 on lamp paper, so lamp mode needs its own darker accents for marks drawn on the sheet.

The accents are semantic: blue means the studio is showing you something (guides, overlays, focus), sanguine means you did it (your marks, your revisions, your time). State is never colour alone; start and end points get shapes and letters. The current green goes, along with 43 distinct hard-coded hex colours, three of them different greens. That is a brand decision for you, listed under open decisions.

### Interface rules

- **Plain craft language.** Replace "mug · version 1 · first-draft" with "Mug, 2nd attempt · p. 4 · Tuesday". Replace "Source of check" and "Result: Unreviewed / Observed / Uncertain" with two plain questions asked later, on the light table.
- **Shortcuts out of labels.** A real menu bar owns them. Holding `?` overlays keycaps on live controls. Only Space (advance) and the back arrow stay visible, because the non-drawing hand rests on Space.
- **Consistent, optional keys.** One letter means one thing in every room. Single-letter shortcuts can be remapped or switched off.
- **Iconography.** About 24 glyphs drawn like construction marks (plumb line, split, lamp, drawer, pin) at one stroke weight.
- **Motion with a purpose.** Motion is reserved for showing how a mark is made or how two drawings differ. Nothing moves until the learner asks.

## Animated technique demonstrations

Yes, the app can show how the pencil is used, and the best way is to play recorded stroke data on a GPUI canvas. Stroke data is small, works offline on both platforms, and can be paused, scrubbed, slowed and stepped, which a GIF or video cannot.

### Four ways to do it

| Option | Fidelity | Size | Learner control | Verdict |
| --- | --- | --- | --- | --- |
| Stroke data drawn on a canvas | High for line, taper and hatching; weak for smudging | Kilobytes per demonstration | Full: pause, scrub, step, speed, captions per stroke, stills | Recommended |
| GIF or WebP frames | Any look | Megabytes, all frames decoded to memory | Poor: the image element advances on its own clock | Only as an exception |
| Animated SVG, path by path |  |  |  | Not feasible: GPUI renders an SVG file as one monochrome mask |
| Video | Best, a real hand | Large | Would need a player built from scratch | Not feasible: no decoder, and the video surface is macOS-only |

### How the demonstration player works

- **Data.** Each demonstration is a small JSON file of strokes. A stroke has a start time, a duration, a tone, a width range, a caption, and points with x, y and pressure.
- **Playback.** A `TechniqueDemo` view owns a playhead, a rate and a playing flag. While playing it advances the playhead and calls `window.request_animation_frame()`.
- **Control.** Space plays and pauses. Arrow keys step one stroke. A slider scrubs. Speeds run from 0.25x to 1x and are remembered.
- **Stroke look.** Each stroke is a ribbon whose width follows pressure, built from triangles. Three to five jittered, low-alpha ribbons plus a paper-grain overlay approximate graphite.
- **The pencil and the eye.** A pencil glyph leads the stroke, tilted to show point or side-of-lead. A gaze dot can hop between subject and page, which delivers the plan's promise to animate where an illustrator looks.
- **Pressure bar.** A bar under the plate swells and thins in sync with the stroke.
- **Stills.** Every demonstration declares 4 to 8 still frames with a text step each. Reduced motion shows the stills, and print and the reading view reuse them.
- **Left hand.** A setting mirrors hand, stroke direction and smudge advice. Text is never mirrored.

The graphite look depends on overlapping translucent paths building up tone. The engineer inferred that from the renderer source and did not test it, so the first prototype should settle it.

### Real hands without video

Grip, sharpening and the measuring arm need a real hand, which stroke data cannot draw honestly. Photograph them as short sequences of 6 to 12 stills and step through them with the same player and the same controls. This keeps the installer small, works under reduced motion, and avoids the missing video decoder.

### Lesson format change

The curriculum loader rejects unknown fields and requires `format_version == 1` (`crates/curriculum/src/lib.rs:118`). Demonstrations therefore need a format bump to version 2, an optional `demo` id on a step, and a `demos` list on a lesson. The plan already says lessons stay editable as data, and this keeps that true.

The 64 SVG art sources already hold 926 path elements. A converter can turn those into first-draft stroke files, leaving order, timing and pressure to be authored by hand.

### Demonstration catalogue

This list comes from the instructor review. "Strokes" means stroke data; "Photos" means a photographed still sequence.

| # | Technique | Lesson | What it shows, with the common error beside it | Form |
| --- | --- | --- | --- | --- |
| 1 | Gaze and segment choice | Mug, steps 2 to 4 | Gaze dot jumps subject to page, the chosen segment lights, its angle is checked | Strokes |
| 2 | Taper and lift-off | Marks | Real time, then quarter speed. Error: stop-and-flick hook | Strokes |
| 3 | Pressure ramp | Marks | Stroke grows with a live pressure bar. Error: stepped pressure | Strokes |
| 4 | Parallel hatching | Marks | Steady rhythm, gaps highlighted. Error: zigzag return strokes | Strokes |
| 5 | Side-of-lead tone | Marks, values | Pencil nearly flat, band widening. Error: tip digging a groove | Strokes + photos |
| 6 | Tripod and overhand grip | Hold and move (new) | Same pencil, finger placement. Error: choking 1 cm from the tip | Photos |
| 7 | Drawing from the shoulder | Line-weight warm-up | Wrist locked, 20 cm line. Error: wrist-pivot arc | Photos + strokes |
| 8 | Ghosting a line | Line-weight, mug | Two hovering passes between dots, the third lands | Strokes |
| 9 | Sharpening a long point | Materials (new) | Knife exposes 10 mm of lead, sandpaper shapes it. Error: sharpener stub | Photos |
| 10 | Pencil-and-thumb measuring | Measure | Locked elbow, sliding thumb. Error: bent elbow changes the count | Photos + strokes |
| 11 | Plumb, level, angle transfer | Angles (new), mug | Pencil held vertical, aligned landmarks light up, the angle is carried to the page | Photos + strokes |
| 12 | Envelope block-in | Measure | Straight segments appear longest first, numbered. Error: starting at the label | Strokes |
| 13 | Ellipse rhythm | Ellipses (new), space | Ghosted orbit, drop in, draw through twice, axes overlaid. Error: pointed ends | Strokes |
| 14 | Value scale by layering | Values | Middle square first, light passes in changing directions. Error: burnished shine | Strokes |
| 15 | Squint test | Values | A photo blurs into three masses and back | Image cross-fade |
| 16 | Contour hatching | Hatching | Arcs echo the rim in single pulls, second family only in shadow. Error: straight strokes | Strokes |
| 17 | Lifting and blending | Hatching, texture | Kneaded eraser pressed and lifted, stump softens an edge. Error: finger smear | Photos |
| 18 | Scumbling and stippling | Texture | The same tone built two ways | Strokes |
| 19 | Lost and found edges | Edges (new), compose | A contour dissolves where tone meets ground and firms at the contact shadow | Strokes |
| 20 | Gesture | Gesture (new) | A 30-second gesture in real time, pencil never lifting | Strokes |

Build demonstrations 1 to 4 first. They cover the plan's own promise and the marks lesson, and they need no photography.

### Beyond technique: three more uses of the same engine

- **Follow-along warm-up.** The player ghosts a stroke twice, then drops it, and the learner does the same on paper to a visible beat.
- **Commit, then plumb.** The learner picks shorter, equal or longer. A blue plumb line then drops through the landmarks and shows the measured ratio.
- **Worked example that draws itself.** The mug example builds from three dots to the hole to the handle, with arrow keys to scrub.

## What GPUI makes possible

The pinned framework already supports almost everything in this plan; the app uses a small part of it. The exceptions are an accessibility tree, video, stylus pressure and blend modes, and each has a workaround below.

The engineer review read these capabilities in the pinned GPUI 0.2.2 and gpui-component 0.5.1 source. Nothing was run, so treat each row as "the API exists" until a prototype proves it.

### Capabilities the app is not using

| Capability | In the framework | Used by the app today | What it unlocks |
| --- | --- | --- | --- |
| Per-frame animation | `request_animation_frame`, easing helpers | Not called anywhere in `crates/studio/src` | Demonstration player, studio clock, light-table transitions |
| Vector paths on a canvas | Fill, stroke, curves, dashes, raw triangles | Tile, terrain and guides tools draw static paths | Pressure-width strokes, pencil glyph, plumb lines, skill strips |
| OS file drop | `ExternalPaths` drop events on macOS, X11 and Wayland | Not used; the form asks for a typed path | Drop a page photo onto the bench |
| In-app drag and drop | Drag sources and drop targets | Not used | Reorder the portfolio wall, send a sheet to the light table |
| Sidebar, resizable panels, tabs, dock | gpui-component | Not used; nine feature windows from ten `open_window` call sites | The single-window shell |
| Sheets, dialogs, popovers, tooltips, notifications | gpui-component | Not used | Print and backup as sheets; glossary popovers; save confirmation |
| Actions and key contexts | Named actions, per-view key contexts | One action; other keys are matched as strings | Consistent, remappable shortcuts; a command palette; menu items |
| Native menu bar | macOS only; an in-window menu bar component covers Linux | None | A home for shortcuts, backup and print |
| Themes | Light and dark theme switching | 43 hard-coded hex colours | Daylight, lamp and high-contrast themes |
| Virtual lists | `uniform_list`, virtual list | Not used | A sketchbook wall that stays fast with hundreds of pages |
| Slider, progress, switch, keycap | gpui-component | Not used | Scrubber, onion-skin control, step strip, shortcut overlay |
| Mouse drawing on a canvas | Proven by GPUI's own painting example | Not used | Tap-the-edge-you-changed, marking three landmarks on a photo |
| Markdown text | gpui-component | Not used | Glossary and troubleshooting pages authored as data |

### What the framework cannot do, and the way around it

| Limit | Consequence | Way around it |
| --- | --- | --- |
| No accessibility tree on any platform | VoiceOver and Orca see only the title bar. No custom control can be named. | Decide before building canvas features. See the first open decision. |
| No video decoder | Filmed demonstrations cannot be played or scrubbed | Stroke data, plus photographed still sequences |
| No pressure, tilt or pinch input | No stylus drawing; no pinch zoom | The product is paper-first, so this costs little. Zoom with keys and scroll. |
| No blend modes or custom shaders | No multiply overlay on the light table | Split view, opacity onion skin and A/B blink |
| Images cannot rotate | Crooked page photos cannot be straightened in the overlay | Straighten once at import with the `image` crate, and store the result |
| Rectangular clipping only | No circular reveals or masks | Design within rectangles; draw arcs as paths |
| No reduced-motion or contrast detection | The OS setting is not followed automatically | Keep the in-app preference; read the macOS setting with a small platform call |
| No audio and no printing | No chime; print goes through an HTML file | Visual-only timer end; keep HTML print and add an in-app preview |
| Nothing is retained between frames | An animating view repaints its ancestors every frame | Cache finished strokes as paths; wrap sibling views in cached views |
| SVG text uses system fonts | Labels inside art vary by machine | Keep labels as live text over the art, which also makes them scale |
| Linux has no native menus, and anti-aliasing varies by GPU | The look differs between platforms | Use the in-window menu bar on Linux; test strokes on Intel and AMD graphics |

### The text-wrap defect

Fix this before any layout work, because every redesigned screen depends on wrapped text. GPUI keeps the lines from its last measure pass, and the layout engine measures the paragraph at more than one width. The painted lines then disagree with the box, which is why prompts overflow the column today.

There are two fixes. Give each wrapping column a definite width computed from the window, in place of `max_w(px(920.))` in `crates/studio/src/player.rs`. Or write a small text element that shapes its text at the final width during prepaint.

### Upgrading the framework

Do not upgrade as part of the redesign. Both crates are exact-pinned and pre-1.0, and no reviewer could check whether a newer release adds an accessibility tree. That check belongs in the accessibility spike.

## New techniques, lessons and learning resources

The curriculum teaches what to look for but never what the hand does, so add a short body-and-materials strand, six missing foundation lessons and a technique library. Across the 30 lessons there are 193 steps; 79 have an illustration and only the 10 mug steps state a duration. No step mentions grip, wrist, elbow, posture or sharpening.

### Lessons to add

| New lesson | What it teaches | Why it is needed |
| --- | --- | --- |
| Materials and a long point | HB, 2B and 4B; kneaded and plastic erasers; sharpening with a knife and sandpaper; one swatch on two papers to feel tooth | The marks lesson asks for a broad side-of-lead band that a sharpener-pointed HB cannot make. The value scale's darkest step is beyond HB on copy paper. |
| Hold and move | Tripod and overhand grips, drawing from the shoulder, ghosting a line | Learners arrive with a writing grip and copy the finished mark with it |
| Gesture | Timed 30-second to 5-minute sessions over a bundled reference pack | No lesson builds speed or whole-form seeing |
| Angles and plumb lines | Plumb, level and carrying an angle to the page | The plan cites a plumb line through two landmarks, but no lesson teaches it |
| Ellipses | Ghosted orbit, drawing through, checking the axes | "A box and a cup at eye level" demands ellipses with no preparation |
| Edges | Hard, soft and lost edges | Missing between texture and composition |
| Light on a sphere | Core shadow, reflected light, cast shadow | "Group light and shadow" stops at a folded sheet |

Keep an HB-only path. The plan promises that a pencil and ordinary paper are enough, so the materials lesson should be optional and each lesson should say plainly what HB cannot do. *Superseded on 2026-12-03: the project owner chose to assume a full kit of pencils from 2H to 6B and supplies, so there is no HB-only path. The kit is listed in [qa/MATERIALS_KIT.md](qa/MATERIALS_KIT.md).*

### Learning resources

- **Technique library.** Every demonstration is reachable with one key from any step, and browsable on its own.
- **Illustrated glossary.** Envelope, tooth, burnish, core shadow and the rest, each with a picture.
- **Troubleshooting guides.** "My drawing looks flat", "hairy lines", "shiny darks", "lopsided ellipses", "everything too small": symptom, cause, one drill. These match the plan's "ask for a smaller hint" idea without needing a model.
- **Warm-up drill generator.** Printable five-minute sheets with randomised dot pairs for ghosted lines, ellipses in boxes, hatch boxes at set angles and pressure ladders.
- **Mark-level master studies.** 5 cm crops of public-domain drawings to copy stroke for stroke. Check reproduction rights for each image before bundling.
- **Reference packs.** Simple forms photographed under one consistent side light, for learners without a lamp.
- **Print-first packets.** A large-print storyboard, the criterion and the self-check for each lesson, usable with the laptop shut.
- **Left-handed variants.** Mirrored demonstrations and smudge advice. The mug reference today has a right-hand handle only.

### Practice and feedback design

- **Volume.** Drills count repetitions ("30 tapers") instead of minutes. Today one guided pass of roughly ten marks earns "practiced".
- **Pacing.** Every step gets an optional, visible studio clock that never auto-advances. The instructor wants timers on by default and the accessibility reviewer wants them opt-in; see open decisions.
- **Fading.** A demonstration is shown for the first two attempts, then only on request.
- **Commit before reveal.** Keep the prediction step and extend it from the bundled image to the learner's own photo.
- **Physical checks.** Fold a printed target strip against the copy, lay tracing paper over it, or use the pencil as a plumb line. These are binary and do not depend on a novice's eye.
- **Spaced return.** The transfer prompt appears on the Desk after 1, 3 and 7 days with the examples hidden. Today "On another day…" is simply the next screen.
- **Say it once.** The self-check sentence appears once per lesson as a persistent card.

### Content repairs

- "Line-weight warm-up" has five steps and no illustration.
- Several plates are flat vector fills with machine-identical strokes. Redraw the mark, hatching, value and texture plates from real graphite so learners have a true visual target.

## Prioritized backlog

Do the work in six phases, and start with three items: fix text wrap, run the accessibility spike, and repair the lesson player you already have. Phase 1 changes ship inside the current app, so the learner sees improvement before the larger rebuild lands.

Effort is a rough size, not a schedule: S is days, M is one to two weeks, L is several weeks. "Source" names the reviewers who asked for the item: L learner, I instructor, D designer, E engineer, A accessibility, W my walkthrough.

Order: Phase 0 (unblock) → Phase 1 (repair the player) → accessibility decision gate → Phase 2 (studio shell) → Phase 3 (demonstrations) → Phase 4 (feedback and reward) → Phase 5 (curriculum).

Phases 0 and 1 change the app as it stands. The accessibility decision sits before the shell because the rebuild depends on which toolkit it targets. Phase 5 authoring can begin as soon as the Phase 3 converter exists.

### Phase 0: unblock

| ID | Change | Done when | Effort | Source |
| --- | --- | --- | --- | --- |
| P0-1 | Fix the text-wrap defect with definite column widths | No prompt overflows its column at any window width or text size | S | W, E, A |
| P0-2 | Run the accessibility-tree spike: one lesson screen and the record form on the newest GPUI and on a toolkit with a working tree | A written decision, tested with VoiceOver and Orca | M | A |
| P0-3 | Replace string key matching with named actions and key contexts; add a menu bar | Every shortcut appears in a menu; one letter means one thing everywhere | M | E, A, D |
| P0-4 | Move colour, type and spacing into tokens; bundle the three typefaces | No hex literal remains in `crates/studio/src`; fonts load offline on both platforms | M | D, E |
| P0-5 | Make every existing window closable with Esc and Cmd-W, and every button a tab stop | Backup, print and review can be completed and closed by keyboard alone | S | A, W |

### Phase 1: repair the lesson player

| ID | Change | Done when | Effort | Source |
| --- | --- | --- | --- | --- |
| P1-1 | Scale lesson art to the available stage in place of the fixed 280 px height | The illustration fills at least half the window at 980 by 720 | S | W, L, D |
| P1-2 | Give each step a verb-first headline; show the lesson title once | The largest text on screen changes on every step | S | D, L |
| P1-3 | Show the self-check once, as a persistent card | The criterion sentence appears once per lesson | S | L, I, D |
| P1-4 | One primary action and an overflow tray; shortcuts out of button labels | The footer never wraps and never covers content | S | W, D |
| P1-5 | Rewrite learner-facing strings in craft language | No slug, version label, file name or pixel size is visible | S | W, L, D |
| P1-6 | Add a lesson close: first and last attempt side by side, then next-step cards | The last step always offers a next action | M | L, D, W |
| P1-7 | Photo by drop or file picker first; remove the typed path as the default | A page photo can be added without typing | S | L, E |
| P1-8 | Cut the record form to a page reference and one observation; pre-fill the next page number | Saving takes one key when nothing needs changing | S | L, D |
| P1-9 | Retire the 5-second "Play stages" slideshow in favour of manual stepping | Nothing advances without the learner | S | I, A |
| P1-10 | Replace OS full screen with an in-window lamp mode | Pressing R never changes the window's size or space | S | W, D, A |
| P1-11 | Fix state contrast: borders, selected chips, input edges, focus ring | Every state and boundary reaches 3:1; focus is always scrolled into view | S | A |
| P1-12 | Date and number sketchbook entries; fix duplicate "first-draft" captions | Two saves of one lesson read as different attempts on different days | S | L, I, W |

### Phase 2: the studio shell

| ID | Change | Done when | Effort | Source |
| --- | --- | --- | --- | --- |
| P2-1 | Single window with a rail and four rooms; migrate the tool windows one at a time | No feature opens a second OS window | L | D, E, A, L |
| P2-2 | Desk: resume card, tonight's study with duration, last three pages | The app opens on the Desk after the first session | M | D, L |
| P2-3 | Easel layout: stage plate, instruction column, step strip | One screenshot is readable from a metre away | M | D, A |
| P2-4 | Flat file: dated true-ratio sheets in a virtual grid, with generated thumbnails | 300 saved pages scroll smoothly | M | D, L, E |
| P2-5 | Catalogue as a path: eight foundations, four workshops, plates, durations, progress | A returning learner can see where they are and what is next | M | L, D, W |
| P2-6 | Daylight, lamp and high-contrast themes from tokens | Every text pair reaches 4.5:1 and every other pair 3:1 in all three | M | D, A, E |
| P2-7 | Across-the-desk mode | One instruction at 48 px or more and one Next | S | A, L |
| P2-8 | Remappable single-letter shortcuts with an off switch; hold `?` for a keycap overlay | Speech-input users can disable letters | S | A, D |

### Phase 3: demonstrations

| ID | Change | Done when | Effort | Source |
| --- | --- | --- | --- | --- |
| P3-1 | Shared canvas toolkit: ribbon stroke, cached paths, image frame | Tile, terrain and guides tools use it | M | E |
| P3-2 | Prototype the graphite look and measure frame time on macOS and Linux | A hatching demonstration holds a steady frame rate on both | S | E |
| P3-3 | Lesson format 2 with `demos`, loader validation and tests | A version 1 pack still loads; a bad demo file is rejected with a clear message | M | E |
| P3-4 | SVG-to-strokes converter and a small authoring guide | A new demonstration can be authored without touching Rust | M | E, I |
| P3-5 | `TechniqueDemo` player with scrub, step, speed, captions and stills | Operable by keyboard; reduced motion shows stills | M | all five |
| P3-6 | Author demonstrations 1 to 4 | The marks lesson and mug steps 2 to 4 show the process | M | I, L |
| P3-7 | Studio clock | A silent arc that never advances the lesson | S | I, D, L |
| P3-8 | Left-handed setting | Hand, stroke direction and layout mirror; text does not | S | A |
| P3-9 | Photographed hand sequences for grip, sharpening and measuring | Demonstrations 6, 9, 10 and 11 step through real photos | M | I |

### Phase 4: feedback and reward

| ID | Change | Done when | Effort | Source |
| --- | --- | --- | --- | --- |
| P4-1 | Light table: split, onion skin and A/B blink, with photos straightened at import | Two attempts can be compared at full stage size | M | D, I, L |
| P4-2 | Commit, then plumb, on the learner's own photo | The learner marks three landmarks and sees the measured difference | M | I, L, D |
| P4-3 | Pin-up close with the session's attempts in order | Every finished lesson ends on the learner's own work | S | D, L |
| P4-4 | Value-strip skill evidence, each step a door to its attempts | Practiced, independent and across-projects are visibly different | M | D |
| P4-5 | Spaced return on the Desk after 1, 3 and 7 days | The transfer prompt appears on a later day with examples hidden | S | I, L |
| P4-6 | Portfolio wall with drag reorder | Edition order is set by dragging thumbnails | M | D |

### Phase 5: curriculum and resources

| ID | Change | Done when | Effort | Source |
| --- | --- | --- | --- | --- |
| P5-1 | "Materials" and "Hold and move" lessons, with an HB-only path | The marks lesson is achievable with the stated tools | M | I, L |
| P5-2 | Ellipses, angles and plumb lines, gesture, edges, light on a sphere | Each new lesson has a demonstration, a drill and a check | L | I |
| P5-3 | Technique library and illustrated glossary | Any demonstration opens with one key from any step | M | I |
| P5-4 | Troubleshooting guides | Five symptoms each lead to one cause and one drill | S | I |
| P5-5 | Printable warm-up drill generator | A five-minute sheet prints from the app | M | I |
| P5-6 | Redraw mark, hatching, value and texture plates from real graphite; illustrate "Line-weight warm-up" | No lesson is text-only | M | I, W |
| P5-7 | Demonstrations 12 to 20 | The catalogue is complete | L | I |
| P5-8 | Print-first lesson packets | Any lesson can be completed with the laptop shut | S | A |
| P5-9 | Master-study crops and lit reference packs | Rights are cleared for every bundled image | M | I |

### Tracking this work

Each phase is a milestone in the live Relate issue graph, and each backlog row is one or more issues there. Each implementation milestone has an exit issue. The live exit criteria require the implemented workflow and available verification. Later Mac, hardware, educator, participant and physical checks are linked in `M-qualification-followups`. [Qualification decision](docs/decisions/ADR/ADR-deferred-verification-78c14e6a.md) Use the [issue skill](skills/relate-issues/SKILL.md) to find ready work and claim it.

| Phase | Milestone | Exit issue |
| --- | --- | --- |
| 0 | `M-footing` | `I-footing-exit` |
| 1 | `M-player-repair` | `I-player-repair-exit` |
| 2 | `M-studio-shell` | `I-shell-exit` |
| 3 | `M-demonstrations` | `I-demos-exit` |
| 4 | `M-work-reward` | `I-reward-exit` |
| 5 | `M-hand-curriculum` | `I-curriculum-exit` |

Four choices are proposed as decision notes. Each has a decision issue that gates the work depending on it. Use the [ADR skill](skills/relate-adrs/SKILL.md) to review and adopt them.

| Decision note | Decision issue | Gates |
| --- | --- | --- |
| [ADR-accessibility-architecture-e60c29ea](docs/decisions/ADR/ADR-accessibility-architecture-e60c29ea.md) | `I-a11y-decision`, after `I-a11y-spike` | The shell frame and the demonstration player |
| [ADR-single-window-shell-c273288f](docs/decisions/ADR/ADR-single-window-shell-c273288f.md) | `I-shell-decision` | The shell frame and every room |
| [ADR-lesson-format-2-194173ff](docs/decisions/ADR/ADR-lesson-format-2-194173ff.md) | `I-demo-format-decision`, after `I-graphite-prototype` | Lesson format 2, the player and all demonstrations |
| [ADR-visual-system-097c2625](docs/decisions/ADR/ADR-visual-system-097c2625.md) | `I-visual-identity-decision` | The new palette, typefaces, themes and app icon |

## Risks, conflicts and open decisions

Seven decisions are yours, and the first one gates the rest: whether this app stays on a framework with no accessibility tree. Everything else in the plan can proceed in order once that is settled.

### Decisions for you

| # | Decision | Options | My recommendation |
| --- | --- | --- | --- |
| 1 | Accessibility architecture | Stay on GPUI and keep the HTML reading view; upgrade GPUI if a newer release has a tree; move the interface to a toolkit with a working tree | Run the one-week spike (P0-2) before Phase 2. Until then, stop calling F1 a "screen-reader view"; it is a lesson transcript. |
| 2 | Brand reset | Keep the sage green and Liberation Serif; adopt graphite, blue and sanguine with three new typefaces | Adopt the new system. The current colours are scattered literals with no shared meaning, and the new accents each carry one. |
| 3 | Home screen | Open on the Desk; keep opening on the lesson | Open straight into the mug session on first launch, as the plan promises. Open on the Desk from the second launch. |
| 4 | Timers | On by default; off by default | Visible and silent by default in timed lessons, with one key to hide. Never auto-advance and never record lateness. |
| 5 | Materials | Pencil and ordinary paper only; recommend HB, 2B, 4B and two erasers | Keep the plan's promise as the default path and make the materials lesson optional. Say plainly what HB cannot do. **Owner decision, 2026-12-03:** assume a full spectrum kit of pencils and supplies ([kit](qa/MATERIALS_KIT.md), I-materials-kit). |
| 6 | Photographed hands | Stroke data only; add photographed still sequences | Add photographs for grip, sharpening and measuring. They need a photographer and a hand model, so schedule them after the first four demonstrations. |
| 7 | Workshop balance | Keep twenty workshop lessons; shift effort to foundations | Keep the workshops. Add the seven foundation lessons before writing more workshop content. |

### Risks

| Risk | Why it matters | Mitigation |
| --- | --- | --- |
| Every canvas feature deepens the accessibility debt | A custom-drawn widget cannot be named to a screen reader in GPUI 0.2.2 | Decide item 1 first. Require a text equivalent in the lesson pack for every visual. |
| The graphite look may not render as hoped | Tone build-up from overlapping translucent paths is inferred from source, not tested | Prototype it (P3-2) before authoring any demonstrations |
| Animation cost | Nothing is retained between frames, and the path benchmark figure comes from upstream, not this app | Measure on the slowest supported Linux GPU; cap ribbons per demonstration |
| The single-window migration is the largest item | Focus and key routing assume one window per tool | Land the action layer first (P0-3), then move one tool at a time behind the same shortcuts |
| Linux differs from macOS | No native menus; anti-aliasing varies by GPU; file drop on Wayland and X11 is unverified | Test each phase on both platforms. The project's packaging checks already require this. |
| Content is the long pole | Twenty demonstrations, seven lessons and redrawn plates are authoring work, not code | Build the converter and authoring guide early (P3-4) so content can proceed in parallel |
| Lesson format 2 breaks old packs | The loader rejects unknown fields | Accept both versions; add loader tests for each |
| Scope | This plan is several times the size of the current app's interface | Phases 0 and 1 stand alone and fix most of what feels poor today |

### Where this plan departs from the project plan

- **"A pencil, ordinary paper."** The instructor review argues this causes failure in the marks and values lessons. Decision 5 recommended keeping the promise; the project owner instead chose a full kit on 2026-12-03, and the project plan now says so.
- **"Lessons stay editable as data."** Demonstrations are data too, but format 2 is a breaking change to the pack contract.
- **"Reduced motion."** The plan promises it. This plan goes further: nothing moves unless the learner asks.
- **The optional local vision coach.** No reviewer asked for more of it. The instructor suggests pausing it until the physical checks and the light table exist.
- **The Desk.** The project plan names a Desk that the app never built. This plan builds it.

### What this review did not cover

- I drove the app with synthetic key events and window captures. Mouse-only paths, and keys inside secondary windows, were exercised only through macOS accessibility calls.
- Nothing was tested with VoiceOver, at 200% text size, or on Linux in this pass.
- The persona reviewers are model-run role plays working from screenshots and source. They are a substitute for neither a real beginner nor a real instructor; the project plan's own participant checks still apply.
- The Mac qualification script (`packaging/check_macos.py`) has not been run, and the Project Desk app in `tracker/` was not reviewed.
