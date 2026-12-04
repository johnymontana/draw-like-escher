---
type: ADR
decided_by: Project owner
decided_on: 2026-12-04
decision_ref: Owner's answer to the planning coordinator on 2026-12-04, after the note was written to record a choice the code already made; recorded with the wave 13 verification pass
issue_ids:
  - I-thumbnails
  - I-photo-align
  - I-flat-file
  - I-photo-corners-polish
  - I-audit-drawing-crop
  - I-audit-jpeg-orientation
name: ADR-derived-media-97a39966
proposed_on: 2026-12-04
status: accepted
title: Keep thumbnails and straightened photos as rebuildable files beside the original
REFINES:
  - "[[ADR/ADR-learner-library-e4fb4238]]"
---

## Context

The learner-library decision keeps each imported photo as a local file named by its SHA-256 digest and makes the graph and those originals travel together. It does not say what to do with images the studio computes from an original. Two features needed such images.

A wall of sketchbook pages needs small previews. GPUI has no downscaling decoder, so showing full-size photos at thumbnail size decodes every photo in full (I-thumbnails). Two phone photos of one page rarely line up, and GPUI cannot rotate or warp an image, so the comparison needs a straightened, scale-matched copy of each page (I-photo-align).

This note records a choice the code already makes. Previews have existed since the merge of I-thumbnails at `6845871` on 2026-12-03. Straightened photos have existed since the merge of I-photo-align at `320a831` later the same day. No decision note covered either, so the owner has not yet accepted the rule they share.

## Options considered

**Compute at display time and store nothing.** This keeps the library unchanged. Previews would cost a full decode per page on every visit to the wall. Straightening cannot be done at display time at all, because GPUI has no image warp.

**Replace the original with the straightened page.** This stores one file per drawing. It changes the bytes and so the digest that names the file and that each attempt's canonical input records. It also discards the photo the learner took, which the learner-library decision keeps as the record.

**Record derived images as media in the graph and in backups.** Each derivative would be a graph-tracked file, copied, hashed and verified on export and restore. Backups grow by files that can be recomputed, and every change to a preview size or encoder becomes a library migration.

**Keep derived files as a cache in a platform cache directory.** The library stays as it is. A second location per library must then be found, cleaned and kept in step with a library that can be moved or restored, and the library lease would not cover it.

**Keep derived files inside the library, beside the originals, as a rebuildable cache.** The graph records only what is needed to rebuild a derivative. The files are never part of a backup.

## Decision and rationale

We propose the last option, which is what the code does.

- **The original is the record.** A derived file never changes the original's bytes, its digest, an attempt or an attempt's canonical input.
- **Derived files live under `media/`.** A preview is `media/thumbnails/<digest>.jpg`: at most 640 px on its longest side, the original's aspect ratio, JPEG quality 85. A straightened page is `media/straightened/<digest>-<key>.jpg`: 1600 px on its long side, JPEG quality 90. `<key>` is the first 16 hex digits of the SHA-256 of the corners and output size, so different corners never share a file.
- **The graph keeps the inputs, not the pixels.** A preview needs nothing beyond the original. A straightened page needs the four page corners, so the Media node's `straightened` property holds a JSON record of the corners in thousandths of a pixel, the derivative's path and its size. A pending save can carry `page_corners`, so an interrupted save straightens the photo on retry. Marking the same photo again replaces the record and removes the earlier file.
- **Rebuilt on demand.** `Library::thumbnail_path` and `Library::display_path` rebuild a missing file from the original on a separate `learner-thumbnails` thread, so derived work never holds up a save. If a straightened copy cannot be rebuilt, `display_path` returns the original. A derived file never hides a drawing.
- **Never in a backup.** Export writes the graph store and the originals that the attempts reference. Restore therefore has no derived files, and each one is rebuilt the first time it is asked for. Deleting `media/thumbnails` or `media/straightened` is always safe.
- **Cleaned on open, never blocking it.** Reconciliation removes interrupted writes (`.thumb-XXXXXX`, `.straight-XXXXXX`), previews whose original is gone and straightened files that no Media node records, such as one left by a crash between the file and the graph update. It leaves other files alone. A failed cleanup does not stop the library opening.

