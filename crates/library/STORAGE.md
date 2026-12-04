# Learner library contract

One storage worker serializes learner writes in a platform data directory. Its graph and media folder travel together. Only the worker holds a writable connection. It passes owned values to the UI. A directory used for development issues or decisions must never be supplied as a learner library.

| Record | Stable key | Historical data |
| --- | --- | --- |
| ExerciseVersion | `lesson_id/version/exercise_id` | Step or transfer ID from the installed lesson, and its positive integer version |
| CriterionVersion | `lesson_id/version/criterion_id` | The exact criterion prompt and skill used at capture |
| Skill, Project | Stable curriculum slug in each namespace | A project brief links to each required skill with USES |
| Attempt | UUID minted when the learner starts recording the drawing | Capture time in Unix milliseconds, guided/independent mode, caption, optional notebook/page text, canonical input for retries |
| Judgment | Attempt UUID, one judgment per saved drawing | Source (self-review, reader-test, geometric-check), outcome (observed, uncertain, unreviewed), and learner observation. A quick save records an unreviewed self-review with the learner's note; a later review may answer it once |
| Media | Lowercase SHA-256 of the imported bytes | Library-relative path shared by attempts using the same file |

Slugs follow the [lesson contract](../../content/schema/README.md). The slash delimiter is outside the slug alphabet. A drawing and a resume point keep the lesson version they were saved under. No migration rewrites it. Saved work is matched to a later lesson version by lesson, exercise and check identity, as the lesson contract's [saved work rule](../../content/schema/README.md#saved-work-across-versions) states. In the graph, two CriterionVersion nodes are the same check when their lesson, criterion ID, skill and prompt are equal. The lesson comes from the ExerciseVersion each drawing TRIED. A new drawing always gets a new attempt UUID. An uncertain check is preserved. Skill evidence follows the attempt's HAS_EVIDENCE edge through a dated judgment and the versioned criterion to the assessed skill. Caption and page are free text and may be used with or without an image.

## Worker commands

- **SaveAttempt.** Before opening a transaction, validate input and finish any media import. In one explicit transaction, run `find_attempt`. If the UUID already exists, compare its canonical input to the incoming input. An identical replay returns the original UUID. A mismatched replay returns a conflict. Otherwise execute `exercise`, `create_attempt`, and the optional `attach_project` and `attach_media`. Require one matching result per write. Roll back on an empty result, conflict, or engine error. A successful commit is the first point where the UI may mark an attempt saved. Retries reuse the original timestamp, UUID and media digest.
- **NextPage.** Read the page reference of the latest saved drawing with `last_page` and offer the same reference with its last number increased by one, or `1` for a sketchbook without a numbered page. The record form pre-fills it, so a second save needs only the save key.
- **ReviewJudgment.** Answer an unreviewed judgment once with an observed or uncertain outcome. Refuse while the same drawing has a pending save. `review_judgment` matches the attempt, its unchanged canonical input and the unreviewed judgment, then updates the judgment's source, outcome and observation and the attempt's canonical input in one statement. The Judgment node and its HAS_EVIDENCE and AGAINST edges stay as saved. A later retry of the original input is therefore a conflict.
- **RegisterProjectSkill.** Use `project_skill` for the authored brief, even before the learner has attempted it. A drawing's project membership and the brief's required skills are independent.
- **PriorStudies.** Follow the project, skill, criterion and judgment graph with `prior_studies`. It returns the page, criterion, and source for an observed study outside the selected project. Reserve uncertain and unreviewed entries for the learner's full history.
- **History.** Read attempts with their pinned exercise version, judgment, optional project, and optional image reference. Historical reads require no installed lesson or original photo.
- **KeepReview and LinkReviewRevision.** A kept review is ABOUT the CriterionVersion that its drawing was judged against. A later drawing answers it with FOLLOWED_BY when it was judged by the same check, under that version or a later one. A reworded check, or a check from another lesson with the same ID, does not answer it.

## Derived thumbnails

The original image is the record. Each imported image also gets a derived preview at `media/thumbnails/<digest>.jpg`, where `<digest>` is the original's SHA-256. A preview keeps the original's pixel aspect ratio and is at most 640 px on its longest side. A smaller original keeps its size. Transparency is laid on white, a grayscale original gives a grayscale preview, and the preview is a JPEG at quality 85 for both JPEG and PNG originals. No EXIF orientation is applied, which matches how the studio shows the original.

