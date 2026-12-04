# Graphite stroke prototype: evidence for ADR-lesson-format-2-194173ff

Issue `I-graphite-prototype`, branch `issue/graphite`. Run on 2026-12-03 on one Mac: Apple M4 Max with a 40-core GPU and 64 GB of memory, macOS 26.7.3 (25G342). The build used Rust 1.100.1 with `gpui-pre` 0.3.15, the studio's pinned framework. **Observed** marks what a run, log or capture shows. **Inferred** marks a reading of framework source or a conclusion drawn from what was observed.

Decision note: [ADR-lesson-format-2-194173ff](../decisions/ADR/ADR-lesson-format-2-194173ff.md), `proposed` when this was run and accepted since. Prototype: [`crates/studio/examples/graphite_prototype.rs`](../../crates/studio/examples/graphite_prototype.rs). Runner and summary scripts: [`spikes/graphite/`](../../spikes/graphite/). Raw frame logs and captures are kept on the measuring Mac under `.studio-state/evidence/I-graphite-prototype/`, which is not versioned. Paths below are relative to that folder.

## Answers

1. **Overlapping translucent paths build up tone as graphite does, but only across separate paths.** Observed: k overlapping paths at alpha 0.25 measure 1 − 0.75^k to within 0.003 at every k from 1 to 8. The same k overlaps inside one path stay at 0.25. Each sub-ribbon of each stroke therefore has to be its own path, and finished strokes cannot be merged into one path to save cost.
2. **A ribbon that overlaps itself never darkens, at a sharp fold or at a crossing.** This is the canvas toolkit's non-zero fill working as designed (observed: 0.400 single layer, 0.400 at the overlap). It is right for the fold artefact at a sharp turn. It is wrong for graphite where a stroke crosses itself or reverses over its own track, because a real pencil puts down a second layer there (0.64 for two layers at 0.4). Splitting the stroke into separate paths restores the darker overlap, but at the split it leaves square ends and a faint seam. Filling each triangle as its own path is worse: it shows visible seams and doubles tone inside the stroke.
3. **Does it look like pencil?** At normal viewing distance the hatching patch reads as pencil hatching: tapered lift-offs, broken grey marks, and three values built up by layering. Up close, at 2x device pixels, it reads as a good digital pencil brush, not a scan. The strokes are too even in darkness and spacing, and they have no sheen, smudge or indentation. Without the paper-grain overlay the marks look like soft felt-tip or ink. With it they look like graphite on toothed paper. It is good enough to show how a stroke is made, its speed, taper, direction and order. It is not good enough to serve as a tonal target, which is consistent with the plan's call to redraw plates from real graphite.
4. **Frame rate.** On this Mac, a release build with finished strokes held in cached views held 60 fps for every count tried, up to 2400 strokes. That is 9600 paths, using 3.3 ms of main-thread time per frame. Without view caching the limit is 600 strokes (2400 paths). Rebuilding every path every frame, the limit is 300 strokes.
5. **Budget, stated for this Mac:** **300 strokes of 4 paths each (1200 paths) per demonstration**, with finished strokes kept in cached views. On the M4 Max that costs 0.34 ms of main-thread time per frame against a 16.7 ms frame, so the headroom is about 45x. I chose 300 rather than the 2400 that held here because the slowest supported machine (Linux on Intel and AMD integrated graphics, and older Macs) is unmeasured. Raise it only after those runs. Stroke data is viable on macOS.

## What was built

`graphite_prototype` is a test window, run with `cargo run --locked --offline -p drawing-studio --example graphite_prototype -- [options]`. It is not part of the studio and has no learner-facing entry point. It draws with the wave 4 canvas toolkit (`canvas.rs`: `ribbon_triangles` and `triangle_path`, included by `#[path]` as `canvas_specimen` does), and `canvas.rs` is unchanged.

