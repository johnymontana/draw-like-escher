# Browser sketchbook compatibility fixtures

Run `python web/tests/storage/legacy-browser.py --large` from a checkout with full Git history, Chromium and ChromeDriver. The script serves the exact version 1 and version 2 store modules from their release commits on localhost, uses a new browser profile, and compares the records and original bytes against the committed manifests. Set `TMPDIR` to a local disk with space for temporary copies of a 128 MiB photo. Use `--record` only when deliberately reviewing a baseline change. Fixtures are synthetic and stay outside the public build.

| Store operations | Callers and expected behavior |
| --- | --- |
| Draft create, edit, discard, save | The capture form keeps its UUID, unfinished photo, frame and caption after reload. Version 2 compares the edit version. Saving atomically advances the sketchbook revision, adds the original and page, and removes the matching draft. Repeating the identical save is safe. A conflicting payload or stale edit fails. |
| List/get and photo display | Desk, Sketchbook, Light table and workshops use page UUIDs and capture order. Two pages can share original bytes and have independent frames. Comparison and export must return the correct original. |
| Judgment and evidence | A quick save can be checked later. Older judgments stay ordered. Rehearsal permits practice self-checks but does not contribute skill evidence, including when older records omit the practice flag. |
| Settings and progress | Preserve every key and value, ordered editions, linked workshops, guided finishes, resume points, preferences and unknown supplemental JSON. Updates to a shared setting cannot overwrite a concurrent change unnoticed. |
| Exchange | Export pins a consistent collection of pages, settings and media. The released interface requires drafts to be resolved separately. An inspected restore becomes stale after another write. Failed validation or quota exhaustion must preserve prior work. |
| Legacy schema | v1 has pages, originals, settings and drafts. v2 adds state/revision and draft edit versions. An empty database and absent database are distinct. Orphaned, corrupt or unknown data requires recovery. |

Manifest entries hash ordered key–value pairs, including each Blob's MIME type, length and SHA-256. The mixed book includes 300 drawings, explicit and legacy rehearsal forms, two frames on one stored original, a photo owned only by a draft, judgment history and non-default settings. The large draft uses the maximum supported byte length, without committing a 128 MiB test image to Git.

The active catalog selects a generation and revision. Each page retains its full logical payload and uses native Attempt, Judgment, ExerciseVersion, CriterionVersion, Skill, Project and Media relationships. Internal attempt and exercise/criterion identities are generation-scoped; the observable UUID and authored identifiers remain in the payload. Browser settings and drafts retain versioned JSON including unrecognized keys. Original bytes are referenced by digest. A receipt binds a stable operation ID to its command digest. Run `python web/tests/storage/schema-browser.py` for the native contract in a real persistent WASM worker and checks of retries, stale revisions, rejected writes and schema-version recovery.

Run `python web/tests/storage/scale-browser.py` on Linux after building the web bundle for the frozen 300-page and photo-heavy timing suite. The benchmark compares fresh copies of the same legacy library, holds the actual engine download to test the public first lesson, and verifies a near-limit photo by digest. [Runner, results and reproduction](../../../docs/evidence/browser-storage-performance.md)


Run `python web/tests/storage/rescue-browser.py` after `node web/build.mjs` to rehearse recovery with Chromium. The suite creates two disposable localhost origins and a fresh browser profile. Set `STUDIO_TEST_PROFILE_ROOT` to a writable directory on a disk with room for the course cache.

In **Sketchbook recovery**, a previous browser copy can export completed drawings to a portable `.studio.json` file and unfinished drawings to a separate `.studio-drafts.json` file. On the receiving origin, restore completed work first using **Backup / restore**. Then select the drafts file in **Sketchbook recovery**, review its drawing and photo counts, and confirm. Return to the original lesson and exercise to resume the draft with its existing photo and frame. If the active selector is damaged, choose a previously published Relate revision to export its completed drawings. The recovery screen identifies previous IndexedDB data separately because it cannot contain later Relate saves.

## Run the full release qualification

Use Linux, Node 22 or newer, the repository's pinned Rust toolchain, Python 3, the packaged Relate 1.5.0 native library and CLI, and a Git checkout containing the two released web adapter commits. Set `RELATE_LIB` to the absolute native library filename and put that release's `relate` on `PATH`. The browser runs need Chromium and ChromeDriver, Firefox and geckodriver, OpenSSL, `cjpeg`, and Python GI with GTK 3 and WebKitGTK 4.1. On a headless machine install `xvfb-run` and `xauth`. The Ubuntu dependency installation and checksum verification appear in the [web workflow](../../../.github/workflows/web.yml).

```sh
npm ci --prefix web --ignore-scripts --no-audit --no-fund
python3 web/tests/storage/qualify.py
```

The runner builds the candidate once, starts its own localhost server with the production headers, then exercises five groups. Use `--group migration`, `journeys`, `exchange`, `browsers`, or `benchmark` to repeat an individual group. `STUDIO_TEST_PROFILE_ROOT` can point to a disk-backed directory with several GiB free. Override browser binaries with `CHROME_BIN`, `CHROMEDRIVER`, `FIREFOX_BIN` or `GECKODRIVER`.

| Group | Evidence |
| --- | --- |
| Migration | Released v1/v2 artifacts, HTTPS release cutover and pause, same-origin upgrades and fences, original bytes and draft recovery, interrupted copy/restore, low space, worker and media faults |
| Journeys | Real learner controls and the populated sketchbook, private routes, worker ownership, multi-tab contention, coherent exports, offline upgrades, corrupt public assets and storage unavailability |
| Exchange | Native 1.5.0 contracts and embedded suites, release ZIP to browser, revised browser records to desktop, native re-export back to browser |
| Browsers | Chromium and Firefox in ordinary and private profiles, plus the Linux WebKitGTK course, printing and recovery path |
| Benchmark | Same-runner released and candidate timing for 300-page and photo-heavy books, frozen interactive budgets and the first lesson while WASM is delayed |

`.studio-state/web-qualification/qualification.json` records the released and candidate IDs, OS, engine version, WASM hash, browser versions, group check results and timings. The benchmark writes `benchmark.json`. CI uploads these summaries from each independently failing job. Temporary profiles and synthetic archives are removed when the runner exits. Actual desktop Safari and physical-device observations remain in their linked field-qualification issue.
