# Author a studio lesson

A pack is a directory distributed with the app. Its UTF-8 JSON index, `pack.json`, lists a shared skill vocabulary and the lesson files in display order (in format 2, display order within each topic). The [paper strip fixture](fixtures/valid/strip/lesson.json) is a complete paper-only lesson. Copy its structure to author another study. The [fixture index](fixtures/valid/pack.json) shows how to register it.

## Pack format 1

| Index field | Meaning |
| --- | --- |
| `format_version` | Integer `1`, or `2` for the additions in [Pack format 2](#pack-format-2). A format change that older readers cannot interpret requires a new format version. |
| `skills` | Nonempty array of objects with unique `id` and human-readable `title`. |
| `lessons` | Nonempty array of paths to lesson JSON files, relative to the pack root. |

| Lesson field | Meaning |
| --- | --- |
| `id`, `version`, `title` | Stable lesson ID, positive 32-bit unsigned revision, and display title. Publish one revision per lesson ID in a pack. |
| `skills`, `prerequisites` | Arrays of unique skill IDs taught and lesson IDs that prepare for this unit. Require at least one skill. Use an empty list for an entry lesson. Prerequisites form an acyclic graph. |
| `assets` | An array of local references. An empty array is valid for a text-only paper exercise. |
| `criteria` | Nonempty array of records with `id`, `skill` and `prompt`. The skill must be taught by this lesson. Write an observable check the learner can perform. |
| `steps` | Nonempty ordered array of records with `id`, `kind` and `prompt`. Add `asset` to show a local asset or `criterion` to identify a local check. |
| `transfer` | An independent exercise with its own `id`, a `prompt` and a local `criterion` ID. Learners can try it before the demonstration. |

Use step kinds `example`, `practice`, `error`, `revision`, `self_check` and `reflection`. Several consecutive example steps can show stages. Keep the prompts usable with paper, including a spoken or written way to do each check. The independent exercise should change the subject while retaining the same observable decision. In format 2, set `transfer.supporting_criteria` to the IDs of any additional checks that fit the independent subject on its printed sheet. An empty list prints just the primary check. Omitting the field retains the original packet behavior of including checks for other skills.

In format 2 a lesson can supply `left_hand_text`, a map from the exact existing prompt, headline, demonstration description, caption or still text to its left-handed wording. The loader checks the original against the lesson. A reference asset with `left_hand_description` opts into horizontal reflection and supplies its alternative description. Use it only for artwork without embedded lettering. The same wording and orientation appear in the studio, reading view and printouts.

An asset has `id`, `path`, `creator`, `source`, `rights`, `attribution` and `description`. Use the description to explain the marks, arrangement, or comparison the learner needs to perceive. State the creator and terms permitting redistribution, including the attribution that accompanies the work. `source` is provenance text. The runtime loads only the bundled file at `path`. Lesson media paths are relative to the containing lesson file. Use slash-separated relative paths without empty, dot or parent components, drive prefixes or backslashes. Files and symlinks must resolve inside their respective root.

Use IDs matching `[a-z][a-z0-9]*(-[a-z0-9]+)*`. Skill and lesson IDs are unique within their respective pack-wide namespaces. Asset and criterion IDs each have a lesson-local namespace. Steps and the transfer exercise share a lesson-local namespace so recorded exercise IDs stay unambiguous. All fields listed are required unless marked optional. Text is nonblank. Unrecognized object fields are errors.

Keep IDs when rewording text. Increase the lesson version when changing a prompt, criterion, sequence or teaching image in a released lesson. A learner's attempt identifies the stored lesson ID, version and exercise ID, and the criterion ID, skill and prompt it was judged by. A new version can reuse an ID for the same exercise. Allocate a new exercise ID when its meaning changes.

## Pack format 2

Format 2 adds topics, recorded demonstrations, step headlines, suggested minutes and drill steps ([ADR-lesson-format-2](../../docs/decisions/ADR/ADR-lesson-format-2-194173ff.md)). Set `format_version` to `2` in `pack.json` to use them. Everything in format 1 means the same in format 2. The studio reads both versions. A format 1 pack keeps loading unchanged, and it still refuses the fields below as unknown, with a message naming the field and the format version it needs. The bundled pack is format 2 because it declares topics.

The demonstration fields `backdrop`, `highlights` and `captions`, gaze entries without `x` and `y`, and the step field `demo_still` were added to format 2 before any studio that reads format 2 was released, so no released reader refuses them and the version stays 2. After the first release of a format 2 studio, an addition like these needs a new format version.

| Index field (format 2) | Meaning |
| --- | --- |
| `topics` | Required, nonempty array of objects with a unique `id` and a learner-facing `title`, such as `{ "id": "foundations", "title": "Foundations" }`. Topic IDs have their own pack-wide namespace. The array order is the taught order: the catalogue, the reading view and the printed lesson list show topics in this order, Foundations first in the bundled pack. Every topic must hold at least one lesson. |

Topics need format 2 because a format 1 reader refuses unknown fields: a pack that declared topics as format 1 would stop loading in an older studio instead of showing a flat list. A format 1 pack has no topics, and the studio lists its lessons without topic headings.

| Lesson field (format 2) | Meaning |
| --- | --- |
| `topic` | Required: the ID of one of the pack's `topics`. A lesson without a topic, or with a topic the pack does not declare, fails loading with a message listing the pack's topics. Within a topic, lessons appear in the order of the index's `lessons`. Changing a lesson's topic moves it in the catalogue and does not affect saved work. |
| `demos` | Optional array of demonstration declarations, which have the same fields as an asset: `id`, `path`, `creator`, `source`, `rights`, `attribution` and `description`. `path` names a [demonstration file](#demonstration-files) relative to the lesson file, under the same path rules as an asset. Demonstration IDs have their own lesson-local namespace. Omitting the field means no demonstrations. |

An optional `master_study` object on a lesson asset makes a five-centimetre crop available for copying from the technique library. Supply a nonblank `title` and `prompt`. The surrounding asset supplies the description, source record, creator, rights and credit. The crop dimensions refer to the physical sheet recorded by the collecting institution.

An asset can also declare an optional `glossary` array. Each entry has a `term`, a one-sentence `definition` and a one-sentence `observation` that directs attention to the picture. Optional `aliases` supply spelling and inflection variants. Names and aliases have to be distinct across the installed pack. The studio build loads the bundled pack and fails on a missing illustration, blank description, blank entry or ambiguous name.

| Step field (format 2) | Meaning |
| --- | --- |
| `demo` | Optional ID of a demonstration in this lesson's `demos`, shown with the step. |
| `demo_still` | Optional, on a step with a `demo`: the still, counted from 1, at which the step opens its demonstration. Under motion the plate opens drawn up to that still's time, and play continues from there; under reduced motion that still shows first. Use it when several steps share one demonstration and each teaches a later part of it. Default: the start, with the first still. |
| `headline` | Optional single line that leads the step, verb first, such as "Pull thirty light lines". Keep it to about nine words. |
| `minutes` | Optional suggested time for the step, a number above 0 and at most 120. `0.5` is thirty seconds. The studio clock may show it. It never advances the lesson and never records lateness. |
| `repetitions` | Repetition target of a `drill` step: an integer from 1 to 500. Required on a drill step and refused on any other kind. |

Format 2 adds the step kind `drill`: marks repeated and counted, such as thirty tapers, rather than a timed task. Give its count in `repetitions` and describe the mark in `prompt`. The learner can count or undo one paper repetition at a time. Completing a set leaves the stage open. On the third saved-sheet attempt of a lesson, its demonstration starts collapsed and remains available from Show demonstration or D.

**How the studio shows a step.** The lesson screen, the reading view and the printed exercise card lead a step with its `headline` and show its `minutes` beside the step position. A step without them falls back to its prompt: the first sentence is the headline, and a duration the prompt opens with, such as `3 minutes · `, is the suggested time. The time is shown once. A duration at the start of the prompt never stays in the text, and authored `minutes` replace it. If the prompt's first sentence repeats the headline, it is not repeated under the headline. A drill also shows its target, such as "Repeat 30 times".

**Drills in practice choices.** In format 2, drawings from drills and worked examples stay in the sketchbook. A learner may keep a private self-check with the saved page. Its judgment is excluded from skill evidence and practice recommendations. "Choose a practice" suggests a lesson because an earlier drawing showed a skill that a project needs. Its short exercise opens the suggested lesson as follows:

- When a `practice` step is checked against that skill, the exercise is that step. If a drill comes before it with no other practice step between them, the exercise starts at the nearest such drill. The learner then steps on to the practice. The choice names the warm-up and its target.
- When no practice step checks the skill, the exercise starts at the lesson's first drill. Without a drill it starts at the first practice step, or at the first step.

A drill counts repetitions. Learners can complete the drill or save its drawing without answering the self-check. Even when the step names a `criterion` and the learner marks it as observed, the drawing stays practice-only.

New drawings record whether the source step was a drill or worked example. That designation follows the page across lesson upgrades, curriculum profiles and sketchbook restores. For earlier bundled drawings, the studio looks up the kind of step in the version originally used. For an older custom drawing saved without this designation, the matching lesson version supplies the step kind when available. If that definition is missing, the studio preserves the earlier reporting behavior because the stored judgment alone cannot establish whether the page was a rehearsal.

A demonstration shows how a mark is made: its speed, taper, direction and order. It is not a tonal target, and a lesson must stay completable from the stills and text alone. The [format 2 fixture](fixtures/format-2/strip/lesson.json) is the strip lesson with a demonstration, headlines, suggested minutes and a drill step added. Its exercise and check IDs are unchanged, so saved work stays with the lesson (see "Saved work across versions" below).

## Demonstration files

A demonstration file is UTF-8 JSON of at most 4 MiB. By convention its name ends in `.demo.json`, and it lives in the lesson's folder. The loader reads and checks every declared file when the pack loads. A file that is missing, is not JSON, has an unknown field or breaks a rule below stops the pack from loading. The message names the lesson file, the demonstration ID, the demonstration file and the failing entry, such as `strokes[3].points[0]`. The [fixture demonstration](fixtures/format-2/strip/near-edge.demo.json) is a complete example. All fields are required unless marked optional, and unrecognized fields are errors.

| Field | Meaning |
| --- | --- |
| `kind` | `"strokes"`, the only kind so far. Photographed still sequences of real hands will be specified as another kind. |
| `title` | Short, nonblank name of the demonstration, such as "Taper and lift-off". |
| `plate` | `{ "width": w, "height": h }`, the drawing area in plate units, each above 0 and at most 4096. The origin is the top left, x grows to the right and y grows downward. The player scales the plate uniformly to fit, so plate units are not pixels. |
| `strokes` | Ordered array of 1 to **300 strokes** (empty for a photographic dissolve) (see "Stroke budget" below). |
| `stills` | Array of **4 to 8 stills**, each with a text step. |
| `gaze` | Optional array of gaze entries showing where the illustrator looks. |
| `backdrop` | Optional array of marks on the plate from the start, such as the subject the illustrator looks at or the edge of the sheet (see "Backdrop" below). |
| `highlights` | Optional array of at most 32 highlights that light part of the plate for a while. |
| `captions` | Optional array of captions at fixed times, for moments when no stroke starts. |

A photographic dissolve uses the same plate, captions, duration limit and 4–8 authored stills. Give `strokes` an empty array and add `dissolve` with `sharp` and `grouped` local JPEG or PNG paths relative to the demonstration file. Register both views at the same dimensions and crop. Supply 2–32 `keyframes`, each with `at_ms` and `mix`. Times start at zero and increase strictly. A mix of zero displays the sharp photograph and one displays its grouped counterpart. The player interpolates between adjacent mixes and holds a view between two equal mixes. A dissolve uses its last keyframe as its duration. It takes no pencil strokes, backdrop, highlights or gaze. For reduced motion, place stills on the fully focused or fully grouped views so learners can switch between them instantly. Reading views and printable cards embed the corresponding images locally.

A stroke is one pencil movement, drawn from its first point to its last.

| Stroke field | Meaning |
| --- | --- |
| `start_ms` | When the stroke starts, in milliseconds from the start of the demonstration, an integer from 0. A stroke never starts before the stroke listed before it. Equal starts are allowed, and strokes may overlap in time. List strokes in the order they are drawn: stepping by stroke follows this order. |
| `duration_ms` | How long the pencil takes to draw it, an integer above 0. The pencil moves along the points at a uniform pace by point index, so space the points more closely where the pencil slows. |
| `tone` | Darkness above 0 and at most 1, where 1 is the darkest mark the player draws. Layering builds darker values, as it does on paper. |
| `width` | `[thin, wide]`: the width at no pressure and at full pressure, in plate units, with 0 ≤ thin ≤ wide, wide above 0 and at most 64. Width varies linearly with pressure between them. |
| `lead` | Optional: `"point"` (the default) or `"side"` for the side of the lead held nearly flat. The player tilts its pencil glyph to match. |
| `caption` | Optional, nonblank. Shown from this stroke's start until the next stroke with a caption. |
| `points` | 2 to 256 points, each `[x, y, pressure]`. x and y lie inside the plate. Pressure runs from 0 to 1, and 0 marks a lifted end. |

| Still field | Meaning |
| --- | --- |
| `at_ms` | A time from 0 to the end of the last stroke, later than the previous still. The still shows the plate as drawn at that moment: strokes that have finished in full, and a stroke in progress drawn up to its point at that time. |
| `text` | Nonblank text step that says what the still shows. Reduced motion, print and the reading view show the stills with their text instead of motion. Make the last still the finished demonstration. |

| Gaze field | Meaning |
| --- | --- |
| `at_ms` | When the gaze dot hops to this place, later than the previous entry and no later than the end of the last stroke. The dot appears at the first entry and stays at each place until the next. |
| `x`, `y` | The place on the plate, such as the subject drawn on one side and the page on the other. Leave both out to take the dot off the plate until the next entry, as when the illustrator looks away from both to see the whole page. Giving only one is an error. |

Every still, in the player, in the reading view and on the printed card, shows the gaze ring where the illustrator looks at that still's time, so a printed demonstration keeps the looking.

**Backdrop.** A backdrop mark has the fields of a stroke without its timing or caption: `tone`, `width`, optional `lead`, and 2 to 256 `points`, each `[x, y, pressure]`. The player draws the backdrop under every stroke from the start, and every still shows it. It is not a stroke: nothing draws it, the stroke count and stepping pass it by, and it takes no time. It is drawn with the same paths as a stroke, so backdrop marks and strokes together stay within the budget of 300 marks. Keep the backdrop light, so the strokes being taught stand out.

| Highlight field | Meaning |
| --- | --- |
| `from_ms`, `until_ms` | When the highlight shows, both included. `from_ms` is no later than `until_ms`, and `until_ms` is no later than the end of the last stroke. |
| `width` | The band's width in plate units, above 0 and at most the plate's longer side. |
| `points` | 2 to 64 points `[x, y]` on the plate along the middle of the band. Two points make a straight band, such as across the gap the next hatching stroke halves or along the segment being checked. |

A highlight is a faint band of the studio's construction colour under the marks, the colour the studio uses for what it shows rather than what the pencil draws. Highlights show in the stills that fall within their time. Name what a highlight points out in a caption or a still's text as well, because colour alone does not reach every learner.

| Caption field | Meaning |
| --- | --- |
| `at_ms` | When the caption appears, later than the previous timed caption and no later than the end of the last stroke. It shows until the next caption, a stroke's or a timed one. When a stroke's caption starts at the same time, the stroke's caption is shown. |
| `text` | Nonblank, written as an instruction like a stroke's caption: "Look at the cup before each mark." |

**Tools.** `studio_curriculum::Demonstration::from_json` checks demonstration JSON that is not yet in a pack by every rule above, and `Demonstration::load` checks a file on disk. Both give the loader's own messages, so a tool need not declare a demonstration in a temporary pack to validate it.

The demonstration lasts until its last stroke ends, at most 600000 ms (ten minutes). Nothing plays until the learner asks, and nothing repeats unless the learner turns repeat on. The player offers play and pause, step by stroke, a scrubber and speeds from 0.25x to 1x.

**Stroke budget.** A demonstration holds at most 300 strokes, and the player draws each stroke with at most 4 paths: a core ribbon whose width follows pressure and up to three fainter jittered ribbons, over one paper-grain image. The file holds only the centre line, so the player chooses the paths, and a demonstration needs at most 1200 paths for its strokes and backdrop marks together, plus one faint band for each highlight shown (at most 32). This is the measured budget accepted for the decision. It held a steady 60 frames a second on the measuring Mac with finished strokes kept in cached views, and slower machines are still unmeasured ([evidence](../../docs/evidence/graphite-prototype.md)). A file over the budget fails to load with a message giving its stroke count and the limit. Split it into two demonstrations or draw it with fewer strokes.

**Authoring strokes.** One path never darkens where it overlaps itself, but separate strokes do, as graphite does. Author a stroke that crosses itself or turns back on its own track by more than about 150 degrees as separate strokes. Keep gentle curves and sharp corners that do not overlap as one stroke. A zigzag with narrow V turns therefore becomes one stroke per leg: each turn of more than about 150 degrees starts a new stroke. Strokes are authored as a right-handed illustrator draws them. The left-handed setting mirrors the plate and the stroke direction, and never the text.

**What the format leaves out, and why.** Each of these was considered and left out on purpose; a change needs the decision's terms revisited first.

- *Ink colour.* A demonstration draws graphite only and shows how a mark is made, not a tonal or colour target. The studio's own construction colour appears only in highlights and the gaze ring.
- *Tone that changes along a stroke.* Each stroke's paths are one colour each, and a tone ramp along one path would need more paths per stroke than the budget of 4. Pressure shows as width and in the pressure bar, and darker values come from layering, as on paper.
- *Text on the plate.* Words drawn on the plate would not scale with the studio's type size, would not reach assistive technology in reading order, and would be mirrored with the plate for left-handed learners. Captions and still texts carry the words.
- *Eraser marks and lifting.* Lifting graphite with a kneaded eraser needs a real hand, which the decision gives to photographed still sequences. A pressure of 0 already marks where the pencil leaves the paper.
- *Ghost passes* (a hovering pencil that leaves no mark). Not yet: the ghosting demonstration (I-demo-line-control) will show whether it needs a stroke that draws nothing; until then, light strokes and captions describe it.
- *Dashed strokes.* A pencil draws a dashed construction line as one light line or as separate short strokes, and the converter turns dashes into one line.
### Photographic sequences

In format 2 a demo declaration may point to a photographic sequence. Its JSON object holds `kind` set to `"photographs"`, a nonblank `title` and a `photographs` array with six to twelve entries. Each entry gives `right` and `left` as local JPEG or PNG paths relative to the **sequence file**, and `text` as a nonblank caption. The two images show the same movement from the perspective of the chosen drawing hand. The sequence's declaration in the lesson carries the source, creation method, redistribution terms and model-release information.

The studio steps these frames manually with arrow keys and photograph buttons. The hand switch changes only the photograph. The reading view and printable exercise card include both hand views with their captions. [Complete six-frame sequence](../studio/line-weight/hand-studies/lift/sequence.json) · [Generated photographic reference decision](../../docs/decisions/ADR/ADR-generated-teaching-photographs-729cd8bf.md)

**Converting art.** The `svg-strokes` tool turns an SVG drawing, such as a lesson's art source, into a first-draft demonstration and a stroke plan that sets order, direction, speed, pressure, captions and stills without code. [Author a demonstration](DEMONSTRATION_AUTHORING.md)

## Saved work across versions

The version records what the learner saw. It does not decide whether saved work still belongs to the lesson. A picture-only or wording-only change keeps a learner's drawings and resume point with the lesson. Only a change to the lesson's steps or self-check criteria breaks the link.

- **Drawings.** A saved drawing belongs to the installed lesson with its lesson ID while that lesson still has its exercise ID, as a step or the independent exercise, and still defines its criterion ID with the same skill and prompt. The sketchbook, comparison, lesson close, portfolio and kept reviews then treat it as a drawing of the current lesson, whatever version it was saved under.
- **Resume point.** The studio resumes at the saved exercise ID in the lesson with the saved lesson ID.
- **Steps.** Keep a step's ID when you reword it, illustrate it or move it. Give it a new ID when its task changes. Drawings of the old task then show as drawings from an earlier version of the lesson, and a resume point at the old step no longer resumes.
- **Checks.** A criterion whose prompt or skill changes is a different check, even with the same ID. Drawings judged by the old check keep the check they were judged by and stay in the sketchbook, but no longer count as the current lesson's. Give a check that asks something new a new ID. The learner library refuses a second prompt for the same lesson version and criterion ID, so a changed check always needs a new version.

## Validation fixtures

| Directory | Expected result |
| --- | --- |
| [valid](fixtures/valid/) | The worked example, deliberate error, revision, self-check and unseen exercise run on paper. |
| [missing-asset](fixtures/missing-asset/) | An asset declaration refers to an absent image. |
| [broken-reference](fixtures/broken-reference/) | A step refers to a criterion that the lesson does not define. |
| [cycle](fixtures/cycle/) | Two lessons require each other. |
| [format-2](fixtures/format-2/) | The strip lesson in format 2, with a demonstration file, step headlines, suggested minutes and a drill step. The loader tests derive a missing demonstration file, malformed stroke files, an over-budget demonstration and unknown fields from it. |
| [demo-player](fixtures/demo-player/) | Loads. A lesson with two synthetic demonstrations for the studio's demonstration player: a small one with captions, a gaze track and a side-of-lead stroke, and one at the 300-stroke budget for frame-time measurement. A second lesson, `looking`, has a cup and a sheet as a backdrop, a gaze ring that hops between them and leaves the plate at the end, highlights, a timed caption, and a second step that opens the same demonstration at its second still. [generate.py](fixtures/demo-player/generate.py) rewrites all three files. They are test strokes, not shipped curriculum. To try the player, run the studio with `DLE_CURRICULUM_DIR` set to this directory's absolute path. |

A format 2 lesson demonstration declaration may set `stills_only` to true. The studio then presents its captioned stills and permits manual stepping and scrubbing. Omitted or false allows authored motion when the learner enables it. The Linux assembler sets this field on its installed copies until playback qualification is complete.

A format 2 step can supply `troubleshooting` with a `symptom`, a possible `cause`, and a short `drill` action label. The catalogue lists the suggestions included in the installed pack. Choosing a drill starts that exact step. Each criterion can also supply a short `label` to distinguish two checks of the same skill, such as tracing edges on the egg and tracing edges on the transfer cup. Historical judgments retain their original criterion ID and prompt.

An optional array of authored `phrases` on a troubleshooting entry supplies everyday descriptions for the pilot question field. The local trial (`DLE_PILOT_LOOKUP=1`) accepts a single matching entry, matching whole words across case and punctuation. A question with no unique match leaves the manual symptom list available. The matched action opens the same exercise the author selected in the catalogue. Questions are ephemeral.