- **The patch.** A 380 x 230 px hatching patch of `--strokes` strokes in three crossing layers: 55% of strokes over the whole patch, 28% over its left two thirds and 17% over its left third. Layering alone therefore gives three values. Each stroke is 55 to 85 px long, with a slight bow and wobble, a quick press at the start and a lift-off taper.
- **The stroke look.** Each stroke has 4 paths (`--sub`). The core ribbon runs 0.3 to 1.7 px wide at alpha 0.34. Three jittered sub-ribbons run 0 to about 1.1 px wide at alpha 0.12 to 0.2. Each is offset up to 0.85 px from the core, with its own skipping pressure noise and ragged ends. The graphite colour is `#2e2d2b` on paper `#fdfbf4`, both prototype values and not studio tokens.
- **Paper grain.** One image the size of the plate in device pixels, drawn over the strokes. It holds paper-coloured specks whose alpha comes from layered value noise. It lifts graphite out of the "valleys" and is invisible on bare paper. It costs one textured quad per frame.
- **Animation.** While playing, `render` advances a playhead from the clock and calls `window.request_animation_frame()`. A stroke draws progressively with ease-in-out over `--stroke-ms` (default 260 ms), followed by a `--gap-ms` pause (90 ms). Space plays and pauses, and R restarts.
- **Three ways to keep finished strokes** (`--cache`):
  - `none` rebuilds every ribbon and path every frame.
  - `paths` keeps the built paths. GPUI still bins every path into tiles on every frame.
  - `chunks` keeps finished strokes in cached child views of 25 strokes each. A chunk is notified only when a stroke joins it, so on other frames GPUI replays its binned tiles. A just-finished stroke stays in the live layer until its chunk is redrawn, so it never blinks out.
- **Reduced motion** (`--reduced-motion`, which sets `cx.set_reduce_motion(true)`). Nothing moves. Six stills, each with a one-sentence text step, are stepped with the Left and Right keys, and no animation frames are requested.
- **Test scenes:** `--scene tone` for the overlap ladder and `--scene folds` for folds and crossings.

## Tone build-up

Observed. Scene `tone`, full-resolution capture `shots/tone.png`, read by `tools/measure_tone.py` (a pure-Python PNG reader), output `tone-measurement.txt`. Each square is a 64 px ribbon at alpha 0.25. "Effective alpha" is (paper − observed) / (paper − opaque graphite), averaged over the three channels, with paper and opaque graphite read from the same capture.

| k | k separate paths | expected 1 − 0.75^k | k overlaps in one path |
| ---: | ---: | ---: | ---: |
| 1 | 0.252 | 0.250 | 0.252 |
| 2 | 0.441 | 0.438 | 0.252 |
| 3 | 0.580 | 0.578 | 0.252 |
| 4 | 0.685 | 0.684 | 0.252 |
| 5 | 0.763 | 0.763 | 0.252 |
| 6 | 0.821 | 0.822 | 0.252 |
| 7 | 0.865 | 0.867 | 0.252 |
| 8 | 0.899 | 0.900 | 0.252 |

The captured paper (253, 251, 245) and opaque graphite (46, 45, 43) match their sRGB literals to within one level, so the capture shows no colour transform. Blending is ordinary source-over on gamma-encoded values. Inferred from `shaders.metal`: `path_tile_fragment` returns colour × coverage, and coverage is saturated per path. The hatching ladder in the same capture shows the practical result: one, two, three and four crossing directions give four distinct values.

## Folds and crossings

Observed. Scene `folds`, `shots/folds.png`, crops `shots/folds-crop-4x.png`, `shots/folds-crop-back-and-forth.png` and `shots/folds-crop-crossing-1to1.png`, read by `tools/measure_folds.py` (output `folds-measurement.txt`). Every mark is drawn at alpha 0.4.

| Mark | Single layer | Where it overlaps itself | At the fold or crossing |
| --- | ---: | ---: | ---: |
| 1 Hairpin, 16 px, arms 10 px apart, one path | 0.400 | 0.400 | 0.400 |
| 2 Same hairpin, a path per triangle | 0.400 | 0.641 | 0.548 |
| 3 Same hairpin, two paths split at the turn | 0.400 | 0.641 | 0.641 |
| 4 Self-crossing curve, one path | 0.400 | | 0.400 |
| 5 Same curve, two paths | 0.400 | | 0.641 |

- **One path (1, 4, 6, 8, 10)** never darkens where it meets itself. At a sharp fold this hides the inner edge folding back, and the miter limit keeps the tip from spiking. At a crossing and in back-and-forth shading, where passes are closer than the stroke width (6 and 8), it gives a flat tone that a real pencil would not. Real graphite darkens where passes overlap and at the turns.
- **A path per triangle (2)** shows seams along internal triangle edges and doubles the overlap. Never fill a ribbon that way.
- **Separate paths (3, 5, 7, 9, 11)** darken overlaps the way graphite does. At the split the two parts end square, so the outer corner of a turn is lost (3). A faint line also shows where two ends abut (5, visible at 4x geometry). At 1:1 with the full stroke look (10 against 11), the difference at a crossing is slight but visible.
- Inferred consequence for authoring and for the SVG-to-strokes converter: split a stroke into separate strokes wherever it crosses itself or reverses by more than about 150 degrees. Keep gentle curves and sharp corners that do not overlap as one stroke.

