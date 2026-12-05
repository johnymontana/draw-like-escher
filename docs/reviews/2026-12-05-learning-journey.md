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
| Find help and return to the drawing | `I-journey-aid` paper help in the lesson, `I-journey-reading` current-tool reading views, `I-journey-return` restore the originating task, `I-journey-verify` integrated journey checks |

## What to learn from people

Give a beginning student a pencil, a mug and a blank page. Ask them to draw, save and carry on without naming a control. At their next visit, ask them to resume. Give a returning student two previously named pages and ask what has changed between the drawings. Give a teacher a partially prepared edition and ask them to put a printable prototype in someone’s hands. Note the first control chosen, any unexpected change of room, whether they recover unaided and what they believe the app counted as progress. These observations would test comprehension and motivation beyond the native interaction checks.
