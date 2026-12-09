# Project Desk

A native Rust and GPUI application for the drawing studio's shared Relate issue tracker and its Markdown architecture decision vault. It runs as a separate process and releases the database writer lock after each operation.

[Screenshot tour](../README.md#project-desk-and-the-relate-files) · [Issue graph and Cypher examples](../README.md#read-the-issue-graph-with-cypher) · [Trace an architecture decision](../README.md#trace-an-architecture-decision)

## Run

Install a current stable Rust toolchain with Cargo and the Relate 1.6 CLI. Put `relate` on the application process's `PATH`. On macOS, install Xcode and its command-line tools for GPUI's Metal build. On Linux, use a graphical Wayland or X11 session with the native GPUI build dependencies for your distribution. The first Cargo build needs the crate dependencies available locally or from the registry. The installed application reads and writes both stores offline. [GPUI 0.2.2](https://docs.rs/gpui/0.2.2/gpui/) · [Linux development dependencies](https://zed.dev/docs/development/linux)

From the draw-like-escher root, launch from a terminal in your graphical desktop session. If a debug build already exists, use it directly:

```sh
./tracker/target/debug/project-desk --project "$PWD"
```

To build and launch the release version:

```sh
cargo run --manifest-path tracker/Cargo.toml --release -- --project "$PWD"
```

The executable is `tracker/target/release/project-desk`. The project root defaults to the nearest ancestor of the working directory containing `AGENTS.md`, with the build-time project root as a fallback. Use `--project` when launching a relocated binary. The issue directory defaults to `.studio-state/issues` and the decision vault to `docs/decisions/`, both under that root. Override either with an absolute path in `DLE_ISSUES` or `DLE_ADRS`. For linked worktrees, point all workers' `DLE_ISSUES` at the coordinator's shared directory.

## Working in the app

- **Overview** shows the ready, active and completed counts, milestone progress and the burndown. Click a count to see the matching issues.
- **Issues** supports search, readiness and status filters, navigation to prerequisites and dependents, and draft creation. Open a definition to change its scope, acceptance criteria or milestone. The handoff editor manages priority, notes and the work reference. A claim rechecks prerequisites in the same write. Completion requires a work reference and verification evidence.
- **Milestones** shows the exit test and member issues. Select a member to inspect it, browse the group in the issue list, or edit the title and exit test.
- **Decisions** displays Markdown note content, outgoing and incoming decision links, and linked issues. Create and edit proposals, record the evidence for acceptance or rejection, and optionally enter the older accepted ADR ID when adopting a replacement. The two status changes and supersession edge are one transaction. Notes are written to the vault when Relate checkpoints. They can be reviewed in Git.

The app uses short, parameterized Relate CLI calls on a background executor. Refresh runs on demand and once per minute while browsing. Editing pauses automatic refresh. A stale edit or a busy writer leaves the form open. Cancel, refresh and reopen the record to reconcile. The local claimant identity survives restarts in the user's application-data directory. Set `DLE_ACTOR` to override the default account name; use the same actor to resume an existing Project Desk claim.

## Burndown history

On a successful tracker refresh, Project Desk saves a `BurndownDay` node when the current UTC day's observed count needs updating. Remaining work includes drafts, open, waiting and in-progress issues. Done and cancelled issues leave the count. An external agent's work is reflected on the next refresh. The chart places observations on their actual dates, including a single point on first launch. Days when nobody opens the app have no sample. Adding scope can move the line upward.

## Verification

With Rust, Relate and the native build dependencies installed:

```sh
cargo test --manifest-path tracker/Cargo.toml
```

The store tests clone the bundled baseline into temporary directories and exercise guarded claims, milestone changes, cycle rejection, sampled counts and a Markdown decision supersession. To try the full UI with disposable data, run from the project root:

```sh
desk_trial="$(mktemp -d)"
relate clone project-tracking/initial-backlog.rl "$desk_trial/issues"
DLE_ISSUES="$desk_trial/issues" DLE_ADRS="$desk_trial/decisions" \
  cargo run --manifest-path tracker/Cargo.toml -- --project "$PWD"
```
