# Browser distribution

The [complete browser qualification](../web/tests/storage/README.md#run-the-full-release-qualification) builds the locked bundle and runs the migration, learner, native exchange, browser-matrix and performance suites.

Drawing Studio’s web entry points are `/`, `/desk`, `/catalog`, `/lesson/<lesson-id>/<exercise-id>`, `/sketchbook` and `/bench`. For example, `/lesson/mug/first-draft` takes a learner to the opening drawing. A link identifies a published exercise. A link to a saved page identifies a record in the current device’s sketchbook. Transfer the sketchbook itself through Backup / restore.

## Build and publish

Vercel uses the **repository root**, the **Other** framework preset, the locked install `npm ci --prefix web --ignore-scripts`, the build `node web/build.mjs` and the output directory `dist/web`; the checked-in `vercel.json` sets the build options. The site has no external runtime dependencies, backend account service or required environment variables. Git integration can publish main to production and branches to distinct preview origins. For an authenticated Vercel CLI deployment run `vercel deploy --prod` from the linked root. A production domain gives learners a stable storage origin. Changing the hostname makes a different browser sketchbook visible.

Only the assembled public files belong on the static host. Original learner photos, library backups, private models, the development issue graph and test stores belong outside that output. The CLI source allowlist is in `.vercelignore`. Each build walks the published native pack, joins the authored metadata, and fingerprints the public files for an offline cache.

### Connect the permanent project

1. Sign in to Vercel with access to this repository. For a temporary deployment, use its private claim link to transfer it to the intended team before its expiry.
2. In the project’s Git settings, connect `johnymontana/draw-like-escher` and set the production branch to `main`. For a fresh project, import that repository from **Add New → Project**. Keep the root directory at the repository root so the build can read the shared curriculum and desktop assets.
3. Deploy main. Open the production domain from **Settings → Domains**, then open `/lesson/mug/first-draft` directly. Run the browser check below with that origin, including the offline restart. The production domain is the address to share with learners.

A temporary preview can expire and each preview has a separate browser storage origin. Export any drawings from a preview before moving to the production domain. [Vercel project configuration](https://vercel.com/docs/builds/configure-a-build) · [Deployment ownership](https://vercel.com/docs/deployments/claim-deployments)

## Verify a candidate

```sh
npm ci --prefix web --ignore-scripts
node web/build.mjs
npm --prefix web test
npm --prefix web start
# In another terminal, with Chrome and ChromeDriver installed
node web/tests/browser-smoke.mjs
```

The browser test uses a temporary profile, records a paper drawing, inspects its receipt, reopens the Desk, downloads the course and visits lessons, the Bench and Sketchbook offline. Use `STUDIO_TEST_URL` for a different origin and `CHROME_BIN` or `CHROMEDRIVER` for explicit binary locations. The native embedded interchange test covers format-aware transfer. The existing Rust, storage, converter, packaging and Project Desk suites continue to run for desktop.

For an upgrade, an already-controlled tab finishes its current edition. After the existing tabs close, the next worker can activate. If the learner downloaded the full course, the new worker verifies the full replacement before taking over. Storage limits, explicit site-data clearing and private browsing can remove local records, so export a sketchbook to keep an independent copy.

### Pause and resume a sketchbook rollout

On December 9 the owner deferred permanent Vercel deployment. The following procedure is for the owner of the production project. The candidate rehearsal uses one disposable HTTPS origin and the original released build from Git.

1. Keep the existing production hostname, including its scheme and port. A different preview or hostname sees its own sketchbook. Move work between origins with **Backup / restore**. Put unfinished work in a separate drafts file through **Sketchbook recovery**.
2. From the same commit and lockfile build two editions with `STUDIO_MIGRATION_MODE=enabled` and `STUDIO_MIGRATION_MODE=paused`. Record each edition’s `offline.json` version and retain both static outputs. The default is enabled. The paused edition is the recovery build for that schema.
3. Start with disposable fresh, dormant IndexedDB and previously migrated profiles on the intended origin. Verify the first drawing prompt, a saved page and its original, closing and reopening the browser, an offline save, and export. Preserve only build versions, browser versions and aggregate results in rollout evidence.
4. If a save receipt loses its drawing, an original changes, two stores accept writes, or existing work cannot reopen, serve the paused edition at the **same origin**. It keeps active Relate sketchbooks readable and writable. For new or partially migrated profiles it keeps lessons, printing and recovery available while pausing activation. An offline tab keeps the edition it already has. Reconnect and close older tabs to activate the updated service worker.
5. Resume with an enabled build that reads the same graph and archive formats after the failed cohort passes. A compatible build can read saves made after migration. An IndexedDB-only release cannot read those saves. Keep the version-3 fence and its retained source when serving either edition.

The retained legacy source is a point-in-time recovery copy. Offer a verified external export before reclaiming space. This release includes no automatic source purge. Clearing all site data also removes current OPFS drawings and drafts. Independent photo originals, frames and settings can be transferred in a portable sketchbook. The separate drafts file preserves unfinished work.

The December 9 rehearsal used legacy edition `ee8cd06bbecb9213b7b9`, enabled edition `893bd89b0cc4a422336f` and paused recovery edition `bc2d2cdfdeb46b16dac8`. These are content fingerprints from the public offline manifest.

Run `python3 web/tests/storage/release-cutover.py` with Chromium, ChromeDriver and OpenSSL on a checkout with full Git history. It rebuilds the old application, activates its real service worker, and changes editions on the same local HTTPS origin. Chromium trusts only the disposable test certificate’s public key for this origin. The test compares the post-cutover photo digest, reopens the book in the recovery edition, and checks the obsolete adapter and IndexedDB write operations. Run `python3 web/tests/storage/paused-resume.py` for an interrupted 300-page migration.

### Relate and OPFS browser qualification

The December 9 Linux qualification started each run with an empty, disposable profile and used a synthetic drawing and photo.

| Browser | Normal profile | Private session |
| --- | --- | --- |
| Chromium 158.0.8127.107 | Relate reopened its probe. A saved drawing and its exact photo bytes survived transfer to a second tab, closure of the original owner and a complete browser restart. | The drawing survived tab takeover within the same private session. Closing the final private window and restarting cleared it. Capture and backup explain when to export. |
| Firefox 162.0 | The same durable probe, photo hash, tab takeover and cold restart passed. | The probe declined private saving. The public lesson displayed a storage announcement and recovery opened. |
| WebKitGTK 2.54.1 | This configuration declined durable OPFS. The lesson displayed its teaching prompt, disabled saving, generated a printable exercise and exposed a focusable recovery link. The recovery view announced its status. | A persistent disposable WebKitGTK profile was tested. Physical Safari and device-specific private modes are tracked in the device follow-up. |

Chromium’s accessibility tree exposed the status and recovery link for both unsupported and deliberately denied storage. Keyboard Enter activated recovery. Fault and restore rehearsals separately exercised quota exhaustion, owner loss and damaged publications. These tests covered programmatic announcements and focus. A human screen-reader session remains part of device qualification.

With the built app served locally, run the matrix using the following commands. Chromium uses ChromeDriver. Firefox uses geckodriver and accepts explicit binary paths in `GECKODRIVER` and `FIREFOX_BIN`. WebKitGTK requires a Linux display and Python with the GTK 3 and WebKit2 4.1 GObject typelibs. Set `STUDIO_TEST_URL` to the local origin if its port differs from 4173.

```sh
node web/tests/browser-matrix.mjs
STUDIO_PRIVATE=1 node web/tests/browser-matrix.mjs
STUDIO_BROWSER=firefox node web/tests/browser-matrix.mjs
STUDIO_BROWSER=firefox STUDIO_PRIVATE=1 node web/tests/browser-matrix.mjs
python3 web/tests/storage/webkit-matrix.py
node web/tests/browser-unavailable.mjs
```

## Optional drawing coach

Authored checks work directly in the browser. To review with an installed local model, export the selected request from the review tool, run the companion supplied in a current desktop build, then import its response into the review that requested it. The tool shows the command and validates the returned identity. Vercel does not receive the drawing or execute the model.

```sh
drawing-studio --review-exchange drawing-request.json /path/to/vision-pack.json drawing-result.json
```

[Local model setup](../research/vision/README.md) · [Native and browser data interchange](../crates/library/STORAGE.md#web-and-desktop-interchange) · [Parity plan](WEB_STUDIO_PLAN.md)

## Parity verification

The full web edition uses the same 31 skills, criteria, lesson text, illustrations and demonstration files as the full desktop edition. The web build compares each published lesson with its source. The following checks used disposable libraries and synthetic learner photos.

| Learner task | Observed result |
| --- | --- |
| Start and finish a lesson | Chromium visited all 251 guided steps and 38 independent prompts. It matched the displayed prompt to the source and decoded the artwork on all 173 steps with a reference. First launch opened the mug drawing. Saving created a receipt and reopening the site returned to the Desk. |
| Study an example or print it | Opened all 28 demonstrations, including 10 photo sequences. The mug packet produced 12 exercise sections and 24 decoded illustrations with repeated demonstrations keyed to their original storyboard. Checked left-handed references, reduced motion, a restored drill tally, playback speed and an individual exercise card. |
| Keep and find a drawing | Recorded paper and photo studies. Reopened library version 1 after migration and found page 300 of a 300-drawing sketchbook at 200% text size. Compared it to page 298 and returned to the original search. Checked split, opacity, blink and revealing a previous observation. |
| Recover and transfer work | Checked simultaneous tabs, an injected quota failure, invalid original media, stale restore previews and corrupt archives. Native and browser exports restored across editions, including photo bytes, frames and judgments. Rehearsal self-checks remained available for practice and were excluded from skill evidence. |
| Work at the Bench | Verified tile seams and rotation, terrain crossings and profile scale, keyboard measurement, prediction and unaided retry. Compared reader and facilitator views of a paper prototype. Generated PDF proofs for a folded guide, cut cards and an ordered five-drawing edition. |
| Review and revise | Exported the selected drawing and a bundled reference from Chromium, ran the installed Qwen3-VL-2B companion, imported its matching result, kept the observation and linked a later drawing as a revision. |
| Study offline | Interrupted a full-course download and resumed it. A failed update preserved the previous complete course. A successful update then opened a previously unseen Atlas exercise and its illustration with HTTP disabled. |
| Use a smaller screen | Chromium at 390 CSS pixels exercised the main rooms and tools. Teaching pages were checked at 100% and 200% text size. WebKitGTK at 450 pixels completed first exercise → saved drawing → Bench. Physical phone, Safari on Apple hardware, and paper-print observations remain follow-up checks. |

The published Vercel release was also tested from a new Chromium profile. Saving and opening a drawing, reloading the Desk, downloading the whole course, reopening an exercise offline, and visiting the offline Terrain bench and Sketchbook all passed. The hosted mug packet loaded all 24 illustrations across 12 sections. Raw HTTP checks compared the deployed manifest, course, service worker and sample art byte for byte against the clean build. Requests for a development test, Rust source, the live tracker and its backup returned 404.

The initial web release used IndexedDB. The OPFS release candidate runs Relate 1.6 in a dedicated browser worker. The native applications embed their pinned Relate 1.5 library. Logical archives transfer a sketchbook on demand. The public hosting origin never receives that archive. An exercise URL can be shared with another learner. A private drawing ID only resolves on a device that holds that drawing.
