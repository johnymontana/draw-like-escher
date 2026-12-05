---
type: ADR
decided_by: Project owner
decided_on: 2026-12-03
decision_ref: Owner's answer to the planning coordinator on 2026-12-03 after viewing the three-look comparison built on branch issue/identity-preview, recorded on issue I-visual-identity-decision
issue_ids:
  - I-design-tokens
  - I-visual-identity-decision
  - I-visual-identity
  - I-state-contrast
  - I-themes
  - I-app-icon
  - I-dec-bench-previews
  - I-identity-finish
name: ADR-visual-system-097c2625
proposed_on: 2026-12-03
status: accepted
title: Adopt design tokens with a bench, paper, graphite, blue and sanguine identity
REFINES:
  - "[[ADR/ADR-offline-studio-5cb7ce60]]"
---

## Context

The studio's views hold 43 distinct hard-coded hex colours, including three greens and three inks defined per file. The only bundled typeface is Liberation Serif, paired with the system sans. There is one light theme. Body text has good contrast, at 12.68:1, but state and boundaries do not: button borders are 1.59:1 on the paper background, input edges 1.10:1 and selected chips 1.16:1. Start and end marks in the tile and terrain tools differ by hue alone. Captions at 14 px are too small to read from the drawing position.

The redesign plan asks for a studio that reads as lit sheets on a bench, with daylight, dim and high-contrast themes. [Palette and materials](../../../STUDIO_REDESIGN_PLAN.md#palette-and-materials) · [Type](../../../STUDIO_REDESIGN_PLAN.md#type)

## Options considered

Keep the sage green and Liberation Serif, and move them into tokens. This preserves the current look and fixes the scattered literals. It leaves colour without a stated meaning and keeps a text face that was not chosen for reading at a distance.

Adopt a new identity built from tokens, in which each accent has one meaning and each typeface has one job.

## Decision and rationale

We propose two steps. The first needs no decision about appearance: move colour, type, spacing and radii into one token module with today's values, so that no view holds a literal.

The second sets the token values to a new identity.

- **Grounds.** A mid-tone bench (`#C9C6BE`, dim `#171614`) with paper sheets on it (`#FBF8F1`, dim `#E6DFCF`). Paper on bench is only 1.61:1, so every sheet has a graphite hairline edge.
- **Graphite scale** for text and rules. `#1E1E1D` and `#3B3A38` reach 15.73:1 and 10.71:1 on paper. `#5F5E5A` reaches 6.12:1 for secondary text. `#8A8883` is 3.34:1 and is for rules only.
- **Construction blue** (`#1F6FA8`, dim `#7DB9E0`) means the studio is showing something: guides, overlays, focus. It is 5.08:1 on paper.
- **Sanguine** (`#B5432A`, dim `#E0714F`) means the learner did it: their marks, revisions and time. It is 5.21:1 on paper.
- **Type.** Newsreader Display for lesson and plate titles, Atkinson Hyperlegible for instructions and controls, IBM Plex Mono for dates, page references, timers and keycaps. All are published under the SIL Open Font License.
- **Rules.** Accent-coloured text appears only on paper, because both accents fall to about 3.2:1 on the bench. State is never colour alone. Text meets 4.5:1 and every boundary, selection and focus indicator meets 3:1 in every theme.

The contrast ratios above were computed from these hex values. Giving each accent one meaning lets colour teach: blue is the studio, sanguine is the learner. Atkinson Hyperlegible is designed for letter differentiation, which suits a screen read from the paper. The choice affects every view, the package notices, and the app icon.

## Consequences and verification

The sage green and Liberation Serif are retired, which discards the only identity the app has. Three font families and their licence files are added to the bundle, and the package assembler must ship each notice. Lesson art has a baked paper colour, so plates remain lit sheets in the dim theme, and the dim theme needs darker accents for marks drawn on a sheet: the daylight accents fall to about 4.1:1 on dim paper.

Verify with a contrast table computed from the tokens for all three themes, a greyscale capture in which every state remains distinguishable, and an offline launch of the installed bundle on both platforms with the fonts present. Confirm each font's licence file when bundling. Revisit if learners in the pilot find the bench ground tiring, or if the project owner prefers to keep the current identity, in which case only the token step and the contrast repairs proceed.

## Amendments after the preview (2026-12-03)

A preview built on a throwaway branch (`issue/identity-preview`) showed ten screens in the current look, the proposed daylight look and the proposed dim look, with contrast computed for 98 pairs in each. Daylight passed every pair. Dim failed twelve. The project owner saw the comparison and decided on the daylight look only. These amendments replace the text above where they differ.

- **Scope.** This decision covers the daylight look. The dim and high-contrast themes are not decided here. They are redesigned under issue `I-themes` and return to the project owner as their own preview. The dim values above are a starting point only: as written, the dim accents reach 1.60:1 and 2.38:1 on dim paper, and one control style cannot serve both the dark bench and the light sheet.
- **Lines on the bench.** Sheet edges, dividers and control borders that sit on the bench use `#5F5E5A`. The rule colour `#8A8883` is 2.07:1 on the bench and stays for rules on paper.
- **Text on the bench.** Secondary text stays on paper, like accent text: `#5F5E5A` is 3.80:1 on the bench. Header and footer links on the bench are graphite.
- **Main action and selection.** The one primary action and a selected control are graphite with cream text. Sanguine is not used for a pressed state, where it read as a warning.
- **Type.** The display face is published as `Newsreader 72pt`, which is the family this decision means by Newsreader Display. IBM Plex Mono is limited to keycaps, timers and dates. It is not used for the step line, which it wrapped in the instruction column.

Open points for the implementation issue `I-visual-identity`, which this decision does not settle: how blue and sanguine apply when the studio points at a learner's mistake or draws a reference line that is not the learner's mark; the fill of text fields; and lesson art, which keeps its baked paper colour and the earlier green until it is repainted.

Outcome (2026-12-03): accepted by the project owner for the daylight look with the amendments above.

## Open points settled in the implementation (I-visual-identity, 2026-12-03)

These are implementation choices under the accepted decision, recorded in `crates/studio/src/theme.rs` and checked by the contrast table in `qa/CONTRAST.md`.

- **When the studio points at a mistake or draws a reference line, it is blue.** Blue is everything the studio shows: guides, reference lines, overlays, crossings checks and the unmatched seams of a tile. Mistakes are told apart from the guides by weight or shape, never by a third colour: an unmatched seam is a heavier line than the tile edge, and a survey check is a diagonal cross. A reference line is thinner than the angle line beside it. The learner's own marks, rings, routes and revisions are sanguine. Keyboard cursors on a canvas are the blue focus colour. Learner-facing text names marks by shape, not colour.
- **Text fields are filled white** (`FIELD_FILL`, `#FFFFFF`), so a field reads as a slot in the sheet. The edge is graphite `#5F5E5A`, 6.49:1 against white and 6.12:1 against the sheet.
- **Lesson art is shown as painted.** Plates keep their baked paper colour and the earlier green until they are repainted. The studio frames a plate as a sheet with a graphite edge and does not tint it.
- **Printed pages are unchanged.** The print, drill, atlas and reading stylesheets keep their earlier palette and faces. The decision covers the screen.

## Dim and high-contrast looks (2026-12-04)

Outcome (2026-12-04): the project owner saw the comparison built under `I-themes` (real captures of 18 screens in each look, with 96 contrast pairs passing in every look) and accepted both looks as shown. In the dim look the sheets go dark with the bench and lesson plates stay lit paper. The high-contrast look is black ink on white sheets on a light grey bench, with text at 7:1 or better. Daylight stays the default look. The learner chooses a look under Display, where Match system is one of the choices; the studio does not follow the system's appearance unless the learner picks it. The values live in `crates/studio/src/theme.rs` behind `theme::rgb(role)` and are checked by `qa/CONTRAST.md`. Linux, a Mac in dark appearance with Match system, and the in-window menu's colours in the two new looks have not been checked.


Implementation record (2026-12-04, I-identity-finish). The room rail, reference zoom, lamp and More tray use the bundled studio glyphs alongside their named labels. The asset provider also resolves the component library’s default Lucide icons, including the close button, menu check and submenu chevron. Native Wayland captures at 100% and 200% text show the icons and their labels. Use the smoke driver's `--grayscale` switch with any screen sequence to capture each state in grayscale. [Color and grayscale comparison](../../evidence/studio/identity-controls.webp)

Construction blue now outlines the repeated tiles. Sanguine marks their chosen grid points. The example terrain transect is blue, a learner-drawn transect is sanguine, and ticks the learner places on either are sanguine. Endpoint rings and squares, lettered points, and heavier seam lines distinguish the marks by shape and weight. Recovered drafts present full-contrast fields named as read only. An AT-SPI SetTextContents request returned success, but the recorded notebook value remained 4 on readback. Field edge contrast against the locked fill is 5.46:1 in daylight, 3.48:1 in dim and 16.83:1 in high contrast. Text contrast is 14.02:1, 10.16:1 and 16.83:1 respectively. The design judgement of an independent reviewer remains an external follow-up. [Computed contrast table](../../../qa/CONTRAST.md)

The Bench uses drawings from installed lessons to introduce the tile, terrain and paper-screen tools. Each tool is one named keyboard stop. The gallery stacks as type grows. Very short, narrow windows give the name and pencil task the available space, and packs with fewer images can use the tools through the same controls. [Cross-functional review](../../reviews/2026-12-05-studio.md)
