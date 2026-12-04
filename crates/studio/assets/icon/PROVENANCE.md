# App icon provenance

**Agent-drawn. Flagged for an illustrator's review before a public release.** The icon was drawn by an AI coding agent (Claude) on 2026-12-03 for issue `I-app-icon`. The project owner allows agents to draw art when it is flagged for review. It is original vector work written by hand as SVG. It is not traced from, and does not reproduce, any existing icon, photograph or artwork.

The picture is a paper sheet turned slightly on the studio bench. On the sheet, a cube is drawn in graphite in two-point perspective over construction-blue guides: the horizon, the plumb line through the near edge, and lines to vanishing points off the sheet. A sanguine pencil lies with its point at the edge it has just drawn. The colours are the daylight identity of [ADR-visual-system-097c2625](../../../../docs/decisions/ADR/ADR-visual-system-097c2625.md): bench `#C9C6BE` (as a light-to-dark gradient, `#D2CFC7` to `#C0BDB5`), paper `#FBF8F1` with a `#5F5E5A` edge, graphite `#1E1E1D`, `#3B3A38`, `#5F5E5A` and `#8A8883`, construction blue `#1F6FA8`, and sanguine `#B5432A`. The shaved wood uses `#E6DFCF`, the note's dim paper value. The meanings follow the note: blue is the studio's guide and sanguine is the learner's tool.

| File | Use |
| --- | --- |
| `drawing-studio.svg` | Source for 48 px and larger, and the Linux scalable icon. 824 px tile with a 185 px corner on a 1024 px canvas, as for macOS icons. |
| `drawing-studio-small.svg` | Source for 16 and 32 px. Same picture, simplified: the sheet is square to the pixel grid, the cube is in three graphite tones instead of hatched outlines, and the only guide is the horizon. |
| `drawing-studio-full-bleed.svg` | The picture of `drawing-studio.svg` scaled 1.16 about the centre, with the bench filling the canvas and no tile or shadow. Keep it in step with `drawing-studio.svg`. |
| `png/drawing-studio-<size>.png` | RGBA renders at 16, 32, 48, 64, 128, 256, 512 and 1024 px. |
| `AppIcon.icon/` | An Icon Composer document for macOS 26: `icon.json` and one layer, `Assets/artwork.png`, the full-bleed source rendered at 1024 px. |

Render offline with the repository's tool, from the repository root:

```sh
ra="cargo run --release --offline --locked --manifest-path tools/render-art/Cargo.toml --"
for n in 16 32; do $ra --width $n --transparent --output crates/studio/assets/icon/png/drawing-studio-$n.png crates/studio/assets/icon/drawing-studio-small.svg; done
for n in 48 64 128 256 512 1024; do $ra --width $n --transparent --output crates/studio/assets/icon/png/drawing-studio-$n.png crates/studio/assets/icon/drawing-studio.svg; done
$ra --width 1024 --transparent --output crates/studio/assets/icon/AppIcon.icon/Assets/artwork.png crates/studio/assets/icon/drawing-studio-full-bleed.svg
```

On macOS, `packaging/assemble.py` builds `AppIcon.icns` from the PNGs with `iconutil`, for macOS 11 to 15. It also compiles `AppIcon.icon` into `Assets.car` with Xcode's `actool`, for macOS 26. macOS 26 puts an icon that brings its own rounded tile on a grey platter. It shapes the full-bleed artwork in `Assets.car` itself, with its own edge and shadow. If `actool` is missing, the bundle carries only the `.icns` and the assembler prints a warning. On Linux, the assembler installs the PNGs and `drawing-studio.svg` in the hicolor icon theme.

## How it reads small

Checked by eye on 2026-12-03.

- On macOS 26, Finder and the Dock draw every size from the 1024 px full-bleed artwork, so the small-size source is used only by the `.icns` (macOS 11 to 15) and on Linux.
- At **512 and 128 px**, it reads as intended: sheet, guides, hatched cube and pencil.
- At **64 and 48 px**, the cube and pencil are clear. The guides become thin blue lines, and the hatching merges into a grey face.
- At **32 px** (small source), it reads as a shaded cube on a sheet with a blue rule. The pencil is a short red stub at the lower-right corner.
- At **16 px** (small source), it is a cream sheet with a dark three-tone block and a few red pixels at the corner. It is recognisable as a cube on paper, but not as a pencil. An illustrator may prefer to drop the pencil at this size or redraw the 16 px version pixel by pixel.

## For the illustrator's review

- The cube is a deliberately plain subject. A motif closer to the project's Escher theme, such as a tessellating tile or an impossible figure, may suit better.
- The pencil extends past the tile at the lower right, as some macOS icons do. Check that this suits both the Dock and the Linux launchers.
- The Linux launcher may use the scalable SVG at every size. If so, it uses the detailed drawing at small sizes too, not the small version.