## Frame times

### Method

- **Window and display.** A 980 x 720 pt viewport (`Window::viewport_size`) at scale factor 2.0 (`Window::scale_factor`). Each run records `Window::refresh_interval`, the display's bounds and visibility, and per frame whether the window was the key window.
- **Runs.** `spikes/graphite/bench.sh <debug|release> <dir> [--display N]` runs every combination of `--cache none|paths|chunks` with 100, 300, 600, 1200 and 2400 strokes. Debug runs skipped 2400. Each run has three phases:
  - 1 s of warm-up, excluded from the statistics apart from the cold first frame.
  - Animating: the last 24 strokes play at 260 ms per stroke plus a 90 ms gap (about 8.3 s) over the other strokes, already finished. This measures the cost at the end of a demonstration, the worst point.
  - Finished: the finished patch is redrawn every frame for 4 s, as when a learner pauses with a pencil glyph moving or scrubs.
- **Two numbers per frame.**
  - `dt`: the time between the starts of successive frames' `render`. This is the pacing the learner sees.
  - `cpu`: the time from `render` start to the end of the last canvas paint in that frame. It covers ribbon building, GPUI's CPU binning of each path into tiles, and layout.
- **Not measured.** GPU time, and GPUI's scene encoding after paint. A GPU-bound frame would still show as a longer `dt`.
- **Statistics.** Median, 95th percentile (nearest rank) and worst, from `spikes/graphite/summarize.py`.
- **What "steady" means.** In both phases, the 95th percentile `dt` is at most 1.25 refresh intervals and at most 1% of frames take more than 1.5 intervals. This rule was written into the summary script before the first release run, and I did not change it afterwards.

### Release build, Studio Display at 60 Hz (display 0, 2560 x 1440 pt)

Observed: `bench/release-60hz/*.json` and `bench/release-60hz.md`. Load average 14.8 at the start and 8.4 at the end, because other implementers were compiling on the same machine.

| Cache | Strokes | Paths | Animating: p95 / worst / missed | Finished: p95 / worst / missed | CPU median / p95 (finished) | Steady |
| --- | ---: | ---: | --- | --- | --- | --- |
| chunks | 100 | 400 | 16.7 / 19.8 ms / 0 of 499 | 16.7 / 33.0 ms / 2 of 239 | 0.14 / 0.15 ms | yes |
| chunks | 300 | 1200 | 16.7 / 16.8 ms / 0 of 499 | 16.7 / 59.3 ms / 2 of 236 | 0.34 / 0.35 ms | yes |
| chunks | 600 | 2400 | 16.7 / 19.9 ms / 0 of 499 | 16.7 / 16.8 ms / 0 of 241 | 0.67 / 0.70 ms | yes |
| chunks | 1200 | 4800 | 16.7 / 16.8 ms / 0 of 499 | 16.7 / 16.7 ms / 0 of 241 | 1.41 / 1.47 ms | yes |
| chunks | 2400 | 9600 | 16.7 / 19.7 ms / 0 of 499 | 16.7 / 16.8 ms / 0 of 241 | 3.33 / 3.45 ms | yes |
| paths | 100 | 400 | 16.7 / 16.7 ms / 0 of 499 | 16.7 / 20.1 ms / 0 of 241 | 1.46 / 1.53 ms | yes |
| paths | 300 | 1200 | 16.7 / 19.8 ms / 0 of 499 | 16.7 / 16.7 ms / 0 of 241 | 4.07 / 4.30 ms | yes |
| paths | 600 | 2400 | 16.7 / 19.9 ms / 0 of 499 | 16.7 / 16.8 ms / 0 of 241 | 7.96 / 8.38 ms | yes |
| paths | 1200 | 4800 | 27.2 / 35.7 ms / 46 of 354 | 26.7 / 29.5 ms / 16 of 171 | 16.57 / 17.06 ms | no |
| paths | 2400 | 9600 | 48.0 / 51.3 ms / 185 of 185 | 55.6 / 63.5 ms / 81 of 81 | 33.66 / 36.15 ms | no |
| none | 100 | 400 | 16.7 / 16.8 ms / 0 of 499 | 16.7 / 16.7 ms / 0 of 241 | 2.29 / 2.39 ms | yes |
| none | 300 | 1200 | 16.7 / 16.8 ms / 0 of 499 | 16.7 / 30.0 ms / 1 of 239 | 6.60 / 6.94 ms | yes |
| none | 600 | 2400 | 18.3 / 33.4 ms / 12 of 483 | 18.5 / 33.0 ms / 3 of 232 | 13.10 / 14.56 ms | no |
| none | 1200 | 4800 | 34.0 / 49.5 ms / 250 of 250 | 34.7 / 49.5 ms / 119 of 119 | 26.54 / 27.29 ms | no |
| none | 2400 | 9600 | 69.9 / 75.5 ms / 126 of 126 | 81.1 / 82.3 ms / 59 of 59 | 54.86 / 57.37 ms | no |

