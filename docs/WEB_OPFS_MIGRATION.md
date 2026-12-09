# Migrate the browser sketchbook to Relate on OPFS

The project owner selected Relate WASM on December 9, 2026. The released web build used IndexedDB. The local release candidate stores durable learner records in a local Relate graph and original photo bytes in the browser’s Origin Private File System (OPFS). It preserves the existing drawing, backup and offline workflows at their normal entry points. Linux and macOS keep their native storage and share the logical exchange format with the web app. [Architecture decision](decisions/ADR/ADR-browser-opfs-6c5edaa4.md) · [Original browser evaluation](decisions/ADR/ADR-browser-library-2a79cc96.md) · [Current release evidence](WEB_RELEASE.md#parity-verification)

| Milestone | Issues | Handoff |
| --- | ---: | --- |
| [Browser runtime](#load-and-coordinate-one-persistent-browser-graph) | 3 | Pinned worker and exclusive access across tabs |
| [Sketchbook parity](#preserve-sketchbook-behavior-on-relate-and-opfs) | 6 | Native queries, durable originals, drafts and learning records |
| [Existing users](#transfer-existing-sketchbooks-without-losing-acknowledged-work) | 5 | Fenced, resumable, verified transfer and recovery |
| [Archive exchange](#keep-browser-and-desktop-archives-interchangeable) | 3 | Consistent export, atomic restore and desktop round trips |
| [Verification](#prove-durability-browser-behavior-and-offline-use) | 6 | Repeatable fault, browser, offline and performance results |
| [Release](#switch-the-stable-origin-and-retain-a-working-recovery-path) | 4 | Candidate, controlled production cutover and retirement |

One additional issue in the [existing qualification milestone](#physical-device-follow-up) records physical-device results as equipment becomes available.

## What makes a cutover successful

- A save receipt means a durable graph commit referencing verified original bytes. After interruption, every acknowledged drawing is present exactly once. A command with an uncertain outcome can be retried using its original ID.
- Existing v1 and v2 users keep all saved and in-progress work, including a photo attached only to a draft. Compare actual records, settings, relationships, ordered values and original bytes. Matching page counts alone cannot establish equivalence.
- One writer owns the active sketchbook across tabs and versions. A new install starts in Relate. After cutover, all normal reads and writes use Relate and OPFS. The legacy bridge serves only discovery, writer fencing, import and explicit recovery. An older source copy is labelled with its cutover point.
- On browsers where durable Relate fails its real worker probe, the public course and printing remain usable. Explain why saving is unavailable and offer recovery of existing work. Do not turn a permission error or an unreadable catalog into a new empty book. Distinguish temporary failures that the learner can retry from an unsupported configuration.
- Rehearsal pages keep their practice self-checks and stay out of skill evidence. Native and web exchange must preserve prior judgment history, per-page framing and original photo bytes.
- Keep the same HTTPS origin. A preview cannot read a learner’s production storage. Storage quotas, eviction or explicit site-data removal still apply. An independent export remains the learner’s backup.

## Storage and publication protocol to prove

A versioned local broker routes typed commands from tabs to one dedicated worker. Fence stale sessions, serialize writes and validate expected revisions inside explicit transactions. Check each result envelope and required match, roll back the entire command on failure, and acknowledge only after commit. A command ID lets a successor resolve a lost acknowledgement. Preserve the public storage API behavior while replacing JavaScript callback updates that cannot cross a worker boundary. [Relate 1.6.0 transaction release](https://github.com/relatedb/relate/releases/tag/v1.6.0) · [Versioned worker and OPFS contract](https://github.com/relatedb/relate/blob/v1.6.0/docs/api/wasm/spec.md)

Use an engine-owned OPFS store with versioned, isolated generations and a durable active-generation selector. A first-open probe uses a disposable namespace. Keep original and draft files in an app-owned namespace, outside Relate’s managed files. Publish a verified immutable file before committing its reference. Pin media for live drafts, exports and retained generations. Reconcile interrupted staging and reclaim only provably unreferenced files. Pinning a generation for export also needs a consistent record snapshot or a checked revision. Initial schema and worker tickets own the detailed representation.

| Same-origin upgrade phase | Remaining authority and recovery |
| --- | --- |
| Recognize and preflight | Keep the existing book authoritative. Establish capability and space before fencing it. Use a fresh install only after ruling out legacy, staged and existing OPFS data. |
| Quiesce old writers | Drain outstanding transactions and fence the shipped versioned IndexedDB clients, including cached offline tabs. Surface a blocked upgrade. After the fence, the source is read-only for migration or rescue. |
| Stage and verify | Copy the complete source into an unpublished generation with a resumable journal. Verify pages, drafts, settings, edges and original bytes against the frozen source. An error leaves it recoverable. |
| Publish and reopen | Commit the verified destination selector and migration identity atomically. Reopen it before issuing the migration receipt. An ambiguous outcome resolves against that durable selector. |
| Retain and recover | A recovery deployment must read the active OPFS schema and include new writes. Pause new migrations independently. Preserve the fenced legacy source until retention conditions are met. Even after optional cleanup, a stale client must remain fenced. |

## Verification and release evidence

| Layer | Required evidence |
| --- | --- |
| Unit and engine contract | Differential results from the frozen IndexedDB release and the new adapter. Run all existing native storage contract tests in a real WASM worker and native interchange tests against the pinned native engine. |
| Upgrade and recovery | Use disposable origins and profiles for absent, empty, v1, v2, draft-only, corrupt/future and already-migrated stores. Include a frozen tab on the actual prior build, a lost reply, interrupted publication and restart before and after commit. Never use a real learner library. |
| File and graph integrity | Exercise shared originals with independent frames, a draft-only image, orientation, unmarked rehearsal, older curriculum, unknown settings and nearly full storage. Compare keyed records, ordered values, relationships, SHA-256 and byte length after reopen. Reject dangling links, duplicate effects and partial restores. |
| Deployment and offline | Qualify real worker CSP, MIME, query assets and public allowlist on the local equivalent and Vercel candidate. Under network isolation cold-start the complete course, capture a photo, reopen and export. Preserve the previous complete offline edition through a failed upgrade. |
| Browsers and performance | Record Chromium, Firefox, WebKitGTK and restricted-storage results according to observed capability. Physical Safari/iOS and Android work is a linked follow-up. Compare 300 pages and a near-limit photo on a named runner. Record cold start, p95 interaction time, bytes and peak storage. |
| Rollout | Publish a same-origin rehearsal, a durable recovery build, a tested pause procedure and a permanent-origin smoke record. Verify zero acknowledged loss, dangling media or post-cutover legacy writes before expanding the rollout. |

Record exact commands, release/fixture hashes, OS/browser versions, counts, mismatches and recovery outcomes on each issue. CI starts with the existing JS and native tests and adds a committed browser storage suite. Run the browser matrix and repeat same-origin upgrades using a production-equivalent build. The existing paper-save smoke alone does not exercise this migration. [Current browser smoke](../web/tests/browser-smoke.mjs) · [Native/browser exchange fixtures](../crates/library/tests/web_exchange.rs)

## Parallel work and existing issues

Two issues can start immediately. Package the runtime and freeze the compatibility contract in parallel. After those land, worker, schema, recovery UI and legacy import work can use separate worktrees. Integrate on the agreed storage boundary. Review each slice against its failure paths, correct it, and record the passing normal-entry-point result before releasing dependents.

The 25 existing web persona issues keep their scopes and dependencies. Page editing, workshop records, draft backup and archive evolution should target the same storage API and validation rules as they land. Candidate freeze includes any released schema extensions. I-wr-archive owns the future expanded archive contract. I-opfs-interop proves compatibility for the schemas supported by the release. I-web-deploy gates production activation on a permanent origin. Its external ownership dependency leaves candidate and recovery testing runnable. I-wr-field-check coordinates device and accessibility evidence. [Web persona plan](reviews/2026-12-09-web-persona-plan.md) · [Permanent-origin deployment](WEB_RELEASE.md#connect-the-permanent-project)

## Milestones and issues

The live Relate graph holds claims and status. Each issue below has one primary milestone. Dependencies link deliverables that must be available to the next implementer. Provenance links in the tracker connect the work to the existing web and persona backlog.


### Load and coordinate one persistent browser graph

**M-opfs-runtime**. On the production-equivalent origin, two tabs access one persistent graph through a dedicated worker. A real probe distinguishes unsupported storage from lock contention. A paper lesson opens even when storage fails.

#### I-opfs-bundle

**Package the pinned browser engine and worker policy.** Pin @relate/relate-wasm 1.6.0 and its integrity. Ship its license, JS glue, nested imports, WASM and selected shared query text as same-origin static assets. Wire the reproducible build, Vercel input allowlist and local MIME types.

**Acceptance.** Two clean builds produce identical asset digests. Every runtime import resolves with production headers and application/wasm. Grant wasm-unsafe-eval on the dedicated worker response only. A real worker opens, writes and reopens a scratch graph. Inspect the public output for private data, test fixtures and native binaries.

#### I-opfs-broker

**Serialize commands and transfer the writer between tabs.** Use one dedicated worker per active owner with exclusive ownership across tabs, request IDs, protocol versions, session fencing and acknowledgments after commit. Forward reads through the owner. Handle sleep, lost messages and restart.

**Acceptance.** Two tabs can simultaneously read and submit distinct mutations. Pause/close the owner and race two successors. Exactly one acquires the store. Kill before commit and after commit/before reply, resend the same operation ID and verify zero lost acknowledged commands and zero duplicate effects. Stale-owner commands fail visibly.

Requires `I-opfs-bundle`.

#### I-opfs-availability

**Keep lessons and recovery usable when persistent storage fails.** Probe in a dedicated worker by opening, writing, closing, reopening and reading a uniquely named disposable OPFS store. Distinguish capability, contention, quota, permission and damage. Separate the public lesson path from private startup.

**Acceptance.** With OPFS missing, blocked or broken, a fresh profile can read a deep-linked lesson and print. No control reports a durable save. A busy writer retries or forwards. Quota/corruption preserves recoverable work and offers a labelled recovery route. Check keyboard focus and announcements. An unsupported profile does not silently create another writer or an in-memory sketchbook.

Requires `I-opfs-bundle`.

### Preserve sketchbook behavior on Relate and OPFS

**M-opfs-sketchbook**. The same synthetic inputs produce equivalent learner-visible records on both adapters. Capture, resume, teaching evidence, workshops and portfolio commands survive restart. Shared and draft-only photo bytes remain correct.

#### I-opfs-contract

**Capture the current browser contract and parity fixtures.** Inventory the public store API, consumers, record versions, revision and failure semantics. Freeze sanitized v1/v2 fixtures before changing the implementation. Establish a comparison reader that reports human-readable field and byte discrepancies.

**Acceptance.** Record expectations for empty, draft-only and 300-page mixed libraries plus a large-media fixture. Include per-draft versions, shared originals with different frames, ordered judgments/editions, legacy rehearsal, browser-only settings and unknown JSON settings. Run fixtures on the released adapter and save canonical manifests with hashes. No actual learner data.

#### I-opfs-schema

**Map records and transaction semantics to the graph.** Define versioned graph and catalog metadata, application IDs, uniqueness, revision, idempotency and active-generation lookup. Reuse applicable native parameterized Cypher. Define typed commands for JavaScript update callbacks, expected revisions and validation.

**Acceptance.** Replay all four native storage contract tests using the published WASM in a persistent worker. Verify missing matches and error envelopes roll back complete commands, repeated IDs match once, conflicting IDs fail, stale revisions fail and unsupported schemas open only for recovery. Document ownership of every fixture field including unknown settings.

Requires `I-opfs-contract`, `I-opfs-bundle`.

#### I-opfs-media

**Stage originals and reconcile interrupted photo writes.** Keep immutable content-addressed originals and draft photos in an app-owned OPFS media directory separate from engine files. Validate supported JPEG/PNG, hash, size, orientation and frame. Finish and verify durable bytes before publishing a graph reference.

**Acceptance.** Exercise portrait EXIF, per-page frames, files near the current 128 MiB limit, malformed and oversized files. Interrupt write, flush/close, graph publication and cleanup. No committed reference lacks its original, sharing creates one verified file, and cleanup keeps bytes referenced by any draft, active/retained generation or running export. Preserve shared data under quota errors.

Requires `I-opfs-schema`.

#### I-opfs-capture

**Save drawings and resume drafts through one transaction.** Implement draft create/update/discard, paper/photo saves, judgment updates and page reads through the broker. Validate the expected draft and previous judgment inside the transaction. Acknowledge only after the graph has committed.

**Acceptance.** Through the normal UI, reload a draft with its photo, caption and frame. Save it and verify one page, one judgment, draft removal and one logical revision change. Retry after a lost response and reject conflicting payloads and stale edits from a second tab. A rehearsal still allows a self-check and contributes zero skill evidence.

Requires `I-opfs-broker`, `I-opfs-media`.

#### I-opfs-learning

**Preserve learning progress, evidence and discovery.** Implement durable resume, lesson finishes, returns, reading preferences, skill lookup, search and comparison reads. Replace callback updates with serializable commands or version-checked retries. Preserve web-only and unrecognized settings.

**Acceptance.** Compare results for current and older curriculum versions, a missing practice_only flag, all judgment outcomes, overlapping criteria and study dates. The 300-page library returns the same order, search results, due practice and evidence. Reload and race two tabs changing learning state and preferences without lost updates.

Requires `I-opfs-schema`, `I-opfs-broker`.

#### I-opfs-workshops

**Preserve editions, reviews and workshop relationships.** Map current edition ordering, flows, reader notes, comparisons, project skills, tile/terrain records, coach exchange and revision links. Preserve ordered and unknown supplemental data through the new adapter.

**Acceptance.** Build and reorder an edition, record a reader or terrain trial, save a comparison and link a coach review to a revision. On reopen, compare all relationships and exact order with fixtures. Two-tab updates preserve both edits or report a conflict. Revalidate any persona-review features already integrated at candidate freeze.

Requires `I-opfs-schema`, `I-opfs-broker`.

### Transfer existing sketchbooks without losing acknowledged work

**M-opfs-migration**. A same-origin upgrade from released v1 and v2 fixtures publishes one verified destination, including active drafts. Old clients cannot accept late writes. Each interruption can resume or recover the source without presenting an empty replacement.

#### I-opfs-inventory

**Read legacy records and unfinished drafts losslessly.** Isolate legacy detection and raw reads for drawing-studio.sketchbook v1/v2. Inventory all five logical stores including optional v1 state and draft-owned Blobs. Support bounded batches and disk-space estimates before migration.

**Acceptance.** Read empty, absent, v1, v2, draft-only, mixed and corrupt/future-schema fixtures. Do not leave an empty legacy DB on a clean profile. Capture every key, order, UUID, edit version, original hash/length and source revision where present. Unsupported data yields actionable recovery before copying. Do not use completed-work export as the migration transport.

Requires `I-opfs-contract`.

#### I-opfs-fence

**Stop old cached clients from writing during handoff.** Preflight OPFS and space, then obtain exclusive legacy ownership before the final snapshot. Use a migration-only version upgrade above the shipped explicit IndexedDB v2 open or demonstrate equivalent exclusion. Preserve source records. Handle older bundles, service workers and frozen tabs.

**Acceptance.** Install the actual old bundle, edit from a second tab during upgrade and hold another old connection open. The UI explains a blocked handoff. Every old save already acknowledged appears in the final source. An offline old v2 client reopening after the fence cannot save or recreate a second writable library. On a formerly empty origin, start an obsolete bundle after the first OPFS save and verify it cannot initialize a parallel writable v2 store. A metadata-only fence at activation is permitted. Discovery alone leaves no database. An interrupted fence remains recoverable.

Requires `I-opfs-inventory`, `I-opfs-availability`, `I-opfs-broker`.

#### I-opfs-copy

**Populate a resumable, isolated Relate destination.** Copy a fenced source into an unpublished generation in bounded batches. Persist a journal with source identity, copy progress and schema versions. Use stable IDs and idempotent media staging. Keep all source stores readable.

**Acceptance.** Kill and reopen before and after each batch, including a draft-only image, two frames on a single original and unknown settings. Inject short writes and insufficient disk space. Resume without duplicate rows or media, preserve max supported attachments and verify that a partial or changed source cannot become authoritative.

Requires `I-opfs-fence`, `I-opfs-capture`, `I-opfs-learning`, `I-opfs-workshops`.

#### I-opfs-activate

**Verify and publish exactly one authoritative sketchbook.** Compare source and destination by canonical record, relationship, order and byte digest. Record source identity, revision and manifest. Publish the verified generation using a durable Relate catalog transaction. Route fresh installs and migrated profiles explicitly.

**Acceptance.** Close and reopen before validation, before and after the pointer commit, and before the success receipt. Exactly one complete generation is selected, including for an empty book. A single changed byte, missing draft or dangling edge blocks publication. Post-cutover saves survive restart. Missing/corrupt selector with existing data enters recovery without creating a blank library or reviving stale IndexedDB.

Requires `I-opfs-copy`.

#### I-opfs-rescue

**Recover existing work on unsupported or interrupted profiles.** Provide an accessible, local-only recovery path that opens a fenced or unfenced legacy source for reading. Distinguish the dated legacy copy from newer OPFS work. Allow the learner to export completed work and separately retain unfinished drafts/photos with a documented way to restore them.

**Acceptance.** With OPFS unavailable, export a legacy profile containing completed drawings and a photo draft. Recover original bytes, draft UUID, frame and text on a supported profile without promoting it to a finished page. Test cancellation, blocked migration, corrupt item diagnostics, low space and stale source labelling. After an OPFS-only save, simulate temporary loss of the backend and a corrupt selector. Preserve all evidence, offer export from a verifiably readable generation when possible, and explain when only retry or an independent backup can recover it. On restored capability recover the newer committed drawing. No hidden IndexedDB writer or unsupported success receipt.

Requires `I-opfs-inventory`, `I-opfs-availability`, `I-opfs-capture`.

### Keep browser and desktop archives interchangeable

**M-opfs-exchange**. Both native/browser round trips preserve IDs, ordered history, frames and original bytes. Invalid, stale or interrupted replacement leaves one complete, identifiable sketchbook.

#### I-opfs-snapshot

**Export a consistent logical sketchbook with its originals.** Implement the current .studio.json contract over a pinned graph generation and immutable media. Preserve the current completed-work export/draft policy and keep migration/recovery of drafts separate. Bound memory use and validate all media hashes.

**Acceptance.** Start an export, concurrently save or replace data and run cleanup. The result is entirely the initial generation/revision or the user gets a retry. Compare every exported page, frame, ordered history, settings key and original byte with the baseline; corrupt media produces a clear error. The native ZIP and the logical archive retain their existing purposes.

Requires `I-opfs-capture`, `I-opfs-learning`, `I-opfs-workshops`.

#### I-opfs-restore

**Restore by verifying and switching complete generations.** Validate the full archive into an isolated graph generation and durable media before replacing the current book. Check expected active generation/revision and draft policy under the writer lock at publish. Retain old data until a safe cleanup.

**Acceptance.** Reject future/corrupt archives, duplicate IDs, broken links, hash mismatches, stale previews and pending drafts under the applicable policy. Interrupt at each stage of a mixed-media replacement including final pointer commit. Reopen to the entire old or new library; pending edits, independent media and shared originals stay recoverable. Cancel before publish changes nothing.

Requires `I-opfs-snapshot`, `I-opfs-activate`.

#### I-opfs-interop

**Prove browser and native exchange in both directions.** Run the existing Rust/native fixture and an actual browser worker against both directions of .studio.json transfer. Keep native full ZIP restore and the v1 legacy paths covered. Include persona archive extensions that have shipped.

**Acceptance.** Run native → browser → native and browser → native → browser. Verify byte hashes, stable identity, per-page framing, chronological judgments, rehearsal exclusion, ordering, reviews, revision links and supplemental settings including unknown valid keys. Use pre-migration backups unchanged. Include a clear rejection for an explicitly unsupported future format.

Requires `I-opfs-restore`.

### Prove durability, browser behavior and offline use

**M-opfs-verification**. Committed CI runs the contract, browser, crash, quota, offline and interchange suites on disposable profiles. Publish repeatable timings, tested browser configurations, expected recovery paths and failure diagnostics.

#### I-opfs-faults

**Exercise crash, contention, quota and retry boundaries.** Add deterministic test hooks to the worker, migration and media harness on disposable data. Exercise worker termination, forced process exit during publication, lost replies, stale messages, low-space faults and startup reconciliation.

**Acceptance.** Run each named transition before/after, for paper and photo captures, draft edits, migration and restore. Verify zero missing acknowledged saves, duplicate IDs, broken references or altered bytes. In-flight outcome can be old or new but must be complete. Race 100 operations across two tabs, owner death and stale restore. Keep seed, phase and redacted diagnostics for reproducibility.

Requires `I-opfs-activate`, `I-opfs-restore`.

#### I-opfs-browsers

**Qualify capable browsers and the recovery-only experience.** Run a versioned browser matrix in disposable persistent profiles covering Chromium and Firefox on Linux and available WebKitGTK. Record actual successful durable probes, private/restricted mode behavior, permission denial and keyboard/screen-reader announcements.

**Acceptance.** For each engine produce a tested result: valid save/photo/reload/cold restart and second-tab ownership, or public lesson/print plus rescue and explicit unavailable saving. Distinguish unsupported backend from corruption, quota and held writer. Confirm no success receipts for volatile data. Automated capability injection supplements real runs. Record Safari/device observations separately.

Requires `I-opfs-rescue`, `I-opfs-activate`.

#### I-opfs-selector-recovery

Startup through Sketchbook classifies an unreadable marker, a missing catalog selector or a dangling pointer as damaged storage. The recovery action can export a verified publication, including drawings saved after migration. The Chromium regression opens the normal Sketchbook route in all three cases and checks that the 301st drawing survives.

#### I-opfs-offline

**Save, reopen and upgrade the sketchbook offline.** Pin a coherent worker, WASM, query set and shell with the versioned public service-worker cache. Avoid a synchronous engine fetch before teaching content can render. Keep all learner bytes out of Cache Storage, requests and logs.

**Acceptance.** Download the course, disable networking, start a fresh tab/process, save a photo and reopen. Interrupt both downloads and a service-worker update; inject corrupt bytes and a mixed worker/engine pair. The previous complete offline edition and sketchbook remain readable. Inspect request URLs, referrers, bodies, cache keys and values with distinctive synthetic IDs, captions and photos, including hard reload. New private page links keep UUIDs client-side. Normalize previously issued private paths on arrival and prevent onward propagation. The initial request for a previously issued URL already contains its path.

Requires `I-opfs-bundle`, `I-opfs-capture`, `I-opfs-fence`.

#### I-opfs-scale

**Measure storage overhead and interactive performance.** Benchmark the frozen 300-page and photo-heavy fixtures on a named runner with the current IndexedDB release and OPFS candidate. Measure public first lesson, worker start, list/search, save acknowledgment, migration/restore time, storage peak, memory and UI responsiveness.

**Acceptance.** Report median and p95 over at least 30 warm operations, plus five cold runs. On the same runner target p95 paper save and 300-page list/search within max(1.5× baseline, 250 ms). Public lesson rendering can complete while engine fetch is withheld. Record transfer/decoded WASM sizes, peak space for old and new copies, and success or recoverable quota error for a near-limit photo. Resolve budget misses or record an explicit product decision.

Requires `I-opfs-restore`, `I-opfs-learning`.

#### I-opfs-ci

**Make migration evidence repeatable from a clean checkout.** Add CI entry points for JS unit tests, real same-origin browser upgrades, native exchange hooks, the supported-browser matrix and fault injection. Keep production-equivalent headers and a released legacy artifact or fixture. Use synthetic profiles only.

**Acceptance.** One documented sequence builds the locked static bundle and reproduces the suites. CI records browser, OS, WASM hash, old and new build IDs, pass counts and public diagnostics. A deliberately broken hash, stale writer or partial publication fails the suite. Compare native pinned-engine storage results and verify zero private files in release artifacts.

Requires `I-opfs-faults`, `I-opfs-browsers`, `I-opfs-offline`, `I-opfs-scale`, `I-opfs-interop`.

### Switch the stable origin and retain a working recovery path

**M-opfs-release**. A verified Relate-capable build serves the permanent origin. A synthetic upgrade, recovery deployment and offline save pass. The release has a bounded legacy bridge and zero learner-data writes to IndexedDB after activation.

#### I-opfs-pause

Build enabled and paused editions from the same lockfile. The paused release lets an active OPFS sketchbook open and keeps the earlier store accessible to recovery when first-time activation is paused. Rehearse the two editions at one HTTPS origin and recover a partially copied 300-page book. [Operating procedure and release fingerprints](WEB_RELEASE.md#pause-and-resume-a-sketchbook-rollout)

#### I-opfs-candidate

**Rehearse cutover and roll-forward recovery on a stable test origin.** Serve the actual released IndexedDB build followed by the candidate at one isolated HTTPS origin with release headers. Exercise new, existing and long-offline clients. Prepare operating instructions, compatibility table, storage notice and rollback rehearsal.

**Acceptance.** Produce evidence for upgrade, blocked-browser recovery, offline save, old-tab fencing and forward recovery after the first OPFS-only save. Roll out a prior-compatible recovery build and find that save and its original. Verify disabling new migrations leaves existing OPFS books accessible. Instrument legacy access across fresh, dormant and upgraded profiles. Prove zero normal IndexedDB record writes, clean absent-source detection and fencing even when old code first opens after a new OPFS save. Verify fresh public paths, worker MIME/CSP, no private network requests and recovery copy retention.

Requires `I-opfs-ci` and the release switch and rehearsal fixture in `I-opfs-pause`.

#### I-opfs-rollout

**Activate the migration at the existing permanent origin.** After the permanent Vercel origin is connected, release to a limited cohort or controlled rollout, then expand on recorded checks. Once a profile activates OPFS, all builds must honor that persistent selection even if the rollout pauses. Keep a migration pause and Relate-capable recovery release. Learner photos, inventories and identifiers stay local.

**Acceptance.** At the stable production origin verify a disposable legacy cohort, a fresh cohort and an already-migrated cohort through entry, offline save, reopen and export. A wrong origin offers deliberate archive transfer. Pause on any acknowledged loss, split authority, broken original or unreadable upgraded book. Record release ID, scope, evidence and recovery build. Owner-dependent deployment stays distinct from engineering readiness.

Requires `I-opfs-candidate`, `I-web-deploy`. The owner deferred deployment on December 9. Resume on the permanent Vercel origin after the owner links the project.

#### I-opfs-retire

**Retire IndexedDB writes and define legacy retention.** Remove normal legacy write paths, fence stale code and keep the minimum compatibility reader/fence for dormant users. Document when a dated legacy copy can be reclaimed, what a rollback can read, site-data eviction, and how the learner can export or retry.

**Acceptance.** Instrument the API and scan release modules. New and migrated profiles effect zero learner-record writes to IndexedDB during normal use. Detection of absence leaves no legacy DB. Any legacy schema operation is isolated to migration coordination. Restore a never-migrated old profile after rollout; replay an obsolete offline tab. Cleanup cannot recreate a v2 writer, orphan a newer save or silently remove the only recoverable copy. Verify corrected help and release/storage docs.

Requires `I-opfs-rollout`. Code and synthetic evidence for the compatibility reader and writer fence are available in the candidate. The dormant production cohort and post-rollout retention decision wait for the owner’s rollout.

### Physical device follow-up

**M-qualification-followups**. Record device-specific evidence when hardware is available. This follow-up is independent of all six migration exits.

#### I-opfs-devices

**Verify OPFS cutover on physical Safari and mobile devices.** When devices are available, test actual macOS Safari, iOS Safari and Android browsers on a synthetic pre-upgrade library. Record app/browser/OS, settings, available space, interruptions and observed fallback. Coordinate accessibility observations with the existing field-check.

**Acceptance.** On each named configuration exercise same-origin upgrade with a pending photo draft, screen lock/background termination, relaunch, offline save/export, low-space recovery and public lesson access. Verify hashes and absence of split writers. Store observations and corrective issue IDs. Resume when a device, appropriate build and tester are available. Physical results qualify support claims and are independent of implementation exits.
