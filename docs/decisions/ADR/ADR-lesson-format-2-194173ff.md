---
type: ADR
decided_by: Project owner
decided_on: 2026-12-03
decision_ref: Owner's answer to the planning coordinator on 2026-12-03 after seeing the graphite prototype's captures and macOS frame times, recorded on issue I-demo-format-decision
issue_ids:
  - I-dec-drill-continuity
  - I-dec-design-thumbnails
  - I-dec-workshop-repairs
  - I-graphite-prototype
  - I-demo-format-decision
  - I-lesson-format-2
  - I-stroke-converter
  - I-demo-player
  - I-studio-clock
  - I-linux-demo-gate
  - I-hand-photos
  - I-demo-values
  - I-drill-reps
  - I-left-handed
  - I-glossary
  - I-master-studies
name: ADR-lesson-format-2-194173ff
proposed_on: 2026-12-03
status: accepted
title: Add stroke-data demonstrations in lesson format 2, under the learner's control
REFINES:
  - "[[ADR/ADR-offline-studio-5cb7ce60]]"
---

## Context

The project plan promises to animate where an illustrator looks, chooses a segment and checks its angle. The studio shows only stills. Its "Play stages" control cuts between stills every five seconds. The marks lesson tells the learner to pull the pencil and let it rise from the paper, beside a picture of a finished taper. Across 30 lessons, 79 of 193 steps have an illustration, and none shows a mark being made.

