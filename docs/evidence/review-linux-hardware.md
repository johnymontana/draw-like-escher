# Linux hardware checks, December 4, 2026

The test host ran Linux 7.2.15 on an AMD Ryzen AI 9 HX 370 with integrated Radeon 890M graphics, Mesa 26.2.5 and the RADV STRIX1 Vulkan driver. Both exercises used local data in a network namespace with no external network access. These measurements contribute to `I-verify-coach-hardware`.

## Optional vision coach

A Qwen3-VL-2B-Instruct Q4_K_M model and Q8_0 projector processed the reference mug and the synthetic rounded-handle case from the repository. The b12930 llama.cpp CPU and Vulkan runners used the same prompt, four CPU threads, 4,096-token context, seed 1, temperature 0 and a 64-token output cap. Each first run began after evicting the two weight files from the file cache. Linux reported zero resident pages for each before both first runs. Each repeat started a new process with both weights in the file cache. Times include model loading, encoding both images and decoding the answer. The capped responses ended mid-sentence. [Benchmark harness and input case](../../research/vision/benchmark.py)

| Backend | First process | Repeat process | Peak RSS, first / repeat |
| --- | ---: | ---: | ---: |
| Four-thread CPU | 51.20 s | 44.42 s | 3,229 / 3,292 MiB |
| Radeon Vulkan | 10.48 s | 9.07 s | 419 / 379 MiB |

A separate verbose run assigned all 29 layers to Vulkan0 on the Radeon 890M. Sampling its distinct DRM clients every 50 ms produced 219 samples. Peak reported VRAM was 2,692 MiB and peak GTT was 371 MiB. These are separate high-water marks on an integrated GPU. The process RSS column above measures a different quantity.

| Artifact | SHA-256 |
| --- | --- |
| CPU release archive | `cdf102b73cbc500e341b62609b9e080e0204d1a266f64095399574a21e4d9e00` |
| Vulkan release archive | `fe4f2a0a61d91572237b27790cd3e76dcc899d2de4e8ac03e3c4433f938a69f0` |
| Model weights | `089d75c52f4b7ffc56ba998ffc50aae89fcafc755f9e7208aacca281dca6c2ae` |
| Multimodal projector | `f9a68fabba69c3b81e153367b2c7521030b0fa8bb0de400c9599c8e6725f9c82` |

**Coach decision.** Keep the model optional. These observations establish latency and memory for one synthetic case. Criterion-level feedback decisions still need the appropriate examples, educator judgments and target-Mac measurements.

## Drawing demonstration playback

The packaged release from `46652be` (executable SHA-256 `2216c7226eb244e0ba7a82a3f1358d52113541daca61c698b6c11a4e32041cfb`) opened the authored source curriculum through `DLE_CURRICULUM_DIR` to exercise motion. On the private Wayland compositor, the operator focused the demonstration, rewound and played it once to its end. The test requested a 980 × 720 content window at scale one. `DLE_DEMO_FRAMES` recorded the interval between render starts and the player’s CPU preparation time. The compositor ran with a nominal 16.67 ms interval and can dispatch callbacks faster than a physical monitor refresh. Other processes were active.

| Recording | Samples | Duration | Frame interval, median / p95 / max | Player CPU, median / p95 | Frames over 16.67 ms |
| --- | ---: | ---: | --- | --- | ---: |
| Mug opening, 16 strokes | 1,713 | 31.49 s | 18.56 / 26.15 / 54.23 ms | 1.41 / 2.28 ms | 1,130 |
| Pressure ramp, 3 strokes | 1,836 | 11.40 s | 5.14 / 10.68 / 16.44 ms | 0.83 / 1.75 ms | 0 |

**Playback decision.** Keep the installed captioned stills. The mug exceeded the nominal frame budget at the median on this run. A slower Mac, Intel graphics, release playback on a hardware-backed X11 desktop, and a representative physical display remain to qualify. [Earlier hardware and software measurements](demonstration-frame-cost.md)
