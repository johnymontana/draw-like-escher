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
