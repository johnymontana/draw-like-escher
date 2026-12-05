# Step illustration inventory

Every step of every lesson in `content/studio`, in pack order, with its picture or the reason it has none. A test in `crates/curriculum/tests/step_art_inventory.rs` fails when a step is missing from this file, when a row names a step that does not exist, when a row marked illustrated names a picture the step does not show, or when a step marked as an exception has a picture.

Statuses:

- **illustrated**: the step shows the named picture.
- **exception**: the step deliberately has no picture, for the reason given.
- **pending**: a picture would help and has not been drawn yet. When one is added, change the row to illustrated.

Totals: 213 steps; 149 illustrated, 64 exceptions, 0 pending. Every lesson has at least one illustrated step.

Pictures marked “AI-drawn” were drawn by an AI agent (Claude) for this project on 2026-12-03 as SVG sources with PNG rasters rendered beside them at 2400 pixels wide, or 4000 pixels wide for the mug, marks and line-weight lessons, whose art is checked on a full-screen stage (I-art-resolution; `tools/render-art`). They are teaching diagrams, not scans or photographs, and await an illustrator's and a drawing educator's review. The transfer exercise at the end of each lesson is not a step: the player shows it as the last stage (for the mug, “Step 11 of 11”), but lesson format 1 gives it no picture field, so it is not listed and cannot be illustrated until a later lesson format allows it.

## `mug` · The shape inside a handle

`content/studio/mug/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `first-draft` | practice | illustrated | `study` |
| 2 | `see-table` | example | illustrated | `observe` |
| 3 | `grip-minute` | example | exception | The six grip photographs are the demonstration for this step. |
| 4 | `locate` | example | illustrated | `landmarks` |
| 5 | `connect` | example | illustrated | `opening` |
| 6 | `surround` | example | illustrated | `rebuild` |
| 7 | `remembered-oval` | error | illustrated | `compare` |
| 8 | `one-edge` | revision | illustrated | `one-edge` · new, AI-drawn, awaiting illustrator review |
| 9 | `record` | self-check | illustrated | `record` · new, AI-drawn, awaiting illustrator review |
| 10 | `quarter-turn` | practice | exception | The step opens “Hide the example”: the turned mug, not a picture, must decide where the new landmarks go. A drawn plan of the turn was made and withdrawn for this reason. |
| 11 | `next-study` | reflection | illustrated | `next-study` · new, AI-drawn, awaiting illustrator review |

## `line-weight-warmup` · Line-weight warm-up

`content/studio/line-weight/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `look` | example | illustrated | `look` · new, AI-drawn (I-line-weight-art), awaiting illustrator review |
| 2 | `draw` | practice | illustrated | `draw` · new, AI-drawn (I-line-weight-art), awaiting illustrator review |
| 3 | `reverse` | error | illustrated | `reverse` · new, AI-drawn (I-line-weight-art), awaiting illustrator review |
| 4 | `repair` | revision | illustrated | `repair` · new, AI-drawn (I-line-weight-art), awaiting illustrator review |
| 5 | `check` | self-check | illustrated | `check` · new, AI-drawn (I-line-weight-art), awaiting illustrator review |

## `materials` · Meet your graphite kit

