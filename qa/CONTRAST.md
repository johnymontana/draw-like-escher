# Contrast table

<!-- Generated from crates/studio/src/theme.rs. Regenerate with:
     UPDATE_CONTRAST_TABLE=1 cargo test --locked --offline -p drawing-studio contrast -->

Every pair the studio draws, with its WCAG 2.2 contrast ratio computed from the tokens in `theme.rs` (relative luminance of sRGB). Text must reach 4.5:1 (1.4.3). Boundaries, selection, focus indicators and marks in the drawing tools must reach 3:1 (1.4.11). A test fails when any pair falls short or this file is stale.

The values are the daylight look of ADR-visual-system: paper sheets edged in graphite on a mid-tone bench, construction blue for what the studio shows and sanguine for what the learner did. Accent and secondary text appear only on paper, so no accent pair on `BENCH` is listed: both accents fall to about 3.2:1 there. Text on the bench is graphite.

The focus ring is 2 px of `FOCUS_RING` drawn outside the control with a 1 px `FOCUS_HALO` edge on each side, so its neighbours are always the halo. The tile, terrain and guides cursors are 3 px strokes over a halo. Start and end marks differ by shape or letter as well as colour: the tile grid writes S and E on its first and latest points, and the terrain plan draws a ring at the start, a square at the end, filled dots for the learner's ticks and diagonal crosses for the crossings the check found. Blue marks are the studio's, sanguine marks the learner's; an unmatched tile seam is drawn in blue at more than twice the outline's weight.

