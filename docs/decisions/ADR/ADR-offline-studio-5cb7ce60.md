---
type: ADR
decided_by: Project owner
decided_on: 2026-12-02
decision_ref: PROJECT_PLAN.md (approved project plan)
issue_ids:
  - I-native-shell
  - I-lesson-engine
  - I-mug-unit
  - I-coach-benchmark
  - I-study-recall
name: ADR-offline-studio-5cb7ce60
proposed_on: 2026-12-02
status: accepted
title: Bundle the paper curriculum in a native offline studio
---

## Context

The learner may be sitting outside with a notebook, a pencil and a laptop disconnected from the network. The first exercise has to work there from the first launch. Learners can also choose to bring in a photograph and ask for a second look.

## Decision

Use Rust and GPUI on Linux and macOS. Include authored lesson text, references, examples and self-checks in the installed app. Every core exercise has a paper route. Optional vision models are installed from local files. The core teaching sequence and self-review stay accessible when a model pack is absent.

## Consequences

Bundling content increases installation size and makes content validation part of the build. It lets authors design precisely what a learner sees at each pause. A remote-only coach would require a connection to use its review. The optional local coach requires machine-specific qualification. Test the installed starter lesson and its authored review with networking disabled before qualifying a release.

## Decision evidence

The project owner selected Rust, GPUI and offline basic operation and approved the extended application plan with optional vision review. The approved plan describes both the native offline session and the optional drawing review. [Native experience and storage](../../../PROJECT_PLAN.md#native-experience-and-storage) · [AI in the drawing studio](../../../PROJECT_PLAN.md#ai-in-the-drawing-studio)

## Implementation and verification

The full studio includes 30 local units. The packager can also select the seven-unit pilot or 28-unit core. The installed Linux x86-64 studio was exercised on Wayland with networking disabled, including the paper-only session. The mug coach runs a separate local process with explicitly selected images. For revisions, the worker corroborates a proposed region against the images and offers the authored comparison when evidence is ambiguous. Mac hardware, X11, and educator qualification remain open. [Packaging profiles and device checks](../../../packaging/README.md) · [Vision evaluation](../../../research/vision/README.md)

Correction (2026-12-04), appended with the project owner's agreement; the decision is unchanged. The full studio pack now holds 32 units, including the line-weight warm-up and the atlas capstone. The core profile in `packaging/profiles.py` selects 30 (ten foundations, sixteen workshop lessons and four projects), and the pilot still selects seven. The earlier Linux run described above opened the 30 lessons of that time; the current studio has not been run on Linux.

The December 4 redesign qualified the expanded nine-unit pilot and the 35-unit core on Linux. Core contains fifteen foundations, sixteen workshop lessons and four independent projects. The release inventory is checked against the same loader the studio uses. Manual review is always available. Local pilot question lookup can be enabled for a disposable rehearsal with `DLE_PILOT_LOOKUP=1`. Real learner demand and Mac qualification are tracked as independent follow-ups. [Installed pilot](../../evidence/offline-pilot.md) · [Core inventory](../../evidence/core-curriculum.md) · [Comparison protocol](../../../research/pilot/PROTOCOL.md)

The Flat file rehearsal retrieves pages through each saved judgment’s criterion and skill. It displays the stored caption and opens the original sheet. The trial runs locally under the same pilot flag. Production enablement is deferred until the participant pilot records whether learners ask to retrieve earlier work and recognize the results. [Study lookup evidence](../../evidence/study-recall.md)