`content/studio/foundations/materials/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `lay-out` | practice | illustrated | `tools` |
| 2 | `prepare` | example | exception | Six captioned photographs demonstrate shaping and testing a long point. |
| 3 | `swatches` | drill | exception | The learner supplies the comparison by making five physical marks at the same pressure. |
| 4 | `tooth` | practice | illustrated | `paper-tooth` |
| 5 | `erase` | example | exception | The learner compares the lifted and cleared areas on their own pair of patches. |
| 6 | `repair` | revision | exception | The learner tips their own swatch towards the light to find the groove. |
| 7 | `check` | self-check | exception | Learners cover and uncover labels on their own swatch ladder to perform the check. |

## `hold-and-move` · Hold the pencil and move from the shoulder

`content/studio/foundations/hold-and-move/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `try-two-grips` | example | exception | The photographed demonstration supplies the point and side grips. |
| 2 | `float-the-arm` | example | illustrated | `reach` · generated whole-arm photograph |
| 3 | `ghost-the-edge` | example | exception | The ghost-line demonstration shows the two rehearsals and the visible stroke. |
| 4 | `six-landings` | drill | exception | The learner draws six edges next to the demonstration, then compares their own landings. |
| 5 | `check-the-landing` | self_check | exception | Compare the endpoints on the learner's own paper. |
| 6 | `try-a-new-span` | revision | exception | The learner changes their own reach and keeps both lines. |

## `marks` · Four marks across the pencil range

`content/studio/foundations/marks/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `sample` | practice | exception | Try-first baseline: the drawing is made before any example, so a picture would set the answer. The learner compares this first attempt with the later examples. |
| 2 | `lift` | example | illustrated | `taper` · generated graphite illustration |
| 3 | `taper-set` | drill | exception | The taper demonstration models the motion before the learner fills three rows on paper. |
| 4 | `repeat` | example | illustrated | `families` · generated graphite illustration |
| 5 | `roll` | practice | illustrated | `families` · generated graphite illustration and side-of-lead demonstration |
| 6 | `compare` | error | illustrated | `match` |
| 7 | `adjust` | revision | exception | The error card or example just before this step already shows the target of this revision; a second copy would repeat it. (`match`) |
| 8 | `inspect` | self-check | illustrated | `pleat` · new, AI-drawn, awaiting illustrator review |

## `gesture` · Capture the movement before the detail

`content/studio/foundations/gesture/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `half-minute` | practice | illustrated | `twig` |
| 2 | `watch` | example | exception | A thirty-second stroke demonstration and its five stills show the full motion. |
| 3 | `minute` | practice | illustrated | `twig` |
| 4 | `two-minutes` | practice | illustrated | `fold` |
| 5 | `five-minutes` | drill | illustrated | `group` |
| 6 | `read` | self-check | exception | Learners cover and uncover their own drawings to test the main movement. |

## `measure` · Measure the bottle before its label

`content/studio/foundations/measure/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `guess` | practice | exception | Try-first baseline: the drawing is made before any example, so a picture would set the answer. |
| 2 | `sight` | example | illustrated | `sight` |
| 3 | `block` | example | illustrated | `envelope` |
| 4 | `wide` | error | illustrated | `broad` |
| 5 | `reblock` | revision | exception | The error card or example just before this step already shows the target of this revision; a second copy would repeat it. (`broad`) |
| 6 | `resight` | self-check | illustrated | `sight` · existing picture, now also shown at this step |

## `escher-edge` · Two shapes, one edge

`content/studio/escher/edge/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `rectangle` | example | illustrated | `silhouettes` |
| 2 | `recognize` | example | illustrated | `silhouettes` |
| 3 | `draw` | practice | exception | Own subject: the learner draws their own specimen, route or invention; the lesson's earlier picture already shows the form, and a model here would be copied instead of observed. |
| 4 | `sliver` | error | illustrated | `sliver` · new, AI-drawn, awaiting illustrator review |
| 5 | `edit` | revision | exception | The error card or example just before this step already shows the target of this revision; a second copy would repeat it. (`sliver`, left panel) |
| 6 | `space-study` | practice | exception | The error card or example just before this step already shows the target of this revision; a second copy would repeat it. (`silhouettes`, right panel) |
| 7 | `read` | self-check | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |

## `ui-alternatives` · Eight ways to save a field note

