# Author a demonstration

A demonstration shows how a mark is made: where the pencil lands, which way it travels, how fast, how hard, and in what order the marks go down. It is a small JSON file of strokes that the lesson player draws on a plate ([format](README.md#demonstration-files)). It is not a tonal target, and a lesson must stay completable from its stills and text alone ([ADR-lesson-format-2](../../docs/decisions/ADR/ADR-lesson-format-2-194173ff.md)).

You do not write the stroke file by hand, and you need no Rust. You start from an SVG drawing, such as the lesson art that already sits beside each PNG, or three lines drawn in any vector editor. The `svg-strokes` tool drafts a **stroke plan** from it. You edit the plan to set the order, direction, speed, pressure, captions and stills, and the tool builds the demonstration file. Every file it writes has been loaded by the studio's own curriculum loader first, so a file that builds will load in a lesson.

## Set up

The tool lives in `tools/svg-strokes` with its own lockfile. It is not part of the studio and nothing in it ships with the app. From the project root:

```sh
cargo build --release --offline --locked --manifest-path tools/svg-strokes/Cargo.toml
alias svg-strokes="$PWD/tools/svg-strokes/target/release/svg-strokes"
```

It has five commands:

| Command | What it does |
| --- | --- |
| `svg-strokes list art.svg` | Numbers every shape in the SVG and says what it would become. |
| `svg-strokes draft art.svg --plan name.strokes.json` | Writes a first-draft plan and builds `name.demo.json` beside it. It refuses to overwrite an existing plan unless you add `--force`. |
| `svg-strokes build name.strokes.json` | Builds the demonstration from your edited plan. `--out file.demo.json` writes elsewhere. |
| `svg-strokes check file.demo.json` | Loads any demonstration file through the curriculum loader and prints its message if it is refused. |
| `svg-strokes survey content/studio` | Drafts every SVG under a folder in memory and reports which drafts load. It writes nothing. |

## The workflow

1. **List the shapes.** `svg-strokes list art.svg` prints one row per shape in document order: its number, how many strokes it becomes, its length, whether a draft draws it, and the source shape with its colour and position. Use the position to tell shapes apart.
2. **Draft.** `svg-strokes draft art.svg --plan lesson-folder/name.strokes.json` writes the plan and a demonstration that already loads. Its stills say only how far the drawing has got, such as "3 of 12 strokes drawn". Replace every one of them before a lesson uses the file.
3. **Edit the plan.** Put the entries in drawing order, mark what is not drawn with `"skip": true`, and set direction, speed, pressure, captions and stills as described below.
4. **Build and check.** Run `svg-strokes build lesson-folder/name.strokes.json`. A mistake in the plan or a rule the loader enforces stops the build with a message that names the entry, such as `strokes[4] (shape 12): part 3 asked for, but the shape converts to 2 part(s)`, or `declares 3 stills; a demonstration declares 4 to 8 stills, each with a text step`.
5. **Watch it.** Preview the file in the graphite prototype window, or in the studio's demonstration player once a lesson declares it (step 6):

   ```sh
   cargo run --locked --offline -p drawing-studio --example graphite_prototype -- --demo lesson-folder/name.demo.json
   ```

   Space plays and pauses, and R restarts. The header shows the caption in force. Add `--reduced-motion` to step through your stills with the arrow keys, which is how a learner who turns motion off will see the demonstration. Add `--freeze 1` to see the finished plate.
6. **Declare it in the lesson** (format 2) and show it from a step, as in the [format 2 fixture](fixtures/format-2/strip/lesson.json):

   ```json
   "demos": [{
     "id": "taper",
     "path": "taper.demo.json",
     "creator": "…",
     "source": "Converted with svg-strokes from art/taper.svg, then edited by hand",
     "rights": "…",
     "attribution": "…",
     "description": "One light guide line, then a taper that lands firm and lifts off to a fine end."
   }]
   ```

   Then add `"demo": "taper"` to the step that shows it. Keep the plan, `taper.strokes.json`, in the lesson folder beside the demonstration, as the SVG source sits beside its PNG, so that the next author can change it. A drawing made only to be converted, rather than lesson art, is named with the plan, as `taper.strokes.svg`. Packages leave out every `*.strokes.json` plan and `*.strokes.svg` drawing and carry only the built demonstration (`packaging/profiles.py`). Say in `creator` and `source` who drew the art. A demonstration converted from art an AI agent drew is AI-drawn too: say so, and never describe it as a recording of a real hand.

## The stroke plan

A plan is a JSON file. Paths in it are relative to the plan file.

```json
{
  "svg": "art/taper.svg",
  "title": "Taper and lift-off",
  "speed": 900,
  "pause_ms": 700,
  "strokes": [
    { "shape": "1", "skip": true, "note": "The page colour, not a mark." },
    { "shape": "2", "pressure": "even", "speed": 600, "tone": 0.25,
      "caption": "First a light guide line at one even pressure.",
      "still": "A light guide line crosses the page at one even pressure." },
    { "shape": "3", "pressure": [0.8, 1, 0.95, 0.75, 0.45, 0.2, 0.06, 0], "width": [0.6, 12],
      "caption": "Land firm, pull, and let the pencil rise as it travels.",
      "still": "Finished: the taper thins to a fine end where the pencil left the paper." }
  ],
  "stills": [
    { "at_ms": 1820, "text": "The pencil lands firmly at the left: the mark starts dark and wide." },
    { "at_ms": 2130, "text": "Halfway along, the pencil is already rising and the mark grows thinner." }
  ]
}
```

| Plan field | Meaning |
| --- | --- |
| `svg` | The SVG drawing to convert. |
| `title` | The demonstration's title, such as "Taper and lift-off". |
| `speed` | Pencil speed in SVG units per second, for entries that set no `speed` or `duration_ms`. A draft uses 0.6 of the drawing's width per second. |
| `pause_ms` | Optional. Pause before each stroke, in milliseconds, for entries that set none. Default 250. The first stroke starts at 0 unless its entry sets a pause. |
| `crop` | Optional. `[left, top, width, height]` in SVG units: use only this part of the drawing as the plate, such as one panel of a two-panel plate. Lines are clipped at its edge. Default: the whole viewBox. |
| `out` | Optional. The demonstration file to write. Default: the plan's name with `.strokes.json` replaced by `.demo.json`. |
| `strokes` | The entries, **in drawing order**. Entries with `"skip": true` are ignored. A shape that no entry names is not drawn. |
| `stills` | Optional. Stills at fixed times: `{ "at_ms": 1820, "text": "…" }`. Usually you attach stills to entries instead (see `still` below). |
| `gaze` | Optional. Gaze moves at fixed times: `{ "at_ms": 0, "x": 240, "y": 155 }` in SVG units. Leave out `x` and `y`, as `{ "at_ms": 9000 }`, to take the gaze dot off the plate. Usually you attach gaze moves to entries (see `look` and `look_before`). |
| `highlights` | Optional. Highlights at fixed times: `{ "from_ms": 0, "until_ms": 1800, "points": [[120, 40], [120, 160]], "width": 14 }` in SVG units. Usually you attach one to an entry (see `highlight`). |
| `captions` | Optional. Captions at fixed times, `{ "at_ms": 0, "text": "…" }`, for moments when no stroke starts, such as the looking before the first mark. |

Each entry draws one shape, part of a shape, or a run of shapes:

| Entry field | Meaning |
| --- | --- |
| `shape` | `"12"` for shape 12 in `list`, `"#rim"` for the shape whose `id` is `rim`, or a range `"17-40"`, which draws shapes 17 to 40 in that order with the same settings. `"40-17"` draws them in the opposite order. |
| `skip` | `true` to leave the entry out. A draft marks paper, tints, coloured teaching marks and filled areas this way, and says why in `note`. |
| `backdrop` | `true` to put the shape on the plate from the start instead of drawing it: the subject the illustrator looks at, or the edge of the sheet. It is not a stroke, takes no time, and stepping passes it by. A backdrop entry takes `cuts`, `part`, `reverse`, `pressure`, `width`, `tone` and `lead`, and refuses anything timed: `caption`, `still`, `look`, `look_before`, `highlight`, `speed`, `duration_ms` and `pause_ms`. Put those on the next drawn entry, or use the plan's `captions`. |
| `cuts` | Break the shape into separate strokes at these fractions of its length, such as `[0.25, 0.5]` for three strokes. A long outline is usually drawn as several strokes. |
| `part` | Draw only this part, counted from 1 after any `cuts`, of a shape that becomes several strokes. Use it to draw the parts of one shape in a different order, or to leave one part out. |
| `reverse` | `true` to draw the line from its other end, and the parts of a cut shape in the opposite order. SVG paths often run in the order the drawing program saved them, not the way a hand would pull them. |
| `speed` | Pencil speed for this entry in SVG units per second. |
| `duration_ms` | Time for each stroke of this entry, in milliseconds. This overrides `speed`. |
| `pause_ms` | Pause before each stroke of this entry. A longer pause before a new idea, such as a second pass, helps the learner see it. |
| `pace` | `"ease"` (the default) slows the pencil where it lands and lifts. `"steady"` keeps one speed. |
| `pressure` | `"even"`: land, hold, lift. `"taper"`: land firm, then rise off the paper over the second half. `"swell"`: from nothing to full and back to nothing. `"press"`: a firm accent with blunt ends. `"shape"`: from the width of a filled shape (the default for filled shapes). Or a list of values from 0 to 1 spaced evenly along the stroke, such as `[0.8, 1, 0.6, 0]`. The default for a line is `"even"`. A pressure of 0 is a lifted pencil. |
| `width` | `[thin, wide]` in plate units: the width at no pressure and at full pressure. A line defaults to its SVG stroke width at full pressure and a quarter of that at none. |
| `tone` | Darkness above 0 and at most 1. The default comes from the shape's colour and opacity. Keep construction lines light (about 0.25) and let darker values come from layering, as on paper. |
| `lead` | `"point"` or `"side"`. A filled shape wider than 6 units defaults to `"side"`. |
| `caption` | Shown from this entry's first stroke until the next caption. Write it as an instruction: "Pull the pencil and let it rise." |
| `still` | A still taken when this entry's last stroke finishes, with this text step. |
| `look` | `[x, y]` in SVG units: where the illustrator looks as this entry starts. The gaze dot stays there until the next `look`. |
| `look_before` | `[x, y]` in SVG units: where the illustrator looks during the pause before this entry, such as the subject before the mark goes on the page. The gaze moves there as the pause begins, when the previous stroke ends, and moves to `look` when the stroke starts. Give the entry a `pause_ms` long enough to see the look. |
| `highlight` | `{ "points": [[x, y], …], "width": w }` in SVG units: a faint band of construction colour lit from the start of the pause before this entry until its last stroke ends, such as across the gap the stroke halves. Say what it points out in the caption too. |
| `note` | Free text for the next author. The tool ignores it. |

## What the converter does with each shape

- **A stroked line** becomes a stroke along its path. Curves are followed closely. A line that **crosses itself** is split where it crosses, and a line that **turns back on its own track** by more than about 150 degrees is split at the turn. One path never darkens where it overlaps itself, while separate strokes build up tone as graphite does, so the decision requires such strokes to be separate. A corner or a curve that does not overlap stays one stroke.
- **A filled long, narrow shape**, such as a drawn taper, becomes one stroke along its centre. Its width becomes pressure, and the wider end comes first, because a pencil lands firm and lifts off. Check the result. A drawn outline that swells after a round start gives a stroke that starts light. Set `pressure` by hand when the drawing and the motion you want to teach differ, as the taper example does.
- **Paper, tints, coloured marks and filled areas** are listed and skipped in a draft. A demonstration draws graphite only, so a green arrow or a red circle cannot appear. To point at something, use a `highlight` and say it in the caption. A filled tone patch is not one mark: draw it as hatching in a separate SVG, or leave it out.
- **Text, images and clip paths** are not marks and are not listed. Put what a label says in a caption or a still.
- **A zigzag** drawn as one path with narrow V turns becomes one stroke per leg, because each turn of more than about 150 degrees counts as turning back on its own track. That is right for graphite, where a retraced corner darkens. To draw a zigzag as one continuous mark, as when showing the zigzag return strokes of the hatching error, open its turns to less than about 150 degrees, or accept one stroke per leg and give the legs `pause_ms: 0`.
- **Dashed lines** become continuous lines. A dashed construction line is usually drawn as one light line.
- Circles and ellipses start at the top and run anticlockwise, the way a right-handed illustrator usually draws them. Use `reverse` to change it.

## Rules the build enforces

These come from the [format](README.md#demonstration-files). A build that breaks one stops with the loader's message.

- At most **300 strokes**, each drawn with up to 4 paths. Backdrop marks are drawn the same way and count toward the 300. Split a larger drawing into two demonstrations, or draw it with fewer strokes. Doubled lines in lesson art (a line drawn twice to look like pencil) can usually be drawn once.
- **4 to 8 stills**, each with a text step, at different times, the last no later than the end. Make the last still the finished demonstration. Reduced motion, print and the reading view show only the stills and their text, so together they must teach the whole mark.
- At most ten minutes. Most demonstrations should run well under a minute at full speed. The learner can slow them to a quarter.
- Strokes are authored as a right-handed illustrator draws them. The left-handed setting mirrors the plate and the stroke direction, never the text.

## Write good stills and captions

A still is a frame the learner may see instead of the motion, so its text says what is on the plate and what to notice: "The pencil lands firmly at the left: the mark starts dark and wide." A caption is an instruction during motion: "Land firm, pull, and let the pencil rise." Use the craft words of the lesson. Do not mention keys, file names or units. Put a still at each change of idea: after the light layout, partway through the mark being taught, and at the finish.

## Open a step at a later part

When several steps share one demonstration, each teaching a later part of it, add `"demo_still": 3` to a step in the lesson, beside its `"demo"`. That step opens the demonstration at its third still: under motion the plate is drawn up to that still's time and play continues from there, and under reduced motion the third still shows first. Put a still at the start of each part a step teaches.

## Try it: a three-stroke demonstration from nothing

1. Make `three.svg` in any editor, or type it:

   ```xml
   <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 300 200">
     <path d="M 40 160 L 150 40" stroke="#333" stroke-width="1.5" fill="none"/>
     <path d="M 150 40 L 260 160" stroke="#333" stroke-width="1.5" fill="none"/>
     <path d="M 40 160 L 260 160" stroke="#333" stroke-width="1.5" fill="none"/>
   </svg>
   ```

2. Run `svg-strokes draft three.svg --plan three.strokes.json`. It reports 3 shapes, 3 drawn, and builds `three.demo.json`.
3. Open `three.strokes.json`. Give entry 3 `"reverse": true` so the base is drawn from right to left, finishing where the second stroke ended. Give entry 1 `"pressure": "taper"` and `"caption": "Pull the first edge up and let it lift."`. Replace the four placeholder stills with your own text, or delete the `stills` list and add a `"still"` to each entry and one fixed-time still, so there are four.
4. Run `svg-strokes build three.strokes.json` and preview the result with the graphite prototype command above.

## Worked examples

Three plates from the bundled lessons are converted in `tools/svg-strokes/worked-examples`, each as a plan and the demonstration it builds. They are examples and are not shown in any lesson. The first demonstrations shown in a lesson are the marks lesson's pressure ramp, taper and hatching in `content/studio/foundations/marks/demos`, each drawn for the purpose as a `.strokes.svg` with its plan beside it. They were authored by an AI agent and await a drawing educator's review. The line-weight plate was drawn by an AI agent and awaits an illustrator's review ([inventory](../../qa/STEP_ART_INVENTORY.md)), so the demonstration built from it is AI-drawn too. A test rebuilds each one and fails when a committed demonstration no longer matches its plan.

| Plan | From | Shows how to |
| --- | --- | --- |
| `taper.strokes.json` | The marks lesson's taper | Set pressure by hand on a converted filled shape, and add stills partway through a stroke. |
| `near-edge.strokes.json` | The line-weight lesson's second plate | Crop to one panel, reorder and reverse edges, skip doubled lines, and build tone with two separate passes. |
| `mug-rebuild.strokes.json` | The mug lesson's "build around the opening" | Cut one closed outline into parts drawn at different times, leave out the part that would retrace the rim, and move the gaze. |

The same test rebuilds every committed demonstration that has a plan beside it, the worked examples and every `*.strokes.json` under `content`, and fails when a committed `.demo.json` no longer matches its plan. Run `svg-strokes build` after editing a plan, and run the tool's tests (`cargo test --offline --locked --manifest-path tools/svg-strokes/Cargo.toml`) before committing.
