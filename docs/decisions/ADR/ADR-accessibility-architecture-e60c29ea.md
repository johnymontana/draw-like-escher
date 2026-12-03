---
type: ADR
name: ADR-accessibility-architecture-e60c29ea
title: "Settle the studio's path to assistive technology before adding custom-drawn features"
status: proposed
proposed_on: "2026-12-03"
issue_ids: ["I-a11y-spike", "I-a11y-decision", "I-keyboard-exits", "I-shell-frame", "I-demo-player"]
RELATES_TO:
  - "[[ADR/ADR-offline-studio-5cb7ce60]]"
---

## Context

The core release must give assistive technology access to instructions on both platforms. The pinned GPUI 0.2.2 has no accessibility tree: a search of its source finds no AccessKit or platform accessibility bridge, and on macOS the running studio exposes only the title bar and its buttons. The current answer is the F1 view, which writes one lesson to HTML and opens it in a browser. That view is a transcript. A learner cannot choose a lesson, record a drawing or run a tool from it.

The redesign plan adds a one-window shell, a canvas-drawn demonstration player, a light table and several custom controls. Each custom-drawn control added on a framework without a tree raises the cost of making the studio accessible later. No reviewer could check, offline, whether a newer GPUI release exposes a tree. [Persona reviews](../../../STUDIO_REDESIGN_PLAN.md#persona-reviews) · [What GPUI makes possible](../../../STUDIO_REDESIGN_PLAN.md#what-gpui-makes-possible)

## Options considered

Stay on the pinned GPUI. Keep the HTML transcript, require a text equivalent in the lesson pack for every visual, and accept that screen-reader and voice-control users cannot operate the studio. This costs nothing now and leaves the core release's assistive-technology criterion unmet for operation.

Upgrade GPUI, if a newer release exposes an accessibility tree. This keeps the Rust and GPUI choice. Both crates are exact-pinned and pre-1.0, so an upgrade has its own migration cost and may not deliver a usable tree.

Move the interface to a toolkit with a working tree, such as an AccessKit-backed toolkit or a local web view over the existing curriculum and library crates. This gives real assistive-technology support and discards the current views. It would replace part of the accepted offline-studio decision.

Write platform accessibility bridges by hand over the existing views. This means two platform codebases working against a framework that owns the window, and it is the least credible option.

## Decision and rationale

We propose a gate and a selection rule, with the selection made from evidence.

The gate: the one-window shell and every new canvas-drawn interactive feature wait for this decision. Work that only repairs existing views proceeds.

The evidence: issue `I-a11y-spike` builds one lesson step and the record form on the newest GPUI release and on one toolkit with a working tree, and tests both with VoiceOver and Orca.

The selection rule: choose the GPUI upgrade if its tree exposes role, name and state for every control, announces a step change, and lets a person complete the record form without sight on both platforms. Otherwise weigh a toolkit change against staying, with the measured migration cost in hand. A toolkit change needs its own proposal that supersedes the offline-studio decision.

Until the decision, the F1 view is named "Reading view", every new visual carries an authored text equivalent in the pack, and every existing window is made keyboard-operable.

This order fits the constraint that matters most: the redesign multiplies custom-drawn surface, so the cheapest moment to choose is before it is built. It affects every implementer of the shell and the demonstration player, and learners who use a screen reader, voice control or switch access.

## Consequences and verification

The shell and the demonstration player start later than they otherwise could. Repairs to the lesson player, tokens, the action layer and content work are not delayed.

Whatever is chosen, support may be claimed only when, on both platforms, every control exposes role, name, state and value; step changes, saves and errors are announced; and screen-reader users complete the core loop without sight: choose a lesson, step through it, record a drawing with a photo, compare two attempts, and back up.

Revisit if the spike shows that neither alternative is workable within the project's means. In that case record staying on GPUI as an explicit, bounded limitation in the supported-configurations record.

Evidence (I-a11y-spike, 2026-12-03, macOS only): [a11y-spike.md](../evidence/a11y-spike.md). On `gpui-pre` 0.3.15, the crates.io snapshot of Zed main's AccessKit support that gpui-component 0.12 uses (it needs Rust 1.100), a prototype exposed role, name and enabled state for every control, announced step changes, and let the record form be filled, saved and read back through accessibility actions alone; egui 0.38 and a wry web view did the same, while the studio on GPUI 0.2.2 exposes only its title bar and native menus. The studio compiles against `gpui-pre` after about 43 mechanical line changes but exposes nothing until each control is annotated, and VoiceOver and Orca were not checked, so the evidence moderately favours the upgrade on macOS tree evidence alone.
