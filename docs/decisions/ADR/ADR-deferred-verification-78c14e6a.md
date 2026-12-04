---
type: ADR
name: ADR-deferred-verification-78c14e6a
title: Track external qualification separately from implementation milestone exits
status: accepted
proposed_on: "2026-12-04"
decided_on: "2026-12-04"
decided_by: Project owner
decision_ref: "On 2026-12-04 the owner directed the coordinator to remove unavailable macOS, participant, educator and physical checks from milestone gates and flag them for later verification."
issue_ids: ["I-footing-exit", "I-player-repair-exit", "I-session-exit", "I-pilot-exit", "I-core-exit", "I-atlas-exit", "I-coach-exit", "I-shell-exit", "I-demos-exit", "I-reward-exit", "I-curriculum-exit"]
REFINES:
  - "[[ADR/ADR-project-coordination-0e33a878]]"
---

## Context

Several implementation issues had integrated changes and passing Linux checks while their milestone exits awaited access to a Mac, a beginner, a drawing educator or a physical print. Holding these issues also prevented dependent implementation work from starting.

## Decision

Implementation milestones close on verified deliverables and the evidence obtainable on the development host. The coordinator groups the remaining checks under **Later platform, participant and physical verification** in the issue graph. Each follow-up describes the needed device, participant, materials or reading and links to its originating issues through `DISCOVERED_FROM`. The issue stores its earlier acceptance text, and each milestone retains its earlier exit test.

Run the available Linux installation, native interaction, curriculum and storage checks. Record results against the actual artifact. Before granting a claim of platform support, physical legibility or educational efficacy, record the corresponding observation in the follow-up. The optional coach can receive a documented hold decision for a criterion. Its shipped default follows the evidence for that criterion.

## Verification

An issue in the qualification queue is independently schedulable when the named equipment or people are available. The tracker must contain no implementation dependency on that queue. Exit evidence distinguishes measured results, synthetic fixtures and pending observations. Completing a follow-up records its reviewer or device, artifact and result, and any defect found becomes linked implementation work.
