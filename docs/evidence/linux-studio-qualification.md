# Installed studio on Linux

On December 4, 2026, the redesigned studio saved two paper studies and reopened them side by side after a clean quit on both X11 and Wayland. Both runs used isolated application data and ran in a Linux network namespace with networking disabled. The machine ran Omarchy x86-64, kernel 7.2.15-4-omarchy. Chromium's SwiftShader Vulkan driver supplied software presentation. The Linux package was the optimized native build, with the official Relate 1.5.0 x86-64 engine next to the executable and the default full curriculum under `share/draw-like-escher`.

| Session | Launch and actions | Observed after restart |
| --- | --- | --- |
| X11, private authenticated Xvfb display at 1280 × 850 | The installed desktop entry launched twice with `gtk-launch org.drawlikeescher.DrawingStudio`. XTest sent Right, S, Ctrl–Enter and Ctrl–Q to the mapped studio window. Both launches advertised the expected WM_CLASS. | The Desk offered the saved place. B opened the sketchbook. The first and second attempts showed pages 1 and 2 on opposite sides. [X11 screenshot](studio/x11-reopened.webp) |
| Wayland, private compositor at 980 × 720 | The Wayland smoke driver launched the installed executable, advanced through the lesson, saved two offered pages with Ctrl–Enter and quit with Ctrl–Q. A new process opened with the same learner directory. | B brought up the same two numbered attempts. A read-only query against the native library confirmed both page numbers. [Wayland screenshot](studio/wayland-reopened.webp) |

## Interrupted photo import

In a third record form on Wayland, the tester expanded More details and typed the absolute path of a PNG that had yet to arrive. Save displayed the retry message. The test sent SIGKILL to that studio process. The native library contained two attempts and one pending drawing. The tester then copied the synthetic mug PNG to the chosen path, restarted, and pressed **Retry save** in the restored form. The final library held three attempts and zero pending drawings. The third attempt had the original pending ID, page 3 and one PNG whose SHA-256 matched the input, `23031ffc723712c5a62f75ecc92e567a562d40f0e6f0f7674ffd3989f67a6369`. [Recovered page and comparison](studio/wayland-retried.webp)

The shell-polish verification repeated both keyboard paths on Wayland. From a relaunch to the Desk with three saved pages, S followed by Ctrl+Enter saved page 4. A second check restored the same native pending photo draft into two scratch libraries. Before the focus fix, Ctrl+Enter left the draft pending. With focus on Retry save, Ctrl+Enter produced one attempt and cleared the pending drawing. At 200% type, the stacked catalogue kept each shortcut with its instruction. Four Page Downs reached lesson details and the next Down brought the selected list row back into view.

## File drops after keyboard use

The pinned gpui-pre 0.3.15 updates input modality at the start of `Window::dispatch_event`. A key selects keyboard modality. An external file entering the window is then translated into a mouse move, after the modality check. A hover-gated drop target consequently sees no hovered hitbox. To reproduce upstream, render a full-window div with an `on_drop` handler for `ExternalPaths`, press Tab, then drag a file directly into the window and release it. The missing callback can be reproduced without a file manager through the smoke driver's Wayland data-device protocol.

All studio windows share a shell that replays the first active drag movement as a pointer event when the last input was a key. To exercise it on the record form, use a scratch learner library, set `photo` to the absolute path of a PNG, and append these inputs to the Wayland command below.

```sh
wait s wait tab "holdfile@460,500=$photo" wait dropfile wait 'expect=Page photo added' save wait
```

The driver sends a Wayland `text/uri-list` offer, transfers the URI over the data-offer pipe and submits the drop. It sends no pointer event between Tab and the file entering. On Linux, the record form accepted the page. The populated Flat file rejected a text file with its PNG/JPEG guidance, then opened a new draft for the next PNG. Both saved attempts were present in the native library after quitting. The macOS package qualification now prompts for the same keyboard-then-Finder sequence.

## Installed redesign footing and studio shell

The optimized full Linux installation used for the exit checks on December 4, 2026 had SHA-256 `f51548d0c6c2aa28e1508d2034c722f69efc24aceb1693810602242e50783b0c`. Both `DLE_CURRICULUM_DIR` and `RELATE_LIB` were unset so the binary opened its packaged curriculum and engine. The checks used disposable application data, a private Wayland compositor at 980 × 720 and an isolated accessibility bus.

The native keyboard walk opened each of the eight menu headings with Alt and its mnemonic. Down moved the highlight through every command. Right entered the Demonstration, Follow Prerequisite, Move Cursor and Predict submenus. Left returned from each submenu and Escape dismissed each menu. An AT-SPI observer read each highlighted menu item. All 100 command entries in the Linux menu table were reached. The registry tests also compared the generated action and menu tables with the checked-in versions. [Observed command names](studio/installed-menu-walk.json)

At both 100% and 200% the mug lesson kept its heading, room labels, breadcrumb and footer within the window. Page Down at 200% exposed the next portion of the illustrated step. F2 reported 200%, S opened the record form and Escape returned to the Easel. The three theme contrast tables passed. The large across-desk view showed the current instruction by itself above the Next control, and Escape restored the saved step. [Native captures at both sizes, across the desk and in the Flat file](studio/installed-shell.webp)

A clean install advanced to the mug demonstration and saved paper page 1 with S and Ctrl+Enter. After Ctrl+Q, a new process reopened on the Desk. Enter on Continue lesson resumed step 2, and Ctrl+3 opened the Flat file with the same saved page. A native read-only graph query confirmed one attempt with page number 1 and the mug caption. The keyboard also reached the Desk, Easel and Bench through Ctrl+1, Ctrl+2 and Ctrl+4. A separate keyboard run inspected the AT-SPI tree at 18 transitions. Each state had one top-level studio frame. Tile preview, Terrain profile and Paper screens each returned focus to their own Bench button on Escape. The archive and print views appeared as named dialogs, focused their file fields, and returned to the invoking surface. [Window, focus and sheet trace](studio/installed-window-actions.json) The Mac qualification now includes wrapping at 200%, across-desk exit and returning from Tile preview in the same window.

## Repeat the checks

Build with the pinned toolchain. Use a fresh output directory, the official Linux x64 engine archive and a scratch learner directory. The executable tested here had SHA-256 `e0e619901c293a903e9786aa43091e96fc56a289e7790d19b381fecee5b506ff`.

```sh
cargo build --release --locked --offline -p drawing-studio
python3 packaging/assemble.py --binary target/release/drawing-studio \
  --engine "$engine" --output "$install"
unshare --user --map-root-user --net python3 qa/wayland_smoke.py \
  "$install/bin/drawing-studio" --icd "$icd" --data "$learner" \
  --frames "$captures/first" wait right right s wait save wait s wait save wait
unshare --user --map-root-user --net python3 qa/wayland_smoke.py \
  "$install/bin/drawing-studio" --icd "$icd" --data "$learner" \
  --frames "$captures/return" wait b wait
```

On X11, add the installation's `bin` to PATH and its `share` to XDG_DATA_DIRS, give the test fresh XDG_DATA_HOME and XDG_CONFIG_HOME directories, then launch the desktop entry. Repeat the same save, quit and reopen sequence. The package's demonstration playback qualification on physical GPUs and the separate Mac, screen-reader and drag-and-drop checks have their own tracker issues.