`content/studio/ui/alternatives/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `task` | example | illustrated | `eight` |
| 2 | `variants` | example | illustrated | `eight` |
| 3 | `eight` | practice | exception | Own subject: the learner draws their own specimen, route or invention; the lesson's earlier picture already shows the form, and a model here would be copied instead of observed. |
| 4 | `copies` | error | illustrated | `copies` · new, AI-drawn, awaiting illustrator review |
| 5 | `regroup` | revision | illustrated | `regroup` · new, AI-drawn, awaiting illustrator review |
| 6 | `space-study` | practice | illustrated | `gaps` · new, AI-drawn, awaiting illustrator review |
| 7 | `compare` | self-check | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |

## `nature-observe` · Look twice at one leaf

`content/studio/nature/observe/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `choose` | example | illustrated | `leaf` |
| 2 | `detail` | example | illustrated | `leaf` |
| 3 | `record` | practice | exception | Own subject: the learner draws their own specimen, route or invention; the lesson's earlier picture already shows the form, and a model here would be copied instead of observed. |
| 4 | `guess` | error | illustrated | `guess` · new, AI-drawn, awaiting illustrator review |
| 5 | `rewrite` | revision | exception | The error card or example just before this step already shows the target of this revision; a second copy would repeat it. (`guess` shows a located note with its leader) |
| 6 | `test` | self-check | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |

## `angles` · Sight a plumb and carry an angle

`content/studio/foundations/angles/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `predict` | practice | illustrated | `unmarked` |
| 2 | `plumb` | example | exception | The photographic demonstration reveals the predicted plumb and shows the angle transfer. |
| 3 | `angle` | example | exception | A timed six-still recording carries a measured slope from a pitcher to paper. |
| 4 | `three-pairs` | drill | exception | Learners choose three physical landmark pairs from their own subject and test them. |
| 5 | `repair` | revision | illustrated | `trial` |
| 6 | `check` | self-check | exception | The learner compares a real hanging pencil with the drawing and subject. |

## `values` · Group light and shadow

`content/studio/foundations/values/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `set-light` | practice | illustrated | `lamp-plan` · new, AI-drawn, awaiting illustrator review |
| 2 | `scale` | example | illustrated | `scale` · generated graphite illustration |
| 3 | `three-planes` | example | illustrated | `fold` · generated reference |
| 4 | `spotty` | error | illustrated | `masses` |
| 5 | `join` | revision | exception | The error card or example just before this step already shows the target of this revision; a second copy would repeat it. (`masses`) |
| 6 | `squint` | self-check | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |

## `sphere-light` · Turn light around a sphere

`content/studio/foundations/sphere-light/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `look` | practice | illustrated | `sphere` |
| 2 | `build` | example | illustrated | `graphite-sphere` |
| 3 | `bounce` | example | illustrated | `graphite-sphere` |
| 4 | `cast` | practice | illustrated | `sphere` |
| 5 | `three` | drill | illustrated | `graphite-sphere` |
| 6 | `repair` | revision | illustrated | `graphite-sphere` |
| 7 | `squint` | self-check | illustrated | `sphere` |

## `side-light` · Study five forms in one light

`content/studio/foundations/side-light/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `observe-sphere` | practice | illustrated | `sphere` · generated reference |
| 2 | `observe-cube` | practice | illustrated | `cube` · generated reference |
| 3 | `observe-cylinder` | practice | illustrated | `cylinder` · generated reference |
| 4 | `observe-fold` | practice | illustrated | `fold` · generated reference |
| 5 | `observe-twig` | practice | illustrated | `twig` · generated reference |
| 6 | `observe-group` | self-check | illustrated | `group` · generated reference |

## `hatching` · Turn a cylinder with hatching

