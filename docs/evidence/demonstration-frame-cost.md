# Demonstration frame cost in the studio (2026-12-04)

Issue `I-demo-format-gaps`, branch `issue/verify-demos`. This measures the demonstration player in the studio itself. The [graphite prototype](graphite-prototype.md) measured a test window, and its numbers set the 300-stroke budget in [ADR-lesson-format-2](../decisions/ADR/ADR-lesson-format-2-194173ff.md).

**Machine.** One Mac: Apple M4 Max with a 40-core GPU and 64 GB of memory, macOS 26.7.3 (25G342). This is the same machine as the prototype and the fastest this project will see. The build was a release build of `drawing-studio` from `studio-redesign@bc06123` with Rust 1.100.1 and `gpui-pre` 0.3.15. The window had 980 x 720 pt of content at scale factor 2.0, and the display reported a 16.67 ms refresh. Other agents were building and driving their own studio windows on the same Mac throughout.

**Not measured.** Linux (Intel and AMD graphics, on X11 and on Wayland) and a slower Mac, such as a base M1 or M2, could not be run here. These numbers say nothing about them.

## Method

- Each run used a fresh disposable library and `DLE_DEMO_FRAMES=<file>`. Navigation and Play went through accessibility actions. The demonstration then played once at full speed, to the end.
- `dt` is the time between the starts of successive frames, which is the pacing the learner sees. `demo cpu` is the time from the start of the player's render to the end of its last canvas paint.
- **The other columns were not cached.** The lesson text, the reference art, the rail, the breadcrumb and the clock are not cached views in the studio. While a demonstration plays, its animation frame marks every ancestor view dirty, so the whole window re-renders on every frame. The player caches only its own finished strokes, in chunks, and its backdrop. These numbers are therefore the uncached case, which is the worse one. As a bound on the whole frame, the process's total CPU time over a run (`ps`, all threads) was divided by the frames drawn.
- **Key window.** GPUI caps a window that is not key at 30 fps. Other agents kept bringing their own windows forward. Every 100 ms a sampler checked which app was frontmost and brought this window back through accessibility when needed. The "keyed" figures leave out every frame from 0.15 s before to 0.9 s after a sample that found the window not frontmost. Every frame slower than 20 ms outside the keyed set ran at exactly 33.3 ms, the inactive-window cap, or was the 48 ms frame that starts such a run.

## Results

| Demonstration | Strokes (+ backdrop) | Paths drawn | Frames keyed / all | Keyed dt median / p95 / worst | Keyed frames over 20 ms | Demo CPU median / p95 | Whole process CPU per frame |
| --- | ---: | ---: | ---: | --- | ---: | --- | ---: |
| Fixture `hatching`, 300 strokes, the budget's maximum | 300 | 1200 | 2698 / 2698 | 16.67 / 16.75 / 17.22 ms | 0 | 0.48 / 0.82 ms | 2.08 ms |
| Fixture `looking` (backdrop, highlights, captions, gaze off) | 6 (+10) | 64 | 441 / 502 | 16.67 / 16.77 / 17.09 ms | 0 | 0.30 / 0.44 ms | 1.08 ms |
| Marks `ramp` | 3 | 12 | 509 / 662 | 16.67 / 16.72 / 16.86 ms | 0 | 0.31 / 0.60 ms | 1.13 ms |
| Marks `taper` | 5 | 20 | 198 / 531 | 16.66 / 16.87 / 17.32 ms | 0 | 0.41 / 1.31 ms | 1.60 ms |
| Marks `hatching` | 28 | 112 | 432 / 823 | 16.67 / 16.75 / 16.88 ms | 0 | 0.37 / 0.59 ms | 1.48 ms |
| Mug `opening-gaze` | 16 (+5) | 84 | 1164 / 1796 | 16.66 / 16.74 / 17.03 ms | 0 | 0.35 / 0.67 ms | 1.35 ms |
| Ellipses `ellipse` | 16 | 64 | 1261 / 1261 | 16.67 / 16.74 / 16.90 ms | 0 | 0.40 / 0.72 ms | 1.35 ms |
| Edges `lost-found` | 149 | 596 | 1368 / 3594 | 16.67 / 16.74 / 96.51 ms | 2 | 0.47 / 0.65 ms | 1.81 ms |

