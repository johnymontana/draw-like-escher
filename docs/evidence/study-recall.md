# Finding an earlier drawing

The Flat file offers **Find earlier studies** when the studio launches with `DLE_PILOT_LOOKUP=1`. The rehearsal recognizes questions about gaps, negative space, and openings in a drawing. It follows the criterion on the saved judgment and returns up to three recent pages per relevant skill, sorted together by capture time. Each result gives its lesson, paper page, skill and any caption the learner wrote. The question stays in memory while the panel is open.

On December 4, 2026, an operator used a packaged Linux build on a Wayland desktop with networking disabled. A disposable sketchbook held two mug drawings judged for negative space, one tile judged for translation tiling, and a fourth page judged for value grouping in the same mug exercise. Typing “where have i drawn gaps” and pressing Enter returned these three stored records in this order.

| Paper page | Skill | Saved caption |
| --- | --- | --- |
| 9, tile | Translation tiling | The gap between the tiles narrows at the notch. |
| 6, mug | Negative space | The opening tapers above my thumb. |
| 4, mug | Negative space | The handle gap opens toward the rim. |

The first result opened the tile’s page 9 and its saved self-review. In an empty sketchbook, “find negative space” reported that the sketchbook had no saved drawings for those skills. “What are the opening hours?” elicited a description of the supported drawing questions. A normal launch opened the usual Flat file. [Native results](studio/study-recall.webp)

At 200% text in a 980 × 720 window, Page Down revealed the tile caption and the second mug page. Page Up restored the question. Tabbing forward brought each of the three result links into view, including the last mug’s page 4, and Enter opened the selected sheet. [Large-text keyboard walkthrough](studio/study-recall-200.webp)

The rehearsal supports an opt-in software trial. Participant demand remains unmeasured, so the production feature stays disabled. During the permissioned pilot, record spontaneous requests to find earlier work, whether participants recognize the returned sheet, and whether their usual drawer navigation already meets the need. The project tracks that work in `I-verify-pilot-study`. [Pilot protocol](../../research/pilot/PROTOCOL.md)
