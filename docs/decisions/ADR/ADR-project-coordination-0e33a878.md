---
type: ADR
decided_by: Project owner
decided_on: 2026-12-02
decision_ref: Project owner’s issue-tracking and ADR instructions, recorded in AGENTS.md and the project-local Relate skills
name: ADR-project-coordination-0e33a878
proposed_on: 2026-12-02
status: accepted
title: Keep project issues in a shared Relate graph and decisions in a Markdown vault
RELATES_TO:
  - "[[ADR/ADR-learner-library-e4fb4238]]"
---

## Context

Multiple agents need to discover unblocked work, claim an issue without racing another worker, and hand back a verifiable result. Architecture decisions need stable identifiers, human-readable rationale, and review history.

## Decision

Use one live Relate issue graph on the coordinator’s host. Model issues and milestones as nodes, prerequisites as directed dependencies, and milestone membership as relationships. Claim an issue in a guarded write, then release the database writer while working. A second Relate store uses Markdown mode for ADRs and their links. The learner library belongs to the person drawing and lives in a separate data directory.

Version the original issue baseline and a restorable implementation checkpoint as binary `.rl` files in `project-tracking/`. Version the ADR notes as Markdown. Project Desk reads the two project stores and displays the work queue, milestone progress, and linked decisions.

## Consequences and verification

Every worker needs the coordinator’s absolute path or a handoff through that host. A restored checkpoint can be inspected independently or used to start a new coordination host. Verify the restored graph before promoting a new checkpoint. Review small ADR edits as text and rebuild the Markdown vault’s indexes from the notes. [Coordinator workflow](../../../AGENTS.md) · [Issue graph](../../../skills/relate-issues/SKILL.md) · [Decision vault](../../../skills/relate-adrs/SKILL.md)

## Decision evidence

The project owner requested Relate for multi-agent issue coordination, a separate Markdown-mode Relate store for ADRs, and Git versions of the `.rl` files. These choices govern the tracker’s two data sources. [Project Desk](../../../tracker/README.md)
