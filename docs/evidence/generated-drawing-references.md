# Drawing from a single side light

The full pack offers **Study five forms in one light** in Foundations. Open any of its plates in Reference view to zoom, or print the current exercise card. **Group light and shadow** includes the folded sheet directly, including in the core package.

The six plates are crops of one original contact sheet generated with the built-in OpenAI image generation tool on 2026-12-04 for Drawing Studio. Each cropped image has its own description, credit and redistribution statement in the [lesson manifest](../../content/studio/foundations/side-light/lesson.json). No source photograph or person was supplied.

## Prompt

> Photorealistic natural instructional photographic contact sheet, exactly THREE columns by TWO rows, six equal rectangular pictures tiled edge to edge, separated only by crop boundaries. Landscape overall 3:2. Each cell is a separate photograph, with the subject fully inside its cell and centered with clear margins. A single broad lamp from upper LEFT in every frame, distinct long dark cast shadow falling to lower right, midgray matte ground and backdrop, same three-quarter viewing angle. Monochrome photographic tonal studies for a beginner drawing from observation. Top left: plain white plaster sphere. Top middle: plain white plaster cube showing three planes. Top right: upright solid white plaster cylinder with flat elliptical top. Bottom left: free standing folded white sheet shaped like an inverted V paper tent, showing two planes. Bottom middle: one short stout pale unpeeled forked twig, partly raised off the table on its fork, with pale lit bark, a grey turning plane, and a distinct dark cast shadow. Bottom right: a grouped study with the sphere, cube, and cylinder in the same light. Professional art instruction photography with very clear broad light/middle/dark masses, tangible surface, generous margins, identical neutral grey studio setting. No words, numerals, lines, dividers, decorative elements, logos, framing, or watermarks.

## Tonal check

Each crop is a 506 × 506 greyscale JPEG. The review blurred each plate with a 12-pixel Gaussian sigma and displayed all six at 230 pixels wide. In the blurred sphere and cylinder the pale light rounds into grey before reaching the dark table shadow. The cube and tent retain discrete lit and turned planes. The twig keeps a narrow lit ridge, grey underside and a forked shadow with visible space between them. In the group, the sphere, cube and cylinder share the same light direction. These are observations of the generated plates. An instructor can repeat the comparison with the following command from the repository root.

```sh
magick montage content/studio/foundations/side-light/art/*.jpg -blur 0x12 -colorspace gray -thumbnail 230x -tile 3x2 -geometry +3+3 /tmp/side-light-blur.jpg
```

## Sphere worked example

The sphere lesson pairs the original side-light photograph with a generated illustration of a graphite drawing. Drawing Studio generated the example with OpenAI image generation on December 4, 2026 for inclusion in the app and its print exercises. Its brief requested a single white plaster sphere lit from the upper left, hatched on warm off-white paper, a curved dark core and a softer band of reflected light held inside the shadow family. It also called for the darkest contact directly beneath the sphere and a cast shadow that softens toward its far-right end. The selected illustration shows each relationship. It is credited as a generated graphite illustration. It is independent of the physical scan collection requested by I-graphite-plates.

## Squint comparison

The Values lesson uses the generated photograph of the folded sheet as its sharp frame. The grouped frame uses the very same pixels and camera position, which keeps all the boundaries aligned during the dissolve. Rebuild it from the repository root with the following command.

```sh
magick content/studio/foundations/values/demos/squint/fold.jpg -colorspace Gray -blur 0x12 -fx 'u<0.27?0.15:u<0.63?0.49:0.86' -strip -define png:color-type=0 content/studio/foundations/values/demos/squint/fold-grouped.png
```

The low-pass filter removes surface detail before the three-value grouping. The registered pair keeps the pale face, middle grey field and dark shadow at the same locations. The four authored stills use endpoint images for instant comparison.

Native Wayland playback went from the original photo to grouped values and back. A second session with the system reduced-motion setting enabled switched straight to the grouped view on one keypress. The installed core storyboard showed the five touching swatches, and the offline reading export rendered its four squint views to PDF.
