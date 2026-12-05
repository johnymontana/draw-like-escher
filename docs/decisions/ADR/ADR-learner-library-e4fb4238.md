---
type: ADR
decided_by: Project owner
decided_on: 2026-12-02
decision_ref: PROJECT_PLAN.md (approved project plan)
issue_ids:
  - I-journey-resume
  - I-journey-find
  - I-journey-compare
  - I-r2-guide-selection
  - I-r2-reader-observation
  - I-storage-model
  - I-attempt-store
  - I-media-import
  - I-portable-library
  - I-drill-evidence
  - I-confirm-practice-self-checks
  - I-practice-evidence-across-packs
  - I-audit-atlas-project
  - I-audit-check-reassessment
  - I-audit-draft-retention
name: ADR-learner-library-e4fb4238
proposed_on: 2026-12-02
status: accepted
title: Keep the learner’s Relate graph and imported drawings together
---

## Context

A project can use a skill previously practiced in another workshop. The learner should be able to reopen the earlier drawing and the criterion used to evaluate it even after the lesson changes.

## Decision

Embed Relate in the studio process. A worker owns the writable learner store. Keep the attempt, its versioned exercise, judgment and skill relationships in the graph. Keep imported media as local files, referenced by digest and relative path. Save the graph changes together in a transaction after the file is durable. Use a separate platform data directory for each learner library. The project issue graph and ADR vault belong to development.

## Consequences

An installed studio needs the embedded engine and a writable user data directory. A server-hosted database would also require local service setup or connectivity. A graph-only backup would omit drawings, so portability requires a consistent copy of the graph and media. Verify restart, rollback, stable retry identity, interrupted media imports, and restoration into a fresh location.

## Decision evidence

The project owner specified Relate and approved the Native experience and storage section of PROJECT_PLAN.md. The disposable-store fixtures in crates/library/tests exercise the versioned graph.

## Implementation and verification

Each attempt has a stable UUID. A pending save survives a restart, and retrying the same drawing creates one committed attempt. A portable sketchbook archive captures a closed Relate store and its referenced images under one library lease. Restoration verifies file hashes and the study inventory in a staging directory before publishing the restored library. The committed Linux-origin fixture contains synthetic studies. The Mac check restores that fixture and produces an archive for the return trip. [Storage contract and tests](../../../crates/library/STORAGE.md) · [Cross-platform verification](../../../packaging/README.md#run-the-mac-qualification)

## Practice self-checks

On December 4, 2026, the project owner chose to “Keep the self-check for practice.” Learners can save a drawing from a format 2 drill or worked example immediately. From the Flat file, they can answer the self-check later or leave it unanswered. The sketchbook keeps their answer with the drawing, including in a sketchbook backup. Skill evidence and practice recommendations exclude both kinds of drawing, including those marked as observed. The embedded library test saves both kinds, reads their judgments back and verifies that only the separately assessed drawing contributes evidence. [Curriculum rule](../../../content/schema/README.md#pack-format-2) · [Native library regression](../../../crates/library/tests/practice_matches.rs)

## Reassessment and project context

An uncertain self-check can acquire a later reader or geometric observation on the same paper drawing. The current judgment continues to identify the evidence used in progress. The worker appends the prior judgment to the drawing’s check history before updating that evidence, in the same transaction. A learner can record a known miss and see the drawing in their sketchbook. A known miss closes the check. Only an observed result can establish independent use or transfer. A restored archive retains the judgment history.

The Atlas capstone supplies a fifth project context for its four shared workshop checks. Earlier Atlas attempts can recover that context from their stable lesson identifier. Restoring their missing graph links preserves their original capture payloads and pending save identities. Format 2 drills and worked examples retain their practice-only classification.

During a studio session the capture form retains unfinished drafts by lesson version and exercise. Saving or explicitly discarding a draft clears it. Interrupted saves retain their existing durable recovery path. Ordinary unsubmitted drafts live only in the open studio. [Storage contract](../../../crates/library/STORAGE.md) · [Embedded learner-library tests](../../../crates/library/tests/embedded.rs)

A field guide can take up to four selected drawings from a larger edition. Panel order belongs to the current export. Opening, undoing or dismissing the chooser leaves the saved edition order intact. Versioned reader exercises retain the earlier criterion for existing judgments and use the first-touch criterion in new trials. [Second studio review](../../reviews/2026-12-05-second-studio-review.md)

The resume position distinguishes a finished pin-up from a guided or independent exercise. Legacy checkpoints keep their original exercise semantics. Opening and comparing pages are separate actions. The drawer can identify a page by its caption or notebook number, including a paper record without a photograph. [Learning journey redesign](../../reviews/2026-12-05-learning-journey.md)
