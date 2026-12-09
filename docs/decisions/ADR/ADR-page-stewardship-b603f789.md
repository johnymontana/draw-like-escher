---
type: ADR
name: ADR-page-stewardship-b603f789
title: Preserve drawing identity, authorship and evidence through corrections and deletion
status: proposed
proposed_on: "2026-12-09"
issue_ids: ["I-wr-page-edit","I-wr-page-delete","I-wr-comparison","I-wr-observation-date","I-wr-check-history","I-wr-check-identity","I-wr-archive"]
REFINES:
  - "[[ADR/ADR-learner-library-e4fb4238]]"
  - "[[ADR/ADR-saved-work-versions-da0341cb]]"
RELATES_TO:
  - "[[ADR/ADR-browser-library-2a79cc96]]"
  - "[[ADR/ADR-derived-media-97a39966]]"
---

## Context

A learner may discover that they photographed the wrong page, imported two field drawings in reverse order, or ticked a check too confidently. The current Light table can overwrite typed prose when the learner adds a marker. A reader test and a self-check can also produce identical-looking evidence. These cases affect who controls the drawing and what someone can reasonably infer from it. [Persona review and issue plan](../../reviews/2026-12-09-web-persona-plan.md)

## Proposal

Let a learner correct a caption, notebook reference, photograph or frame while keeping the drawing's stable identity, capture time and pinned exercise and criterion. An optional field observation date records when the subject was studied. An undated page retains its recorded date with that label. When two field dates establish the order, use them for the Light table. Preserve uncertainty when an observation date is missing or the dates are equal.

Make each change atomic against the last version the learner saw. A replacement photo becomes durable before the old attachment is released. Two drawings can share original bytes by digest while using different frames. Removing a photo from one page preserves the other page's original and frame. A replacement must identify markers and assessments tied to the previous image so that an old observation is never silently attributed to the new image.

Before deleting a page, show its affected edition membership, comparisons, reader trials and reviews. Cancellation preserves the complete record. A confirmed deletion removes the page and private media owned solely by that page, reconciles dependent links, and preserves independent drawings, trials and shared originals wherever their remaining contents permit. Stale tabs and retries must not restore a deleted record. A previously exported backup remains a separate learner-controlled copy.

Store a comparison's free observation, optional starter and optional image marker separately. Any pair of pages can have an ordinary observation. Only a pair meeting the authored evidence rules can support a criterion-linked comparison. Show eligibility before writing and preserve the prose through marking, reveal, revision and save.

An assessment identifies the exact authored criterion, its historical wording, the source of the check, its outcome and the learner's observation. Expose all applicable project checks individually. An unanswered supporting check remains unanswered. Append a dated correction when a learner revises an observed judgment, preserve its predecessor, and derive current evidence from the current eligible judgment. A known miss still closes the check. Drills and examples keep their practice self-checks and stay outside skill evidence. Existing undated judgments retain their known source and wording without invented dates or supporting answers.

## Alternatives and consequences

Deleting and recreating the drawing would break its references. Overwriting a prior judgment would make an earlier review or an exported edition impossible to interpret. Keeping every replaced photo in a permanent edit log would frustrate removal of an accidental private image. The proposed separation requires transactional reference updates, clear attachment ownership and a compatibility test for the portable archive.

## Verification for adoption

Exercise edits, deletion, cancellation, simultaneous tabs and retry with disposable paper pages and two differently framed pages sharing one photo. Confirm that a cross-skill note survives a reveal and contributes no evidence, and that a corrected judgment changes the current evidence exactly once. Import a version 1 archive, then transfer the revised records browser → desktop → browser and desktop → browser → desktop. Check the original bytes, surviving links, observation and capture dates, criterion versions and source history. Select the exchange format after testing old readers for safe preservation or explicit refusal before replacement. Keep the native ZIP restore path. [Storage contract](../../../crates/library/STORAGE.md#web-and-desktop-interchange)

## Implementation evidence on December 9, 2026

The integrated candidate edits pages by stable UUID, reference-counts original photos, and preserves both the earlier assessment and its source when a learner corrects a judgment. The capture retry test interrupted a receipt after the durable commit and recovered exactly one drawing with its original assessment timestamps. Synthetic desktop archives passed through the browser, back to desktop, and into a fresh browser with matching original bytes and provenance. [Journey evidence](../../evidence/web-persona-journeys.md) · [Interchange contract](../../../crates/library/STORAGE.md#web-and-desktop-interchange)
