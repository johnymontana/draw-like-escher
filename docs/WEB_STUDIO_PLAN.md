# Drawing Studio on the web

Publish a third edition on Vercel alongside the Linux and macOS applications. A link should open a real exercise beside the learner’s paper. All three editions teach from the same authored pack and use stable lesson, exercise, criterion and skill identifiers. The comparison baseline is the [feature inventory](reviews/2026-12-05-discovery/feature-inventory.md), updated by the [learning journey redesign](reviews/2026-12-05-learning-journey.md). The scope includes optional features, including review with a locally installed model. Project Desk and the coordinator’s issue graph are development tools.

## Platform

- **I-web-assets.** Build web-ready metadata from all lesson files listed in the native pack, including handed cues, demonstrations, materials, source credits, project briefs and linked art. Publish asset files directly. Read the catalog once and load photographs as the exercise needs them. Check pack membership and references in CI.
- **I-web-shell.** Use native HTML controls with visible focus, deep links and browser history. Map Desk, Easel, Sketchbook and Bench, active-view reading, display, letter shortcuts and alternate inputs to browser conventions. Exercise real narrow screens and desktop keyboard navigation.
- **I-web-offline.** Provide a service worker, installable manifest and deliberate whole-course download. Build identities cover the shell, lessons and media. Confirm completion before promising offline availability. Reopen a deep exercise link disconnected and recover from an interrupted download.

## Learning

- **I-web-player.** Follow every published step and independent prompt with the correct image, materials, crop, pacing, left-hand variant and optional repetitions. A save returns the learner to the originating step.
- **I-web-path.** Restore the cursor, stage and finish type. Distinguish an example, a restart and a resume. Carry prerequisites, recommendations, recently saved pages, independent and delayed practice to the Desk and pin-up.
- **I-web-reference.** Offer stroke playback, authored photo plates and transitions, glossary, master studies, warm-ups and symptom exercises. Carry reading descriptions, reduced motion and print handouts through the same journeys.

## Work

- **I-web-capture.** Persist a paper page or imported photograph, draft and associated learning context locally. Verify image orientation/framing, exactly-once retries, failures, reload and concurrent tabs.
- **I-web-sketch.** Find a specific drawing, inspect it, record/reassess the authored check and deliberately compare two drawings. Preserve rehearsal versus independent evidence and comparison history.
- **I-web-edition.** Select, filter and reorder drawings. Provide a portable logical archive with native/browser import and export. Check photo bytes and identifiers in a round trip, reject incomplete archives before replacing data and retain the native backup format.

## Bench

- **I-web-geometry.** Support tessellation placement, measurement and reveal, and terrain profiles. Verify meaningful numeric and graphic results, editable input, undo/reset and keyboard equivalents.
- **I-web-projects.** Build a paper prototype from the edition, separate participant information from facilitator notes and retain trials. Print cards, editions and foldable field guides including blank and partial editions.
- **I-web-coach.** Keep authored review available on every device. Provide an explicit file exchange with the optional desktop-local vision worker for compatible model installations. Bind review output to the selected exercise and drawing. Keep photos, private models and worker execution on the learner’s device.

## Release

- **I-web-deploy.** Serve static public files with deep-link routes, appropriate media types and cache/security headers. Use the repository root for Vercel’s build. Publish only the assembled web directory. Exercise the actual deployment URL, then verify the production alias. Keep any temporary preview clearly identified.
- **I-web-verify.** Exercise first drawing → receipt → resume, independent finish → guided, a large sketchbook, comparison, revision, export → restore, all workshop tools, conditional coaching and offline reload. Compare the web pack to the desktop pack, run existing native checks, and record tested browsers and any outstanding device qualification.

The first twelve issues cover independent components against the shared route, content and storage contracts. Deployment configuration depends on the three platform issues. Qualification depends on the twelve integrated components. Public production verification also requires Vercel account authorization.

## Design decisions

A responsive HTML interface uses the browser’s own keyboard, touch, print and assistive technology services. The native GPUI shell continues to serve desktops. Browser records and image blobs share atomic IndexedDB transactions, with portable interchange at the logical drawing level. Vercel delivers authored public files without receiving a sketchbook. These choices and their alternatives are recorded in the [web distribution ADR](decisions/ADR/ADR-web-distribution-861c41fe.md) and [browser library ADR](decisions/ADR/ADR-browser-library-2a79cc96.md).

The initial web release shipped that storage design. On December 9 the owner selected Relate WASM on OPFS for the browser sketchbook. The replacement has six implementation milestones covering compatibility through production cutover. [Browser storage migration plan](WEB_OPFS_MIGRATION.md)