Median `dt` was 16.67 ms in every steady run.

- **Cost per path.** Release builds bin a path in about 3.4 µs (`paths`: 16.6 ms for 4800 paths). Building its triangles adds about 2.1 µs (`none`).
- **Chunk frames.** In `chunks`, a frame in which a chunk is redrawn because a stroke joined it costs 0.2 to 0.3 ms more than its neighbours. For example, at 300 strokes those frames take 0.62 to 0.65 ms against a 0.34 ms median.
- **Cold first frame.** The first frame of a run builds every finished path once: 14 ms at 300 strokes, 39 ms at 1200 and 77 ms at 2400. That is one visible hitch when a demonstration opens or jumps far on the scrubber, unless the build is spread over frames.

### Release build, built-in ProMotion display (display 1, 1512 x 982 pt, reports 120 Hz)

Observed: `bench/release-120hz/*.json` and `bench/release-120hz.md`. Every run paced at 16.67 ms, including runs using 0.14 ms of CPU, so GPUI delivered 60 fps on this 120 Hz panel. Inferred from `gpui-pre-apple-0.3.15/src/display_link.rs`: the macOS 14+ `CADisplayLink` is created without a preferred frame-rate range. Judged against the 60 Hz pacing actually delivered, the results match the 60 Hz display:

- `chunks` is steady up to 2400 strokes, at 3.3 ms of CPU.
- `paths` is steady up to 600 strokes, at 7.9 ms.
- `none` is steady up to 600 strokes, at 12.9 ms, with two missed frames.
- `paths` at 1200 and `none` at 1200 and above are not steady.

If the framework later paces ProMotion at 120 Hz, the frame budget becomes 8.3 ms. On this Mac, `chunks` would still fit at every count tried, while `paths` would fit only up to about 300 strokes.

### Debug build (`cargo build` without `--release`)

Observed: `bench/debug-60hz/*.json` and `bench/debug.md`, judged at 16.67 ms. The debug runs did not pin a display, and the window opened on whichever screen held the key window, sometimes the 120 Hz panel. Both screens paced at 60 Hz. Load average was 9.4 at the start and 21.4 at the end.

| Cache | 100 strokes | 300 | 600 | 1200 |
| --- | --- | --- | --- | --- |
| chunks: CPU median (finished) | 2.3 ms, steady | 7.9 ms, not steady (4 of 190 frames missed, one 494 ms stall) | 17.8 ms, not steady | 41.0 ms, not steady |
| paths | 21.8 ms, not steady | 67.3 ms | 135.6 ms | 282.3 ms |
| none | 28.9 ms, not steady | 88.5 ms | 179.7 ms | 366.5 ms |

A debug build is 10 to 25 times slower here. Demonstrations will stutter in development builds above about 100 strokes, so judge their smoothness only in release builds.

### A first run that measured the wrong thing

The first release run (`bench/first-run-inactive-throttle/`, load average 37 at its start) paced several of the cheapest runs at exactly 33.3 ms. Observed: those windows were not the key window. Inferred from `gpui-pre-0.3.15/src/platform.rs`: `WindowOptions::inactive_frame_interval` defaults to 33.3 ms, so GPUI caps an inactive window at 30 fps. The prototype now sets it to `None`, so measurements do not depend on focus, and it records per frame whether the window was active. The studio keeps the default. A demonstration in a window that is not focused will therefore play at 30 fps, which is acceptable for a demonstration.

## Captures

All are under `.studio-state/evidence/I-graphite-prototype/shots/` and were opened and checked.