- **At import.** SaveAttempt makes the preview from the image it has already decoded, after the original is published. Failing to write a preview never fails an import or a save.
- **On request.** `Library::thumbnail_path` returns the cached preview's path. If the file is missing, it first rebuilds the preview from the original. These requests run on a separate thumbnail thread, so a wall of previews never holds up a save. An original that cannot be found or decoded gives an error, and the caller shows the original or a placeholder instead.
- **On open.** Reconciliation removes interrupted preview writes (`.thumb-XXXXXX`) and previews whose original no longer exists, such as one left by an import that crashed before its graph commit. It leaves other files alone. A failed cleanup does not block opening.
- **Backup and restore.** A backup contains only the graph and the originals, so it never includes previews. Restore therefore leaves `media/thumbnails` absent, and each preview is rebuilt the first time it is requested. Deleting the folder is always safe.

The files under [queries](queries/) contain parameterized openCypher. The worker initializes the uniqueness constraints once on open. The contract test exercises these files with a disposable on-disk Relate store and distinct sessions for reopen. Run `python3 crates/library/tests/test_contract.py` with the Relate CLI on PATH.

## Embedded engine

The Rust worker opens the native Relate engine in-process over its version 2 ABI. A Linux bundle places `librelate_ffi.so` beside the executable. A macOS bundle places `librelate_ffi.dylib` under `Contents/Frameworks`. In a development checkout, set `RELATE_LIB` to the absolute path of the matching official library. The `@relate/relate-linux-x64` and `@relate/relate-darwin-arm64` platform packages ship it, as do the other platform variants. The Rust process loads the binary directly. See the [Relate ABI](https://relatedb.ai/docs/reference/api/c/).

Run `cargo test -p studio-library --test embedded -- --ignored` to verify two concurrent submissions, restart, duplicate/conflicting retries, a failed transaction, page numbering and a later review of an unreviewed judgment against the packaged engine. This test uses a disposable library and the Relate CLI to independently inspect the graph after the worker releases its writer. `cargo test -p studio-library --test lesson_versions -- --ignored` saves a drawing and a resume point under version 1 of a lesson, reopens the library and adds version 2 work. It checks that both read back unchanged and stay pinned, that a kept review follows the same check across versions, and that a reworded check does not.

For a Linux x86-64 development host, these commands download the official prebuilt engine once and run the embedded tests. The installed CLI is a separate executable. The test uses it only for independent inspection. Run from the project root.

```sh
engine_dir="$PWD/.studio-state/relate-ffi-linux-x64"
mkdir -p "$engine_dir"
npm pack @relate/relate-linux-x64@1.5.0 --pack-destination "$engine_dir"
tar -xzf "$engine_dir/relate-relate-linux-x64-1.5.0.tgz" -C "$engine_dir"
export RELATE_LIB="$(find "$engine_dir/package" -name librelate_ffi.so -type f -print -quit)"
test -f "$RELATE_LIB" && cargo test -p studio-library --test embedded -- --ignored
```

Use the matching platform suffix on ARM Linux or macOS (`linux-arm64`, `darwin-arm64`, or `darwin-x64`). Select `librelate_ffi.dylib` on macOS. Installed application bundles should include that platform’s library at the location above so a learner can start offline without npm.

Run `cargo test -p studio-library --test thumbnails -- --ignored` to import 300 synthetic pages into a disposable library. It checks that each page has a true-ratio preview, that deleted previews are rebuilt after reopening, and that a backup omits the previews and the restored library rebuilds them.

## Portable sketchbooks

Open **Backup / restore** from the sketchbook or portfolio. Enter a new ZIP filename to export. To restore, choose that ZIP and a new or empty folder on a writable volume. After verification, **Open restored library** switches the studio to that folder and remembers it for later launches. **Use original library on next launch** selects the platform’s original library. Keep the complete restored folder together when moving it again.

A backup closes the embedded graph briefly while the worker retains its directory lease. The ZIP contains the full Relate store and every referenced original image. It omits the [derived thumbnails](#derived-thumbnails), which the restored library rebuilds on request. Its manifest records the archive and learner schema versions, lesson versions, study count, file sizes and SHA-256 checksums. Finish any pending drawing before export. Restore first verifies the sizes, hashes and graph inventory in a private sibling folder. It checks that the engine can open it for writing, then publishes it with a rename.

The bundled Linux-origin fixture contains two original synthetic mug records, a paper page, a small gray image, a reader note and an ordered edition. It lives at `packaging/fixtures/linux-1.5-sketchbook.zip`. Run `cargo test -p studio-library --test release_fixture -- --ignored` with the host’s native Relate library to qualify it on a second operating system. Set `DLE_STUDIO_DATA_DIR` to an absolute directory for an isolated test library and startup preference.