| Kind | Foreground | Background | Ratio | Minimum | Where |
| --- | --- | --- | --- | --- | --- |
| Text | `TEXT` #1e1e1d | `SHEET` #fbf8f1 | 15.73:1 | 4.5:1 | Body text on a sheet: the instruction column, close, desk and lesson detail |
| Text | `TEXT_ON_BENCH` #1e1e1d | `BENCH` #c9c6be | 9.78:1 | 4.5:1 | Header, footer, art captions and the lesson list on the bench |
| Text | `TEXT_ON_BENCH` #1e1e1d | `HOVER_ROW` #d6d3cb | 11.15:1 | 4.5:1 | Lesson list row under the pointer |
| Text | `TEXT` #1e1e1d | `SURFACE_STAGE` #fbf8f1 | 15.73:1 | 4.5:1 | Text on the art plate, self-check card and page prompt |
| Text | `ON_CONTROL` #1e1e1d | `CONTROL_FILL` #fbf8f1 | 15.73:1 | 4.5:1 | Secondary control label |
| Text | `ON_CONTROL` #1e1e1d | `HOVER_CONTROL` #efebe2 | 14.02:1 | 4.5:1 | Secondary control label under the pointer |
| Text | `ON_CONTROL` #1e1e1d | `HOVER_DESK_CONTROL` #efebe2 | 14.02:1 | 4.5:1 | Desk control label under the pointer |
| Text | `ON_CONTROL` #1e1e1d | `HOVER_SCREENS_CONTROL` #efebe2 | 14.02:1 | 4.5:1 | Paper screen control label under the pointer |
| Text | `TEXT` #1e1e1d | `FIELD_FILL` #ffffff | 16.68:1 | 4.5:1 | Text typed in a field |
| Text | `TEXT` #1e1e1d | `FOCUS_FILL` #d6e7f3 | 13.18:1 | 4.5:1 | Photo drop area while a file is held over it |
| Text | `TEXT_ARCHIVE` #1e1e1d | `SURFACE_ARCHIVE` #fbf8f1 | 15.73:1 | 4.5:1 | Sketchbook archive window |
| Text | `TEXT_REVIEW` #1e1e1d | `SURFACE` #fbf8f1 | 15.73:1 | 4.5:1 | Drawing review and revision review windows |
| Text | `TEXT_TOOL` #3b3a38 | `SURFACE` #fbf8f1 | 10.71:1 | 4.5:1 | Paper screens and terrain windows |
| Text | `TEXT_TOOL` #3b3a38 | `SURFACE_CARD` #fffdf8 | 11.18:1 | 4.5:1 | Text on a paper screen card |
| Text | `TEXT_GUIDES` #1e1e1d | `SURFACE` #fbf8f1 | 15.73:1 | 4.5:1 | Comparison guides window |
| Text | `TEXT_SUGGESTIONS` #1e1e1d | `SURFACE` #fbf8f1 | 15.73:1 | 4.5:1 | Practice suggestions window |
| Text | `TEXT_TILE` #3b3a38 | `SURFACE` #fbf8f1 | 10.71:1 | 4.5:1 | Tile tool |
| Text | `ACCENT` #1f6fa8 | `SHEET` #fbf8f1 | 5.08:1 | 4.5:1 | Step line, self-check label, skills and next-step labels on paper |
| Text | `LEARNER` #b5432a | `SHEET` #fbf8f1 | 5.21:1 | 4.5:1 | The learner's drawing labels, dates and draft title on paper |
| Text | `ON_PRIMARY` #fbf8f1 | `PRIMARY` #3b3a38 | 10.71:1 | 4.5:1 | Primary action label |
| Text | `ON_PRIMARY` #fbf8f1 | `PRIMARY_HOVER` #1e1e1d | 15.73:1 | 4.5:1 | Primary action label under the pointer |
| Text | `ON_SELECTED` #fbf8f1 | `SELECTED` #3b3a38 | 10.71:1 | 4.5:1 | Selected row, chip, prediction or pressed toggle |
| Text | `ACCENT_REVIEW_LINK` #1f6fa8 | `SURFACE` #fbf8f1 | 5.08:1 | 4.5:1 | Action links in the drawing review window |
| Text | `ACCENT_CARD_LABEL` #1f6fa8 | `SURFACE_CARD` #fffdf8 | 5.30:1 | 4.5:1 | Card labels on the paper screens |
| Text | `GUIDE_MARK` #b5432a | `SURFACE` #fbf8f1 | 5.21:1 | 4.5:1 | Point letters A, B and C over the image |
| Text | `GRID_MARK_TEXT` #ffffff | `GRID_FIRST_POINT` #3b1810 | 15.86:1 | 4.5:1 | Start letter on the first tile point |
| Text | `GRID_MARK_TEXT` #ffffff | `GRID_POINT` #5a2416 | 12.36:1 | 4.5:1 | End letter on the latest tile point |
| Text | `LAMP_TEXT` #d8d4ca | `LAMP_BENCH` #171614 | 12.22:1 | 4.5:1 | Lamp mode labels |
| Text | `LAMP_TEXT` #d8d4ca | `LAMP_HOVER` #2a2825 | 9.93:1 | 4.5:1 | Lamp mode label under the pointer |
| Boundary | `SHEET_EDGE` #5f5e5a | `BENCH` #c9c6be | 3.80:1 | 3:1 | Edge of every sheet on the bench |
| Boundary | `BORDER` #5f5e5a | `BENCH` #c9c6be | 3.80:1 | 3:1 | Control borders and dividers on the bench |
| Boundary | `BORDER` #5f5e5a | `SHEET` #fbf8f1 | 6.12:1 | 3:1 | Control borders and dividers on a sheet |
| Boundary | `BORDER` #5f5e5a | `SURFACE_CARD` #fffdf8 | 6.39:1 | 3:1 | Controls on a paper screen card |
| Boundary | `BORDER_ARCHIVE` #5f5e5a | `SURFACE_ARCHIVE` #fbf8f1 | 6.12:1 | 3:1 | Sketchbook archive controls |
| Boundary | `BORDER_REVIEW` #5f5e5a | `SURFACE` #fbf8f1 | 6.12:1 | 3:1 | Review window controls and section rules |
| Boundary | `BORDER_REVIEW_CONTROL` #5f5e5a | `SURFACE` #fbf8f1 | 6.12:1 | 3:1 | Drawing review controls |
| Boundary | `BORDER_SCREENS_CONTROL` #5f5e5a | `SURFACE` #fbf8f1 | 6.12:1 | 3:1 | Paper screen controls |
| Boundary | `BORDER_CARD` #5f5e5a | `SURFACE` #fbf8f1 | 6.12:1 | 3:1 | Edge of a paper screen card |
| Boundary | `BORDER_GUIDES_CONTROL` #5f5e5a | `SURFACE` #fbf8f1 | 6.12:1 | 3:1 | Comparison guides controls |
| Boundary | `BORDER_TERRAIN_CONTROL` #5f5e5a | `SURFACE` #fbf8f1 | 6.12:1 | 3:1 | Terrain tool controls |
| Boundary | `BORDER_TILE_CONTROL` #5f5e5a | `SURFACE` #fbf8f1 | 6.12:1 | 3:1 | Tile tool controls |
| Boundary | `BORDER_SUGGESTIONS_CONTROL` #5f5e5a | `SURFACE` #fbf8f1 | 6.12:1 | 3:1 | Practice suggestions controls |
| Boundary | `RULE_SUGGESTIONS` #5f5e5a | `SURFACE` #fbf8f1 | 6.12:1 | 3:1 | Section rule in practice suggestions |
| Boundary | `RULE_ON_PAPER` #8a8883 | `SHEET` #fbf8f1 | 3.34:1 | 3:1 | A light rule on paper |
| Boundary | `INPUT_EDGE` #5f5e5a | `SHEET` #fbf8f1 | 6.12:1 | 3:1 | Text field edge on a sheet |
| Boundary | `INPUT_EDGE` #5f5e5a | `FIELD_FILL` #ffffff | 6.49:1 | 3:1 | Text field edge against the field's white fill |
| Boundary | `PRIMARY` #3b3a38 | `BENCH` #c9c6be | 6.66:1 | 3:1 | Primary action fill on the bench |
| Boundary | `PRIMARY` #3b3a38 | `SHEET` #fbf8f1 | 10.71:1 | 3:1 | Primary action fill on a sheet |
| Boundary | `ACCENT` #1f6fa8 | `SURFACE_STAGE` #fbf8f1 | 5.08:1 | 3:1 | Blue bar of the self-check card and the page prompt |
| Boundary | `LEARNER` #b5432a | `SHEET` #fbf8f1 | 5.21:1 | 3:1 | Sanguine bar beside the learner's study |
| Boundary | `LAMP_RULE` #807c74 | `LAMP_BENCH` #171614 | 4.35:1 | 3:1 | Lamp mode control edges |
| Boundary | `QUOTE_BAR_NOTES` #5f5e5a | `SURFACE` #fbf8f1 | 6.12:1 | 3:1 | Bar beside a quoted reader note |
| Boundary | `QUOTE_BAR_STUDY` #b5432a | `SURFACE` #fbf8f1 | 5.21:1 | 3:1 | Bar beside the learner's earlier observation |
| Boundary | `GRID_CELL_BORDER` #8a8883 | `GRID_CELL` #fbf8f1 | 3.34:1 | 3:1 | Edge of an outline grid cell |
| Boundary | `GRID_REPEAT` #5b8db5 | `GRID_CELL` #fbf8f1 | 3.34:1 | 3:1 | Cells on the repeat square |
| Boundary | `TEXT_TILE` #3b3a38 | `TILE_FILL_EVEN` #d9d6ce | 7.82:1 | 3:1 | Tile outline on a shaded tile |
| Boundary | `TEXT_TILE` #3b3a38 | `TILE_FILL_ODD` #efebe2 | 9.55:1 | 3:1 | Tile outline on a light tile |
| Boundary | `TEXT_TILE` #3b3a38 | `SURFACE` #fbf8f1 | 10.71:1 | 3:1 | Tile outline on the ground |
| Selection | `SELECTED` #3b3a38 | `BENCH` #c9c6be | 6.66:1 | 3:1 | Selected lesson row or pressed toggle on the bench |
| Selection | `SELECTED` #3b3a38 | `SHEET` #fbf8f1 | 10.71:1 | 3:1 | Selected chip, prediction or pressed toggle on paper |
| Selection | `GRID_POINT` #5a2416 | `GRID_CELL` #fbf8f1 | 11.66:1 | 3:1 | A chosen tile point on an empty cell |
| Selection | `GRID_POINT` #5a2416 | `GRID_REPEAT` #5b8db5 | 3.49:1 | 3:1 | A chosen tile point on the repeat square |
| Selection | `GRID_FIRST_POINT` #3b1810 | `GRID_CELL` #fbf8f1 | 14.95:1 | 3:1 | The first tile point on an empty cell |
| Selection | `GRID_FIRST_POINT` #3b1810 | `GRID_REPEAT` #5b8db5 | 4.47:1 | 3:1 | The first tile point on the repeat square |
| Focus | `FOCUS_RING` #1f6fa8 | `BENCH` #c9c6be | 3.16:1 | 3:1 | Focus ring on the bench |
| Focus | `FOCUS_RING` #1f6fa8 | `SHEET` #fbf8f1 | 5.08:1 | 3:1 | Focus ring on a sheet and in the secondary windows |
| Focus | `FOCUS_RING` #1f6fa8 | `SURFACE_CARD` #fffdf8 | 5.30:1 | 3:1 | Focus ring on a paper screen card |
| Focus | `FOCUS_RING` #1f6fa8 | `FOCUS_HALO` #ffffff | 5.39:1 | 3:1 | Focus ring and cursors against their halo |
| Focus | `FOCUS_HALO` #ffffff | `LAMP_BENCH` #171614 | 18.08:1 | 3:1 | Focus halo on the lamp bench |
| Focus | `FOCUS_HALO` #ffffff | `PRIMARY` #3b3a38 | 11.36:1 | 3:1 | Focus halo beside a primary action or selected chip |
| Focus | `FOCUS_HALO` #ffffff | `GRID_POINT` #5a2416 | 12.36:1 | 3:1 | Tile cursor halo over a chosen point |
| Focus | `FOCUS_HALO` #ffffff | `GRID_FIRST_POINT` #3b1810 | 15.86:1 | 3:1 | Tile cursor halo over the first point |
| Focus | `FOCUS_HALO` #ffffff | `GRID_REPEAT` #5b8db5 | 3.55:1 | 3:1 | Tile cursor halo over the repeat square |
| Focus | `FOCUS_RING` #1f6fa8 | `GRID_CELL` #fbf8f1 | 5.08:1 | 3:1 | Tile cursor on an empty cell |
| Focus | `GUIDE_CURSOR` #1f6fa8 | `FOCUS_HALO` #ffffff | 5.39:1 | 3:1 | Guides cursor against its halo |
| Focus | `TERRAIN_CURSOR` #1f6fa8 | `FOCUS_HALO` #ffffff | 5.39:1 | 3:1 | Terrain cursor against its halo |
| Focus | `TERRAIN_CURSOR` #1f6fa8 | `SURFACE_TERRAIN_PLAN` #fbf8f1 | 5.08:1 | 3:1 | Terrain cursor on the plan |
| Mark | `TERRAIN_ROUTE` #b5432a | `SURFACE_TERRAIN_PLAN` #fbf8f1 | 5.21:1 | 3:1 | The learner's transect, start ring, end square and ticks |
| Mark | `TERRAIN_CHECK` #1f6fa8 | `SURFACE_TERRAIN_PLAN` #fbf8f1 | 5.08:1 | 3:1 | Crossings the check found that the learner missed |
| Mark | `TEXT_TOOL` #3b3a38 | `SURFACE_TERRAIN_PLAN` #fbf8f1 | 10.71:1 | 3:1 | Contour lines and the summit cross |
| Mark | `GUIDE_MARK` #b5432a | `GUIDE_HALO` #ffffff | 5.52:1 | 3:1 | Rings on the learner's points, on their halo |
| Mark | `GUIDE_CONSTRUCTION` #1f6fa8 | `SURFACE_GUIDE_IMAGE` #efebe2 | 4.53:1 | 3:1 | Measured angle beside the image |
| Mark | `GUIDE_REFERENCE` #1f6fa8 | `SURFACE_GUIDE_IMAGE` #efebe2 | 4.53:1 | 3:1 | Vertical reference beside the image |
| Mark | `TILE_SEAM_ERROR` #1f6fa8 | `TILE_FILL_EVEN` #d9d6ce | 3.71:1 | 3:1 | Unmatched seam on a shaded tile |
| Mark | `TILE_SEAM_ERROR` #1f6fa8 | `TILE_FILL_ODD` #efebe2 | 4.53:1 | 3:1 | Unmatched seam on a light tile |
| Mark | `CLOCK_ARC` #b5432a | `SHEET` #fbf8f1 | 5.21:1 | 3:1 | The studio clock's arc of time left, on the instruction sheet |
| Mark | `CLOCK_TRACK` #8a8883 | `SHEET` #fbf8f1 | 3.34:1 | 3:1 | The studio clock's ring under the arc |
