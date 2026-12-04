# A pencil drawing studio for Linux and macOS

Build a native Rust application that sits beside an open sketchbook. Its job is to help someone look more closely, make a mark deliberately, and decide what to change on the next attempt. The course assumes a full drawing kit: graphite pencils from 2H to 6B, erasers and a blending stump, sharpening tools, drawing paper with some texture, and a few measuring and cutting tools. With the kit, a household object, and the installed app, the learner has everything the whole course needs. The studio defines the kit in one place and shows it before the first lesson. [Drawing kit](qa/MATERIALS_KIT.md) A local photo or scan lets the learner build an illustrated portfolio. Someone leaving their drawings on paper can record a page number and get the same lessons and progression.

Design first for self-directed adult beginners and returning drawers. Start with observation and graphite, then let the learner pursue four different purposes for drawing. The course culminates in a small publication they can print and give to someone. Success means they can use a technique on a new subject with the laptop closed.

## What the first fifteen minutes feel like

The first screen lists the drawing kit, then invites you to find a mug with a handle, pick up the HB pencil, and draw it as it sits. Keep this attempt. The second screen asks, “What shape is the patch of table you can see through the handle?” On a bundled example, an illustrator marks the top, bottom, and widest point of that opening, then draws just the enclosed shape. Pause on any of the four stages. A second example shows a plausible mistake, a round opening drawn from memory, beside the angular opening seen from this viewpoint.

Turn your attention back to your own mug. Draw the opening first and build the handle around it. Compare both drawings to the object. Point to one edge whose angle you changed. Turn the mug a quarter turn and try again with the example hidden. Save the two attempts and your observation, on paper or in the app. For a different subject, a pair of scissors with closed blades offers the same problem.

The session ends with a choice that gives the exercise a purpose. Use a shared edge to design an interlocking tile, or use the space around a button to make it easier to find. A week later, the studio can invite you to draw the gap beneath a chair arm. That last drawing tells you whether the lesson travelled.

## How to teach the skill

