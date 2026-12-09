# Drawing Studio

Drawing Studio teaches pencil drawing on paper. Start with a mug, save a notebook page or photograph, then put your first and second attempts on the Light table to see what changed. The browser, Linux and macOS editions share the same course. Each keeps a local sketchbook.

[Build for the web](#browser-edition) · [Screenshots](#inside-the-studio) · [Architecture](#architecture) · [Relate graph model](#how-the-sketchbook-uses-relate) · [Build for desktop](#desktop-editions) · [Project Desk](#project-desk-and-the-relate-files)

[![The Easel opens with a three-minute pencil exercise beside a large photograph of a mug.](docs/screenshots/easel-mug.webp)](docs/screenshots/easel-mug.webp)

The full catalog has 38 units. The 35-unit core includes fifteen foundations, sixteen workshop lessons and four independent projects. The full studio also includes the line-weight warm-up, the side-lit reference study and the atlas capstone. Each workshop leads to an independent project in Escher-inspired tiling, interface sketching, hand-drawn cartography, or nature journaling. The final project combines a route, a field observation, a repeating edge, and a paper interface into a foldable atlas. [Project plan](PROJECT_PLAN.md)

## Inside the studio

The **Sketchbook** keeps paper entries and photographed studies together. Search by caption or notebook page, or filter by skill to find a drawing for comparison.

[![Ten sample sketchbook pages, with a caption search, a skill filter, and thumbnails of studies in line, value and texture.](docs/screenshots/sketchbook.webp)](docs/screenshots/sketchbook.webp)

| Compare two observations | Work through a terrain profile |
| --- | --- |
| [![The Light table displays two photographs of a date seed, before and after germination.](docs/screenshots/light-table.webp)](docs/screenshots/light-table.webp) | [![The Terrain bench shows a west-to-east transect across contour lines beside the resulting elevation profile.](docs/screenshots/terrain-profile.webp)](docs/screenshots/terrain-profile.webp) |
| The **Light table** orders these field pages by observation date. Compare them side by side or overlay them to inspect where the form changed. | On the **Bench**, mark where a path crosses each contour before revealing its elevation profile. Here the learner found all ten crossings and the spot height. |

The screenshots use a disposable web sketchbook and bundled course references. The two germination photographs are by Amada44 and are in the public domain. [Field lesson and image credits](content/studio/nature/return/lesson.json)

## Architecture

The course is authored once in `content/studio/`. The desktop curriculum loader reads the installed pack. The web builder validates it and packages it with the browser interface, shared Cypher queries and WASM engine. Both editions can open the same exercise and assessment wording, with a separate implementation of the interface on each platform. [Course source](content/studio/) · [Native curriculum loader](crates/curriculum/) · [Web builder](web/build.mjs)

![The shared course feeds a static web build and an installed desktop app. Each has a local Relate writer and photo storage. A portable sketchbook moves between them by explicit export and restore.](docs/diagrams/studio-architecture.svg)

- **Browser.** The service worker caches public assets for offline use. For a sketchbook operation, a Web Lock elects one owner tab. Other tabs send it commands over a `BroadcastChannel`. The owner’s dedicated storage worker opens `opfs://drawing-studio` with Relate WASM 1.6.0. Graph records and original photo files live in the browser’s Origin Private File System (OPFS). Earlier IndexedDB books are checked, migrated and retained for recovery. [Tab coordination](web/storage-broker.js) · [Storage worker](web/storage-worker.js) · [Migration contract](docs/WEB_OPFS_MIGRATION.md)
- **Desktop.** The Rust/GPUI interface submits drawing and review commands to a library worker. It embeds the native Relate 1.5.0 engine and holds a lease on the learner’s library directory. The graph and original image files live in per-user application data. A second worker prepares thumbnails for the sketchbook. [Studio](crates/studio/) · [Library implementation](crates/library/src/lib.rs)
- **Exchange.** Export a `.studio.json` sketchbook to move completed drawings, originals, framing and assessment data between web and desktop. Desktop also supports a native ZIP backup. The optional vision coach runs locally on desktop; the browser can exchange a review request and result with that companion. [Archive formats](crates/library/STORAGE.md#web-and-desktop-interchange) · [Coach workflow](docs/WEB_RELEASE.md#optional-drawing-coach)

### How the sketchbook uses Relate

A saved drawing is an `Attempt`. In the mug lesson, a learner draws the opening inside the handle and checks its top, bottom and widest span. Relate preserves which version of the exercise they tried, the criterion’s wording, who made the judgment and what they observed. That connects a specific page to **negative space**, even if the lesson is revised later. [Mug lesson](content/studio/mug/lesson.json) · [Shared save queries](crates/library/queries/)

![Shared graph relationships: an Attempt TRIED an ExerciseVersion and HAS_EVIDENCE a Judgment. The exercise CHECKS and the judgment is AGAINST a CriterionVersion, which ASSESSES a Skill. Optional IN_PROJECT and SHOWS links identify a project and a photo.](docs/diagrams/learner-graph.svg)

The same original can appear on several pages. Its `Media` node identifies the file by SHA-256 digest. The `SHOWS` relationship stores **that drawing’s framing**, so cropping one page preserves the other page’s view. A paper-only attempt still has an exercise and a judgment. Drills and worked examples keep their practice self-checks and are excluded from skill evidence. [Photo attachment query](crates/library/queries/attach_media.cypher) · [Skill evidence query](crates/library/queries/skill_evidence.cypher)

For example, this read-only Cypher query finds mug studies and returns the wording of the check alongside each recorded observation. The two paths meet at the same criterion.

```cypher
MATCH (a:Attempt)-[:TRIED]->(e:ExerciseVersion)-[:CHECKS]->(c:CriterionVersion),
      (a)-[:HAS_EVIDENCE]->(j:Judgment)-[:AGAINST]->(c)-[:ASSESSES]->(s:Skill)
WHERE e.lesson_id = 'mug' AND s.id = 'negative-space'
RETURN a.paper_page AS page, c.prompt AS check, j.source AS assessor,
       j.outcome AS outcome, j.observation AS observation
ORDER BY a.captured_at_ms DESC
```

The browser adds a few records to support reliable saves and restores. `StudioRecord` holds items such as drafts and settings. `StudioCatalog` selects the active `StudioGeneration` and its revision, so a verified restore can replace the whole book in one transaction. A `StudioReceipt` identifies an already-committed command when a tab retries a save. Project Desk uses a separate Relate store for development issues and a Markdown vault for architecture decisions. [Browser graph implementation](web/storage-graph.js) · [Native storage contract](crates/library/STORAGE.md) · [Project Desk](#project-desk-and-the-relate-files)

## Build and launch

### Browser edition

From the **repository root**, use Node.js 22 or newer and npm. The build pulls lessons, art, fonts and sketchbook queries from across the repository and writes a static site to `dist/web/`.

```sh
npm ci --prefix web --ignore-scripts
npm --prefix web run build
npm --prefix web test
npm --prefix web start
```

Open the studio at **[127.0.0.1:4173](http://127.0.0.1:4173/)** or jump to the [first mug exercise](http://127.0.0.1:4173/lesson/mug/first-draft). Run the build again after editing a lesson or web source, then reload. To choose another port, start with `PORT=4200 npm --prefix web start`. Use the same browser profile, hostname and port to return to the same sketchbook.

- **Work offline.** In **Menu → Offline course**, choose **Download full course** and wait for confirmation. Lessons and references then reopen while disconnected. **Sketchbook → Backup / restore** exports the drawings so you can keep a separate copy or take them to another edition.
- **Exercise the running app.** With Chromium and a matching ChromeDriver installed, run `node web/tests/browser-smoke.mjs` in a second terminal. For a custom port, set `STUDIO_TEST_URL` to the server’s full origin. The smoke test uses its own profile to save and reopen a drawing and visit the downloaded course offline. [Full browser qualification](web/tests/storage/README.md#run-the-full-release-qualification)
- **Host on Vercel.** Import the repository with its root as the project directory and select **Other** as the framework. The checked-in configuration installs the locked dependencies, runs `node web/build.mjs`, publishes `dist/web`, and sets the worker headers and lesson-route rewrites. Give learners a stable HTTPS origin so they can return to their existing work. [Vercel configuration](vercel.json) · [Release and recovery guide](docs/WEB_RELEASE.md)

### Desktop editions

For the native Linux or macOS edition, start from the repository root with Cargo, the pinned Rust 1.100.1 toolchain, Python 3.11+, and npm. Linux needs GPUI’s native build dependencies and a Vulkan-capable graphical session. macOS needs full Xcode with the Metal tools. [Linux build prerequisites](https://zed.dev/docs/development/linux)

Fetch the Rust dependencies and the official Relate 1.5.0 engine for your build machine once. On Linux and macOS, the following commands select the native package for Intel/AMD or ARM64.

```sh
cargo fetch --locked
platform=$(python3 -c 'import platform; print(platform.system().lower() + "-" + {"x86_64":"x64","arm64":"arm64","aarch64":"arm64"}[platform.machine()])')
mkdir -p .studio-state/engine-packages
npm pack "@relate/relate-$platform@1.5.0" --pack-destination .studio-state/engine-packages
engine="$PWD/.studio-state/engine-packages/relate-relate-$platform-1.5.0.tgz"
```

**Linux** — build the installation tree and launch from a desktop terminal.

```sh
python3 packaging/assemble.py --engine "$engine" --output "$PWD/dist/drawing-studio"
./dist/drawing-studio/bin/drawing-studio
```

**macOS** — build the local app bundle and open it.

```sh
python3 packaging/assemble.py --engine "$engine" --output "$PWD/dist/Drawing Studio.app"
open "dist/Drawing Studio.app"
```

The assembler takes a new output path, verifies the engine archive, and bundles the curriculum and embedded engine. Once built, launch the installed app directly. For a development build, set `RELATE_LIB` to the absolute path of the native library and run `cargo run --locked -p drawing-studio`. Use `DLE_CURRICULUM_DIR` to load another local pack. [Development engine setup](crates/library/STORAGE.md#embedded-engine) · [Packaging and installation](packaging/README.md)

## Use the studio

These controls describe the native desktop interface.

| Task | Controls |
| --- | --- |
| Find your way | The studio is one window. The rail at its left edge moves between the **Desk** (where you stopped), **Easel** (lesson and catalog), **Sketchbook** (saved drawings, portfolio and skill evidence) and **Bench** (workshop tools). **Command–1** to **Command–4** on Mac, or **Ctrl–1** to **Ctrl–4** on Linux, show them. **Tab** moves from the rail into the room, and **Esc** goes back one level. A fresh library opens on the mug lesson. On return the Desk shows your place and recent pages. Continue the current exercise or choose the next study after a finish. Open the practice options for a different challenge. |
| Choose a lesson | **L** opens the catalog. Use **↑/↓** to select, **Enter** to start or resume the selection, or **I** for the independent exercise. **G** shows related lessons, **E** opens a distinct worked example when available, and **Backspace** returns to the previous selection. |
| Draw at your own pace | Nothing in a lesson advances on a timer. **←/→** move one step at a time, and each stage of a worked example is a step. On a worked example the footer's main button reads **Next stage** with a Space keycap: **Space** and **Shift–Space** move forward and back through the example's stages and stop at its first and last stage, so they never leave it. The main button has focus after each step change, so **Enter** runs **Next stage**, **Next**, or **Finish lesson** on the last guided step. The Desk offers the independent drawing one, three and seven calendar days after the first finish. **Skip today** leaves later invitations available. **More**, at the footer's left, holds the lesson's other commands. **D** moves to a step's demonstration, where **Space** plays or pauses it. **H** hides or reveals the example. **R** dims the window to the reference, **+/−** zoom it, and **Esc** returns to the prompt. |
| Practise a technique | **F6** opens the technique library at the current demonstration. **F9** opens a one-minute warm-up of lines and ellipses. Rehearse twice in the air, draw on three and leave a beat for your paper mark. Play and pause where playback is enabled, or step through seven counted stills. **Esc** returns to your lesson. |
| Record a study | **S** opens the record form with the next notebook page offered. Save it as offered, type a different page, or select **No notebook page** for a loose sheet. Add a photo of your page if you like. Save with **Ctrl–Enter** on Linux or **Command–Enter** on Mac. **Return to drawing** keeps this step’s draft. Reopen **Record** to finish or explicitly discard it. Saving keeps your place. **View saved page** opens the drawing you just recorded. An interrupted save can be retried with the original drawing ID. |
| Compare and review | **B** opens the sketchbook. Open a sheet to inspect it, or use **Find a page** to search the drawers. Choose **Compare with another drawing** and pick its partner to open the **Light table**. Write what you noticed before revealing the comparison. **Keep this note** attaches the reflection to those studies and their versioned criterion. |
| Follow progress | **Skill evidence** opens the studies and judgments behind a skill. **Practice suggestions** opens a practice idea on the Desk, with a reason, a suggested time and links to the earlier work. **Portfolio** filters by skill or project and lets you order studies into an edition. A known miss stays with the drawing. An uncertain self-check can be revisited with a reader, and earlier answers remain in its history. |
| Print or transfer | **K** exports an exercise card. **Print edition** exports two studies per sheet, with the learner’s captions, grayscale photos or space to attach a drawing. Choose **Open for printing** on the saved document to print it from a browser or save it as PDF. **Backup / restore** transfers the graph, photos, and edition together. |
| Adjust the display | **F2** shows the display controls: type size, reduced motion, and the look (daylight, dim, high contrast, or match the system). **F1** opens the Reading view, an offline transcript with stage headings, image descriptions, and comparison links. **Ctrl–Q** or **Command–Q** quits. |

Press **F6** to look up a drawing technique and **F9** for a one-minute warm-up. **Drawing help** on the Easel or **F5** offers a short paper exercise for a specific drawing problem. The sketchbook can place two saved drawings side by side or overlay them. Each drawing keeps its own crop, even when two entries share a photo. When testing paper screens, give the reader the reader view and use **Facilitator controls** to choose what happens after their first attempt.

The mug lesson’s optional vision coach can review a selected drawing and reference with a locally installed model. The four experimental workshop reviews were evaluated individually on Linux and remain disabled in the example model pack. Model feedback is experimental. For revisions, the app offers a location to inspect when the model and a separate image comparison agree. An authored self-check is always available. [Vision pack setup and evaluation](research/vision/README.md)

For the routes into each learner feature, see the [feature inventory](docs/reviews/2026-12-05-discovery/feature-inventory.md). The [journey audit](docs/reviews/2026-12-05-feature-discovery.md) traces a first drawing through saving, returning and comparing. The [learning journey redesign](docs/reviews/2026-12-05-learning-journey.md) follows those tasks through the updated app.

## Project Desk and the Relate files

Project Desk is the native Linux and macOS app the team uses to build Drawing Studio. Open **Overview** to see what can start, **Milestones** to read what counts as finished, **Issues** to claim work or inspect a blocker, and **Decisions** to find the reasoning behind a change. The desk reads two project stores through the Relate CLI. The learner’s sketchbook has its own database.

[![Project Desk Overview with issue counts, milestone progress and the burndown chart.](docs/screenshots/project-desk-overview.webp)](docs/screenshots/project-desk-overview.webp)

The screenshots use a disposable restore of the December 9 checkpoint. In **Overview**, 16 issues remain and none are ready to claim. Choose **Issues → Waiting** to read the recorded reasons.

### Open Project Desk

Use Rust with Cargo, the native GPUI build dependencies and the Relate 1.6 CLI (`relate`) on your `PATH`. Run these commands from the repository root in a desktop session. For a standalone checkout, they restore the Git checkpoint on first use. On a team, set `DLE_ISSUES` to the coordinator’s existing absolute directory first. Local worktrees share that directory, and remote workers make their claims through the coordinator. [Project Desk build prerequisites](tracker/README.md#run)

```sh
export DLE_ISSUES="${DLE_ISSUES:-$(pwd -P)/.studio-state/issues}"
mkdir -p "$(dirname "$DLE_ISSUES")"
if [ ! -e "$DLE_ISSUES" ]; then
  relate clone project-tracking/implementation-checkpoint.rl "$DLE_ISSUES"
fi
cargo run --locked --manifest-path tracker/Cargo.toml -- --project "$PWD"
```

| Where to look | What it holds |
| --- | --- |
| `$DLE_ISSUES` | The writable issue graph. Project Desk and CLI users see each other’s claims, dependencies and handoff notes on refresh. |
| [Current checkpoint](project-tracking/implementation-checkpoint.rl) · [Original backlog](project-tracking/initial-backlog.rl) | The checkpoint is a restorable snapshot. The coordinator exports it, verifies a fresh restore, then commits it for the next handoff. The original 76-issue backlog is preserved as a fixture. |
| [Decision notes](docs/decisions/ADR/) | Git tracks one Markdown file per architecture decision record (ADR). Project Desk opens the parent directory, `docs/decisions/`, as a Relate Markdown vault. Set `DLE_ADRS` to use another vault. |

### Follow an issue from proposal to handoff

Start in **Milestones** and read the exit test. In **Issues**, draft an issue with its scope, acceptance criteria and milestone. Add prerequisites and publish it. The **Ready** filter finds open work whose prerequisites are all done. Choose **Claim** and enter a branch or work reference. A single Relate write rechecks readiness, sets the owner and claim token, and moves the issue to `in_progress`. If two contributors try to claim it, only one receives the claim.

Choose **Complete** with the integrated work reference and verification evidence, **Release** to return runnable work to the queue, or **Park** to record why work is waiting and what would let it resume. Each action checks the claim token. On refresh, **Overview** records the count of unfinished issues for that UTC day. Adding scope can raise the burndown line. [Project Desk controls](tracker/README.md#working-in-the-app) · [Team handoff procedure](AGENTS.md#working-and-handing-off)

[![The Waiting filter in Project Desk with “Activate the migration at the existing permanent origin” selected.](docs/screenshots/project-desk-issue.webp)](docs/screenshots/project-desk-issue.webp)

### Read the issue graph with Cypher

An `Issue` has a stable `id`, title, scope, acceptance criteria, priority and status. A `Milestone` has an `id`, title and `exit_test`. A `BurndownDay` stores a UTC `day` and the observed `remaining` count. The direction of each issue relationship answers a different question.

| Graph pattern | Question it answers |
| --- | --- |
| `(issue:Issue)-[:IN_MILESTONE]->(m:Milestone)` | Which milestone owns this issue? Each issue has one primary milestone. |
| `(issue:Issue)-[:DEPENDS_ON]->(prerequisite:Issue)` | What must finish before this issue can be claimed? Follow the arrow from the dependent to its prerequisite. |
| `(followup:Issue)-[:DISCOVERED_FROM]->(origin:Issue)` | Which earlier issue led to this follow-up? This records provenance. Only `DEPENDS_ON` affects readiness. |

**What can I pick up?** Run this from the shell where you set `DLE_ISSUES`. An empty result means there is no ready open work in that store.

```sh
relate query --database "$DLE_ISSUES" --read-only --mode table \
  'MATCH (i:Issue)
   WHERE i.status = "open" AND i.claim IS NULL AND NOT EXISTS {
     MATCH (i)-[:DEPENDS_ON]->(p:Issue) WHERE p.status <> "done"
   }
   RETURN i.id AS issue, i.title AS title, i.priority AS priority
   ORDER BY priority, issue LIMIT 10'
```

**What is holding up the browser rollout?** In the checked-in snapshot, `I-opfs-rollout` is waiting on `I-web-deploy`, and `I-opfs-retire` in turn depends on the rollout. This query shows each unfinished prerequisite alongside its dependent.

```sh
relate query --database "$DLE_ISSUES" --read-only --mode table \
  'MATCH (i:Issue)-[:DEPENDS_ON]->(p:Issue)
   WHERE i.status IN ["open", "waiting"] AND p.status <> "done"
   RETURN i.id AS issue, p.id AS prerequisite, p.status AS status
   ORDER BY issue, prerequisite'
```

The [issue-tracker skill](skills/relate-issues/SKILL.md) and [Cypher recipes](skills/relate-issues/references/queries.md) also cover guarded claims, dependency edits and closing work from the CLI.

### Trace an architecture decision

In **Decisions**, select **Use Relate WASM on OPFS as the browser sketchbook**. Its note explains why browser storage changed, records the verification evidence, and links to the earlier IndexedDB decision and the issues delivering the migration. Select a linked issue to open its scope and handoff in **Issues**. [Accepted OPFS decision](docs/decisions/ADR/ADR-browser-opfs-6c5edaa4.md) · [Earlier browser storage decision](docs/decisions/ADR/ADR-browser-library-2a79cc96.md)

[![The Decisions view showing the accepted browser OPFS decision and the evidence and trade-offs behind it.](docs/screenshots/project-desk-decision.webp)](docs/screenshots/project-desk-decision.webp)

Each note’s filename stem is its stable `ADR.name`. The Markdown body holds the reasoning and trade-offs. Frontmatter carries the status and the `issue_ids` that Project Desk looks up in the separate tracker. Links between notes become `REFINES`, `RELATES_TO` or `SUPERSEDES` edges.

New decisions start as `proposed`. Accept or reject a proposal in **Decisions** and record the supporting evidence. The note preserves who decided and when. If a new decision replaces an accepted one, enter the older ADR’s ID when accepting the replacement. Project Desk marks the older note `superseded` and links the new decision to it in the same transaction.

**Which decision covers rollout, and what did it replace?** Open Project Desk once to initialize the vault from the tracked notes. Then run this read-only query against the vault directory.

```sh
relate query --database "${DLE_ADRS:-$PWD/docs/decisions}" \
  --snapshot-format markdown --read-only --mode table \
  'MATCH (d:ADR)-[:SUPERSEDES]->(old:ADR)
   WHERE "I-opfs-rollout" IN d.issue_ids
   RETURN d.name AS decision, d.status AS status, old.name AS replaced'
```

The result pairs the accepted `ADR-browser-opfs-6c5edaa4` with `ADR-browser-library-2a79cc96`. To share a decision, review and commit its `ADR/ADR-*.md` note. Relate rebuilds the local vault indexes from those files. [ADR authoring and verification](skills/relate-adrs/SKILL.md)

## Verify a checkout

```sh
cargo fmt --all -- --check
cargo test --locked --workspace
cargo test --locked --manifest-path tracker/Cargo.toml
cargo test --locked --manifest-path tools/svg-strokes/Cargo.toml
python3 -m unittest packaging/test_assemble.py packaging/test_notices.py
python3 packaging/notices.py --check
```

The pinned toolchain's minimal profile omits rustfmt: run `rustup component add rustfmt` once for the format check. The demonstration converter in `tools/svg-strokes` has its own lockfile, and its tests check that every committed demonstration matches its stroke plan. The Project Desk store tests use the Relate CLI. To exercise the real embedded engine, set `RELATE_LIB` and run `cargo test --locked -p studio-library -- --include-ignored`. After fetching dependencies for each workspace, Cargo also accepts `--offline`.

[CI](.github/workflows/ci.yml) runs these commands, the storage tests against the pinned, digest-checked Relate 1.5.0 engine and CLI, and the storage contract test. Linux x86-64 (Ubuntu 24.04) runs on every pull request; Apple Silicon macOS runs on pushes to `main` and manual runs. A green Linux job means the studio compiles and its headless tests pass on Linux x86-64. The installed Wayland and X11 checks run separately.

The redesigned studio passed installed, offline Linux x86-64 checks on Wayland and X11. Each session saved two studies and reopened their comparison. A separate Wayland run recovered a forced interruption during photo import, retaining the original drawing ID and image. The installed Linux studio has also been exercised with Orca. VoiceOver on an installed Mac and sessions with screen-reader users remain open. [Orca qualification](docs/evidence/review-linux-accessibility.md) [Linux qualification and captures](docs/evidence/linux-studio-qualification.md) On a Mac, `python3 packaging/check_macos.py --check-print` builds a disposable installation, guides the offline tests, and writes a results file. [Mac qualification](packaging/README.md#run-the-mac-qualification) · [Keyboard and screen-reader checks](qa/ACCESSIBILITY.md)

For a repeatable Linux window test, use the Wayland harness with Python 3.11+, xkbcli, Wayland protocol XML, and a shared-memory Vulkan driver. Choose a new frames directory.

```sh
python3 qa/wayland_smoke.py dist/drawing-studio/bin/drawing-studio \
  --icd /usr/lib/chromium/vk_swiftshader_icd.json --frames /tmp/studio-frames \
  right space space right h h r + esc left
```
