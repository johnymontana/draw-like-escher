# Learner library contract

One storage worker serializes learner writes in a platform data directory. Its graph and media folder travel together. Only the worker holds a writable connection. It passes owned values to the UI. A directory used for development issues or decisions must never be supplied as a learner library.

| Record | Stable key | Historical data |
| --- | --- | --- |
| ExerciseVersion | `lesson_id/version/exercise_id` | Step or transfer ID from the installed lesson, and its positive integer version |
| CriterionVersion | `lesson_id/version/criterion_id` | The exact criterion prompt and skill used at capture |
| Skill, Project | Stable curriculum slug in each namespace | A project brief links to each required skill with USES |
| Attempt | UUID minted when the learner starts recording the drawing | Capture time in Unix milliseconds, guided/independent mode, caption, optional notebook/page text, canonical input for retries |
| Judgment | Attempt UUID, one judgment per saved drawing | Source (self-review, reader-test, geometric-check), outcome (observed, not-observed, uncertain, unreviewed), and learner observation. A quick save can be checked later. An uncertain answer can be reassessed, with earlier answers kept in order on PREVIOUS_ANSWER links |
| Media | Lowercase SHA-256 of the imported bytes | Library-relative path shared by attempts using the same file. Original path and digest. Each new drawing’s SHOWS link records its framing ([Straightened photos](#straightened-photos)) |

Slugs follow the [lesson contract](../../content/schema/README.md). The slash delimiter is outside the slug alphabet. A drawing and a resume point keep the lesson version they were saved under. No migration rewrites it. Saved work is matched to a later lesson version by lesson, exercise and check identity, as the lesson contract's [saved work rule](../../content/schema/README.md#saved-work-across-versions) states. In the graph, two CriterionVersion nodes are the same check when their lesson, criterion ID, skill and prompt are equal. The lesson comes from the ExerciseVersion each drawing TRIED. A new drawing always gets a new attempt UUID. An uncertain check is preserved. Skill evidence follows the attempt's HAS_EVIDENCE edge through a dated judgment and the versioned criterion to the assessed skill. Caption and page are free text and may be used with or without an image.

## Worker commands

- **SaveAttempt.** Before opening a transaction, validate input and finish any media import. In one explicit transaction, run `find_attempt`. If the UUID already exists, compare its canonical input to the incoming input. An identical replay returns the original UUID. A mismatched replay returns a conflict. Otherwise execute `exercise`, `create_attempt`, and the optional `attach_project` and `attach_media`. Require one matching result per write. Roll back on an empty result, conflict, or engine error. A successful commit is the first point where the UI may mark an attempt saved. Retries reuse the original timestamp, UUID and media digest.
- **NextPage.** Read the page reference of the latest saved drawing with `last_page` and offer the same reference with its last number increased by one, or `1` for a sketchbook without a numbered page. The record form pre-fills it, so a second save needs only the save key.
- **ReviewJudgment.** A learner can answer an unreviewed check or reassess the uncertain judgment they opened. An observed result requires a written observation. A known miss closes the check and earns no independent or across-project evidence. The worker checks the previous answer and guards the canonical attempt payload, refuses a check with a pending save, archives the previous answer or original quick-save note, and updates the active judgment and payload in one transaction. PREVIOUS_ANSWER records retain the source, outcome and observation in order. Only the current judgment has a HAS_EVIDENCE link. Portable backups include this history.
- **Project context.** Workshop captures use their authored topic to select the project. Atlas uses `atlas-block` and foundations have no project. When the library reopens it restores missing Atlas project links for historical pages. Their stored capture payloads and retry identities are preserved.
- **RegisterProjectSkill.** Use `project_skill` for the authored brief, even before the learner has attempted it. A drawing's project membership and the brief's required skills are independent.
- **PriorStudies.** Follow the project, skill, criterion and judgment graph with `prior_studies`. It returns the page, criterion, and source for an observed study outside the selected project. Reserve uncertain and unreviewed entries for the learner's full history.
- **Photo framing.** A capture with accepted page corners writes its [straightened derivative](#straightened-photos) and records the framing on that drawing’s SHOWS link. Other drawings that use the same original keep their own framing. The legacy `Library::straighten` API updates the shared Media record used by older drawings without a framing choice.
- **History.** Read attempts with their pinned exercise version, judgment, optional project, and optional image reference. Historical reads require no installed lesson or original photo.
- **KeepReview and LinkReviewRevision.** A kept review is ABOUT the CriterionVersion that its drawing was judged against. A later drawing answers it with FOLLOWED_BY when it was judged by the same check, under that version or a later one. A reworded check, or a check from another lesson with the same ID, does not answer it.

## Derived thumbnails

The original image is the record. Each imported image also gets a derived preview at `media/thumbnails/<digest>.jpg`, where `<digest>` is the original's SHA-256. A preview keeps the original's pixel aspect ratio and is at most 640 px on its longest side. A smaller original keeps its size. Transparency is laid on white, a grayscale original gives a grayscale preview, and the preview is a JPEG at quality 85 for both JPEG and PNG originals. New previews honor JPEG EXIF rotation and mirroring. An upright preview uses a separate cache key, so a stale preview from an earlier release cannot replace it.

- **At import.** SaveAttempt makes the preview from the image it has already decoded, after the original is published. Failing to write a preview never fails an import or a save.
- **On request.** `Library::drawing_thumbnail_path` resolves the preview for the selected drawing and framing. If the file is missing, it first rebuilds the preview from the original. These requests run on a separate thumbnail thread, so a wall of previews never holds up a save. An original that cannot be found or decoded gives an error, and the caller shows the original or a placeholder instead.
- **On open.** Reconciliation removes interrupted preview writes (`.thumb-XXXXXX`) and previews whose original no longer exists, such as one left by an import that crashed before its graph commit. It leaves other files alone. A failed cleanup does not block opening.
- **Backup and restore.** A backup contains only the graph and the originals, so it never includes previews. Restore therefore leaves `media/thumbnails` absent, and each preview is rebuilt the first time it is requested. Deleting the folder is always safe.

## Straightened photos

Two phone photos of one page rarely line up, and GPUI cannot warp an image. At import the learner accepts the page corners the studio found or marks them. The studio then keeps a straightened, scale-matched copy beside the untouched original. Comparisons show that copy when it exists.

- **Corners.** The four page corners are top left, top right, bottom right and bottom left as the learner reads the page. The picker shows the upright, EXIF-oriented image. Before the save it converts the corners back to the encoded raster’s coordinate system and corner order. Older saved and interrupted crops already use that system. They must lie inside the photo and form a convex page covering at least 1% of it. They are stored in whole thousandths of a pixel.
- **Graph.** Each drawing’s SHOWS link keeps a `framing` string. The JSON literal `null` means Keep as taken. A crop uses the existing representation `{"path":"media/straightened/<digest>-<key>.jpg","corners":[[x,y],…],"width":W,"height":H}`. Corners are in thousandths of a pixel. `<digest>` is the original's SHA-256. `<key>` is the first 16 hex digits of the SHA-256 of the corners and size, so different corners never share a file. New imports commit the framing with the attempt and its image link. Entries from earlier versions have no link property and inherit the crop that release recorded on the Media node. New drawings bypass that fallback even when they reuse the same original. Pending saves carry raw `page_corners` for replay.
- **Derivative.** A perspective transform maps the marked page to a rectangle. The long side is always 1600 px (`STRAIGHTENED_LONG_SIDE`), so two photos of one sheet straighten to the same size from any distance. The page's shape is measured from the perspective of its corners (Zhang and He, 2007), assuming the principal point is at the photo's centre. When the focal length cannot be measured, such as for a page photographed square on, the studio assumes 0.8 of the photo's long side. A shape within 1.2% of a common sheet is set to that sheet's exact shape: square, 8 × 10 in, US Letter, 3:4, A series, 2:3 or US Tabloid. Other shapes keep their measured ratio. A page much larger than the derivative is reduced before sampling. Pixels sampled outside the photo are white. The derivative is a JPEG at quality 90. A gray original gives a gray derivative, and transparency is laid on white.
- **Detected crop.** `straighten::detect` looks for a light page on a darker, plain surface. It splits a reduced copy at Otsu's threshold and treats the dark area connected to the photo's edge as the surface. It takes the largest remaining region as the page. The largest quadrilateral on that region's convex hull gives the corners, refined by a line fitted to each edge. Detection declines and gives a plain reason when the page and surface are close in tone, when the page covers less than 10% of the photo or reaches its edge, or when the outline is less than 92% four-sided, such as a round object, a curled page or a hand across a corner. It does not look for a dark page on a light surface. Synthetic photos place its corners within a pixel. Real photos with lens distortion, shadows or a patterned surface have not been measured.
- **On request.** `Library::drawing_display_path` resolves the selected drawing’s crop, then honors the original JPEG’s EXIF orientation. Where needed it writes an upright PNG under `media/oriented/` for display, comparison and export. A missing derivative is rebuilt on the thumbnail thread from the original and the recorded corners, with the same bytes. If the rebuild fails, the original is returned, so a derived file never hides a drawing.
- **On open.** Reconciliation removes interrupted writes (`.straight-XXXXXX`) and derivative files that neither a drawing nor a legacy Media record references, such as one left when a crash came between the file and the graph update. Other files are left alone. A failed cleanup does not block opening.
- **Backup and restore.** A backup contains the graph, including the corners, and the originals. It never includes derivatives. Each one is rebuilt the first time it is requested. Both `media/straightened/` and `media/oriented/` can be rebuilt from a backup.

Run `cargo test -p studio-library --test straighten -- --ignored` with the native engine. It imports two synthetic photos of one page, taken at different angles and distances, and straightens each to its detected corners. It checks that matching landmarks overlay within 3 px and that each original's bytes and digest are unchanged. It also checks rebuilding after deletion and reopening, crash cleanup, re-marking, refusal of corners outside the photo, and rebuilding after a restore.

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


## Returning to a lesson

Finishing a guided lesson creates one `ReturnPractice` node keyed by lesson and independent exercise. Its first completion day is a local calendar date stored as a day number. The Desk offers that exercise one, three and seven calendar days later. Reopening the close preserves the first day. Skipping sets only the most recently skipped day. Saving an independent drawing of that exercise answers the invitation for that day, and its judgment follows the ordinary skill-evidence rules. Existing drawings and resume points keep their original records. Libraries created before this feature begin schedules when a guided lesson is next finished.

## Practice drawings

A new drawing records `practice_only` in its saved payload and on its Attempt node, in the same transaction as its judgment. A drill or worked example stores true. An ordinary exercise stores false. Progress and project practice suggestions use that saved designation when the learner changes curriculum profiles or a later version reuses the exercise ID. Retrying an interrupted save, recording a judgment later, and exporting or restoring the sketchbook preserve the designation and drawing UUID.

Older drawing and pending-save payloads omit the field. They reopen with the same canonical payload and UUID. For these drawings, `progress_excluding` and `practice_matches_excluding` use the supplied rehearsal identities. An identity can name an exact published lesson version or apply to every version of that lesson and exercise. The reader leaves the historical records intact. The sketchbook continues to show all saved pages, including practice-only drawings and their judgments.

### Paper repetitions and guided practice

The resume cursor stores the transfer exercise ID in `pinup_for` while the learner is at a session pin-up. Earlier cursors and cursors for a replaced transfer reopen the exercise. Restoring a guided pin-up recovers an interrupted finish and preserves the first finish day. Independent pin-ups keep the guided sequence available.

The current exercise's resume cursor optionally stores the learner's repetition tally. Older cursors begin at zero. Restarting the app restores the current set, capped at the target in the installed pack. Turning to a different step starts a fresh set. A tally, finished timer, viewed example, or recorded warm-up alone adds no skill evidence.

The studio shows **Practiced** for a saved guided drawing of a criterion-bearing exercise after the curriculum's rehearsal exclusions are applied. The learner can return to its judgment later. Independent and across-project evidence still require the observed checks described above. A pair of distinct saved sheets of one lesson, including earlier lesson versions, changes the default for the next demonstration. The learner can always show it. Reopening a sheet or retrying a save does not count as another attempt. The educator follow-up for I-drill-reps will evaluate the teaching threshold.

## Web and desktop interchange

In **Backup / restore**, choose a new filename ending in `.studio.json` to move a
sketchbook between the web, Linux and macOS. A desktop ZIP still restores through
the existing archive command. To use an older ZIP on the web, open it on desktop
and export a `.studio.json` copy. On the web, export from **Sketchbook → Backup /
restore**. Verify the page and photo counts before replacing the current browser
library. Saving a drawing remains local to the browser origin, including its
photo and draft. Clearing site data removes that library.

The version 1 `drawing-studio.exchange` document contains native attempt records,
per-page judgment history, ordered editions, reader and comparison notes, saved
reviews and paper flows. It embeds the original PNG/JPEG bytes, identified by
SHA-256. Each per-page crop uses four normalized points in upright reading
order. Desktop converts these points to its camera-raster coordinates on restore.
Native restore validates and opens a private temporary library before publishing
the new directory. The OPFS web implementation verifies hashes, decodes the originals, and stages immutable files before publishing a complete generation with a Relate transaction. An interrupted replacement resolves to the previous or the newly committed generation. Existing v1/v2 IndexedDB records are retained as a fenced migration source. A fresh origin has an empty version-3 fence after activation. Read-only detection by itself leaves an absent database absent. The fence prevents obsolete writers from creating another sketchbook. Recovery can export the earlier source and its unfinished photo drafts separately. A paused release continues to open an active OPFS catalog. [Release recovery procedure](../../docs/WEB_RELEASE.md#pause-and-resume-a-sketchbook-rollout)

Version 2 carries optional field observation dates, labelled supporting criteria,
dated check corrections, general comparison notes and workshop records. A browser
export containing these fields requires a version 2 reader. Both editions accept
version 1. Existing pages keep their original capture time, and a missing field
date, assessor date, supporting judgment or terrain mark remains unknown. A
native restore saves the browser-specific page metadata with the attempt and
re-associates a dated assessment with its matching answer when exporting.
Distinct paper-reader trials preserve the order of cards each reader saw.
