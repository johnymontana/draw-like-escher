---
type: ADR
name: ADR-browser-opfs-6c5edaa4
title: Use Relate WASM on OPFS as the browser sketchbook
status: accepted
proposed_on: "2026-12-09"
decided_on: "2026-12-09"
decided_by: Project owner
decision_ref: "December 9 request to migrate away from IndexedDB and use Relate in the browser with OPFS. Delivery and verification are tracked in docs/WEB_OPFS_MIGRATION.md."
issue_ids: ["I-opfs-bundle","I-opfs-broker","I-opfs-availability","I-opfs-contract","I-opfs-schema","I-opfs-media","I-opfs-capture","I-opfs-learning","I-opfs-workshops","I-opfs-inventory","I-opfs-fence","I-opfs-copy","I-opfs-activate","I-opfs-rescue","I-opfs-snapshot","I-opfs-restore","I-opfs-interop","I-opfs-faults","I-opfs-browsers","I-opfs-offline","I-opfs-scale","I-opfs-ci","I-opfs-candidate","I-opfs-rollout","I-opfs-retire","I-opfs-devices","I-opfs-pause","I-opfs-selector-recovery"]
SUPERSEDES:
  - "[[ADR/ADR-browser-library-2a79cc96]]"
REFINES:
  - "[[ADR/ADR-learner-library-e4fb4238]]"
  - "[[ADR/ADR-web-distribution-861c41fe]]"
RELATES_TO:
  - "[[ADR/ADR-derived-media-97a39966]]"
  - "[[ADR/ADR-page-stewardship-b603f789]]"
  - "[[ADR/ADR-workshop-records-e51d9432]]"
---

## Decision

The owner selected Relate WASM using the browser’s Origin Private File System as the authoritative learner library. Begin qualification with the published 1.6.0 package. Keep records on the learner’s device, the native library on its existing engine, and the versioned logical sketchbook exchange across editions. The production web app uses IndexedDB until a verified cutover. [Migration plan and success criteria](../../WEB_OPFS_MIGRATION.md)

## Evidence and trade-offs

The four native storage contract tests passed against the published WASM package in a persistent Chromium worker. Its explicit transactions can commit a drawing, criterion, judgment and media reference together. Exclusive ownership of the persistent store prevents a second tab opening its own reader. A photo blob lives outside the graph transaction. The installed Linux WebKitGTK configuration ran Relate in memory but could not open durable OPFS. These observations determine what the migration must prove. [Dated browser evaluation](ADR-browser-library-2a79cc96.md) · [Relate 1.6.0 release](https://github.com/relatedb/relate/releases/tag/v1.6.0)

## Implementation and evidence required

Use a dedicated worker, one writer across tabs, recoverable operation IDs and version-checked transactions. Stage and verify original photo files in a separate app-owned OPFS directory before linking them. Keep a single durable selector for the active generation. A recovery build must be able to read new work after cutover. Unsupported storage should leave lessons and printing accessible and provide a way to recover existing work. A silent fallback to a writable legacy or in-memory sketchbook would allow two conflicting histories.

The legacy bridge fences old clients and reads existing records, including draft-only photos. New or migrated books use OPFS for all normal learner mutations. The deployed offline course continues to use its public asset cache. Keep private sketchbook data out of network requests and service-worker caches. Avoid erasing source data on migration or automatically selecting a stale copy if the destination fails to open.

The implementation team must demonstrate crash recovery, media integrity, multi-tab handoff, resumable v1/v2 migration, both desktop exchange directions, offline startup and tested browser behavior on disposable profiles. Record supported configurations from measurements. Hardware-dependent observations remain in the qualification milestone. The permanent-origin rollout has its own dependency on Vercel project ownership. [Release verification](../../WEB_OPFS_MIGRATION.md#verification-and-release-evidence)

## Candidate qualification on December 9, 2026

The candidate runs the locked Relate 1.6.0 engine on OPFS in a dedicated worker. Normal Chromium and Firefox profiles retained drawings and original photo bytes across full restarts. Firefox private browsing and the tested WebKitGTK build exposed lessons, printing and recovery when a durable sketchbook could not open. Native Relate 1.5 and the web candidate exchanged logical archives in both directions. The 300-page workloads passed the 250 ms interaction budget. [Browser results and release procedure](../../WEB_RELEASE.md) · [Storage measurements](../../evidence/browser-storage-performance.md)

At one disposable HTTPS origin, the released IndexedDB application upgraded to the enabled candidate and then to a recovery edition built from the same commit. Pausing before activation preserved the previous database version. Pausing after activation preserved the new drawing and its exact photo bytes. An interrupted copy could export all 300 original pages and the unfinished photo draft before resuming. The owner deferred permanent Vercel deployment and its production checks on December 9. [Deployment and deferred gates](../../WEB_OPFS_MIGRATION.md#i-opfs-rollout)
