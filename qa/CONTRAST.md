# Contrast table

<!-- Generated from crates/studio/src/theme.rs. Regenerate with:
     UPDATE_CONTRAST_TABLE=1 cargo test --locked --offline -p drawing-studio contrast -->

Every pair the studio draws, with its WCAG 2.2 contrast ratio computed from the tokens in `theme.rs` (relative luminance of sRGB). Text must reach 4.5:1 (1.4.3). Boundaries, selection, focus indicators and marks in the drawing tools must reach 3:1 (1.4.11). A test fails when any pair falls short or this file is stale.

The focus ring is 2 px of `FOCUS_RING` drawn outside the control with a 1 px `FOCUS_HALO` edge on each side, so its neighbours are always the halo. The tile, terrain and guides cursors are 3 px strokes over a halo. Start and end marks differ by shape or letter as well as colour: the tile grid writes S and E on its first and latest points, and the terrain plan draws a ring at the start, a square at the end, filled dots for the learner's ticks and diagonal crosses for the others.

| Kind | Foreground | Background | Ratio | Minimum | Where |
| --- | --- | --- | --- | --- | --- |
| Text | `TEXT` #262e2a | `SURFACE` #f7f4ec | 12.68:1 | 4.5:1 | Body text in the lesson, desk and print windows |
| Text | `TEXT` #262e2a | `SURFACE_STAGE` #ede9df | 11.50:1 | 4.5:1 | Lesson close text on the stage |
| Text | `TEXT` #262e2a | `HOVER_CONTROL` #e9e7df | 11.26:1 | 4.5:1 | Secondary lesson control label under the pointer |
| Text | `TEXT` #262e2a | `FOCUS_FILL` #d9e9ff | 11.32:1 | 4.5:1 | Photo drop area while a file is held over it |
| Text | `TEXT_ARCHIVE` #253b30 | `SURFACE_ARCHIVE` #faf8f2 | 11.32:1 | 4.5:1 | Sketchbook archive window |
| Text | `TEXT_REVIEW` #303c35 | `SURFACE` #f7f4ec | 10.48:1 | 4.5:1 | Drawing review and revision review windows |
| Text | `TEXT_TOOL` #303a32 | `SURFACE` #f7f4ec | 10.75:1 | 4.5:1 | Paper screens and terrain windows |
| Text | `TEXT_TOOL` #303a32 | `SURFACE_CARD` #fffef8 | 11.70:1 | 4.5:1 | Text on a paper screen card |
| Text | `TEXT_GUIDES` #2d392e | `SURFACE` #f7f4ec | 11.00:1 | 4.5:1 | Comparison guides window |
| Text | `TEXT_SUGGESTIONS` #303b33 | `SURFACE` #f7f4ec | 10.62:1 | 4.5:1 | Practice suggestions window |
| Text | `TEXT_TILE` #35423b | `SURFACE` #f7f4ec | 9.58:1 | 4.5:1 | Tile tool |
| Text | `ACCENT` #365d4d | `SURFACE` #f7f4ec | 6.75:1 | 4.5:1 | Links, labels and desk control labels |
| Text | `ACCENT` #365d4d | `SURFACE_STAGE` #ede9df | 6.12:1 | 4.5:1 | Labels on the lesson stage |
| Text | `ACCENT` #365d4d | `HOVER_DESK_CONTROL` #e5e7de | 5.94:1 | 4.5:1 | Desk control label under the pointer |
| Text | `ACCENT` #365d4d | `HOVER_ROW` #e4e8df | 5.97:1 | 4.5:1 | Catalogue row under the pointer |
| Text | `ON_ACCENT` #ffffff | `ACCENT` #365d4d | 7.42:1 | 4.5:1 | Primary action label |
| Text | `ON_ACCENT` #ffffff | `ACCENT_HOVER` #274637 | 10.41:1 | 4.5:1 | Primary action label under the pointer |
| Text | `ON_SELECTED` #ffffff | `SELECTED` #365d4d | 7.42:1 | 4.5:1 | Selected row, chip or prediction |
| Text | `ACCENT_REVIEW_LINK` #356353 | `SURFACE` #f7f4ec | 6.24:1 | 4.5:1 | Action links in the drawing review window |
| Text | `ACCENT_CARD_LABEL` #346449 | `SURFACE_CARD` #fffef8 | 6.78:1 | 4.5:1 | Card labels on the paper screens |
| Text | `GUIDE_CONSTRUCTION` #205b42 | `SURFACE` #f7f4ec | 7.25:1 | 4.5:1 | Point letters A, B and C over the image |
| Text | `GRID_MARK_TEXT` #ffffff | `GRID_FIRST_POINT` #6a2b1c | 10.63:1 | 4.5:1 | Start letter on the first tile point |
| Text | `GRID_MARK_TEXT` #ffffff | `GRID_POINT` #2a4436 | 10.61:1 | 4.5:1 | End letter on the latest tile point |
| Text | `LAMP_TEXT` #d8d4ca | `LAMP_BENCH` #171614 | 12.22:1 | 4.5:1 | Lamp mode labels |
| Text | `LAMP_TEXT` #d8d4ca | `LAMP_HOVER` #2a2825 | 9.93:1 | 4.5:1 | Lamp mode label under the pointer |
| Boundary | `BORDER` #828477 | `SURFACE` #f7f4ec | 3.46:1 | 3:1 | Control borders and dividers in the lesson and desk |
| Boundary | `BORDER` #828477 | `SURFACE_STAGE` #ede9df | 3.14:1 | 3:1 | Lesson close controls on the stage |
| Boundary | `BORDER` #828477 | `SURFACE_CARD` #fffef8 | 3.77:1 | 3:1 | Controls on a paper screen card |
| Boundary | `BORDER_ARCHIVE` #828477 | `SURFACE_ARCHIVE` #faf8f2 | 3.58:1 | 3:1 | Sketchbook archive controls |
| Boundary | `BORDER_REVIEW` #828477 | `SURFACE` #f7f4ec | 3.46:1 | 3:1 | Review window controls and section rules |
| Boundary | `BORDER_REVIEW_CONTROL` #828477 | `SURFACE` #f7f4ec | 3.46:1 | 3:1 | Drawing review controls |
| Boundary | `BORDER_SCREENS_CONTROL` #828477 | `SURFACE` #f7f4ec | 3.46:1 | 3:1 | Paper screen controls |
| Boundary | `BORDER_CARD` #828477 | `SURFACE` #f7f4ec | 3.46:1 | 3:1 | Edge of a paper screen card |
| Boundary | `BORDER_GUIDES_CONTROL` #828477 | `SURFACE` #f7f4ec | 3.46:1 | 3:1 | Comparison guides controls |
| Boundary | `BORDER_TERRAIN_CONTROL` #828477 | `SURFACE` #f7f4ec | 3.46:1 | 3:1 | Terrain tool controls |
| Boundary | `BORDER_TILE_CONTROL` #828477 | `SURFACE` #f7f4ec | 3.46:1 | 3:1 | Tile tool controls |
| Boundary | `BORDER_SUGGESTIONS_CONTROL` #828477 | `SURFACE` #f7f4ec | 3.46:1 | 3:1 | Practice suggestions controls |
| Boundary | `RULE_SUGGESTIONS` #828477 | `SURFACE` #f7f4ec | 3.46:1 | 3:1 | Section rule in practice suggestions |
| Boundary | `INPUT_EDGE` #828477 | `SURFACE` #f7f4ec | 3.46:1 | 3:1 | Text field edge on the ground |
| Boundary | `INPUT_EDGE` #828477 | `ON_ACCENT` #ffffff | 3.81:1 | 3:1 | Text field edge against the field's white fill |
| Boundary | `ACCENT` #365d4d | `SURFACE` #f7f4ec | 6.75:1 | 3:1 | Primary action fill |
| Boundary | `LAMP_RULE` #807c74 | `LAMP_BENCH` #171614 | 4.35:1 | 3:1 | Lamp mode control edges |
| Boundary | `QUOTE_BAR_NOTES` #627861 | `SURFACE` #f7f4ec | 4.36:1 | 3:1 | Bar beside a quoted reader note |
| Boundary | `QUOTE_BAR_STUDY` #607b62 | `SURFACE` #f7f4ec | 4.24:1 | 3:1 | Bar beside a quoted earlier observation |
| Boundary | `GRID_CELL_BORDER` #868f80 | `GRID_CELL` #f8f6ee | 3.10:1 | 3:1 | Edge of an outline grid cell |
| Boundary | `GRID_REPEAT` #7d9277 | `GRID_CELL` #f8f6ee | 3.11:1 | 3:1 | Cells on the repeat square |
| Boundary | `TEXT_TILE` #35423b | `TILE_FILL_EVEN` #c4d5c2 | 6.84:1 | 3:1 | Tile outline on a shaded tile |
| Boundary | `TEXT_TILE` #35423b | `SURFACE` #f7f4ec | 9.58:1 | 3:1 | Tile outline on the ground |
| Selection | `SELECTED` #365d4d | `SURFACE` #f7f4ec | 6.75:1 | 3:1 | Selected row, chip or prediction on the ground |
| Selection | `SELECTED` #365d4d | `SURFACE_STAGE` #ede9df | 6.12:1 | 3:1 | Selected chip on the stage |
| Selection | `GRID_POINT` #2a4436 | `GRID_CELL` #f8f6ee | 9.81:1 | 3:1 | A chosen tile point on an empty cell |
| Selection | `GRID_POINT` #2a4436 | `GRID_REPEAT` #7d9277 | 3.16:1 | 3:1 | A chosen tile point on the repeat square |
| Selection | `GRID_FIRST_POINT` #6a2b1c | `GRID_CELL` #f8f6ee | 9.83:1 | 3:1 | The first tile point on an empty cell |
| Selection | `GRID_FIRST_POINT` #6a2b1c | `GRID_REPEAT` #7d9277 | 3.16:1 | 3:1 | The first tile point on the repeat square |
| Focus | `FOCUS_RING` #193e73 | `SURFACE` #f7f4ec | 9.66:1 | 3:1 | Focus ring on the studio ground |
| Focus | `FOCUS_RING` #193e73 | `SURFACE_ARCHIVE` #faf8f2 | 10.00:1 | 3:1 | Focus ring in the sketchbook archive |
| Focus | `FOCUS_RING` #193e73 | `SURFACE_STAGE` #ede9df | 8.76:1 | 3:1 | Focus ring on the lesson stage |
| Focus | `FOCUS_RING` #193e73 | `SURFACE_CARD` #fffef8 | 10.51:1 | 3:1 | Focus ring on a paper screen card |
| Focus | `FOCUS_RING` #193e73 | `FOCUS_HALO` #ffffff | 10.62:1 | 3:1 | Focus ring and cursors against their halo |
| Focus | `FOCUS_HALO` #ffffff | `LAMP_BENCH` #171614 | 18.08:1 | 3:1 | Focus halo on the lamp bench |
| Focus | `FOCUS_HALO` #ffffff | `ACCENT` #365d4d | 7.42:1 | 3:1 | Focus halo beside a primary action or selected chip |
| Focus | `FOCUS_HALO` #ffffff | `GRID_POINT` #2a4436 | 10.61:1 | 3:1 | Tile cursor halo over a chosen point |
| Focus | `FOCUS_HALO` #ffffff | `GRID_FIRST_POINT` #6a2b1c | 10.63:1 | 3:1 | Tile cursor halo over the first point |
| Focus | `FOCUS_HALO` #ffffff | `GRID_REPEAT` #7d9277 | 3.36:1 | 3:1 | Tile cursor halo over the repeat square |
| Focus | `FOCUS_RING` #193e73 | `GRID_CELL` #f8f6ee | 9.81:1 | 3:1 | Tile cursor on an empty cell |
| Focus | `GUIDE_REFERENCE` #a44730 | `FOCUS_HALO` #ffffff | 5.96:1 | 3:1 | Guides cursor against its halo |
| Focus | `TERRAIN_CURSOR` #8a796b | `FOCUS_HALO` #ffffff | 4.18:1 | 3:1 | Terrain cursor against its halo |
| Focus | `TERRAIN_CURSOR` #8a796b | `SURFACE_TERRAIN_PLAN` #fbf9f2 | 3.96:1 | 3:1 | Terrain cursor on the plan |
| Mark | `TERRAIN_ROUTE` #36654e | `SURFACE_TERRAIN_PLAN` #fbf9f2 | 6.37:1 | 3:1 | Transect, start ring and your ticks |
| Mark | `TERRAIN_END` #a74f39 | `SURFACE_TERRAIN_PLAN` #fbf9f2 | 5.22:1 | 3:1 | End square and the other crossings |
| Mark | `TEXT_TOOL` #303a32 | `SURFACE_TERRAIN_PLAN` #fbf9f2 | 11.22:1 | 3:1 | Contour lines and the summit cross |
| Mark | `GUIDE_CONSTRUCTION` #205b42 | `FOCUS_HALO` #ffffff | 7.97:1 | 3:1 | Measured angle and vertex rings on their halo |
| Mark | `GUIDE_REFERENCE` #a44730 | `SURFACE_GUIDE_IMAGE` #e6e3d9 | 4.64:1 | 3:1 | Vertical reference beside the image |
| Mark | `TILE_SEAM_ERROR` #9e442c | `TILE_FILL_EVEN` #c4d5c2 | 4.11:1 | 3:1 | Unmatched seam on a shaded tile |
| Mark | `TILE_SEAM_ERROR` #9e442c | `TILE_FILL_ODD` #e4e9da | 5.12:1 | 3:1 | Unmatched seam on a light tile |
