---
type: ADR
name: ADR-workshop-records-e51d9432
title: Preserve the learner's construction, survey marks and individual reader trials
status: proposed
proposed_on: "2026-12-09"
issue_ids: ["I-wr-tile","I-wr-terrain","I-wr-reader-trials","I-wr-archive"]
REFINES:
  - "[[ADR/ADR-learner-library-e4fb4238]]"
  - "[[ADR/ADR-web-distribution-861c41fe]]"
RELATES_TO:
  - "[[ADR/ADR-browser-library-2a79cc96]]"
  - "[[ADR/ADR-page-stewardship-b603f789]]"
---

## Context

An Escher study asks the learner to retain a rejected seam. A terrain profile can currently be recorded after revealing the solution with zero marks placed. Two interface trials that use the same starting card currently share their notes, and a second card order replaces the first. A teacher reopening these activities needs to see the learner's choices, the model's contribution and which trial produced an observation. [Persona review and issue plan](../../reviews/2026-12-09-web-persona-plan.md)

## Proposal

Preserve the last tile construction locally when a learner leaves and returns. Retain the outline and transformation needed to reproduce the seam check and the learner's alternatives or rejected seam where they elect to keep them. Normalize a repeated closing corner before testing the outline. Show distinct feedback for too few distinct vertices and a self-intersection. A gallery example does not replace a learner's draft merely because the tool is reopened.

A saved survey distinguishes learner-placed marks from the computed reference profile and records whether the learner revealed it. Identify the summit spot height separately from contour crossings. A learner may inspect and keep a model profile with no placed marks. Label it as a model study. Partial attempts retain their placed marks, and only the work actually performed can be represented as a completed survey. Opening a legacy endpoint-only path must not manufacture a record of marks or a completion claim.

Give each kept paper-reader trial its own stable identity. Persist its task, the ordered page IDs and roles tested, and its observations together. Starting another trial with the same first card, or later reordering the portfolio, preserves the prior trial. Reader mode and participant printouts expose only the task and cards intended for the participant. Facilitator material retains its own notes. Historic flows and notes keyed by a starting page remain readable. If a note cannot be attributed to a particular historic trial, keep the note with its known origin and label its trial as unknown.

## Alternatives and consequences

Recomputing the terrain model from its endpoints is sufficient to reproduce the diagram but cannot reconstruct the learner's attempted crossings. Keying trials by start card or portfolio order hides differences between two tests of the same design. Duplicating the photos for every trial would fragment page ownership and undermine deletion. Keeping the observed inputs, ordered references and provenance adds storage and migration work while allowing a learner to reproduce an experiment and a teacher to interpret it.

## Verification for adoption

Close a square by explicitly returning to its first corner, reject a crossing outline, and recover the last construction after a reload. Compare blank, partial and completed transects before and after reveal. Restore an old endpoint-only path and inspect its label. Save two differently ordered trials sharing the same starting card, reload, and verify each task and each set of notes, including the participant print and reader views.

Exercise these records through both directions of browser and desktop logical exchange, including an old archive with shared-start reader notes. Opening a historic file preserves its recorded meaning. Verify the native ZIP path, shared photo references, and how removing a linked page is reported. Choose the archive version only after confirming that supported readers preserve the new distinctions or refuse unsupported data before changing a library. [Browser validation](../../../web/library-validation.js) · [Desktop interchange](../../../crates/library/src/exchange.rs)

## Implementation evidence on December 9, 2026

The integrated candidate records attempted terrain crossings and predictions before reveal, and preserves separate reader trials even when they start from the same card. Tile, terrain and reader workflows survived reload. The logical archive carried the new records through the desktop exchange and back while preserving the meaning of legacy trials. [Learner and workshop checks](../../evidence/web-persona-journeys.md) · [Archive qualification runner](../../../web/tests/storage/README.md)