`content/studio/foundations/hatching/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `set-up` | practice | illustrated | `can-setup` · new, AI-drawn, awaiting illustrator review |
| 2 | `wrap` | example | illustrated | `wrap` · generated graphite illustration and contour demonstration |
| 3 | `cross` | example | illustrated | `cross` · generated graphite illustration and shadow demonstration |
| 4 | `flat` | error | illustrated | `flat` |
| 5 | `reshape` | revision | exception | The six-stage kneaded eraser sequence shows contact and lift. |
| 6 | `mask` | self-check | illustrated | `cross` · generated graphite illustration with the second silhouette masked |

## `ellipses` · Ellipses with round ends

`content/studio/foundations/ellipses/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `first-try` | practice | exception | Try-first baseline: the three ellipses are drawn before any example, so a picture would set the answer. |
| 2 | `axes` | example | illustrated | `axes` · new, AI-drawn (I-ellipses-lesson), awaiting illustrator review |
| 3 | `orbit` | example | illustrated | `orbit` · new, AI-drawn (I-ellipses-lesson), awaiting illustrator review |
| 4 | `twenty` | drill | illustrated | `drill` · new, AI-drawn (I-ellipses-lesson), awaiting illustrator review |
| 5 | `pointed` | error | illustrated | `pointed` · new, AI-drawn (I-ellipses-lesson), awaiting illustrator review |
| 6 | `round-again` | revision | exception | The error card or example just before this step already shows the target of this revision; a second copy would repeat it. (`pointed`, left panel) |
| 7 | `axes-check` | self-check | illustrated | `check` · new, AI-drawn (I-ellipses-lesson), redrawn with a cross and a "pointed" label at the pointed end (I-new-lessons-finish), awaiting illustrator review |

## `space` · A box and a cup at eye level

`content/studio/foundations/space/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `level` | practice | illustrated | `eye-level` · new, AI-drawn, awaiting illustrator review |
| 2 | `box` | example | illustrated | `box` |
| 3 | `ellipses` | example | illustrated | `cup` |
| 4 | `diverge` | error | illustrated | `edges` |
| 5 | `align` | revision | illustrated | `align` · new, AI-drawn, awaiting illustrator review |
| 6 | `compare` | self-check | illustrated | `cup` · existing picture, now also shown at this step |

## `maps-landmarks` · Three marks for a stranger

`content/studio/maps/landmarks/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `survey` | example | illustrated | `survey` |
| 2 | `strip` | example | illustrated | `route` |
| 3 | `route` | practice | exception | Own subject: the learner draws their own specimen, route or invention; the lesson's earlier picture already shows the form, and a model here would be copied instead of observed. |
| 4 | `repeated-chair` | error | illustrated | `survey` |
| 5 | `swap` | revision | illustrated | `clock-fork` · new, AI-drawn, awaiting illustrator review |
| 6 | `reader` | self-check | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |

## `texture` · Describe three surfaces with fewer marks

`content/studio/foundations/texture/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `samples` | practice | illustrated | `surfaces` · generated graphite illustration |
| 2 | `pattern` | example | illustrated | `clues` |
| 3 | `turn` | example | illustrated | `surfaces` · generated graphite illustration |
| 4 | `stamp` | error | illustrated | `regular` |
| 5 | `edit` | revision | exception | The scumbling and stippling demonstration shows how the two patches approach one value. |
| 6 | `back-up` | self-check | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |

## `edges` · Hard, soft and lost edges

`content/studio/foundations/edges/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `try-first` | practice | exception | Try-first baseline: the drawing is made before any example, so a picture would set the answer. |
| 2 | `three-kinds` | example | illustrated | `kinds` · new, AI-drawn (I-edges-lesson), awaiting illustrator review. Vector strokes cannot fade as graphite does: a real graphite plate of the three edges is needed (I-graphite-plates). |
| 3 | `feather` | drill | illustrated | `feather` · new, AI-drawn (I-edges-lesson), awaiting illustrator review |
| 4 | `lost-and-found` | example | illustrated | `map` · new, AI-drawn (I-edges-lesson) from the strokes of the `lost-found` demonstration the step also shows, awaiting illustrator and educator review. A real graphite plate of the finished egg is needed for a true soft edge (I-graphite-plates). |
| 5 | `outline` | error | illustrated | `wire` · new, AI-drawn (I-edges-lesson), awaiting illustrator review |
| 6 | `soften` | revision | exception | The error card or example just before this step already shows the target of this revision; a second copy would repeat it. (`wire`, `map`) |
| 7 | `trace` | self-check | exception | The check runs on the real egg and the learner's own page, traced with the pencil, so a picture would add nothing or give the answer away. |