| Finding or teaching practice | Decision for the studio |
| --- | --- |
| In Tchalenko’s study of 16 people copying a line drawing, experienced drawers broke the contour into simple sections. It was a study of copying, so transfer to drawing from life is a separate question. [Original study](https://pubmed.ncbi.nlm.nih.gov/19264091/) | Animate where an illustrator looks, chooses a segment, and checks its angle. Follow the copy with a real object in a different orientation. |
| The National Gallery of Art has learners draw familiar objects several ways, changing pressure, contour, gesture, and hatching. The Met’s graphite guide shows how pencil grade, the side of the point, and lifting or blending affect tone. [NGA lesson](https://www.nga.gov/educational-resources/lesson-drawing-everyday-objects) · [Met graphite guide](https://www.metmuseum.org/perspectives/materials-and-techniques-drawing-graphite) | Keep the subject fixed when introducing a mark. Shade the same folded strip with close hatches and with the side of one pencil. Change the subject only after the learner can see what the mark does. |
| Pyakurel and colleagues tested visual cues for proportion, shape, and attention in a physical drawing studio. Their cues suggest useful comparisons. Whether a desktop adaptation improves later unaided drawing needs testing. [Cogcues study](https://mavmatrix.uta.edu/utalibraries_acmoapubs/43/) | Ask for a prediction, then reveal one comparison, such as a plumb line through two landmarks. Let the learner dismiss it, make a second attempt, and request more help. |
| Students in an introductory observational drawing course compared early and late drawings and described changes in how they saw their work. [Course study and student reflections](https://www.mdpi.com/2076-0752/15/11/254) | Keep the first draft. Put a revision beside it and ask a specific question such as “Which change made the cylinder turn in space?” Revisit that decision on another subject. |

Use a consistent lesson rhythm. Show one observable decision in a short worked example. Give the learner a constrained exercise, offer a way to check it, and ask them to apply the decision independently. Keep worked examples available to revisit. Treat the length of sessions, intervals between revisits, and amount of guidance as design choices to test with learners.

## Foundation course

The first release should contain eight foundation lessons. Each produces a page, teaches a check the learner can perform with a pencil, and opens at least one route into a workshop. A beginner can follow them in order. A returning drawer can try the independent prompt first and use the example where needed.

| Lesson | Sketchbook exercise | What to look for |
| --- | --- | --- |
| 1. Shape around an object | Draw the mug and its handle opening twice | Find three landmarks in the gap. Check their positions against the object. |
| 2. Control the mark | Fill strips with light construction lines, tapered lines, parallel strokes, and side strokes across the pencil range, from a 2H guide line to a broad 4B band | Reproduce an intended width and darkness in a fresh strip. |
| 3. Measure what you see | At a fixed arm’s length, use the pencil and thumb to compare a bottle’s height and width. Block it in before adding details. | Check the envelope and the ratio again after turning the bottle. |
| 4. Group light and dark | Make a five-step value strip from bare paper to 6B. Reduce a folded sheet lit from one side to three tones. | Squint at the subject and drawing. Do the large light and shadow shapes still read? |
| 5. Turn a surface | Hatch a cylinder across its form with a 2B. Add a second family of strokes in shadow and lift a highlight with an eraser. | Cover the outline. Does the direction and density of the hatching describe the curve? |
| 6. Construct space | Sketch a box from above and below eye level. Fit a cup’s rim and base into a light construction drawing. | Extend receding edges on a spare sheet. Compare the apparent openness of the ellipses. |
| 7. Select edges and textures | Draw bark, a leaf, and a smooth stone with the same range of tones | View at arm’s length. Which few changes in edge, direction, and mark spacing distinguish the surfaces? |
| 8. Compose and revise | Make three small arrangements of the same two objects. Enlarge one using only three values. | Ask where the eye lands first. Change one edge or value group and compare. |

## Four workshops

Plan four lessons and one independent project per workshop. Each sequence below runs from technique through a practical test. Let people enter after a relevant foundation and link back to the others as needed.

### M. C. Escher and mathematical drawing

Begin with the empty shape from the mug lesson. (1) Divide a rectangle into two equally legible shapes sharing one boundary. (2) Cut a notch from one side of a paper square, slide the cutout to the opposite side, and trace the tile in rows. (3) Explore a rotational repeat, marking the pivot and predicting where a motif will meet its neighbor. (4) Draw a staircase in ordinary perspective, then alter one junction so that a locally convincing route becomes globally impossible. The museum’s account of *Metamorphosis II* shows how Escher connected regular tilings, living forms, and architecture in a woodcut. Teach those structural decisions in graphite with original motifs. [Museum Escher in The Palace](https://www.escherinhetpaleis.nl/en/about-escher/masterpieces/metamorphose-ii)

**Independent project.** Make a five-panel metamorphosis from a familiar object to a tiled landscape. Use a paper template or enter the tile boundary into a local repeat preview. Inspect a three-by-three repeat for gaps, then cover the middle panel and ask which intermediate shape would make the transformation readable. Save the rejected tile alongside the finished strip.

### User interface sketching

Begin with line weight and visual grouping. (1) Draw eight tiny alternatives for one task, such as saving a field observation. (2) Develop two in grayscale, using whitespace, alignment, and lettering to establish the primary action. (3) Draw a three-frame flow, then add what the person sees when a required field is empty. (4) Lay the cards on a table and swap them as a reader points to controls. Google’s solution sketch uses multiple states to explain an idea, and Rettig describes testing paper prototypes with representative users. [Google Design Sprint Kit](https://designsprintkit.withgoogle.com/methodology/phase3-sketch/solution-sketch) · [Rettig’s paper prototyping method](https://web.mit.edu/21w.789/www/papers/p21-rettig.pdf)

**Independent project.** Design a paper interface for finding yesterday’s observation and correcting its location. Give a reader just that task. Record their first action, where they hesitate, and one change to the drawing. A solo learner can shuffle the frames and reconstruct the flow using the visible labels, marking it as a self-review.

### Hand-drawn cartography

Begin with proportion and line hierarchy. (1) Walk or recall a short route and choose three landmarks a stranger would need. (2) Draw its bends and junctions, using an approximate scale where distances are known. (3) Draw a hill from above and in profile, linking equal elevations with contours. (4) Develop a pencil legend and hand-letter the names so every label has an unambiguous feature. USGS explains what contour intervals and spacing communicate. Axis Maps shows how label placement and weight help readers distinguish and locate features. [USGS symbol guide](https://www.usgs.gov/ngp-standards-and-specifications/us-topo-map-symbol-guide) · [Axis Maps on lettering and hierarchy](https://www.axismaps.com/guide/labeling)

**Independent project.** Draw a pocket walking map with a route, landmark, and decision at a fork. Give someone the map and ask them to trace the route and identify the steeper of two slopes. If drawing from memory, mark distances as estimates. The studio includes a fictional terrain sheet with known elevations so someone working indoors can still check their contour drawing.

### Nature journaling

Begin with contour and comparative measurement. (1) Observe one leaf or twig, date the page, and describe a detail you could check again. (2) Draw two views and a magnified inset, adding one measurement or count. (3) Compare two related specimens using the same scale. (4) Return to the same subject at a later time, recording a change, an uncertainty, and a question. John Muir Laws and the Wild Wonder team use pictures, words, numbers, and questions as complementary ways to observe. [Nature journaling guide](https://johnmuirlaws.com/new-quick-start-guide-to-nature-journaling-free-download/)

**Independent project.** Make a two-visit field spread that lets a reader find the observed change. A windowsill plant works. Offer paired, dated reference photographs for learners who need them. Ask the learner to point to the evidence for one statement and label one possible explanation as a hypothesis.

### The shared final project

**An atlas of one square block.** Pick a small place, real or invented. Draw a walking map, document a living detail, turn its silhouette into a repeating endpaper, and sketch a paper interface that another person could use to find the observation. Bind the four pieces into a foldable field guide. A reader should be able to follow a route, recognize the specimen from a detail, see how its edge became a tile, and retrieve its page. The app lays out a printable booklet from local images and captions. Blank panels and a fold guide let a paper-only learner assemble the same edition by hand.

## Progress worth keeping

Use the sketchbook as the reward. Completing an exercise adds a dated study. Repeating it opens a side-by-side comparison. Completing a workshop adds a project the learner can curate into an edition. Optional briefs give constraints such as “show the route with three line weights.” Learners choose their duration, skip briefs, and return after any interval with their place intact.

Track evidence per skill. A guided attempt records **practiced**. A learner who checks the stated criterion on a fresh subject can record **used independently**. Applying the same idea in a second workshop records **used across projects**. Every label opens the attempts and the source of the judgment, such as self-review, reader test, or geometric check. Ambiguous results stay open for another attempt.

An explainable practice suggestion might read, “You used line weight to separate roads from paths. Try using it to distinguish the main action on a paper screen.” Offer a short drill, a project that uses the skill, and free choice. A skill map is valuable when it gives someone a reason to pick up the pencil again.

## Native experience and storage

| Surface or component | Responsibility |
| --- | --- |
| Desk | Open the current sketchbook, resume a lesson at the last step, or pick a workshop. The paper-practice view keeps one large reference and one prompt visible. |
| Lesson and comparison views | GPUI renders local step illustrations, keyboard-operated reveals, adjustable type, zoom, and side-by-side attempts. Support a quiet full-screen reference, reduced motion, and a printable exercise card. |
| Sketchbook | Keep attempts, captions, page references, optional photos, and instructor-authored examples. Filter by skill or project. Export a local booklet and a portable archive. |
| Rust lesson engine | Interpret versioned lesson files with stable IDs, prerequisites, steps, assets, criteria, and independent prompts. Validate broken links, prerequisite cycles, and missing assets during the build. New lessons should be editable without touching view code. |
| Relate repository | Embed the Rust library in-process. A storage worker owns the writable store, executes parameterized queries, and commits an attempt, its judgments, and progress links together. Keep database and image decoding work off the UI thread. |
| Local files | Bundle the starter curriculum, reference art, type assets, and examples with the installer. Copy imported images into the learner’s library. Store content hashes and relative paths in Relate. Write media durably before committing its reference, and reconcile interrupted imports on restart. |

GPUI provides a GPU-accelerated Rust UI. Its upstream README describes an evolving pre-1.0 API, the macOS text and Metal setup, and the Linux Wayland and X11 options. Pin a tested revision and build the same lesson on both operating systems before investing in custom drawing tools. Relate exposes local stores, parameterized queries, and explicit transactions through its Rust API, so installation can include the engine alongside the application. [GPUI](https://gpui.rs/) · [GPUI platform notes](https://github.com/zed-industries/zed/blob/main/crates/gpui/README.md) · [Relate Rust API](https://relatedb.ai/docs/reference/api/rust/)

**What Relate contributes.** A lesson teaches skills, a project uses skills, a skill can depend on another skill, an attempt belongs to a versioned exercise, and a review links that attempt to the particular skill it demonstrates. For a learner pursuing a map project, traverse from project to required skills to past evidence. If the map needs line hierarchy and the learner has demonstrated it in a UI sketch, surface that page beside the map brief. If contour spacing is new, suggest the hill-profile exercise. The same paths explain each recommendation on screen. Keep imported drawings as files so they remain easy to view, export, and recover.

**Offline contract.** From a fresh install with networking disabled, a learner can start any bundled workshop, see every demonstration, practice on paper, record or import work, receive the next suggestion, quit, resume, and export. Use platform data locations for the library. Back up the database and media together from a consistent snapshot, record the schema and content versions, and verify a restore to a different machine. Keep completed attempts tied to the lesson version the learner saw when content changes.

## AI in the drawing studio

### A second look at a drawing

Put **Review my drawing** beside an imported study. The learner chooses the whole page or crops a detail, picks the skill they want feedback on, and can say what they meant to achieve. For observational work they can add the actual reference or a photo of their subject from the same viewpoint. With only the drawing, the coach can discuss visible marks, grouping, and legibility. Judging a likeness or a departure from the subject requires a matching reference.

Show the selected images side by side. Give one observation tied to a recognizable part of the page, one experiment to try with the pencil, and a way to judge the result. For example, if the reference shows an angular handle opening and the drawing rounds it off, the review might say, “The top of the opening has a short, nearly straight edge in the photo. Your line curves through that spot. On scrap paper, mark the two ends of the straight edge and draw just the opening again. Which version matches when you look back at the mug?” Let the learner keep the suggestion, dismiss it, or attach another attempt. Ask what *they* notice before revealing a comparison of the two versions.

| Workshop | What a review could help the learner see | How to check on paper |
| --- | --- | --- |
| Escher | Two motifs share a clear edge inside the tile, but their silhouettes merge at the corner of the repeat. | Trace four copies around that corner. Cover the interior details and see whether both silhouettes still read. Use the repeat tool for exact alignment. |
| UI sketching | The primary and secondary actions have the same dark outline, although the learner wants “Save” to draw attention first. | Lighten the secondary outline on a copy. Ask a reader where they would tap first. |
| Cartography | At the fork, the route and the contour line are similar in weight and touch the same label. | Trace the route with a finger. Move the label or change one line weight, then repeat at pocket-map size. |
| Nature journaling | The leaf inset records a serrated edge. The learner’s question asks whether the teeth get smaller near the tip. | On the next visit, count teeth along equal lengths near the base and tip. Add both counts beside the inset. |

Treat each comment as a hypothesis the learner can verify. If glare hides a shadow or a crop cuts off the junction, identify what is hard to see and offer a closer crop or the lesson’s illustrated self-check. Route exact distances, angles, and tile alignment to tools that measure learner-marked points. Keep mastery decisions with the learner and the workshop’s practical tests.

### Quieter uses of AI

| Feature | Example in use |
| --- | --- |
| Ask for a smaller hint | A learner types “my cup looks flat.” Map the question to the current lesson’s authored checks for rim shape, hatch direction, and shadow grouping. Reveal one check at a time, starting with the learner’s chosen difficulty. |
| Find an earlier study | “Where else did I use gaps to show a shape?” Translate the question into a curriculum skill and use Relate to find the learner’s mug and tile studies. Show the actual pages and their captions so the learner can decide which comparison helps. |
| Adapt a drill to what is on hand | Someone has five minutes, a teaspoon, and a desk lamp. Adapt the authored three-value exercise to the spoon while keeping its learning objective and its squint test. |
| Draft a field-note caption | Transcribe a selected handwritten observation into an editable caption for the atlas. Leave unclear words for the learner to fill in and keep the original crop beside the text. |

Prototype revision comparison first because it uses the same images and skill criterion as the review. Add the quieter features individually as learners encounter those needs.

### On-device inference and evaluation

Run a cancellable local worker outside GPUI. Pass only the selected images, learner question, and versioned lesson criterion to each drawing review. Keep the originals intact and store a review in Relate only when the learner saves it, linked to the attempt, criterion, and model version. Install a model pack from a local file. With the pack absent or the worker unavailable, the same review view offers the authored example and self-check. Both paths must work while disconnected.

Benchmark a small multi-image vision-language model on the mug lesson before choosing a shipping model. SmolVLM2-2.2B is one candidate with documented multi-image input. llama.cpp documents a local multimodal runner that accepts weights and a projector from disk. Verify the exact model, conversion, and runtime together on Linux and macOS. Measure peak memory and time to a usable comment on each target. [SmolVLM2 model card](https://huggingface.co/HuggingFaceTB/SmolVLM2-2.2B-Instruct) · [llama.cpp multimodal documentation](https://github.com/ggml-org/llama.cpp/blob/master/docs/multimodal.md)

Build a small educator-annotated set with permission to use the drawings. Include a successful study, a deliberate stylistic choice, and a hard-to-read photograph for each tested skill. Have reviewers score whether the cited feature is visible, the comment respects the learner’s intention, and the proposed change can be tested on paper. Count invented details and cases where the model should have asked for a better image. Compare learner revisions after an AI review with revisions after the authored hint, then check unaided work on a fresh subject. Enable review per skill as it earns its place.

## Build order and release decisions

The December 4 implementation milestones use the live Relate exit tests. Installed Mac runs, target hardware measurements, independent readers, beginners, educator ratings and physical print inspections have their own qualification queue, `M-qualification-followups`. The table below preserves the product outcomes those follow-ups evaluate. A supported-platform or teaching-effectiveness claim requires the relevant observed evidence. [Qualification decision](docs/decisions/ADR/ADR-deferred-verification-78c14e6a.md)

The order below assumes one Rust engineer working with an illustrator or drawing educator. Estimate dates after measuring both the cross-platform packaging work and the time to author and pilot one lesson.

| Milestone | Deliverable | Decision or exit test |
| --- | --- | --- |
| 1. Prove one complete session | Package the mug lesson on macOS and Linux. Show the four-stage demo, accept a page number or photo, save two attempts in Relate, quit, and reopen the comparison. | Test a clean install offline on a Mac and on Linux under Wayland and X11. Interrupt a save. Verify that a previously saved attempt opens and that retrying creates one new attempt. |
| 2. Pilot a connected curriculum | Ship three foundations and one introductory brief in each workshop to a small pilot. Prototype an optional local vision review for the mug lesson alongside its authored self-check. | Observe beginners using both review paths. Check whether they can locate the cited feature and explain a correction. Measure review latency and memory on a Mac and a Linux laptop. |
| 3. Release the core studio | Finish eight foundations, sixteen workshop lessons, four independent projects, curated comparisons, printing, and backup/restore. Package a macOS app and a Linux desktop package with bundled resources. | Complete every track on a disconnected machine. Restore a portfolio on the other OS. Check keyboard navigation, readable scaling, focus order, and assistive-technology access to instructions on both platforms. Record supported hardware from actual runs. |
| 4. Publish the atlas workshop | Add the joint capstone, local booklet layout, and purpose-built tools for repeated tiles, paper screen transitions, and terrain cross-sections. | Give a printed atlas to someone other than its maker. Observe which tasks they can complete and revise the briefs where the drawing fails to communicate. |
| 5. Extend the optional vision coach | Evaluate revision comparison and workshop-specific reviews against authored feedback. Pilot the quieter features in response to learner needs. | Release each review criterion after educator checks, learner revision trials, and offline hardware tests support it. |

Commission each core lesson as a small teaching unit with an original reference, staged demonstration, common error, revision, rubric, and accessible description. Record creator, source, redistribution terms, and attribution with each bundled asset. For the Escher workshop, draw original constructions and link the museum record for optional historical context. The lesson itself should work on an airplane.

**How to tell whether the studio teaches.** For the first pilot, recruit 8–12 beginners. Collect a short unaided baseline, a guided revision, and an unseen but comparable drawing one week later. Counterbalance the two test subjects. Have two drawing educators rate shuffled, anonymized pairs on one criterion with concrete anchors. For the handle lesson, use the opening’s proportions and the location of its widest point. Compare delayed work with baseline, note disagreements, and interview learners about what they looked at. Use this small pilot to improve lessons. Establish an efficacy claim through a larger comparison with a static illustrated lesson.

The first development priority is the moment a learner recognizes a correctable difference in their own drawing. Once the mug session delivers that moment on both platforms, the project has a sound basis for a larger curriculum, richer tools, and a portfolio worth keeping.
