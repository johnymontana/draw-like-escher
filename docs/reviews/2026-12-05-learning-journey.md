# A simpler journey from one pencil drawing to the next

The first meaningful achievement in Drawing Studio is a mark on paper. Saving that work used to take the learner away from the Easel. Finishing a lesson presented several competing answers to “What next?” The redesign keeps the current drawing in reach, gives a finished session a clear continuation and lets a learner opt into deeper tools at the moment they need them. The starting point was the [feature inventory](2026-12-05-discovery/feature-inventory.md) and its [native journey audit](2026-12-05-feature-discovery.md).

## What makes practice worth coming back to

| Learning principle | Decision for this studio |
| --- | --- |
| Competence grows through understandable feedback. Autonomy includes choosing how and when to practise. | Name the page the learner just saved. Let them continue, inspect it, or leave for the day. Count completed sessions separately from drawings and demonstrated skills. [Ryan and Deci on motivation in education](https://selfdeterminationtheory.org/wp-content/uploads/2020/06/2020_RyanDeci_IntrinsicandExtrinsic.pdf) |
| Game elements can aid learning, but outcomes vary with context and design. | Give a session an achievable challenge, visible feedback and an attainable next challenge. The reward that persists is the learner’s own sketchbook. Two drawings can be put side by side when the learner wants to see change. [Sailer and Homner’s meta-analysis](https://link.springer.com/article/10.1007/s10648-019-09498-w) |
| Worked examples, independent attempts and later retrieval serve different purposes. | Keep the example, independent prompt and delayed practice accessible. Restore the exact exercise on return. Offer a subsequent study whose prerequisites are satisfied in the installed curriculum. [What Works Clearinghouse practice guide](https://ies.ed.gov/ncee/wwc/PracticeGuide/1) |
| People can learn a primary task before exploring specialized controls. | Keep the paper instruction, save and next step close together. Put comparison on the individual page, help beside the drawing and project setup at its point of need. [Nielsen Norman Group on progressive disclosure](https://www.nngroup.com/articles/progressive-disclosure/) |

## What changes during a session

| Learner’s intention | Earlier behavior | Redesigned route |
| --- | --- | --- |
| Start drawing with large text | At 740 × 570 and 200%, fixed elements and timing crowded the unfinished first instruction. A catalog launch took extra scrolling. | The Easel gives the instruction the available width and puts it ahead of timing. The selected catalog lesson has a launch control within reach at large type. |
| Save a page and make the next mark | Saving sent the learner to the drawing’s file. | Save paper or a photo, see the receipt in the lesson, and continue. **View saved page** opens that particular drawing for a closer look or self-check. |
| Return tomorrow | The Desk could offer competing starting points, and opening the current lesson in the catalog could restart it. | The Desk leads with the current place. The catalog distinguishes resuming and restarting. A finished session returns to its pin-up. |
| Choose a new challenge | Pin-up, Desk and catalog could disagree. An example shortcut could duplicate the normal launch. | The three places use the same next-study logic. Workshop choices and delayed practice remain available. A separate example action leads to a distinct worked example. |
| Find a page and compare progress | Many drawer cards looked alike. Picking another could launch a comparison unexpectedly. | Open the drawing directly using its identifying caption or notebook page. Start comparison from that drawing, choose its partner, or return to the first page. |
| Get unstuck while holding a pencil | Symptom exercises lived in the catalog. The software Help menu gave little clue to drawing help. Some tool reading views described the underlying lesson. | **Drawing help** on the Easel offers an authored paper exercise, a choice of problems and the technique library. F1 follows the active tool. Return leads back to the task that opened it. |
| Make something to share | An empty edition led to a prototype with no direct way to provide its three drawings. Saving printable HTML offered a file-manager reveal. | The prototype links to its edition setup. A blank field guide remains available. Once saved, a print document offers **Open for printing** and **Show saved file**. |

## Implementation in Relate

| Milestone | Issues |
| --- | --- |
| One drawing, one next step | `I-journey-save` in-place receipt, `I-journey-resume` truthful launch and restart, `I-journey-catalog` reachable launch, `I-journey-next` next challenge, `I-journey-easel` large-type drawing prompt |
| Find, compare and share your own work | `I-journey-find` identify and retrieve a page, `I-journey-compare` intentional comparison, `I-journey-project` prepare the paper prototype, `I-journey-print` open the saved document |
| Find help and return to the drawing | `I-journey-aid` paper help in the lesson, `I-journey-reading` current-tool reading views, `I-journey-return` restore the originating task, `I-journey-masters` safely select and read a master study, `I-journey-verify` integrated journey checks |

## What the native app did

| Check | Observed result |
| --- | --- |
| First save and return | Saving notebook page 17 kept the mug reference, instruction and **Next** in view. **View saved page** opened that drawing. Escape restored the same exercise. Relaunching opened the Desk and continued at the saved step. A separate core installation attached a photo and identified it in the receipt. The accessibility event test announced each save once at standard and doubled text. |
| Small window, large type | At 740 × 570 and 200%, the selected mug lesson offered **Resume at step 4** above the window edge. A pointer opened a different selection directly in both curriculum profiles. In the full pack the next selection was Line-weight warm-up. In the core pack it was Meet your graphite kit. |
| Guided or independent finish | After the guided mug, the pin-up, Desk and catalog all offered Line-weight warm-up. Finishing the independent prompt first offered the guided mug and a way to revisit the independent pin-up. Restoring an interrupted guided finish recorded it once. The independent finish earned no guided completion. |
| A full sketchbook | A keyboard learner at 200% found synthetic page 300 in 300 drawings, opened it, chose page 298 as its partner and returned to the original search. The three successive reading views identified the saved drawing, Light table and Sketchbook. |
| Help, tools and projects | F1 followed a technique, its originating drawing problem and the exact mug step as Escape moved back twice. Native checks covered all seven mounted tool types, including facilitator and reader views of the same paper project. Selecting a Master study initially crashed the window. After the fix, three successive plates opened and F1 identified each. Reordering a prepared edition changed the prototype’s first card. |
| Printed exercise | **Open for printing** dispatched a local file URL for the exact saved HTML, including spaces in its name. A test opener captured that handoff. Headless Chromium printed the file to PDF and text extraction recovered the mug instruction. |

| Saving without leaving the Easel | Finishing the first guided study |
| --- | --- |
| ![Mug lesson still at step one with the page 17 receipt, View saved page and focused Next button](2026-12-05-journey/saved-at-easel.webp) | ![Guided mug finish with Line-weight warm-up as the next study and an optional Explore other studies button](2026-12-05-journey/guided-pinup.webp) |

[Catalog launch at 200% text](2026-12-05-journey/large-type-resume.webp)

These observations used disposable libraries, synthetic pages, native pointer and keyboard input, captured F1 documents and the assembled Linux full and core distributions. Wayland covered both profiles. A separate private X11 session exercised drawing help, Escape, F1 and saving. Automated tests covered the workspace, embedded library, Project Desk, demonstration converter, packaging and storage contract. Installed Mac interaction, graphite and print observations, and learner or educator sessions remain qualification follow-ups.

## What to learn from people

Give a beginning student a pencil, a mug and a blank page. Ask them to draw, save and carry on without naming a control. At their next visit, ask them to resume. Give a returning student two previously named pages and ask what has changed between the drawings. Give a teacher a partially prepared edition and ask them to put a printable prototype in someone’s hands. Note the first control chosen, any unexpected change of room, whether they recover unaided and what they believe the app counted as progress. These observations would test comprehension and motivation beyond the native interaction checks.
