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
