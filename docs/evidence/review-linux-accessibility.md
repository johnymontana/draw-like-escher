# Linux screen-reader review, 4 December 2026

Saving one loose sheet and pressing Escape from the sheet inspector made Orca say “Drawing saved to your sketchbook” twice. The second announcement came as the drawer mounted its own status message. The inspector and drawer now share one live region below the desk header. [Native events, speech and tree excerpts](studio/review-orca-linux.json)

| Installed workflow | 100% text | 200% text |
| --- | --- | --- |
| Save one loose sheet, then press Escape, before the fix | 2 AT-SPI announcements, 2 Orca utterances | 2 announcements, 2 utterances |
| Same sequence after the fix | 1 announcement, 1 utterance | 1 announcement, 1 utterance |
| Invoke File → Record Drawing through AT-SPI, first with the studio focused and then with another window covering it | Both opened the form | Both opened the form |

The synthetic covering window retained X input focus during its menu trial. On returning to the studio, Orca identified the record form and notebook-page entry. Each save fixture contained one drawing with an empty notebook-page field. The traces came from Orca 51.1, AT-SPI 2.62.1 and Speech Dispatcher running the eSpeak NG module on Arch Linux. The tests used private displays and disposable libraries. The synthesizer used an ALSA null device. Speech evidence is the text Orca actually dispatched. Human listening and macOS VoiceOver remain qualifications in the tracker.

On a private Wayland display at 100%, a keyboard user opened Record with S and tabbed before a file drag. Dropping a synthetic page produced a named photo and a spoken report that the studio had found its edges. Orca announced the changes from the top-left to top-right manual marker. Activating Move right spoke the button name while the corner status still described only the selection. The corner-position follow-up covers feedback after a nudge.

The X11 legacy fixture contained a version 3 rotational-repeat drawing alongside a version 4 attempt. The older sheet opened from its drawer. Orca read the saved paper page, observation and geometric outcome. Opening Self-check exposed the original quarter-turn question in the tree. [Captured lesson sizes, corner controls and historical sheet](studio/review-orca-linux.webp)

To repeat the save regression, use the installed binary, a private session with AT-SPI enabled, and the software Vulkan ICD used for the native Wayland smoke check. Each text size gets a fresh temporary learner library. The check registers for native announcements, sends S, Save and Escape through the compositor, then counts the matching events. [Regression probe](../../qa/check_save_announcement.py)

```sh
python3 qa/check_save_announcement.py /path/to/bin/drawing-studio \
  --icd /usr/lib/chromium/vk_swiftshader_icd.json
```
