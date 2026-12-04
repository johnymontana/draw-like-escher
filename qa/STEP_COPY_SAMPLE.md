# Step headlines: sample for the educator review (I-step-copy)

Every step of 28 lessons (177 steps) now leads with an authored headline: one line of at most nine words, verb first, that tells a learner with a pencil in hand what to do now. The studio used to derive the headline from the first sentence of the prompt, which sometimes gave a setting ("Sit still"), a credit line ("Photograph by Amada44, 19 December 2009") or a panel label ("Panel 1 · Route") instead of the action. The prompts, step IDs and self-check criteria are unchanged, so saved drawings stay with their lessons. Each changed lesson's version went up by one.

**Status: written by the implementing agent; a drawing educator has not reviewed it yet.** This review is an outstanding check on the issue.

How the headlines were written:

- The headline names the action of the step, not its setting. Where the prompt's first sentence already gave that action, the headline sharpens it rather than repeating it.
- A headline names a pencil grade only where the prompt names it (the values and hatching lessons); the check fails a headline that names a grade its prompt does not.
- Minutes appear only where the prompt states the time. In these 28 lessons that is one step: "Spend half a minute in each box" across eight boxes, so 4 minutes. No timing was invented for an untimed step.
- The marks and mug lessons gained their headlines later, with their demonstrations (issue/demo-marks and issue/demo-mug, merged on 2026-12-04): 6 marks steps and 10 mug steps, mug with minutes on every step. They are not in the sample below; an educator reviewing it should read them in `content/studio/foundations/marks/lesson.json` and `content/studio/mug/lesson.json`. The two new lessons, ellipses and edges, already had authored headlines and minutes. All 207 steps of the pack now have a headline.

The check is `crates/curriculum/tests/step_headlines.rs`. It fails the build when a step in a format 2 lesson has no headline, a headline of more than nine words, a headline that opens with a word such as "The" or "If" rather than a verb, a grade its prompt does not name, a headline repeated within its lesson, or a prompt that states a time without `minutes`.

Please mark each row: keep it, or write the headline you would use. Reading the headline aloud, then the prompt, is the quickest test: the headline should be the thing you would say to a learner whose eyes are on the paper.

## Thirty steps

One or two steps from each of 21 lessons, covering every step kind these lessons use (none has a drill step), and the cases the old rule handled worst: a setting, a credit line, a quoted task and a panel label as the first sentence.

| # | Lesson | Step | Kind | Old derived headline (first sentence of the prompt) | New headline | Minutes | Educator: keep, or change to |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | Line-weight warm-up | `look` | example | Fold a paper strip like a tent | Trace the tent’s two sloping edges in the air | — | |
| 2 | Line-weight warm-up | `repair` | revision | Lift the far line with your eraser and pass once over the near line | Lift the far line and darken the near one | — | |
| 3 | Measure the bottle before its label | `sight` | example | Sit still | Sight how many widths fit the bottle’s height | — | |
| 4 | Measure the bottle before its label | `wide` | error | The middle bottle keeps the reference height but crosses the guide on the right | Point to the too-wide side of the middle bottle | — | |
| 5 | Two shapes, one edge | `rectangle` | example | Draw a rectangle the size of a playing card | Split a card-sized rectangle with one shared line | — | |
| 6 | Two shapes, one edge | `sliver` | error | Draw two separate outlines on scrap | Find the sliver between two separately drawn outlines | — | |
| 7 | Eight ways to save a field note | `task` | example | Write the task on a scrap: “I saw a bird | Fold a sheet into eight tiny screens | — | |
| 8 | Eight ways to save a field note | `eight` | practice | Spend half a minute in each box | Sketch a different save position in each box | 4 | |
| 9 | Look twice at one leaf | `choose` | example | Date your page and note the place | Date the page, then trace the leaf’s tilt | — | |
| 10 | Look twice at one leaf | `guess` | error | “The plant is thirsty” proposes a cause | Underline what you see, not what you guess | — | |
| 11 | Group light and shadow | `scale` | example | Make five touching squares | Make a five-step value scale from HB to 6B | — | |
| 12 | Group light and shadow | `join` | revision | Redraw that face in one pass with the side of a 2B | Redraw the face in one 2B pass | — | |
| 13 | Turn a cylinder with hatching | `wrap` | example | Move your 2B pencil a finger-width down from the near rim | Wrap 2B arcs around the can, echoing the rim | — | |
| 14 | Turn a cylinder with hatching | `cross` | example | Find the side turning away from the light | Cross-hatch the shadow side with 2B and 4B | — | |
| 15 | A box and a cup at eye level | `box` | example | Mark the two near corners of the top face | Aim each family of edges at its meeting point | — | |
| 16 | A box and a cup at eye level | `diverge` | error | The left pair spreads as it goes away | Extend the spreading edges with a ruler | — | |
| 17 | Three marks for a stranger | `repeated-chair` | error | Replace all three icons in a spare thumbnail with identical chairs | Redraw with identical chairs and test the fork | — | |
| 18 | Describe three surfaces with fewer marks | `turn` | example | On the stone, find the slow change from light to shade | Lay the stone’s shadow with the pencil’s side | — | |
| 19 | Choose the first place the eye lands | `space` | example | Keep the same objects but try separation, overlap and clustering them near one side | Try separating, overlapping and clustering the objects | — | |
| 20 | Choose the first place the eye lands | `read` | self-check | Cover the titles and look away | Glance back and point where your eye lands | — | |
| 21 | A tile that travels in a straight line | `flip` | error | Try flipping the template on scrap | Flip the template and mark the first misfit | — | |
| 22 | Predict a quarter turn | `predict` | example | Before you turn the tracing, predict the tip one quarter-turn clockwise | Circle where the tip lands after a quarter turn | — | |
| 23 | Find the impossible junction | `mistake` | error | If you quietly draw descending steps in the return passage, the puzzle resolves into an ordinary stair | Check each join for steps that explain the drop | — | |
| 24 | Make the first action visible | `competition` | error | On scrap darken the title, every border and the optional action equally | Darken everything equally and see what still leads | — | |
| 25 | Test a paper interface with a reader | `leading` | error | If you say “the notebook button is here,” put a mark beside that trial | Mark any hint you gave and rerun without it | — | |
| 26 | Read a hill in plan and profile | `lift` | practice | Place the strip under a blank profile | Lift each tick to its height on the profile | — | |
| 27 | Revisit the same subject | `early` | example | Photograph by Amada44, 19 December 2009 | Draw the seed coat and mark its pale bump | — | |
| 28 | A pocket map for someone else | `estimate` | example | The mapmaker remembers about 450 metres from the fork to the overlook | Label only uncertain distances as estimates | — | |
| 29 | A key becomes a landscape | `curate` | reflection | Select the finished strip, its three-by-three test and one rejected tile for your portfolio | Select the strip, test and rejected tile | — | |
| 30 | An atlas of one square block | `route` | example | Panel 1 · Route | Choose one route decision for panel 1 | — | |
