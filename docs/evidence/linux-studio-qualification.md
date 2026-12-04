# Installed studio on Linux

On December 4, 2026, the redesigned studio saved two paper studies and reopened them side by side after a clean quit on both X11 and Wayland. Both runs used isolated application data and ran in a Linux network namespace with networking disabled. The machine ran Omarchy x86-64, kernel 7.2.15-4-omarchy. Chromium's SwiftShader Vulkan driver supplied software presentation. The Linux package was the optimized native build, with the official Relate 1.5.0 x86-64 engine next to the executable and the default full curriculum under `share/draw-like-escher`.

| Session | Launch and actions | Observed after restart |
| --- | --- | --- |
| X11, private authenticated Xvfb display at 1280 × 850 | The installed desktop entry launched twice with `gtk-launch org.drawlikeescher.DrawingStudio`. XTest sent Right, S, Ctrl–Enter and Ctrl–Q to the mapped studio window. Both launches advertised the expected WM_CLASS. | The Desk offered the saved place. B opened the sketchbook. The first and second attempts showed pages 1 and 2 on opposite sides. [X11 screenshot](studio/x11-reopened.webp) |
| Wayland, private compositor at 980 × 720 | The Wayland smoke driver launched the installed executable, advanced through the lesson, saved two offered pages with Ctrl–Enter and quit with Ctrl–Q. A new process opened with the same learner directory. | B brought up the same two numbered attempts. A read-only query against the native library confirmed both page numbers. [Wayland screenshot](studio/wayland-reopened.webp) |

## Interrupted photo import

In a third record form on Wayland, the tester expanded More details and typed the absolute path of a PNG that had yet to arrive. Save displayed the retry message. The test sent SIGKILL to that studio process. The native library contained two attempts and one pending drawing. The tester then copied the synthetic mug PNG to the chosen path, restarted, and pressed **Retry save** in the restored form. The final library held three attempts and zero pending drawings. The third attempt had the original pending ID, page 3 and one PNG whose SHA-256 matched the input, `23031ffc723712c5a62f75ecc92e567a562d40f0e6f0f7674ffd3989f67a6369`. [Recovered page and comparison](studio/wayland-retried.webp)

The shell-polish verification repeated both keyboard paths on Wayland. From a relaunch to the Desk with three saved pages, S followed by Ctrl+Enter saved page 4. A second check restored the same native pending photo draft into two scratch libraries. Before the focus fix, Ctrl+Enter left the draft pending. With focus on Retry save, Ctrl+Enter produced one attempt and cleared the pending drawing. At 200% type, the stacked catalogue kept each shortcut with its instruction. Four Page Downs reached lesson details and the next Down brought the selected list row back into view.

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
