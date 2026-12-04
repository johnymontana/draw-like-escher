---
type: ADR
decided_by: Project owner
decided_on: 2026-12-03
decision_ref: Owner's answers to the planning coordinator on 2026-12-03 (the rule, then this note), recorded on issue I-lesson-version-policy
issue_ids:
  - I-lesson-version-policy
name: ADR-saved-work-versions-da0341cb
proposed_on: 2026-12-03
status: accepted
title: Match saved work to a lesson by its exercise and check, not by its version
REFINES:
  - "[[ADR/ADR-learner-library-e4fb4238]]"
---

## Context

Each lesson's `version` goes up with every change a learner can see. Saved drawings and the resume point record the version they were saved under. Until now, the studio matched them to the installed lesson only when the versions were equal. In wave 5, I-step-art and I-line-weight-art added pictures to 28 lessons and raised each version. All 28 changes were pictures only: no step, criterion or independent-exercise ID, kind, reference or prompt changed. A disposable library holding a version 1 mug drawing and resume point showed the result with the version 2 lesson. The studio opened at step 1, not the saved step 7. In the comparison, the version 1 drawing was never the first drawing, and the lesson close labelled it "An earlier version of this lesson" instead of its step. Its kept review could not be answered by a newer drawing of the same check. On 2026-12-03, the project owner decided that a picture-only or wording-only change must not detach saved drawings or the resume point. Only a change to a lesson's steps or self-check criteria may break the link.

## Options considered

- **Migrate stored work to the new version.** Rewriting drawing versions would conflict with the accepted learner-library decision, which pins each drawing to its versioned exercise and the exact criterion it was judged by. Every content release would also need a migration step in the library.
- **Add a separate structure revision to the lesson format.** A second number would track step and check changes while `version` tracks everything else. Authors would have to remember to raise it. Format 1 rejects unknown fields, so it is also a pack contract change while lesson format 2 is still proposed.
- **Match by the identities the lesson contract already keeps stable.** The schema already says to keep IDs when rewording and to allocate a new exercise ID when an exercise's meaning changes. The library already stores the criterion ID, skill and prompt for every drawing.

## Decision and rationale

Use the third option. A saved drawing belongs to the installed lesson with the same lesson ID while that lesson still has its exercise ID, as a step or the independent exercise, and still defines its criterion ID with the same skill and prompt. A resume point needs the lesson ID and exercise ID. The stored version stays as a record of what the learner saw and keeps selecting the pinned ExerciseVersion and CriterionVersion nodes. In the library graph, a kept review is answered by a later drawing judged by the same check. That means the same lesson, criterion ID, skill and prompt under any version. No pack format change, migration or new graph label is needed. The 28 wave-5 version bumps stay. They correctly record that the lessons look different, and they no longer detach anything.

Authors break the link only on purpose. They give a step a new ID when its task changes, or change a check. A changed criterion prompt is a different check, even under the same ID. A check is what a judgment was made against, so a reworded check is a change to the self-check criteria, not a wording-only change.

## Consequences and verification

The studio's lookups in the sketchbook, comparison, lesson close, portfolio and review window follow the rule through one helper. The loader exposes `Lesson::stage_of` and `Lesson::keeps_saved_work`. Moving a step keeps the link, and resume lands on the same step at its new position. An author who changes a step's task but keeps its ID would keep the link, as the existing ID rule already implies. No check yet detects that mistake. The rule is stated in `content/schema/README.md` under "Saved work across versions" and in `crates/library/STORAGE.md`. `crates/library/tests/lesson_versions.rs` verifies it on the native engine, and the curriculum and studio unit tests verify the matching. Evidence from the running studio is recorded on I-lesson-version-policy.

Outcome (2026-12-03): accepted by the project owner, including the judgement that a reworded self-check prompt is a changed check and detaches earlier drawings from that check.

On December 4, 2026 the Linux record form reopened a synthetic shared-edge draft with the published version 2 exercise and check from commit 7bcef09. The installed curriculum used version 4. Editing the draft exposed both Figure and ground and Negative space. The breadcrumb named the saved drawing’s lesson. A source regression check prevents studio views from resolving a drawing by its version number, and a changed-prompt test verifies detachment. The macOS capture is tracked by I-evidence-version-lookup. [Linux capture](../../evidence/studio/legacy-checks.webp)

The revised edges lesson keeps the original egg criterion and gives the transfer cup a distinct criterion. A synthetic drawing saved in the version 1 app was reopened from a copy on Linux. Its first page retained the original egg question and lesson link. A new drawing on the same transfer step saved to page two with the cup question. Both remained attached to the edge-control skill.
