---
type: ADR
name: ADR-web-distribution-861c41fe
title: Publish the full curriculum on Vercel alongside the native applications
status: accepted
proposed_on: "2026-12-06"
decided_on: "2026-12-06"
decided_by: Project owner
decision_ref: "December 6 request for a full Vercel web version alongside Linux and macOS; docs/WEB_STUDIO_PLAN.md"
issue_ids: ["I-web-assets","I-web-shell","I-web-offline","I-web-player","I-web-path","I-web-reference","I-web-geometry","I-web-projects","I-web-coach","I-web-deploy","I-web-verify"]
---
## Context

A learner should be able to open the same exercise from a link, print its paper materials, and continue to use a downloaded course offline. The existing pack is authored once. The native shell owns OS windows, keyboard dispatch, file pickers and a local worker. The earlier offline studio decision establishes on-device study and review as a product constraint.

## Options and decision

The owner requested a full third distribution on Vercel. A static web build can serve this curriculum without maintaining accounts or processing private photos. The implementation uses a semantic DOM interface with the same stable lesson IDs, art and exercise text. A GPUI WebAssembly facade would offer source reuse in the views, but its documented showcase scope leaves full-application input and accessibility to each product. Server-rendering every interaction would move progress and potentially learner media off device. Keep the native entry points and build in the existing repository. [GPUI browser guide](https://gpui-kit.com/docs/webassembly/)

## Verification

Qualify normal routes in a real browser, including deep links, keyboard, touch-size controls, reduced motion, subjects in reading views, offline checks and the desktop-only installation of optional model weights. Verify headers and rendered contents at the Vercel URL. [Implementation plan](../../WEB_STUDIO_PLAN.md)

A clean source checkout produced the same SHA-256 inventory as the integrated checkout. The release contains 38 lessons, 251 guided steps and 38 independent prompts. Chromium also recovered a previously downloaded course after an interrupted update and opened a newly updated exercise offline. [Release verification](../../WEB_RELEASE.md#parity-verification)
