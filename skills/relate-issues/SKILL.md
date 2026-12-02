---
name: relate-issues
description: Coordinate drawing studio work in the shared Relate issue graph. Use for authorized backlog decomposition, dependency and milestone changes, ready work, atomic claims, WIP, handoff, and closure.
---

# Coordinate work through Relate

Use [the query recipes](references/queries.md) for initialization, planning, claims, guarded updates, and reporting. They target Relate 1.5.0. Check `relate --version` before use.

## Locate the shared queue

All participating agents on one machine use the same absolute `DLE_ISSUES` directory on a local filesystem. The coordinator's active path and the fresh-host recovery instructions are in [AGENTS.md](../../AGENTS.md#connecting-a-team-to-the-live-backlog). Set the path once in the team's launch environment and pass it to every worker. Ordinary reads open the existing store read-only. A missing path on a worker is a configuration problem.

Relate grants a single process the writer lock. Use short, one-shot CLI writes against this store. The agent works on code after its claim commits and the process exits. A second agent can then claim another issue. For lock contention or a classified write conflict, back off briefly, reread state, and retry the **guarded** operation a bounded number of times. For an interrupted response, first look up the issue and claim token to establish whether the write committed. A zero-row update signals that its preconditions did not hold. Never infer ownership from the CLI exit code alone.

Independent clones on different machines need one designated writer host for all tracker operations. A coordinating agent on that host can perform claims and updates for the others using their session tokens. Copying the database to each machine would create independent queues. Back up the live directory with `relate clone "$DLE_ISSUES" /path/to/new-backup.rl`. To restore, clone the backup into a fresh directory, check issue counts and WIP, and coordinate the path change before resuming writes. [Relate concurrency](https://relatedb.ai/docs/guides/operate/two-processes-one-store/) · [Relate backup and restore](https://relatedb.ai/docs/guides/storage/backup-and-restore/)

## Model and decompose work

| Graph element | Meaning |
| --- | --- |
| `Issue` | Unique immutable `id` such as `I-<stable-slug>`, title, outcome/scope, observable acceptance criteria, source plan section, priority (1 highest through 3), status. Active work also carries an agent, session claim token, work reference, and handoff note. |
| `Milestone` | Unique immutable `id` such as `M-<stable-slug>`, title, and exit test. Group member issues through incoming `IN_MILESTONE` edges. |
| `(dependent:Issue)-[:DEPENDS_ON]->(prerequisite:Issue)` | The dependent needs a result from the prerequisite. Only `done` satisfies this edge. A cancelled prerequisite needs an explicit dependency review. |
| `(i:Issue)-[:IN_MILESTONE]->(m:Milestone)` | One primary milestone per planned issue. Membership gives a rollup. Its order in the plan imposes no dependency. |
| `(new:Issue)-[:DISCOVERED_FROM]->(origin:Issue)` | Preserve where follow-up work came from. This informational link leaves both issues independently schedulable. |

When asked to populate from a plan, map its milestones and exit tests first. Split each deliverable into outcomes that one agent can verify and hand off. Capture the source heading, acceptance evidence expected, and shared code or content surfaces. Assign stable keys before writing. Compare with existing keys and records so a repeated decomposition preserves progress. Create issues as `draft`, attach membership and real prerequisites, and inspect the resulting graph. Check for missing endpoints, cycles, duplicate outcomes, multiple milestones, and a route from at least one ready slice to each milestone's exit test. Publish reviewed drafts to `open` last. If interrupted, resume with the drafts already present.

## Operate the queue

- **Find and claim.** Ready means open with every direct prerequisite done. Pick by priority and scope, read the handoff, then claim by ID with a fresh opaque token unique to this assignment. The claim repeats the ready check and sets `in_progress`, owner, token, and work reference in the same write. Start only after confirming that exact token.
- **Work and verify.** Keep the claim while implementing and checking the result. Update the handoff at meaningful stopping points. Record branch or worktree and relevant files. Store progress and verification commands or evidence in text properties. Claims coordinate issues. Coordinate overlapping edits explicitly.
- **Wait or release.** An agent needing an external decision can park its issue as `waiting`, leaving the reason and a wake-up condition. A prerequisite already represented by an edge can simply gate an `open` issue. Release unfinished, runnable work to `open` with a handoff. Both transitions clear the claim. Return a waiting issue to open after recording how the condition was resolved.
- **Recover abandoned work.** Check the recorded work reference and contact the owner through the coordinating session. A coordinator who establishes that the session ended can release the exact observed token, preserving the prior owner's changes and recording the reason. A quiet session or old timestamp alone conveys no right to take over. A new worker claims with a fresh token. Old workers' updates then match zero rows.
- **Complete.** The owner sets `done` once the criteria are verified and the result is available to dependent agents at the recorded integration reference. A parallel worktree's private changes cannot unblock a downstream issue. Recheck incoming dependents. Cancellation records a reason and prompts review of incoming dependencies. For a defect discovered after completion, link a corrective issue and update open dependencies that actually require the fix.

This workflow adopts Beads' ready query and atomic claim, GitHub's directed issue dependencies, and milestone membership for progress reporting. [Beads](https://github.com/gastownhall/beads) · [GitHub issue dependencies](https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/creating-issue-dependencies) · [GitHub milestones](https://docs.github.com/en/issues/using-labels-and-milestones-to-track-work/about-milestones)
