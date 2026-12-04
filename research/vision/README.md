# Local mug review benchmark

The first image is the studio mug. The second is either an original pencil diagram with a rounded opening, or a tight crop that hides the handle. Their SVG sources are included. These project-authored fixtures may be distributed with the studio. Only these fixtures are used in the benchmark.

The prototype candidate is SmolVLM2-2.2B-Instruct with a matching GGUF language model and projector and a locally built llama-mtmd-cli. The original model card lists Apache 2.0. Record the exact converter, quantization, revisions and licenses of the actual artifacts. The runtime supports separate image projection. [Model card](https://huggingface.co/HuggingFaceTB/SmolVLM2-2.2B-Instruct) · [llama.cpp multimodal documentation](https://github.com/ggml-org/llama.cpp/blob/master/tools/mtmd/README.md)

On each target laptop, install the candidate files, disconnect the machine, start from a fresh login and record how the cache was prepared. Use Python 3.11 or newer. The command writes per-request output, logs, exit status, elapsed seconds, peak process RSS, image dimensions, actual invocation and artifact hashes to a new directory. Record available RAM and backend, including Metal or Vulkan device memory separately when observable.

```sh
python3 research/vision/benchmark.py --runner /path/to/llama-mtmd-cli \
  --model /path/to/model.gguf --projector /path/to/mmproj.gguf \
  --license /path/to/model-license --revision 'model revision, converter revision, quantization' \
  --host-description 'laptop, OS, CPU, GPU, RAM and backend' --offline-confirmed \
  --output /tmp/mug-vision-run
```

Each case starts a new process twice. The first request includes launch and model load. Repetition measures a process restart with warmed filesystem caches. Artifact hashing runs after the timed requests. For a cold-cache result begin with uncached weights, record that condition, and use the first rounded-case run. Elapsed time measures availability of the complete answer. Mark it usable only after an educator locates the cited feature, can perform the proposed pencil experiment and can tell how to check it. Record the three judgments, any invented feature and whether the cropped case requested a better view. A zero exit code alone does not qualify feedback.

Keep the authored mug self-check available when the pack is missing, the runner fails, the result cannot be verified or the user prefers to work on paper. Enable model feedback only for a criterion that passes review. The Linux and Mac measurements and educator judgment belong on I-coach-benchmark.

## Linux qualification run

The recorded Linux run uses llama.cpp b12930 on a Ryzen AI 9 HX 370 with 23 GiB RAM in a private network namespace. Both model files had zero resident pages immediately before the first request. With the two images passed in one comma-separated argument, end-to-end runs took 17–18 seconds and peaked near 3.9 GiB process RSS. For the rounded example, the model said the opening was visible. For the crop without a visible handle, it still described the handle. Neither response gave the learner a usable pencil experiment. Keep the authored mug check enabled for this model. The artifact identities, actual answers, cache observations and settings are in [the measured result](linux-smolvlm2.json). Mac and educator qualification remain open.

A second run used Qwen’s Qwen3-VL-2B-Instruct GGUF. Its rounded-case response mentioned curvature. On the incomplete drawing it described a handle that the fixture omits. The studio checks low-contrast or edge-only pictures before launching inference and offers a wider crop. The model remains experimental. [Qwen Linux measurements and responses](linux-qwen3.json) · [Official model artifacts](https://huggingface.co/Qwen/Qwen3-VL-2B-Instruct-GGUF/tree/52d6c8ffea26cc873ac5ad116f8631268d7eb503)

For a developer pilot, put the pinned Q4_K_M language file, Q8_0 projector and [vision-pack.json](packs/qwen3-vl-2b/vision-pack.json) together. The studio verifies both SHA-256 hashes before launching. Set `DLE_VISION_RUNNER` to the absolute path to a locally installed llama-mtmd-cli b12930 and choose the manifest in the review window. The desktop app also recognizes `DLE_VISION_PACK` as a default manifest path. Keep the runner with its release libraries. Core lessons and authored reviews run with none of these development files.

## Comparing two revisions

The revision window takes an earlier drawing and a later drawing of the same skill. Neither photograph is a subject reference. In a disconnected Linux check, Qwen correctly described the angular later opening when the learner reflection named its two corners. Repeating the test with a neutral reflection reversed the description of the two edges. Free-form revision feedback was therefore removed from the worker.

The experimental model can now choose a region of the page. The worker separately measures coarse luminance changes across a three-by-three grid. It offers a localized paper test only for similarly framed images with substantial overlapping marks, a concentrated change, and agreement on the region. The suggestion asks the learner to check whether framing or lighting explains the difference. For disagreement, a duplicate image, a poor crop or a paper-only page, use the authored comparison. These development fixtures support testing the control flow. They have no independent educator rating.

With the neutral reflection, the final Qwen region selector and pixel check both located a change in the upper-right cell of the rounded/located pair. A deliberately wrong cell and identical images both fell back to paper comparison in the regression suite. An adjacent cell is eligible only when it independently contains a substantial share of the measured changes. No unrestricted model prose is shown for revisions.

## Workshop review decisions, December 4

The pinned Qwen CPU worker ran 12 times in a private Linux network namespace. For each criterion it received an authored example with its matching reference, a drawing alone with a stated stylistic choice, and the same glare-obscured fixture. The input plates are development material. The worker accepts a grid cell, a style response, or an abstention. A proposed cell must also contain measurable tonal variation before the studio offers the authored paper test. A tonal difference alone cannot identify an outline, a route or a specimen feature. [Inputs, instructions, locations and elapsed times](workshop-linux.json)

| Criterion | Authored example | Stated style | Glare | Release decision |
| --- | --- | --- | --- | --- |
| Escher shared contour | Asked for a clearer view | Asked for a clearer view | Asked for a clearer view | Hold. No example produced a usable location. |
| Screen first action | Upper left | Lower left, despite the request for equal weight | Asked for a clearer view | Hold. The worker failed to respect the deliberate hierarchy. |
| Map route legibility | Upper right | Asked for a clearer view | Asked for a clearer view | Hold. The positive location still requires an independent reader to verify the route fork. |
| Nature field evidence | Asked for a clearer view | Asked for a clearer view | Upper left | Hold. The field rubric pointed at a glare-obscured region. |

The runs took 24.2–144.3 seconds each including model loading. Four returned a localized paper check and eight requested a clearer view. The synthetic session measured elapsed time per drawing. The previous mug benchmark separately measured memory on this Linux host. No new Mac time, workshop memory measurement, independent feature rating or change in learner drawing was obtained. Each of the four release switches stays off in the bundled example manifest. The tests exercise the authored review when the switch is off, the JPEG path with no reference, explicitly accepted style, and uniform images.

A developer can reproduce the trial by adding a `workshop_criteria` list with the four keys in the JSON results to a copy of the pinned manifest. Point `DLE_COACH_TEST_PACK` and `DLE_VISION_RUNNER` to the local files, set `DLE_WORKSHOP_REPORT` to a fresh output path, then run `cargo test --locked --offline --release -p studio-coach measure_workshop_reviews_on_development_plates -- --ignored --nocapture` with networking disabled. The coach-case follow-up requires permissioned held-out drawings, independent local feature ratings, and a comparison against the same authored paper check. The hardware follow-up covers target laptops and memory.

The separate mug smoke reran on the same pinned offline worker in 57.9 seconds. It described the opening as circular and gave an outer-to-inner measuring instruction. The authored exercise measures the enclosed negative space at its widest span. Keep the authored mug review as the release path. Earlier checks with a missing handle and a neutral revision prompt also remain relevant to that decision.

The installed 35-unit core was also opened four times in a network-isolated Wayland session with the model and runner unset. Pressing **C** from the tile, hierarchy, legend and specimen lessons showed their respective authored tests: trace four shared contours, cover the interface words, trace the pocket-map fork, and compare two equal specimen spans. Each prompt appeared before any request to select a file or install a model.