| What | File |
| --- | --- |
| Live animation, fast playback (40 ms strokes): 44, 102, 204, 282 and 300 of 300 strokes | `live-1.png` to `live-5.png`, with `*-small.png` downscales |
| Frozen at 15%, 55% and 90% of the playthrough (45, 165 and 270 strokes) | `frozen-0.15.png`, `frozen-0.55.png`, `frozen-0.9.png` |
| Finished patch with and without paper grain, full resolution, plus 2x crops | `final-grain.png`, `final-no-grain.png`, `final-grain-crop.png`, `final-no-grain-crop.png` |
| Reduced motion: stills 1, 2, 4, 6 and 5, stepped with the arrow keys. The header's frame counter stays at 3 while idle (`reduced-1.png` and `reduced-1-later.png`, 3 s apart) and increases only when a key steps the still. | `reduced-1.png`, `reduced-1-later.png`, `reduced-2.png`, `reduced-4.png`, `reduced-6.png`, `reduced-5.png` |
| Tone ladder | `tone.png` |
| Folds and crossings, with crops | `folds.png`, `folds-crop-4x.png`, `folds-crop-back-and-forth.png`, `folds-crop-crossing-1to1.png` |

All art in these captures is generated by the prototype. None of it is a photograph or a scan.

## Notes for the demonstration player

These are inferred from the prototype.

- **Keep finished strokes in cached views,** in chunks of about 25 strokes. Notify a chunk only from outside the draw: here, a `window.on_next_frame` callback scheduled from `render`. A notify during `render` reaches the view one frame late. Keep the stroke in the live layer until its chunk has redrawn it.
- **Keep each sub-ribbon its own path** (point 1 above). Treat strokes that cross or retrace themselves as separate strokes (point 2).
- **Request frames only while playing.** The finished-phase numbers show that a paused demonstration requesting frames still costs its replay every frame.
- **Spread out or move off the frame** the cold build of every finished stroke when a demonstration opens or the scrubber jumps.
- **Use the grain overlay.** It is a single image and costs nothing measurable.

## Limits

- **One machine, the fastest Apple Silicon** this project will see. The M4 Max's GPU never limited a frame here. A base M1, an Intel Mac or a Linux laptop will have less headroom, by an amount that was not measured.
- **GPU time was not measured directly.** It shows only through `dt`.
- **Other agents were compiling during every run** (load average 8 to 37 on 16 cores). The occasional single 30 to 60 ms frames in otherwise steady runs, such as the worst frame for `chunks` at 300, are consistent with that. CPU figures may be slightly inflated.
- **One patch geometry, one window size, one pencil look.** A real demonstration also draws a pencil glyph, a pressure bar and captions, whose cost was not measured.
- **The look was judged by me from captures, not by an illustrator or a learner.** The grain and jitter values were chosen once by eye and not tuned against the measurements.

## Outstanding

- **Linux with Intel integrated graphics, and Linux with AMD graphics, on X11 and on Wayland.** Neither could be run on this Mac. The issue's acceptance requires both. On each machine, from the workspace root:

  ```sh
  spikes/graphite/bench.sh release /tmp/graphite-release
  STROKES="100 300 600" spikes/graphite/bench.sh debug /tmp/graphite-debug
  python3 spikes/graphite/summarize.py /tmp/graphite-release /tmp/graphite-debug
  cargo run --release --locked --offline -p drawing-studio --example graphite_prototype -- --scene tone
  cargo run --release --locked --offline -p drawing-studio --example graphite_prototype -- --scene folds
  cargo run --release --locked --offline -p drawing-studio --example graphite_prototype -- --freeze 1
  ```

  Then capture the three scenes and compare tone build-up with the table above. The tone result depends on the wgpu shader (`gpui-pre-wgpu`), which this run did not exercise.
- **A slower Mac,** such as a base M1 or M2. This is recommended before raising the 300-stroke budget.
- **An illustrator's view** of whether the stroke look teaches the technique.

## Reproduce on a Mac

```sh
cargo build --release --locked --offline -p drawing-studio --example graphite_prototype
STROKES="100 300 600 1200 2400" spikes/graphite/bench.sh release <dir> --display 0   # 60 Hz display
STROKES="100 300 600 1200 2400" spikes/graphite/bench.sh release <dir> --display 1   # built-in panel
python3 spikes/graphite/summarize.py <dir>                         # add --judge-ms 16.667 for a ProMotion panel paced at 60
target/release/examples/graphite_prototype --reduced-motion        # stills; Left and Right step
```
