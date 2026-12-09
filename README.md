# Drawing Studio

Drawing Studio teaches pencil drawing on paper. Gather the drawing kit the studio lists before the first lesson, with pencils from 2H to 6B, then start with a mug. Save a notebook page or a photograph, and compare your next attempt with the first. The native Rust app uses GPUI for the interface and embedded Relate for the sketchbook. Lessons, progress, printing, and backups work offline.

The full catalog has 38 units. The 35-unit core includes fifteen foundations, sixteen workshop lessons and four independent projects. The full studio also includes the line-weight warm-up, the side-lit reference study and the atlas capstone. Each workshop leads to an independent project in Escher-inspired tiling, interface sketching, hand-drawn cartography, or nature journaling. The final project combines a route, a field observation, a repeating edge, and a paper interface into a foldable atlas. [Project plan](PROJECT_PLAN.md)

## Browser edition

The web studio and desktop programs use the same authored course. Open an exercise from its URL, record on paper or add a photo, then resume from the Desk. **Menu → Offline course → Download full course** installs the lessons and references for disconnected study after the first visit. Sketchbooks belong to the browser profile and site address. Use **Sketchbook → Backup / restore** to move a logical `.studio.json` archive between the web, Linux and macOS editions.

From the repository root, Node.js 22 or newer can build and serve the web application.

```sh
npm ci --prefix web --ignore-scripts
npm --prefix web run build
npm --prefix web start
```

Open `http://127.0.0.1:4173`. Run `npm --prefix web test` after building. The browser smoke test uses Chromium and ChromeDriver against the running server. [Web milestone plan](docs/WEB_STUDIO_PLAN.md) · [Deployment and parity checks](docs/WEB_RELEASE.md)

## Build and launch

Start from the repository root with Cargo, the pinned Rust 1.100.1 toolchain, Python 3.11+, and npm. Linux needs GPUI’s native build dependencies and a Vulkan-capable graphical session. macOS needs full Xcode with the Metal tools. [Linux build prerequisites](https://zed.dev/docs/development/linux)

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

Project Desk is the separate Rust/GPUI app for issues, milestones, dependencies, the burndown chart, and architecture decisions. Install the Relate 1.6 CLI and put `relate` on your path. On a fresh standalone checkout, restore the current issue checkpoint before opening the tracker.

```sh
export DLE_ISSUES="$PWD/.studio-state/issues"
mkdir -p "$PWD/.studio-state"
if [ ! -e "$DLE_ISSUES" ]; then
  relate clone project-tracking/implementation-checkpoint.rl "$DLE_ISSUES"
fi
cargo run --locked --manifest-path tracker/Cargo.toml -- --project "$PWD"
```

Git carries the [current tracker checkpoint](project-tracking/implementation-checkpoint.rl), the [original backlog](project-tracking/initial-backlog.rl), and the [Markdown ADRs](docs/decisions/ADR/). A team shares one live issue directory on the coordinator’s host. The drawing app keeps the learner’s sketchbook in the platform’s per-user data directory. [Team workflow and checkpoint updates](AGENTS.md) · [Project Desk guide](tracker/README.md)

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