This fits the learner-library decision. The portable unit is still the graph plus the originals, and nothing a learner made can be lost by losing a cache file. The cost is a rebuild after restore and a rule that any new derived image must follow the same pattern. It affects the library worker, the views that show photos, and anyone changing the archive format. [Derived thumbnails](../../../crates/library/STORAGE.md#derived-thumbnails) · [Straightened photos](../../../crates/library/STORAGE.md#straightened-photos) · [Thumbnail code](../../../crates/library/src/thumbnail.rs) · [Straightening code](../../../crates/library/src/straighten.rs) · [Reconciliation on open](../../../crates/library/src/lib.rs) · [Archive](../../../crates/library/src/archive.rs)

## Consequences and verification

A restored library shows each page more slowly the first time, while its preview or straightened copy is rebuilt. Changing a preview's size or a derivative's encoding needs no migration: the old files can be deleted and are rebuilt on request. A new kind of derived image, such as a light-table overlay, should reuse this pattern: a file under `media/` named from the original's digest and its inputs, inputs kept on the Media node, rebuilt on request, never backed up, swept on open when unrecorded.

At this head the sketchbook's saved drawings and the lesson close load their pictures through `display_path`. No view calls `thumbnail_path` yet, so the previews' effect on scrolling a wall of pages has not been measured (I-flat-file).

The native-engine tests check the rule on macOS with the darwin-arm64 engine, as recorded on both issues. `crates/library/tests/thumbnails.rs` imports 300 synthetic pages. It checks each preview's size, the rebuild of deleted previews after reopening, and that a backup omits previews and the restored library rebuilds them. `crates/library/tests/straighten.rs` checks that two synthetic photos of one page overlay within 3 px after straightening, and that each original's bytes and digest are unchanged. It also checks rebuilding after deletion and reopen, crash cleanup, re-marking, refusal of corners outside the photo, and rebuilding after a restore.

Not yet verified:

- None of these tests has been run on Linux against `librelate_ffi.so`.
- The import panel for straightening has been seen only on macOS. On 2026-12-04 (I-photo-align, wave 13) two synthetic photos of one page were dragged onto the record form, marked by keyboard and by pointer, and saved. The panel was named in the accessibility tree, and the two straightened pages overlaid within 4.5 px. Each original stayed byte-identical to its digest. The record form on Linux Wayland and X11 has not been seen.
- Real phone photos have not been measured. Lens distortion, shadows, patterned surfaces and EXIF-rotated JPEGs are untested, and no EXIF orientation is applied to an original or a derivative.

Revisit if a derived image ever has to carry information that cannot be recomputed from the original and graph, or if rebuild time after a restore becomes a problem for learners.

Outcome (2026-12-04): accepted by the project owner as a record of what the library already does. The checks named above as outstanding stay outstanding: nothing has been run on Linux, the corner panel's on-screen check belongs to I-photo-align, and real phone photos have not been measured.

Update (2026-12-04): the corner panel's on-screen check on macOS is done (I-photo-align, evidence in `.studio-state/evidence/I-photo-align/verify-wave-13/`). The Linux checks and real phone photos stay outstanding.


Update (2026-12-04, I-flat-file). The Flat file now requests cached previews for visible rows and opens the full-size drawing for a selected sheet. On Linux x86_64 with the native Relate engine, the 300-image thumbnail rebuild and restore test and the two-angle straightening test passed. A native Wayland run opened a mixed sketchbook of 300 pages in two skill drawers. With software Vulkan rendering at 980 × 720, 33 consecutive Page Down inputs took a median of 35 ms and a 95th percentile of 61 ms to reach the next committed frame. The run also compared a paper-only sheet with a photographed sheet. The benchmark uses synthetic pages. Real phone photos and the Linux corner-marking workflow still need direct observation.

Update (2026-12-04, I-photo-corners-polish). On Linux Wayland, typing the path of a synthetic drawing on a pale table opened the corner panel. The detector reported that the light area reached the image border and offered manual marking. A pointer click placed the top-left mark. The panel then selected the top-right corner, and Tab followed by Space selected the bottom-right corner. The regression test also covers a page that reaches the photo edge. Qualification of the revised panel on macOS still requires a capture and an accessibility-tree focus check. Real phone photography remains outstanding for shadows, lens distortion and EXIF orientation.

## Drawing-specific framing and camera orientation, December 4 review

A single camera image can contain two notebook pages. The learner may frame a different page for each drawing, or use the whole image for one of them. Sharing a single mutable crop across those drawings made a previously saved page change when the learner imported the second one.

The original bytes continue to be shared by digest. Each new drawing records its choice on the link to those bytes in the same commit as its save. A link from an older release inherits its recorded media-level crop. An explicit as-taken choice on a new drawing continues to show the entire photo, even when earlier entries used a crop. Archives carry these choices in the graph and regenerate the display files.

The capture view, thumbnails, comparisons and print use the upright orientation declared by a JPEG. Stored corners keep the encoded raster’s coordinate system. The capture view converts its upright corner selections back to those coordinates, and rendering applies the camera rotation or reflection after cropping. This preserves framing from older archives and interrupted saves. The trade-off is an upright display cache for images whose metadata rotates or mirrors the raster.

The native library regressions use synthetic labeled JPEGs covering all eight orientations, two crops of one photo, explicit as-taken entries and an older shared crop. They check reopen, archive recovery, landmark positions and original bytes. Physical camera and paper verification continue under `I-verify-physical-studio` and `I-verify-print-and-reader`. [Library contract](../../../crates/library/STORAGE.md#straightened-photos) · [Regression tests](../../../crates/library/tests/straighten.rs)
