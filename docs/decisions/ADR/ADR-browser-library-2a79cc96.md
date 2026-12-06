---
type: ADR
name: ADR-browser-library-2a79cc96
title: Store browser drawings atomically on device and exchange logical archives
status: proposed
proposed_on: "2026-12-06"
issue_ids: ["I-web-capture","I-web-sketch","I-web-edition","I-web-projects","I-web-coach","I-web-verify"]
---
## Context

The native sketchbook commits a drawing and its learning relationships transactionally. Learners must retain authorship, photos and prior judgments through a retry, a reload and a transfer to another platform.

## Implementation choice and alternatives

Use IndexedDB transactions for browser records and original image blobs. Share versioned logical interchange with the native library, which continues to use Relate and its full backup. A browser Relate worker could run many of the native Cypher queries, but its documented API commits each statement separately and permits one open store handle. Supporting the native multi-statement save would require a separate recovery protocol. Hosting a learner database would require identity, synchronization and an explicit policy for transmitting drawings. The current design keeps these data local. [Relate browser transactions](https://relatedb.ai/docs/reference/api/wasm/#transactions)

## Review and verification

The storage implementation should verify successful and interrupted imports, validation before changes, second-tab behavior, hash and identity preservation, chronological evidence and a native/browser round trip. An offline download protects lesson assets; browser storage policies can still remove local site data. Export gives the learner an independent copy. This technical proposal awaits owner review. [Native storage contract](../../../crates/library/STORAGE.md)

## Implementation evidence

A disposable 300-page sketchbook migrated and reopened successfully. Chromium preserved record identity across concurrent tabs and a failed transaction. Native and browser archives restored the original photo bytes, framing and judgment history. The native ZIP format remains available on desktop. [Browser and native parity results](../../WEB_RELEASE.md#parity-verification)
