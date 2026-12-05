---
type: ADR
decided_by: Project owner
decided_on: 2026-12-03
decision_ref: Owner's answer to the planning coordinator on 2026-12-03 after reading the spike summary, recorded on issue I-a11y-decision; evidence in docs/evidence/a11y-spike.md
issue_ids:
  - I-journey-catalog
  - I-journey-easel
  - I-journey-reading
  - I-r2-populated-drawers
  - I-r2-comparison-reading
  - I-r2-evidence-reading
  - I-a11y-spike
  - I-a11y-decision
  - I-keyboard-exits
  - I-shell-frame
  - I-demo-player
  - I-gpui-upgrade
  - I-a11y-names
  - I-a11y-press-targets
  - I-audit-save-announcement
  - I-audit-corner-position
name: ADR-accessibility-architecture-e60c29ea
proposed_on: 2026-12-03
status: accepted
title: Settle the studio's path to assistive technology before adding custom-drawn features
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

Evidence (I-a11y-spike, 2026-12-03, macOS only): [a11y-spike.md](../../evidence/a11y-spike.md). On `gpui-pre` 0.3.15, the crates.io snapshot of Zed main's AccessKit support that gpui-component 0.12 uses (it needs Rust 1.100), a prototype exposed role, name and enabled state for every control, announced step changes, and let the record form be filled, saved and read back through accessibility actions alone; egui 0.38 and a wry web view did the same, while the studio on GPUI 0.2.2 exposes only its title bar and native menus. The studio compiles against `gpui-pre` after about 43 mechanical line changes but exposes nothing until each control is annotated, and VoiceOver and Orca were not checked, so the evidence moderately favours the upgrade on macOS tree evidence alone.

Outcome (2026-12-03): the project owner selected the GPUI upgrade. The studio moves to exact-pinned `gpui-pre` 0.3.15 and `gpui-component` 0.12.0 on Rust 1.100 before the one-window shell is built (`I-gpui-upgrade`), and every control is given a role and a name (`I-a11y-names`, then each view as it is touched). The owner removed VoiceOver listening and Orca testing from the spike, so the parts of the selection rule that say "without sight" and "on both platforms" were not tested. They remain conditions for claiming assistive-technology support, as stated above. The gate on the shell and the demonstration player lifts when the upgrade has landed. Revisit when an official `gpui` release carries this accessibility code, or if `gpui-pre` stops being published.


Linux qualification (2026-12-04, I-a11y-press-targets). A private Wayland and AT-SPI session exercised an offscreen catalogue row, the suggested study, an inactive-window menu action, an offscreen Bench tool control and the outline grid. The native event listener also received the record form's invalid-photo announcement. Studio controls in tools and sheets now preserve their visible placement across frames. Demonstration buttons dispatch their named action directly, and a grid press marks the selected point. A fully covered window's tree can remain at its last drawn frame until the desktop grants activation and redraw. [Native action record](../../../qa/ACCESSIBILITY.md#native-accessible-actions-4-december-2026-linux-wayland)

An installed Linux run paired Orca with native AT-SPI events at both text sizes. Exercising the sketchbook and photograph form identified repeated save feedback and silent corner movement. These behaviors are tracked under the existing native-accessibility decision. [Installed Orca verification](../../evidence/review-linux-accessibility.md)

In a compact window the drawer tools can yield the available height to the sheets. The alternate reading view follows a selection, a light-table comparison and its reveal state, or the selected skill and its supporting evidence. Both output paths identify the same saved studies. [Second studio review](../../reviews/2026-12-05-second-studio-review.md)

At doubled text the selected lesson launch remains in reach and the first pencil instruction precedes secondary timing details. An active workshop tool produces its own reading view using its current state and reveal rules. [Learning journey redesign](../../reviews/2026-12-05-learning-journey.md)
