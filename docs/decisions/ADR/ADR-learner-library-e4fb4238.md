---
type: ADR
decided_by: Project owner
decided_on: 2026-12-02
decision_ref: PROJECT_PLAN.md (approved project plan)
issue_ids:
  - I-storage-model
  - I-attempt-store
  - I-media-import
  - I-portable-library
  - I-drill-evidence
  - I-confirm-practice-self-checks
  - I-practice-evidence-across-packs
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