## `compose` · Choose the first place the eye lands

`content/studio/foundations/compose/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `three` | practice | exception | Try-first baseline: the drawing is made before any example, so a picture would set the answer. |
| 2 | `space` | example | illustrated | `arrangements` |
| 3 | `expand` | example | illustrated | `contrast` |
| 4 | `tangent` | error | illustrated | `tangent` |
| 5 | `shift` | revision | exception | The error card or example just before this step already shows the target of this revision; a second copy would repeat it. (`contrast`) |
| 6 | `read` | self-check | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |

## `escher-tile` · A tile that travels in a straight line

`content/studio/escher/tile/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `cut` | example | illustrated | `slide` |
| 2 | `translate` | example | illustrated | `slide` |
| 3 | `repeat` | practice | illustrated | `nine` |
| 4 | `flip` | error | illustrated | `flip` · new, AI-drawn, awaiting illustrator review |
| 5 | `repair` | revision | exception | The error card or example just before this step already shows the target of this revision; a second copy would repeat it. (`slide` shows the equal attachment heights to restore) |
| 6 | `bird-predict` | example | illustrated | `bird-predict` · one bird and its empty neighboring cell |
| 7 | `bird-proof` | example | illustrated | `bird-proof` · matching copies, with interior details covered |
| 8 | `edge-test` | self-check | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |

## `escher-pivot` · Predict a quarter turn

`content/studio/escher/pivot/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `anchor` | example | illustrated | `pivot` |
| 2 | `predict` | example | illustrated | `pivot` |
| 3 | `trace` | practice | illustrated | `pivot` · existing picture, now also shown at this step |
| 4 | `drift` | error | illustrated | `drift` · new, AI-drawn, awaiting illustrator review |
| 5 | `correct` | revision | illustrated | `drift` · new, AI-drawn, awaiting illustrator review |
| 6 | `check` | self-check | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |

## `escher-stairs` · Find the impossible junction

`content/studio/escher/stairs/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `build` | example | illustrated | `junction` |
| 2 | `bridge` | example | illustrated | `junction` |
| 3 | `walk` | practice | illustrated | `levels` · new, AI-drawn, awaiting illustrator review |
| 4 | `mistake` | error | illustrated | `steps-down` · two flights with four equal rises and four equal drops |
| 5 | `alter` | revision | illustrated | `level-join` · new, AI-drawn, awaiting illustrator review |
| 6 | `follow` | self-check | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |

## `ui-hierarchy` · Make the first action visible

`content/studio/ui/hierarchy/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `two` | example | illustrated | `hierarchy` |
| 2 | `gaps` | example | illustrated | `hierarchy` |
| 3 | `point` | practice | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |
| 4 | `competition` | error | illustrated | `competition` · new, AI-drawn, awaiting illustrator review |
| 5 | `change` | revision | exception | The error card or example just before this step already shows the target of this revision; a second copy would repeat it. (`competition`, left card) |
| 6 | `weight-study` | practice | illustrated | `weights` · new, AI-drawn, awaiting illustrator review |
| 7 | `retest` | self-check | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |

## `ui-flow` · Show what happens after a tap

`content/studio/ui/flow/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `cards` | example | illustrated | `states` |
| 2 | `branch` | example | illustrated | `states` |
| 3 | `trace` | practice | illustrated | `states` · existing picture, now also shown at this step |
| 4 | `dead-end` | error | illustrated | `dead-end` · new, AI-drawn, awaiting illustrator review |
| 5 | `restore` | revision | illustrated | `dead-end` · new, AI-drawn, awaiting illustrator review |
| 6 | `travel` | self-check | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |

