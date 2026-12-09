# Web studio persona review and implementation plan

The December 9, 2026 review exercised the web edition at commit `4c3fb41` in disposable Chromium profiles. The review covered the first pencil drawing, return to study, classroom assessment, Escher construction, field observation, cartography, paper-interface trials, accessibility and mobile layout. The observations below come from expert walkthroughs, authored content and synthetic records. Physical phone use, assistive-technology speech and classroom or print outcomes need separate observation. [Web release baseline](../WEB_RELEASE.md) · [Earlier journey design](2026-12-05-learning-journey.md)

All 25 implementation issues from this review passed their local release-candidate checks. The field-qualification issue remains available for physical devices, educator feedback and participant observation. [Integrated learner journeys](../evidence/web-persona-journeys.md) · [Browser qualification](../WEB_RELEASE.md#relate-and-opfs-browser-qualification)

## Delivery order

Start with the P1 issues that protect a learner’s words, drawings and evidence, and the actions that open the wrong content. Independent lesson, workshop and accessibility fixes can proceed in parallel. P2 improves the day-to-day learning journey. P3 covers duration labels and later device observation. The live Relate graph owns status, claims and dependencies. Every issue below has one primary milestone and links back to the work that exposed it.

Use synthetic libraries for implementation checks. Preserve the first drawing and its revision, the paper-only path, rehearsal self-checks outside skill evidence, privacy in reader mode, and the existing controls for keyboard and reduced motion. Four rooms, one primary learning action and the existing course are sufficient for these changes. Hosted production ownership remains tracked separately in `I-web-deploy`.

## Architecture

The [page stewardship proposal](../decisions/ADR/ADR-page-stewardship-b603f789.md) covers corrections, shared media, observation dates, comparison notes and assessment history. The [workshop records proposal](../decisions/ADR/ADR-workshop-records-e51d9432.md) covers learner actions, model reveals and reader trial identity. Both build on the [learner library](../decisions/ADR/ADR-learner-library-e4fb4238.md), [saved-work matching](../decisions/ADR/ADR-saved-work-versions-da0341cb.md) and [browser storage proposal](../decisions/ADR/ADR-browser-library-2a79cc96.md). Apply the existing [accessibility](../decisions/ADR/ADR-accessibility-architecture-e60c29ea.md), [action](../decisions/ADR/ADR-action-table-2d7cf870.md), [shared content](../decisions/ADR/ADR-web-distribution-861c41fe.md) and [deferred qualification](../decisions/ADR/ADR-deferred-verification-78c14e6a.md) decisions to the corresponding issues.

## Protect drawings and written observations

**M-wr-pages**. Using disposable paper and photo records, correct and delete a page, keep an observation through a comparison, and back up completed work. Restore another tab, retry interrupted writes, and verify the first-page and private-search journeys.

### I-wr-page-edit

**Correct a saved page or replace its photo** · P1

A wrong photo, caption, notebook number or frame cannot be corrected after saving.

Add a scoped edit action for paper and photo pages. Preserve record identity, capture time, assessment history and links. Explain where an existing photo-based interpretation is affected by replacement.

**Acceptance.** Correct text and framing, replace or remove a photo, cancel and reload. A second tab with an older edit cannot overwrite the correction. Ignoring a failed write leaves the previous page and original bytes intact. Exercise a photo shared by two records.

### I-wr-page-delete

**Delete one drawing and explain the effect on linked work** · P1

Removing a page from an edition still leaves the page and its original photo in the sketchbook.

Add an explicit page deletion with a preview of affected comparisons, assessment evidence, editions, review/revision links and reader trials. Preserve unrelated pages, history and shared photo bytes.

**Acceptance.** Cancel a deletion and retain all data. Confirm on a linked page, reopen, and back up the result. No dead references or orphaned unshared originals remain. Concurrent or repeated deletion does not remove another record. Distinguish removing from an edition from deleting the drawing.

### I-wr-comparison

**Keep Light table prose, visual marks and evidence distinct** · P1

Choosing a starter or marking an edge overwrote a typed sentence. Reveal then made an ineligible cross-skill note impossible to keep.

Keep free text editable before and after reveal. Starters and point coordinates are independent inputs. Allow an ordinary note on any pair; show eligibility for criterion evidence before writing and retain the existing observation-before-reveal sequence.

**Acceptance.** On two photo pages write a sentence, choose a starter, place a point, reveal, edit, save and reopen. All three survive. Repeat on a cross-skill pair and two paper pages. The general note never grants skill credit; existing linked revision notes and prior hidden observations remain available.

### I-wr-first-pair

**Make the first saved page lead to a useful second attempt** · P2

With one saved drawing, the primary comparison action opens an empty list saying “No drawings match.”

When there is no partner, explain that comparison takes two pages and offer a second attempt at the same study. Distinguish no partner, no search results, and a pair that can take only a general note.

**Acceptance.** Test a new sketchbook, one page, two different-skill pages and a matching pair under a filter. Available actions take the learner directly to the correct exercise or partner and Back restores their prior selection.

### I-wr-draft-backup

**Keep an untouched form from preventing a backup** · P1

Opening Record drawing and returning without typing created an unfinished draft that blocked export.

Track meaningful changes separately from prefilled fields. State what happens to a real draft at backup time and give a direct way to resume or discard it. Offer an export of completed records with the draft clearly excluded and preserved.

**Acceptance.** Open and close an untouched form by the button and Escape. Export immediately. Edit a caption or attach a photo, leave, reload and export completed work. Restore that export elsewhere and verify its contents and the original recoverable draft. A failed export or canceled discard loses no work.

### I-wr-private-search

**Keep sketchbook searches private through navigation** · P2

A private subject entered into the sketchbook search appeared in the address and the link to its saved page.

Keep query text in tab/session history state rather than outgoing URLs or page links. Keep Back useful. Explain the on-device, origin-specific storage and portable backup beside the first record/photo save.

**Acceptance.** Search for a unique phrase, open a page, copy its link, refresh and return with Back. The phrase is absent from copied URLs and new requests, and the original filter is restored in the same tab. Handle legacy links without propagating the private phrase. Test offline and on touch.

## Make learning checks trustworthy

**M-wr-teaching**. A learner can predict before seeing an explanation. A teacher can trace an independent claim to the exact authored check, applicable supporting checks, assessor and dated corrections. Field observations remain in observed order after import.

### I-wr-predict

**Let learners judge a reference before revealing its interpretation** · P1

The Marks exercise asks which band is wider and darker while its visible caption gives both answers.

Review prediction, error and comparison prompts in the pack. Give sighted and nonvisual learners comparable access to the task, then an explicit interpretation. Preserve meaningful authored descriptions, source credits, and answer access when studying worked examples.

**Acceptance.** Exercise Marks → Compare using pointer, keyboard and Reading view before and after reveal. The question can be attempted before the answer appears in the caption, alternate text, transcript or learner-facing print section. Also check a normal worked example and a second prediction exercise.

### I-wr-check-identity

**Identify the exact criterion and supporting project checks** · P1

Two Edges checks share the same skill label. The independent map asks a reader for both route and steeper flank; the presented check covers only the route.

Show the authored criterion label and prompt where a learner selects or inspects it. Wire the existing slope criterion into the independent map and display and record supporting checks where authored. Match saved work by its pinned exercise and criterion.

**Acceptance.** Distinguish the egg and cup in Edges and audit every lesson that repeats a skill across criteria. On the independent map, record a successful route and an unconfirmed slope separately. Inspect both on the page, in review and in the printed exercise. Opening an older map never invents slope evidence.

### I-wr-check-history

**Show who assessed a drawing and support dated corrections** · P1

A reader-tested map displayed “Observed” and “Used independently” without identifying the assessor. A learner could not correct an earlier observed judgment.

Display stored assessment source and observation on the saved page, its history and the path from skill evidence. Append a dated correction to an observed result, preserve original provenance, and recompute the current claim. Keep optional drill/example checks and their exclusion from evidence.

**Acceptance.** Record self, reader and geometric assessments, inspect their sources, then correct a former observed result and verify the old entry is legible and the current independent total changes once. Preserve the existing known-miss closure and old records with unknown dates; retries and transfer retain history.

### I-wr-observation-date

**Compare field studies by observation date** · P2

Importing two dated field drawings in reverse order reverses Earlier and Later on the Light table.

Offer an optional date observed on field records, editable at import or later. Preserve the capture timestamp and make the ordering basis visible for ties, missing dates and legacy pages. Keep returning to the same subject practical.

**Acceptance.** Capture two visits in reverse order and compare them; inspect dated and undated pages and two same-day records. Refresh and export/restore without timezone date shifts or assigning an invented field date. The two-visit workflow still allows uncertainty about what changed.

## Make everyday browser navigation predictable

**M-wr-access**. At desktop and narrow sizes, find an exercise in familiar language, open the focused row, read the active task, identify what to bring and move between the paper reference and the next step. Printed project materials are discoverable from each capstone.

### I-wr-reading-view

**Read the activity selected by the user** · P1

Menu → Reading view on the mug exercise read the studio menu; F1 from the lesson read the exercise.

Remember the invoking activity when opening Reading view from the menu. Preserve direct F1 access to a genuine active form and respect participant/reveal privacy.

**Acceptance.** On the mug open the menu command with touch, pointer and keyboard and verify the exercise and appropriate image description. Open F1 on a capture form and a hidden-answer task. Escape restores the actual originating focus and hidden material stays hidden.

### I-wr-keyboard-focus

**Activate the focused catalog row and retain focus after edits** · P1

Enter on a focused Atlas row opened the mug. Answering a check and adding a portfolio page both moved focus to the document body.

Resolve catalog activation from the actual focused lesson, keeping selection, accessible announcement, route and label consistent. On sketchbook and portfolio updates move focus into the opened form or back to the updated item. Retain selection when returning to the catalog.

**Acceptance.** Tab directly to Atlas while mug is selected and press Enter; compare pointer and touch. Also exercise arrows, search, Back and refresh. Open and cancel a check and add/remove a portfolio entry using only the keyboard. Focus and announcements identify the resulting item.

### I-wr-lesson-search

**Find lessons using familiar subjects and technique names** · P2

Catalog searches for “mug” and “shading” returned nothing; “negative space” found the opening lesson.

Index relevant authored subject, headline, technique and glossary terms, with a small curated alias set for ordinary language. Prioritize useful matches and offer recovery from a genuine miss.

**Acceptance.** Search mug, shading, negative space, and a term with no matches. The first three return relevant lessons, the miss offers clear/reset, topic filters still apply, and selecting a result opens the right exercise offline.

### I-wr-kit

**Show materials needed for the current exercise first** · P2

The first mug disclosure listed all 17 course materials, including a knife, scissors and tracing paper.

Give the current session a short material list with readily available substitutes; retain a clearly secondary full studio kit. Use shared authored content or mapping so the native and browser teaching instructions agree.

**Acceptance.** The mug can be started with a pencil, sheet, and a mug or provided image. Check a tile exercise and a field exercise for genuinely required supplies, and confirm the full kit remains reachable without obscuring the prompt.

### I-wr-phone

**Bring instruction, reference and drawing actions within reach on phones** · P1

At 390×844 the reference started at y=657 and Next at y=1331. At 320 CSS pixels and 200% text the catalog launch button extended beyond the viewport.

Compact the Easel’s reading/reference controls and step navigation without covering the illustration or shrinking legibility. Repair reflow for long labels and the catalog primary action.

**Acceptance.** At 390×844 default type, the opening viewport shows the drawing task and a usable reference or direct reference control; Record and Next are reachable without paging through unrelated controls. At 320 CSS pixels and 200% studio text, no horizontal page scrolling or clipped primary action. Verify pointer, keyboard, enlarged reference and desktop side-by-side layout.

### I-wr-briefs

**Expose the five authored project briefs in their lessons** · P2

The five HTML briefs could be opened by address, but the project opening exercises and More menus offered no link.

Link the existing brief through a named Open project brief action on Escher, Nature, Maps, UI and Atlas project lessons. Use the pack’s asset entries, keep the specific print materials, and return to the original stage.

**Acceptance.** From each project open the correct brief without entering a URL, inspect its rubric or reader sheet, use print preview and return. Repeat direct access after a full offline download. Ordinary lessons without a brief have no dead action.

### I-wr-practice-time

**Distinguish active drawing time and sessions requiring another visit** · P3

Only eight catalog lessons supplied a timed-practice total. A field study requiring two visits looked like an ordinary single sitting. The one-minute warm-up also linked to an unlabeled five-minute print routine.

Use honest duration or session information when the pack supports it. Label multi-visit work and distinguish the one-minute interactive warm-up from its five-minute printable sheet.

**Acceptance.** Compare a timed drill, an untimed study, and Nature return in the catalog. Show active time or separate-visit needs without inventing minute estimates. The warm-up’s screen and print action identify their different durations and routines.

## Keep the learner’s workshop experiments reproducible

**M-wr-workshops**. A tile can be closed, tested, revisited and compared with an alternative. A terrain profile distinguishes marked crossings, spot height and revealed results. Two trials with the same starting card can be inspected and reproduced separately.

### I-wr-tile

**Close, diagnose and retain tile constructions** · P1

Explicitly closing a valid square turned a passing seam into “Mark at least three points.” Leaving the bench discarded an outline the Escher project asks the learner to compare.

Accept a repeated first vertex as explicit closure. Explain too few distinct points, invalid/self-intersecting outlines and genuine seam failures separately. Retain a draft and at least a kept alternative or rejected seam for inspection.

**Acceptance.** Test a square with and without returning to its first vertex, an incomplete outline and a self-intersection. Verify undo, rotate and repeat with pointer and keyboard. Keep two alternatives including a rejected seam, leave the bench, reopen and recover the coordinates and test result.

### I-wr-terrain

**Separate a model terrain profile from a learner survey** · P1

Check crossings on an untouched transect reported 0 of 11, then Record path saved a complete profile. One of the eleven marks is a summit spot height.

Label spot height and contour crossings separately. Record learner placements, positions along the transect and reveal state separately from model geometry. Describe an inspected model accurately in history and reading views.

**Acceptance.** Compare an untouched path, a partial survey and a completed one before/after reveal and across reload. On the sample transect identify ten crossings and one spot height; keyboard, diagram and text agree. Old endpoint-only records remain legible without fabricated marks or earned credit.

### I-wr-reader-trials

**Keep each paper prototype trial and reader response distinct** · P1

Saving two flows with the same first screen left one selectable flow, mixed both notes, and lost the reader’s task on reload.

Give each trial its own identity and task, ordered card references and first-response notes. Support two variants sharing a starting drawing. Maintain separate reader/facilitator views and preserve the printable card order.

**Acceptance.** Run two trials with the same opening card but different tasks, order and reader notes. Reopen each after reload, including in reader mode, and print each card set. Notes and answer keys stay private to the facilitator. Legacy start-card-only notes are preserved with their original attribution or marked unassigned.

## Help a learner return to the chosen practice

**M-wr-continuity**. After the mug, choose an Escher or nature branch and receive an available successor in that direction on the pin-up, Desk and catalog. A missed day still offers one appropriate paper invitation, and inspecting a shared lesson preserves the original resume point.

### I-wr-next-study

**Continue the workshop direction the learner chose** · P2

After the mug and the first Escher study, the primary suggestion returned to a tent warm-up while three eligible Escher successors were hidden.

Remember explicit branch choice locally and use it in the shared next-study calculation. Offer one ready successor and a visible way to change direction. Keep existing prerequisite rules and sensible behavior with no branch, unavailable branches or an exhausted branch.

**Acceptance.** Choose Escher from the mug, finish shared edges, and check the pin-up, Desk and catalog after reload. Repeat with Nature, switch branches and exhaust available successors. A branch suggestion cannot award mastery or overwrite a current unfinished exercise.

### I-wr-return-practice

**Carry a missed practice invitation to the next visit** · P2

An invitation is visible only on exact days 1, 3 and 7 under Other practice, even when the independent task needs a fresh observed subject rather than a drawing from memory.

Retain one relevant due invitation until acted on or deliberately skipped, with a clear skip/snooze policy and a visible place on the Desk. Distinguish recalling a technique from drawing a newly observed subject. Protect voluntary participation and avoid stacked overdue prompts.

**Acceptance.** Using a controlled calendar, exercise days 1/2, 3/4 and 7/8 plus a long absence. Test no saved page, a late completion, explicit skip, reopen and a changed branch. Verify a single due invitation, correct wording for mug/nature and no duplicate completion or implied skill evidence.

### I-wr-resume

**Preserve an active exercise when previewing another lesson** · P2

After starting the mug, opening a shared Atlas exercise changed the Desk’s Continue lesson destination to Atlas. Refresh also lost a catalog selection.

Make inspecting a shared or catalog exercise distinguishable from choosing it as the new active study. Preserve the active step when browsing and provide a clear intentional switch; retain useful catalog selection on return.

**Acceptance.** With an active mug session open a shared Atlas link, inspect it, return to Desk and resume the mug. Explicitly start Atlas and verify that it does become the new resume destination after reload. Cover fresh links, pin-ups, independent steps and two tabs.

## Verify portable records and the whole web study journey

**M-wr-verification**. Import original-format records, round-trip revised records across browser and desktop, and repeat the review scenarios on the integrated app. Verify the complete local/offline course and existing native suites; document remaining human or device evidence separately.

### I-wr-archive

**Round-trip revised pages, assessments and workshop records** · P1

The existing archive pins drawing and criterion identities, but v1 terrain paths have endpoints only and reader notes may identify only a starting page.

Integrate version-aware import, export and validation for edited/deleted pages, dated field studies, notes, assessment corrections, tile alternatives, terrain marks and reader trials. Preserve existing native ZIP backups and disclose unsupported versions before replacing anything.

**Acceptance.** Use disposable v1 fixtures and revised mixed-media records. Native → browser → native and browser → native → browser preserve IDs, photo bytes, framing, relationships, dated history, general-vs-evidence notes and distinct trials. An older record without a date/mark/assessor stays unknown. An invalid archive or interrupted restore leaves the existing library intact.

**Requires** `I-wr-page-edit`, `I-wr-page-delete`, `I-wr-comparison`, `I-wr-observation-date`, `I-wr-check-identity`, `I-wr-check-history`, `I-wr-tile`, `I-wr-terrain`, `I-wr-reader-trials`.

### I-wr-journey

**Re-run the adversarial journeys against the integrated release** · P2

The release passed basic functional checks while independent browser review still reproduced lost prose, wrong-context actions and misleading evidence.

Exercise the fixed tasks in a clean browser profile and a populated one. Record build identity, browser, viewport, input, expected/actual result and issue reference. Cross-check release coverage and native regressions without making production hosting a prerequisite.

**Acceptance.** Demonstrate first mug → receipt → second attempt → saved comparison → next chosen branch and late return. Also test teacher map rubric, an offline capstone brief, mobile reflow, keyboard/Reading view, prototype variants, terrain, tile and paper-only capture with backups. Run web and applicable native/packaging checks. Record which observations still require real devices, humans or paper.

**Requires** `I-wr-archive`, `I-wr-first-pair`, `I-wr-draft-backup`, `I-wr-private-search`, `I-wr-predict`, `I-wr-reading-view`, `I-wr-keyboard-focus`, `I-wr-lesson-search`, `I-wr-kit`, `I-wr-phone`, `I-wr-briefs`, `I-wr-practice-time`, `I-wr-next-study`, `I-wr-return-practice`, `I-wr-resume`.

## Later device and participant verification

**M-qualification-followups**. Record physical-device and participant results when available. Existing educator and paper-print issues remain the handoff for those observations.

### I-wr-field-check

**Observe the web journeys on real phones and assistive technology** · P3

The review used disposable desktop Chromium profiles and emulated phone sizes. Physical touch handling and actual screen-reader speech were not observed.

When an iPhone/Safari or other physical phone and an assistive-technology test setup are available, observe the browser edition’s first lesson, reference/action switching, current-task reading, focused catalog launch and local photo handling. Coordinate with existing participant, educator and physical-print follow-ups.

**Acceptance.** Record device, browser, assistive technology/input, text settings and which tasks could be completed. Use synthetic records or consented study work. Capture observed difficulty and reproducible follow-up IDs. Resume on device/participant availability; this issue belongs to the existing later-qualification milestone and does not gate implementation.

Coordinate with `I-verify-access-platforms`, `I-verify-beginner-mug`, `I-verify-educator-lessons`, `I-verify-participant-practice` and `I-verify-print-and-reader`. Use their existing observations for shared questions.
