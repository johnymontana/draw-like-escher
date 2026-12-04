# Disconnected Linux core qualification

On December 4, 2026, Drawing Studio's installed Linux core reached the lesson-complete screen for all 35 units on Wayland and for each of the four independent workshop projects on X11. Both desktops opened the same locally suggested exercise, saved a paper-only study with the keyboard and exported a lesson packet.

The x86_64 host ran Linux 7.2.15-4-omarchy. Both private display sessions ran inside a network namespace without network access. The package supplied the curriculum and the Relate 1.5.0 native engine. The application and engine SHA-256 digests were `f51548d0c6c2aa28e1508d2034c722f69efc24aceb1693810602242e50783b0c` and `dc5948c7adee9509ac210639a547764b105b022e9511c5a5a79e963c2ae18256`, respectively.

| Surface | Wayland | X11 |
| --- | --- | --- |
| Lessons and keyboard navigation | Started a disposable library at the first exercise of each unit. Enter opened the Easel and Right advanced all 229 guided steps. The final captured frame of every unit displayed “Lesson complete.” | Launched the installed desktop entry. Enter and Right reached “Lesson complete” in the Escher, interface, map and nature projects. Ctrl+Q closed the app between projects. |
| Practice suggestion | The Desk cited the third dated mug study and its negative-space observation. “Try the short exercise” opened “Cover the bird and trace the empty shape,” step 6 of “Two shapes, one edge.” | Started from a separate copy of the same synthetic library. The X11 Desk offered the same route and opened the same negative-space exercise. |
| Paper-only drawing | Pressed S at the mug exercise and saved with Ctrl+Enter. The native library contained one attempt for paper page 1. | Saved “Three marks for a stranger” on paper page 1. The Flat file displayed the self-check and page after saving. The attempt remained in the library after quitting and reopening. |
| Print export | Opened the mug lesson's print dialog and saved the 2,009,021-byte HTML packet. Chromium loaded all 23 embedded figures with captions and printed 15 Letter pages and 14 A4 pages in the disconnected session. | Saved the suggested Escher lesson's 234,640-byte packet from its print dialog. It contained three figures and captions with embedded PNG images. |

The Wayland lesson walker used a 980 × 720 viewport. The X11 server used a 1280 × 850 virtual display and the desktop entry mapped a window with the expected Drawing Studio window class. SwiftShader supplied software Vulkan. The exercise covered native menus, keyboard actions, scrolling, pointer activation and dialogs. Screen-reader listening and physical GPU coverage remain in the platform and hardware follow-ups, `I-verify-access-platforms` and `I-verify-coach-hardware`. Printed-paper legibility and reader sessions remain in `I-verify-print-and-reader`.

![A Desk suggestion cites a saved mug drawing, the exercise opens on the Easel, the pocket map project reaches completion, and a paper-only sketch appears in the Flat file.](studio/linux-core.webp)

## Portable sketchbooks

The installed native engine restored the checked-in Linux 1.5 archive. The release fixture test checked the two portfolio versions, paper page, caption, judgment, edition order, reader note and photo byte digest. Two current archives then made independent export-and-restore round trips. One contained the paper page saved during the X11 session. The other held the three synthetic mug attempts used by the Desk, including two photo references. Every saved attempt matched its restored record. A Mac-authored release fixture and reciprocal Mac restore remain in `I-verify-mac-install`.

The core profile contains fifteen foundation units, sixteen workshop exercises and four independent projects. The curriculum inventory lists the project briefs and sources. [Core curriculum](core-curriculum.md) · [Linux interaction evidence](linux-studio-qualification.md) · [External qualification decision](../decisions/ADR/ADR-deferred-verification-78c14e6a.md)

## Integrated release artifacts

The local release handoff includes the 38-unit studio at `dist/drawing-studio/bin/drawing-studio` and the portable 35-unit core at `dist/drawing-studio-core-linux-x64.tar.gz`. Extract the archive and run `drawing-studio-core/bin/drawing-studio` from the extracted tree. The engine, curriculum, photographs, teaching diagrams, fonts and notices are bundled with it. Both distributions use the same executable. On the preceding release (`497885e6bb4cf4193b183d62e92612af26f3acac511c694c8b0f06a169850148`), the X11 desktop entry reopened two new mug pages and the full studio returned three saved captions in its opt-in recall trial.

| Final Linux x86-64 artifact | SHA-256 |
| --- | --- |
| Core distribution, tar.gz | `c1c909238aad8db241f34a6daea85cf095858dfc76fd340b5396b6a80e4fa2ad` |
| Drawing Studio executable | `7edc43e3e142d50a9566adf718e492a6d9f6cfbc4afd519dc1dc6c5aff688f6b` |
| Bundled Relate engine | `dc5948c7adee9509ac210639a547764b105b022e9511c5a5a79e963c2ae18256` |

On this build, all 35 installed core lessons reached their named completion screen over 229 guided steps on disconnected Wayland. All 412 files in the archive matched the tested tree. [Per-lesson screen readings](studio/core-completion.json)

The package is assembled for Linux x86-64 and was exercised with SwiftShader. macOS build and signing instructions and the core qualification runner are available. The remaining Mac installation, archive exchange, assistive-technology, hardware and physical checks have independent issues in the tracker. [Packaging and Mac runner](../../packaging/README.md) · [Optional coaching decisions](../../research/vision/README.md)


## Private practice checks across profiles

An Ellipses drill saved before the studio recorded exercise kind had an observed self-check reading “the far end is rounder.” On the updated Linux build, the full studio and the nine-unit pilot both reopened that page and its answer in the Flat file. The full studio showed zero Ellipses studies in Skill evidence. The pilot, which omits Ellipses, still counted the ordinary mug drawing as one negative-space study. In the full studio, a new Ellipses drill saved “the small turn stays round.” In the pilot, a new mug example saved “the handle gap narrows.” Both answers showed **Self-review · Observed** on their pages and stayed out of the skill counts. [Native practice self-checks](studio/practice-self-checks.webp) A separate interrupted-save test restored one Ellipses page after switching to the pilot. The library regression also covered an older assessed step whose name was reused for a drill and a private judgment that survived archive restoration. [Practice self-check decision](../decisions/ADR/ADR-learner-library-e4fb4238.md#practice-self-checks) · [Library regression](../../crates/library/tests/embedded.rs)
