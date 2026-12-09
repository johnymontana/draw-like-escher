# Working on Drawing Studio

The root Cargo workspace contains the studio in `crates/studio`, the content loader in `crates/curriculum`, the sketchbook in `crates/library`, and the optional local vision worker in `crates/coach`. The native Project Desk app has its own manifest and lockfile in `tracker/`. The [project plan](PROJECT_PLAN.md) describes the teaching goals and milestone exit criteria.

| Store | Purpose and workflow |
| --- | --- |
| Live issue graph | One coordinator hosts the writable Relate directory. Use the [issue skill](skills/relate-issues/SKILL.md) for dependencies, guarded claims, progress, and handoffs. |
| Architecture decisions | Version the decision notes under `docs/decisions/ADR/`. Use the [ADR skill](skills/relate-adrs/SKILL.md) to propose, review, relate, and supersede decisions in Relate Markdown mode. |
| Learner library | The studio stores drawings, photos, judgments, and portfolio order in per-user application data. Use disposable directories and synthetic drawings for tests. [Storage contract](crates/library/STORAGE.md) |

## Connecting a team to the live backlog

Run this on the coordinator from the root of its main checkout. On an existing team, keep the active absolute path in `DLE_ISSUES`. On a new coordinator, restore the latest team backup or the Git checkpoint into a **fresh** directory.

```sh
export DLE_ISSUES="${DLE_ISSUES:-$(pwd -P)/.studio-state/issues}"
mkdir -p "$(dirname "$DLE_ISSUES")"
if [ ! -e "$DLE_ISSUES" ]; then
  relate clone project-tracking/implementation-checkpoint.rl "$DLE_ISSUES"
fi
relate query --database "$DLE_ISSUES" --read-only --mode table \
  'MATCH (i:Issue) RETURN i.status AS status, count(i) AS issues ORDER BY status'
```

Pass that same absolute path to every local worker, including agents in other worktrees. Workers on another machine coordinate claims through the designated writer host. A checkout for inspecting Project Desk can restore its own copy. Only the designated live directory coordinates team work.

```sh
relate query --database "$DLE_ISSUES" --read-only --mode table \
  'MATCH (i:Issue) WHERE i.status="open" AND NOT EXISTS {
     MATCH (i)-[:DEPENDS_ON]->(p:Issue) WHERE p.status <> "done"
   }
   RETURN i.id, i.title, i.priority ORDER BY i.priority, i.id LIMIT 10'
```

## Working and handing off

1. Read the issue’s scope, acceptance criteria, dependencies, affected surfaces, and any equipment or participants needed for verification. Check the applicable accepted ADRs.
2. Claim the issue with one guarded write. Verify the returned claim token before starting. Coordinate shared files and use separate worktrees when changes overlap. [Claim and handoff queries](skills/relate-issues/references/queries.md#claim-and-hand-off)
3. Implement through the normal application entry point. Use the locked Cargo workspace for the app being changed. For storage work, run the embedded tests against the native engine. For visible workflows, verify on the applicable desktop or installed package. [Build and test commands](README.md#verify-a-checkout) · [Platform checks](packaging/README.md)
4. Record verification evidence and the integrated work reference on the issue. Run available Linux checks on Wayland and X11. Record pending Mac, hardware, participant, educator and physical verification as linked follow-ups in `M-qualification-followups`. Implementation exits use their revised live criteria. [Qualification decision](docs/decisions/ADR/ADR-deferred-verification-78c14e6a.md) Link newly discovered work to its origin.
5. Record architectural choices in the Markdown vault. Preserve decision IDs and acceptance evidence when updating a note. Review decisions in Git and close or release the issue with its claim token. Then query the graph for newly ready work.

## Versioning the issue graph and ADRs

Both `.rl` files in `project-tracking/` are ordinary Git-tracked binary files. [initial-backlog.rl](project-tracking/initial-backlog.rl) preserves the original 76-issue plan and serves as a test fixture. [implementation-checkpoint.rl](project-tracking/implementation-checkpoint.rl) is the restorable implementation handoff. The December 9, 2026 checkpoint has 340 issues across 39 milestones, with 323 done, 0 open, 0 in progress, 16 waiting, and 1 cancelled. The original eleven implementation milestones include the six phases in [STUDIO_REDESIGN_PLAN.md](STUDIO_REDESIGN_PLAN.md). All thirteen findings from the [project review](docs/reviews/2026-12-04-drawing-studio.md) and three defects discovered during installed verification are complete in `M-studio-review`. The [December 5 cross-functional review](docs/reviews/2026-12-05-studio.md) added fourteen completed issues in three milestones for pencil teaching, worked examples and the studio experience. Thirteen deferred qualification checks belong to `M-qualification-followups`; each records the conditions for resuming its checks. [Installed verification](docs/evidence/review-corrections.md) The [second studio review](docs/reviews/2026-12-05-second-studio-review.md) added twelve completed issues across three milestones covering observation, workshops and use of a populated studio. The [web distribution plan](docs/WEB_STUDIO_PLAN.md) adds five milestones and fourteen issues. See the [browser and native parity results](docs/WEB_RELEASE.md#parity-verification). The [December 9 web persona plan](docs/reviews/2026-12-09-web-persona-plan.md) added six implementation milestones with 25 issues and one separate browser qualification follow-up. The [browser Relate and OPFS migration plan](docs/WEB_OPFS_MIGRATION.md) added six implementation milestones and one physical-device follow-up. Its 25 planned implementation issues and two issues found during qualification ended with 25 done and two waiting for the permanent Vercel rollout. All 25 web persona implementation issues are done. The owner deferred deployment and the production retention checks. [Candidate evidence and rollback procedure](docs/WEB_RELEASE.md#pause-and-resume-a-sketchbook-rollout) Read the live graph for subsequent changes.

When sharing a new checkpoint, coordinate with writers so that the export matches the intended handoff. From the project root, with `DLE_ISSUES` set to the live directory, run:

```sh
checkpoint_dir=$(mktemp -d)
relate clone "$DLE_ISSUES" "$checkpoint_dir/checkpoint.rl" &&
  relate clone "$checkpoint_dir/checkpoint.rl" "$checkpoint_dir/restored" &&
  relate query --database "$checkpoint_dir/restored" --read-only --mode table \
    'MATCH (i:Issue) RETURN i.status AS status, count(i) AS issues ORDER BY status'
```

Compare the status totals, active claims, milestone membership, and dependencies with the live store. Once verified, copy `checkpoint.rl` over `project-tracking/implementation-checkpoint.rl` and stage that file. Resolve competing binary checkpoint edits by reconciling the live queue and exporting it again. Keep the initial backlog unchanged.

Stage the authoritative `ADR/ADR-*.md` notes when decisions change. Relate generates the vault indexes, log, and lock files locally. To verify a fresh checkout, copy only its decision notes into a fresh `ADR/` directory, open the parent with `--snapshot-format markdown`, and check statuses and outgoing relationships. [ADR verification queries](skills/relate-adrs/SKILL.md#query-and-verify)
