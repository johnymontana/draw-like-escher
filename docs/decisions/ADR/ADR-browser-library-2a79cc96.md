---
type: ADR
name: ADR-browser-library-2a79cc96
title: Store browser drawings atomically on device and exchange logical archives
status: superseded
proposed_on: "2026-12-06"
decided_on: "2026-12-09"
decided_by: Project owner
decision_ref: "December 9 owner direction to migrate the web application to Relate on OPFS. See ADR-browser-opfs-6c5edaa4."
issue_ids: ["I-web-capture","I-web-sketch","I-web-edition","I-web-projects","I-web-coach","I-web-verify"]
---
## Context

The native sketchbook commits a drawing and its learning relationships transactionally. Learners must retain authorship, photos and prior judgments through a retry, a reload and a transfer to another platform.

## Implementation choice and alternatives

Use IndexedDB transactions for browser records and original image blobs. Share versioned logical interchange with the native library, which continues to use Relate and its full backup. The December 6 proposal cited per-statement commits and a single open persistent handle in the browser binding available at the time. Relate 1.6.0 changes the transaction assessment below. Hosting a learner database would require identity, synchronization and an explicit policy for transmitting drawings. The current design keeps these data local.

## Review and verification

The storage implementation should verify successful and interrupted imports, validation before changes, second-tab behavior, hash and identity preservation, chronological evidence and a native/browser round trip. An offline download protects lesson assets; browser storage policies can still remove local site data. Export gives the learner an independent copy. This proposal described the shipped IndexedDB design. The owner subsequently selected Relate on OPFS for its replacement. [Native storage contract](../../../crates/library/STORAGE.md) · [Replacement decision](ADR-browser-opfs-6c5edaa4.md)

## Implementation evidence

A disposable 300-page sketchbook migrated and reopened successfully. Chromium preserved record identity across concurrent tabs and a failed transaction. Native and browser archives restored the original photo bytes, framing and judgment history. The native ZIP format remains available on desktop. [Browser and native parity results](../../WEB_RELEASE.md#parity-verification)

## December 9 reassessment with Relate 1.6.0

The published `@relate/relate-wasm@1.6.0` exposes `begin()`, `commit()` and `rollback()`. A dedicated worker can apply the native sketchbook’s parameterized Cypher statements in one transaction in the browser’s Origin Private File System (OPFS). This makes sharing the native save and evidence queries a practical reason to consider Relate. [Tagged release](https://github.com/relatedb/relate/releases/tag/v1.6.0) · [Versioned WASM specification](https://github.com/relatedb/relate/blob/v1.6.0/docs/api/wasm/spec.md)

| Check on disposable data | Result |
| --- | --- |
| Native sketchbook queries in Chromium 158 | All four existing storage contract tests passed through a dedicated worker using the published package. The test adapter mapped transaction commands to the WASM methods and reopened the persistent store between calls. The cases covered duplicate and conflicting saves, rollback, versioned prompts, skill and project lookups, media references, resume state and a one-time judgment update. [Contract tests](../../../crates/library/tests/test_contract.py) |
| Worker loss and restart in Chromium | An acknowledged drawing and judgment survived worker termination and a browser restart. A second drawing was visible inside its open transaction and disappeared when the worker was terminated. A statement error prevented commit until rollback. |
| Two tabs in Chromium | The second tab could open neither a writer nor a read-only handle on the same store while the first worker held it. After the owner tab closed, the second tab acquired the store and read the committed data. |
| Linux WebKitGTK 2.54.1 | In a fresh, persistent profile on localhost, in-memory Relate worked and IndexedDB round-tripped a blob. The dedicated worker could not open durable Relate. Enabling the experimental file APIs exposed more methods, but opening the store still failed. A prototype should try opening a disposable store before choosing a backend. Safari and Firefox need separate verification. |
| Vercel content security policy in Chromium | Serving the worker with the repository’s production headers locally blocked WASM compilation. Adding `'wasm-unsafe-eval'` to `script-src` on the worker response alone let the worker open OPFS and query it. The package’s WASM file is 9.51 MB uncompressed. A prototype should load it on demand and include it in offline verification. [Deployment headers](../../../vercel.json) |

**Recommendation at the time of the evaluation.** Keep IndexedDB as the production sketchbook. A worthwhile next experiment is a copy of an existing sketchbook backed by Relate. Route both tabs through one writer and take over when its tab closes. The current save commits the original photo blob, page, draft removal and revision together. A graph transaction can cover those records and a photo digest, but cannot also commit an external blob. Stage and verify each original before publishing its graph reference, then reconcile interrupted saves on reopen. Desktop already uses this ordering. [Browser save and restore](../../../web/library-store.js) · [Native media staging](../../../crates/library/src/media.rs)

Use the same 300-page library and mixed-media desktop exchange fixture to compare the two implementations. Verify concurrent edits and stale restore previews, interrupt saves and restores between the photo write and graph commit, inject a quota failure, and check the original bytes after reopening. A switch would also need an interruption-safe migration of existing IndexedDB sketchbooks and offline startup on supported browsers. The engine checks above exercised synthetic records and media references. They did not exercise a full photo migration or interrupt a commit while it was being written.