The lesson loader rejects unknown fields and requires `format_version == 1`, so a demonstration cannot be referenced from a lesson today. The pinned GPUI has no video decoder, renders an SVG file as one monochrome mask, and advances animated images on its own clock. It does provide per-frame animation requests and vector paths on a canvas, which the tile, terrain and guides tools already draw statically. The plan also commits to reduced motion and to an installer that works offline. [Animated technique demonstrations](../../../STUDIO_REDESIGN_PLAN.md#animated-technique-demonstrations)

## Options considered

Stroke data drawn on a canvas. Each demonstration is a small file of strokes with timing, pressure and captions. It is kilobytes in size and can be paused, stepped, scrubbed and slowed. It is strong for line, taper and hatching and weak for smudging and for real hands.

GIF or WebP frame sequences. Any look is possible. Files are megabytes, all frames decode to memory, and the learner cannot pause or scrub.

Video of a real hand. This is the most faithful. There is no decoder, the video surface is macOS-only, and a player would have to be written.

Animated SVG, path by path. This is not feasible with the current renderer.

## Decision and rationale

We propose stroke-data demonstrations, referenced from a new lesson format.

- **Format 2** adds a `demos` list to a lesson, and an optional `demo` reference, `headline` and `minutes` on a step, plus a repetition target for drill steps. Demonstration files are validated like assets. Format 1 packs keep loading unchanged.
- **The player** owns a playhead and requests frames only while playing. It offers play and pause, step by stroke, a scrubber, and speeds from 0.25x to 1x.
- **Real hands** are photographed as sequences of 6 to 12 stills and stepped by the same player. This covers grip, sharpening, measuring and lifting without video.
- **Motion belongs to the learner.** Nothing plays until asked. Nothing repeats unless the learner turns repeat on. Every demonstration declares 4 to 8 stills with a text step each, and reduced motion shows those stills. A lesson must be completable from the stills alone.
- **Pace belongs to the learner.** A studio clock may show a step's suggested time. It is silent, can be hidden, paused and extended, never advances the lesson, and never records lateness.

Stroke data is the only option that is small, offline, identical on both platforms and fully controllable by the learner. Lessons stay editable as data, which the project plan requires. Authors, the curriculum loader, the packaging profiles and the print and reading views are affected.

## Consequences and verification

Format 2 is a change to the pack contract, so the loader and its tests must accept both versions and the three packaging profiles must still assemble. Authoring becomes the long task: a converter from the existing SVG sources and a written guide are needed so that content does not depend on Rust changes.

The graphite look relies on overlapping translucent paths building up tone. That behaviour was inferred from the renderer source and has not been tested, and nothing is retained between frames. Issue `I-graphite-prototype` therefore measures the look and the frame time on macOS and on Linux with Intel and AMD graphics before this proposal is decided.

**Evidence (I-graphite-prototype, macOS only, 2026-12-03).** The prototype found the following on an M4 Max under macOS 26 with `gpui-pre` 0.3.15. Separate translucent paths build up tone exactly as source-over predicts: k paths at alpha 0.25 measure 1 − 0.75^k to within 0.003. Overlaps inside one path do not add, so every sub-ribbon must be its own path. A single ribbon never darkens where it folds or crosses itself, which is unlike graphite where it crosses or retraces. Such strokes should be authored as separate strokes. In a release build, with finished strokes kept in cached views, every count tried held 60 fps, up to 2400 strokes of 4 paths (3.3 ms of main-thread time per frame). Without view caching the limit was 600 strokes, and rebuilding every path every frame it was 300. The proposed budget is 300 strokes of 4 paths per demonstration until slower machines are measured. The look reads as pencil hatching at viewing distance and as a digital pencil brush up close. Reduced motion shows six stills with text steps and requests no frames. Linux with Intel and with AMD graphics has not been measured, so the evidence for this decision is incomplete. [Method, numbers and captures](../../evidence/graphite-prototype.md)

Verify that a format 1 pack loads, that a malformed demonstration file is rejected with a clear message, that every demonstration can be operated by keyboard, and that reduced motion shows stills. Revisit if the prototype cannot hold a steady frame rate, or if a later framework release adds a video decoder that works on both platforms.

Outcome (2026-12-03): accepted by the project owner on the macOS evidence above, with these terms.

- **Budget.** A demonstration holds at most 300 strokes of 4 paths until Linux with Intel and with AMD graphics, and a slower Mac, have been measured. Those measurements are an outstanding check for the demonstrations milestone, and demonstrations do not ship on Linux before them.
- **What a demonstration is for.** It shows how a mark is made: speed, taper, direction and order. It is not a tonal target. A stroke that crosses or retraces itself is authored as separate strokes.
- **Real hands.** Grip, sharpening, measuring and lifting are photographed still sequences, stepped by the same player.
- **Clock.** On a timed step the studio clock is visible and silent by default, and one key hides it. It never advances the lesson and never records lateness.

Implementation (2026-12-04, I-linux-demo-gate). Linux packages retain the authored, manually stepped storyboards. The assembler marks each installed demonstration as stills-only across all profiles. The source pack stays available for frame-time measurements. [Release rule and qualification](../../../packaging/README.md#linux-demonstration-playback)

Implementation for I-demo-values on 2026-12-04 adds a local photographic dissolve to the demonstration timeline. The Values squint exercise pairs a generated photograph with its aligned, low-pass, three-value derivative. Learner-controlled playback interpolates the two opacities. Reduced motion, Linux storyboard packaging and the reading and print routes use authored stills. The native player uses two ordinary image layers and its existing clock and controls. [Squint comparison](../../evidence/generated-drawing-references.md#squint-comparison)


### Repeated paper practice

For a drill, the pack supplies the target. The learner counts each repetition after making it on paper and can undo a count. The current tally travels with the exercise's local resume point. Completing the set leaves the learner on the same step and awards no evidence by itself. The rule for a saved guided drawing to count as practiced is recorded in the [library storage contract](../../../crates/library/STORAGE.md).

After two distinct drawings saved for a lesson, later attempts open its demonstrations on request. This uses existing sketchbook sheets across lesson versions, so a retry, a replay, or leafing through steps cannot change the default. The technique library keeps its full catalog available at any point. The educator follow-up will assess the practiced threshold and the timing of this change.

### Drawing hand and directional instructions

The Display setting controls the drawing hand across lessons and the technique library. The stroke player reflects the plate coordinates around its center, including the pencil, gaze ring and construction marks. Paired photographs supply the selected hand. Text stays in normal reading order. An author can provide alternate wording for a directional caption or prompt using the optional format 2 field `left_hand_text`. The loader checks that each alternate still has a matching original sentence.

Reference images can contain lettering and ordered panels. Each reference therefore opts into reflection with its own `left_hand_description`. The seven mug study plates use this field. Its written notebook example retains its original orientation. The accessible reading view, exercise card and offline lesson packet use the same choices.

Linux verification used a saved preference, both positions of the mug handle, and the same paused demonstration before and after the toggle. [Native studio comparison](../../evidence/studio/left-handed.webp). A left-handed learner still needs to check the marks demonstrations and layout for `I-left-handed`.
A format 2 asset may carry a copying prompt for a five-centimetre detail of a historical drawing. The technique library reads that entry from the installed pack, so the image, rights, alternative description and activity travel together in each packaging profile. [Museum records and crop dimensions](../../evidence/master-study-crops.md)

Format 2 steps can include an authored troubleshooting symptom, likely cause and action. The catalogue reads these from the installed pack and starts the selected step directly. The accessible reading view includes each explanation and its practice instruction. [Linux catalogue and ellipse exercise](../../evidence/studio/drawing-troubleshooting.webp)

Glossary entries belong to illustrated assets in format 2. Each entry adds a definition, an observation and optional aliases. This keeps the image, its alternative description and its credit together in the profiles containing that lesson. The build checks the glossary while loading the pack.

Practice-set navigation (2026-12-05). During a running session, each drill keeps its own count across step and lesson navigation. The existing resume point continues to store the active exercise’s count when Studio closes. Completing a set makes an explicit Start another set action available. Repeated activation of Count one at the target preserves the finished set. Undo one still corrects the last mark. Drill counts carry no skill credit. [Native practice-set checks](../../evidence/december-desk-and-practice.md)

Format 2 authors can specify which supporting criteria apply to a printed independent subject. Older packs retain their original rubric behavior. A repair in the catalogue uses the troubleshooting entry on the actual exercise, and the accessible reading view opens at the same symptom. [Authoring contract](../../../content/schema/README.md) · [Workshop verification](../../reviews/2026-12-05-studio.md)