## `ui-reader` · Test a paper interface with a reader

`content/studio/ui/reader/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `roles` | example | illustrated | `reader` |
| 2 | `notes` | example | illustrated | `reader` |
| 3 | `quiet` | practice | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |
| 4 | `leading` | error | exception | Behaviour of a person during a test (what the facilitator says); a drawn scene would be decorative. |
| 5 | `change` | revision | illustrated | `sibling` · new, AI-drawn, awaiting illustrator review |
| 6 | `alone` | self-check | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |

## `maps-scale` · Fit a walk on a pocket sheet

`content/studio/maps/scale/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `bar` | example | illustrated | `measured` |
| 2 | `turn` | example | illustrated | `estimate` |
| 3 | `lay-out` | practice | illustrated | `estimate` · existing picture, now also shown at this step |
| 4 | `compress` | error | illustrated | `compress` · new, AI-drawn, awaiting illustrator review |
| 5 | `repair` | revision | illustrated | `compress` · new, AI-drawn, awaiting illustrator review |
| 6 | `verify` | self-check | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |

## `maps-contours` · Read a hill in plan and profile

`content/studio/maps/contours/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `survey` | example | illustrated | `points` |
| 2 | `crossings` | example | illustrated | `hill` |
| 3 | `lift` | practice | illustrated | `lift` · new, AI-drawn, awaiting illustrator review |
| 4 | `inspect` | example | illustrated | `profile` |
| 5 | `false-peak` | error | illustrated | `false-peak` · new, AI-drawn, awaiting illustrator review |
| 6 | `reroute` | revision | exception | The error card or example just before this step already shows the target of this revision; a second copy would repeat it. (`hill` and `profile`) |
| 7 | `check` | self-check | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |

## `maps-legend` · Letter a map that fits in a pocket

`content/studio/maps/legend/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `trace` | example | illustrated | `collision` |
| 2 | `separate` | example | illustrated | `pocket-key` |
| 3 | `letter` | practice | exception | The error card or example just before this step already shows the target of this revision; a second copy would repeat it. (`pocket-key` shows the four-item key and clear lettering) |
| 4 | `confuse` | error | illustrated | `collision` · existing picture, now also shown at this step |
| 5 | `clear` | revision | exception | The error card or example just before this step already shows the target of this revision; a second copy would repeat it. (`pocket-key`) |
| 6 | `weight-study` | practice | illustrated | `route-weight` · new, AI-drawn, awaiting illustrator review |
| 7 | `audit` | self-check | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |

## `nature-inset` · Point from a leaf to its detail

`content/studio/nature/inset/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `orient` | practice | exception | Own subject: the learner draws their own specimen, route or invention; the lesson's earlier picture already shows the form, and a model here would be copied instead of observed. |
| 2 | `reverse` | example | illustrated | `views` |
| 3 | `enlarge` | example | illustrated | `inset` |
| 4 | `float` | error | illustrated | `orphan` |
| 5 | `connect` | revision | illustrated | `inset` · existing picture, now also shown at this step |
| 6 | `reader` | self-check | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |

## `nature-specimens` · Compare two specimens at one scale

`content/studio/nature/specimens/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `pair` | practice | exception | Own subject: the learner draws their own specimen, route or invention; the lesson's earlier picture already shows the form, and a model here would be copied instead of observed. |
| 2 | `measure` | example | illustrated | `equal-bars` |
| 3 | `scale` | example | illustrated | `realign` |
| 4 | `confound` | error | illustrated | `mixed-bars` |
| 5 | `restore` | revision | illustrated | `realign` · existing picture, now also shown at this step |
| 6 | `read` | self-check | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |

## `nature-return` · Revisit the same subject