- **Every demonstration held 60 fps while its window was key.** That includes the 300-stroke fixture, which played its whole 45 s with no focus loss and no frame over 17.3 ms.
- **The one long frame.** The edges run had a single 96.5 ms frame, followed by one 20.2 ms frame. It came 27.7 s into play, 0.9 s after the window had lost focus. The player's own work in that frame took 0.4 ms. Inferred: the time went to the window becoming key again, not to drawing strokes. No other run showed it.
- **Backdrop marks use the path budget as strokes do.** The paths drawn count 4 per backdrop mark: 64 for the looking fixture's 6 strokes and 10 backdrop marks, and 84 for the mug's 16 strokes and 5 backdrop marks.
- **Budget headroom.** The whole process, with the uncached columns, all threads and the running studio clock where a step has one, used 1.1 to 2.1 ms of CPU per frame against a 16.7 ms frame.

## Decision on caching the other columns

On this Mac the lesson view does not need its other columns cached while a demonstration plays. The uncached whole-window cost stays at or below about an eighth of the frame. This leaves the scope item "the ancestor lesson view re-renders every frame" as it is. Revisit it if the Linux or slower-Mac runs miss frames. Caching the step text and reference art in their own views is then the first change to try.

## Outstanding

- Linux on Intel and on AMD graphics, on X11 and on Wayland, with the same demonstrations.
- A slower Mac.
- A run with no other agents active, so that every frame is keyed.

## Reproduce

Raw frame logs, front-state samples, captures and the scripts (`tools/frames.sh`, `tools/keyed.py`) are kept on the measuring Mac under `.studio-state/evidence/I-demo-format-gaps/verify-wave-13/`, which is not versioned. To measure on another machine, build with `cargo build --release --locked --offline -p drawing-studio`. Run the studio with `DLE_DEMO_FRAMES=/absolute/path.json` and a disposable `DLE_STUDIO_DATA_DIR`. Keep its window key, play one demonstration to the end, and summarise the `dt` and `cpu` fields of the written file.

## Linux demonstration exit, December 4, 2026

The integrated Linux release at `14427d4` was built with Cargo's locked release profile, assembled as the core package, then opened in a private Wayland session with an isolated sketchbook. Its original lesson declarations offered captioned stills. The display controls switched Marks to left-handed drawing and reduced motion. The next still and smudge guidance both changed direction, and the disposable presentation file retained both preferences. The format 1 strip fixture also loaded through the studio's pack loader with its original five steps.

For the playback trial, a disposable copy of that same installed curriculum restored the authored motion setting on the Marks pressure ramp and Mug handle-opening recording. The installed binary, images and recordings were identical in the two runs. In each lesson the operator focused the demonstration, returned to the start, played and paused it, stepped a stroke, scrubbed a twentieth of the recording, then lowered and restored speed.

| Native Wayland software playback | Samples | Played interval | Median / p95 interval | Maximum interval | Median / p95 CPU preparation |
| --- | ---: | ---: | ---: | ---: | ---: |
| Marks pressure ramp, 3 strokes | 152 | 4.60 s | 29.73 / 41.80 ms | 69.12 ms | 1.17 / 1.70 ms |
| Mug opening gaze, 16 strokes | 49 | 4.52 s | 96.41 / 123.11 ms | 147.42 ms | 1.60 / 3.26 ms |

The process used Chromium’s SwiftShader Vulkan ICD, a 1140 × 960 scale-one surface and the test compositor's 16.67 ms nominal interval. Other work was running on the host. The log came from `DLE_DEMO_FRAMES`. Percentiles use the nearest-rank sample. Software pacing missed the 16.7 ms target in both recordings. The installed Linux profiles keep the captioned-storyboard default. The M4 Max measurements above remain the hardware baseline. Intel and AMD GPU runs and a slower Mac remain qualification work before any change to that default.

The later Radeon 890M Wayland run played the mug and pressure ramp to completion and retained the captioned-stills default. [Linux hardware measurements](review-linux-hardware.md)