`content/studio/nature/return/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `set-up` | practice | illustrated | `page` |
| 2 | `early` | example | illustrated | `early` |
| 3 | `late` | example | illustrated | `late` |
| 4 | `guess` | error | illustrated | `evidence` |
| 5 | `return` | revision | exception | Return visit on a later date to the learner's own subject; the dated seed photographs already show the supplied pair. |
| 6 | `distinguish` | self-check | illustrated | `evidence` · two dated studies of the photographed seed and a scale caution |

## `nature-project` · Two visits, one field spread

`content/studio/nature/project/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `brief` | practice | illustrated | `spread` |
| 2 | `evidence` | example | illustrated | `dated-seed` |
| 3 | `measure` | practice | illustrated | `dated-seed` · existing picture, now also shown at this step |
| 4 | `cause` | error | illustrated | `claim` · new, AI-drawn, awaiting illustrator review |
| 5 | `revise` | revision | illustrated | `leaders` · new, AI-drawn, awaiting illustrator review |
| 6 | `curate` | self-check | exception | Selection and captioning of the learner's own pages; there is nothing to see beyond them. |

## `maps-project` · A pocket map for someone else

`content/studio/maps/project/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `field-brief` | practice | illustrated | `terrain` |
| 2 | `structure` | example | illustrated | `terrain` |
| 3 | `estimate` | example | illustrated | `reader-copy` |
| 4 | `wrong-turn` | error | illustrated | `wrong-turn` · new, AI-drawn, awaiting illustrator review |
| 5 | `repair` | revision | illustrated | `wrong-turn` · new, AI-drawn, awaiting illustrator review |
| 6 | `read-route` | self-check | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |
| 7 | `read-slope` | self-check | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |
| 8 | `edition` | reflection | exception | Selection and captioning of the learner's own pages; there is nothing to see beyond them. |

## `escher-project` · A key becomes a landscape

`content/studio/escher/project/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `origin` | example | illustrated | `strip` |
| 2 | `middle` | practice | illustrated | `nine` |
| 3 | `reject` | error | illustrated | `reject` · new, AI-drawn, awaiting illustrator review |
| 4 | `sequence` | revision | exception | The error card or example just before this step already shows the target of this revision; a second copy would repeat it. (`strip`) |
| 5 | `cover` | self-check | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |
| 6 | `curate` | reflection | exception | Selection and captioning of the learner's own pages; there is nothing to see beyond them. |

## `ui-project` · Find yesterday’s note and repair its location

`content/studio/ui/project/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `scenario` | example | illustrated | `cards` |
| 2 | `make` | practice | exception | Own subject: the learner draws their own specimen, route or invention; the lesson's earlier picture already shows the form, and a model here would be copied instead of observed. |
| 3 | `observe` | practice | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |
| 4 | `ambiguous` | error | illustrated | `ambiguous` · new, AI-drawn, awaiting illustrator review |
| 5 | `rework` | revision | illustrated | `ambiguous` · new, AI-drawn, awaiting illustrator review |
| 6 | `solo` | self-check | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |
| 7 | `portfolio` | reflection | exception | Selection and captioning of the learner's own pages; there is nothing to see beyond them. |

## `atlas-block` · An atlas of one square block

`content/studio/atlas/block/lesson.json`

| # | Step | Kind | Status | Picture or reason |
| --- | --- | --- | --- | --- |
| 1 | `route` | example | illustrated | `walk` |
| 2 | `specimen` | example | illustrated | `study` |
| 3 | `tile` | example | illustrated | `repeat` |
| 4 | `retrieval` | example | illustrated | `lookup` |
| 5 | `assemble` | practice | illustrated | `accordion` · new, AI-drawn, awaiting illustrator review |
| 6 | `broken-link` | error | illustrated | `broken-link` · new, AI-drawn, awaiting illustrator review |
| 7 | `repair` | revision | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |
| 8 | `reader-test` | self-check | exception | Reader or covered-reference test: the check runs on the learner's own page and a reader's response, so a picture would add nothing or give the answer away. |
